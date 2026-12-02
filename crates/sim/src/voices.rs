//! Voices from the street: after each decision, two or three ordinary
//! people from the factions it moved most say what they make of it, so a
//! choice lands on people rather than on a bar ("Workers −4").
//!
//! Lines live in `content/voices.toml`: a pool per faction and mood, plus
//! optional lines for one dilemma (or one option of it) that take the
//! pool's place. Picking is pure and deterministic: it uses its own
//! [`Rng`] seeded from the game's seed and the turn, so it never touches
//! the game's random stream and the same game always hears the same voices.

use crate::content::Content;
use crate::game::{Game, TurnReport};
use crate::rng::Rng;
use serde::{Deserialize, Serialize};

/// Most voices shown after one decision.
pub const MAX_VOICES: usize = 3;
/// A fall this big (or bigger) makes a faction angry rather than worried.
pub const ANGRY_AT: i32 = -4;

/// How a faction took the decision.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mood {
    Pleased,
    Worried,
    Angry,
}

impl Mood {
    pub const ALL: [Mood; 3] = [Mood::Pleased, Mood::Worried, Mood::Angry];

    /// The mood a change in a faction's approval puts it in.
    pub fn of(delta: i32) -> Mood {
        if delta > 0 {
            Mood::Pleased
        } else if delta <= ANGRY_AT {
            Mood::Angry
        } else {
            Mood::Worried
        }
    }
}

/// One person and what they said.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Line {
    /// The faction they belong to.
    pub faction: String,
    /// Pool lines need a mood; a dilemma line without one fits any mood.
    #[serde(default)]
    pub mood: Option<Mood>,
    /// Ties the line to one dilemma, where it replaces the pool.
    #[serde(default)]
    pub dilemma: Option<String>,
    /// With `dilemma`: only after this option (its label).
    #[serde(default)]
    pub choice: Option<String>,
    /// First name, e.g. "Mara".
    pub name: String,
    /// Their job, e.g. "docker".
    pub job: String,
    /// Where they live, e.g. "Selm".
    pub place: String,
    /// What they said, without quotation marks.
    pub text: String,
}

/// `voices.toml`.
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Voices {
    #[serde(default)]
    pub line: Vec<Line>,
}

/// A voice picked for a report.
#[derive(Debug, Clone, PartialEq)]
pub struct StreetVoice<'a> {
    /// The faction's id.
    pub faction: &'a str,
    pub mood: Mood,
    /// How far the faction moved.
    pub delta: i32,
    pub line: &'a Line,
}

impl Game {
    /// Up to [`MAX_VOICES`] people from the factions this turn's decision
    /// moved most, biggest move first (falls before rises on a tie).
    pub fn street_voices(&self, r: &TurnReport) -> Vec<StreetVoice<'_>> {
        let decision = if r.deferred {
            None
        } else {
            self.state.history.last()
        };
        let turn = decision.map_or(self.state.turn, |o| o.turn);
        let mut moved: Vec<(usize, &str, i32)> = self
            .content
            .world
            .factions
            .iter()
            .enumerate()
            .filter_map(|(i, f)| {
                let d = r.changes.get(&f.id).copied().unwrap_or(0);
                (d != 0).then_some((i, f.id.as_str(), d))
            })
            .collect();
        moved.sort_by_key(|&(i, _, d)| (std::cmp::Reverse(d.abs()), d, i));
        moved.truncate(MAX_VOICES);
        moved
            .into_iter()
            .filter_map(|(i, faction, delta)| {
                let mood = Mood::of(delta);
                let seed = self.state.seed
                    ^ (turn as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
                    ^ (i as u64 + 1).wrapping_mul(0xD1B5_4A32_D192_ED03);
                let line = pick(
                    &self.content,
                    decision.map(|o| (o.dilemma.as_str(), o.choice.as_str())),
                    faction,
                    mood,
                    &mut Rng::new(seed),
                )?;
                Some(StreetVoice {
                    faction,
                    mood,
                    delta,
                    line,
                })
            })
            .collect()
    }
}

