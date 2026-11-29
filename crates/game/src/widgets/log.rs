//! Right panel: the chronicle of past events.

use super::{changes_row, section, when};
use crate::style::{ECHO, MUTED};
use eframe::egui::{self, RichText};
use sim::Game;

pub(crate) fn log_panel(ui: &mut egui::Ui, game: &Game, hidden: bool) {
    ui.add_space(10.0);
    section(ui, "CHRONICLE");
    egui::ScrollArea::vertical().show(ui, |ui| {
        for e in game.state.log.iter().rev() {
            ui.label(RichText::new(when(game, e.turn)).small().color(MUTED));
            ui.label(&e.text);
            if let Some(o) = &e.origin {
                ui.label(
                    RichText::new(format!(
                        "↩ because of: {} ({})",
                        o.title,
                        when(game, o.turn)
                    ))
                    .small()
                    .italics()
                    .color(ECHO),
                );
            }
            changes_row(ui, &game.content, &e.changes, hidden);
            ui.add_space(6.0);
        }
    });
}
