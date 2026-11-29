//! Desktop front-end — Prototype A, "The Desk".
//! A thin view over `sim::Game`: all rules live in the sim crate.

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use eframe::egui::{self, Color32, RichText, Vec2};
use sim::content::{Effects, MeterRef, Stance};
use sim::{Content, Ending, Game, TurnReport};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// Command-line options. Mostly for automation: `--screenshot` lets agents
/// and CI capture the UI without a human.
#[derive(Default, Clone)]
struct Args {
    seed: Option<u64>,
    /// Make this many choices automatically before showing the UI.
    autoplay: u32,
    /// Leave the last autoplay result on screen (report card) instead of
    /// continuing to the next dilemma.
    stop_on_report: bool,
    estimates: bool,
    screenshot: Option<std::path::PathBuf>,
}

impl Args {
    fn parse() -> Self {
        let mut a = Args::default();
        let mut it = std::env::args().skip(1);
        while let Some(arg) = it.next() {
            match arg.as_str() {
                "--seed" => a.seed = it.next().and_then(|v| v.parse().ok()),
                "--autoplay" => a.autoplay = it.next().and_then(|v| v.parse().ok()).unwrap_or(0),
                "--report" => a.stop_on_report = true,
                "--estimates" => a.estimates = true,
                "--screenshot" => a.screenshot = it.next().map(Into::into),
                "--help" | "-h" => {
                    println!(
                        "leader [--seed N] [--autoplay N] [--report] [--estimates] [--screenshot out.png]"
                    );
                    std::process::exit(0);
                }
                other => eprintln!("ignoring unknown argument: {other}"),
            }
        }
        a
    }
}

const ACCENT: Color32 = Color32::from_rgb(214, 170, 92);
const GOOD: Color32 = Color32::from_rgb(110, 190, 120);
const BAD: Color32 = Color32::from_rgb(220, 100, 90);
const MUTED: Color32 = Color32::from_rgb(150, 150, 160);
const ECHO: Color32 = Color32::from_rgb(150, 170, 220);
const CARD: Color32 = Color32::from_rgb(34, 36, 44);

fn main() -> eframe::Result {
    let args = Args::parse();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("The Weight of Office")
            .with_inner_size([1320.0, 820.0])
            .with_min_inner_size([1000.0, 640.0]),
        ..Default::default()
    };
    eframe::run_native(
        "the-weight-of-office",
        options,
        Box::new(move |cc| Ok(Box::new(LeaderApp::new(cc, args)))),
    )
}

enum Screen {
    Title,
    Playing,
    /// Showing the consequences of the last choice.
    Report(Box<TurnReport>),
    Over,
    Error(String),
}

struct LeaderApp {
    content: Option<Arc<Content>>,
    game: Option<Game>,
    screen: Screen,
    seed: u64,
    show_estimates: bool,
    args: Args,
    frames: u32,
    shot_done: Arc<AtomicBool>,
    shot_requested: bool,
}

impl LeaderApp {
    fn new(cc: &eframe::CreationContext<'_>, args: Args) -> Self {
        setup_style(&cc.egui_ctx);
        let mut app = Self::load(args.clone());
        app.args = args;
        app.show_estimates = app.args.estimates;
        if let Some(seed) = app.args.seed {
            app.seed = seed;
        }
        if app.args.autoplay > 0 && app.content.is_some() {
            app.new_game();
            app.autoplay();
        }
        app
    }

    /// Deterministic autoplay: cycles through option indices.
    fn autoplay(&mut self) {
        let Some(game) = self.game.as_mut() else {
            return;
        };
        for step in 0..self.args.autoplay {
            if game.is_over() {
                self.screen = Screen::Over;
                return;
            }
            let opts = game.available_options();
            let pick = opts[step as usize % opts.len()].0;
            if let Ok(r) = game.choose(pick) {
                self.screen = Screen::Report(Box::new(r));
            }
        }
        if !self.args.stop_on_report {
            self.screen = if game.is_over() {
                Screen::Over
            } else {
                Screen::Playing
            };
        }
    }