/// A line for `faction` in `mood`: the decision's own lines if it has any
/// for this faction (an option's lines before the dilemma's), else the pool.
fn pick<'a>(
    content: &'a Content,
    decision: Option<(&str, &str)>,
    faction: &str,
    mood: Mood,
    rng: &mut Rng,
) -> Option<&'a Line> {
    let lines = &content.voices.line;
    let fits = |l: &&Line| l.faction == faction && l.mood.is_none_or(|m| m == mood);
    let mut candidates: Vec<&Line> = Vec::new();
    if let Some((dilemma, choice)) = decision {
        let own = |l: &&Line| l.dilemma.as_deref() == Some(dilemma);
        candidates = lines
            .iter()
            .filter(own)
            .filter(fits)
            .filter(|l| l.choice.as_deref() == Some(choice))
            .collect();
        if candidates.is_empty() {
            candidates = lines
                .iter()
                .filter(own)
                .filter(fits)
                .filter(|l| l.choice.is_none())
                .collect();
        }
    }
    if candidates.is_empty() {
        candidates = lines
            .iter()
            .filter(|l| l.dilemma.is_none())
            .filter(fits)
            .collect();
    }
    let n = candidates.len() as u64;
    (n > 0).then(|| candidates[rng.below(n) as usize])
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;
    use std::sync::Arc;

    fn content() -> Arc<Content> {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
        Arc::new(Content::load_dir(dir).expect("content loads"))
    }

    #[test]
    fn moods_follow_the_size_of_the_move() {
        assert_eq!(Mood::of(3), Mood::Pleased);
        assert_eq!(Mood::of(-1), Mood::Worried);
        assert_eq!(Mood::of(ANGRY_AT), Mood::Angry);
    }

    #[test]
    fn voices_come_from_the_factions_that_moved_most_and_repeat_exactly() {
        let content = content();
        let mut seen_any = false;
        for seed in 0..20 {
            let mut a = Game::new(content.clone(), seed);
            let mut b = Game::new(content.clone(), seed);
            for _ in 0..6 {
                if a.is_over() {
                    break;
                }
                let ra = a.choose(0).expect("choice");
                let rb = b.choose(0).expect("choice");
                let va = a.street_voices(&ra);
                let vb = b.street_voices(&rb);
                assert_eq!(va, vb, "same seed, same voices");
                assert!(va.len() <= MAX_VOICES);
                for w in va.windows(2) {
                    assert!(w[0].delta.abs() >= w[1].delta.abs(), "biggest move first");
                }
                for v in &va {
                    assert_eq!(v.line.faction, v.faction);
                    assert_eq!(v.mood, Mood::of(v.delta));
                    assert_eq!(ra.changes.get(v.faction).copied(), Some(v.delta));
                    seen_any = true;
                }
            }
        }
        assert!(seen_any, "some decision should move a faction");
    }

    #[test]
    fn a_dilemma_line_replaces_the_pool() {
        let mut c = (*content()).clone();
        let d = c.dilemmas[0].id.clone();
        let label = c.dilemmas[0].options[0].label.clone();
        let line = |choice: Option<&str>, text: &str| Line {
            faction: "workers".into(),
            mood: None,
            dilemma: Some(d.clone()),
            choice: choice.map(str::to_string),
            name: "Mara".into(),
            job: "docker".into(),
            place: "Selm".into(),
            text: text.into(),
        };
        c.voices.line.push(line(None, "any option"));
        c.voices.line.push(line(Some(&label), "this option"));
        let mut rng = Rng::new(1);
        let got = pick(&c, Some((&d, &label)), "workers", Mood::Angry, &mut rng).unwrap();
        assert_eq!(got.text, "this option");
        let got = pick(&c, Some((&d, "other")), "workers", Mood::Pleased, &mut rng).unwrap();
        assert_eq!(got.text, "any option");
        let got = pick(&c, None, "workers", Mood::Pleased, &mut rng).unwrap();
        assert!(got.dilemma.is_none());
    }
}
