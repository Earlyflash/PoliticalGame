//! The shared palette and global egui styling.
//!
//! Every colour the front-end paints, UI chrome and pixel art alike, should
//! come from a [`Palette`], so the game reads as one set and a colourblind
//! variant can swap colours in one place (see `docs/ART.md`).

use eframe::egui::{self, Color32, Vec2};

/// Named colours. Art and UI pick from these rather than hard-coding RGB.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Palette {
    // UI chrome
    pub accent: Color32,
    pub good: Color32,
    pub bad: Color32,
    pub muted: Color32,
    pub echo: Color32,
    pub card: Color32,
    pub bubble: Color32,
    // Pixel art
    /// Dark outline around sprites and tiles.
    pub outline: Color32,
    pub gold: Color32,
    pub ember: Color32,
    pub night: Color32,
    pub plum: Color32,
    pub parchment: Color32,
}

impl Palette {
    pub(crate) const STANDARD: Palette = Palette {
        accent: Color32::from_rgb(214, 170, 92),
        good: Color32::from_rgb(110, 190, 120),
        bad: Color32::from_rgb(220, 100, 90),
        muted: Color32::from_rgb(150, 150, 160),
        echo: Color32::from_rgb(150, 170, 220),
        card: Color32::from_rgb(34, 36, 44),
        bubble: Color32::from_rgb(48, 51, 62),
        outline: Color32::from_rgb(28, 22, 34),
        gold: Color32::from_rgb(247, 196, 106),
        ember: Color32::from_rgb(242, 154, 85),
        night: Color32::from_rgb(20, 15, 38),
        plum: Color32::from_rgb(46, 27, 74),
        parchment: Color32::from_rgb(242, 230, 208),
    };

    /// Hook for the colourblind option (#63): good/bad become blue/orange,
    /// which stay distinct under the common red-green deficiencies. Not yet
    /// selectable in the UI.
    #[allow(dead_code)]
    pub(crate) const COLOURBLIND: Palette = Palette {
        good: Color32::from_rgb(90, 160, 230),
        bad: Color32::from_rgb(235, 150, 50),
        ..Palette::STANDARD
    };
}

/// The palette in use. Constant for now; #63 makes it a setting.
pub(crate) const PALETTE: Palette = Palette::STANDARD;

pub(crate) const ACCENT: Color32 = PALETTE.accent;
pub(crate) const GOOD: Color32 = PALETTE.good;
pub(crate) const BAD: Color32 = PALETTE.bad;
pub(crate) const MUTED: Color32 = PALETTE.muted;
pub(crate) const ECHO: Color32 = PALETTE.echo;
pub(crate) const CARD: Color32 = PALETTE.card;
pub(crate) const BUBBLE: Color32 = PALETTE.bubble;

pub(crate) fn setup_style(ctx: &egui::Context) {
    ctx.set_visuals(egui::Visuals::dark());
    ctx.global_style_mut(|s| {
        s.spacing.item_spacing = Vec2::new(8.0, 6.0);
        s.spacing.button_padding = Vec2::new(14.0, 8.0);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colourblind_variant_keeps_good_and_bad_apart() {
        let p = Palette::COLOURBLIND;
        assert_ne!(p.good, p.bad);
        assert_ne!(p.good, Palette::STANDARD.good);
        assert_eq!(p.outline, Palette::STANDARD.outline);
    }
}
