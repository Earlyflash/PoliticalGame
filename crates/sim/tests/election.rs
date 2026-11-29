//! The election model: approval -> votes -> seats -> government.

use sim::Content;
use sim::election::{YOUR_PARTY, count};
use std::collections::BTreeMap;

fn content() -> Content {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../content");
    Content::load_dir(dir).expect("content loads")
}

fn approvals(pairs: &[(&str, f32)]) -> BTreeMap<String, f32> {
    pairs.iter().map(|(k, v)| (k.to_string(), *v)).collect()
}

/// Paul's playtest (29 Nov): every faction at 42-57, a -1.7 swing on the
/// night. The old model called this "45.4% — DEFEATED". Now the vote reads
/// as a vote, his party comes first, and the result says why it lost.
#[test]
fn pauls_playtest_is_a_plurality_explained() {
    let c = content();
    let a = approvals(&[
        ("workers", 44.0),
        ("business", 49.0),
        ("rural", 42.0),
        ("progressives", 50.0),
        ("military", 57.0),
    ]);
    let r = count(&c, &a, -1.7);
    let you = r.yours();
    assert_eq!(you.id, YOUR_PARTY);
    assert!((30.0..40.0).contains(&you.votes), "vote {}", you.votes);
    // Largest party by a distance...
    assert!(r.parties.iter().skip(1).all(|p| p.seats < you.seats));
    // ...but short of a majority, and no partner trusts you enough.
    assert!(you.seats < r.majority);
    assert!(!r.won);
    let why = r.explain(&c).join(" ");
    assert!(why.contains("the largest party"), "{why}");
    assert!(why.contains("No party would join you"), "{why}");
    assert!(
        why.contains("Workers") && why.contains("Rural Calder"),
        "{why}"
    );
    // A few points better with the farmers and the unions and it governs.
    let better = approvals(&[
        ("workers", 52.0),
        ("business", 49.0),
        ("rural", 53.0),
        ("progressives", 50.0),
        ("military", 57.0),
    ]);
    let r = count(&c, &better, 0.0);
    assert!(r.won, "{:?}", r.explain(&c));
    assert!(!r.coalition.is_empty());
}

#[test]
fn votes_and_seats_add_up() {
    let c = content();
    for level in [20.0, 45.0, 60.0, 90.0] {
        let a = approvals(&[
            ("workers", level),
            ("business", level),
            ("rural", level),
            ("progressives", level),
            ("military", level),
        ]);
        let r = count(&c, &a, 0.0);
        let votes: f32 = r.parties.iter().map(|p| p.votes).sum();
        assert!((votes - 100.0).abs() < 0.01, "votes {votes}");
        assert_eq!(
            r.parties.iter().map(|p| p.seats).sum::<u32>(),
            r.total_seats
        );
    }
}

#[test]
fn more_approval_never_hurts() {
    let c = content();
    let mut last = (0.0, 0, false);
    for level in (20..=90).step_by(5) {
        let l = level as f32;
        let a = approvals(&[
            ("workers", l),
            ("business", l),
            ("rural", l),
            ("progressives", l),
            ("military", l),
        ]);
        let r = count(&c, &a, 0.0);
        let now = (r.yours().votes, r.yours().seats, r.won);
        assert!(now.0 >= last.0 && now.1 >= last.1 && (now.2 || !last.2));
        last = now;
    }
    assert!(last.2, "90% approval should govern");
}
