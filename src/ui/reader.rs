use super::{View, theme};
use egui::{Color32, FontFamily, FontId, Pos2, Rect, epaint::Galley};
use std::sync::Arc;

pub(super) fn family(key: &str, available: bool) -> FontFamily {
    match key {
        "builtin:sans" => FontFamily::Proportional,
        "builtin:mono" => FontFamily::Monospace,
        _ if available => FontFamily::Name(key.to_owned().into()),
        _ => FontFamily::Monospace,
    }
}

pub(super) struct WordLayout {
    pub before: Arc<Galley>,
    pub focus: Arc<Galley>,
    pub after: Arc<Galley>,
}

pub(super) fn layout(
    painter: &egui::Painter,
    parts: (&str, &str, &str),
    font: FontId,
    opacity: f32,
) -> WordLayout {
    WordLayout {
        before: painter.layout_no_wrap(
            parts.0.into(),
            font.clone(),
            theme::TEXT.linear_multiply(opacity),
        ),
        focus: painter.layout_no_wrap(
            parts.1.into(),
            font.clone(),
            theme::ACCENT.linear_multiply(opacity),
        ),
        after: painter.layout_no_wrap(parts.2.into(), font, theme::TEXT.linear_multiply(opacity)),
    }
}

pub(super) fn origin(center: Pos2, focus_size: egui::Vec2) -> Pos2 {
    center - focus_size * 0.5
}

pub(super) fn paint(ui: &egui::Ui, canvas: Rect, view: &View<'_>) {
    let Some(word) = view.reader.current() else {
        return;
    };
    let settings = &view.reader.settings;
    let opacity = view.reader.opacity(view.now, view.frame_seconds);
    let mut font = FontId::new(
        settings.font_size,
        family(&settings.font, view.font_available),
    );
    let mut current = layout(ui.painter(), word.parts(), font.clone(), opacity);
    let longest_half = (current.before.size().x + current.focus.size().x * 0.5)
        .max(current.after.size().x + current.focus.size().x * 0.5);
    let available_half = (canvas.width() * 0.5 - 40.0).max(20.0);
    if longest_half > available_half {
        font.size *= available_half / longest_half;
        current = layout(ui.painter(), word.parts(), font.clone(), opacity);
    }
    let position = origin(canvas.center(), current.focus.size());
    let before = Pos2::new(position.x - current.before.size().x, position.y);
    let after = Pos2::new(position.x + current.focus.size().x, position.y);
    ui.painter().galley(before, current.before, Color32::WHITE);
    ui.painter().galley(position, current.focus, Color32::WHITE);
    let suffix_width = current.after.size().x;
    ui.painter().galley(after, current.after, Color32::WHITE);
    let radius = settings.context_words / 2;
    if radius == 0 {
        return;
    }
    let index = view.reader.position;
    let left = view.reader.words[index.saturating_sub(radius)..index]
        .iter()
        .map(|word| word.text.as_str())
        .collect::<Vec<_>>()
        .join(" ");
    let end = (index + radius + 1).min(view.reader.words.len());
    let right = view.reader.words[index + 1..end]
        .iter()
        .map(|word| word.text.as_str())
        .collect::<Vec<_>>()
        .join(" ");
    let color = theme::MUTED.linear_multiply(opacity * 0.65);
    if !left.is_empty() {
        let galley = ui
            .painter()
            .layout_no_wrap(format!("{left} "), font.clone(), color);
        ui.painter().galley(
            Pos2::new(before.x - galley.size().x, before.y),
            galley,
            color,
        );
    }
    if !right.is_empty() {
        let galley = ui
            .painter()
            .layout_no_wrap(format!(" {right}"), font, color);
        ui.painter()
            .galley(Pos2::new(after.x + suffix_width, after.y), galley, color);
    }
}
