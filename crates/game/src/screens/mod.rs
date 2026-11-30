//! Full-window screens. Each adds methods to `LeaderApp`.

mod game;
mod game_over;
mod office_scene;
mod title;
mod title_scene;

/// Title-screen state: when the splash gave way to the menu (seconds of UI
/// time; `None` while the splash shows) and which menu item has focus.
#[derive(Default)]
pub(crate) struct TitleState {
    pub(crate) menu_at: Option<f64>,
    pub(crate) focus: usize,
}
