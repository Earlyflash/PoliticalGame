//! `polsim` — headless tooling. Used by humans, CI and the automation loop.
//!
//!   polsim validate            static checks (exit 1 on errors)
//!   polsim balance --check     Monte-Carlo bots vs balance.toml targets
//!   polsim play --seed 7       play in the terminal
//!   polsim list                content inventory

use clap::{Parser, Subcommand};
use serde::Deserialize;
use sim::balance::{self, BalanceReport, Policy};
use sim::validate::{Severity, validate};
use sim::{Content, Game};
use std::io::{BufRead, Write};
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

#[derive(Parser)]
#[command(name = "polsim", version, about)]
struct Cli {
    /// Content directory (defaults to auto-discovery of ./content)
    #[arg(long, global = true)]
    content: Option<PathBuf>,
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Static content checks. Exit code 1 if any errors.
    Validate {
        #[arg(long)]
        json: bool,
        /// Treat warnings as errors.
        #[arg(long)]
        strict: bool,
    },
    /// Run bot playthroughs and report balance metrics.
    Balance {
        #[arg(long, default_value_t = 2000)]
        runs: u64,
        #[arg(long, default_value_t = 1)]
        seed: u64,
        /// Policies to run (comma-separated): random,greedy,populist
        #[arg(long, default_value = "random,greedy,populist")]
        policies: String,
        #[arg(long)]
        json: bool,
        /// Compare against targets and exit 1 on failure.
        #[arg(long)]
        check: bool,
        #[arg(long, default_value = "balance.toml")]
        targets: PathBuf,
    },
    /// Play in the terminal.
    Play {
        #[arg(long, default_value_t = 0)]
        seed: u64,
        /// Show the immediate effects of each option.
        #[arg(long)]
        reveal: bool,
    },
    /// List all dilemmas.
    List,
    /// Print the decision tree (followups + flag links) as Mermaid.
    Graph,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let dir = match cli.content.or_else(sim::find_content_dir) {
        Some(d) => d,
        None => {
            eprintln!("could not find content/ (use --content or LEADER_CONTENT)");
            return ExitCode::from(2);
        }
    };
    let content = match Content::load_dir(&dir) {
        Ok(c) => Arc::new(c),
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::FAILURE;
        }
    };

    match cli.cmd {
        Cmd::Validate { json, strict } => cmd_validate(&content, json, strict),
        Cmd::Balance {
            runs,
            seed,
            policies,
            json,
            check,
            targets,
        } => cmd_balance(content, runs, seed, &policies, json, check, &targets),
        Cmd::Play { seed, reveal } => cmd_play(content, seed, reveal),
        Cmd::Graph => cmd_graph(&content),
        Cmd::List => {
            for d in &content.dilemmas {
                let kind = if d.followup_only { " (followup)" } else { "" };
                println!("{:<24} {}{}  [{}]", d.id, d.title, kind, d.tags.join(","));
            }
            println!("\n{} dilemmas", content.dilemmas.len());
            ExitCode::SUCCESS
        }
    }
}

