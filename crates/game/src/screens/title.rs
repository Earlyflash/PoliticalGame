//! The title screen.

use crate::LeaderApp;
use crate::save::SaveSlot;
use crate::style::{ACCENT, BAD, MUTED};
use crate::widgets::big_button;
use eframe::egui::{self, RichText};

impl LeaderApp {
    pub(crate) fn title_screen(&mut self, ui: &mut egui::Ui) {
        let Some(c) = self.content.clone() else {
            return;
        };
        let mut start = false;
        let mut resume = false;
        egui::CentralPanel::default().show(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(ui.available_height() * 0.25);
                ui.label(RichText::new(&c.world.game.title).size(48.0).color(ACCENT));
                ui.add_space(8.0);
                ui.label(
                    RichText::new(format!(
                        "You have just been sworn in as {} of {}.",
                        c.world.game.leader_title, c.world.game.country
                    ))
                    .size(18.0)
                    .color(MUTED),
                );
                ui.add_space(40.0);
                if let SaveSlot::Ready(summary) = &self.save_slot {
                    if big_button(ui, "Continue").clicked() {
                        resume = true;
                    }
                    ui.label(RichText::new(summary).small().color(MUTED));
                    ui.add_space(8.0);
                }
                let oath = if matches!(self.save_slot, SaveSlot::Ready(_)) {
                    "Take the oath (new game)"
                } else {
                    "Take the oath"
                };
                if big_button(ui, oath).clicked() {
                    start = true;
                }
                ui.add_space(8.0);
                if big_button(ui, "Quit").clicked() {
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                }
                ui.add_space(16.0);
                ui.checkbox(&mut self.view.hidden_stats, "Hidden stats")
                    .on_hover_text(
                        "Show how things feel (\"Treasury: strained\") instead of exact numbers",
                    );
                if let SaveSlot::Unusable(why) = &self.save_slot {
                    ui.add_space(16.0);
                    ui.label(RichText::new(why).color(BAD));
                }
                ui.add_space(30.0);
                ui.label(
                    RichText::new(format!(
                        "{} dilemmas loaded · prototype build",
                        c.dilemmas.len()
                    ))
                    .small()
                    .color(MUTED),
                );
            });
        });
        if resume {
            self.continue_game();
        } else if start {
            self.new_game();
        }
    }
}
