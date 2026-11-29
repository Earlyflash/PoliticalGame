//! Reusable pieces of the game screen: side panels, cards and small helpers.

mod dilemma;
mod log;
mod meters;
mod report;

pub(crate) use dilemma::dilemma_card;
pub(crate) use log::log_panel;
pub(crate) use meters::meters_panel;
pub(crate) use report::report_card;

use crate::style::{ACCENT, BAD, CARD, GOOD, MUTED};
use eframe::egui::{self, RichText, Vec2};
use sim::content::{Effects, MeterRef};
use sim::{Content, Game};

pub(crate) fn section(ui: &mut egui::Ui, title: &str) {
    ui.label(RichText::new(title).color(MUTED).strong());
    ui.add_space(4.0);
}

pub(crate) fn short_role(role: &str) -> &str {
    role.strip_prefix("Minister of the ")
        .or_else(|| role.strip_prefix("Minister of "))
        .unwrap_or(role)
}

pub(crate) fn meter_bar(
    ui: &mut egui::Ui,
    name: &str,
    value: i32,
    max: i32,
    fail: Option<i32>,
    desc: &str,
) {
    let frac = (value as f32 / max.max(1) as f32).clamp(0.0, 1.0);
    let danger = fail.is_some_and(|f| value - f < 15) || value < 25;
    let color = if danger {
        BAD
    } else if value >= 60 {
        GOOD
    } else {
        ACCENT
    };
    ui.label(name);
    ui.add(
        egui::ProgressBar::new(frac)
            .text(value.to_string())
            .fill(color.gamma_multiply(0.8))
            .desired_height(12.0),
    )
    .on_hover_text(desc);
    ui.add_space(3.0);
}

pub(crate) fn when(game: &Game, turn: u32) -> String {
    let tpt = game.content.world.game.turns_per_term;
    format!("T{} Q{}", turn / tpt + 1, turn % tpt + 1)
}

pub(crate) fn advisor_name<'a>(content: &'a Content, id: &'a str) -> (&'a str, &'a str) {
    content
        .advisor(id)
        .map(|a| (a.name.as_str(), short_role(&a.role)))
        .unwrap_or((id, ""))
}

pub(crate) fn changes_row(ui: &mut egui::Ui, content: &Content, fx: &Effects) {
    if fx.is_empty() {
        return;
    }
    ui.horizontal_wrapped(|ui| {
        for (k, v) in fx {
            let name = content.meter(k).map(|m| m.name.as_str()).unwrap_or(k);
            let color = if *v >= 0 { GOOD } else { BAD };
            let prefix = match content.meter_ref(k) {
                Some(MeterRef::Faction(_)) => "♟ ",
                _ => "",
            };
            ui.label(
                RichText::new(format!("{prefix}{name} {v:+}"))
                    .small()
                    .color(color),
            );
        }
    });
}

pub(crate) fn card(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    let width = ui.available_width().min(720.0);
    ui.vertical_centered(|ui| {
        egui::Frame::new()
            .fill(CARD)
            .inner_margin(28.0)
            .corner_radius(10.0)
            .show(ui, |ui| {
                ui.set_width(width - 56.0);
                ui.with_layout(egui::Layout::top_down(egui::Align::Min), add);
            });
    });
}

pub(crate) fn big_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    ui.add_sized(
        Vec2::new(260.0, 44.0),
        egui::Button::new(RichText::new(text).size(18.0)),
    )
}
