//! Content model: everything the game knows about the world is loaded from
//! TOML files under `content/`. Adding a dilemma should never require a code
//! change — that is what lets the automated pipeline grow the game safely.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::fmt;
use std::path::{Path, PathBuf};

/// A map of meter id -> change. Meter ids are stat or faction ids.
pub type Effects = BTreeMap<String, i32>;

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct GameConfig {
    pub title: String,
    pub country: String,
    #[serde(default = "default_leader_title")]
    pub leader_title: String,
    #[serde(default = "default_turn_label")]
    pub turn_label: String,
    pub turns_per_term: u32,
    pub terms: u32,
    /// Vote share (0-100) needed to win re-election.
    #[serde(default = "default_win_threshold")]
    pub win_threshold: f32,
    /// Max random swing (+/-) applied to the vote on election day.
    #[serde(default = "default_election_noise")]
    pub election_noise: f32,
}

fn default_leader_title() -> String {
    "President".into()
}
fn default_turn_label() -> String {
    "Quarter".into()
}
fn default_win_threshold() -> f32 {
    50.0
}
fn default_election_noise() -> f32 {
    3.0
}

/// A bounded value the player manages. Used for both national stats
/// (treasury, stability...) and faction approval (unions, military...).
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct MeterDef {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    pub start: i32,
    #[serde(default)]
    pub min: i32,
    #[serde(default = "default_max")]
    pub max: i32,
    /// Drift applied every `drift_every` turns.
    #[serde(default)]
    pub per_turn: i32,
    #[serde(default = "one")]
    pub drift_every: u32,
    /// Game over when the value is at or below this.
    #[serde(default)]
    pub fail_below: Option<i32>,
    /// Game over when the value is at or above this.
    #[serde(default)]
    pub fail_above: Option<i32>,
    #[serde(default)]
    pub fail_text: String,
    /// Factions only: share of the electorate this faction sways.
    #[serde(default)]
    pub weight: f32,
}

