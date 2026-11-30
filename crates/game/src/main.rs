//! Desktop front-end — Prototype A, "The Desk".
//! A thin view over `sim::Game`: all rules live in the sim crate.

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod assets;
mod portraits;
mod replay;
mod save;
mod screens;
mod screenshot;
mod style;
mod widgets;

use eframe::egui::{self, RichText};
use portraits::Portraits;
use save::SaveSlot;
use sim::{Content, Game, TurnReport};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use style::{BAD, setup_style};
use widgets::View;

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
    /// Start with "Hidden stats" on: words instead of numbers. On unless
    /// `--show-stats` asks for exact numbers.
    hidden_stats: bool,
    /// Commission this poll tier after autoplay (for screenshots).
    poll: Option<String>,
    /// Resume the saved game straight away, skipping the title screen.
    resume: bool,
    /// With `--screenshot`, capture the splash instead of the main menu.
    splash: bool,
    /// UI zoom factor (1.0 = 100%), e.g. to check art stays crisp at 150%.
    ui_scale: Option<f32>,
    /// Window size in points, e.g. `1280x720`, to check small screens.
    size: Option<[f32; 2]>,
    /// Select this option (0-based) of the current dilemma, for screenshots.
    select: Option<usize>,
    /// Start with the chronicle panel shown.
    chronicle: bool,
    /// Start in the classic (plain) layout.
    classic: bool,
    /// Turn off the countdown on breaking-news dilemmas.
    no_timers: bool,
    /// Start new games in this scenario (an id from content/scenarios).
    scenario: Option<String>,
    /// Open on the "Choose your start" screen (for screenshots).
    choose_start: bool,
    /// Start with the pollsters' window open (the phone picked up).
    phone: bool,
    /// Start with the pause menu open (`--pause`), or its options page
    /// (`--pause-options`), for screenshots.
    pause: Option<screens::Page>,
    /// Step through this replay file (`--autoplay N` stops after N decisions).
    replay: Option<std::path::PathBuf>,
    /// Show this much of election night's seat count (0 to 1) instead of
    /// animating it. `--screenshot` defaults to the full count.
    seats: Option<f32>,
    screenshot: Option<std::path::PathBuf>,
}

impl Args {
    fn parse() -> Self {
        let mut a = Args {
            hidden_stats: true,
            ..Args::default()
        };
        let mut it = std::env::args().skip(1);
        while let Some(arg) = it.next() {
            match arg.as_str() {
                "--seed" => a.seed = it.next().and_then(|v| v.parse().ok()),
                "--autoplay" => a.autoplay = it.next().and_then(|v| v.parse().ok()).unwrap_or(0),
                "--report" => a.stop_on_report = true,
                "--estimates" => a.estimates = true,
                "--hidden-stats" => a.hidden_stats = true,
                "--show-stats" => a.hidden_stats = false,
                "--poll" => a.poll = it.next(),
                "--continue" => a.resume = true,
                "--splash" => a.splash = true,
                "--ui-scale" => a.ui_scale = it.next().and_then(|v| v.parse().ok()),
                "--size" => a.size = it.next().and_then(|v| parse_size(&v)),
                "--select" => a.select = it.next().and_then(|v| v.parse().ok()),
                "--chronicle" => a.chronicle = true,
                "--classic" => a.classic = true,
                "--no-timers" => a.no_timers = true,
                "--phone" => a.phone = true,
                "--pause" => a.pause = Some(screens::Page::Main),
                "--pause-options" => a.pause = Some(screens::Page::Options),
                "--replay" => a.replay = it.next().map(Into::into),
                "--scenario" => a.scenario = it.next(),
                "--seats" => a.seats = it.next().and_then(|v| v.parse().ok()),
                "--choose-start" => a.choose_start = true,
                "--screenshot" => a.screenshot = it.next().map(Into::into),
                "--help" | "-h" => {
                    println!(
                        "leader [--seed N] [--autoplay N] [--report] [--estimates] [--hidden-stats] [--poll TIER] [--continue] [--splash] [--ui-scale F] [--size WxH] [--select N] [--chronicle] [--classic] [--no-timers] [--phone] [--pause] [--pause-options] [--scenario ID] [--choose-start] [--replay FILE] [--seats F] [--screenshot out.png]"
                    );
                    println!(
                        "Hidden stats are on by default; --show-stats starts with exact numbers."
                    );
                    std::process::exit(0);
                }
                other => eprintln!("ignoring unknown argument: {other}"),
            }
        }
        a
    }
}

/// `1280x720` -> `[1280.0, 720.0]`.
fn parse_size(v: &str) -> Option<[f32; 2]> {
    let (w, h) = v.split_once('x')?;
    Some([w.parse().ok()?, h.parse().ok()?])
}

