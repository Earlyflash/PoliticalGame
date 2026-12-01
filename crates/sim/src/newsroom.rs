//! "The press as a second player": the papers dig for stories you hoped
//! stayed buried, and you can court them, trade with them or fight them.
//!
//! Configured in the `[newsroom]` section of `world.toml`. Each paper from
//! `press.toml` gets an appetite for scandal and a relationship with you
//! (kept in the game state, starting at 0). Each quarter the newsroom looks
//! at every `[[newsroom.story]]` whose `requires` hold and that hasn't run,
//! scores it for each paper and may run the best one. The roll uses a
//! [`Rng`](crate::rng::Rng) seeded from the game seed and the turn, so a
//! seed always runs the same stories, and adding stories never shifts the
//! game's main random stream.
//!
//! A story's chance (in percent) for one paper is its `juice`, plus the
//! paper's `appetite`, plus `side_bonus` when the story is the kind that
//! paper's side loves, plus `hostile_bonus` when the paper's slant opposes
//! your government's lean, minus `relation_weight` per point of goodwill.
//! It is capped at `max_chance`.
//!
//! Between dilemmas you may make one press move a quarter
//! (`[[newsroom.move]]`): each moves your relationship with the paper you
//! pick (and its rivals), and costs something.

use crate::content::{Effects, Reasons, Requirements};
use crate::press::Side;
use serde::{Deserialize, Serialize};

/// `[newsroom]` in `world.toml`. Off (no stories, no moves) when absent.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields, default)]
pub struct Newsroom {
    /// Look for a story every N quarters (0 = never).
    pub every: u32,
    /// No stories until this many decisions have been taken.
    pub min_decisions: u32,
    /// The highest chance, in percent, of a story running in a quarter.
    pub max_chance: i32,
    /// Chance points per point of a paper's goodwill towards you.
    pub relation_weight: i32,
    /// Goodwill runs from -limit to +limit.
    pub relation_limit: i32,
    /// Extra chance when a story is the kind the paper's side loves.
    pub side_bonus: i32,
    /// Extra chance when the paper's slant opposes your lean.
    pub hostile_bonus: i32,
    /// Log line when a story runs. `{paper}`, `{headline}`.
    pub text: String,
    pub paper: Vec<PaperDesk>,
    pub story: Vec<Story>,
    #[serde(rename = "move")]
    pub moves: Vec<PressMove>,
}

impl Default for Newsroom {
    fn default() -> Self {
        Self {
            every: 0,
            min_decisions: 0,
            max_chance: 60,
            relation_weight: 10,
            relation_limit: 3,
            side_bonus: 10,
            hostile_bonus: 10,
            text: "{paper} runs the story: “{headline}”".into(),
            paper: Vec::new(),
            story: Vec::new(),
            moves: Vec::new(),
        }
    }
}

/// How hungry one paper (by `press.toml` id) is for scandal.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PaperDesk {
    pub id: String,
    /// Chance points added to every story this paper considers.
    #[serde(default)]
    pub appetite: i32,
}

/// Something you did that a paper could find out about.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Story {
    pub id: String,
    /// When the story exists to be found (at least one flag).
    pub requires: Requirements,
    /// Base chance points: how big the story is.
    pub juice: i32,
    /// The side of paper that most wants it (`any` = neither).
    #[serde(default)]
    pub side: Side,
    pub headline: String,
    /// What happens when it runs, after the headline.
    pub text: String,
    #[serde(default)]
    pub effects: Effects,
    #[serde(default)]
    pub why: Reasons,
    #[serde(default)]
    pub set_flags: Vec<String>,
    /// A dilemma queued for the same quarter: the fallout you must handle.
    #[serde(default)]
    pub dilemma: Option<String>,
}

/// Something you can do to a paper between dilemmas.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PressMove {
    pub id: String,
    pub label: String,
    /// What the button's hover text says it does.
    #[serde(default)]
    pub description: String,
    /// Log line. `{paper}` is the paper's name.
    pub text: String,
    /// Change in that paper's goodwill.
    #[serde(default)]
    pub relation: i32,
    /// Change in every other paper's goodwill.
    #[serde(default)]
    pub rivals: i32,
    #[serde(default)]
    pub effects: Effects,
    /// Extra effects when the paper leans left (e.g. who rallies to you).
    #[serde(default)]
    pub if_left: Effects,
    /// Extra effects when the paper leans right.
    #[serde(default)]
    pub if_right: Effects,
    /// meter id -> why, for every meter in the three effect lists.
    #[serde(default)]
    pub why: Reasons,
    #[serde(default)]
    pub set_flags: Vec<String>,
}

