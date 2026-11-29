//! Left panel: nation stats, faction approval, cabinet confidence.

use super::polls::polls_section;
use super::{Band, meter_bar, section, short_role};
use crate::style::{BAD, MUTED};
use eframe::egui::{self, RichText};
use sim::Game;
use sim::content::{CABINET_BANDS, FACTION_BANDS, STAT_BANDS, band_index};

/// Returns the id of a poll tier the player asked to commission.
pub(crate) fn meters_panel(ui: &mut egui::Ui, game: &Game, hidden: bool) -> Option<String> {
    let content = &game.content;
    let mut poll = None;
    egui::ScrollArea::vertical().show(ui, |ui| {
        ui.add_space(10.0);
        section(ui, "THE NATION");
        for m in &content.world.stats {
            meter_bar(
                ui,
                &m.name,
                game.value(&m.id),
                m.max,
                m.fail_below,
                &m.description,
                hidden.then(|| Band::of(m, game.value(&m.id), &STAT_BANDS)),
            );
        }
        ui.add_space(12.0);
        section(ui, "FACTION APPROVAL");
        let total: f32 = content.world.factions.iter().map(|f| f.weight).sum();
        for f in &content.world.factions {
            let name = format!("{}  ({:.0}% of voters)", f.name, f.weight / total * 100.0);
            meter_bar(
                ui,
                &name,
                game.value(&f.id),
                f.max,
                f.fail_below,
                &f.description,
                hidden.then(|| Band::of(f, game.value(&f.id), &FACTION_BANDS)),
            );
        }
        if hidden {
            poll = polls_section(ui, game);
        }
        ui.add_space(12.0);
        section(ui, "CABINET CONFIDENCE");
        let cab = &content.world.cabinet;
        for a in &content.world.advisors {
            if game.in_cabinet(&a.id) {
                meter_bar(
                    ui,
                    &format!("{} · {}", a.name, short_role(&a.role)),
                    game.confidence(&a.id),
                    100,
                    Some(cab.resign_below),
                    &a.role,
                    hidden.then(|| {
                        let index = band_index(
                            game.confidence(&a.id),
                            cab.resign_below,
                            100,
                            CABINET_BANDS.len(),
                        );
                        Band {
                            word: CABINET_BANDS[index],
                            index,
                            count: CABINET_BANDS.len(),
                        }
                    }),
                );
            } else {
                ui.label(
                    RichText::new(format!("{} — resigned", a.name))
                        .strikethrough()
                        .color(MUTED),
                );
                ui.add_space(4.0);
            }
        }
        ui.label(
            RichText::new(format!(
                "{} of {} resignations brings the government down",
                game.state.resigned.len(),
                cab.max_resignations
            ))
            .small()
            .color(if game.state.resigned.is_empty() {
                MUTED
            } else {
                BAD
            }),
        );
        if !game.state.history.is_empty() {
            ui.add_space(12.0);
            section(ui, "YOUR RECORD");
            ui.label(format!("Seen as: {}", game.lean_label())).on_hover_text(
                "How commentators read your decisions so far. The press is not neutral about it.",
            );
        }
    });
    poll
}
