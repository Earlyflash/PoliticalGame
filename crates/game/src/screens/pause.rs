//! The pause menu: Escape during play opens it over a dimmed game.
//!
//! Resume, save, a few options, and the ways out (back to the title or to
//! the desktop, each confirmed). The game autosaves after every decision, so
//! "Save game" is reassurance rather than a necessity. #43 grows the options
//! page into the full settings screen.

use crate::style::{MUTED, PALETTE};
use crate::{LeaderApp, Screen};
use eframe::egui::{self, Align2, Color32, FontId, Key, Modifiers, Sense, Vec2, pos2, vec2};

const GOLD: Color32 = PALETTE.gold;
const PARCHMENT: Color32 = PALETTE.parchment;
const NIGHT: Color32 = PALETTE.night;
const PLUM: Color32 = PALETTE.plum;
const WIDTH: f32 = 340.0;

/// Pause-menu state. Closed by default.
#[derive(Default)]
pub(crate) struct PauseState {
    pub(crate) open: bool,
    pub(crate) page: Page,
    focus: usize,
    /// What the last "Save game" press said, shown under the menu.
    note: Option<String>,
}

#[derive(Clone, Copy, Default, PartialEq)]
pub(crate) enum Page {
    #[default]
    Main,
    Options,
    /// Asking before leaving the game.
    Confirm(Leave),
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Leave {
    Title,
    Desktop,
}

#[derive(Clone, Copy, PartialEq)]
enum Item {
    Resume,
    Save,
    Options,
    ToTitle,
    Quit,
    HiddenStats,
    Estimates,
    Chronicle,
    Timers,
    Fullscreen,
    Back,
    Confirm(Leave),
}

impl Item {
    fn label(self) -> &'static str {
        match self {
            Item::Resume => "Resume",
            Item::Save => "Save game",
            Item::Options => "Options",
            Item::ToTitle => "Return to title",
            Item::Quit => "Quit to desktop",
            Item::HiddenStats => "Hidden stats",
            Item::Estimates => "Advisor estimates",
            Item::Chronicle => "Chronicle",
            Item::Timers => "Countdown timers",
            Item::Fullscreen => "Fullscreen",
            Item::Back => "Back",
            Item::Confirm(Leave::Title) => "Yes, return to title",
            Item::Confirm(Leave::Desktop) => "Yes, quit",
        }
    }
}

fn items(page: Page) -> Vec<Item> {
    match page {
        Page::Main => vec![
            Item::Resume,
            Item::Save,
            Item::Options,
            Item::ToTitle,
            Item::Quit,
        ],
        Page::Options => vec![
            Item::HiddenStats,
            Item::Estimates,
            Item::Chronicle,
            Item::Timers,
            Item::Fullscreen,
            Item::Back,
        ],
        Page::Confirm(leave) => vec![Item::Confirm(leave), Item::Back],
    }
}

impl PauseState {
    pub(crate) fn open_at(&mut self, page: Page) {
        *self = PauseState {
            open: true,
            page,
            ..PauseState::default()
        };
    }

    fn go(&mut self, page: Page) {
        // Coming back to the main page, keep the cursor on what led away.
        self.focus = match (self.page, page) {
            (Page::Options, Page::Main) => 2,
            (Page::Confirm(Leave::Title), Page::Main) => 3,
            (Page::Confirm(Leave::Desktop), Page::Main) => 4,
            _ => 0,
        };
        self.page = page;
    }
}

impl LeaderApp {
    /// Escape handling and the menu itself. Call after the game screen so
    /// the menu draws on top.
    pub(crate) fn pause_menu(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            if !self.pause.open {
                // The pollsters' window is the inner layer: close it first.
                if self.view.phone {
                    self.view.phone = false;
                } else {
                    self.pause.open_at(Page::Main);
                }
            } else if self.pause.page == Page::Main {
                self.pause.open = false;
            } else {
                self.pause.go(Page::Main);
            }
        }
        if !self.pause.open {
            return;
        }

        let fullscreen = ctx.input(|i| i.viewport().fullscreen.unwrap_or(false));
        let list = items(self.pause.page);
        self.pause.focus = self.pause.focus.min(list.len() - 1);
        let mut chosen = None;
        ctx.input(|i| {
            if i.key_pressed(Key::ArrowDown) || i.key_pressed(Key::S) {
                self.pause.focus = (self.pause.focus + 1) % list.len();
            }
            if i.key_pressed(Key::ArrowUp) || i.key_pressed(Key::W) {
                self.pause.focus = (self.pause.focus + list.len() - 1) % list.len();
            }
            if i.key_pressed(Key::Enter) || i.key_pressed(Key::Space) {
                chosen = Some(list[self.pause.focus]);
            }
        });