fn default_max() -> i32 {
    100
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AdvisorDef {
    pub id: String,
    pub name: String,
    pub role: String,
    #[serde(default)]
    pub faction: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct World {
    pub game: GameConfig,
    #[serde(default)]
    pub stats: Vec<MeterDef>,
    #[serde(default)]
    pub factions: Vec<MeterDef>,
    #[serde(default)]
    pub advisors: Vec<AdvisorDef>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Requirements {
    #[serde(default)]
    pub min_turn: Option<u32>,
    #[serde(default)]
    pub max_turn: Option<u32>,
    #[serde(default)]
    pub flags: Vec<String>,
    #[serde(default)]
    pub not_flags: Vec<String>,
    /// meter id -> value must be >= this
    #[serde(default)]
    pub min: BTreeMap<String, i32>,
    /// meter id -> value must be <= this
    #[serde(default)]
    pub max: BTreeMap<String, i32>,
}

impl Requirements {
    pub fn is_empty(&self) -> bool {
        self.min_turn.is_none()
            && self.max_turn.is_none()
            && self.flags.is_empty()
            && self.not_flags.is_empty()
            && self.min.is_empty()
            && self.max.is_empty()
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Delayed {
    pub in_turns: u32,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub effects: Effects,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Choice {
    pub label: String,
    #[serde(default)]
    pub description: String,
    /// Shown to the player after choosing.
    #[serde(default)]
    pub outcome: String,
    #[serde(default)]
    pub effects: Effects,
    #[serde(default)]
    pub set_flags: Vec<String>,
    #[serde(default)]
    pub clear_flags: Vec<String>,
    #[serde(default)]
    pub delayed: Vec<Delayed>,
    /// Dilemma id to queue up after this choice.
    #[serde(default)]
    pub followup: Option<String>,
    #[serde(default = "one")]
    pub followup_in: u32,
    /// Option is hidden unless these hold.
    #[serde(default)]
    pub requires: Requirements,
}

fn one() -> u32 {
    1
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Dilemma {
    pub id: String,
    pub title: String,
    pub text: String,
    #[serde(default)]
    pub advisor: Option<String>,
    #[serde(default = "default_weight")]
    pub weight: u32,
    #[serde(default)]
    pub tags: Vec<String>,
    /// If true (default) the dilemma fires at most once per game.
    #[serde(default = "yes")]
    pub once: bool,
    /// Minimum turns between repeats when `once = false`.
    #[serde(default)]
    pub cooldown: u32,
    /// Only reachable via another choice's `followup`.
    #[serde(default)]
    pub followup_only: bool,
    #[serde(default)]
    pub requires: Requirements,
    pub options: Vec<Choice>,
    /// Filled in by the loader, not authored.
    #[serde(skip)]
    pub source: PathBuf,
}

fn default_weight() -> u32 {
    10
}
fn yes() -> bool {
    true
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct DilemmaFile {
    #[serde(default)]
    dilemma: Vec<Dilemma>,
}

#[derive(Debug)]
pub struct ContentError {
    pub file: PathBuf,
    pub message: String,
}

impl fmt::Display for ContentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.file.display(), self.message)
    }
}

impl std::error::Error for ContentError {}

/// All loaded game content. Immutable once loaded.
#[derive(Debug, Clone)]
pub struct Content {
    pub world: World,
    pub dilemmas: Vec<Dilemma>,
    dilemma_index: HashMap<String, usize>,
    meter_index: HashMap<String, MeterRef>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeterRef {
    Stat(usize),
    Faction(usize),
}

impl Content {
    /// Load `world.toml` and every `*.toml` under `dilemmas/` (recursively,
    /// in sorted order so loading is deterministic).
    pub fn load_dir(dir: impl AsRef<Path>) -> Result<Self, ContentError> {
        let dir = dir.as_ref();
        let world_path = dir.join("world.toml");
        let world: World = parse_file(&world_path)?;

        let mut files = Vec::new();
        collect_toml(&dir.join("dilemmas"), &mut files).map_err(|e| ContentError {
            file: dir.join("dilemmas"),
            message: e.to_string(),
        })?;
        files.sort();

        let mut dilemmas = Vec::new();
        for f in files {
            let parsed: DilemmaFile = parse_file(&f)?;
            for mut d in parsed.dilemma {
                d.source = f.clone();
                dilemmas.push(d);
            }
        }
        Ok(Self::from_parts(world, dilemmas))
    }

    /// Build content from in-memory TOML strings (used by tests).
    pub fn from_strs(world: &str, dilemma_files: &[&str]) -> Result<Self, ContentError> {
        let world: World = toml::from_str(world).map_err(|e| ContentError {
            file: "world.toml".into(),
            message: e.to_string(),
        })?;
        let mut dilemmas = Vec::new();
        for (i, src) in dilemma_files.iter().enumerate() {
            let parsed: DilemmaFile = toml::from_str(src).map_err(|e| ContentError {
                file: format!("inline-{i}.toml").into(),
                message: e.to_string(),
            })?;
            dilemmas.extend(parsed.dilemma);
        }
        Ok(Self::from_parts(world, dilemmas))
    }

    fn from_parts(world: World, dilemmas: Vec<Dilemma>) -> Self {
        // First definition wins on duplicates; the validator reports them.
        let mut dilemma_index = HashMap::new();
        for (i, d) in dilemmas.iter().enumerate() {
            dilemma_index.entry(d.id.clone()).or_insert(i);
        }
        let mut meter_index = HashMap::new();
        for (i, m) in world.stats.iter().enumerate() {
            meter_index.entry(m.id.clone()).or_insert(MeterRef::Stat(i));
        }
        for (i, m) in world.factions.iter().enumerate() {
            meter_index
                .entry(m.id.clone())
                .or_insert(MeterRef::Faction(i));
        }
        Self {
            world,
            dilemmas,
            dilemma_index,
            meter_index,
        }
    }

    pub fn dilemma(&self, id: &str) -> Option<&Dilemma> {
        self.dilemma_index.get(id).map(|&i| &self.dilemmas[i])
    }

    pub fn meter(&self, id: &str) -> Option<&MeterDef> {
        match self.meter_index.get(id)? {
            MeterRef::Stat(i) => Some(&self.world.stats[*i]),
            MeterRef::Faction(i) => Some(&self.world.factions[*i]),
        }
    }

    pub fn meter_ref(&self, id: &str) -> Option<MeterRef> {
        self.meter_index.get(id).copied()
    }

    pub fn meters(&self) -> impl Iterator<Item = &MeterDef> {
        self.world.stats.iter().chain(self.world.factions.iter())
    }

    pub fn advisor(&self, id: &str) -> Option<&AdvisorDef> {
        self.world.advisors.iter().find(|a| a.id == id)
    }

    pub fn total_turns(&self) -> u32 {
        self.world.game.turns_per_term * self.world.game.terms
    }
}

fn parse_file<T: for<'de> Deserialize<'de>>(path: &Path) -> Result<T, ContentError> {
    let text = std::fs::read_to_string(path).map_err(|e| ContentError {
        file: path.to_path_buf(),
        message: e.to_string(),
    })?;
    toml::from_str(&text).map_err(|e| ContentError {
        file: path.to_path_buf(),
        message: e.to_string(),
    })
}

fn collect_toml(dir: &Path, out: &mut Vec<PathBuf>) -> std::io::Result<()> {
    if !dir.exists() {
        return Ok(());
    }
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            collect_toml(&path, out)?;
        } else if path.extension().is_some_and(|e| e == "toml") {
            out.push(path);
        }
    }
    Ok(())
}
