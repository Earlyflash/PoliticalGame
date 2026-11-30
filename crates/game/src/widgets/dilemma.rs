//! The dilemma card: briefing, options and ministers' advice.

use super::cabinet::{Line, cabinet_room};
use super::{View, advisor_name, card_sized, changes_row};
use crate::portraits::Portraits;
use crate::style::{ACCENT, BAD, BUBBLE, CARD_ROW, ECHO, GOOD, MUTED};
use eframe::egui::{self, Align, Layout, RichText, Stroke};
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
    card_sized(ui, super::DILEMMA_WIDTH, 20.0, |ui| {
        ui.label(RichText::new(&d.title).size(24.0).color(ACCENT));
        ui.add_space(6.0);
        let briefer = d.advisor.as_deref().and_then(|a| content.advisor(a));
        if let Some(a) = briefer {
            ui.label(
                RichText::new(format!("{} · {} briefs the cabinet", a.name, a.role))
                    .color(ACCENT)
                    .strong(),
            );
        }
        for (i, para) in game.briefing().iter().enumerate() {
            if i == 0 {
                ui.label(RichText::new(para).size(16.0));
            } else {
                ui.add_space(4.0);
                ui.label(RichText::new(para).size(15.0).italics().color(ECHO));
            }
        }
        ui.add_space(10.0);
        let lines = room_lines(game, &options, selected, briefer.map(|a| a.id.as_str()));
        cabinet_room(ui, game, portraits, &lines);
        ui.add_space(10.0);
        option_list(ui, game, portraits, &options, view, &mut selected);
        picked = decide(ui, &options, selected);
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

/// Who speaks in the cabinet room: with an option selected, each minister
/// for or against it; before that, the briefing minister handing you the
/// floor.
fn room_lines<'a>(
    game: &'a Game,
    options: &[(usize, &'a Choice)],
    selected: Option<usize>,
    briefer: Option<&'a str>,
) -> Vec<Line<'a>> {
    let content = &game.content;
    let Some(&(_, c)) = selected.and_then(|s| options.iter().find(|(i, _)| *i == s)) else {
        return briefer
            .map(|id| {
                let (name, role) = advisor_name(content, id);
                Line {
                    advisor: id,
                    header: format!("{name} · {role}"),
                    text: "The floor is yours. Pick an option and we'll each say our piece.".into(),
                    color: ACCENT,
                }
            })
            .into_iter()
            .collect();
    };
    game.advice(c)
        .map(|a| {
            let (name, role) = advisor_name(content, &a.advisor);
            let (mark, color) = match a.stance {
                Stance::For => ("✔ for", GOOD),
                Stance::Against => ("✘ against", BAD),
            };
            Line {
                advisor: &a.advisor,
                header: format!("{name} · {role}   {mark}"),
                text: format!("“{}”", a.text),
                color,
            }
        })
        .collect()
}

/// The selected option's description and the button that commits it.
/// Returns the option index once confirmed.
fn decide(
    ui: &mut egui::Ui,
    options: &[(usize, &Choice)],
    selected: Option<usize>,
) -> Option<usize> {
    let &(index, c) = selected.and_then(|s| options.iter().find(|(i, _)| *i == s))?;
    let mut picked = None;
    ui.add_space(4.0);
    ui.vertical_centered(|ui| {
        if !c.description.is_empty() {
            ui.label(RichText::new(&c.description).color(MUTED));
            ui.add_space(4.0);
        }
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
