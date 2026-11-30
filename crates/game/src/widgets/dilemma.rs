//! The dilemma card: briefing, options and ministers' advice.

use super::{View, advisor_name, card_sized, changes_row};
use crate::portraits::Portraits;
use crate::style::{ACCENT, BAD, BUBBLE, CARD_ROW, ECHO, GOOD, MUTED};
use eframe::egui::{self, Align, Color32, Layout, RichText, Stroke};
use sim::Game;
use sim::content::{Choice, Stance};

/// Returns the chosen option index, once the player has picked an option
/// and confirmed it.
///
/// Every option is a compact row, so a five-option dilemma fits on a
/// 1280x720 screen without scrolling. Clicking a row selects it and brings
/// up that option's ministers beside the list (below it on narrow windows);
/// a second button commits the decision.
pub(crate) fn dilemma_card(
    ui: &mut egui::Ui,
    game: &Game,
    portraits: &mut Portraits,
    view: View,
) -> Option<usize> {
    let d = game.current_dilemma()?;
    let content = &game.content;
    let options = game.available_options();
    // Remember the selection per dilemma (and turn, for repeatable ones).
    let key = selection_key(game);
    let mut selected: Option<usize> = ui.data(|m| m.get_temp(key));
    let mut picked = None;
    card_sized(ui, 1000.0, 20.0, |ui| {
        ui.label(RichText::new(&d.title).size(24.0).color(ACCENT));
        ui.add_space(8.0);
        let briefing = game.briefing();
        let briefer = d.advisor.as_deref().and_then(|a| content.advisor(a));
        for (i, para) in briefing.iter().enumerate() {
            match briefer {
                // The briefing minister delivers the situation in person.
                Some(a) if i == 0 => {
                    speech(ui, portraits, (&a.id, &a.name), 64.0, ACCENT, true, |ui| {
                        ui.label(
                            RichText::new(format!("{} · {}", a.name, a.role))
                                .color(ACCENT)
                                .strong(),
                        );
                        ui.label(RichText::new(para).size(16.0));
                    });
                }
                None if i == 0 => {
                    ui.label(RichText::new(para).size(16.0));
                }
                _ => {
                    ui.add_space(4.0);
                    ui.label(RichText::new(para).size(15.0).italics().color(ECHO));
                }
            }
        }
        ui.add_space(12.0);
        if ui.available_width() >= 760.0 {
            ui.columns(2, |cols| {
                option_list(&mut cols[0], game, portraits, &options, view, &mut selected);
                picked = advice_panel(&mut cols[1], game, portraits, &options, selected);
            });
        } else {
            option_list(ui, game, portraits, &options, view, &mut selected);
            picked = advice_panel(ui, game, portraits, &options, selected);
        }
    });
    ui.data_mut(|m| match selected {
        Some(s) => {
            m.insert_temp(key, s);
        }
        None => m.remove::<usize>(key),
    });
    picked
}

/// Where the selected option of the current dilemma is kept in egui memory.
fn selection_key(game: &Game) -> egui::Id {
    let id = game.current_dilemma().map(|d| d.id.as_str());
    egui::Id::unique(("selected-option", id, game.state.turn))
}

/// Select option `index` of the current dilemma (for `--select`).
pub(crate) fn select_option(ctx: &egui::Context, game: &Game, index: usize) {
    ctx.data_mut(|m| m.insert_temp(selection_key(game), index));
}

fn option_list(
    ui: &mut egui::Ui,
    game: &Game,
    portraits: &mut Portraits,
    options: &[(usize, &Choice)],
    view: View,
    selected: &mut Option<usize>,
) {
    for (i, c) in options {
        if option_row(ui, game, portraits, c, view, *selected == Some(*i)) {
            *selected = Some(*i);
        }
        ui.add_space(6.0);
    }
}

/// The selected option's description and ministers, and the button that
/// commits it. Returns the option index once confirmed.
fn advice_panel(
    ui: &mut egui::Ui,
    game: &Game,
    portraits: &mut Portraits,
    options: &[(usize, &Choice)],
    selected: Option<usize>,
) -> Option<usize> {
    let content = &game.content;
    let Some(&(index, c)) = selected.and_then(|s| options.iter().find(|(i, _)| *i == s)) else {
        ui.add_space(8.0);
        ui.label(
            RichText::new("Pick an option to hear what your ministers make of it.")
                .italics()
                .color(MUTED),
        );
        return None;
    };
    if !c.description.is_empty() {
        ui.label(RichText::new(&c.description).color(MUTED));
        ui.add_space(4.0);
    }
    for a in game.advice(c) {
        let (name, role) = advisor_name(content, &a.advisor);
        // Supporters speak from the left, opponents from the right.
        let (mark, color, left) = match a.stance {
            Stance::For => ("✔ for", GOOD, true),
            Stance::Against => ("✘ against", BAD, false),
        };
        speech(ui, portraits, (&a.advisor, name), 48.0, color, left, |ui| {
            ui.label(
                RichText::new(format!("{name} · {role}   {mark}"))
                    .color(color)
                    .strong(),
            );
            ui.label(RichText::new(format!("“{}”", a.text)).italics());
        });
        ui.add_space(4.0);
    }
    ui.add_space(6.0);
    let mut picked = None;
    ui.vertical_centered(|ui| {
        let label = format!("Decide: {}", c.label);
        let button = egui::Button::new(RichText::new(label).size(17.0).strong())
            .fill(ACCENT.gamma_multiply(0.35))
            .stroke(Stroke::new(1.5, ACCENT));
        if ui.add(button).clicked() {
            picked = Some(index);
        }
    });
    picked
}

