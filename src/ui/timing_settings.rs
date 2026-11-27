use crate::model::{MAX_WPM, MIN_WPM, ReaderSettings};

pub(super) fn show(ui: &mut egui::Ui, settings: &mut ReaderSettings) {
    ui.heading("Pace & pauses");
    ui.horizontal(|ui| {
        ui.label("Words per minute");
        ui.add(
            egui::DragValue::new(&mut settings.wpm)
                .range(MIN_WPM..=MAX_WPM)
                .speed(25),
        );
    });
    ui.add(
        egui::Slider::new(&mut settings.wpm, MIN_WPM..=MAX_WPM)
            .logarithmic(true)
            .show_value(false)
            .text("50–14,400"),
    );
    ui.checkbox(&mut settings.punctuation, "Pause on punctuation");
    if settings.punctuation {
        ui.add(
            egui::Slider::new(&mut settings.punctuation_multiplier, 1.0..=4.0)
                .step_by(0.5)
                .text("Sentence multiplier"),
        );
    }
    ui.add(
        egui::Slider::new(&mut settings.long_word_percent, 0.0..=50.0).text("Long-word delay (%)"),
    );
    ui.small("Adds this percentage per letter beyond 12.");
    ui.horizontal(|ui| {
        ui.label("Break every");
        ui.add(
            egui::DragValue::new(&mut settings.break_every)
                .range(0..=10_000)
                .suffix(" words"),
        );
    });
    ui.small("0 disables periodic breaks.");
    if settings.break_every > 0 {
        ui.add(egui::Slider::new(&mut settings.break_ms, 100..=2_000).text("Break (ms)"));
    }
}
