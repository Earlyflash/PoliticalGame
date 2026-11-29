//! Static checks over content. This is the first gate for any automated
//! change: errors block merging, warnings are surfaced in the PR.

use crate::content::{Content, Requirements};
use serde::Serialize;
use std::collections::{BTreeSet, HashMap};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Error,
    Warning,
}

#[derive(Debug, Clone, Serialize)]
pub struct Issue {
    pub severity: Severity,
    pub location: String,
    pub message: String,
}

pub const MAX_TEXT_CHARS: usize = 700;
pub const MAX_LABEL_CHARS: usize = 60;

pub fn validate(c: &Content) -> Vec<Issue> {
    let mut out = Vec::new();
    let mut err = |loc: String, msg: String| {
        out.push(Issue {
            severity: Severity::Error,
            location: loc,
            message: msg,
        })
    };

    let cfg = &c.world.game;
    if cfg.turns_per_term == 0 || cfg.terms == 0 {
        err(
            "world.game".into(),
            "turns_per_term and terms must be > 0".into(),
        );
    }

    // Unique ids across meters, advisors and dilemmas.
    let mut ids: HashMap<&str, &str> = HashMap::new();
    let all_ids = c
        .world
        .stats
        .iter()
        .map(|m| (m.id.as_str(), "stat"))
        .chain(c.world.factions.iter().map(|m| (m.id.as_str(), "faction")))
        .chain(c.world.advisors.iter().map(|a| (a.id.as_str(), "advisor")))
        .chain(c.dilemmas.iter().map(|d| (d.id.as_str(), "dilemma")));
    for (id, kind) in all_ids {
        if !is_ident(id) {
            err(
                format!("{kind} '{id}'"),
                "ids must be lowercase snake_case".into(),
            );
        }
        if let Some(prev) = ids.insert(id, kind) {
            err(
                format!("{kind} '{id}'"),
                format!("duplicate id (also a {prev})"),
            );
        }
    }

    for m in c.meters() {
        if m.drift_every == 0 {
            err(
                format!("meter '{}'", m.id),
                "drift_every must be >= 1".into(),
            );
        }
        if m.min >= m.max {
            err(format!("meter '{}'", m.id), "min must be < max".into());
        }
        if m.start < m.min || m.start > m.max {
            err(
                format!("meter '{}'", m.id),
                "start outside [min, max]".into(),
            );
        }
        if m.fail_below.is_some_and(|t| m.start <= t) || m.fail_above.is_some_and(|t| m.start >= t)
        {
            err(
                format!("meter '{}'", m.id),
                "start is already past a fail line".into(),
            );
        }
        if (m.fail_below.is_some() || m.fail_above.is_some()) && m.fail_text.trim().is_empty() {
            err(
                format!("meter '{}'", m.id),
                "fail line set but fail_text is empty".into(),
            );
        }
    }
    for f in &c.world.factions {
        if f.weight <= 0.0 {
            err(format!("faction '{}'", f.id), "weight must be > 0".into());
        }
    }
    for a in &c.world.advisors {
        if let Some(f) = &a.faction
            && !c.world.factions.iter().any(|x| &x.id == f)
        {
            err(
                format!("advisor '{}'", a.id),
                format!("unknown faction '{f}'"),
            );
        }
    }

    // Flags that can ever be set, and followups that are referenced.
    let settable: BTreeSet<&str> = c
        .dilemmas
        .iter()
        .flat_map(|d| d.options.iter())
        .flat_map(|o| o.set_flags.iter().map(String::as_str))
        .collect();
    let referenced: BTreeSet<&str> = c
        .dilemmas
        .iter()
        .flat_map(|d| d.options.iter())
        .filter_map(|o| o.followup.as_deref())
        .collect();

    let mut warnings = Vec::new();
    let mut warn = |loc: String, msg: String| {
        warnings.push(Issue {
            severity: Severity::Warning,
            location: loc,
            message: msg,
        })
    };

    for d in &c.dilemmas {
        let loc = format!("dilemma '{}' ({})", d.id, d.source.display());
        if d.title.trim().is_empty() || d.text.trim().is_empty() {
            err(loc.clone(), "title and text are required".into());
        }
        if d.text.chars().count() > MAX_TEXT_CHARS {
            warn(
                loc.clone(),
                format!("text is over {MAX_TEXT_CHARS} chars; may not fit the card"),
            );
        }
        if d.options.len() < 2 {
            err(loc.clone(), "needs at least 2 options".into());
        }
        if d.options.len() > 4 {
            warn(loc.clone(), "more than 4 options crowds the card".into());
        }
        if let Some(a) = &d.advisor
            && c.advisor(a).is_none()
        {
            err(loc.clone(), format!("unknown advisor '{a}'"));
        }
        if !d.once && d.cooldown == 0 {
            warn(
                loc.clone(),
                "repeatable dilemma with cooldown 0 may repeat constantly".into(),
            );
        }
        if d.followup_only && !referenced.contains(d.id.as_str()) {
            warn(
                loc.clone(),
                "followup_only but no option leads here (unreachable)".into(),
            );
        }
        check_reqs(c, &d.requires, &settable, &loc, &mut err);

        if !d.options.is_empty() && d.options.iter().all(|o| !o.requires.is_empty()) {
            warn(
                loc.clone(),
                "every option has requirements; at least one should always be available".into(),
            );
        }

        for (i, o) in d.options.iter().enumerate() {
            let oloc = format!("{loc} option {}", i + 1);
            if o.label.trim().is_empty() {
                err(oloc.clone(), "label is required".into());
            }
            if o.label.chars().count() > MAX_LABEL_CHARS {
                warn(oloc.clone(), format!("label over {MAX_LABEL_CHARS} chars"));
            }
            for k in o.effects.keys() {
                if c.meter(k).is_none() {
                    err(oloc.clone(), format!("effect on unknown meter '{k}'"));
                }
            }
            for dl in &o.delayed {
                if dl.in_turns == 0 {
                    err(oloc.clone(), "delayed.in_turns must be >= 1".into());
                }
                if dl.text.trim().is_empty() {
                    warn(
                        oloc.clone(),
                        "delayed effect has no text; the player won't know why".into(),
                    );
                }
                for k in dl.effects.keys() {
                    if c.meter(k).is_none() {
                        err(
                            oloc.clone(),
                            format!("delayed effect on unknown meter '{k}'"),
                        );
                    }
                }
            }
            if let Some(f) = &o.followup {
                if c.dilemma(f).is_none() {
                    err(oloc.clone(), format!("followup to unknown dilemma '{f}'"));
                } else if f == &d.id {
                    err(oloc.clone(), "followup to itself".into());
                }
            }
            check_reqs(c, &o.requires, &settable, &oloc, &mut err);
            let does_nothing = o.effects.is_empty()
                && o.delayed.is_empty()
                && o.set_flags.is_empty()
                && o.clear_flags.is_empty()
                && o.followup.is_none();
            if does_nothing {
                warn(oloc, "option has no consequences at all".into());
            }
        }
    }
    for d in &c.dilemmas {
        for (a, b) in pareto_dominated(c, d) {
            warnings.push(Issue {
                severity: Severity::Warning,
                location: format!("dilemma '{}' ({})", d.id, d.source.display()),
                message: format!(
                    "option {} is at least as good as option {} on every meter (no real trade-off)",
                    a + 1,
                    b + 1
                ),
            });
        }
    }
    out.extend(warnings);
    out
}

