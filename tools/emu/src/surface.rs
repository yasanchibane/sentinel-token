// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

//! Single-owner panel endpoint. Only the device thread touches the display.

use crate::commands::{Command, Finger, parse};
use std::cell::Cell;
use std::io::{BufRead, Read, Write};
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
#[cfg(unix)]
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::Path;
use std::rc::Rc;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{
    Arc, Mutex, OnceLock,
    atomic::{AtomicBool, Ordering},
};
use std::task::{Poll, Waker};
use std::time::{Duration, Instant};

type Reply = Sender<Result<String, String>>;
const LIMIT: Duration = Duration::from_secs(3);

fn panel_command(line: &str) -> Result<Command, String> {
    match parse(line)? {
        cmd @ (Command::Panel
        | Command::PanelRead
        | Command::PanelTouch { .. }
        | Command::PanelRelease
        | Command::PanelWake(_)) => Ok(cmd),
        _ => Err("panel operations only".into()),
    }
}

pub(crate) fn request(
    input: &mut impl BufRead,
    mut output: impl Write,
    submit: &impl Fn(Command, Reply) -> bool,
) -> std::io::Result<bool> {
    let mut line = String::new();
    if input.take(100).read_line(&mut line)? == 0 {
        return Ok(false);
    }
    if !line.ends_with('\n') {
        writeln!(output, "error invalid request")?;
        return Ok(false);
    }
    let result = panel_command(&line).and_then(|command| {
        let (reply, rx) = mpsc::channel();
        if !submit(command, reply) {
            return Err("display stopped".into());
        }
        rx.recv_timeout(LIMIT).map_err(|_| "display busy")?
    });
    match result {
        Ok(body) => writeln!(output, "ok {body}")?,
        Err(error) => writeln!(output, "error {error}")?,
    }
    output.flush()?;
    Ok(true)
}

#[cfg(unix)]
fn socket_request(
    stream: UnixStream,
    submit: &impl Fn(Command, Reply) -> bool,
) -> std::io::Result<bool> {
    stream.set_read_timeout(Some(LIMIT))?;
    stream.set_write_timeout(Some(LIMIT))?;
    request(&mut std::io::BufReader::new(&stream), &stream, submit)
}

pub fn listen(
    path: &Path,
    submit: impl Fn(Command, Reply) -> bool + Send + 'static,
) -> Result<(), String> {
    if path == Path::new("-") {
        // Inherited pipes keep the panel private without a filesystem socket.
        std::thread::spawn(move || {
            let mut input = std::io::stdin().lock();
            while let Some(line) = crate::native_bus::read(&mut input) {
                if !matches!(
                    request(&mut line.as_bytes(), std::io::stdout(), &submit),
                    Ok(true)
                ) {
                    break;
                }
            }
            crate::owner_closed();
        });
        return Ok(());
    }
    #[cfg(unix)]
    return listen_unix(path, submit);
    #[cfg(not(unix))]
    Err("use --panel-stdio on this platform".into())
}

#[cfg(unix)]
fn listen_unix(
    path: &Path,
    submit: impl Fn(Command, Reply) -> bool + Send + 'static,
) -> Result<(), String> {
    let dir = path.parent().ok_or("missing socket directory")?;
    let meta = dir.symlink_metadata().map_err(|e| e.to_string())?;
    if !meta.is_dir() || meta.permissions().mode() & 0o077 != 0 {
        return Err("panel socket needs a private directory".into());
    }
    let listener = UnixListener::bind(path).map_err(|e| e.to_string())?;
    std::thread::spawn(move || {
        for stream in listener.incoming().map_while(Result::ok) {
            let _ = socket_request(stream, &submit);
        }
    });
    Ok(())
}

/// The panel belongs to one executor. A request can arrive before its first poll.
#[derive(Default)]
pub struct Requests {
    executor: OnceLock<Waker>,
    pending: AtomicBool,
}

impl Requests {
    fn notify(&self) {
        self.pending.store(true, Ordering::Release);
        if let Some(waker) = self.executor.get() {
            waker.wake_by_ref();
        }
    }

    pub async fn pump(&self, refresh: impl Fn()) {
        std::future::poll_fn(|cx| {
            self.executor.get_or_init(|| cx.waker().clone());
            if self.pending.swap(false, Ordering::Acquire) {
                refresh();
            }
            Poll::Pending::<()>
        })
        .await
    }
}

// Both workers serve a full RGB565 frame over a line-oriented socket.
pub(crate) fn push_pixel(out: &mut String, pixel: u16) {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    for b in pixel.to_be_bytes() {
        out.push(char::from(DIGITS[usize::from(b >> 4)]));
        out.push(char::from(DIGITS[usize::from(b & 15)]));
    }
}

// A quick tap may end between controller polls. Latch it for one sample
// at most, without extending the original deadline.
#[derive(Default, PartialEq, Eq)]
pub(crate) enum Contact {
    #[default]
    Fresh,
    Seen,
    Lifting,
}

