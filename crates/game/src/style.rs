//! Colours and global egui styling.

use eframe::egui::{self, Color32, Vec2};

pub(crate) const ACCENT: Color32 = Color32::from_rgb(214, 170, 92);
pub(crate) const GOOD: Color32 = Color32::from_rgb(110, 190, 120);
pub(crate) const BAD: Color32 = Color32::from_rgb(220, 100, 90);
pub(crate) const MUTED: Color32 = Color32::from_rgb(150, 150, 160);
pub(crate) const ECHO: Color32 = Color32::from_rgb(150, 170, 220);
pub(crate) const CARD: Color32 = Color32::from_rgb(34, 36, 44);
pub(crate) const BUBBLE: Color32 = Color32::from_rgb(48, 51, 62);

pub(crate) fn setup_style(ctx: &egui::Context) {
    ctx.set_visuals(egui::Visuals::dark());
    ctx.global_style_mut(|s| {
        s.spacing.item_spacing = Vec2::new(8.0, 6.0);
        s.spacing.button_padding = Vec2::new(14.0, 8.0);
    });
}
