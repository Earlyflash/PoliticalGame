//! End-to-end: `polsim balance --history` appends, `polsim history` reads.

use std::path::PathBuf;
use std::process::Command;

fn polsim(args: &[&str]) -> String {
    let content = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../content");
    let out = Command::new(env!("CARGO_BIN_EXE_polsim"))
        .arg("--content")
        .arg(&content)
        .args(args)
        .output()
        .expect("run polsim");
    assert!(
        out.status.success(),
        "polsim {args:?} failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn history_appends_and_summarises_deterministically() {
    let dir = std::env::temp_dir().join(format!("polsim-history-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let file = dir.join("sub/history.jsonl");
    let f = file.to_str().unwrap();
    let record = |label: &str| {
        polsim(&[
            "balance",
            "--runs",
            "40",
            "--seed",
            "5",
            "--policies",
            "greedy",
            "--history",
            f,
            "--commit",
            "deadbeef",
            "--label",
            label,
            "--date",
            "2026-01-01",
        ])
    };
    record("first");
    record("second");

    let text = std::fs::read_to_string(&file).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 2, "{text}");
    // Same seed, date and commit: identical apart from the label.
    assert_eq!(lines[0].replace("first", "second"), lines[1]);

    let table = polsim(&["history", file.parent().unwrap().to_str().unwrap()]);
    assert_eq!(table.lines().count(), 3, "{table}");
    assert!(
        table.contains("first") && table.contains("second"),
        "{table}"
    );
    assert!(table.contains("+0.0"), "{table}");
    std::fs::remove_dir_all(&dir).unwrap();
}