    fn load(args: Args) -> Self {
        let loaded = sim::find_content_dir()
            .ok_or_else(|| "Could not find the content/ folder.".to_string())
            .and_then(|d| Content::load_dir(d).map_err(|e| e.to_string()));
        match loaded {
            Ok(c) => Self {
                content: Some(Arc::new(c)),
                game: None,
                screen: Screen::Title,
                seed: seed_from_time(),
                show_estimates: false,
                args,
                frames: 0,
                shot_done: Arc::default(),
                shot_requested: false,
            },
            Err(e) => Self {
                content: None,
                game: None,
                screen: Screen::Error(e),
                seed: 0,
                show_estimates: false,
                args,
                frames: 0,
                shot_done: Arc::default(),
                shot_requested: false,
            },
        }
    }

    fn new_game(&mut self) {
        if let Some(c) = &self.content {
            self.game = Some(Game::new(Arc::clone(c), self.seed));
            self.seed = self.seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            self.screen = Screen::Playing;
        }
    }
}

impl eframe::App for LeaderApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        match &self.screen {
            Screen::Error(e) => {
                let e = e.clone();
                egui::CentralPanel::default().show(ui, |ui| {
                    ui.heading(RichText::new("Failed to load game content").color(BAD));
                    ui.label(e);
                });
            }
            Screen::Title => self.title_screen(ui),
            _ => self.game_screen(ui),
        }
        self.handle_screenshot(ui.ctx());
    }
}

impl LeaderApp {
    fn handle_screenshot(&mut self, ctx: &egui::Context) {
        let Some(path) = self.args.screenshot.clone() else {
            return;
        };
        self.frames += 1;
        if self.shot_done.load(Ordering::SeqCst) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        // Let layout settle for a few frames first.
        if self.frames >= 5 && !self.shot_requested {
            self.shot_requested = true;
            let done = Arc::clone(&self.shot_done);
            let repaint = ctx.clone();
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(
                egui::ScreenshotCallback::new(move |img| {
                    match save_png(&path, &img) {
                        Ok(()) => println!("screenshot saved to {}", path.display()),
                        Err(e) => eprintln!("screenshot failed: {e}"),
                    }
                    done.store(true, Ordering::SeqCst);
                    repaint.request_repaint();
                }),
            ));
        }
        ctx.request_repaint();
    }
}

fn save_png(
    path: &std::path::Path,
    img: &egui::ColorImage,
) -> Result<(), Box<dyn std::error::Error>> {
    let file = std::io::BufWriter::new(std::fs::File::create(path)?);
    let mut enc = png::Encoder::new(file, img.size[0] as u32, img.size[1] as u32);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    let mut w = enc.write_header()?;
    let bytes: Vec<u8> = img.pixels.iter().flat_map(|c| c.to_array()).collect();
    w.write_image_data(&bytes)?;
    Ok(())
}

