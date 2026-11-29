//! Elections: turn faction approval into votes, votes into seats, and seats
//! into a government. Pure functions over content; [`crate::Game`] calls
//! them with the live meters (and a national swing on election day).
//!
//! The model, in four steps:
//! 1. **Your vote.** In each faction, `conversion` of the voters who approve
//!    of you actually vote for you. Your national share is the
//!    faction-weighted sum, so 45% approval is roughly a 36% vote.
//! 2. **Opposition vote.** The rest of each faction's voters split between
//!    the opposition parties by their `appeal` to that faction.
//! 3. **Seats.** D'Hondt over `seats`, among parties over `threshold`%.
//! 4. **Government.** You govern with a majority of seats, alone or with
//!    partners. A party will partner you when the factions it speaks for
//!    approve of you at least `partner_min` (appeal-weighted).

use crate::content::Content;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Id used for the player's own party in results.
pub const YOUR_PARTY: &str = "government";

/// One party's showing in an election.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PartyResult {
    pub id: String,
    pub name: String,
    /// Share of the national vote, 0-100.
    pub votes: f32,
    pub seats: u32,
    /// Its voters approve of you enough for it to join your government.
    pub willing: bool,
}

/// What an election (or a projection of one) produced.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Count {
    /// Your party first, then the opposition in content order.
    pub parties: Vec<PartyResult>,
    pub total_seats: u32,
    /// Seats needed to govern: more than half.
    pub majority: u32,
    /// Ids of the parties you would govern with (empty = alone or not at all).
    pub coalition: Vec<String>,
    pub won: bool,
    /// Up to two factions whose low approval cost you most, with the vote
    /// share (points) each would have added at 50 approval.
    pub costliest: Vec<(String, f32)>,
}

impl Count {
    pub fn yours(&self) -> &PartyResult {
        &self.parties[0]
    }

    /// Your seats plus your partners' seats.
    pub fn coalition_seats(&self) -> u32 {
        self.yours().seats
            + self
                .parties
                .iter()
                .filter(|p| self.coalition.contains(&p.id))
                .map(|p| p.seats)
                .sum::<u32>()
    }

    /// Plain-language account of the result: what happened and why.
    pub fn explain(&self, content: &Content) -> Vec<String> {
        let mut out = Vec::new();
        let you = self.yours();
        let mut ranked: Vec<&PartyResult> = self.parties.iter().collect();
        ranked.sort_by(|a, b| b.seats.cmp(&a.seats).then(b.votes.total_cmp(&a.votes)));
        let place = ranked.iter().position(|p| p.id == you.id).unwrap_or(0);
        let place = match place {
            0 => "the largest party".to_string(),
            1 => format!("second, behind {}", ranked[0].name),
            _ => format!("in third place or lower, behind {}", ranked[0].name),
        };
        out.push(format!(
            "{} won {:.1}% of the vote and {} of {} seats: {place}. {} seats are needed to govern.",
            you.name, you.votes, you.seats, self.total_seats, self.majority
        ));
        let names = |ids: &[String]| -> String {
            let n: Vec<&str> = ids
                .iter()
                .filter_map(|id| self.parties.iter().find(|p| &p.id == id))
                .map(|p| p.name.as_str())
                .collect();
            n.join(" and ")
        };
        if self.won && self.coalition.is_empty() {
            out.push("You can govern alone.".into());
        } else if self.won {
            out.push(format!(
                "With {} you command {} seats and form a government.",
                names(&self.coalition),
                self.coalition_seats()
            ));
        } else {
            let willing: Vec<String> = self
                .parties
                .iter()
                .skip(1)
                .filter(|p| p.willing)
                .map(|p| p.id.clone())
                .collect();
            let reach = you.seats
                + self
                    .parties
                    .iter()
                    .skip(1)
                    .filter(|p| p.willing)
                    .map(|p| p.seats)
                    .sum::<u32>();
            if willing.is_empty() {
                out.push(format!(
                    "No party would join you: their voters no longer trust you. You are {} seats short.",
                    self.majority.saturating_sub(you.seats)
                ));
            } else {
                out.push(format!(
                    "Even with {} you reach only {reach} seats.",
                    names(&willing)
                ));
            }
        }
        if !self.costliest.is_empty() {
            let parts: Vec<String> = self
                .costliest
                .iter()
                .map(|(id, pts)| {
                    let name = content.meter(id).map(|m| m.name.as_str()).unwrap_or(id);
                    format!("{name} ({pts:.1} points)")
                })
                .collect();
            out.push(format!("Cost you most: {}.", parts.join(", ")));
        }
        out
    }
}

