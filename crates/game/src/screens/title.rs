//! The title screen: an animated splash ("Press any key") that gives way to
//! the main menu, both over the pixel-art parliament in `title_scene`.

use super::title_scene::{self, EMBER, GOLD, NIGHT, PARCHMENT, PLUM};
use crate::LeaderApp;
use crate::save::SaveSlot;
use crate::style::{BAD, MUTED};
use eframe::egui::{self, Align2, Color32, FontId, Key, RichText, Sense, Vec2, pos2, vec2};
use std::time::Duration;

/// Seconds the splash takes to fade into the menu.
const FADE: f64 = 0.35;
/// The animation time used for `--screenshot`, so shots are byte-stable.
const SHOT_TIME: f64 = 6.0;

#[derive(Clone, Copy, PartialEq)]
enum MenuItem {
    Continue,
    NewGame,
    Quit,
}

impl LeaderApp {
    pub(crate) fn title_screen(&mut self, ui: &mut egui::Ui) {
        let Some(c) = self.content.clone() else {
            return;
        };
        let shot = self.args.screenshot.is_some();
        let now = if shot {
            SHOT_TIME
        } else {
            ui.input(|i| i.time)
        };
        if shot && !self.args.splash && self.title.menu_at.is_none() {
            self.title.menu_at = Some(f64::NEG_INFINITY);
        }
        if !shot {
            ui.ctx().request_repaint_after(Duration::from_millis(33));
        }

        // Splash: any key, click or touch opens the menu.
        let pressed_any = ui.input(|i| {
            i.pointer.any_click()
                || i.events
                    .iter()
                    .any(|e| matches!(e, egui::Event::Key { pressed: true, .. }))
        });
        if self.title.menu_at.is_none() && pressed_any {
            self.title.menu_at = Some(now);
        }
        let menu = self
            .title
            .menu_at
            .map(|at| ((now - at) / FADE).clamp(0.0, 1.0) as f32)
            .unwrap_or(0.0);
        // Ignore the key that opened the menu.
        let menu_live = self.title.menu_at.is_some_and(|at| at < now);

        let mut items = Vec::new();
        if matches!(self.save_slot, SaveSlot::Ready(_)) {
            items.push(MenuItem::Continue);
        }
        items.extend([MenuItem::NewGame, MenuItem::Quit]);
        self.title.focus = self.title.focus.min(items.len() - 1);

        let mut chosen = None;
        if menu_live {
            ui.input(|i| {
                if i.key_pressed(Key::ArrowDown) || i.key_pressed(Key::S) {
                    self.title.focus = (self.title.focus + 1) % items.len();
                }
                if i.key_pressed(Key::ArrowUp) || i.key_pressed(Key::W) {
                    self.title.focus = (self.title.focus + items.len() - 1) % items.len();
                }
                let n = c.scenarios.len().max(1);
                if i.key_pressed(Key::ArrowRight) || i.key_pressed(Key::D) {
                    self.title.scenario = (self.title.scenario + 1) % n;
                }
                if i.key_pressed(Key::ArrowLeft) || i.key_pressed(Key::A) {
                    self.title.scenario = (self.title.scenario + n - 1) % n;
                }
                if i.key_pressed(Key::Enter) || i.key_pressed(Key::Space) {
                    chosen = Some(items[self.title.focus]);
                }
            });
        }

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ui, |ui| {
                let screen = ui.max_rect();
                let t = now as f32;
                let look = if shot {
                    Vec2::ZERO
                } else {
                    ui.input(|i| i.pointer.hover_pos())
                        .map(|p| {
                            let d = (p - screen.center()) / (screen.size() * 0.5);
                            d.clamp(Vec2::splat(-1.0), Vec2::splat(1.0))
                        })
                        .unwrap_or(Vec2::ZERO)
                };
                let painter = &ui.painter().clone();
                title_scene::draw(painter, screen, t, look);
                logo(painter, screen, t, &c.world.game.title, &c.world.game.country);

                // "Press any key", pulsing, fading out as the menu fades in.
                let pulse = 0.6 + 0.4 * (t * 3.0 + 1.6).sin();
                let a = (1.0 - menu) * pulse;
                if a > 0.01 {
                    let pos = pos2(screen.center().x, screen.top() + screen.height() * 0.9);
                    let font = FontId::monospace(24.0);
                    shadowed(painter, pos, "PRESS ANY KEY", font, fade(GOLD, a), a);
                }

                if menu > 0.0 {
                    ui.set_opacity(menu);
                    let slide = (1.0 - menu) * -24.0;
                    let width = 320.0;
                    let left = screen.left() + (screen.width() * 0.06).max(24.0) + slide;
                    let top = screen.top() + screen.height() * 0.38;
                    let panel = egui::Rect::from_min_size(pos2(left, top), vec2(width, 10.0));
                    ui.scope_builder(egui::UiBuilder::new().max_rect(panel), |ui| {
                        egui::Frame::new()
                            .fill(Color32::from_rgba_unmultiplied(20, 15, 38, 215))
                            .stroke(egui::Stroke::new(2.0, fade(GOLD, 0.35)))
                            .inner_margin(16.0)
                            .shadow(egui::Shadow {
                                offset: [6, 6],
                                blur: 0,
                                spread: 0,
                                color: Color32::from_rgba_unmultiplied(0, 0, 0, 120),
                            })
                            .show(ui, |ui| {
                                ui.set_width(width - 32.0);
                                for (n, item) in items.iter().enumerate() {
                                    let label = match item {
                                        MenuItem::Continue => "Continue",
                                        MenuItem::NewGame if items.len() == 3 => {
                                            "Take the oath (new game)"
                                        }
                                        MenuItem::NewGame => "Take the oath",
                                        MenuItem::Quit => "Quit",
                                    };
                                    let r = menu_button(ui, label, self.title.focus == n, t);
                                    if r.hovered() {
                                        self.title.focus = n;
                                    }
                                    if r.clicked() && menu_live {
                                        chosen = Some(*item);
                                    }
                                    if let (MenuItem::Continue, SaveSlot::Ready(summary)) =
                                        (item, &self.save_slot)
                                    {
                                        ui.label(RichText::new(summary).small().color(MUTED));
                                    }
                                    if *item == MenuItem::NewGame && !c.scenarios.is_empty() {
                                        scenario_picker(ui, &c.scenarios, &mut self.title.scenario);
                                    }
                                    ui.add_space(4.0);
                                }
                                ui.add_space(6.0);
                                ui.checkbox(&mut self.view.hidden_stats, "Hidden stats")
                                    .on_hover_text(
                                        "Show how things feel (\"Treasury: strained\") instead of exact numbers",
                                    );
                                if let SaveSlot::Unusable(why) = &self.save_slot {
                                    ui.add_space(8.0);
                                    ui.label(RichText::new(why).color(BAD));
                                }
                            });
                    });
                }

                painter.text(
                    screen.right_bottom() + vec2(-12.0, -10.0),
                    Align2::RIGHT_BOTTOM,
                    format!("{} dilemmas loaded · prototype build", c.dilemmas.len()),
                    FontId::proportional(12.0),
                    fade(PARCHMENT, 0.55),
                );
            });