        let (title, blurb) = self.pause_heading();
        let frame = egui::Frame::new()
            .fill(NIGHT)
            .stroke(egui::Stroke::new(2.0, GOLD))
            .inner_margin(egui::Margin::same(22));
        egui::Modal::new(egui::Id::unique("pause-menu"))
            .backdrop_color(Color32::from_black_alpha(170))
            .frame(frame)
            .show(&ctx, |ui| {
                ui.set_width(WIDTH);
                ui.vertical_centered(|ui| {
                    ui.label(
                        egui::RichText::new(title)
                            .font(FontId::monospace(26.0))
                            .color(GOLD),
                    );
                    ui.add_space(4.0);
                    ui.label(egui::RichText::new(blurb).size(15.0).color(MUTED));
                });
                ui.add_space(14.0);
                for (n, item) in list.iter().enumerate() {
                    let value = match item {
                        Item::HiddenStats => Some(self.view.hidden_stats),
                        Item::Estimates => Some(self.view.estimates),
                        Item::Chronicle => Some(self.view.chronicle),
                        Item::Timers => Some(!self.view.no_timers),
                        Item::Fullscreen => Some(fullscreen),
                        _ => None,
                    };
                    let resp = menu_button(ui, item.label(), value, n == self.pause.focus);
                    if resp.hovered() {
                        self.pause.focus = n;
                    }
                    if resp.clicked() {
                        chosen = Some(*item);
                    }
                    ui.add_space(6.0);
                }
                if let Some(note) = &self.pause.note {
                    ui.add_space(4.0);
                    ui.vertical_centered(|ui| {
                        ui.label(egui::RichText::new(note).size(14.0).color(PARCHMENT));
                    });
                }
                ui.add_space(4.0);
                ui.vertical_centered(|ui| {
                    ui.label(
                        egui::RichText::new("Esc to go back · Enter to choose")
                            .size(12.0)
                            .color(MUTED),
                    );
                });
            });

        if let Some(item) = chosen {
            self.pause_choose(&ctx, item, fullscreen);
        }
    }

    /// The menu's title and the line under it, for the current page.
    fn pause_heading(&self) -> (&'static str, String) {
        let game = self.game.as_ref();
        let over = game.is_none_or(|g| g.is_over());
        match self.pause.page {
            Page::Main => (
                "PAUSED",
                game.map(|g| {
                    format!(
                        "Term {}, {} {} · {} decisions taken",
                        g.term(),
                        g.content.world.game.turn_label,
                        g.turn_in_term(),
                        g.state.history.len()
                    )
                })
                .unwrap_or_default(),
            ),
            Page::Options => ("OPTIONS", "Video, audio and text size come later.".into()),
            Page::Confirm(leave) => {
                let title = match leave {
                    Leave::Title => "RETURN TO TITLE?",
                    Leave::Desktop => "QUIT TO DESKTOP?",
                };
                let blurb = if over {
                    "This government's story is over."
                } else {
                    "Your game is saved. Continue it from the title screen."
                };
                (title, blurb.into())
            }
        }
    }

    fn pause_choose(&mut self, ctx: &egui::Context, item: Item, fullscreen: bool) {
        match item {
            Item::Resume => self.pause.open = false,
            Item::Save => {
                let over = self.game.as_ref().is_none_or(|g| g.is_over());
                self.pause.note = Some(if over {
                    "The game is over; there is nothing to save.".into()
                } else if !self.saving_enabled() {
                    "Saving is off for automated runs.".into()
                } else {
                    self.autosave();
                    "Saved. It also saves after every decision.".into()
                });
            }
            Item::Options => self.pause.go(Page::Options),
            Item::ToTitle => self.pause.go(Page::Confirm(Leave::Title)),
            Item::Quit => self.pause.go(Page::Confirm(Leave::Desktop)),
            Item::HiddenStats => self.view.hidden_stats = !self.view.hidden_stats,
            Item::Estimates => self.view.estimates = !self.view.estimates,
            Item::Chronicle => self.view.chronicle = !self.view.chronicle,
            Item::Timers => self.view.no_timers = !self.view.no_timers,
            Item::Fullscreen => {
                ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(!fullscreen));
            }
            Item::Back => self.pause.go(Page::Main),
            Item::Confirm(Leave::Title) => {
                self.autosave();
                self.pause = PauseState::default();
                self.view.phone = false;
                self.screen = Screen::Title;
                self.refresh_save_slot();
                // Straight to the menu, not the "press any key" splash.
                self.title.menu_at = Some(ctx.input(|i| i.time) - 1.0);
                self.title.focus = 0;
            }
            Item::Confirm(Leave::Desktop) => {
                self.autosave();
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }
}

/// A pixel-styled menu row, like the title menu's. `value` adds an On/Off
/// switch on the right for options.
fn menu_button(
    ui: &mut egui::Ui,
    text: &str,
    value: Option<bool>,
    focused: bool,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 40.0), Sense::click());
    let on = focused || resp.hovered();
    let p = ui.painter();
    let (fill, border, ink) = if on {
        (Color32::from_rgb(58, 34, 80), GOLD, GOLD)
    } else {
        (PLUM, Color32::from_rgb(74, 34, 87), PARCHMENT)
    };
    p.rect_filled(
        rect.translate(vec2(4.0, 4.0)),
        0.0,
        Color32::from_black_alpha(140),
    );
    p.rect_filled(rect, 0.0, fill);
    p.rect_stroke(
        rect,
        0.0,
        egui::Stroke::new(2.0, border),
        egui::StrokeKind::Inside,
    );
    if on {
        let m = pos2(rect.left() + 14.0, rect.center().y);
        p.rect_filled(egui::Rect::from_center_size(m, Vec2::splat(8.0)), 0.0, GOLD);
    }
    p.text(
        pos2(rect.left() + 30.0, rect.center().y),
        Align2::LEFT_CENTER,
        text,
        FontId::proportional(18.0),
        ink,
    );
    if let Some(v) = value {
        let (word, col) = if v {
            ("ON", PALETTE.good)
        } else {
            ("OFF", MUTED)
        };
        p.text(
            pos2(rect.right() - 14.0, rect.center().y),
            Align2::RIGHT_CENTER,
            word,
            FontId::monospace(16.0),
            col,
        );
    }
    resp
}
