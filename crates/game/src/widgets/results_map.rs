//! Election night's results map and swingometer, above the chamber.
//!
//! The map is a pixel-art Calder drawn from `[election] map` in content:
//! regions colour in one at a time as they "declare", smallest first, in
//! the colour of the party that carried them. Beside it a big swingometer
//! swings from your last result to tonight's, wobbling while the count is
//! on. Both run on the same clock as the seat chart, so a click on any of
//! them skips to the final result. Presentation only: the regions are a
//! breakdown of the national vote (`sim::election::regions`), not a second
//! model.

use super::gauges::{arc, on_arc};
use super::hemicycle::{party_colour, progress};
use crate::style::palette;
use crate::style::{Type, TypeExt};
use eframe::egui::{self, Color32, Pos2, Rect, RichText, Sense, Shape, Stroke, Vec2};
use sim::Game;
use sim::election::{Count, RegionResult};
use sim::game::ElectionResult;

/// Largest map cell, in points.
const CELL: f32 = 12.0;
/// Swing, in points of vote share, at which the needle hits the end stop.
const SWING_RANGE: f32 = 10.0;
const DIAL: Vec2 = Vec2::new(200.0, 132.0);

/// The map, the swingometer and the list of declared regions. Draws nothing
/// when the world or the save has no regions.
pub(super) fn election_night(ui: &mut egui::Ui, game: &Game, el: &ElectionResult, count: &Count) {
    let defs = &game.content.world.election.regions;
    let map = &game.content.world.election.map;
    if el.regions.is_empty() || el.regions.len() != defs.len() || map.is_empty() {
        return;
    }
    let order = declare_order(&el.regions);
    let mut clicked = false;
    let shown = progress(ui, el, false);
    let declared = declared_regions(order.len(), shown);

    ui.horizontal_top(|ui| {
        clicked |= draw_map(
            ui,
            game,
            el,
            &order[..declared],
            if shown < 1.0 {
                order.get(declared.wrapping_sub(1))
            } else {
                None
            },
        );
        ui.add_space(12.0);
        ui.vertical(|ui| {
            clicked |= draw_swingometer(ui, game, el, count, shown);
            ui.add_space(6.0);
            tally(ui, game, el, count, &order[..declared]);
        });
    });
    if clicked {
        progress(ui, el, true);
    }
}

/// Regions in the order they declare: smallest first, as on a real night
/// when the big cities count last. Ties keep content order.
fn declare_order(regions: &[RegionResult]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..regions.len()).collect();
    order.sort_by(|&a, &b| regions[a].size.total_cmp(&regions[b].size).then(a.cmp(&b)));
    order
}

/// How many of `n` regions have declared at `progress` (0..1).
fn declared_regions(n: usize, progress: f32) -> usize {
    if progress >= 1.0 {
        n
    } else {
        ((n as f32 * progress).floor() as usize).min(n)
    }
}

