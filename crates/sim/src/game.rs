//! The turn engine. Pure and deterministic: given content + seed + the same
//! sequence of choices, it always produces the same game. No I/O here.

use crate::content::{Choice, Content, Dilemma, Effects, MeterRef, Requirements};
use crate::rng::Rng;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Ending {
    /// A meter crossed a fail line.
    Collapse { meter: String, text: String },
    /// Voted out at the end of a term.
    LostElection { term: u32, share: f32 },
    /// Served every term. The "win".
    Retired { terms: u32 },
}

impl Ending {
    pub fn is_win(&self) -> bool {
        matches!(self, Ending::Retired { .. })
    }

    /// Short machine-friendly cause, used for balance reports.
    pub fn cause(&self) -> String {
        match self {
            Ending::Collapse { meter, .. } => format!("collapse:{meter}"),
            Ending::LostElection { term, .. } => format!("lost_election:term{term}"),
            Ending::Retired { .. } => "retired".into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ElectionResult {
    pub term: u32,
    pub share: f32,
    pub won: bool,
    /// faction id -> approval at the time of the vote
    pub breakdown: BTreeMap<String, i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Scheduled {
    due: u32,
    text: String,
    effects: Effects,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogEntry {
    pub turn: u32,
    pub text: String,
    pub changes: Effects,
}

/// Everything that happened as a result of one choice, for the UI to show.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TurnReport {
    pub outcome: String,
    /// Net change per meter caused directly by the choice.
    pub changes: Effects,
    /// Things that happened while the clock advanced (delayed effects, drift...).
    pub events: Vec<LogEntry>,
    pub election: Option<ElectionResult>,
    pub ending: Option<Ending>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GameError {
    GameOver,
    NoDilemma,
    InvalidOption(usize),
}

impl std::fmt::Display for GameError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GameError::GameOver => write!(f, "the game is over"),
            GameError::NoDilemma => write!(f, "no dilemma is pending"),
            GameError::InvalidOption(i) => write!(f, "option {i} is not available"),
        }
    }
}

impl std::error::Error for GameError {}

/// Serializable game state (save games = this struct + content version).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameState {
    /// 0-based turn counter.
    pub turn: u32,
    pub values: BTreeMap<String, i32>,
    pub flags: BTreeSet<String>,
    /// dilemma id -> turn it last fired
    pub seen: BTreeMap<String, u32>,
    pub current: Option<String>,
    pub elections: Vec<ElectionResult>,
    pub ending: Option<Ending>,
    pub log: Vec<LogEntry>,
    scheduled: Vec<Scheduled>,
    /// (due turn, dilemma id)
    queued: Vec<(u32, String)>,
    rng: Rng,
}

pub struct Game {
    pub content: Arc<Content>,
    pub state: GameState,
}

impl Game {
    pub fn new(content: Arc<Content>, seed: u64) -> Self {
        let values = content.meters().map(|m| (m.id.clone(), m.start)).collect();
        let mut game = Self {
            content,
            state: GameState {
                turn: 0,
                values,
                flags: BTreeSet::new(),
                seen: BTreeMap::new(),
                current: None,
                elections: Vec::new(),
                ending: None,
                log: Vec::new(),
                scheduled: Vec::new(),
                queued: Vec::new(),
                rng: Rng::new(seed),
            },
        };
        game.draw_next(&mut Vec::new());
        game
    }

    pub fn is_over(&self) -> bool {
        self.state.ending.is_some()
    }

    pub fn value(&self, id: &str) -> i32 {
        self.state.values.get(id).copied().unwrap_or(0)
    }

    /// 1-based term number.
    pub fn term(&self) -> u32 {
        self.state.turn / self.content.world.game.turns_per_term + 1
    }

    /// 1-based turn within the current term.
    pub fn turn_in_term(&self) -> u32 {
        self.state.turn % self.content.world.game.turns_per_term + 1
    }

    pub fn current_dilemma(&self) -> Option<&Dilemma> {
        self.state
            .current
            .as_deref()
            .and_then(|id| self.content.dilemma(id))
    }

