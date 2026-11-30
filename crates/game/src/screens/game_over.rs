//! The game-over card: how your time in office ended.

use crate::style::{ACCENT, MUTED};
use crate::widgets::{big_button, card, run_chart, section, when};
use eframe::egui::{self, RichText};
use sim::{Ending, Game};

pub(crate) fn game_over_card(ui: &mut egui::Ui, game: &Game) -> bool {
    let mut back = false;
    let content = &game.content;
    let cfg = &content.world.game;
    card(ui, |ui| {
        let (title, body) = match &game.state.ending {
            Some(Ending::Retired { terms }) => (
                "You leave office undefeated".to_string(),
                format!(
                    "After {terms} terms you hand over the keys to {}. History will judge — but you got to write the first draft.",
                    cfg.country
                ),
            ),
            Some(Ending::LostElection { term, share }) => {
                let why = game
                    .state
                    .elections
                    .last()
                    .and_then(|el| el.count.as_ref())
                    .map(|c| c.explain(content).join(" "))
                    .unwrap_or_default();
                (
                    "Defeated at the ballot box".to_string(),
                    format!(
                        "At the end of term {term} you won {share:.1}% of the vote, and it was not enough. {why} You concede shortly after midnight."
                    ),
                )
            }
            Some(Ending::CabinetCollapse { .. }) => {
                let names = game.resigned_names();
                (
                    "Your cabinet has abandoned you".to_string(),
                    format!(
                        "{}\n\nResigned: {}.",
                        content.world.cabinet.collapse_text,
                        names.join(", ")
                    ),
                )
            }
            Some(Ending::Collapse { text, .. }) => {
                ("Your government has fallen".to_string(), text.clone())
            }
            None => ("…".into(), String::new()),
        };
        ui.label(RichText::new(title).size(32.0).color(ACCENT));
        ui.add_space(10.0);
        ui.label(RichText::new(body).size(17.0));
        ui.add_space(16.0);
        ui.label(
            RichText::new(format!(
                "Quarters served: {} · Remembered as: {}",
                game.state.turn,
                game.lean_label()
            ))
            .color(MUTED),
        );
        for el in &game.state.elections {
            ui.label(
                RichText::new(format!(
                    "Election {}: {:.1}% {}",
                    el.term,
                    el.share,
                    if el.won { "✔" } else { "✘" }
                ))
                .color(MUTED),
            );
        }
        if game.state.trend.len() > 1 {
            ui.add_space(14.0);
            section(ui, "YOUR TIME IN OFFICE");
            run_chart(ui, game);
        }
        ui.add_space(14.0);
        section(ui, "THE DECISIONS THAT DEFINED YOU");
        for o in &game.state.history {
            ui.label(
                RichText::new(format!(
                    "{}  {} — {}",
                    when(game, o.turn),
                    o.title,
                    o.choice
                ))
                .small(),
            );
        }
        ui.add_space(20.0);
        if big_button(ui, "Return to title").clicked() {
            back = true;
        }
    });
    back
}
