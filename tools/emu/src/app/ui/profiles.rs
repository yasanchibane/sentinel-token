// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

use super::*;
use editor::{Editor, Preview};

#[derive(Clone)]
enum Source {
    Local(String),
    Blank,
    Template(&'static str),
}
impl Source {
    fn load(&self) -> Result<Editor> {
        match self {
            Self::Local(id) => Editor::library(id),
            Self::Blank => Editor::load(None),
            Self::Template(id) => Editor::load(Some(Path::new(&format!("@{id}")))),
        }
    }
}
struct Entry {
    name: String,
    source: Source,
    preview: Preview,
}
fn entries() -> Result<Vec<Entry>> {
    let data = library::commands::list(library::Kind::Profile)?;
    let mut list = Vec::new();
    for row in data.as_array().context("Missing profile list")? {
        let id = row["id"].as_str().context("Missing profile ID")?;
        let source = Source::Local(id.into());
        let name = row["name"].as_str().unwrap_or(id).to_owned();
        let preview = source
            .load()
            .with_context(|| format!("Cannot read {name}"))?
            .preview();
        list.push(Entry {
            name,
            source,
            preview,
        });
    }
    for template in profile::TEMPLATES {
        let source = Source::Template(template.id);
        list.push(Entry {
            name: template.name.into(),
            preview: source.load()?.preview(),
            source,
        });
    }
    Ok(list)
}

#[derive(Default)]
pub(super) struct Picker {
    direct: bool,
    rows: Vec<Entry>,
    loading: Option<Job<Vec<Entry>>>,
    opening: Option<Job<Editor>>,
    editor: Option<Editor>,
    export: Option<usize>,
    destination: String,
    saving: Option<Job<()>>,
    message: String,
}

enum Action {
    Close,
    Manage,
    Select(usize),
    Edit(Source, bool),
    Export(usize),
}
impl Picker {
    pub fn list(ctx: &egui::Context) -> Self {
        Self {
            loading: Some(Job::spawn(ctx, entries)),
            ..Default::default()
        }
    }
    pub fn direct(ctx: &egui::Context, id: Option<String>) -> Self {
        let source = id.map_or(Source::Blank, Source::Local);
        Self {
            direct: true,
            opening: Some(Job::spawn(ctx, move || source.load())),
            ..Default::default()
        }
    }
    fn rows(&self, ui: &mut Ui, selecting: bool) -> Option<Action> {
        let mut action = None;
        for (personal, title) in [(true, "Your profiles"), (false, "Built-in templates")] {
            let subset = self
                .rows
                .iter()
                .enumerate()
                .filter(|(_, r)| matches!(r.source, Source::Local(_)) == personal);
            let mut first = true;
            for (index, entry) in subset {
                if first {
                    let head = band(ui, 34.);
                    label(ui, head, title, strong(15.), INK);
                    first = false;
                }
                let rect = band(ui, 68.);
                let mut area = child(ui, index, rect);
                let ui = &mut area;
                let actions = tail(rect.shrink2(vec2(0., 17.)), 298.);
                let info = cell(rect, 0., rect.width() - 310.);
                let res = click(ui, info, index, "Review profile");
                if res.hovered() || res.has_focus() {
                    ui.painter().rect_filled(info, 7, tone(ui, HEAD));
                }
                if res.clicked() {
                    action = Some(Action::Edit(entry.source.clone(), true));
                }
                icon(
                    ui,
                    info.left_center() + vec2(16., 0.),
                    if entry.preview.display {
                        Icon::Display
                    } else {
                        Icon::Board
                    },
                    BLUE,
                );
                let text = rest(info, 38.);
                label(ui, row(text, 9., 24.), &entry.name, strong(14.), INK);
                label(ui, row(text, 33., 24.), &entry.preview.label, small(), SUB);
                res.on_hover_text(format!("{}\n{}", entry.name, entry.preview.summary));
                if button(
                    ui,
                    cell(actions, 0., 94.),
                    if personal { "Edit" } else { "Edit a copy" },
                    Icon::None,
                )
                .clicked()
                {
                    action = Some(Action::Edit(entry.source.clone(), false));
                }
                if button(ui, cell(actions, 101., 84.), "Export", Icon::Down).clicked() {
                    action = Some(Action::Export(index));
                }
                if button(
                    ui,
                    tail(actions, 106.),
                    if selecting { "Select" } else { "New key" },
                    Icon::Arrow,
                )
                .clicked()
                {
                    action = Some(Action::Select(index));
                }
                line(ui, rect);
            }
        }
        action
    }