    /// Options the player may pick right now, with their original indices.
    /// If requirements would hide every option, all are shown (never stall).
    pub fn available_options(&self) -> Vec<(usize, &Choice)> {
        let Some(d) = self.current_dilemma() else {
            return Vec::new();
        };
        let avail: Vec<_> = d
            .options
            .iter()
            .enumerate()
            .filter(|(_, c)| self.meets(&c.requires))
            .collect();
        if avail.is_empty() {
            d.options.iter().enumerate().collect()
        } else {
            avail
        }
    }

    /// Projected vote share if an election were held now (no noise).
    pub fn projected_vote(&self) -> f32 {
        let factions = &self.content.world.factions;
        let total: f32 = factions.iter().map(|f| f.weight).sum();
        if total <= 0.0 {
            return 50.0;
        }
        factions
            .iter()
            .map(|f| f.weight * self.value(&f.id) as f32)
            .sum::<f32>()
            / total
    }

    pub fn choose(&mut self, option: usize) -> Result<TurnReport, GameError> {
        if self.is_over() {
            return Err(GameError::GameOver);
        }
        let content = Arc::clone(&self.content);
        let id = self.state.current.clone().ok_or(GameError::NoDilemma)?;
        let dilemma = content.dilemma(&id).ok_or(GameError::NoDilemma)?;
        if !self.available_options().iter().any(|(i, _)| *i == option) {
            return Err(GameError::InvalidOption(option));
        }
        let choice = &dilemma.options[option];
        let turn = self.state.turn;

        let changes = self.apply(&choice.effects);
        for f in &choice.set_flags {
            self.state.flags.insert(f.clone());
        }
        for f in &choice.clear_flags {
            self.state.flags.remove(f);
        }
        for d in &choice.delayed {
            self.state.scheduled.push(Scheduled {
                due: turn + d.in_turns,
                text: d.text.clone(),
                effects: d.effects.clone(),
            });
        }
        if let Some(next) = &choice.followup {
            self.state
                .queued
                .push((turn + choice.followup_in.max(1), next.clone()));
        }
        let outcome = if choice.outcome.is_empty() {
            choice.label.clone()
        } else {
            choice.outcome.clone()
        };
        self.state.log.push(LogEntry {
            turn,
            text: format!("{}: {}", dilemma.title, outcome),
            changes: changes.clone(),
        });
        self.state.current = None;

        let mut report = TurnReport {
            outcome,
            changes,
            ..Default::default()
        };
        self.advance(&mut report);
        Ok(report)
    }

    fn advance(&mut self, report: &mut TurnReport) {
        // Collapse can happen immediately from the choice itself.
        if self.check_collapse(report) {
            return;
        }
        let cfg = self.content.world.game.clone();
        // Loop handles "quiet" turns where nothing is eligible.
        loop {
            self.state.turn += 1;
            let turn = self.state.turn;

            // Drift.
            let drift: Effects = self
                .content
                .meters()
                .filter(|m| m.per_turn != 0 && turn.is_multiple_of(m.drift_every.max(1)))
                .map(|m| (m.id.clone(), m.per_turn))
                .collect();
            if !drift.is_empty() {
                self.apply(&drift);
            }

            // Delayed consequences.
            let (due, later): (Vec<_>, Vec<_>) = std::mem::take(&mut self.state.scheduled)
                .into_iter()
                .partition(|s| s.due <= turn);
            self.state.scheduled = later;
            for s in due {
                let changes = self.apply(&s.effects);
                let entry = LogEntry {
                    turn,
                    text: s.text,
                    changes,
                };
                self.state.log.push(entry.clone());
                report.events.push(entry);
            }

            if self.check_collapse(report) {
                return;
            }

            // Election at the end of each term.
            if turn.is_multiple_of(cfg.turns_per_term) {
                let term = turn / cfg.turns_per_term;
                let noise = self.state.rng.symmetric(cfg.election_noise);
                let share = (self.projected_vote() + noise).clamp(0.0, 100.0);
                let won = share >= cfg.win_threshold;
                let result = ElectionResult {
                    term,
                    share,
                    won,
                    breakdown: self
                        .content
                        .world
                        .factions
                        .iter()
                        .map(|f| (f.id.clone(), self.value(&f.id)))
                        .collect(),
                };
                self.state.elections.push(result.clone());
                report.election = Some(result);
                if !won {
                    self.end(Ending::LostElection { term, share }, report);
                    return;
                }
                if term >= cfg.terms {
                    self.end(Ending::Retired { terms: term }, report);
                    return;
                }
            }

            if self.draw_next(&mut report.events) {
                return;
            }
        }
    }