        match chosen {
            Some(MenuItem::Continue) => {
                self.continue_game();
            }
            Some(MenuItem::NewGame) => self.new_game(),
            Some(MenuItem::Quit) => ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close),
            None => {}
        }
    }
}

/// "◀ After the crash ▶" with the scenario's one-line description: which
/// Calder the next new game starts in. Arrow keys cycle it too.
fn scenario_picker(ui: &mut egui::Ui, scenarios: &[sim::Scenario], pick: &mut usize) {
    let n = scenarios.len();
    *pick = (*pick).min(n - 1);
    ui.add_space(2.0);
    ui.horizontal(|ui| {
        let arrow = |ui: &mut egui::Ui, text: &str| {
            ui.add(
                egui::Button::new(RichText::new(text).color(GOLD))
                    .fill(Color32::from_rgb(36, 24, 58))
                    .stroke(egui::Stroke::new(1.0, fade(GOLD, 0.4)))
                    .corner_radius(0.0),
            )
        };
        if arrow(ui, "<").on_hover_text("Previous scenario").clicked() {
            *pick = (*pick + n - 1) % n;
        }
        ui.label(
            RichText::new(&scenarios[*pick].name)
                .color(PARCHMENT)
                .strong(),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if arrow(ui, ">").on_hover_text("Next scenario").clicked() {
                *pick = (*pick + 1) % n;
            }
        });
    });
    ui.label(
        RichText::new(&scenarios[*pick].description)
            .small()
            .color(MUTED),
    );
}

