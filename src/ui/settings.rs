use super::{State, View, theme};
use crate::app::Command;

pub(super) fn show(
    context: &egui::Context,
    view: &View<'_>,
    _state: &mut State,
    commands: &mut Vec<Command>,
) {
    let mut open = true;
    egui::Window::new("Reading settings")
        .open(&mut open)
        .collapsible(false)
        .default_width(460.0)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .show(context, |ui| {
            egui::ScrollArea::vertical()
                .max_height(620.0)
                .show(ui, |ui| {
                    let mut settings = view.reader.settings.clone();
                    ui.heading("Display");
                    ui.horizontal(|ui| {
                        ui.label("Reading font");
                        if ui.button(&settings.font_label).clicked() {
                            commands.push(Command::FontDialog);
                        }
                    });
                    ui.add(
                        egui::Slider::new(&mut settings.font_size, 18.0..=160.0).text("Text size"),
                    );
                    ui.horizontal(|ui| {
                        ui.label("Context words");
                        for number in [1, 3, 5, 7] {
                            ui.selectable_value(
                                &mut settings.context_words,
                                number,
                                number.to_string(),
                            );
                        }
                    });
                    ui.checkbox(&mut settings.fade, "Fade between words");
                    if settings.fade {
                        ui.add(
                            egui::Slider::new(&mut settings.fade_ms, 50..=300).text("Fade (ms)"),
                        );
                        ui.small("Fades adapt to the word interval and available animation time.");
                    }
                    ui.separator();
                    super::timing_settings::show(ui, &mut settings);
                    if settings != view.reader.settings {
                        commands.push(Command::Settings(settings));
                    }
                    ui.separator();
                    super::storage_settings::show(ui, view, commands);
                    ui.separator();
                    ui.horizontal(|ui| {
                        if ui.button("Reset reading settings").clicked() {
                            commands.push(Command::Settings(Default::default()));
                        }
                        if ui.add(theme::button("Done")).clicked() {
                            commands.push(Command::CloseDialog);
                        }
                    });
                });
        });
    if !open {
        commands.push(Command::CloseDialog);
    }
}