    fn end(&mut self, ending: Ending, report: &mut TurnReport) {
        self.state.ending = Some(ending.clone());
        self.state.current = None;
        report.ending = Some(ending);
    }

    fn check_collapse(&mut self, report: &mut TurnReport) -> bool {
        let hit = self.content.meters().find(|m| {
            let v = self.value(&m.id);
            m.fail_below.is_some_and(|t| v <= t) || m.fail_above.is_some_and(|t| v >= t)
        });
        if let Some(m) = hit {
            let ending = Ending::Collapse {
                meter: m.id.clone(),
                text: m.fail_text.clone(),
            };
            self.end(ending, report);
            true
        } else {
            false
        }
    }

    /// Apply effects with clamping; returns the actual change per meter.
    fn apply(&mut self, effects: &Effects) -> Effects {
        let mut out = Effects::new();
        for (id, delta) in effects {
            let Some(def) = self.content.meter(id) else {
                continue; // validator catches unknown ids
            };
            let (lo, hi) = (def.min, def.max);
            let v = self.state.values.entry(id.clone()).or_insert(def.start);
            let before = *v;
            *v = (*v + delta).clamp(lo, hi);
            if *v != before {
                *out.entry(id.clone()).or_default() += *v - before;
            }
        }
        out
    }

    pub fn meets(&self, r: &Requirements) -> bool {
        let t = self.state.turn;
        r.min_turn.is_none_or(|m| t >= m)
            && r.max_turn.is_none_or(|m| t <= m)
            && r.flags.iter().all(|f| self.state.flags.contains(f))
            && !r.not_flags.iter().any(|f| self.state.flags.contains(f))
            && r.min.iter().all(|(k, v)| self.value(k) >= *v)
            && r.max.iter().all(|(k, v)| self.value(k) <= *v)
    }

    fn eligible(&self, d: &Dilemma) -> bool {
        if d.followup_only {
            return false;
        }
        if let Some(&last) = self.state.seen.get(&d.id)
            && (d.once || self.state.turn.saturating_sub(last) < d.cooldown.max(1))
        {
            return false;
        }
        self.meets(&d.requires)
    }

    /// Pick the next dilemma. Returns true if one is now pending.
    fn draw_next(&mut self, events: &mut Vec<LogEntry>) -> bool {
        let turn = self.state.turn;

        // Followups take priority, oldest first.
        self.state.queued.sort();
        if let Some(pos) = self.state.queued.iter().position(|(due, id)| {
            *due <= turn
                && self
                    .content
                    .dilemma(id)
                    .is_some_and(|d| self.meets(&d.requires))
        }) {
            let (_, id) = self.state.queued.remove(pos);
            self.state.seen.insert(id.clone(), turn);
            self.state.current = Some(id);
            return true;
        }

        let pool: Vec<(usize, u32)> = self
            .content
            .dilemmas
            .iter()
            .enumerate()
            .filter(|(_, d)| self.eligible(d))
            .map(|(i, d)| (i, d.weight.max(1)))
            .collect();
        let total: u64 = pool.iter().map(|(_, w)| *w as u64).sum();
        if total == 0 {
            let entry = LogEntry {
                turn,
                text: format!(
                    "A quiet {}.",
                    self.content.world.game.turn_label.to_lowercase()
                ),
                changes: Effects::new(),
            };
            self.state.log.push(entry.clone());
            events.push(entry);
            return false;
        }
        let mut roll = self.state.rng.below(total);
        let mut picked = pool[0].0;
        for (i, w) in pool {
            if roll < w as u64 {
                picked = i;
                break;
            }
            roll -= w as u64;
        }
        let id = self.content.dilemmas[picked].id.clone();
        self.state.seen.insert(id.clone(), turn);
        self.state.current = Some(id);
        true
    }

    /// Effects of a choice that are visible up-front (immediate only).
    pub fn preview(&self, choice: &Choice) -> Effects {
        choice.effects.clone()
    }

    pub fn meter_kind(&self, id: &str) -> Option<MeterRef> {
        self.content.meter_ref(id)
    }
}
