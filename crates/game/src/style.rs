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
    /// Body text: brighter than egui's default grey, for legibility.
    pub text: Color32,
    pub bubble: Color32,
    // Pixel art
    /// Dark outline around sprites and tiles.
    pub outline: Color32,
    pub gold: Color32,
    pub ember: Color32,
    pub night: Color32,
    pub plum: Color32,
    pub parchment: Color32,
    /// Cabinet room: panelled wall, table wood and chair leather.
    pub wall: Color32,
    pub wall_dark: Color32,
    pub wood: Color32,
    pub wood_dark: Color32,
    pub leather: Color32,
    /// The dilemma folder and the option slips on the desk.
    pub manila: Color32,
    pub manila_dark: Color32,
    /// Dark text on paper, and its green and red for good and bad changes.
    pub ink: Color32,
    pub ink_good: Color32,
    pub ink_bad: Color32,
    /// Red rubber-stamp ink.
    pub stamp: Color32,
    /// The chronicle notebook: its faint blue rules, red margin line and
    /// the blue-black ink of the "because of" notes.
    pub rule: Color32,
    pub margin: Color32,
    pub ink_echo: Color32,
    /// The newspaper the report card is printed on, and its faded grey ink
    /// for bylines and asides.
    pub newsprint: Color32,
    pub ink_faded: Color32,
    /// Party colours on election charts: yours first, then the opposition
    /// in content order (colours repeat past the end).
    pub parties: [Color32; 5],
    /// Street portraits (voices from the street): skin tones, hair and
    /// clothes, mixed per person.
    pub skin: [Color32; 5],
    pub hair: [Color32; 5],
    pub clothes: [Color32; 6],
    /// The "worried" quote card, between good and bad ink.
    pub ink_worried: Color32,
}

impl Palette {
    pub(crate) const STANDARD: Palette = Palette {
        accent: Color32::from_rgb(214, 170, 92),
        good: Color32::from_rgb(110, 190, 120),
        bad: Color32::from_rgb(220, 100, 90),
        muted: Color32::from_rgb(172, 174, 186),
        echo: Color32::from_rgb(150, 170, 220),
        card: Color32::from_rgb(34, 36, 44),
        text: Color32::from_rgb(226, 226, 232),
        bubble: Color32::from_rgb(48, 51, 62),
        outline: Color32::from_rgb(28, 22, 34),
        gold: Color32::from_rgb(247, 196, 106),
        ember: Color32::from_rgb(242, 154, 85),
        night: Color32::from_rgb(20, 15, 38),
        plum: Color32::from_rgb(46, 27, 74),
        parchment: Color32::from_rgb(242, 230, 208),
        wall: Color32::from_rgb(44, 38, 52),
        wall_dark: Color32::from_rgb(36, 30, 42),
        wood: Color32::from_rgb(122, 78, 48),
        wood_dark: Color32::from_rgb(84, 52, 34),
        leather: Color32::from_rgb(104, 40, 44),
        manila: Color32::from_rgb(196, 160, 98),
        manila_dark: Color32::from_rgb(142, 108, 62),
        ink: Color32::from_rgb(40, 32, 30),
        ink_good: Color32::from_rgb(30, 104, 52),
        ink_bad: Color32::from_rgb(160, 40, 32),
        stamp: Color32::from_rgb(178, 44, 40),
        rule: Color32::from_rgb(176, 196, 214),
        margin: Color32::from_rgb(214, 120, 110),
        ink_echo: Color32::from_rgb(40, 66, 130),
        newsprint: Color32::from_rgb(236, 231, 218),
        ink_faded: Color32::from_rgb(96, 90, 86),
        parties: [
            Color32::from_rgb(247, 196, 106),
            Color32::from_rgb(214, 96, 110),
            Color32::from_rgb(96, 150, 220),
            Color32::from_rgb(150, 176, 78),
            Color32::from_rgb(110, 206, 176),
        ],
        skin: [
            Color32::from_rgb(246, 214, 182),
            Color32::from_rgb(226, 178, 138),
            Color32::from_rgb(190, 134, 94),
            Color32::from_rgb(142, 94, 62),
            Color32::from_rgb(98, 64, 44),
        ],
        hair: [
            Color32::from_rgb(40, 30, 28),
            Color32::from_rgb(96, 60, 34),
            Color32::from_rgb(196, 150, 80),
            Color32::from_rgb(150, 60, 34),
            Color32::from_rgb(176, 176, 180),
        ],
        clothes: [
            Color32::from_rgb(64, 96, 150),
            Color32::from_rgb(104, 40, 44),
            Color32::from_rgb(70, 110, 72),
            Color32::from_rgb(196, 160, 98),
            Color32::from_rgb(92, 84, 110),
            Color32::from_rgb(178, 96, 60),
        ],
        ink_worried: Color32::from_rgb(150, 100, 20),
    };

    /// Hook for the colourblind option (#63): good/bad become blue/orange,
    /// which stay distinct under the common red-green deficiencies. Not yet
    /// selectable in the UI.
    #[allow(dead_code)]
    pub(crate) const COLOURBLIND: Palette = Palette {
        good: Color32::from_rgb(90, 160, 230),
        bad: Color32::from_rgb(235, 150, 50),
        ink_good: Color32::from_rgb(30, 84, 160),
        ink_bad: Color32::from_rgb(160, 84, 10),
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
    let mut v = egui::Visuals::dark();
    // egui's default dark text is a mid grey; playtesters found it hard to
    // read. Brighten plain text, and buttons' labels a touch more.
    v.widgets.noninteractive.fg_stroke.color = PALETTE.text;
    v.widgets.inactive.fg_stroke.color = PALETTE.text;
    v.widgets.hovered.fg_stroke.color = Color32::WHITE;
    v.widgets.active.fg_stroke.color = Color32::WHITE;
    ctx.set_visuals(v);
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
