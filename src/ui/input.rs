use super::{State, View, theme};
use crate::app::Command;

pub(super) fn welcome(context: &egui::Context, busy: bool, commands: &mut Vec<Command>) {
    egui::Area::new(egui::Id::unique("welcome"))
        .anchor(egui::Align2::CENTER_CENTER, [100.0, -25.0])
        .show(context, |ui| {
            ui.set_width(470.0);
            ui.vertical_centered(|ui| {
                ui.label(
                    egui::RichText::new("Make room\nfor reading.")
                        .size(46.0)
                        .strong(),
                );
                ui.add_space(18.0);
                ui.label(
                    egui::RichText::new("One word. One focal point. Your own pace.")
                        .color(theme::MUTED),
                );
                ui.add_space(24.0);
                ui.horizontal(|ui| {
                    if ui
                        .add_enabled(!busy, theme::button("Open a document"))
                        .clicked()
                    {
                        commands.push(Command::Import);
                    }
                    if ui
                        .add_enabled(!busy, egui::Button::new("Paste text"))
                        .clicked()
                    {
                        commands.push(Command::Paste);
                    }
                    if ui
                        .add_enabled(!busy, egui::Button::new("Try a sample"))
                        .clicked()
                    {
                        commands.push(Command::Sample);
                    }
                });
                ui.add_space(16.0);
                ui.small("PDF · EPUB · TXT     |     Everything stays on your computer");
            });
        });
}

pub(super) fn show(
    context: &egui::Context,
    view: &View<'_>,
    state: &mut State,
    commands: &mut Vec<Command>,
) {
    let mut open = true;
    egui::Window::new("Add text")
        .open(&mut open)
        .collapsible(false)
        .default_size([600.0, 430.0])
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .show(context, |ui| {
            ui.label("A passage, an article, a chapter. Make it your next read.");
            ui.add(
                egui::TextEdit::singleline(&mut state.paste_title)
                    .hint_text("Title (optional)")
                    .desired_width(f32::INFINITY),
            );
            egui::ScrollArea::vertical()
                .max_height(300.0)
                .show(ui, |ui| {
                    ui.add(
                        egui::TextEdit::multiline(&mut state.paste_text)
                            .desired_rows(12)
                            .desired_width(f32::INFINITY)
                            .hint_text("Paste your text here…"),
                    );
                });
            ui.horizontal(|ui| {
                ui.small(format!(
                    "{} words",
                    state.paste_text.split_whitespace().count()
                ));
                if ui
                    .add_enabled(
                        !view.busy && !state.paste_text.trim().is_empty(),
                        theme::button("Add to library"),
                    )
                    .clicked()
                {
                    let title = if state.paste_title.trim().is_empty() {
                        state
                            .paste_text
                            .lines()
                            .find(|l| !l.trim().is_empty())
                            .unwrap_or("Pasted text")
                            .chars()
                            .take(60)
                            .collect()
                    } else {
                        state.paste_title.trim().to_owned()
                    };
                    commands.push(Command::ApplyText(state.paste_text.clone(), title));
                }
                if ui.button("Cancel").clicked() {
                    commands.push(Command::CloseDialog);
                }
            });
        });
    if !open {
        commands.push(Command::CloseDialog);
    }
}