impl LeaderApp {
    fn title_screen(&mut self, ui: &mut egui::Ui) {
        let Some(c) = self.content.clone() else {
            return;
        };
        let mut start = false;
        egui::CentralPanel::default().show(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(ui.available_height() * 0.25);
                ui.label(RichText::new(&c.world.game.title).size(48.0).color(ACCENT));
                ui.add_space(8.0);
                ui.label(
                    RichText::new(format!(
                        "You have just been sworn in as {} of {}.",
                        c.world.game.leader_title, c.world.game.country
                    ))
                    .size(18.0)
                    .color(MUTED),
                );
                ui.add_space(40.0);
                if big_button(ui, "Take the oath").clicked() {
                    start = true;
                }
                ui.add_space(8.0);
                if big_button(ui, "Quit").clicked() {
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                }
                ui.add_space(30.0);
                ui.label(
                    RichText::new(format!(
                        "{} dilemmas loaded · prototype build",
                        c.dilemmas.len()
                    ))
                    .small()
                    .color(MUTED),
                );
            });
        });
        if start {
            self.new_game();
        }
    }

    fn game_screen(&mut self, ui: &mut egui::Ui) {
        let Some(game) = self.game.as_mut() else {
            return;
        };
        let content = Arc::clone(&game.content);
        let cfg = &content.world.game;

        egui::Panel::top("top").show(ui, |ui| {
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(&cfg.title).size(20.0).color(ACCENT));
                ui.separator();
                ui.label(
                    RichText::new(format!(
                        "Term {} of {} · {} {} of {}",
                        game.term().min(cfg.terms),
                        cfg.terms,
                        cfg.turn_label,
                        game.turn_in_term(),
                        cfg.turns_per_term
                    ))
                    .size(16.0),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.checkbox(&mut self.show_estimates, "Advisor estimates");
                    ui.separator();
                    let vote = game.projected_vote();
                    let color = if vote >= cfg.win_threshold { GOOD } else { BAD };
                    ui.label(
                        RichText::new(format!("Projected vote {vote:.1}%"))
                            .size(16.0)
                            .color(color),
                    );
                });
            });
            ui.add_space(6.0);
        });

        egui::Panel::left("meters")
            .exact_size(300.0)
            .show(ui, |ui| meters_panel(ui, game));

        egui::Panel::right("log")
            .exact_size(300.0)
            .show(ui, |ui| log_panel(ui, game));

        let mut next: Option<Screen> = None;
        egui::CentralPanel::default().show(ui, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.add_space(24.0);
                match &self.screen {
                    Screen::Playing => {
                        if let Some(choice) = dilemma_card(ui, game, self.show_estimates)
                            && let Ok(report) = game.choose(choice)
                        {
                            next = Some(Screen::Report(Box::new(report)));
                        }
                    }
                    Screen::Report(report) => {
                        if report_card(ui, game, report) {
                            next = Some(if game.is_over() {
                                Screen::Over
                            } else {
                                Screen::Playing
                            });
                        }
                    }
                    Screen::Over if game_over_card(ui, game) => {
                        next = Some(Screen::Title);
                    }
                    _ => {}
                }
            });
        });
        if let Some(s) = next {
            self.screen = s;
        }
    }
}

fn meters_panel(ui: &mut egui::Ui, game: &Game) {
    let content = &game.content;
    egui::ScrollArea::vertical().show(ui, |ui| {
        ui.add_space(10.0);
        section(ui, "THE NATION");
        for m in &content.world.stats {
            meter_bar(
                ui,
                &m.name,
                game.value(&m.id),
                m.max,
                m.fail_below,
                &m.description,
            );
        }
        ui.add_space(12.0);
        section(ui, "FACTION APPROVAL");
        let total: f32 = content.world.factions.iter().map(|f| f.weight).sum();
        for f in &content.world.factions {
            let name = format!("{}  ({:.0}% of voters)", f.name, f.weight / total * 100.0);
            meter_bar(
                ui,
                &name,
                game.value(&f.id),
                f.max,
                f.fail_below,
                &f.description,
            );
        }
        ui.add_space(12.0);
        section(ui, "CABINET CONFIDENCE");
        let cab = &content.world.cabinet;
        for a in &content.world.advisors {
            if game.in_cabinet(&a.id) {
                meter_bar(
                    ui,
                    &format!("{} · {}", a.name, short_role(&a.role)),
                    game.confidence(&a.id),
                    100,
                    Some(cab.resign_below),
                    &a.role,
                );
            } else {
                ui.label(
                    RichText::new(format!("{} — resigned", a.name))
                        .strikethrough()
                        .color(MUTED),
                );
                ui.add_space(4.0);
            }
        }
        ui.label(
            RichText::new(format!(
                "{} of {} resignations brings the government down",
                game.state.resigned.len(),
                cab.max_resignations
            ))
            .small()
            .color(if game.state.resigned.is_empty() {
                MUTED
            } else {
                BAD
            }),
        );
        if !game.state.history.is_empty() {
            ui.add_space(12.0);
            section(ui, "YOUR RECORD");
            ui.label(format!("Seen as: {}", game.lean_label())).on_hover_text(
                "How commentators read your decisions so far. The press is not neutral about it.",
            );
        }
    });
}

