use super::{State, Tab, View, formatting, history, theme};
use crate::app::Command;

pub(super) fn show(
    ui: &mut egui::Ui,
    view: &View<'_>,
    state: &mut State,
    commands: &mut Vec<Command>,
) {
    ui.heading("Your shelf");
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.selectable_value(&mut state.tab, Tab::Library, "Library");
        ui.selectable_value(&mut state.tab, Tab::Recent, "Recent");
        ui.selectable_value(&mut state.tab, Tab::History, "History");
    });
    ui.add(
        egui::TextEdit::singleline(&mut state.search)
            .hint_text("Search your library…")
            .desired_width(f32::INFINITY),
    );
    ui.separator();
    if state.tab == Tab::History {
        history::show(ui, view, &state.search, commands);
        return;
    }
    let filter = state.search.to_lowercase();
    let mut documents: Vec<_> = view
        .documents
        .iter()
        .filter(|d| {
            (d.title.to_lowercase().contains(&filter)
                || d.original_name.to_lowercase().contains(&filter))
                && (state.tab != Tab::Recent || d.last_opened_at.is_some())
        })
        .collect();
    if state.tab == Tab::Library {
        documents.sort_by_key(|d| std::cmp::Reverse(d.added_at));
    }
    ui.small(if state.tab == Tab::Recent {
        "RECENTLY VIEWED"
    } else {
        "ALL DOCUMENTS"
    });
    if documents.is_empty() {
        ui.add_space(16.0);
        ui.label("A little space for your next big idea.");
        ui.small("Open a PDF, EPUB, or text file, or paste a passage.");
    }
    egui::ScrollArea::vertical()
        .id_salt("document_list")
        .show(ui, |ui| {
            for document in documents {
                let selected = view.active.is_some_and(|d| d.id == document.id);
                egui::Frame::new()
                    .fill(if selected {
                        egui::Color32::from_rgb(36, 26, 32)
                    } else {
                        egui::Color32::from_rgb(22, 23, 28)
                    })
                    .corner_radius(8)
                    .inner_margin(12)
                    .show(ui, |ui| {
                        ui.set_min_width((ui.available_width() - 4.0).max(160.0));
                        if ui
                            .add_enabled(
                                !view.busy,
                                egui::Button::new(egui::RichText::new(&document.title).strong())
                                    .selected(selected)
                                    .wrap(),
                            )
                            .clicked()
                        {
                            commands.push(Command::Open(document.id.clone()));
                        }
                        ui.small(format!(
                            "{} · {} words",
                            document.format, document.total_words
                        ));
                        let progress = if selected {
                            view.reader.progress()
                        } else {
                            document.progress()
                        };
                        ui.add(
                            egui::ProgressBar::new(progress)
                                .desired_height(3.0)
                                .fill(theme::ACCENT),
                        );
                        ui.label(
                            egui::RichText::new(format!(
                                "Added {}",
                                formatting::date(Some(document.added_at))
                            ))
                            .small()
                            .color(theme::MUTED),
                        );
                        ui.label(
                            egui::RichText::new(format!(
                                "Opened {}",
                                formatting::date(document.last_opened_at)
                            ))
                            .small()
                            .color(theme::MUTED),
                        );
                        ui.horizontal_wrapped(|ui| {
                            ui.small(formatting::bytes(document.payload_bytes));
                            let label = if document.compressed {
                                "Uncompress"
                            } else {
                                "Compress"
                            };
                            if ui
                                .add_enabled(!view.busy, egui::Button::new(label).small())
                                .clicked()
                            {
                                commands.push(Command::Compress(
                                    vec![document.id.clone()],
                                    !document.compressed,
                                ));
                            }
                        });
                    });
                ui.add_space(8.0);
            }
        });
}
