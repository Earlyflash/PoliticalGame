//! The report card shown after each choice.

use super::{YOUR_MARK, advisor_name, big_button, card, changes_row, delta_text, section, when};
use crate::portraits::Portraits;
use crate::style::{BAD, ECHO, GOOD, MUTED};
use eframe::egui::{self, RichText};
use sim::{Content, Game, TurnReport};

/// Returns true when the player clicks Continue.
pub(crate) fn report_card(
    ui: &mut egui::Ui,
    game: &Game,
    portraits: &mut Portraits,
    r: &TurnReport,
    hidden: bool,
) -> bool {
    let content = &game.content;
    let mut cont = false;
    card(ui, |ui| {
        ui.label(RichText::new(&r.outcome).size(21.0));
        if !r.consequences.is_empty() {
            ui.add_space(14.0);
            section(ui, "CONSEQUENCES");
            for c in &r.consequences {
                consequence_line(ui, content, &c.meter, c.delta, &c.why, hidden);
            }
        }
        if !r.callbacks.is_empty() {
            ui.add_space(14.0);
            section(ui, "BECAUSE OF WHAT YOU DID BEFORE");
            for cb in &r.callbacks {
                ui.label(
                    RichText::new(format!("↩ {}", cb.text))
                        .italics()
                        .color(ECHO),
                );
                changes_row(ui, content, &cb.changes, hidden);
            }
        }
        if !r.cabinet.is_empty() {
            ui.add_space(14.0);
            section(ui, "THE CABINET");
            for c in &r.cabinet {
                let (mut name, role) = advisor_name(game, &c.advisor);
                // A resigning minister may already have been replaced.
                if let Some(ap) = c
                    .resigned
                    .then(|| r.appointments.iter().find(|ap| ap.advisor == c.advisor))
                    .flatten()
                {
                    name = &ap.replaces;
                }
                let face = if name == game.minister_name(&c.advisor) {
                    game.portrait_id(&c.advisor)
                } else {
                    // The face of whoever held the seat before the newcomer.
                    match game.state.appointed.get(&c.advisor).copied().unwrap_or(0) {
                        0 | 1 => c.advisor.clone(),
                        n => format!("{}_{n}", c.advisor),
                    }
                };
                let (verb, color) = if c.resigned {
                    ("has resigned".to_string(), BAD)
                } else if c.delta >= 0 {
                    (
                        format!("felt heard ({} confidence)", delta_text(c.delta, hidden)),
                        GOOD,
                    )
                } else if c.delta == -content.world.cabinet.sidelined {
                    (
                        format!(
                            "was passed over ({} confidence)",
                            delta_text(c.delta, hidden)
                        ),
                        MUTED,
                    )
                } else {
                    (
                        format!(
                            "feels overruled ({} confidence)",
                            delta_text(c.delta, hidden)
                        ),
                        BAD,
                    )
                };
                ui.horizontal(|ui| {
                    portraits.show(ui, &face, name, 32.0, c.resigned);
                    ui.label(RichText::new(format!("{name} ({role}) {verb}")).color(color));
                });
            }
        }
        for ap in &r.appointments {
            ui.add_space(14.0);
            section(ui, &format!("NEW {}", ap.role.to_uppercase()));
            ui.horizontal(|ui| {
                portraits.show(ui, &game.portrait_id(&ap.advisor), &ap.name, 48.0, false);
                ui.vertical(|ui| {
                    ui.label(RichText::new(&ap.name).size(19.0).strong().color(GOOD));
                    ui.label(RichText::new(&ap.bio).italics());
                    ui.label(
                        RichText::new(format!(
                            "Replaces {}. Starts with a clean slate: no grudges, no favours owed.",
                            ap.replaces
                        ))
                        .small()
                        .color(MUTED),
                    );
                });
            });
        }
        if !r.events.is_empty() {
            ui.add_space(14.0);
            section(ui, "MEANWHILE…");
            for e in &r.events {
                ui.label(format!("• {}", e.text));
                if let Some(o) = &e.origin {
                    ui.label(
                        RichText::new(format!(
                            "   ↩ A consequence of “{}” — you chose “{}” ({})",
                            o.title,
                            o.choice,
                            when(game, o.turn)
                        ))
                        .small()
                        .italics()
                        .color(ECHO),
                    );
                }
                changes_row(ui, content, &e.changes, hidden);
            }
        }
        if let Some(el) = &r.election {
            ui.add_space(18.0);
            let (msg, color) = if el.won {
                ("RE-ELECTED", GOOD)
            } else {
                ("DEFEATED", BAD)
            };
            ui.label(
                RichText::new(format!(
                    "Election day: {} {:.1}% — {msg}",
                    content.world.election.party, el.share
                ))
                .size(26.0)
                .color(color),
            );
            if let Some(count) = &el.count {
                ui.add_space(6.0);
                election_table(ui, count);
                for line in count.explain(content) {
                    ui.label(RichText::new(line).size(16.0));
                }
            }
        }
        ui.add_space(20.0);
        let label = if r.ending.is_some() {
            "The verdict"
        } else {
            "Continue"
        };
        if big_button(ui, label).clicked() {
            cont = true;
        }
    });
    cont
}

fn consequence_line(
    ui: &mut egui::Ui,
    content: &Content,
    meter: &str,
    delta: i32,
    why: &str,
    hidden: bool,
) {
    let name = content
        .meter(meter)
        .map(|m| m.name.as_str())
        .unwrap_or(meter);
    let color = if delta >= 0 { GOOD } else { BAD };
    ui.horizontal_wrapped(|ui| {
        ui.label(
            RichText::new(format!("{name} {}", delta_text(delta, hidden)))
                .color(color)
                .strong(),
        );
        if !why.is_empty() {
            ui.label(RichText::new(format!("— {why}")).color(MUTED));
        }
    });
}

/// Votes and seats per party, yours first.
fn election_table(ui: &mut egui::Ui, count: &sim::election::Count) {
    egui::Grid::new("election_table")
        .num_columns(3)
        .spacing([18.0, 2.0])
        .show(ui, |ui| {
            for p in &count.parties {
                let partner = count.coalition.contains(&p.id);
                let color = if p.id == sim::election::YOUR_PARTY || partner {
                    GOOD
                } else {
                    MUTED
                };
                let yours = p.id == sim::election::YOUR_PARTY;
                let name = if yours {
                    format!("{YOUR_MARK} {} (your party)", p.name)
                } else if partner {
                    format!("{} (partner)", p.name)
                } else {
                    p.name.clone()
                };
                // Bold your own row so it stands out from your partners'.
                let cell = |text: String| {
                    let t = RichText::new(text).color(color);
                    if yours { t.strong() } else { t }
                };
                ui.label(cell(name));
                ui.label(cell(format!("{:.1}%", p.votes)));
                ui.label(cell(format!("{} seats", p.seats)));
                ui.end_row();
            }
        });
}
