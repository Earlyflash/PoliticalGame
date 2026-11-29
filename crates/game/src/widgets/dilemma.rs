//! The dilemma card: briefing, options and ministers' advice.

use super::{View, advisor_name, card, changes_row};
use crate::portraits::Portraits;
use crate::style::{ACCENT, BAD, BUBBLE, ECHO, GOOD, MUTED};
use eframe::egui::{self, Align, Color32, Layout, RichText, Stroke, Vec2};
use sim::Game;
use sim::content::Stance;

/// Returns the chosen option index, if one was clicked.
pub(crate) fn dilemma_card(
    ui: &mut egui::Ui,
    game: &Game,
    portraits: &mut Portraits,
    view: View,
) -> Option<usize> {
    let d = game.current_dilemma()?;
    let content = &game.content;
    let mut picked = None;
    card(ui, |ui| {
        ui.label(RichText::new(&d.title).size(30.0).color(ACCENT));
        ui.add_space(12.0);
        let briefing = game.briefing();
        let briefer = d.advisor.as_deref().and_then(|a| content.advisor(a));
        for (i, para) in briefing.iter().enumerate() {
            match briefer {
                // The briefing minister delivers the situation in person.
                Some(a) if i == 0 => {
                    speech(ui, portraits, (&a.id, &a.name), 96.0, ACCENT, true, |ui| {
                        ui.label(
                            RichText::new(format!("{} · {}", a.name, a.role))
                                .color(ACCENT)
                                .strong(),
                        );
                        ui.label(RichText::new(para).size(17.0));
                    });
                }
                None if i == 0 => {
                    ui.label(RichText::new(para).size(17.0));
                }
                _ => {
                    ui.add_space(6.0);
                    ui.label(RichText::new(para).size(16.0).italics().color(ECHO));
                }
            }
        }
        ui.add_space(20.0);
        for (i, c) in game.available_options() {
            let resp = ui.add_sized(
                Vec2::new(ui.available_width(), 42.0),
                egui::Button::new(RichText::new(&c.label).size(17.0)),
            );
            if view.estimates {
                changes_row(ui, content, &c.effects, view.hidden_stats);
            }
            if !c.description.is_empty() {
                ui.label(RichText::new(&c.description).small().color(MUTED));
            }
            for a in game.advice(c) {
                let (name, role) = advisor_name(content, &a.advisor);
                // Supporters speak from the left, opponents from the right.
                let (mark, color, left) = match a.stance {
                    Stance::For => ("✔ for", GOOD, true),
                    Stance::Against => ("✘ against", BAD, false),
                };
                ui.add_space(4.0);
                speech(ui, portraits, (&a.advisor, name), 64.0, color, left, |ui| {
                    ui.label(
                        RichText::new(format!("{name} · {role}   {mark}"))
                            .color(color)
                            .strong(),
                    );
                    ui.label(RichText::new(format!("“{}”", a.text)).italics());
                });
            }
            if resp.clicked() {
                picked = Some(i);
            }
            ui.add_space(12.0);
        }
    });
    picked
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