/// Count an election from faction approvals (faction id -> 0-100), after a
/// uniform national `swing` in approval points.
pub fn count(content: &Content, approval: &BTreeMap<String, f32>, swing: f32) -> Count {
    let world = &content.world;
    let cfg = &world.election;
    let total_w: f32 = world
        .factions
        .iter()
        .map(|f| f.weight)
        .sum::<f32>()
        .max(1e-6);
    let conversion = cfg.conversion.clamp(0.0, 1.0);
    let at = |id: &str| (approval.get(id).copied().unwrap_or(50.0) + swing).clamp(0.0, 100.0);

    let mut you = 0.0f32;
    let mut opp: Vec<f32> = vec![0.0; cfg.parties.len().max(1)];
    let mut costliest = Vec::new();
    for f in &world.factions {
        let share = f.weight / total_w;
        let a = at(&f.id);
        let mine = a * conversion;
        you += share * mine;
        if a < 50.0 && share > 0.0 {
            costliest.push((f.id.clone(), share * (50.0 - a) * conversion));
        }
        let rest = 100.0 - mine;
        let appeal: Vec<f32> = if cfg.parties.is_empty() {
            vec![1.0]
        } else {
            cfg.parties
                .iter()
                .map(|p| p.appeal.get(&f.id).copied().unwrap_or(0.0).max(0.0))
                .collect()
        };
        let sum: f32 = appeal.iter().sum();
        for (i, w) in appeal.iter().enumerate() {
            let part = if sum > 0.0 {
                w / sum
            } else {
                1.0 / appeal.len() as f32
            };
            opp[i] += share * rest * part;
        }
    }
    costliest.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    costliest.truncate(2);

    let mut parties = vec![PartyResult {
        id: YOUR_PARTY.into(),
        name: cfg.party.clone(),
        votes: you,
        seats: 0,
        willing: false,
    }];
    if cfg.parties.is_empty() {
        parties.push(PartyResult {
            id: "opposition".into(),
            name: "The opposition".into(),
            votes: opp[0],
            seats: 0,
            willing: false,
        });
    } else {
        for (p, v) in cfg.parties.iter().zip(&opp) {
            let w: f32 = p.appeal.values().map(|x| x.max(0.0)).sum();
            let mood = if w > 0.0 {
                p.appeal
                    .iter()
                    .map(|(id, x)| x.max(0.0) * at(id))
                    .sum::<f32>()
                    / w
            } else {
                0.0
            };
            parties.push(PartyResult {
                id: p.id.clone(),
                name: p.name.clone(),
                votes: *v,
                seats: 0,
                willing: p.partner_min.is_some_and(|m| mood >= m),
            });
        }
    }

    // D'Hondt. Ties go to the earlier party (yours first), deterministically.
    let total_seats = cfg.seats.max(1);
    let eligible: Vec<bool> = parties.iter().map(|p| p.votes >= cfg.threshold).collect();
    for _ in 0..total_seats {
        let mut best: Option<(usize, f32)> = None;
        for (i, p) in parties.iter().enumerate() {
            if !eligible[i] {
                continue;
            }
            let q = p.votes / (p.seats + 1) as f32;
            if best.is_none_or(|(_, b)| q > b) {
                best = Some((i, q));
            }
        }
        match best {
            Some((i, _)) => parties[i].seats += 1,
            None => break,
        }
    }

    // Government: you, then the biggest willing partners until a majority.
    let majority = total_seats / 2 + 1;
    let mut seats = parties[0].seats;
    let mut partners: Vec<&PartyResult> = parties.iter().skip(1).filter(|p| p.willing).collect();
    partners.sort_by_key(|p| std::cmp::Reverse(p.seats));
    let mut coalition = Vec::new();
    for p in partners {
        if seats >= majority {
            break;
        }
        seats += p.seats;
        coalition.push(p.id.clone());
    }
    let won = seats >= majority;
    if !won {
        coalition.clear();
    }
    Count {
        parties,
        total_seats,
        majority,
        coalition,
        won,
        costliest,
    }
}
