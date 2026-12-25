// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

mod autosave;
mod board;
mod catalog;
mod connection;
mod dialogs;
mod diff;
mod editor;
mod features;
mod focus;
mod form;
mod hardware;
mod inspector;
mod lcd;
mod metadata;
mod preferences;
mod profiles;
mod session;
mod shell;
mod sidebar;
mod style;
mod tests_tab;
mod workspace;

use super::*;
use eframe::egui;
use egui::{Rect, Ui, vec2};
use preferences::{Preferences, View};
use session::{Device, Job, Tab};
use state::State;
use std::collections::BTreeMap;
use style::*;

// egui subtracts one predicted frame. Polls need the full delay or they
// keep scheduling immediate repaints until the deadline actually arrives.
fn wake_after(ctx: &egui::Context, delay: Duration) {
    let frame = ctx.input(|i| Duration::from_secs_f32(i.predicted_dt));
    ctx.request_repaint_after(delay + frame);
}

pub fn open(key: Option<NewKey>, path: Option<PathBuf>) -> Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_icon(egui::IconData {
                rgba: include_bytes!("ui/assets/mark.rgba").to_vec(),
                width: 128,
                height: 128,
            })
            .with_inner_size([1440., 900.])
            .with_min_inner_size([940., 660.]),
        ..Default::default()
    };
    eframe::run_native(
        "RS-Key Emulator",
        options,
        Box::new(move |cc| {
            configure(&cc.egui_ctx);
            let resume = key.is_none() && path.is_none();
            let mut desk = Desktop::new(key, path);
            match library::root() {
                Ok(root) => {
                    if resume {
                        desk.resume = sidebar::previous(&root);
                    }
                    match Preferences::load(&root) {
                        Ok(p) => desk.prefs = p,
                        Err(e) => desk.notice = format!("Could not load desktop settings: {e}"),
                    }
                }
                Err(e) => desk.notice = e.to_string(),
            }
            desk.prefs.apply(&cc.egui_ctx);
            if resume {
                desk.draft = form::Draft::new_key(desk.prefs);
            }
            Ok(Box::new(desk))
        }),
    )
    .map_err(|e| anyhow::anyhow!("{e}"))
}
pub(super) fn defaults() -> NewKey {
    match Cli::parse_from(["rsk-emu", "start"]).cmd {
        Some(Cmd::Start(k)) => k,
        _ => unreachable!(),
    }
}
fn text(p: &Option<PathBuf>) -> String {
    p.as_ref()
        .map(|p| p.display().to_string())
        .unwrap_or_default()
}
fn path(s: &str) -> Option<PathBuf> {
    (!s.is_empty()).then(|| s.into())
}
fn field(s: &str) -> Option<String> {
    (!s.trim().is_empty()).then(|| s.trim().to_owned())
}
fn backend(s: &Value) -> &str {
    match s["backend"].as_str() {
        Some("native") => "Native",
        Some("picoem") => "Picoem",
        Some(other) => other,
        None => "Not reported",
    }
}
fn row(r: Rect, y: f32, h: f32) -> Rect {
    Rect::from_min_size(r.min + vec2(0., y), vec2(r.width(), h.max(1.)))
}
fn tail(r: Rect, w: f32) -> Rect {
    cell(r, r.width() - w, w)
}
fn rest(r: Rect, x: f32) -> Rect {
    cell(r, x, r.width() - x)
}
fn below(r: Rect, y: f32) -> Rect {
    row(r, y, r.height() - y)
}
fn footer(r: Rect, h: f32) -> Rect {
    row(r, r.height() - h, h)
}
fn badge(ui: &Ui, r: Rect, c: egui::Color32, name: &str) {
    ui.painter()
        .circle_filled(r.left_center() + vec2(3., 0.), 3., tone(ui, c));
    label(ui, rest(r, 12.), name, small(), c);
}
fn warning(ui: &mut Ui, r: Rect, message: &str) {
    fill(ui, r, ALERT);
    label(ui, inset(r, 16.), message, small(), AMBER);
    ui.interact(r, ui.next_auto_id(), egui::Sense::hover())
        .on_hover_text(message);
}

