use super::{State, View, theme};
use crate::app::Command;

pub(super) fn show(
    ui: &mut egui::Ui,
    view: &View<'_>,
    state: &mut State,
    commands: &mut Vec<Command>,
) {
    egui::Panel::top("header")
        .frame(theme::panel())
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("READING")
                        .size(18.0)
                        .strong()
                        .color(theme::ACCENT),
                );
                ui.separator();
                if ui.selectable_label(state.sidebar, "Library").clicked() {
                    state.sidebar = !state.sidebar;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .button(if state.fullscreen {
                            "Windowed"
                        } else {
                            "Fullscreen"
                        })
                        .on_hover_text("F11")
                        .clicked()
                    {
                        commands.push(Command::Fullscreen);
                    }
                    if ui.button("Settings").clicked() {
                        commands.push(Command::SettingsDialog);
                    }
                    if ui.button("Font").clicked() {
                        commands.push(Command::FontDialog);
                    }
                    if ui
                        .add_enabled(!view.busy, theme::button("Open"))
                        .on_hover_text("Ctrl+O · PDF, EPUB, TXT")
                        .clicked()
                    {
                        commands.push(Command::Import);
                    }
                    if ui
                        .add_enabled(!view.busy, egui::Button::new("Paste"))
                        .clicked()
                    {
                        commands.push(Command::Paste);
                    }
                    let title = view
                        .active
                        .map(|d| d.title.as_str())
                        .unwrap_or("Your personal reading desk");
                    ui.add(
                        egui::Label::new(egui::RichText::new(title).color(theme::MUTED)).truncate(),
                    );
                });
            });
        });
}
