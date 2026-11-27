mod fonts;
mod formatting;
mod header;
mod history;
mod input;
mod jump;
mod library;
mod reader;
mod settings;
mod storage_settings;
mod theme;
mod timing_settings;
mod transport;
mod visibility;

use crate::{
    app::Command,
    model::{DocumentRecord, Preferences},
    reading::Reader,
    typography::FontChoice,
};
pub(crate) use theme::install;
pub(crate) use visibility::Visibility;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Tab {
    Library,
    Recent,
    History,
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Dialog {
    Settings,
    Paste,
    Jump,
    Fonts,
}

pub(crate) struct State {
    pub tab: Tab,
    pub sidebar: bool,
    pub search: String,
    pub font_search: String,
    pub dialog: Option<Dialog>,
    pub paste_text: String,
    pub paste_title: String,
    pub jump: String,
    pub visibility: Visibility,
    pub fullscreen: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            tab: Tab::Library,
            sidebar: true,
            search: String::new(),
            font_search: String::new(),
            dialog: None,
            paste_text: String::new(),
            paste_title: String::new(),
            jump: String::new(),
            visibility: Visibility::default(),
            fullscreen: false,
        }
    }
}

pub(crate) struct View<'a> {
    pub documents: &'a [DocumentRecord],
    pub active: Option<&'a DocumentRecord>,
    pub reader: &'a Reader,
    pub preferences: &'a Preferences,
    pub fonts: &'a [FontChoice],
    pub status: &'a str,
    pub busy: bool,
    pub now: f64,
    pub frame_seconds: f64,
    pub font_available: bool,
    pub root: &'a std::path::Path,
}

pub(crate) fn render(
    ui: &mut egui::Ui,
    view: View<'_>,
    state: &mut State,
    hidden: bool,
) -> Vec<Command> {
    let mut commands = Vec::new();
    let canvas = ui.max_rect();
    ui.painter().rect_filled(canvas, 0.0, egui::Color32::BLACK);
    reader::paint(ui, canvas, &view);
    if !hidden {
        header::show(ui, &view, state, &mut commands);
        transport::show(ui, &view, &mut commands);
        if state.sidebar {
            egui::Panel::left("library")
                .default_size(280.0)
                .size_range(240.0..=360.0)
                .frame(theme::panel())
                .show(ui, |ui| library::show(ui, &view, state, &mut commands));
        }
        if view.reader.words.is_empty() {
            input::welcome(ui.ctx(), view.busy, &mut commands);
        }
    } else {
        ui.ctx().set_cursor_icon(egui::CursorIcon::None);
    }
    match state.dialog {
        Some(Dialog::Settings) => settings::show(ui.ctx(), &view, state, &mut commands),
        Some(Dialog::Paste) => input::show(ui.ctx(), &view, state, &mut commands),
        Some(Dialog::Jump) => jump::show(ui.ctx(), &view, state, &mut commands),
        Some(Dialog::Fonts) => fonts::show(ui.ctx(), &view, state, &mut commands),
        None => {}
    }
    commands
}

#[cfg(test)]
mod reader_tests;
