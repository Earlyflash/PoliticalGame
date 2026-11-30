//! The cabinet room: every minister seated side by side at a pixel-art
//! table, as in a meeting, with whoever is speaking saying their piece in a
//! speech bubble directly above their head. Ministers who have resigned
//! leave an empty chair. Presentation only: nothing here touches the
//! simulation.

use crate::assets;
use crate::portraits::{NATIVE, Portraits};
use crate::style::{BUBBLE, MUTED, PALETTE};
use eframe::egui::{self, Color32, Rect, RichText, Shape, Stroke, pos2, vec2};
use sim::Game;

/// One minister's contribution: a header (name, role, stance) and what they
/// say, framed in `color`.
pub(crate) struct Line<'a> {
    pub advisor: &'a str,
    pub header: String,
    pub text: String,
    pub color: Color32,
}

/// Widest a single bubble gets, so one speaker doesn't stretch across the room.
const BUBBLE_MAX: f32 = 440.0;
/// Space between neighbouring bubbles.
const GAP: f32 = 10.0;
/// Room for the bubbles' tails between the bubbles and the heads.
const TAIL: f32 = 20.0;
/// Inner padding of a bubble.
const PAD: i8 = 10;
/// Largest a seated portrait is drawn.
const HEAD_MAX: f32 = 64.0;

/// Draws the room across the full available width.
pub(crate) fn cabinet_room(
    ui: &mut egui::Ui,
    game: &Game,
    portraits: &mut Portraits,
    lines: &[Line],
) {
    let advisors = &game.content.world.advisors;
    let ppp = ui.ctx().pixels_per_point();
    let full = ui.available_width();
    let origin = ui.cursor().min;
    let seat_w = full / advisors.len().max(1) as f32;
    let seat_x = |i: usize| origin.x + seat_w * (i as f32 + 0.5);
    // The wall goes behind everything, but its height is only known at the end.
    let backdrop = ui.painter().add(Shape::Noop);

    // Speakers in seat order, so bubbles never cross each other's tails.
    let mut spoken: Vec<(f32, &Line)> = lines
        .iter()
        .filter_map(|l| {
            let i = advisors.iter().position(|a| a.id == l.advisor)?;
            Some((seat_x(i), l))
        })
        .collect();
    spoken.sort_by(|a, b| a.0.total_cmp(&b.0));
    let xs = bubble_lefts(&spoken, origin.x + 8.0, full - 16.0);
    let bw = bubble_width(spoken.len(), full - 16.0);

    let y0 = origin.y + 10.0;
    let mut bubbles = Vec::new();
    for ((_, line), &x) in spoken.iter().zip(&xs) {
        let max = Rect::from_min_size(pos2(x, y0), vec2(bw, f32::INFINITY));
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(max)
                .layout(egui::Layout::top_down(egui::Align::Min)),
        );
        let rect = egui::Frame::new()
            .fill(BUBBLE)
            .stroke(Stroke::new(2.0, line.color))
            .inner_margin(egui::Margin::symmetric(PAD, 8))
            .show(&mut child, |ui| {
                ui.set_width(bw - 2.0 * f32::from(PAD) - 4.0);
                ui.label(RichText::new(&line.header).color(line.color).strong());
                ui.label(RichText::new(&line.text).size(15.0).italics());
            })
            .response
            .rect;
        bubbles.push(rect);
    }
    let heads_top = bubbles.iter().map(|r| r.bottom()).fold(y0, f32::max) + TAIL;

    // Seats: chair back, minister, then the table in front of their chest.
    let scale = assets::whole_scale(NATIVE as f32, HEAD_MAX.min(seat_w - 12.0), ppp);
    let head = NATIVE as f32 * scale / ppp;
    let table_top = heads_top + head * 0.8;
    let table_front = table_top + 8.0;
    let bottom = table_front + 26.0;
    let p = ui.painter().clone();
    for (i, a) in advisors.iter().enumerate() {
        let x = seat_x(i);
        let face = Rect::from_min_size(
            assets::snap(pos2(x - head / 2.0, heads_top), ppp),
            vec2(head, head),
        );
        let chair = Rect::from_min_max(
            pos2(face.left() - head * 0.12, face.top() - head * 0.14),
            pos2(face.right() + head * 0.12, table_top),
        );
        p.rect_filled(chair, 3.0, PALETTE.leather);
        p.rect_stroke(
            chair,
            3.0,
            Stroke::new(2.0, PALETTE.outline),
            egui::StrokeKind::Inside,
        );
        let speaking = spoken.iter().any(|(_, l)| l.advisor == a.id);
        if !game.state.resigned.contains(&a.id) {
            let tint = if speaking || spoken.is_empty() {
                Color32::WHITE
            } else {
                Color32::from_gray(150)
            };
            portraits.paint(ui, face, &a.id, &a.name, tint);
            ui.interact(face, ui.scope_id().with(("seat", i)), egui::Sense::hover())
                .on_hover_text(format!("{} · {}", a.name, a.role));
        }
    }
    // The table: a lit top edge over a darker front.
    let table = |y0: f32, y1: f32| {
        Rect::from_min_max(pos2(origin.x + 4.0, y0), pos2(origin.x + full - 4.0, y1))
    };
    p.rect_filled(table(table_top, table_front), 0.0, PALETTE.wood);
    p.rect_filled(table(table_front, bottom - 4.0), 0.0, PALETTE.wood_dark);
    p.rect_stroke(
        table(table_top, bottom - 4.0),
        0.0,
        Stroke::new(2.0, PALETTE.outline),
        egui::StrokeKind::Inside,
    );

    // Name cards along the table's edge, in the speaker's colour.
    for (i, a) in advisors.iter().enumerate() {
        let x = seat_x(i);
        let surname = a.name.split_whitespace().last().unwrap_or(&a.name);
        let color = spoken
            .iter()
            .find(|(_, l)| l.advisor == a.id)
            .map_or(MUTED, |(_, l)| l.color);
        p.text(
            pos2(x, table_front + 13.0),
            egui::Align2::CENTER_CENTER,
            surname,
            egui::FontId::proportional(12.0),
            color,
        );
    }

    // Tails from each bubble down to its speaker's head, drawn over the
    // bubble's border so the two read as one shape.
    for ((x, line), bubble) in spoken.iter().zip(&bubbles) {
        let stroke = Stroke::new(2.0, line.color);
        let base = x.clamp(bubble.left() + 14.0, bubble.right() - 14.0);
        let (left, right) = (
            pos2(base - 7.0, bubble.bottom()),
            pos2(base + 7.0, bubble.bottom()),
        );
        let tip = pos2(*x, heads_top - 4.0);
        p.add(Shape::convex_polygon(
            vec![
                pos2(base - 6.0, bubble.bottom() - 2.0),
                pos2(base + 6.0, bubble.bottom() - 2.0),
                right,
                tip,
                left,
            ],
            BUBBLE,
            Stroke::NONE,
        ));
        p.line_segment([left, tip], stroke);
        p.line_segment([right, tip], stroke);
    }

    // The panelled wall behind it all.
    let room = Rect::from_min_max(origin, pos2(origin.x + full, bottom));
    let mut wall = vec![Shape::rect_filled(room, 6.0, PALETTE.wall)];
    let wainscot = Rect::from_min_max(pos2(room.left(), heads_top + head * 0.35), room.max);
    wall.push(Shape::rect_filled(wainscot, 0.0, PALETTE.wall_dark));
    wall.push(Shape::line_segment(
        [
            pos2(room.left(), wainscot.top()),
            pos2(room.right(), wainscot.top()),
        ],
        Stroke::new(2.0, PALETTE.gold.gamma_multiply(0.35)),
    ));
    for i in 1..advisors.len() {
        let x = origin.x + seat_w * i as f32;
        wall.push(Shape::line_segment(
            [pos2(x, wainscot.top() + 6.0), pos2(x, table_top)],
            Stroke::new(1.0, PALETTE.outline),
        ));
    }
    ui.painter().set(backdrop, Shape::Vec(wall));
    ui.allocate_rect(room, egui::Sense::hover());
}

