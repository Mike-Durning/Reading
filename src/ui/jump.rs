use super::{State, View, theme};
use crate::app::Command;

pub(super) fn show(
    context: &egui::Context,
    view: &View<'_>,
    state: &mut State,
    commands: &mut Vec<Command>,
) {
    let mut open = true;
    egui::Window::new("Jump to a position")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .show(context, |ui| {
            ui.label(format!(
                "Choose word 1–{} or enter a percentage.",
                view.reader.words.len()
            ));
            let input = ui.add(egui::TextEdit::singleline(&mut state.jump).hint_text("150 or 50%"));
            let enter = input.lost_focus() && context.input(|i| i.key_pressed(egui::Key::Enter));
            if ui
                .add_enabled(!view.reader.words.is_empty(), theme::button("Go"))
                .clicked()
                || enter
            {
                commands.push(Command::Jump(state.jump.clone()));
            }
            ui.separator();
            ui.horizontal(|ui| {
                for (label, position) in [
                    ("Start", "0%"),
                    ("25%", "25%"),
                    ("50%", "50%"),
                    ("75%", "75%"),
                    ("End", "100%"),
                ] {
                    if ui.button(label).clicked() {
                        commands.push(Command::Jump(position.into()));
                    }
                }
            });
        });
    if !open {
        commands.push(Command::CloseDialog);
    }
}