fn section(ui: &mut egui::Ui, title: &str) {
    ui.label(RichText::new(title).color(MUTED).strong());
    ui.add_space(4.0);
}

fn short_role(role: &str) -> &str {
    role.strip_prefix("Minister of the ")
        .or_else(|| role.strip_prefix("Minister of "))
        .unwrap_or(role)
}

fn meter_bar(ui: &mut egui::Ui, name: &str, value: i32, max: i32, fail: Option<i32>, desc: &str) {
    let frac = (value as f32 / max.max(1) as f32).clamp(0.0, 1.0);
    let danger = fail.is_some_and(|f| value - f < 15) || value < 25;
    let color = if danger {
        BAD
    } else if value >= 60 {
        GOOD
    } else {
        ACCENT
    };
    ui.label(name);
    ui.add(
        egui::ProgressBar::new(frac)
            .text(value.to_string())
            .fill(color.gamma_multiply(0.8))
            .desired_height(12.0),
    )
    .on_hover_text(desc);
    ui.add_space(3.0);
}

fn when(game: &Game, turn: u32) -> String {
    let tpt = game.content.world.game.turns_per_term;
    format!("T{} Q{}", turn / tpt + 1, turn % tpt + 1)
}

fn log_panel(ui: &mut egui::Ui, game: &Game) {
    ui.add_space(10.0);
    section(ui, "CHRONICLE");
    egui::ScrollArea::vertical().show(ui, |ui| {
        for e in game.state.log.iter().rev() {
            ui.label(RichText::new(when(game, e.turn)).small().color(MUTED));
            ui.label(&e.text);
            if let Some(o) = &e.origin {
                ui.label(
                    RichText::new(format!(
                        "↩ because of: {} ({})",
                        o.title,
                        when(game, o.turn)
                    ))
                    .small()
                    .italics()
                    .color(ECHO),
                );
            }
            changes_row(ui, &game.content, &e.changes);
            ui.add_space(6.0);
        }
    });
}

fn advisor_name<'a>(content: &'a Content, id: &'a str) -> (&'a str, &'a str) {
    content
        .advisor(id)
        .map(|a| (a.name.as_str(), short_role(&a.role)))
        .unwrap_or((id, ""))
}

/// Returns the chosen option index, if one was clicked.
fn dilemma_card(ui: &mut egui::Ui, game: &Game, estimates: bool) -> Option<usize> {
    let d = game.current_dilemma()?;
    let content = &game.content;
    let mut picked = None;
    card(ui, |ui| {
        ui.label(RichText::new(&d.title).size(30.0).color(ACCENT));
        if let Some(a) = d.advisor.as_deref().and_then(|a| content.advisor(a)) {
            ui.label(
                RichText::new(format!("Briefing from {} · {}", a.name, a.role))
                    .italics()
                    .color(MUTED),
            );
        }
        ui.add_space(12.0);
        for (i, para) in game.briefing().iter().enumerate() {
            if i == 0 {
                ui.label(RichText::new(para).size(17.0));
            } else {
                ui.add_space(6.0);
                ui.label(RichText::new(para).size(16.0).italics().color(ECHO));
            }
        }
        ui.add_space(20.0);
        for (i, c) in game.available_options() {
            let resp = ui.add_sized(
                Vec2::new(ui.available_width(), 42.0),
                egui::Button::new(RichText::new(&c.label).size(17.0)),
            );
            if estimates {
                changes_row(ui, content, &c.effects);
            }
            if !c.description.is_empty() {
                ui.label(RichText::new(&c.description).small().color(MUTED));
            }
            for a in game.advice(c) {
                let (name, role) = advisor_name(content, &a.advisor);
                let (mark, color) = match a.stance {
                    Stance::For => ("✔", GOOD),
                    Stance::Against => ("✘", BAD),
                };
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    ui.label(RichText::new(mark).color(color));
                    ui.label(
                        RichText::new(format!("{name} ({role}):"))
                            .color(color)
                            .strong(),
                    );
                    ui.label(RichText::new(format!("“{}”", a.text)).italics());
                });
            }
            if resp.clicked() {
                picked = Some(i);
            }
            ui.add_space(12.0);
        }
    });
    picked
}

