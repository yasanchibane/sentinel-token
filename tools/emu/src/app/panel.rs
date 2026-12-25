// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

use super::*;
use base64::{Engine as _, engine::general_purpose::STANDARD};
use engine::Engine;
mod input;
mod pixels;
mod views;
pub use input::prepare;
use pixels::{Frame, Screen};
pub use views::{Tab, View};
fn read(engine: &mut Engine) -> Result<Vec<u8>> {
    let data = engine.panel("panel-read")?;
    ensure!(
        data.is_ascii() && data.len() == 2 * SIZE,
        "incomplete frame"
    );
    let digit = |b: u8| match b {
        b'0'..=b'9' => Ok(b - b'0'),
        b'a'..=b'f' => Ok(b - b'a' + 10),
        b'A'..=b'F' => Ok(b - b'A' + 10),
        _ => bail!("invalid panel pixel"),
    };
    let mut pixels = Vec::with_capacity(SIZE);
    for &[a, b] in data.as_bytes().as_chunks::<2>().0 {
        pixels.push(digit(a)? << 4 | digit(b)?);
    }
    Ok(pixels)
}

#[derive(Default)]
struct Capture {
    id: String,
    frame: Vec<u8>,
    safe: bool,
    revision: Option<(u64, u64)>,
}

#[derive(Default)]
pub struct Panel {
    // A continuous desktop viewer must not evict an SDK's in-flight chunks.
    capture: Capture,
    preview: Capture,
    known: bool,
    last: Option<((u64, u64), Option<Screen>)>,
    pub tab: Option<Tab>,
    pub theme: rsk_ui::theme::Theme,
    current: Option<Screen>,
    candidate: Option<(Screen, u64)>,
    consumed: Option<Screen>,
    pub prompt: Value,
    pub touch_pending: bool,
    next: Option<Instant>,
}
pub fn info(engine: &mut Engine) -> Result<Value> {
    let mut row = json!({});
    for pair in engine.panel("panel")?.split_whitespace() {
        let (key, value) = pair.split_once('=').context("invalid panel state")?;
        row[key] = json!(value);
    }
    if row["pwm_enabled"] == "true" && row["backlight"] == "0" {
        row["sleeping"] = json!("true");
    }
    row["input_ready"] =
        json!(row["writes"].as_str() != Some("0") && row["touch_reports"].as_str() != Some("0"));
    Ok(row)
}
pub(super) const WIDTH: usize = 240;
pub(super) const HEIGHT: usize = 320;
pub(super) const SIZE: usize = WIDTH * HEIGHT * 2;
const STABLE_REPORTS: u64 = 2;

fn revision(state: &Value) -> Result<(u64, u64)> {
    let boot = if state.get("power_ups").is_some() {
        input::metric(state, "power_ups")?
    } else {
        0
    };
    Ok((boot, input::metric(state, "writes")?))
}
impl Panel {
    pub fn new(known: bool) -> Self {
        Self {
            known,
            ..Default::default()
        }
    }
    pub fn invalidate(&mut self) {
        self.candidate = None;
        self.current = None;
        self.tab = None;
        self.last = None;
        self.capture.id.clear();
        self.preview.id.clear();
        self.prompt = Value::Null;
        self.next = None;
    }
    pub fn observe(&mut self, engine: &mut Engine, session: &str, attachment: u64) -> Result<()> {
        if self.next.is_some_and(|t| t > Instant::now()) {
            return Ok(());
        }
        let state = info(engine)?;
        self.touch_pending = state["touch_pending"] == "true";
        let screen = if state["sleeping"] == "false" && state["input_ready"] == true {
            if state["painting"] == "true" {
                self.next = Some(Instant::now() + Duration::from_millis(8));
                return Ok(());
            }
            let rev = revision(&state)?;
            if let Some((_, screen)) = self.last.as_ref().filter(|(last, _)| *last == rev) {
                screen.clone()
            } else {
                // The desktop often gets the completed frame before the prompt
                // observer. A coherent preview already verified this revision.
                let fresh;
                let pixels = if !self.preview.id.is_empty() && self.preview.revision == Some(rev) {
                    &self.preview.frame
                } else {
                    fresh = read(engine)?;
                    if state.get("painting").is_some() && revision(&info(engine)?)? != rev {
                        self.next = Some(Instant::now() + Duration::from_millis(8));
                        return Ok(());
                    }
                    &fresh
                };
                let frame = Frame::from(pixels);
                self.theme = frame.theme();
                let screen = frame.describe();
                self.tab = if self.known && screen.is_none() {
                    Tab::identify(pixels, self.theme)
                } else {
                    None
                };
                self.last = Some((rev, screen.clone()));
                screen
            }
        } else {
            self.tab = None;
            self.last = None;
            None
        };
        self.sample(
            screen,
            input::metric(&state, "touch_reports")?,
            session,
            attachment,
        )
    }

