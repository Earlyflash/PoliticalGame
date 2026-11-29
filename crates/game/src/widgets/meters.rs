//! Left panel: nation stats, faction approval, cabinet confidence.

use super::{meter_bar, section, short_role};
use crate::style::{BAD, MUTED};
use eframe::egui::{self, RichText};
use sim::Game;

pub(crate) fn meters_panel(ui: &mut egui::Ui, game: &Game) {
    let content = &game.content;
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
            );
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
}
