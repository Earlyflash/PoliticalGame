//! Keyboard play on the game screen, so a whole run works without a mouse
//! (Steam Deck's keyboard emulation included).
//!
//! `1`–`5` pick an option, the arrow keys (or `W`/`S`) move between them,
//! `Enter` or `Space` decides or continues, `Z` sleeps on it, and `Esc`
//! opens the pause menu (handled there).

use eframe::egui::{self, Key, Modifiers};

const NUMBERS: [Key; 9] = [
    Key::Num1,
    Key::Num2,
    Key::Num3,
    Key::Num4,
    Key::Num5,
    Key::Num6,
    Key::Num7,
    Key::Num8,
    Key::Num9,
];

/// The keys pressed this frame that the game screen acts on.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub(crate) struct Keys {
    /// A number key: pick that option (1-based, as printed on its stub).
    pub number: Option<usize>,
    /// Up (-1) or down (+1) through the options.
    pub step: i32,
    /// Enter or Space: decide, or continue past the paper.
    pub confirm: bool,
    /// Z: sleep on it.
    pub defer: bool,
}

impl Keys {
    /// Read (and consume, so a focused button doesn't also fire) this
    /// frame's keys.
    pub(crate) fn read(ctx: &egui::Context) -> Self {
        ctx.input_mut(|i| {
            let mut press = |k| i.consume_key(Modifiers::NONE, k);
            let number = NUMBERS.iter().position(|&k| press(k)).map(|n| n + 1);
            let up = press(Key::ArrowUp) | press(Key::W);
            let down = press(Key::ArrowDown) | press(Key::S);
            let confirm = press(Key::Enter) | press(Key::Space);
            let defer = press(Key::Z);
            Keys {
                number,
                step: i32::from(down) - i32::from(up),
                confirm,
                defer,
            }
        })
    }
}

/// The option selected after `keys`, given the options on offer (their
/// indices into the dilemma, in display order) and the current selection.
/// A number picks that slip; up/down move one slip and wrap around, starting
/// from the top (or bottom) when nothing is selected yet.
pub(crate) fn select(options: &[usize], selected: Option<usize>, keys: Keys) -> Option<usize> {
    if let Some(n) = keys.number {
        return options.get(n - 1).copied().or(selected);
    }
    if keys.step == 0 || options.is_empty() {
        return selected;
    }
    let len = options.len() as i32;
    let at = selected.and_then(|s| options.iter().position(|&o| o == s));
    let next = match at {
        Some(p) => (p as i32 + keys.step).rem_euclid(len),
        None if keys.step > 0 => 0,
        None => len - 1,
    };
    Some(options[next as usize])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn num(n: usize) -> Keys {
        Keys {
            number: Some(n),
            ..Keys::default()
        }
    }

    fn step(s: i32) -> Keys {
        Keys {
            step: s,
            ..Keys::default()
        }
    }

    #[test]
    fn numbers_pick_slips_in_display_order() {
        // Option 1 is locked, so the slips are options 0, 2 and 3.
        let opts = [0, 2, 3];
        assert_eq!(select(&opts, None, num(2)), Some(2));
        assert_eq!(select(&opts, None, num(3)), Some(3));
        // No fourth slip: keep what was selected.
        assert_eq!(select(&opts, Some(0), num(4)), Some(0));
        assert_eq!(select(&opts, None, num(4)), None);
    }

    #[test]
    fn arrows_move_and_wrap() {
        let opts = [0, 2, 3];
        assert_eq!(select(&opts, None, step(1)), Some(0));
        assert_eq!(select(&opts, None, step(-1)), Some(3));
        assert_eq!(select(&opts, Some(0), step(1)), Some(2));
        assert_eq!(select(&opts, Some(3), step(1)), Some(0));
        assert_eq!(select(&opts, Some(0), step(-1)), Some(3));
        assert_eq!(select(&opts, Some(2), Keys::default()), Some(2));
        assert_eq!(select(&[], None, step(1)), None);
    }
}
