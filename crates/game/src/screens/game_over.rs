//! The game-over card: how your time in office ended.

use crate::style::{ACCENT, palette};
use crate::style::{Type, TypeExt};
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
        ui.label(RichText::new(title).ty(Type::Title).color(ACCENT));
        ui.add_space(10.0);
        ui.label(RichText::new(body).ty(Type::Body));
        ui.add_space(16.0);
        ui.label(
            RichText::new(format!(
                "Quarters served: {} · Remembered as: {}",
                game.state.turn,
                game.lean_label()
            ))
            .color(palette().muted),
        );
        for el in &game.state.elections {
            ui.label(
                RichText::new(format!(
                    "Election {}: {:.1}% {}",
                    el.term,
                    el.share,
                    if el.won { "✔" } else { "✘" }
                ))
                .color(palette().muted),
            );
        }
        history_books(ui, game);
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
        if big_button(ui, "Return to title (Enter)").clicked() {
            back = true;
        }
    });
    back
}

/// "History will judge": three rival accounts of your time in office, one
/// tab each. The chosen tab lives in egui's memory; nothing touches the sim.
fn history_books(ui: &mut egui::Ui, game: &Game) {
    let accounts = sim::legacy::legacy(game);
    if accounts.is_empty() {
        return;
    }
    ui.add_space(14.0);
    section(ui, "HISTORY WILL JUDGE");
    let id = ui.scope_id().with("history_tab");
    let mut tab = ui.data(|d| d.get_temp::<usize>(id)).unwrap_or(0);
    ui.horizontal_wrapped(|ui| {
        for (i, a) in accounts.iter().enumerate() {
            if ui.selectable_label(tab == i, &a.title).clicked() {
                tab = i;
            }
        }
    });
    ui.data_mut(|d| d.insert_temp(id, tab));
    let Some(a) = accounts.get(tab) else {
        return;
    };
    ui.add_space(6.0);
    ui.label(RichText::new(&a.byline).italics().color(palette().muted));
    ui.add_space(4.0);
    for p in &a.paragraphs {
        ui.label(RichText::new(p).ty(Type::Small));
        ui.add_space(4.0);
    }
}