    fn sample(
        &mut self,
        screen: Option<Screen>,
        reports: u64,
        session: &str,
        attachment: u64,
    ) -> Result<()> {
        // Prompt recognition reads the whole screen. Leave time for control
        // clients between samples, even if a read overran the interval.
        self.next =
            Some(Instant::now() + Duration::from_millis(if self.touch_pending { 8 } else { 40 }));
        if screen.is_none() {
            self.candidate = None;
            self.consumed = None;
        }
        if self.current == screen {
            return Ok(());
        }
        self.current = None;
        self.prompt = Value::Null;
        let candidate = self.candidate.take();
        if let Some(screen) = screen
            && Some(&screen) != self.consumed.as_ref()
        {
            // A partial redraw can already have a readable keypad while the
            // footer still belongs to the previous prompt.
            let since = candidate
                .filter(|(prior, at)| *prior == screen && *at <= reports)
                .map_or(reports, |(_, at)| at);
            if reports - since < STABLE_REPORTS {
                self.candidate = Some((screen, since));
                return Ok(());
            }
            let (actions, choices) = match screen.kind {
                "pin" if screen.purpose == "unlock" => (vec!["enter-pin"], vec![]),
                "pin" => (vec!["enter-pin", "deny"], vec![]),
                "selection" => (vec!["select"], vec!["set", "skip"]),
                _ => (vec!["approve", "deny"], vec![]),
            };
            self.prompt = json!({"request":format!("{session}/{attachment}/{}",id()?),"session":session,"attachment":attachment,"kind":screen.kind,"purpose":screen.purpose,"actions":actions,"choices":choices});
            self.current = Some(screen);
        }
        Ok(())
    }
    fn consume(
        &mut self,
        op: &str,
        wait_for_dismissal: impl FnOnce(&Screen) -> Result<()>,
    ) -> Result<()> {
        self.consumed = self.current.take();
        self.invalidate();
        // A second identical request can arrive before the first redraw.
        // Keep the old prompt spent even if the display stops responding.
        if op == "deny" {
            wait_for_dismissal(self.consumed.as_ref().context("missing prompt")?)?;
            self.consumed = None;
        }
        Ok(())
    }
    pub fn action(&mut self, engine: &mut Engine, op: &str, q: &Value) -> Result<Value> {
        match op {
            "select" | "enter-pin" | "approve" | "deny" => {
                let screen = self.current.as_ref().context("stale: no active prompt")?;
                ensure!(
                    self.prompt["request"] == q["request"],
                    "stale: prompt changed"
                );
                input::apply(engine, screen, op, q)?;
                self.consume(op, |previous| input::dismissed(engine, previous))?;
            }
            "panel" => return info(engine),
            "frame" => {
                let capture = if q["preview"] == true {
                    &mut self.preview
                } else {
                    &mut self.capture
                };
                let offset = q
                    .get("offset")
                    .map_or(Some(0), Value::as_u64)
                    .context("invalid offset")? as usize;
                ensure!(offset < SIZE, "invalid frame offset");
                if offset == 0 {
                    let preview = q["preview"] == true && q["safe"] != true;
                    let reuse = preview
                        && !capture.safe
                        && !capture.id.is_empty()
                        && q["if_frame"] == capture.id;
                    let mut rev = None;
                    let mut verify = false;
                    if preview && q["coherent"] == true {
                        let state = info(engine)?;
                        if state["painting"] == "true"
                            || (self.known && state["input_ready"] != true)
                        {
                            return Ok(json!({"painting":true}));
                        }
                        rev = Some(revision(&state)?);
                        verify = state.get("painting").is_some();
                        if reuse && capture.revision == rev {
                            return Ok(json!({"unchanged":true,"frame":capture.id,"offset":0}));
                        }
                    }
                    let pixels = read(engine)?;
                    if verify && Some(revision(&info(engine)?)?) != rev {
                        return Ok(json!({"painting":true}));
                    }
                    capture.revision = rev;
                    if reuse && pixels == capture.frame {
                        return Ok(json!({"unchanged":true,"frame":capture.id,"offset":0}));
                    }
                    capture.id.clear();
                    capture.frame = pixels;
                    capture.safe = q["safe"] == true;
                    if capture.safe {
                        ensure!(
                            self.known
                                && Frame::from(&capture.frame)
                                    .describe()
                                    .is_some_and(|s| s.purpose == "onboarding")
                                && capture.frame == read(engine)?,
                            "forbidden: only stable onboarding may be saved"
                        );
                    }
                    capture.id = id()?;
                }
                ensure!(
                    q["safe"] != true || capture.safe,
                    "forbidden: unclassified screen"
                );
                ensure!(
                    !capture.id.is_empty() && (offset == 0 || q["frame"] == capture.id),
                    "stale: frame expired"
                );
                return Ok(
                    json!({"frame":capture.id,"safe":capture.safe,"width":WIDTH,"height":HEIGHT,"format":"rgb565be","size":SIZE,
                "offset":offset,"data":STANDARD.encode(&capture.frame[offset..(offset+32768).min(SIZE)])}),
                );
            }
            "wake" => {
                engine.panel("panel-wake down")?;
                let result = input::advance(engine, "emulated_ns", 180_000_000);
                engine.panel("panel-wake up")?;
                result?;
            }
            "press" => {
                let (x, y, ms) = (
                    q["x"].as_u64().context("missing x")?,
                    q["y"].as_u64().context("missing y")?,
                    q["duration"].as_u64().context("missing duration")?,
                );
                ensure!(
                    x < WIDTH as u64 && y < HEIGHT as u64 && (1..=60000).contains(&ms),
                    "invalid display contact"
                );
                ensure!(
                    q["lift"] != true || q["extend"] == true,
                    "lift needs a current contact"
                );
                if q["extend"] == true {
                    let hold = if q["lift"] == true {
                        "lift".to_owned()
                    } else {
                        ms.to_string()
                    };
                    let held = engine.panel(&format!("panel-extend {x} {y} {hold}"))?;
                    if q["lift"] == true {
                        self.next = None;
                    }
                    return Ok(json!({"delivered":held == "held=touch"}));
                }
                engine.panel(&format!("panel-touch {x} {y} {ms}"))?;
                self.touch_pending = true;
                self.next = None;
            }
            "release" => {
                engine.panel("panel-release")?;
            }
            _ => bail!("unsupported: unknown panel action"),
        }
        self.capture.id.clear();
        // Keep polling at touch speed until the LCD actually changes. Sending
        // the old preview with a new id would signal a completed paint.
        if op != "press" || self.preview.safe {
            self.preview.id.clear();
        }
        Ok(if op == "press" {
            json!({"delivered":true,"extendable":true})
        } else {
            json!({"delivered":true})
        })
    }
}
