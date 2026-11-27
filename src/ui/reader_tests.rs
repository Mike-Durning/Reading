use super::{View, reader};
use crate::{
    model::{Preferences, ReaderSettings},
    reading::Reader,
    test_support,
};

#[test]
fn measured_focal_letter_stays_centered_across_fonts_words_sizes_and_zoom() {
    let context = egui::Context::default();
    for zoom in [1.0, 1.25, 1.5, 2.0] {
        context.set_zoom_factor(zoom);
        let _ = context.run_ui(Default::default(), |ui| {
            for family in [egui::FontFamily::Monospace, egui::FontFamily::Proportional] {
                for size in [24.0, 64.0, 120.0] {
                    for word in [
                        "I",
                        "hello",
                        "punctuation!",
                        "\"café",
                        "de\u{301}ja",
                        "Привет",
                    ] {
                        let word = crate::reading::Word::new(word);
                        let layout = reader::layout(
                            ui.painter(),
                            word.parts(),
                            egui::FontId::new(size, family.clone()),
                            1.0,
                        );
                        let center = egui::pos2(640.0, 410.0);
                        let origin = reader::origin(center, layout.focus.size());
                        assert!((origin.x + layout.focus.size().x * 0.5 - center.x).abs() < 0.001);
                        assert!(layout.focus.size().x > 0.0);
                        assert!(layout.before.size().x.is_finite());
                        assert!(layout.after.size().x.is_finite());
                    }
                }
            }
        });
    }
    assert_eq!(
        reader::family("missing", false),
        egui::FontFamily::Monospace
    );
}

#[test]
fn hidden_reader_paints_only_word_text_without_controls_or_status() {
    let context = egui::Context::default();
    super::install(&context);
    let root = test_support::directory();
    let reader = Reader::new("Hello world", ReaderSettings::default(), 0, false);
    let prefs = Preferences::default();
    let mut state = super::State::default();
    let output = context.run_ui(Default::default(), |ui| {
        let view = View {
            documents: &[],
            active: None,
            reader: &reader,
            preferences: &prefs,
            fonts: &[],
            status: "THIS STATUS MUST BE HIDDEN",
            busy: false,
            now: 3.0,
            frame_seconds: 1.0 / 60.0,
            font_available: true,
            root: root.path(),
        };
        assert!(super::render(ui, view, &mut state, true).is_empty());
    });
    let text: String = output
        .shapes
        .iter()
        .filter_map(|clipped| {
            if let egui::Shape::Text(shape) = &clipped.shape {
                Some(shape.galley.job.text.as_str())
            } else {
                None
            }
        })
        .collect();
    assert_eq!(text, "Hello");
}