/// One option as a compact, clickable row: its label, the expected effects
/// (with advisor estimates on) and the faces of the ministers for and
/// against. Returns true when clicked.
fn option_row(
    ui: &mut egui::Ui,
    game: &Game,
    portraits: &mut Portraits,
    c: &Choice,
    view: View,
    selected: bool,
) -> bool {
    let content = &game.content;
    let stroke = if selected {
        Stroke::new(2.0, ACCENT)
    } else {
        Stroke::new(1.0, BUBBLE.gamma_multiply(1.6))
    };
    let frame = egui::Frame::new()
        .fill(if selected { BUBBLE } else { CARD_ROW })
        .stroke(stroke)
        .corner_radius(6.0)
        .inner_margin(egui::Margin::symmetric(12, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new(&c.label).size(17.0).strong());
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    // Opponents rightmost, so the eye catches the cost first.
                    for (stance, color) in [(Stance::Against, BAD), (Stance::For, GOOD)] {
                        for a in game.advice(c).filter(|a| a.stance == stance) {
                            let (name, role) = advisor_name(content, &a.advisor);
                            let face = portraits.show(ui, &a.advisor, name, 26.0, false);
                            ui.painter().rect_stroke(
                                face.rect.expand(1.0),
                                2.0,
                                Stroke::new(1.5, color),
                                egui::StrokeKind::Outside,
                            );
                            let verb = if stance == Stance::For {
                                "for"
                            } else {
                                "against"
                            };
                            face.on_hover_text(format!("{name} ({role}) is {verb} this"));
                        }
                        ui.add_space(6.0);
                    }
                });
            });
            if view.estimates {
                changes_row(ui, content, &c.effects, view.hidden_stats);
            }
        })
        .response;
    let resp = ui.interact(frame.rect, frame.id.with("click"), egui::Sense::click());
    if resp.hovered() && !selected {
        ui.painter().rect_stroke(
            frame.rect,
            6.0,
            Stroke::new(1.0, ACCENT.gamma_multiply(0.6)),
            egui::StrokeKind::Inside,
        );
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
}

/// A minister speaking: their portrait beside a square-cornered speech
/// bubble (to suit the pixel art) whose tail points at them. The border
/// colour carries the tone, e.g. green for support, red for opposition.
fn speech(
    ui: &mut egui::Ui,
    portraits: &mut Portraits,
    (id, name): (&str, &str),
    portrait_points: f32,
    border: Color32,
    portrait_left: bool,
    add: impl FnOnce(&mut egui::Ui),
) {
    const GAP: f32 = 14.0;
    const TAIL: f32 = 9.0;
    const PAD: i8 = 12;
    let stroke = Stroke::new(2.0, border);
    let text_width =
        (ui.available_width() - portrait_points - GAP - 2.0 * f32::from(PAD) - 4.0).max(120.0);
    let layout = if portrait_left {
        Layout::left_to_right(Align::Min)
    } else {
        Layout::right_to_left(Align::Min)
    };
    ui.with_layout(layout, |ui| {
        ui.spacing_mut().item_spacing.x = GAP;
        let face = portraits.show(ui, id, name, portrait_points, false).rect;
        let bubble = egui::Frame::new()
            .fill(BUBBLE)
            .stroke(stroke)
            .inner_margin(egui::Margin::symmetric(PAD, 8))
            .show(ui, |ui| {
                ui.set_width(text_width);
                ui.with_layout(Layout::top_down(Align::Min), add);
            })
            .response
            .rect;
        // The tail: a wedge from the bubble's edge towards the speaker's face.
        let y = face
            .center()
            .y
            .clamp(bubble.top() + 12.0, bubble.bottom() - 12.0);
        let (edge, inside, tip) = if portrait_left {
            (bubble.left(), bubble.left() + 2.0, bubble.left() - TAIL)
        } else {
            (bubble.right(), bubble.right() - 2.0, bubble.right() + TAIL)
        };
        let p = ui.painter();
        let (top, point, bottom) = (
            egui::pos2(edge, y - 6.0),
            egui::pos2(tip, y),
            egui::pos2(edge, y + 6.0),
        );
        p.add(egui::Shape::convex_polygon(
            vec![
                egui::pos2(inside, y - 5.0),
                top,
                point,
                bottom,
                egui::pos2(inside, y + 5.0),
            ],
            BUBBLE,
            Stroke::NONE,
        ));
        p.line_segment([top, point], stroke);
        p.line_segment([point, bottom], stroke);
    });
}