fn bubble_width(count: usize, width: f32) -> f32 {
    if count == 0 {
        return 0.0;
    }
    ((width - GAP * (count as f32 - 1.0)) / count as f32).min(BUBBLE_MAX)
}

/// Left edges for bubbles centred over their speakers (`spoken` sorted by
/// x), nudged apart so they never overlap and never leave `[left, left+width]`.
fn bubble_lefts(spoken: &[(f32, &Line)], left: f32, width: f32) -> Vec<f32> {
    let bw = bubble_width(spoken.len(), width);
    let mut xs: Vec<f32> = spoken.iter().map(|(x, _)| x - bw / 2.0).collect();
    let mut floor = left;
    for x in &mut xs {
        *x = x.max(floor);
        floor = *x + bw + GAP;
    }
    let mut ceil = left + width - bw;
    for x in xs.iter_mut().rev() {
        *x = x.min(ceil);
        ceil = *x - bw - GAP;
    }
    xs
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(id: &str) -> Line<'_> {
        Line {
            advisor: id,
            header: String::new(),
            text: String::new(),
            color: Color32::WHITE,
        }
    }

    #[test]
    fn bubbles_stay_apart_and_inside_the_room() {
        let (a, b, c) = (line("a"), line("b"), line("c"));
        // Three speakers crowded at one end of an 800-wide room.
        let spoken = [(700.0, &a), (760.0, &b), (790.0, &c)];
        let xs = bubble_lefts(&spoken, 0.0, 800.0);
        let bw = bubble_width(3, 800.0);
        for w in xs.windows(2) {
            assert!(w[1] - w[0] >= bw + GAP - 0.01, "{xs:?} overlap");
        }
        assert!(
            xs[0] >= 0.0 && xs[2] + bw <= 800.01,
            "{xs:?} leave the room"
        );
    }

    #[test]
    fn a_lone_bubble_sits_over_its_speaker() {
        let a = line("a");
        let xs = bubble_lefts(&[(400.0, &a)], 0.0, 1000.0);
        assert_eq!(xs[0] + BUBBLE_MAX / 2.0, 400.0);
    }
}
