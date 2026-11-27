use super::{View, formatting, theme};
use crate::{
    app::Command,
    model::{MAX_WPM, MIN_WPM},
};

pub(super) fn show(ui: &mut egui::Ui, view: &View<'_>, commands: &mut Vec<Command>) {
    let reader = view.reader;
    let loaded = !reader.words.is_empty();
    egui::Panel::bottom("transport")
        .frame(theme::panel())
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let number = if loaded { reader.position + 1 } else { 0 };
                ui.label(format!("Word {number} of {}", reader.words.len()));
                ui.label(
                    egui::RichText::new(format!("{:.1}%", reader.progress() * 100.0))
                        .color(theme::ACCENT),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let seconds = ((reader.words.len().saturating_sub(reader.position)) as f64
                        * 60.0
                        / reader.settings.wpm as f64)
                        .ceil() as u64;
                    ui.small(format!(
                        "~{} remaining",
                        formatting::duration(if reader.finished() { 0 } else { seconds })
                    ));
                });
            });
            let mut progress = reader.progress();
            let seek = ui
                .scope(|ui| {
                    ui.spacing_mut().slider_width = ui.available_width();
                    ui.add_enabled(
                        loaded,
                        egui::Slider::new(&mut progress, 0.0..=1.0)
                            .show_value(false)
                            .trailing_fill(true),
                    )
                })
                .inner;
            if seek.changed() {
                commands.push(Command::Seek(
                    (progress * reader.words.len() as f32).round() as usize,
                ));
            }
            ui.horizontal_wrapped(|ui| {
                if ui
                    .add_enabled(
                        loaded,
                        theme::button(if reader.playing() {
                            "Pause"
                        } else if reader.finished() {
                            "Read again"
                        } else {
                            "Play"
                        }),
                    )
                    .on_hover_text("Space")
                    .clicked()
                {
                    commands.push(Command::TogglePlayback);
                }
                for (label, command) in [
                    ("Previous", Command::Step(-1)),
                    ("Next", Command::Step(1)),
                    ("Stop", Command::Stop),
                    ("Restart", Command::Restart),
                    ("Jump", Command::JumpDialog),
                ] {
                    if ui.add_enabled(loaded, egui::Button::new(label)).clicked() {
                        commands.push(command);
                    }
                }
                ui.separator();
                if ui.small_button("−25").clicked() {
                    commands.push(Command::AdjustSpeed(-25));
                }
                let mut settings = reader.settings.clone();
                let mut changed = ui
                    .add(
                        egui::DragValue::new(&mut settings.wpm)
                            .range(MIN_WPM..=MAX_WPM)
                            .speed(25)
                            .suffix(" WPM"),
                    )
                    .changed();
                if ui.small_button("+25").clicked() {
                    commands.push(Command::AdjustSpeed(25));
                }
                changed |= ui
                    .add_sized(
                        [180.0, 24.0],
                        egui::Slider::new(&mut settings.wpm, MIN_WPM..=MAX_WPM)
                            .logarithmic(true)
                            .show_value(false),
                    )
                    .changed();
                if changed {
                    commands.push(Command::Settings(settings));
                }
            });
            ui.horizontal_wrapped(|ui| {
                ui.small("PACE");
                for speed in [200, 300, 600, 1_000, 3_600, 7_200, 14_400] {
                    if ui
                        .selectable_label(reader.settings.wpm == speed, speed.to_string())
                        .clicked()
                    {
                        let mut settings = reader.settings.clone();
                        settings.wpm = speed;
                        commands.push(Command::Settings(settings));
                    }
                }
                ui.separator();
                if ui.small_button(&reader.settings.font_label).clicked() {
                    commands.push(Command::FontDialog);
                }
                let mut settings = reader.settings.clone();
                if ui
                    .add(
                        egui::DragValue::new(&mut settings.font_size)
                            .range(18.0..=160.0)
                            .suffix(" pt"),
                    )
                    .changed()
                {
                    commands.push(Command::Settings(settings));
                }
                let mut prefs = view.preferences.clone();
                if ui
                    .checkbox(&mut prefs.auto_hide, "Auto-hide controls")
                    .changed()
                {
                    commands.push(Command::Preferences(prefs));
                }
                if ui.small_button("Save").on_hover_text("Ctrl+S").clicked() {
                    commands.push(Command::Save);
                }
            });
            ui.horizontal(|ui| {
                if view.busy {
                    ui.spinner();
                }
                ui.add(
                    egui::Label::new(egui::RichText::new(view.status).small().color(theme::MUTED))
                        .truncate(),
                )
                .on_hover_text(view.status);
            });
        });
}