/// The pixel map. `latest` is the region that declared last, outlined.
/// Returns true when clicked.
fn draw_map(
    ui: &mut egui::Ui,
    game: &Game,
    el: &ElectionResult,
    declared: &[usize],
    latest: Option<&usize>,
) -> bool {
    let world = &game.content.world.election;
    let rows: Vec<Vec<char>> = world.map.iter().map(|r| r.chars().collect()).collect();
    let (w, h) = (rows[0].len(), rows.len());
    let cell = ((ui.available_width() - DIAL.x - 24.0) / w as f32)
        .clamp(4.0, CELL)
        .floor();
    let size = Vec2::new(w as f32 * cell, h as f32 * cell);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 3.0, palette().night);

    let region_of = |ch: char| world.regions.iter().position(|r| r.key == ch);
    let fill = |ri: usize| -> Color32 {
        if declared.contains(&ri) {
            party_colour(el.regions[ri].winner())
        } else {
            palette().wall
        }
    };
    let at = |x: usize, y: usize| {
        Rect::from_min_size(
            rect.min + Vec2::new(x as f32, y as f32) * cell,
            Vec2::splat(cell),
        )
    };

    // Land, cell by cell, with a faint pixel grid on undeclared ground.
    for (y, row) in rows.iter().enumerate() {
        for (x, &ch) in row.iter().enumerate() {
            let Some(ri) = region_of(ch) else {
                continue;
            };
            let r = at(x, y);
            painter.rect_filled(r, 0.0, fill(ri));
            if !declared.contains(&ri) {
                painter.rect_stroke(
                    r.shrink(cell * 0.3),
                    0.0,
                    Stroke::new(1.0, palette().wall_dark),
                    egui::StrokeKind::Inside,
                );
            }
        }
    }
    // Borders: an edge between two different cells (or land and sea).
    let border = Stroke::new((cell / 6.0).max(1.0), palette().outline);
    let highlight = Stroke::new((cell / 4.0).max(1.5), Color32::WHITE);
    let key_at = |x: isize, y: isize| -> char {
        if x < 0 || y < 0 {
            return '.';
        }
        rows.get(y as usize)
            .and_then(|r| r.get(x as usize))
            .copied()
            .unwrap_or('.')
    };
    let latest_key = latest.map(|&i| world.regions[i].key);
    for (y, row) in rows.iter().enumerate() {
        for (x, &ch) in row.iter().enumerate() {
            if ch == '.' {
                continue;
            }
            let r = at(x, y);
            let (xi, yi) = (x as isize, y as isize);
            let edges = [
                (key_at(xi, yi - 1), [r.left_top(), r.right_top()]),
                (key_at(xi, yi + 1), [r.left_bottom(), r.right_bottom()]),
                (key_at(xi - 1, yi), [r.left_top(), r.left_bottom()]),
                (key_at(xi + 1, yi), [r.right_top(), r.right_bottom()]),
            ];
            for (other, seg) in edges {
                if other != ch {
                    let stroke = if Some(ch) == latest_key {
                        highlight
                    } else {
                        border
                    };
                    painter.line_segment(seg, stroke);
                }
            }
        }
    }

    let resp = resp.on_hover_ui(|ui| {
        for (i, def) in world.regions.iter().enumerate() {
            let r = &el.regions[i];
            let text = if declared.contains(&i) {
                let p = r.winner();
                format!("{}: {} {:.0}%", def.name, party_name(game, p), r.votes[p])
            } else {
                format!("{}: still counting", def.name)
            };
            ui.label(text);
        }
    });
    resp.clicked()
}

/// The big swingometer: the needle on the swing in your vote share since
/// your last result (or since you took office). Returns true when clicked.
fn draw_swingometer(
    ui: &mut egui::Ui,
    game: &Game,
    el: &ElectionResult,
    count: &Count,
    shown: f32,
) -> bool {
    let before = previous_share(game, el);
    let swing = count.yours().votes - before;
    let (rect, resp) = ui.allocate_exact_size(DIAL, Sense::click());
    let painter = ui.painter_at(rect);
    let radius = DIAL.x / 2.0 - 24.0;
    let centre = Pos2::new(rect.center().x, rect.top() + radius + 20.0);

    // Left half: swing against you; right half: swing to you.
    let against = party_colour(1).gamma_multiply(0.75);
    let to_you = party_colour(0).gamma_multiply(0.85);
    let band = radius * 0.28;
    for (from, to, color) in [(0.0, 0.5, against), (0.5, 1.0, to_you)] {
        let mut outer = arc(centre, radius, from, to);
        let mut inner = arc(centre, radius - band, from, to);
        inner.reverse();
        outer.extend(inner);
        // The band isn't convex: draw it as thin quads.
        let n = outer.len() / 2;
        for i in 0..n - 1 {
            let quad = vec![
                outer[i],
                outer[i + 1],
                outer[2 * n - 2 - i],
                outer[2 * n - 1 - i],
            ];
            painter.add(Shape::convex_polygon(quad, color, Stroke::NONE));
        }
    }
    painter.add(Shape::line(
        arc(centre, radius, 0.0, 1.0),
        Stroke::new(2.0, palette().outline),
    ));
    // Ticks every 5 points.
    let mut s = -SWING_RANGE;
    while s <= SWING_RANGE + 0.01 {
        let t = 0.5 + s / (2.0 * SWING_RANGE);
        painter.line_segment(
            [
                on_arc(centre, radius - band, t),
                on_arc(centre, radius + 4.0, t),
            ],
            Stroke::new(if s == 0.0 { 2.5 } else { 1.5 }, palette().outline),
        );
        if s != 0.0 {
            painter.text(
                on_arc(centre, radius + 6.0, t),
                egui::Align2::CENTER_BOTTOM,
                format!("{s:+.0}"),
                Type::Caption.font(),
                palette().muted,
            );
        }
        s += 5.0;
    }

    // The needle eases out to tonight's swing, wobbling while results come in.
    let wobble = (shown * 26.0).sin() * (1.0 - shown) * 2.5;
    let reading = (swing * shown + wobble).clamp(-SWING_RANGE, SWING_RANGE);
    let t = 0.5 + reading / (2.0 * SWING_RANGE);
    let tip = on_arc(centre, radius - 4.0, t);
    painter.line_segment([centre, tip], Stroke::new(4.0, palette().outline));
    painter.line_segment([centre, tip], Stroke::new(2.0, palette().parchment));
    painter.circle_filled(centre, 6.0, palette().gold);
    painter.circle_stroke(centre, 6.0, Stroke::new(1.5, palette().outline));

    ui.label(
        RichText::new("Swing since the last vote")
            .color(palette().muted)
            .ty(Type::Caption),
    );
    let party = &game.content.world.election.party;
    let text = if shown < 1.0 {
        format!("{party}: counting…")
    } else {
        format!("{party}: {swing:+.1} points")
    };
    ui.label(
        RichText::new(text)
            .strong()
            .color(if shown >= 1.0 && swing >= 0.0 {
                palette().good
            } else {
                palette().text
            }),
    );
    ui.label(
        RichText::new(format!(
            "{before:.1}% {} → {:.1}%",
            since(game, el),
            count.yours().votes
        ))
        .color(palette().muted)
        .ty(Type::Caption),
    );
    resp.clicked()
}

