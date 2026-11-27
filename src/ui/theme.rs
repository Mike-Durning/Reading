use egui::{Color32, CornerRadius, Frame, Margin, Stroke, Visuals};

pub(super) const ACCENT: Color32 = Color32::from_rgb(255, 77, 96);
pub(super) const TEXT: Color32 = Color32::from_rgb(235, 233, 230);
pub(super) const MUTED: Color32 = Color32::from_rgb(135, 137, 146);
pub(super) const PANEL: Color32 = Color32::from_rgb(15, 16, 20);

pub(crate) fn install(context: &egui::Context) {
    context.set_theme(egui::ThemePreference::Dark);
    let mut style = (*context.style_of(egui::Theme::Dark)).clone();
    style.visuals = Visuals::dark();
    style.visuals.panel_fill = PANEL;
    style.visuals.window_fill = Color32::from_rgb(21, 22, 28);
    style.visuals.override_text_color = Some(TEXT);
    style.visuals.selection.bg_fill = ACCENT.linear_multiply(0.35);
    style.visuals.selection.stroke = Stroke::new(1.0, ACCENT);
    style.visuals.hyperlink_color = ACCENT;
    style.visuals.widgets.active.bg_fill = Color32::from_rgb(85, 31, 43);
    style.visuals.widgets.hovered.bg_fill = Color32::from_rgb(47, 40, 49);
    style.visuals.widgets.inactive.bg_fill = Color32::from_rgb(30, 31, 38);
    style.visuals.window_corner_radius = CornerRadius::same(14);
    style.spacing.item_spacing = egui::vec2(10.0, 10.0);
    style.spacing.button_padding = egui::vec2(12.0, 7.0);
    context.set_style_of(egui::Theme::Dark, style);
}

pub(super) fn panel() -> Frame {
    Frame::new()
        .fill(PANEL)
        .inner_margin(Margin::same(16))
        .stroke(Stroke::new(1.0, Color32::from_rgb(34, 35, 42)))
}

pub(super) fn button(label: &str) -> egui::Button<'_> {
    egui::Button::new(egui::RichText::new(label).strong())
        .fill(ACCENT)
        .stroke(Stroke::NONE)
}
