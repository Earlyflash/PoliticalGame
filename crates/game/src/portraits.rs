//! Minister portraits: small pixel-art PNGs, drawn crisply at whole-number
//! scales, with a generated stand-in when an advisor has no art yet.
//!
//! Portraits are found by convention, `content/portraits/<advisor id>.png`,
//! so adding or replacing art needs no code or schema change. This is
//! presentation only: nothing here touches the simulation.

use eframe::egui::{self, Color32, Rect, Sense, TextureHandle, TextureOptions, Vec2};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Native size of a portrait in pixels. Art is drawn at this size and
/// scaled up by whole numbers.
pub const NATIVE: u32 = 32;

pub struct Portraits {
    dir: Option<PathBuf>,
    /// `None` = looked for it and there is no usable file.
    cache: BTreeMap<String, Option<TextureHandle>>,
}

impl Portraits {
    pub fn new(content_dir: Option<&Path>) -> Self {
        Self {
            dir: content_dir.map(|d| d.join("portraits")),
            cache: BTreeMap::new(),
        }
    }

    fn texture(&mut self, ctx: &egui::Context, id: &str) -> Option<TextureHandle> {
        let dir = self.dir.as_ref();
        self.cache
            .entry(id.to_string())
            .or_insert_with(|| {
                let path = dir?.join(format!("{id}.png"));
                if !path.is_file() {
                    return None;
                }
                match load_png(&path) {
                    Ok(img) => Some(ctx.load_texture(
                        format!("portrait-{id}"),
                        img,
                        TextureOptions::NEAREST,
                    )),
                    Err(e) => {
                        eprintln!("portrait {}: {e}", path.display());
                        None
                    }
                }
            })
            .clone()
    }

    /// Draws `id`'s portrait at the largest whole-number scale that fits in
    /// `max_points`, so pixels stay square and sharp. `faded` greys it out
    /// (e.g. after a resignation).
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        id: &str,
        name: &str,
        max_points: f32,
        faded: bool,
    ) -> egui::Response {
        let ppp = ui.ctx().pixels_per_point();
        let scale = ((max_points * ppp) / NATIVE as f32).floor().max(1.0);
        let side = NATIVE as f32 * scale / ppp;
        let (rect, resp) = ui.allocate_exact_size(Vec2::splat(side), Sense::hover());
        // Snap to the physical pixel grid so each art pixel covers exactly
        // `scale` screen pixels.
        let rect = Rect::from_min_size(
            egui::pos2(
                (rect.min.x * ppp).round() / ppp,
                (rect.min.y * ppp).round() / ppp,
            ),
            rect.size(),
        );
        let tint = if faded {
            Color32::from_gray(90)
        } else {
            Color32::WHITE
        };
        match self.texture(ui.ctx(), id) {
            Some(tex) => {
                let uv = Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
                ui.painter().image(tex.id(), rect, uv, tint);
            }
            None => placeholder(ui, rect, id, name, faded),
        }
        resp.on_hover_text(name)
    }
}

/// A coloured tile with initials, for advisors who have no art yet.
fn placeholder(ui: &egui::Ui, rect: Rect, id: &str, name: &str, faded: bool) {
    // FNV-1a: stable across runs and platforms, unlike the std hasher.
    let h = id.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
        (h ^ b as u64).wrapping_mul(0x0100_0000_01b3)
    });
    let hue = (h % 360) as f32 / 360.0;
    let mut fill: Color32 = egui::ecolor::Hsva::new(hue, 0.45, 0.55, 1.0).into();
    if faded {
        fill = fill.gamma_multiply(0.4);
    }
    let p = ui.painter();
    p.rect_filled(rect, 0.0, fill);
    p.rect_stroke(
        rect,
        0.0,
        egui::Stroke::new(2.0, Color32::from_rgb(28, 22, 34)),
        egui::StrokeKind::Inside,
    );
    p.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        initials(name),
        egui::FontId::proportional(rect.height() * 0.38),
        Color32::from_gray(235),
    );
}

/// "Dr. Oskar Lind" → "OL"; titles ending in '.' are skipped.
pub fn initials(name: &str) -> String {
    let words: Vec<&str> = name
        .split_whitespace()
        .filter(|w| !w.ends_with('.'))
        .collect();
    match words.as_slice() {
        [] => "?".into(),
        [one] => one.chars().take(1).collect(),
        [first, .., last] => first.chars().take(1).chain(last.chars().take(1)).collect(),
    }
}

/// Decodes a PNG into an egui image (any 8-bit colour type).
pub fn load_png(path: &Path) -> Result<egui::ColorImage, Box<dyn std::error::Error>> {
    let file = std::io::BufReader::new(std::fs::File::open(path)?);
    let mut dec = png::Decoder::new(file);
    dec.set_transformations(
        png::Transformations::normalize_to_color8() | png::Transformations::ALPHA,
    );
    let mut reader = dec.read_info()?;
    let mut buf = vec![0; reader.output_buffer_size().ok_or("image too large")?];
    let info = reader.next_frame(&mut buf)?;
    let bytes = &buf[..info.buffer_size()];
    let size = [info.width as usize, info.height as usize];
    let rgba: Vec<u8> = match info.color_type {
        png::ColorType::Rgba => bytes.to_vec(),
        png::ColorType::GrayscaleAlpha => bytes
            .as_chunks::<2>()
            .0
            .iter()
            .flat_map(|&[l, a]| [l, l, l, a])
            .collect(),
        other => return Err(format!("unsupported colour type {other:?}").into()),
    };
    Ok(egui::ColorImage::from_rgba_unmultiplied(size, &rgba))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn content_dir() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content")
    }

    #[test]
    fn every_minister_has_a_portrait_at_native_size() {
        let dir = content_dir();
        let content = sim::Content::load_dir(&dir).expect("content loads");
        for a in &content.world.advisors {
            let path = dir.join("portraits").join(format!("{}.png", a.id));
            let img = load_png(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            assert_eq!(
                img.size,
                [NATIVE as usize, NATIVE as usize],
                "{} should be {NATIVE}x{NATIVE}",
                path.display()
            );
        }
    }

    #[test]
    fn portraits_folder_has_no_orphans() {
        let dir = content_dir();
        let content = sim::Content::load_dir(&dir).expect("content loads");
        for entry in std::fs::read_dir(dir.join("portraits")).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_some_and(|e| e == "png") {
                let stem = path.file_stem().unwrap().to_string_lossy();
                assert!(
                    content.advisor(&stem).is_some(),
                    "{} matches no advisor id",
                    path.display()
                );
            }
        }
    }

    #[test]
    fn initials_skip_titles() {
        assert_eq!(initials("Dr. Oskar Lind"), "OL");
        assert_eq!(initials("Ines Moravec"), "IM");
        assert_eq!(initials("Cher"), "C");
        assert_eq!(initials(""), "?");
    }
}