#[derive(Default)]
enum Page {
    #[default]
    Focus,
    New,
    Library,
    Key(PathBuf),
    Report,
}
#[derive(Default)]
struct Desktop {
    page: Page,
    prefs: Preferences,
    settings: Option<Preferences>,
    notice: String,
    logo: Option<egui::TextureHandle>,
    library: catalog::Browser,
    profiles: Option<profiles::Picker>,
    devices: BTreeMap<PathBuf, Device>,
    last: Option<PathBuf>,
    draft: form::Draft,
    preview: Option<board::Kind>,
    opening: Option<dialogs::Recording>,
    report: Option<inspector::Inspector>,
    doctor: Value,
    connection: connection::Connection,
    checking: Option<Job<Value>>,
    scan: Option<Job<sidebar::Discovery>>,
    saved: Value,
    resume: Option<String>,
    startup: Option<Instant>,
    scan_error: String,
    next: Option<Instant>,
}
impl Desktop {
    fn new(key: Option<NewKey>, initial: Option<PathBuf>) -> Self {
        let create = key.is_some();
        let mut key = key.unwrap_or_else(defaults);
        let selected = key.device.take();
        let mut desk = Self {
            startup: (!create && initial.is_none())
                .then(|| Instant::now() + Duration::from_millis(250)),
            draft: form::Draft::from(key),
            ..Default::default()
        };
        if let Some(id) = selected {
            desk.page = Page::Library;
            desk.library.focus(id);
        } else if create {
            desk.page = Page::New;
        }
        if let Some(p) = initial {
            desk.select(p)
        }
        desk
    }
    fn select(&mut self, path: PathBuf) {
        if let Page::Key(old) = &self.page
            && let Some(d) = self.devices.get_mut(old)
        {
            d.contact = None;
            d.board.lock();
            d.inspector.pause();
            d.settings = false;
            d.confirm = None;
        }
        if !self.current(&path)
            && let Some(d) = self.devices.get_mut(&path)
        {
            d.reobserve();
        }
        self.devices
            .entry(path.clone())
            .or_insert_with(|| Device::new(path.clone()));
        self.last = Some(path.clone());
        self.page = Page::Key(path);
    }
    fn current(&self, path: &Path) -> bool {
        matches!(&self.page,Page::Key(p) if p==path)
    }
    fn refresh(&mut self, ctx: &egui::Context) {
        if let Some(result) = Job::take(&mut self.scan) {
            match result {
                Err(e) => self.scan_error = e.to_string(),
                Ok(sidebar::Discovery { paths, saved }) => {
                    self.scan_error.clear();
                    match saved {
                        Ok(rows) => self.update_saved(rows),
                        Err(error) => self.scan_error = error.to_string(),
                    }
                    for d in self.devices.values_mut() {
                        d.present = false;
                    }
                    for p in paths {
                        self.devices
                            .entry(p.clone())
                            .or_insert_with(|| Device::new(p))
                            .present = true;
                    }
                }
            }
        }
        if self.scan.is_none() && self.next.is_none_or(|t| t <= Instant::now()) {
            self.scan = Some(Job::spawn(ctx, sidebar::discover));
            let interval = Duration::from_secs(1);
            self.next = Some(Instant::now() + interval);
        }
        if let Some(t) = self.next {
            wake_after(ctx, t.saturating_duration_since(Instant::now()));
        }
        if let Some(check) = Job::take(&mut self.checking) {
            self.doctor = check.unwrap_or_else(|e| json!({"diagnosis":e.to_string()}));
        }
        if self.checking.is_none() && self.doctor.is_null() {
            self.checking = Some(Job::spawn(ctx, || Ok(host::doctor())));
        }
        for (path, d) in &mut self.devices {
            let active = matches!(&self.page,Page::Key(p) if p==path);
            if !active
                || !ctx.input(|i| i.focused)
                || self.profiles.is_some()
                || self.settings.is_some()
                || self.connection.open
                || self.opening.is_some()
            {
                d.contact = None;
                d.confirm = None;
            }
            if !active {
                d.settings = false;
                d.board.lock();
                d.inspector.pause();
            }
            if active && self.prefs.view == View::Focus {
                d.tab = Tab::Workspace;
            }
            d.update(ctx, active);
        }
        if self.sync_running() {
            ctx.request_repaint();
        }
        if let Some(until) = self.startup {
            if matches!(self.page, Page::Focus) {
                wake_after(ctx, until.saturating_duration_since(Instant::now()));
            } else {
                self.startup = None;
            }
        }
        if let Some(p) = self.draft.poll() {
            if matches!(self.page, Page::New) {
                self.select(p.clone());
                if let Some(view) = self.prefs.start {
                    self.prefs.view = view;
                }
            }
            let d = self
                .devices
                .entry(p.clone())
                .or_insert_with(|| Device::new(p));
            d.board.pico = self.draft.pico;
        }
        if let Some(id) = self.draft.created.take()
            && matches!(self.page, Page::New)
        {
            self.library.focus(id);
            self.page = Page::Library;
        }
        if !matches!(self.page, Page::Report)
            && let Some(view) = &mut self.report
        {
            view.pause();
        }
        self.settings(ctx);
        self.connection.show(ctx, &mut self.doctor);
        if let Some(dialog) = self.opening.as_mut() {
            if let Some(report) = dialog.show(ctx) {
                self.report = Some(report);
                self.page = Page::Report;
                self.opening = None;
            } else if dialog.closed {
                self.opening = None;
            }
        }
    }
    fn sidebar(&mut self, ui: &mut Ui, r: Rect) {
        fill(ui, r, SIDE);
        let actions = inset(r, 12.);
        let head = row(actions, 12., 34.);
        icon(ui, head.left_center() + vec2(16., 0.), Icon::Mark, BLUE);
        label(ui, rest(head, 36.), "Virtual keys", mono(), BLUE);
        if tool(ui, tail(head, 32.), "Create virtual key", Icon::Add).clicked() {
            self.page = Page::New;
        }
        let mut list = child(ui, "keys", row(r, 56., r.height() - 166.));
        egui::ScrollArea::vertical().show(&mut list, |ui| {
            self.key_list(ui);
            ui.add_space(14.);
            let edge = band(ui, 1.);
            line(ui, inset(edge, 12.));
            ui.add_space(12.);
            let on_key = matches!(self.page, Page::Key(_));
            for (name, glyph, target) in [
                ("Key settings", Icon::Settings, Some(Tab::Build)),
                ("Tests", Icon::Test, Some(Tab::Tests)),
                ("Recordings", Icon::Folder, None),
                ("Library", Icon::Profiles, None),
            ] {
                if target.is_some() && !on_key {
                    continue;
                }
                let a = inset(band(ui, 40.), 12.);
                let res = click(ui, a, name, name);
                if res.hovered() {
                    ui.painter().rect_filled(a, 7, tone(ui, RAISED));
                }
                if res.has_focus() {
                    outline(ui, a, BLUE);
                }
                icon(ui, a.left_center() + vec2(18., 0.), glyph, SUB);
                label(
                    ui,
                    rest(a, 40.),
                    name,
                    body(),
                    if res.hovered() { INK } else { SUB },
                );
                if res.clicked() {
                    if let Some(tab) = target {
                        if let Page::Key(p) = &self.page
                            && let Some(key) = self.devices.get_mut(p)
                        {
                            key.board.lock();
                            key.contact = None;
                            if tab == Tab::Build {
                                key.settings = true;
                            } else {
                                key.tab = tab;
                            }
                        }
                    } else if glyph == Icon::Folder {
                        self.opening = Some(Default::default());
                    } else {
                        if on_key && let Some(id) = self.selected_id().map(str::to_owned) {
                            self.library.focus(id);
                        }
                        self.page = Page::Library;
                    }
                }
            }
            if self.report.is_some() {
                let a = band(ui, 38.);
                if link(ui, inset(a, 20.), "Recorded session") {
                    self.page = Page::Report;
                }
            }
            if !self.scan_error.is_empty() {
                ui.colored_label(tone(ui, BAD), &self.scan_error);
            }
        });
        let usb = inset(footer(r, 106.), 14.);
        line(ui, row(r, 0., r.height() - 106.));
        if let Some(key) = self.last.as_ref().and_then(|path| self.devices.get(path)) {
            icon(
                ui,
                usb.left_top() + vec2(8., 23.),
                shell::engine(&key.status),
                SUB,
            );
            label(
                ui,
                rest(row(usb, 10., 26.), 24.),
                format!("{} backend", backend(&key.status)),
                body(),
                INK,
            );
            let (name, color) = if key.active() && key.status["fault"] != true {
                ("Worker running", GOOD)
            } else {
                key.state().caption()
            };
            badge(ui, rest(row(usb, 33., 22.), 24.), color, name);
        } else {
            label(ui, row(usb, 14., 34.), "Host connection", body(), INK);
        }
        let a = row(usb, 62., 30.);
        icon(ui, a.left_center() + vec2(8., 0.), Icon::Usb, BLUE);
        label(ui, rest(a, 24.), "USB/IP diagnostics", small(), BLUE);
        let check = click(ui, a, "usb", "USB/IP diagnostics");
        if check.has_focus() {
            outline(ui, a, BLUE);
        }
        if check.clicked() {
            self.check_usb(ui.ctx());
        }
        vertical(ui, r);
    }
    fn show(&mut self, ui: &mut Ui) {
        let content = self.shell(ui);
        if matches!(self.page, Page::Key(_)) && self.prefs.view == View::Focus {
            self.focus_keys(ui, content);
        }
        match &self.page {
            Page::Focus if self.startup.is_some() => {
                board::dots(ui, content, self.prefs.grid);
            }
            Page::Focus => self.empty_focus(ui, content),
            Page::Library => {
                let mut area = child(ui, "library", inset(content.shrink(16.), 8.));
                if let Some(p) = egui::ScrollArea::vertical()
                    .show(&mut area, |ui| self.library.show(ui))
                    .inner
                {
                    self.select(p)
                } else if let Some(picker) = self.library.profiles.take() {
                    self.profiles = Some(picker);
                } else if let Some(draft) = self.library.draft.take()
                    && !self.draft.busy()
                {
                    self.draft = draft;
                    self.page = Page::New;
                }
            }
            Page::New => {
                if let Some(key) = self
                    .last
                    .as_ref()
                    .and_then(|path| self.devices.get_mut(path))
                {
                    let mut back = child(ui, "background", content);
                    back.disable();
                    let mut prefs = self.prefs;
                    prefs.view = View::Focus;
                    let previous = key.tab;
                    focus::show(&mut back, key, content, prefs, false);
                    key.tab = previous;
                } else {
                    let mut back = child(ui, "background", content);
                    back.disable();
                    self.empty_focus(&mut back, content);
                }
                ui.painter().rect_filled(
                    content,
                    0,
                    egui::Color32::from_rgba_unmultiplied(11, 15, 21, 112),
                );
                if self.draft.show(ui, content, &self.doctor, self.prefs.pico) {
                    if let Some(d) = self.running() {
                        self.select(d.path.clone());
                    } else {
                        self.draft = form::Draft::new_key(self.prefs);
                        self.page = Page::Focus;
                    }
                } else if let Some(kind) = self.draft.browse.take() {
                    if kind == library::Kind::Profile {
                        self.profiles = Some(profiles::Picker::list(ui.ctx()));
                    } else {
                        self.library.browse(kind);
                        self.page = Page::Library;
                    }
                }
            }
            Page::Key(p) => {
                let shortcuts = self.shortcuts(ui.ctx());
                if let Some(key) = self.devices.get_mut(p) {
                    key.inspector.density(self.prefs.compact);
                    let mut area = child(ui, (p, key.status["session"].as_str()), content);
                    let switch_hint = format!("{} · Switch key", key.name());
                    let heading;
                    if self.prefs.view == View::Timeline {
                        let head = row(content, 0., 68.);
                        line(&area, head);
                        let bar = inset(row(head, 16., 35.), 24.);
                        heading = workspace::heading(
                            &area,
                            key,
                            cell(bar, 0., (bar.width() - 675.).clamp(124., 320.)),
                            strong(22.),
                        );
                        vertical(
                            &area,
                            cell(bar.shrink2(vec2(0., 8.)), heading.width() + 16., 1.),
                        );
                        workspace::connection(&area, key, cell(bar, heading.width() + 35., 326.));
                        let waiting = key.state() == State::Waiting;
                        let owner = key.status["controller"]
                            .as_str()
                            .map(|name| format!("Input held by {name}"));
                        let info = owner.as_deref().unwrap_or(if waiting {
                            "Awaiting input · Read only"
                        } else if key.status["record"].is_string() && key.active() {
                            "Recording · Read only"
                        } else {
                            "Read only"
                        });
                        let actions = tail(bar, 270.);
                        if button(
                            &mut area,
                            tail(actions, 133.),
                            "Open recording",
                            Icon::Folder,
                        )
                        .clicked()
                        {
                            self.opening = Some(Default::default());
                        }
                        if bar.width() > 980. {
                            right(
                                &area,
                                cell(bar, 0., bar.width() - 287.),
                                info,
                                if waiting { AMBER } else { SUB },
                            );
                        }
                        let monitor = key.inspector.review(&mut child(
                            &mut area,
                            "review",
                            below(content, 68.),
                        ));
                        let live = if let Some(view) = monitor {
                            let scene = row(view, 0., view.height() - 56.);
                            if key.status["bootloader"] == true && key.inspector.following() {
                                header(&area, scene, "RP2350 · BOOTSEL");
                            } else {
                                key.inspector.monitor(
                                    &area,
                                    scene,
                                    board::display_model(&key.status),
                                    key.board.pico.unwrap_or(self.prefs.pico),
                                    key.screen.as_ref(),
                                    self.prefs.grid,
                                );
                            }
                            let a = inset(footer(view, 56.), 14.);
                            label(
                                &area,
                                cell(a, 0., a.width() - 140.),
                                if a.width() >= 300. {
                                    info
                                } else if waiting {
                                    "Waiting"
                                } else {
                                    "Read only"
                                },
                                small(),
                                if waiting { AMBER } else { SUB },
                            );
                            tail(a.shrink2(vec2(0., 10.)), 133.)
                        } else {
                            cell(actions, 0., 129.)
                        };
                        if control(&mut area, live, "Return to live", Icon::Focus, PRIMARY)
                            .clicked()
                        {
                            self.switch_view(View::Focus);
                        }
                    } else {
                        let (switch, title) =
                            workspace::show(&mut area, key, content, self.prefs, shortcuts);
                        heading = title;
                        if switch {
                            let tab = key.tab;
                            self.switch_view(View::Workbench);
                            if let Some(d) =
                                self.last.as_ref().and_then(|p| self.devices.get_mut(p))
                            {
                                d.tab = tab;
                            }
                        }
                    }
                    self.key_settings(ui.ctx());
                    let pick = click(ui, heading, "switch-device", "Switch key")
                        .on_hover_text(switch_hint);
                    if pick.has_focus() {
                        outline(ui, heading, BLUE);
                    }
                    egui::Popup::menu(&pick).show(|ui| {
                        ui.set_width(245.);
                        egui::ScrollArea::vertical()
                            .max_height(380.)
                            .show(ui, |ui| {
                                ui.set_width(245.);
                                self.key_list(ui);
                            });
                    });
                }
            }
            Page::Report => {
                if let Some(view) = &mut self.report {
                    view.density(self.prefs.compact);
                    view.show(&mut child(ui, "recording", content));
                }
            }
        }
        self.profile_picker(ui.ctx());
    }
}
impl eframe::App for Desktop {
    fn on_exit(&mut self, _: Option<&eframe::glow::Context>) {
        self.connection.shutdown();
        if let Some(id) = self.selected_id()
            && let Err(e) = library::root().and_then(|root| sidebar::remember(&root, id))
        {
            eprintln!("rsk-emu: could not remember selected device: {e}");
        }
    }

    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        let previous = self.prefs.view;
        self.refresh(ctx);
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(ctx.style().visuals.panel_fill))
            .show(ctx, |ui| self.show(ui));
        if self.prefs.view != previous {
            self.save_settings();
        }
    }
}
