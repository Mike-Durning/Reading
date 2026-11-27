use super::{View, formatting};
use crate::app::Command;

pub(super) fn show(ui: &mut egui::Ui, view: &View<'_>, commands: &mut Vec<Command>) {
    ui.heading("Library & focus");
    let mut preferences = view.preferences.clone();
    let changed = ui
        .checkbox(&mut preferences.auto_hide, "Hide controls while reading")
        .changed()
        | ui.checkbox(
            &mut preferences.compress_new,
            "Compress new document copies",
        )
        .changed();
    if changed {
        commands.push(Command::Preferences(preferences));
    }
    let stored: u64 = view.documents.iter().map(|d| d.payload_bytes).sum();
    let raw: u64 = view
        .documents
        .iter()
        .map(|d| d.source_bytes + d.text_bytes)
        .sum();
    ui.label(format!(
        "{} documents · {} stored",
        view.documents.len(),
        formatting::bytes(stored)
    ));
    if raw > stored {
        ui.small(format!(
            "{} saved by compression",
            formatting::bytes(raw - stored)
        ));
    }
    ui.horizontal(|ui| {
        let enabled = !view.busy && !view.documents.is_empty();
        if ui
            .add_enabled(enabled, egui::Button::new("Compress all"))
            .clicked()
        {
            commands.push(Command::Compress(
                view.documents.iter().map(|d| d.id.clone()).collect(),
                true,
            ));
        }
        if ui
            .add_enabled(enabled, egui::Button::new("Uncompress all"))
            .clicked()
        {
            commands.push(Command::Compress(
                view.documents.iter().map(|d| d.id.clone()).collect(),
                false,
            ));
        }
    });
    ui.small("Library location");
    ui.label(egui::RichText::new(view.root.display().to_string()).small())
        .on_hover_text(
            "Source copies, extracted text, font copies, progress, and history are kept here.",
        );
    if let Some(document) = view.active {
        ui.separator();
        ui.strong(&document.title);
        ui.small(format!(
            "{} · {} words",
            document.original_name, document.total_words
        ));
        ui.small(format!(
            "Added {}",
            formatting::date(Some(document.added_at))
        ));
        ui.small(format!(
            "Last opened {}",
            formatting::date(document.last_opened_at)
        ));
        ui.small(format!(
            "Source: {} · Stored: {}",
            formatting::bytes(document.source_bytes),
            formatting::bytes(document.payload_bytes)
        ));
    }
}