/// The game title as a chunky outlined logo with a hard drop shadow,
/// bobbing gently, and the country beneath it in spaced capitals.
fn logo(painter: &egui::Painter, screen: egui::Rect, t: f32, title: &str, country: &str) {
    let size = (screen.width() * 0.052).clamp(40.0, 88.0);
    let bob = (t * 1.2).sin() * 3.0;
    let pos = pos2(
        screen.center().x,
        screen.top() + screen.height() * 0.055 + bob,
    );
    let font = FontId::proportional(size);
    let text = title.to_uppercase();
    let stroke = (size / 16.0).round().max(2.0);
    let draw = |offset: Vec2, col: Color32| {
        painter.text(pos + offset, Align2::CENTER_TOP, &text, font.clone(), col);
    };
    draw(vec2(0.0, stroke * 2.5), NIGHT);
    for dx in [-1.0, 0.0, 1.0] {
        for dy in [-1.0, 0.0, 1.0] {
            draw(vec2(dx, dy) * stroke, PLUM);
        }
    }
    draw(vec2(0.0, stroke * 0.5), EMBER);
    draw(Vec2::ZERO, GOLD);

    let spaced: String = country
        .to_uppercase()
        .chars()
        .flat_map(|ch| [ch, ' '])
        .collect();
    let sub = pos2(pos.x, pos.y + size * 1.25);
    shadowed(
        painter,
        sub,
        spaced.trim_end(),
        FontId::proportional((size * 0.24).max(14.0)),
        PARCHMENT,
        1.0,
    );
}

fn shadowed(
    painter: &egui::Painter,
    pos: egui::Pos2,
    text: &str,
    font: FontId,
    col: Color32,
    a: f32,
) {
    painter.text(
        pos + vec2(2.0, 2.0),
        Align2::CENTER_TOP,
        text,
        font.clone(),
        fade(NIGHT, a),
    );
    painter.text(pos, Align2::CENTER_TOP, text, font, col);
}

/// A pixel-styled menu button that lifts and lights up when focused.
fn menu_button(ui: &mut egui::Ui, text: &str, focused: bool, t: f32) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 44.0), Sense::click());
    let on = focused || resp.hovered();
    let rect = if on {
        rect.translate(vec2(6.0, -1.0))
    } else {
        rect
    };
    let p = ui.painter();
    let (fill, border, ink) = if on {
        (Color32::from_rgb(58, 34, 80), GOLD, GOLD)
    } else {
        (
            Color32::from_rgb(36, 24, 58),
            Color32::from_rgb(74, 34, 87),
            PARCHMENT,
        )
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
        // A blinking pixel cursor.
        if (t * 2.5) as i32 % 2 == 0 {
            let m = pos2(rect.left() + 14.0, rect.center().y);
            p.rect_filled(egui::Rect::from_center_size(m, Vec2::splat(8.0)), 0.0, GOLD);
        }
    }
    p.text(
        pos2(rect.left() + 30.0, rect.center().y),
        Align2::LEFT_CENTER,
        text,
        FontId::proportional(18.0),
        ink,
    );
    resp
}

fn fade(c: Color32, a: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(
        c.r(),
        c.g(),
        c.b(),
        (a.clamp(0.0, 1.0) * c.a() as f32) as u8,
    )
}
