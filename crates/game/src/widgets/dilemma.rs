//! The dilemma card: briefing, options and ministers' advice.

use super::{advisor_name, card, changes_row};
use crate::style::{ACCENT, BAD, ECHO, GOOD, MUTED};
use eframe::egui::{self, RichText, Vec2};
use sim::Game;
use sim::content::Stance;

/// Returns the chosen option index, if one was clicked.
pub(crate) fn dilemma_card(ui: &mut egui::Ui, game: &Game, estimates: bool) -> Option<usize> {
    let d = game.current_dilemma()?;
    let content = &game.content;
    let mut picked = None;
    card(ui, |ui| {
        ui.label(RichText::new(&d.title).size(30.0).color(ACCENT));
        if let Some(a) = d.advisor.as_deref().and_then(|a| content.advisor(a)) {
            ui.label(
                RichText::new(format!("Briefing from {} · {}", a.name, a.role))
                    .italics()
                    .color(MUTED),
            );
        }
        ui.add_space(12.0);
        for (i, para) in game.briefing().iter().enumerate() {
            if i == 0 {
                ui.label(RichText::new(para).size(17.0));
            } else {
                ui.add_space(6.0);
                ui.label(RichText::new(para).size(16.0).italics().color(ECHO));
            }
        }
        ui.add_space(20.0);
        for (i, c) in game.available_options() {
            let resp = ui.add_sized(
                Vec2::new(ui.available_width(), 42.0),
                egui::Button::new(RichText::new(&c.label).size(17.0)),
            );
            if estimates {
                changes_row(ui, content, &c.effects);
            }
            if !c.description.is_empty() {
                ui.label(RichText::new(&c.description).small().color(MUTED));
            }
            for a in game.advice(c) {
                let (name, role) = advisor_name(content, &a.advisor);
                let (mark, color) = match a.stance {
                    Stance::For => ("✔", GOOD),
                    Stance::Against => ("✘", BAD),
                };
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    ui.label(RichText::new(mark).color(color));
                    ui.label(
                        RichText::new(format!("{name} ({role}):"))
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
