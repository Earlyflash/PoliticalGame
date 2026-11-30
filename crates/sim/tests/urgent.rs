//! Breaking news: urgent dilemmas, and what happens when time runs out.

use sim::game::GameError;
use sim::validate::{Severity, validate};
use sim::{Content, Game};
use std::sync::Arc;

const WORLD: &str = r#"
[game]
title = "Test"
country = "Testland"
turns_per_term = 4
terms = 2

[defer]
in_turns = 2
escalate = 1.5
cost = { press = -3 }
why = { press = "Dithering." }
text = "You put {title} off."
returning_text = "It's back, and worse."

[[stats]]
id = "treasury"
name = "Treasury"
start = 50
fail_below = 0
fail_text = "Broke."

[[stats]]
id = "press"
name = "Press"
start = 50

[[factions]]
id = "people"
name = "People"
start = 60
weight = 1.0

[[advisors]]
id = "hawk"
name = "Hawk"
role = "Minister of Money"

[[advisors]]
id = "dove"
name = "Dove"
role = "Minister of Kindness"
"#;

const DILEMMAS: &str = r#"
[[dilemma]]
id = "flood"
title = "Flood"
text = "The river is rising."
deferrable = false
requires = { max_turn = 0 }
urgent = { seconds = 20, default_option = 2, text = "While the cabinet argued, the water decided." }

[[dilemma.options]]
label = "Open the sluices"
effects = { treasury = -5 }
why = { treasury = "Compensation." }
[[dilemma.options.advice]]
advisor = "hawk"
stance = "against"
text = "Expensive."

[[dilemma.options]]
label = "Let it come"
outcome = "The town floods."
effects = { people = -8 }
why = { people = "Homes lost." }
[[dilemma.options.advice]]
advisor = "dove"
stance = "against"
text = "Cruel."

[[dilemma]]
id = "filler"
title = "Filler"
text = "Routine business."
once = false
cooldown = 1
requires = { min_turn = 1 }

[[dilemma.options]]
label = "Yes"
effects = { treasury = 1, people = -1 }
why = { treasury = "Fine.", people = "Grumbles." }
[[dilemma.options.advice]]
advisor = "dove"
stance = "against"
text = "No."

[[dilemma.options]]
label = "No"
effects = { people = 1, treasury = -1 }
why = { people = "Fine.", treasury = "Costs." }
[[dilemma.options.advice]]
advisor = "hawk"
stance = "against"
text = "Yes."
"#;

fn content_from(dilemmas: &str) -> Arc<Content> {
    Arc::new(Content::from_strs(WORLD, &[dilemmas]).unwrap())
}

fn errors(dilemmas: &str) -> Vec<String> {
    validate(&content_from(dilemmas))
        .into_iter()
        .filter(|i| i.severity == Severity::Error)
        .map(|i| i.message)
        .collect()
}

#[test]
fn test_content_is_valid() {
    assert!(errors(DILEMMAS).is_empty(), "{:#?}", errors(DILEMMAS));
}

#[test]
fn time_running_out_takes_the_default_option() {
    let mut g = Game::new(content_from(DILEMMAS), 1);
    let u = g.urgent().expect("the flood is urgent");
    assert_eq!(u.seconds, 20);

    let r = g.time_out().unwrap();
    assert!(r.timed_out);
    assert_eq!(
        r.outcome,
        "While the cabinet argued, the water decided.\n\nThe town floods."
    );
    assert_eq!(g.value("people"), 52);
    assert_eq!(g.value("treasury"), 50);

    // It counts as an ordinary choice of that option.
    let mut same = Game::new(content_from(DILEMMAS), 1);
    same.choose(1).unwrap();
    assert_eq!(g.state.actions, same.state.actions);
    assert_eq!(g.value("people"), same.value("people"));

    // Routine business has no timer.
    assert!(g.urgent().is_none());
    assert_eq!(g.time_out().unwrap_err(), GameError::NotUrgent);
}

#[test]
fn the_validator_checks_the_urgent_block() {
    let bad_option = DILEMMAS.replace("default_option = 2", "default_option = 3");
    assert!(
        errors(&bad_option)
            .iter()
            .any(|e| e.contains("default_option 3 is not an option")),
        "{:#?}",
        errors(&bad_option)
    );
    let zero = DILEMMAS.replace("default_option = 2", "default_option = 0");
    assert!(errors(&zero).iter().any(|e| e.contains("is not an option")));

    let deferrable = DILEMMAS.replace("deferrable = false\n", "");
    assert!(
        errors(&deferrable)
            .iter()
            .any(|e| e.contains("must set deferrable = false"))
    );

    let quick = DILEMMAS.replace("seconds = 20", "seconds = 2");
    assert!(errors(&quick).iter().any(|e| e.contains("seconds")));

    let gated = DILEMMAS.replace(
        "label = \"Let it come\"",
        "label = \"Let it come\"\nrequires = { min_turn = 0 }",
    );
    assert!(errors(&gated).iter().any(|e| e.contains("no requires")));
}