/// Pairs (a, b) where option a is >= option b on every meter and strictly
/// better on one. Only "plain" options (no delays/flags/followups) are
/// compared, and only when every meter is higher-is-better.
pub fn pareto_dominated(c: &Content, d: &crate::content::Dilemma) -> Vec<(usize, usize)> {
    if c.meters().any(|m| m.fail_above.is_some()) {
        return Vec::new();
    }
    let plain = |o: &crate::content::Choice| {
        o.delayed.is_empty()
            && o.set_flags.is_empty()
            && o.clear_flags.is_empty()
            && o.followup.is_none()
            && o.requires.is_empty()
    };
    let mut out = Vec::new();
    for (i, a) in d.options.iter().enumerate() {
        for (j, b) in d.options.iter().enumerate() {
            if i == j || !plain(a) || !plain(b) {
                continue;
            }
            let keys: BTreeSet<&String> = a.effects.keys().chain(b.effects.keys()).collect();
            let get =
                |o: &crate::content::Choice, k: &String| o.effects.get(k).copied().unwrap_or(0);
            let ge = keys.iter().all(|k| get(a, k) >= get(b, k));
            let gt = keys.iter().any(|k| get(a, k) > get(b, k));
            if ge && gt {
                out.push((i, j));
            }
        }
    }
    out
}

fn check_reqs(
    c: &Content,
    r: &Requirements,
    settable: &BTreeSet<&str>,
    loc: &str,
    err: &mut impl FnMut(String, String),
) {
    for k in r.min.keys().chain(r.max.keys()) {
        if c.meter(k).is_none() {
            err(
                loc.to_string(),
                format!("requirement on unknown meter '{k}'"),
            );
        }
    }
    for f in &r.flags {
        if !settable.contains(f.as_str()) {
            err(
                loc.to_string(),
                format!("requires flag '{f}' which no option ever sets (unreachable)"),
            );
        }
    }
    if let (Some(a), Some(b)) = (r.min_turn, r.max_turn)
        && a > b
    {
        err(loc.to_string(), "min_turn > max_turn".into());
    }
    if r.min_turn.is_some_and(|t| t >= c.total_turns()) {
        err(
            loc.to_string(),
            "min_turn is beyond the end of the game".into(),
        );
    }
}

fn is_ident(s: &str) -> bool {
    !s.is_empty()
        && s.chars()
            .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '_')
        && s.chars().next().is_some_and(|ch| ch.is_ascii_lowercase())
}