/// Returns true when the player clicks Continue.
fn report_card(ui: &mut egui::Ui, game: &Game, r: &TurnReport) -> bool {
    let content = &game.content;
    let mut cont = false;
    card(ui, |ui| {
        ui.label(RichText::new(&r.outcome).size(21.0));
        if !r.consequences.is_empty() {
            ui.add_space(14.0);
            section(ui, "CONSEQUENCES");
            for c in &r.consequences {
                consequence_line(ui, content, &c.meter, c.delta, &c.why);
            }
        }
        if !r.callbacks.is_empty() {
            ui.add_space(14.0);
            section(ui, "BECAUSE OF WHAT YOU DID BEFORE");
            for cb in &r.callbacks {
                ui.label(
                    RichText::new(format!("↩ {}", cb.text))
                        .italics()
                        .color(ECHO),
                );
                changes_row(ui, content, &cb.changes);
            }
        }
        if !r.cabinet.is_empty() {
            ui.add_space(14.0);
            section(ui, "THE CABINET");
            for c in &r.cabinet {
                let (name, role) = advisor_name(content, &c.advisor);
                let (verb, color) = if c.resigned {
                    ("has resigned".to_string(), BAD)
                } else if c.delta >= 0 {
                    (format!("felt heard ({:+} confidence)", c.delta), GOOD)
                } else if c.delta == -content.world.cabinet.sidelined {
                    (format!("was passed over ({:+} confidence)", c.delta), MUTED)
                } else {
                    (format!("feels overruled ({:+} confidence)", c.delta), BAD)
                };
                ui.label(RichText::new(format!("{name} ({role}) {verb}")).color(color));
            }
        }
        if !r.events.is_empty() {
            ui.add_space(14.0);
            section(ui, "MEANWHILE…");
            for e in &r.events {
                ui.label(format!("• {}", e.text));
                if let Some(o) = &e.origin {
                    ui.label(
                        RichText::new(format!(
                            "   ↩ A consequence of “{}” — you chose “{}” ({})",
                            o.title,
                            o.choice,
                            when(game, o.turn)
                        ))
                        .small()
                        .italics()
                        .color(ECHO),
                    );
                }
                changes_row(ui, content, &e.changes);
            }
        }
        if let Some(el) = &r.election {
            ui.add_space(18.0);
            let (msg, color) = if el.won {
                ("RE-ELECTED", GOOD)
            } else {
                ("DEFEATED", BAD)
            };
            ui.label(
                RichText::new(format!("Election day: {:.1}% — {msg}", el.share))
                    .size(26.0)
                    .color(color),
            );
        }
        ui.add_space(20.0);
        let label = if r.ending.is_some() {
            "The verdict"
        } else {
            "Continue"
        };
        if big_button(ui, label).clicked() {
            cont = true;
        }
    });
    cont
}

fn consequence_line(ui: &mut egui::Ui, content: &Content, meter: &str, delta: i32, why: &str) {
    let name = content
        .meter(meter)
        .map(|m| m.name.as_str())
        .unwrap_or(meter);
    let color = if delta >= 0 { GOOD } else { BAD };
    ui.horizontal_wrapped(|ui| {
        ui.label(
            RichText::new(format!("{name} {delta:+}"))
                .color(color)
                .strong(),
        );
        if !why.is_empty() {
            ui.label(RichText::new(format!("— {why}")).color(MUTED));
        }
    });
}