fn cmd_validate(content: &Content, json: bool, strict: bool) -> ExitCode {
    let issues = validate(content);
    let errors = issues
        .iter()
        .filter(|i| i.severity == Severity::Error)
        .count();
    let warnings = issues.len() - errors;
    if json {
        println!("{}", serde_json::to_string_pretty(&issues).unwrap());
    } else {
        for i in &issues {
            let tag = match i.severity {
                Severity::Error => "ERROR",
                Severity::Warning => "warn ",
            };
            println!("{tag} {}: {}", i.location, i.message);
        }
        println!(
            "{} dilemmas, {errors} errors, {warnings} warnings",
            content.dilemmas.len()
        );
    }
    if errors > 0 || (strict && warnings > 0) {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

/// Balance targets, read from balance.toml. Missing fields = no check.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct Targets {
    #[serde(default)]
    policy: std::collections::BTreeMap<String, PolicyTargets>,
    #[serde(default)]
    max_never_fired: Option<usize>,
    #[serde(default)]
    max_dominant_options: Option<usize>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct PolicyTargets {
    min_win_rate: Option<f64>,
    max_win_rate: Option<f64>,
    min_mean_turns: Option<f64>,
    /// No single ending cause (other than "retired") may exceed this share.
    max_single_cause: Option<f64>,
}

fn cmd_balance(
    content: Arc<Content>,
    runs: u64,
    seed: u64,
    policies: &str,
    json: bool,
    check: bool,
    targets_path: &PathBuf,
) -> ExitCode {
    let mut reports = Vec::new();
    for p in policies.split(',').map(str::trim).filter(|s| !s.is_empty()) {
        let policy: Policy = match p.parse() {
            Ok(p) => p,
            Err(e) => {
                eprintln!("{e}");
                return ExitCode::from(2);
            }
        };
        reports.push((
            p.to_string(),
            balance::run(Arc::clone(&content), policy, runs, seed),
        ));
    }

    if json {
        let map: serde_json::Map<_, _> = reports
            .iter()
            .map(|(k, r)| (k.clone(), serde_json::to_value(r).unwrap()))
            .collect();
        println!("{}", serde_json::to_string_pretty(&map).unwrap());
    } else {
        for (_, r) in &reports {
            print_report(r);
        }
    }

    if !check {
        return ExitCode::SUCCESS;
    }
    let targets: Targets = match std::fs::read_to_string(targets_path) {
        Ok(s) => match toml::from_str(&s) {
            Ok(t) => t,
            Err(e) => {
                eprintln!("{}: {e}", targets_path.display());
                return ExitCode::from(2);
            }
        },
        Err(e) => {
            eprintln!("{}: {e}", targets_path.display());
            return ExitCode::from(2);
        }
    };
    let failures = check_targets(&targets, &reports);
    if failures.is_empty() {
        eprintln!("balance: all targets met");
        ExitCode::SUCCESS
    } else {
        for f in &failures {
            eprintln!("BALANCE FAIL: {f}");
        }
        ExitCode::FAILURE
    }
}

fn check_targets(t: &Targets, reports: &[(String, BalanceReport)]) -> Vec<String> {
    let mut fails = Vec::new();
    for (name, r) in reports {
        if let Some(pt) = t.policy.get(name) {
            if let Some(m) = pt.min_win_rate.filter(|m| r.win_rate < *m) {
                fails.push(format!("{name}: win rate {:.3} < min {m}", r.win_rate));
            }
            if let Some(m) = pt.max_win_rate.filter(|m| r.win_rate > *m) {
                fails.push(format!("{name}: win rate {:.3} > max {m}", r.win_rate));
            }
            if let Some(m) = pt.min_mean_turns.filter(|m| r.mean_turns < *m) {
                fails.push(format!("{name}: mean turns {:.1} < min {m}", r.mean_turns));
            }
            if let Some(m) = pt.max_single_cause {
                for (cause, n) in &r.endings {
                    let share = *n as f64 / r.runs.max(1) as f64;
                    if cause != "retired" && share > m {
                        fails.push(format!(
                            "{name}: ending '{cause}' is {:.0}% of games (max {:.0}%)",
                            share * 100.0,
                            m * 100.0
                        ));
                    }
                }
            }
        }
        if name != "random"
            && let Some(m) = t
                .max_dominant_options
                .filter(|m| r.dominant_options.len() > *m)
        {
            fails.push(format!(
                "{name}: {} dominant options (max {m}): {:?}",
                r.dominant_options.len(),
                r.dominant_options
                    .iter()
                    .map(|(d, _, _)| d)
                    .collect::<Vec<_>>()
            ));
        }
    }
    // Dead content = never reached by *any* policy.
    if let Some(m) = t.max_never_fired {
        let dead: Vec<&String> = reports
            .first()
            .map(|(_, r)| r.never_fired.iter().collect())
            .unwrap_or_default();
        let dead: Vec<&String> = dead
            .into_iter()
            .filter(|id| reports.iter().all(|(_, r)| r.never_fired.contains(id)))
            .collect();
        if dead.len() > m {
            fails.push(format!(
                "{} dilemmas never fired under any policy (max {m}): {dead:?}",
                dead.len()
            ));
        }
    }
    fails
}

fn print_report(r: &BalanceReport) {
    println!("== policy: {:?}  ({} runs)", r.policy, r.runs);
    println!("   win rate   {:>6.1}%", r.win_rate * 100.0);
    println!("   mean turns {:>6.1}", r.mean_turns);
    println!("   endings:");
    let mut endings: Vec<_> = r.endings.iter().collect();
    endings.sort_by(|a, b| b.1.cmp(a.1));
    for (cause, n) in endings {
        println!(
            "     {:<28} {:>5.1}%",
            cause,
            *n as f64 * 100.0 / r.runs.max(1) as f64
        );
    }
    println!("   mean final values:");
    for (k, v) in &r.mean_final {
        println!("     {k:<14} {v:>6.1}");
    }
    if !r.never_fired.is_empty() {
        println!("   never fired: {}", r.never_fired.join(", "));
    }
    for (d, i, s) in &r.dominant_options {
        println!(
            "   dominant: {d} option {} picked {:.0}% of the time",
            i + 1,
            s * 100.0
        );
    }
    println!();
}

fn cmd_play(content: Arc<Content>, seed: u64, reveal: bool) -> ExitCode {
    let mut game = Game::new(Arc::clone(&content), seed);
    let cfg = &content.world.game;
    println!(
        "\n  {}\n  You are {} of {}.\n",
        cfg.title, cfg.leader_title, cfg.country
    );
    let stdin = std::io::stdin();
    let mut lines = stdin.lock().lines();
    let name = |id: &str| {
        content
            .advisor(id)
            .map(|a| a.name.clone())
            .unwrap_or_else(|| id.to_string())
    };
    while !game.is_over() {
        let Some(d) = game.current_dilemma() else {
            break;
        };
        println!(
            "──── Term {}, {} {} ─── projected vote {:.1}%",
            game.term(),
            cfg.turn_label,
            game.turn_in_term(),
            game.projected_vote()
        );
        let meters: Vec<String> = content
            .meters()
            .map(|m| format!("{} {}", m.name, game.value(&m.id)))
            .collect();
        println!("{}", meters.join(" | "));
        let cabinet: Vec<String> = content
            .world
            .advisors
            .iter()
            .filter(|a| game.in_cabinet(&a.id))
            .map(|a| format!("{} {}", a.name, game.confidence(&a.id)))
            .collect();
        println!("Cabinet confidence: {}\n", cabinet.join(" | "));
        println!("## {}", d.title);
        if let Some(a) = d.advisor.as_deref().and_then(|a| content.advisor(a)) {
            println!("   — briefed by {}, {}", a.name, a.role);
        }
        for para in game.briefing() {
            println!("\n{para}");
        }
        println!();
        let opts = game.available_options();
        for (n, (_, c)) in opts.iter().enumerate() {
            let fx = if reveal {
                format!("  {}", fmt_fx(&content, &c.effects))
            } else {
                String::new()
            };
            println!("  [{}] {}{}", n + 1, c.label, fx);
            for a in game.advice(c) {
                let mark = match a.stance {
                    sim::content::Stance::For => "✔",
                    sim::content::Stance::Against => "✘",
                };
                println!("       {mark} {}: \"{}\"", name(&a.advisor), a.text);
            }
        }
        let pick = loop {
            print!("> ");
            std::io::stdout().flush().ok();
            let Some(Ok(line)) = lines.next() else {
                return ExitCode::SUCCESS;
            };
            if let Ok(n) = line.trim().parse::<usize>()
                && (1..=opts.len()).contains(&n)
            {
                break opts[n - 1].0;
            }
            if line.trim() == "q" {
                return ExitCode::SUCCESS;
            }
            println!("pick 1-{} (q to quit)", opts.len());
        };
        let report = game.choose(pick).expect("valid option");
        println!("\n→ {}", report.outcome);
        for c in &report.consequences {
            let m = content
                .meter(&c.meter)
                .map(|m| m.name.as_str())
                .unwrap_or(&c.meter);
            println!("   {m} {:+}: {}", c.delta, c.why);
        }
        for cb in &report.callbacks {
            println!("  ↩ {}  {}", cb.text, fmt_fx(&content, &cb.changes));
        }
        for r in &report.cabinet {
            let verb = if r.delta >= 0 {
                "approves"
            } else {
                "is unhappy"
            };
            println!(
                "   ◆ {} {verb} ({:+} confidence)",
                name(&r.advisor),
                r.delta
            );
        }
        for e in &report.events {
            let from = e
                .origin
                .as_ref()
                .map(|o| format!("  [because of: {} — \"{}\"]", o.title, o.choice))
                .unwrap_or_default();
            println!("  • {}  {}{from}", e.text, fmt_fx(&content, &e.changes));
        }
        if let Some(el) = &report.election {
            println!(
                "\n*** ELECTION: {:.1}% — {} ***",
                el.share,
                if el.won { "re-elected" } else { "defeated" }
            );
        }
        println!();
    }
    match &game.state.ending {
        Some(sim::Ending::Collapse { text, .. }) => println!("GAME OVER\n{text}"),
        Some(sim::Ending::LostElection { share, .. }) => {
            println!("GAME OVER\nThe voters have spoken: {share:.1}%. You concede at midnight.")
        }
        Some(sim::Ending::CabinetCollapse { .. }) => {
            println!("GAME OVER\n{}", content.world.cabinet.collapse_text)
        }
        Some(sim::Ending::Retired { terms }) => {
            println!("You leave office after {terms} terms. History will judge.")
        }
        None => {}
    }
    ExitCode::SUCCESS
}

/// Mermaid diagram of the decision tree: followups (solid) and flag links
/// (dashed: an option sets a flag that another dilemma reads).
fn cmd_graph(content: &Content) -> ExitCode {
    use std::collections::{BTreeMap, BTreeSet};
    let mut setters: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for d in &content.dilemmas {
        for o in &d.options {
            let mut flags: Vec<&str> = o.set_flags.iter().map(String::as_str).collect();
            for dl in &o.delayed {
                flags.extend(dl.set_flags.iter().map(String::as_str));
            }
            for cb in &o.callbacks {
                flags.extend(cb.set_flags.iter().map(String::as_str));
            }
            for f in flags {
                setters.entry(f).or_default().insert(d.id.as_str());
            }
        }
    }
    println!("```mermaid\nflowchart LR");
    for d in &content.dilemmas {
        let shape = if d.followup_only {
            format!("{}([\"{}\"])", d.id, d.title.replace('"', "'"))
        } else {
            format!("{}[\"{}\"]", d.id, d.title.replace('"', "'"))
        };
        println!("  {shape}");
    }
    let mut edges = BTreeSet::new();
    for d in &content.dilemmas {
        for o in &d.options {
            if let Some(f) = &o.followup {
                edges.insert(format!(
                    "  {} -->|{}| {}",
                    d.id,
                    o.label.replace('"', "'"),
                    f
                ));
            }
        }
        let mut reads: BTreeSet<&str> = BTreeSet::new();
        reads.extend(d.requires.flags.iter().map(String::as_str));
        for cb in &d.callbacks {
            reads.extend(cb.requires.flags.iter().map(String::as_str));
        }
        for o in &d.options {
            for cb in &o.callbacks {
                reads.extend(cb.requires.flags.iter().map(String::as_str));
            }
        }
        for f in reads {
            for src in setters.get(f).into_iter().flatten() {
                if *src != d.id {
                    edges.insert(format!("  {src} -.->|{f}| {}", d.id));
                }
            }
        }
    }
    for e in edges {
        println!("{e}");
    }
    println!("```");
    ExitCode::SUCCESS
}

fn fmt_fx(content: &Content, fx: &sim::content::Effects) -> String {
    fx.iter()
        .map(|(k, v)| {
            let name = content.meter(k).map(|m| m.name.as_str()).unwrap_or(k);
            format!("{name} {v:+}")
        })
        .collect::<Vec<_>>()
        .join(", ")
}
