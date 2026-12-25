// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

use super::*;
use std::sync::mpsc::{self, Receiver};

pub(super) struct Job<T>(Receiver<Result<T>>);
impl<T: Send + 'static> Job<T> {
    pub fn spawn(ctx: &egui::Context, work: impl FnOnce() -> Result<T> + Send + 'static) -> Self {
        let ctx = ctx.clone();
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(work());
            ctx.request_repaint();
        });
        Self(rx)
    }
    pub fn wait(self) {
        let _ = self.0.recv();
    }
    pub fn take(slot: &mut Option<Self>) -> Option<Result<T>> {
        let result = match slot.as_ref()?.0.try_recv() {
            Ok(value) => value,
            Err(mpsc::TryRecvError::Empty) => return None,
            Err(_) => Err(anyhow::anyhow!("Operation stopped")),
        };
        *slot = None;
        Some(result)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum Tab {
    #[default]
    Workspace,
    Events,
    Build,
    Tests,
}

impl State {
    pub fn caption(self) -> (&'static str, egui::Color32) {
        match self {
            Self::Starting => ("Starting", SUB),
            Self::Ready => ("Connected", GOOD),
            Self::Waiting => ("Awaiting input", AMBER),
            Self::Disconnected => ("Disconnected", MUTED),
            Self::Export => ("Exporting", BLUE),
            Self::External => ("External USB", GOOD),
            Self::Stopped => ("Stopped", MUTED),
            Self::Unavailable => ("Unavailable", BAD),
        }
    }
}

struct Sample {
    status: Value,
    prompt: Value,
    rows: Vec<Value>,
    frame: Option<(String, Vec<u8>)>,
    error: Option<String>,
}
fn observe(
    path: &Path,
    session: &Value,
    cursor: u64,
    display: bool,
    previous: Option<String>,
    wait_for_paint: bool,
) -> Result<Sample> {
    let s = ipc::request(path, json!({"action":"status"}))?;
    let owner = s["session"].as_str().context("missing session")?;
    let after = if session == owner { cursor } else { 0 };
    let mut error = (s["fault"] == true).then(|| {
        "The device worker stopped. Inspect Events or choose Restart to boot the key again."
            .to_owned()
    });
    let rows = if s["series"].is_object() {
        vec![]
    } else {
        inspector::events(path, owner, after, s["seq"].as_u64().unwrap_or_default()).unwrap_or_else(
            |e| {
                error = Some(e.to_string());
                vec![]
            },
        )
    };
    let prompt = if s["waiting"] == true {
        ipc::request(
            path,
            json!({"action":"prompt","session":owner,"attachment":s["attachment"]}),
        )?
    } else {
        Value::Null
    };
    let frame = if display && enabled(&s, "frame") {
        match preview_after_touch(wait_for_paint, || {
            read_screen(path, &s, previous.as_deref())
        }) {
            Ok(frame) => frame,
            Err(e) => {
                error = Some(e.to_string());
                None
            }
        }
    } else {
        None
    };
    Ok(Sample {
        status: s,
        rows,
        frame,
        error,
        prompt,
    })
}

pub(super) fn enabled(s: &Value, op: &str) -> bool {
    s["actions"]
        .as_array()
        .is_some_and(|a| a.iter().any(|v| v == op))
}
// A UI frame can take longer than the LCD transfer. During the first
// repaint, retry just the preview on this worker without waiting for vsync.
fn preview_after_touch(
    wait: bool,
    mut read: impl FnMut() -> Result<Option<(String, Vec<u8>)>>,
) -> Result<Option<(String, Vec<u8>)>> {
    let start = Instant::now();
    loop {
        let frame = read()?;
        if !wait || frame.is_some() || start.elapsed() >= Duration::from_millis(16) {
            return Ok(frame);
        }
        std::thread::sleep(Duration::from_millis(2));
    }
}

fn read_screen(
    address: &Path,
    s: &Value,
    previous: Option<&str>,
) -> Result<Option<(String, Vec<u8>)>> {
    use base64::{Engine as _, engine::general_purpose::STANDARD};
    let mut frame = Value::Null;
    let mut bytes = Vec::new();
    while bytes.len() < panel::SIZE {
        let offset = bytes.len();
        let reply = ipc::request(
            address,
            json!({"action":"frame","preview":true,"coherent":true,"if_frame":previous,"session":s["session"],"attachment":s["attachment"],"offset":offset,"frame":frame}),
        )?;
        if offset == 0 && reply["painting"] == true {
            return Ok(None);
        }
        ensure!(
            reply["offset"] == offset
                && reply["frame"].is_string()
                && (offset == 0 || frame == reply["frame"]),
            "inconsistent panel frame"
        );
        if reply["unchanged"] == true {
            ensure!(
                offset == 0 && previous == reply["frame"].as_str(),
                "inconsistent cached frame"
            );
            return Ok(None);
        }
        if offset == 0 {
            bytes.reserve_exact(panel::SIZE);
        }
        frame = reply["frame"].clone();
        STANDARD.decode_vec(
            reply["data"].as_str().context("missing pixels")?,
            &mut bytes,
        )?;
        ensure!(
            bytes.len() > offset && bytes.len() <= panel::SIZE,
            "invalid panel image"
        );
    }
    Ok(Some((
        frame.as_str().context("missing frame id")?.into(),
        bytes,
    )))
}
pub(super) struct Contact {
    pub start: Instant,
    pulse: mpsc::SyncSender<Instant>,
}

impl Contact {
    pub fn new() -> (Self, Receiver<Instant>) {
        let (pulse, rx) = mpsc::sync_channel(1);
        (
            Self {
                start: Instant::now(),
                pulse,
            },
            rx,
        )
    }
}

// The onboarding and lock screens may poll just once per 100 ms.
const CONTACT_MS: u64 = 180;

// One worker orders down, extensions and lift. Closing the channel drops
// the finger even if a redraw or an unrelated frame read takes longer.
fn press(path: &Path, mut request: Value, rx: Receiver<Instant>) -> Result<Value> {
    let result = ipc::request(path, request.clone())?;
    if result["extendable"] != true {
        return Ok(result);
    }
    let pressed = Instant::now();
    request["extend"] = json!(true);
    while let Ok(at) = rx.recv_timeout(Duration::from_millis(140)) {
        if pressed.elapsed() >= Duration::from_secs(10) {
            break;
        }
        if at.elapsed() > Duration::from_millis(70) {
            // A synchronous firmware wait can block the panel pipe for several polls.
            // Discard the old pulse and check for a fresh one before extending.
            continue;
        }
        if ipc::request(path, request.clone())?["delivered"] != true {
            return Ok(result);
        }
    }
    request["lift"] = json!(true);
    ipc::request(path, request)?;
    Ok(result)
}

pub(super) struct Device {
    pub path: PathBuf,
    pub status: Value,
    pub prompt: Value,
    pub tab: Tab,
    pub inspector: inspector::Inspector,
    pub message: String,
    pub fault: Option<String>,
    pub screen: Option<egui::TextureHandle>,
    pub started: bool,
    awaiting_paint: Option<Instant>,
    frame_id: Option<String>,
    panel_image: Option<std::sync::Arc<egui::ColorImage>>,
    pub board: board::Board,
    pub settings: bool,
    pub contact: Option<Contact>,
    renewed: Option<Instant>,
    pub confirm: Option<workspace::Destructive>,
    pub tests: tests_tab::Settings,
    pub activity: Option<&'static str>,
    pub cancel: Option<Job<Value>>,
    pub browse: Option<Job<Option<String>>>,
    command: Option<Job<Value>>,
    next: Instant,
    sample: Option<Job<Sample>>,
    offline: bool,
    refreshing: bool,
    pub present: bool,
}
impl Device {
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            status: Value::Null,
            prompt: Value::Null,
            tab: Tab::Workspace,
            inspector: Default::default(),
            message: String::new(),
            fault: None,
            screen: None,
            board: Default::default(),
            settings: false,
            started: false,
            awaiting_paint: None,
            frame_id: None,
            panel_image: None,
            contact: None,
            renewed: None,
            confirm: None,
            tests: Default::default(),
            activity: None,
            cancel: None,
            browse: None,
            command: None,
            next: Instant::now(),
            sample: None,
            offline: false,
            refreshing: false,
            present: true,
        }
    }
    pub fn name(&self) -> &str {
        self.status["name"]
            .as_str()
            .or_else(|| self.path.file_stem()?.to_str())
            .unwrap_or("Key")
    }
    pub fn state(&self) -> State {
        if self.offline {
            State::Unavailable
        } else {
            State::from_status(&self.status)
        }
    }
    pub fn connecting(&self) -> bool {
        !self.offline && self.status.is_null()
    }
    pub fn active(&self) -> bool {
        !self.offline && self.status["process"] == true
    }
    pub fn busy(&self) -> bool {
        self.refreshing || self.command.is_some() || self.status["series"].is_object()
    }
    pub fn can(&self, name: &str) -> bool {
        self.active()
            && !self.busy()
            && (self.status["controller"].is_null()
                || matches!(name, "take-control" | "resume" | "stop" | "panel" | "frame"))
            && (!matches!(name, "button" | "press" | "touch" | "deny")
                || self.board.accepts_input() && !self.settings)
            && enabled(&self.status, name)
            && !(name == "press" && self.status["touch_pending"] == true)
    }
    pub fn send(&mut self, ctx: &egui::Context, label: &'static str, q: Value) {
        let Some(op) = q["action"].as_str() else {
            return;
        };
        if !self.can(op) {
            return;
        }
        if matches!(op, "touch" | "button") && ctx.style().animation_time > 0. {
            self.board.pulse = Some(Instant::now());
        }
        self.issue(ctx, label, q);
        self.contact = None;
    }
    fn issue(&mut self, ctx: &egui::Context, label: &'static str, q: Value) {
        let endpoint = self.path.clone();
        let request = command(&self.status, q);
        self.command = Some(Job::spawn(ctx, move || ipc::request(&endpoint, request)));
        self.message.clear();
        self.activity = Some(label);
    }
    pub fn touch(&mut self, ctx: &egui::Context, point: Option<[u32; 2]>) {
        const RENEW: Duration = Duration::from_millis(32);
        if let Some([x, y]) = point.filter(|_| self.can("press")) {
            let (contact, rx) = Contact::new();
            let path = self.path.clone();
            let request = command(
                &self.status,
                json!({"action":"press","duration":CONTACT_MS,"x":x,"y":y,"control_epoch":self.status["control_epoch"]}),
            );
            self.command = Some(Job::spawn(ctx, move || press(&path, request, rx)));
            self.message.clear();
            self.awaiting_paint = Some(contact.start);
            self.renewed = Some(contact.start);
            self.next = contact.start;
            ctx.request_repaint();
            self.contact = Some(contact);
        } else if let Some(contact) = &self.contact {
            if contact.start.elapsed() >= Duration::from_secs(10)
                || !self.active()
                || self.settings
                || !self.board.accepts_input()
                || !self.status["controller"].is_null()
                || !enabled(&self.status, "press")
                || self.status["series"].is_object()
            {
                self.contact = None;
                return;
            }
            if let Some(left) = self.renewed.and_then(|t| RENEW.checked_sub(t.elapsed())) {
                wake_after(ctx, left);
                return;
            }
            let now = Instant::now();
            if let Err(mpsc::TrySendError::Disconnected(_)) = contact.pulse.try_send(now) {
                self.contact = None;
                return;
            }
            self.renewed = Some(now);
        } else {
            return;
        }
        wake_after(ctx, RENEW);
    }
    pub fn reobserve(&mut self) {
        self.sample = None;
        self.next = Instant::now();
        self.refreshing = true;
        self.prompt = Value::Null;
        self.confirm = None;
        self.clear_frame();
    }
    pub fn frame(&self) -> Option<&egui::ColorImage> {
        self.panel_image.as_deref()
    }
    pub fn clear_frame(&mut self) {
        self.board.changed();
        self.awaiting_paint = None;
        self.screen = None;
        self.frame_id = None;
        self.panel_image = None;
        self.contact = None;
    }
    fn accept(&mut self, ctx: &egui::Context, sample: Sample) -> Result<()> {
        let s = sample.status;
        if s["session"] != self.status["session"] {
            self.started = false;
            self.inspector = inspector::Inspector::live(&s);
            let model = self.status.is_null().then_some(self.board.pico).flatten();
            self.board = Default::default();
            self.board.pico = model;
            self.settings = false;
            self.confirm = None;
            self.message.clear();
            self.tests = Default::default();
            self.cancel = None;
            self.browse = None;
            self.clear_frame();
        }
        // Recognition can lag the pixels by several controller polls. An
        // unchanged preview still belongs to this display, even on a new prompt.
        if s["request"] != self.status["request"] {
            self.contact = None;
            self.confirm = None;
        }
        if [
            "attachment",
            "controller",
            "control_epoch",
            "pause_id",
            "bootloader",
        ]
        .iter()
        .any(|&k| s[k] != self.status[k])
        {
            self.clear_frame();
            self.confirm = None;
        }
        if s["paused"] == true && s["pause_id"] != self.status["pause_id"] {
            self.tab = Tab::Events;
        }
        self.status = s;
        self.prompt = sample.prompt;
        self.offline = false;
        self.refreshing = false;
        self.fault = sample.error;
        self.inspector.append(&sample.rows)?;
        if let Some((id, bytes)) = sample.frame {
            self.started = true;
            self.awaiting_paint = None;
            self.frame_id = Some(id);
            let frame = std::sync::Arc::new(lcd::image(&bytes));
            self.panel_image = Some(frame.clone());
            self.board.changed();
            let opts = egui::TextureOptions::LINEAR;
            if let Some(tex) = self.screen.as_mut() {
                tex.set(frame, opts);
            } else {
                self.screen = Some(ctx.load_texture("panel", frame, opts));
            }
        }
        Ok(())
    }
    pub fn update(&mut self, ctx: &egui::Context, selected: bool) {
        if let Some(result) = Job::take(&mut self.browse) {
            match result {
                Ok(Some(v)) => self.tests.path = v,
                Ok(None) => (),
                Err(e) => self.message = e.to_string(),
            }
        }
        if let Some(Err(e)) = Job::take(&mut self.cancel) {
            self.message = e.to_string();
        }
        if let Some(result) = Job::take(&mut self.command) {
            self.activity = None;
            self.next = Instant::now();
            // A read begun before the action must never enable a second response.
            self.sample = None;
            self.refreshing = true;
            self.contact = None;
            match result {
                Err(e) => self.message = e.to_string(),
                Ok(row) if row["process"] == false => {
                    self.refreshing = false;
                    self.offline = false;
                    self.status = row;
                    self.clear_frame();
                    return;
                }
                Ok(_) => (),
            }
        }
        if let Some(result) = Job::take(&mut self.sample) {
            match result {
                Ok(sample) => {
                    if let Err(e) = self.accept(ctx, sample) {
                        self.fault = Some(e.to_string())
                    }
                }
                Err(e) => {
                    if self.status["process"] == false {
                        return;
                    }
                    self.offline = true;
                    self.fault = Some(e.to_string());
                    self.clear_frame();
                }
            }
        }
        if self.sample.is_some()
            || (!self.present && (self.state() == State::Stopped || self.offline && !selected))
        {
            return;
        }
        // An input repaint consumes the previous timer even when no poll is due.
        if self.next > Instant::now() {
            wake_after(ctx, self.next.saturating_duration_since(Instant::now()));
            return;
        }
        let path = self.path.clone();
        let owner = self.status["session"].clone();
        let cursor = self.inspector.cursor();
        let frame = selected && self.tab == Tab::Workspace;
        let awaiting = self
            .awaiting_paint
            .is_some_and(|t| t.elapsed() < Duration::from_millis(100));
        let interval = if self.offline {
            1000
        } else if !selected {
            400
        } else if frame && self.status["panel"] == true {
            if awaiting {
                4
            } else if self
                .renewed
                .is_some_and(|t| t.elapsed() < Duration::from_millis(340))
            {
                16
            } else {
                50
            }
        } else {
            140
        };
        self.next = Instant::now() + Duration::from_millis(interval);
        wake_after(ctx, Duration::from_millis(interval));
        let previous = self.frame_id.clone();
        let wait_for_paint = awaiting && previous.is_some() && self.command.is_none();
        self.sample = Some(Job::spawn(ctx, move || {
            observe(&path, &owner, cursor, frame, previous, wait_for_paint)
        }));
    }
}

fn command(s: &Value, mut q: Value) -> Value {
    q["session"] = s["session"].clone();
    q["attachment"] = s["attachment"].clone();
    if q["action"] == "take-control" {
        q["control_epoch"] = s["control_epoch"].clone();
    } else if q["action"] == "resume" {
        q["pause_id"] = s["pause_id"].clone();
    }
    if matches!(
        q["action"].as_str(),
        Some("touch" | "deny" | "press" | "button")
    ) {
        q["request"] = s["request"].clone();
    }
    q
}

#[cfg(test)]
#[path = "session_tests.rs"]
mod tests;
