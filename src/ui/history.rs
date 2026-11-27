use super::{View, formatting, theme};
use crate::app::Command;

pub(super) fn show(ui: &mut egui::Ui, view: &View<'_>, filter: &str, commands: &mut Vec<Command>) {
    ui.small("READING SESSIONS");
    let filter = filter.to_lowercase();
    let mut visits: Vec<_> = view
        .documents
        .iter()
        .filter(|d| d.title.to_lowercase().contains(&filter))
        .flat_map(|document| {
            document
                .sessions
                .iter()
                .map(move |session| (document, session))
        })
        .collect();
    visits.sort_by_key(|(_, session)| std::cmp::Reverse(session.opened_at));
    if visits.is_empty() {
        ui.label("Your reading visits will appear here.");
    }
    egui::ScrollArea::vertical()
        .id_salt("history_list")
        .show(ui, |ui| {
            for (document, session) in visits {
                ui.group(|ui| {
                    if ui
                        .add_enabled(!view.busy, egui::Button::new(&document.title).wrap())
                        .clicked()
                    {
                        commands.push(Command::Open(document.id.clone()));
                    }
                    ui.label(
                        egui::RichText::new(formatting::date(Some(session.opened_at)))
                            .small()
                            .color(theme::MUTED),
                    );
                    ui.small(format!(
                        "{} words · {} active",
                        session.words_advanced,
                        formatting::duration(session.active_ms / 1000)
                    ));
                    ui.small(format!(
                        "Word {} → {} / {}",
                        session.start_position + 1,
                        session.end_position + 1,
                        document.total_words
                    ));
                    ui.small(format!(
                        "Added {}",
                        formatting::date(Some(document.added_at))
                    ));
                    ui.small(format!(
                        "Last opened {}",
                        formatting::date(document.last_opened_at)
                    ));
                });
                ui.add_space(6.0);
            }
        });
}