/// Regions declared so far, latest first, and who carried each.
fn tally(ui: &mut egui::Ui, game: &Game, el: &ElectionResult, count: &Count, declared: &[usize]) {
    let defs = &game.content.world.election.regions;
    let counted: f32 = declared.iter().map(|&i| el.regions[i].size).sum();
    ui.label(
        RichText::new(format!("{counted:.0}% of the vote counted"))
            .color(palette().muted)
            .ty(Type::Caption),
    );
    for &i in declared.iter().rev() {
        let r = &el.regions[i];
        let p = r.winner();
        ui.horizontal(|ui| {
            let (sw, _) = ui.allocate_exact_size(Vec2::splat(10.0), Sense::hover());
            ui.painter().rect_filled(sw, 1.0, party_colour(p));
            let ours = p == 0 || count.coalition.contains(&count.parties[p].id);
            ui.label(
                RichText::new(format!("{}: {}", defs[i].name, party_name(game, p)))
                    .ty(Type::Small)
                    .color(if ours { palette().good } else { palette().text }),
            );
        });
    }
}

fn party_name(game: &Game, index: usize) -> String {
    let el = &game.content.world.election;
    if index == 0 {
        el.party.clone()
    } else {
        el.parties
            .get(index - 1)
            .map_or_else(|| "The opposition".into(), |p| p.name.clone())
    }
}

/// Your share at the last election, or the projected share when you took
/// office for the first one.
fn previous_share(game: &Game, el: &ElectionResult) -> f32 {
    game.state
        .elections
        .iter()
        .rfind(|e| e.term < el.term)
        .map(|e| e.share)
        .or_else(|| game.state.trend.first().map(|s| s.vote))
        .unwrap_or(50.0)
}

fn since(game: &Game, el: &ElectionResult) -> &'static str {
    if game.state.elections.iter().any(|e| e.term < el.term) {
        "last time"
    } else {
        "when you took office"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn regions_declare_smallest_first_and_all_by_the_end() {
        let r = |size: f32| RegionResult {
            id: String::new(),
            size,
            votes: vec![50.0, 50.0],
        };
        let regions = [r(30.0), r(10.0), r(20.0), r(10.0)];
        assert_eq!(declare_order(&regions), vec![1, 3, 2, 0]);
        assert_eq!(declared_regions(4, 0.0), 0);
        assert_eq!(declared_regions(4, 0.5), 2);
        assert_eq!(declared_regions(4, 0.99), 3);
        assert_eq!(declared_regions(4, 1.0), 4);
    }
}