impl Contact {
    pub fn lift(&mut self) -> bool {
        std::mem::replace(self, Self::Lifting) == Self::Seen
    }
    pub fn sample(&mut self) -> bool {
        if *self == Self::Lifting {
            return true;
        }
        *self = Self::Seen;
        false
    }
}

// A synchronous modal can spend several polls in the firmware. Observing
// its last complete paint must never queue behind touch or wait for another poll.
#[derive(Clone, Default)]
struct Published {
    frame: u64,
    pixels: Arc<Vec<u16>>,
    duty: u16,
    reports: u64,
    pending: bool,
}

impl Published {
    fn read(&self, command: &Command, start: Instant) -> String {
        if matches!(command, Command::PanelRead) {
            let mut out = String::with_capacity(self.pixels.len() * 4);
            for &value in self.pixels.iter() {
                push_pixel(&mut out, value);
            }
            return out;
        }
        format!(
            "width={} height={} sleeping={} enabled=true writes={} backlight={} touch_reports={} touch_pending={} emulated_ns={}",
            rsk_ui::PANEL_W,
            rsk_ui::PANEL_H,
            self.duty == 0,
            self.frame,
            self.duty,
            self.reports,
            self.pending,
            start.elapsed().as_nanos()
        )
    }
}

pub struct Remote {
    contact: Contact,
    start: Instant,
    pending: Receiver<(Instant, Command, Reply)>,
    point: Option<(rsk_ui::Point, Instant)>,
    wake: Rc<Cell<bool>>,
    published: Arc<Mutex<Published>>,
}

impl Remote {
    pub fn new(path: &Path, wake: Rc<Cell<bool>>, requests: Arc<Requests>) -> Result<Self, String> {
        let (tx, pending) = mpsc::sync_channel(1);
        let published = Arc::new(Mutex::new(Published::default()));
        let latest = published.clone();
        let start = Instant::now();
        listen(path, move |cmd, reply| {
            if matches!(cmd, Command::Panel | Command::PanelRead) {
                let snapshot = latest.lock().unwrap().clone();
                if snapshot.frame != 0 {
                    return reply.send(Ok(snapshot.read(&cmd, start))).is_ok();
                }
            }
            if tx.try_send((Instant::now(), cmd, reply)).is_err() {
                return false;
            }
            requests.notify();
            true
        })?;
        Ok(Self {
            start,
            pending,
            point: None,
            contact: Contact::Fresh,
            wake,
            published,
        })
    }

    pub fn refresh(&mut self, duty: u16, pixels: Option<Vec<u16>>) {
        {
            let mut current = self.published.lock().unwrap();
            current.duty = duty;
            if let Some(frame) = pixels {
                current.pixels = Arc::new(frame);
                current.frame += 1;
            }
        }
        while let Ok((received, cmd, reply)) = self.pending.try_recv() {
            if received.elapsed() >= LIMIT {
                continue;
            }
            let data = match cmd {
                Command::Panel | Command::PanelRead => self
                    .published
                    .lock()
                    .unwrap()
                    .clone()
                    .read(&cmd, self.start),
                Command::PanelTouch { x, y, finger } => {
                    let now = Instant::now();
                    let point = rsk_ui::Point { x, y };
                    if !matches!(finger, Finger::Press(_))
                        && (self.contact == Contact::Lifting
                            || !self
                                .point
                                .is_some_and(|(p, until)| p == point && now < until))
                    {
                        let _ = reply.send(Ok("expired=touch".into()));
                        continue;
                    }
                    match finger {
                        Finger::Press(ms) | Finger::Extend(ms) => {
                            if matches!(finger, Finger::Press(_)) {
                                self.contact = Contact::Fresh;
                            }
                            self.point = Some((point, now + Duration::from_millis(ms)));
                        }
                        Finger::Lift => {
                            if self.contact.lift() {
                                self.point = Some((point, now));
                            }
                        }
                    }
                    self.published.lock().unwrap().pending = self.point.is_some();
                    "held=touch".into()
                }
                Command::PanelRelease => {
                    if let Some((_, until)) = &mut self.point {
                        *until = Instant::now();
                    }
                    "released=touch".into()
                }
                Command::PanelWake(down) => {
                    self.wake.set(down);
                    format!("wake_pressed={down}")
                }
                _ => continue,
            };
            let _ = reply.send(Ok(data));
        }
    }

    pub fn sample(&mut self) -> Option<rsk_ui::Point> {
        // A new screen arms on an empty report, not when the hold timer expires.
        self.point = self.point.filter(|(_, until)| Instant::now() < *until);
        let mut current = self.published.lock().unwrap();
        current.reports += 1;
        current.pending = self.point.is_some();
        let (p, until) = self.point.as_mut()?;
        if self.contact.sample() {
            *until = Instant::now();
        }
        Some(*p)
    }
}

#[cfg(test)]
#[path = "surface_tests.rs"]
mod tests;
