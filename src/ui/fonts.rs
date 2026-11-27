use super::{State, View, reader, theme};
use crate::app::Command;

pub(super) fn show(
    context: &egui::Context,
    view: &View<'_>,
    state: &mut State,
    commands: &mut Vec<Command>,
) {
    let mut open = true;
    egui::Window::new("Reading font")
        .open(&mut open)
        .collapsible(false)
        .default_width(520.0)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .show(context, |ui| {
            ui.label("Choose a face that feels comfortable.");
            ui.label(
                egui::RichText::new("Every word has a place.").font(egui::FontId::new(
                    30.0,
                    reader::family(&view.reader.settings.font, view.font_available),
                )),
            );
            ui.small(format!("Selected: {}", view.reader.settings.font_label));
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut state.font_search).hint_text("Search fonts…"),
                );
                if ui
                    .add_enabled(!view.busy, theme::button("Import TTF / OTF"))
                    .clicked()
                {
                    commands.push(Command::ImportFont);
                }
            });
            ui.separator();
            let query = state.font_search.to_lowercase();
            egui::ScrollArea::vertical()
                .id_salt("font_list")
                .max_height(340.0)
                .show(ui, |ui| {
                    for font in view
                        .fonts
                        .iter()
                        .filter(|font| font.label.to_lowercase().contains(&query))
                    {
                        if ui
                            .add_enabled(
                                !view.busy,
                                egui::Button::new(&font.label)
                                    .selected(view.reader.settings.font == font.key),
                            )
                            .clicked()
                        {
                            commands.push(Command::Font(font.clone()));
                        }
                    }
                });
            ui.small("Selected fonts are copied locally so your choice survives restarts.");
            if ui.button("Done").clicked() {
                commands.push(Command::CloseDialog);
            }
        });
    if !open {
        commands.push(Command::CloseDialog);
    }
}