    fn show(&mut self, ctx: &egui::Context, selecting: bool) -> Option<Action> {
        if let Some(result) = Job::take(&mut self.loading) {
            match result {
                Ok(rows) => self.rows = rows,
                Err(e) => self.message = format!("{e:#}"),
            }
        }
        if let Some(result) = Job::take(&mut self.opening) {
            match result {
                Ok(editor) => self.editor = Some(editor),
                Err(e) => self.message = format!("{e:#}"),
            }
        }
        if let Some(result) = Job::take(&mut self.saving) {
            match result {
                Ok(()) => {
                    self.message = "Profile exported".into();
                    self.export = None;
                }
                Err(e) => self.message = format!("{e:#}"),
            }
        }
        if let Some(editor) = &mut self.editor {
            if !editor.show(ctx, &mut String::new()) {
                if self.direct {
                    return Some(Action::Close);
                }
                *self = Self::list(ctx);
            }
            return None;
        }
        let mut action = None;
        let modal = dialog(ctx, "profiles").show(ctx, |ui| {
            ui.set_width(736.);
            if self.saving.is_some() {
                ui.disable();
            }
            if modal_title(ui, "Profiles") {
                action = Some(Action::Close);
            }
            ui.add_space(10.);
            ui.weak("Named profiles save locally. Export a TOML file to use one elsewhere.");
            ui.add_space(8.);
            if self.loading.is_some() || self.opening.is_some() {
                ui.weak("Opening profiles…");
            } else if let Some(index) = self.export {
                ui.strong(&self.rows[index].name);
                let r = band(ui, 36.);
                input(
                    ui,
                    cell(r, 0., r.width() - 235.),
                    &mut self.destination,
                    "Path to a new .toml file",
                );
                if button(ui, cell(r, r.width() - 225., 85.), "Back", Icon::Back).clicked() {
                    self.export = None;
                }
                if control(ui, tail(r, 130.), "Export .toml", Icon::Down, PRIMARY).clicked() {
                    let source = self.rows[index].source.clone();
                    let dest = self.destination.clone();
                    self.saving = Some(Job::spawn(ctx, move || source.load()?.export(dest)));
                }
            } else {
                let selected = egui::ScrollArea::vertical()
                    .max_height((ctx.screen_rect().height() - 300.).max(200.))
                    .show(ui, |ui| self.rows(ui, selecting))
                    .inner;
                if selected.is_some() {
                    action = selected;
                }
            }
            if !self.message.is_empty() {
                ui.label(&self.message);
            }
            ui.add_space(14.);
            let r = band(ui, 36.);
            if button(ui, cell(r, 0., 158.), "Manage library", Icon::Folder).clicked() {
                action = Some(Action::Manage);
            }
            if button(
                ui,
                cell(r, r.width() - 288., 129.),
                if selecting {
                    "Back to new key"
                } else {
                    "Close"
                },
                Icon::None,
            )
            .clicked()
            {
                action = Some(Action::Close);
            }
            if control(ui, tail(r, 150.), "Create profile", Icon::Add, PRIMARY).clicked() {
                action = Some(Action::Edit(Source::Blank, false));
            }
        });
        if modal.should_close() && self.saving.is_none() {
            return Some(Action::Close);
        }
        action
    }
}

impl Desktop {
    pub(super) fn profile_picker(&mut self, ctx: &egui::Context) {
        let Some(picker) = &mut self.profiles else {
            return;
        };
        let selecting = matches!(self.page, Page::New);
        match picker.show(ctx, selecting) {
            Some(Action::Close) => self.profiles = None,
            Some(Action::Manage) => {
                self.profiles = None;
                self.library.browse(library::Kind::Profile);
                self.page = Page::Library;
            }
            Some(Action::Edit(source, review)) => {
                picker.opening = Some(Job::spawn(ctx, move || {
                    let mut e = source.load()?;
                    if review {
                        e.start_review();
                    }
                    Ok(e)
                }));
            }
            Some(Action::Export(index)) => {
                picker.message.clear();
                picker.export = Some(index);
                picker.destination.clear();
            }
            Some(Action::Select(index)) => {
                let entry = picker.rows.remove(index);
                if !selecting {
                    self.draft = form::Draft::new_key(self.prefs);
                }
                self.draft.choose_profile(
                    match &entry.source {
                        Source::Local(id) => Some(id),
                        Source::Template(id) => Some(id),
                        Source::Blank => None,
                    },
                    entry.preview,
                );
                self.profiles = None;
                self.page = Page::New;
            }
            None => (),
        }
    }
}
