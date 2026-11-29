//! Monte-Carlo balance testing: play thousands of games with simple bot
//! policies and report how the content behaves. This is the second gate for
//! automated changes — it catches "solved" dilemmas, dead content and
//! difficulty drift that a static validator can't see.

use crate::content::{Choice, Content, MeterRef};
use crate::game::Game;
use crate::rng::Rng;
use serde::Serialize;
use std::collections::BTreeMap;
use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Policy {
    /// Uniformly random choices: a floor. Should mostly lose.
    Random,
    /// One-step lookahead maximising a survival + popularity heuristic:
    /// a stand-in for a competent player. Should win a fair share.
    Greedy,
    /// Only cares about the vote; ignores the treasury etc.
    Populist,
}

impl std::str::FromStr for Policy {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "random" => Ok(Policy::Random),
            "greedy" => Ok(Policy::Greedy),
            "populist" => Ok(Policy::Populist),
            _ => Err(format!("unknown policy '{s}' (random|greedy|populist)")),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct DilemmaStats {
    pub fired: u64,
    /// Fraction of times each option was picked (by index).
    pub pick_share: Vec<f64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct BalanceReport {
    pub policy: Policy,
    pub runs: u64,
    pub win_rate: f64,
    pub mean_turns: f64,
    pub endings: BTreeMap<String, u64>,
    pub mean_final: BTreeMap<String, f64>,
    pub dilemmas: BTreeMap<String, DilemmaStats>,
    /// Non-followup dilemmas that never fired across all runs.
    pub never_fired: Vec<String>,
    /// (dilemma, option index, share) where one option dominates.
    pub dominant_options: Vec<(String, usize, f64)>,
}

pub const DOMINANT_THRESHOLD: f64 = 0.97;

pub fn run(content: Arc<Content>, policy: Policy, runs: u64, seed: u64) -> BalanceReport {
    let mut wins = 0u64;
    let mut turns = 0u64;
    let mut endings: BTreeMap<String, u64> = BTreeMap::new();
    let mut final_sum: BTreeMap<String, f64> = BTreeMap::new();
    let mut picks: BTreeMap<String, Vec<u64>> = content
        .dilemmas
        .iter()
        .map(|d| (d.id.clone(), vec![0; d.options.len()]))
        .collect();

    let mut seeder = Rng::new(seed);
    for _ in 0..runs {
        let mut game = Game::new(Arc::clone(&content), seeder.next_u64());
        let mut bot = Rng::new(seeder.next_u64());
        let guard = content.total_turns() as usize * 4 + 16;
        for _ in 0..guard {
            if game.is_over() {
                break;
            }
            let Some(d) = game.current_dilemma() else {
                break;
            };
            let id = d.id.clone();
            let opts = game.available_options();
            let pick = match policy {
                Policy::Random => opts[bot.below(opts.len() as u64) as usize].0,
                Policy::Greedy | Policy::Populist => best_option(&game, &opts, policy, &mut bot),
            };
            if let Some(v) = picks.get_mut(&id) {
                v[pick] += 1;
            }
            if game.choose(pick).is_err() {
                break;
            }
        }
        turns += game.state.turn as u64;
        match &game.state.ending {
            Some(e) => {
                if e.is_win() {
                    wins += 1;
                }
                *endings.entry(e.cause()).or_default() += 1;
            }
            None => *endings.entry("stalled".into()).or_default() += 1,
        }
        for (k, v) in &game.state.values {
            *final_sum.entry(k.clone()).or_default() += *v as f64;
        }
    }

    let n = runs.max(1) as f64;
    let mut dilemmas = BTreeMap::new();
    let mut never_fired = Vec::new();
    let mut dominant_options = Vec::new();
    for d in &content.dilemmas {
        let counts = &picks[&d.id];
        let fired: u64 = counts.iter().sum();
        let pick_share: Vec<f64> = counts
            .iter()
            .map(|c| {
                if fired == 0 {
                    0.0
                } else {
                    *c as f64 / fired as f64
                }
            })
            .collect();
        if fired == 0 && !d.followup_only {
            never_fired.push(d.id.clone());
        }
        if fired >= 20
            && policy != Policy::Random
            && let Some((i, s)) = pick_share
                .iter()
                .enumerate()
                .max_by(|a, b| a.1.total_cmp(b.1))
            && *s >= DOMINANT_THRESHOLD
        {
            dominant_options.push((d.id.clone(), i, *s));
        }
        dilemmas.insert(d.id.clone(), DilemmaStats { fired, pick_share });
    }

    BalanceReport {
        policy,
        runs,
        win_rate: wins as f64 / n,
        mean_turns: turns as f64 / n,
        endings,
        mean_final: final_sum.into_iter().map(|(k, v)| (k, v / n)).collect(),
        dilemmas,
        never_fired,
        dominant_options,
    }
}

fn best_option(game: &Game, opts: &[(usize, &Choice)], policy: Policy, rng: &mut Rng) -> usize {
    let mut best = (f64::NEG_INFINITY, opts[0].0);
    for (i, c) in opts {
        // Tiny jitter breaks ties without biasing to option 0.
        let s = score(game, c, policy) + cabinet_score(game, *i, policy) + rng.unit() * 0.01;
        if s > best.0 {
            best = (s, *i);
        }
    }
    best.1
}

/// Keeping ministers on side: small value per point, steep penalty for
/// pushing someone toward resignation (worse the closer to collapse).
fn cabinet_score(game: &Game, option: usize, policy: Policy) -> f64 {
    let Some(d) = game.current_dilemma() else {
        return 0.0;
    };
    let cfg = &game.content.world.cabinet;
    let weight = if policy == Policy::Populist { 0.1 } else { 0.4 };
    let pressure = 1.0 + game.state.resigned.len() as f64;
    let mut s = 0.0;
    for (adv, delta) in game.cabinet_deltas(d, option) {
        s += delta as f64 * weight;
        let after = game.confidence(&adv) + delta;
        let gap = (after - cfg.resign_below) as f64;
        if gap < 15.0 {
            s -= (15.0 - gap.max(0.0)).powi(2) * 0.3 * pressure;
        }
    }
    s
}

/// Heuristic value of a choice: weighted meter deltas plus a steep penalty
/// for approaching a fail line. Delayed effects are discounted.
fn score(game: &Game, c: &Choice, policy: Policy) -> f64 {
    let content = &game.content;
    let total_w: f32 = content.world.factions.iter().map(|f| f.weight).sum();
    let mut projected = game.state.values.clone();
    let add =
        |effects: &crate::content::Effects, factor: f64, projected: &mut BTreeMap<String, i32>| {
            let mut s = 0.0;
            for (k, d) in effects {
                let Some(def) = content.meter(k) else {
                    continue;
                };
                let w = match content.meter_ref(k) {
                    Some(MeterRef::Faction(_)) => {
                        let share = (def.weight / total_w.max(1e-6)) as f64;
                        share * 6.0
                    }
                    _ if policy == Policy::Populist => 0.1,
                    _ => 1.0,
                };
                // Scarcity: a point matters more when the meter is low.
                let cur = projected.get(k).copied().unwrap_or(def.start);
                let span = (def.max - def.min).max(1) as f64;
                let frac = (cur - def.min) as f64 / span;
                let scarcity = (1.6 - frac * 1.2).clamp(0.4, 1.6);
                s += *d as f64 * w * factor * scarcity;
                let v = projected.entry(k.clone()).or_insert(def.start);
                *v = (*v + d).clamp(def.min, def.max);
            }
            s
        };
    let mut s = add(&c.effects, 1.0, &mut projected);
    for d in &c.delayed {
        s += add(&d.effects, 0.6 * d.chance as f64, &mut projected);
    }
    for cb in game.active_callbacks(c) {
        s += add(&cb.effects, 1.0, &mut projected);
        for d in &cb.delayed {
            s += add(&d.effects, 0.6 * d.chance as f64, &mut projected);
        }
    }
    // Danger: distance to any fail line after the move.
    for m in content.meters() {
        let v = projected.get(&m.id).copied().unwrap_or(m.start);
        let gap = match (m.fail_below, m.fail_above) {
            (Some(lo), _) if v - lo < 15 => Some(v - lo),
            (_, Some(hi)) if hi - v < 15 => Some(hi - v),
            _ => None,
        };
        if let Some(g) = gap {
            let g = g.max(0) as f64;
            s -= (15.0 - g).powi(2) * 0.4;
        }
    }
    s
}