impl PressMove {
    /// The move's effects on a paper of this side.
    pub fn effects_on(&self, side: Side) -> Effects {
        let mut out = self.effects.clone();
        let extra = match side {
            Side::Left => &self.if_left,
            Side::Right => &self.if_right,
            Side::Any => return out,
        };
        for (k, v) in extra {
            *out.entry(k.clone()).or_default() += v;
        }
        out
    }
}

/// A story that ran, for the log and for tests.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoryRun {
    pub turn: u32,
    pub story: String,
    pub paper: String,
}

/// A press move you made.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MoveTaken {
    pub turn: u32,
    pub action: String,
    pub paper: String,
}

/// Why a press move can't be made now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PressError {
    GameOver,
    UnknownMove,
    UnknownPaper,
    /// One press move a quarter.
    AlreadyThisQuarter,
}

impl std::fmt::Display for PressError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            PressError::GameOver => "the game is over",
            PressError::UnknownMove => "no such press move",
            PressError::UnknownPaper => "no such paper",
            PressError::AlreadyThisQuarter => "you have already dealt with the press this quarter",
        })
    }
}

impl std::error::Error for PressError {}

/// The chance, in percent, that a paper of `slant` and `appetite` runs
/// `story` against a government of average `lean`, given its `relation`
/// (goodwill) with you.
pub fn chance(
    n: &Newsroom,
    appetite: i32,
    slant: i32,
    story: &Story,
    lean: f32,
    relation: i32,
) -> i32 {
    let side = if slant < 0 { Side::Left } else { Side::Right };
    let mut c = story.juice + appetite;
    if story.side == side {
        c += n.side_bonus;
    }
    // A paper whose readers oppose the government digs harder.
    if (slant < 0 && lean > 0.5) || (slant > 0 && lean < -0.5) {
        c += n.hostile_bonus;
    }
    c -= relation * n.relation_weight;
    c.clamp(0, n.max_chance.max(0))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn story(side: Side) -> Story {
        Story {
            id: "s".into(),
            requires: Requirements::default(),
            juice: 20,
            side,
            headline: "h".into(),
            text: "t".into(),
            effects: Effects::new(),
            why: Reasons::new(),
            set_flags: Vec::new(),
            dilemma: None,
        }
    }

    #[test]
    fn keen_hostile_papers_dig_harder_and_goodwill_cools_them() {
        let n = Newsroom::default();
        let s = story(Side::Right);
        // Right paper, right story, left government: 20 + 5 + 10 + 10.
        assert_eq!(chance(&n, 5, 2, &s, -1.0, 0), 45);
        // Left paper, same story, same government: no bonuses.
        assert_eq!(chance(&n, 5, -2, &s, -1.0, 0), 25);
        // Courted twice: 20 points cooler.
        assert_eq!(chance(&n, 5, 2, &s, -1.0, 2), 25);
        // Fought: hotter, but never past the cap.
        assert_eq!(chance(&n, 5, 2, &s, -1.0, -3), 60);
        // Never below zero.
        assert_eq!(chance(&n, 0, -2, &story(Side::Any), 0.0, 3), 0);
    }

    #[test]
    fn move_effects_follow_the_papers_side() {
        let mut m = PressMove {
            id: "m".into(),
            label: "l".into(),
            description: String::new(),
            text: "t".into(),
            relation: -1,
            rivals: 0,
            effects: Effects::from([("press".into(), -2)]),
            if_left: Effects::from([("business".into(), 2)]),
            if_right: Effects::from([("workers".into(), 2)]),
            why: Reasons::new(),
            set_flags: Vec::new(),
        };
        assert_eq!(m.effects_on(Side::Left).get("business"), Some(&2));
        assert_eq!(m.effects_on(Side::Right).get("workers"), Some(&2));
        m.if_right.insert("press".into(), -1);
        assert_eq!(m.effects_on(Side::Right).get("press"), Some(&-3));
    }
}