fn main() -> eframe::Result {
    let args = Args::parse();
    // With --ui-scale, grow the window to match, like a hi-DPI screen.
    let z = args.ui_scale.filter(|z| *z > 0.0).unwrap_or(1.0);
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("The Weight of Office")
            .with_inner_size({
                let [w, h] = args.size.unwrap_or([1320.0, 820.0]);
                [w * z, h * z]
            })
            .with_min_inner_size([1000.0 * z, 640.0 * z]),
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
    save_slot: SaveSlot,
    seed: u64,
    view: View,
    args: Args,
    frames: u32,
    shot_done: Arc<AtomicBool>,
    shot_requested: bool,
    portraits: Portraits,
    title: screens::TitleState,
    pause: screens::PauseState,
}

impl LeaderApp {
    fn new(cc: &eframe::CreationContext<'_>, args: Args) -> Self {
        setup_style(&cc.egui_ctx);
        if let Some(z) = args.ui_scale.filter(|z| *z > 0.0) {
            cc.egui_ctx.set_zoom_factor(z);
        }
        let mut app = Self::load(args.clone());
        app.args = args;
        app.view = View {
            estimates: app.args.estimates,
            hidden_stats: app.args.hidden_stats,
            chronicle: app.args.chronicle,
            phone: app.args.phone,
            classic: app.args.classic,
            no_timers: app.args.no_timers,
            paused: false,
            still: app.args.screenshot.is_some(),
        };
        if let Some(seed) = app.args.seed {
            app.seed = seed;
        }
        if let (Some(id), Some(c)) = (&app.args.scenario, &app.content) {
            match c.scenarios.iter().position(|s| &s.id == id) {
                Some(i) => app.title.scenario = i,
                None => eprintln!("--scenario {id}: no such scenario"),
            }
        }
        app.title.choosing = app.args.choose_start;
        app.refresh_save_slot();
        if app.args.resume {
            app.continue_game();
        }
        if let Some(path) = app.args.replay.clone() {
            app.play_replay(&path);
        } else if app.args.autoplay > 0 && app.content.is_some() {
            if app.game.is_none() {
                app.new_game();
            }
            app.autoplay();
            app.autosave();
        }
        let seats = app.args.seats.or(app.args.screenshot.as_ref().map(|_| 1.0));
        if let Some(p) = seats {
            widgets::fix_seat_progress(&cc.egui_ctx, p);
        }
        if let (Some(n), Some(game)) = (app.args.select, &app.game) {
            widgets::select_option(&cc.egui_ctx, game, n);
        }
        if let (Some(page), Some(_)) = (app.args.pause, &app.game) {
            app.pause.open_at(page);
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
        if let Some(tier) = &self.args.poll
            && let Err(e) = game.commission_poll(tier)
        {
            eprintln!("--poll {tier}: {e}");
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
        let dir = sim::find_content_dir();
        let portraits = Portraits::new(dir.as_deref());
        let loaded = dir
            .ok_or_else(|| "Could not find the content/ folder.".to_string())
            .and_then(|d| Content::load_dir(d).map_err(|e| e.to_string()));
        match loaded {
            Ok(c) => Self {
                content: Some(Arc::new(c)),
                game: None,
                screen: Screen::Title,
                save_slot: SaveSlot::Empty,
                seed: seed_from_time(),
                view: View::default(),
                args,
                frames: 0,
                shot_done: Arc::default(),
                shot_requested: false,
                portraits,
                title: Default::default(),
                pause: Default::default(),
            },
            Err(e) => Self {
                content: None,
                game: None,
                screen: Screen::Error(e),
                save_slot: SaveSlot::Empty,
                seed: 0,
                view: View::default(),
                args,
                frames: 0,
                shot_done: Arc::default(),
                shot_requested: false,
                portraits,
                title: Default::default(),
                pause: Default::default(),
            },
        }
    }

    fn new_game(&mut self) {
        if let Some(c) = &self.content {
            // The picked scenario, applied to the content this game runs on.
            let content = c
                .scenarios
                .get(self.title.scenario)
                .and_then(|s| c.with_scenario(&s.id))
                .map(Arc::new)
                .unwrap_or_else(|| Arc::clone(c));
            self.game = Some(Game::new(content, self.seed));
            self.seed = self.seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            self.screen = Screen::Playing;
            self.autosave();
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
            _ => {
                self.game_screen(ui);
                self.pause_menu(ui);
            }
        }
        self.handle_screenshot(ui.ctx());
    }
}

fn seed_from_time() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(7)
}