fn game_over_card(ui: &mut egui::Ui, game: &Game) -> bool {
    let mut back = false;
    let content = &game.content;
    let cfg = &content.world.game;
    card(ui, |ui| {
        let (title, body) = match &game.state.ending {
            Some(Ending::Retired { terms }) => (
                "You leave office undefeated".to_string(),
                format!(
                    "After {terms} terms you hand over the keys to {}. History will judge — but you got to write the first draft.",
                    cfg.country
                ),
            ),
            Some(Ending::LostElection { term, share }) => (
                "Defeated at the ballot box".to_string(),
                format!(
                    "At the end of term {term} you won just {share:.1}% of the vote. You concede shortly after midnight."
                ),
            ),
            Some(Ending::CabinetCollapse { resigned }) => {
                let names: Vec<&str> = resigned
                    .iter()
                    .map(|r| advisor_name(content, r).0)
                    .collect();
                (
                    "Your cabinet has abandoned you".to_string(),
                    format!(
                        "{}\n\nResigned: {}.",
                        content.world.cabinet.collapse_text,
                        names.join(", ")
                    ),
                )
            }
            Some(Ending::Collapse { text, .. }) => {
                ("Your government has fallen".to_string(), text.clone())
            }
            None => ("…".into(), String::new()),
        };
        ui.label(RichText::new(title).size(32.0).color(ACCENT));
        ui.add_space(10.0);
        ui.label(RichText::new(body).size(17.0));
        ui.add_space(16.0);
        ui.label(
            RichText::new(format!(
                "Quarters served: {} · Remembered as: {}",
                game.state.turn,
                game.lean_label()
            ))
            .color(MUTED),
        );
        for el in &game.state.elections {
            ui.label(
                RichText::new(format!(
                    "Election {}: {:.1}% {}",
                    el.term,
                    el.share,
                    if el.won { "✔" } else { "✘" }
                ))
                .color(MUTED),
            );
        }
        ui.add_space(14.0);
        section(ui, "THE DECISIONS THAT DEFINED YOU");
        for o in &game.state.history {
            ui.label(
                RichText::new(format!(
                    "{}  {} — {}",
                    when(game, o.turn),
                    o.title,
                    o.choice
                ))
                .small(),
            );
        }
        ui.add_space(20.0);
        if big_button(ui, "Return to title").clicked() {
            back = true;
        }
    });
    back
}

fn changes_row(ui: &mut egui::Ui, content: &Content, fx: &Effects) {
    if fx.is_empty() {
        return;
    }
    ui.horizontal_wrapped(|ui| {
        for (k, v) in fx {
            let name = content.meter(k).map(|m| m.name.as_str()).unwrap_or(k);
            let color = if *v >= 0 { GOOD } else { BAD };
            let prefix = match content.meter_ref(k) {
                Some(MeterRef::Faction(_)) => "♟ ",
                _ => "",
            };
            ui.label(
                RichText::new(format!("{prefix}{name} {v:+}"))
                    .small()
                    .color(color),
            );
        }
    });
}

fn card(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    let width = ui.available_width().min(720.0);
    ui.vertical_centered(|ui| {
        egui::Frame::new()
            .fill(CARD)
            .inner_margin(28.0)
            .corner_radius(10.0)
            .show(ui, |ui| {
                ui.set_width(width - 56.0);
                ui.with_layout(egui::Layout::top_down(egui::Align::Min), add);
            });
    });
}

fn big_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    ui.add_sized(
        Vec2::new(260.0, 44.0),
        egui::Button::new(RichText::new(text).size(18.0)),
    )
}

fn setup_style(ctx: &egui::Context) {
    ctx.set_visuals(egui::Visuals::dark());
    ctx.global_style_mut(|s| {
        s.spacing.item_spacing = Vec2::new(8.0, 6.0);
        s.spacing.button_padding = Vec2::new(14.0, 8.0);
    });
}

fn seed_from_time() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(7)
}
