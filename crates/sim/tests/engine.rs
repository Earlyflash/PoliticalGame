use sim::validate::{Severity, validate};
use sim::{Content, Ending, Game};
use std::sync::Arc;

const WORLD: &str = r#"
[game]
title = "Test"
country = "Testland"
turns_per_term = 3
terms = 2

[[stats]]
id = "treasury"
name = "Treasury"
start = 20
fail_below = 0
fail_text = "Broke."

[[factions]]
id = "people"
name = "People"
start = 60
weight = 1.0
"#;

const DILEMMAS: &str = r#"
[[dilemma]]
id = "spend"
title = "Spend?"
text = "Spend money."
once = false
cooldown = 1

[[dilemma.options]]
label = "Splurge"
effects = { treasury = -30 }

[[dilemma.options]]
label = "Save"
effects = { treasury = 1, people = -1 }
set_flags = ["saver"]
followup = "reward"

[[dilemma]]
id = "reward"
title = "Reward"
text = "You saved."
followup_only = true

[[dilemma.options]]
label = "Bank it"
effects = { treasury = 5 }

[[dilemma.options]]
label = "Give it away"
effects = { people = 5 }
"#;

fn content() -> Arc<Content> {
    Arc::new(Content::from_strs(WORLD, &[DILEMMAS]).unwrap())
}

#[test]
fn test_content_is_valid() {
    let issues = validate(&content());
    assert!(
        issues.iter().all(|i| i.severity != Severity::Error),
        "{issues:#?}"
    );
}

#[test]
fn collapse_ends_game() {
    let mut g = Game::new(content(), 1);
    assert_eq!(g.current_dilemma().unwrap().id, "spend");
    let r = g.choose(0).unwrap();
    assert!(matches!(r.ending, Some(Ending::Collapse { .. })));
    assert!(g.is_over());
    assert_eq!(g.value("treasury"), 0, "clamped at min");
}

#[test]
fn followups_take_priority_and_flags_set() {
    let mut g = Game::new(content(), 1);
    g.choose(1).unwrap();
    assert!(g.state.flags.contains("saver"));
    assert_eq!(g.current_dilemma().unwrap().id, "reward");
}

#[test]
fn surviving_all_terms_retires() {
    let mut g = Game::new(content(), 1);
    while !g.is_over() {
        // "Save" then "Give it away" keeps both meters healthy.
        g.choose(1).unwrap();
    }
    assert_eq!(g.state.ending, Some(Ending::Retired { terms: 2 }));
    assert_eq!(g.state.elections.len(), 2);
}

#[test]
fn same_seed_same_game() {
    let play = |seed| {
        let mut g = Game::new(content(), seed);
        let mut trace = Vec::new();
        while !g.is_over() {
            trace.push(g.current_dilemma().unwrap().id.clone());
            g.choose(1).unwrap();
        }
        (
            trace,
            g.state
                .elections
                .iter()
                .map(|e| e.share)
                .collect::<Vec<_>>(),
        )
    };
    assert_eq!(play(42), play(42));
}

#[test]
fn validator_catches_bad_refs() {
    let bad = r#"
[[dilemma]]
id = "bad"
title = "Bad"
text = "x"
requires = { flags = ["never_set"] }
[[dilemma.options]]
label = "a"
effects = { nonexistent = 1 }
followup = "missing"
"#;
    let c = Content::from_strs(WORLD, &[bad]).unwrap();
    let msgs: Vec<String> = validate(&c).into_iter().map(|i| i.message).collect();
    let all = msgs.join("\n");
    assert!(all.contains("unknown meter 'nonexistent'"), "{all}");
    assert!(all.contains("unknown dilemma 'missing'"), "{all}");
    assert!(all.contains("never_set"), "{all}");
    assert!(all.contains("at least 2 options"), "{all}");
}

/// The shipped content must always validate. This is the CI gate that
/// protects main from broken automated content.
#[test]
fn shipped_content_validates() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
    let c = Content::load_dir(&dir).expect("content loads");
    let errors: Vec<_> = validate(&c)
        .into_iter()
        .filter(|i| i.severity == Severity::Error)
        .collect();
    assert!(errors.is_empty(), "{errors:#?}");
    assert!(c.dilemmas.len() >= 20);
}
