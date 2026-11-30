//! Embeds the game's pixel art into the binary, so a release build draws
//! correctly even if the shipped `content/` folder is missing a file.
//!
//! Two roots are scanned, both keyed by their path relative to the root
//! (e.g. `portraits/finance.png`):
//! - `crates/game/assets/`: art that belongs to the front-end itself.
//! - `content/portraits/`: moddable minister portraits (keyed `portraits/…`).
//!
//! The list is sorted so the generated file is identical on every machine.

use std::path::{Path, PathBuf};

fn pngs(root: &Path, dir: &Path, out: &mut Vec<(String, PathBuf)>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            pngs(root, &path, out);
        } else if path.extension().is_some_and(|e| e == "png") {
            let key = path
                .strip_prefix(root)
                .unwrap()
                .components()
                .map(|c| c.as_os_str().to_string_lossy().into_owned())
                .collect::<Vec<_>>()
                .join("/");
            out.push((key, path.canonicalize().unwrap()));
        }
    }
}

fn main() {
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let assets = manifest.join("assets");
    let content = manifest.join("../../content");
    let portraits = content.join("portraits");
    println!("cargo:rerun-if-changed={}", assets.display());
    println!("cargo:rerun-if-changed={}", portraits.display());

    let mut files = Vec::new();
    pngs(&assets, &assets, &mut files);
    pngs(&content, &portraits, &mut files);
    files.sort();
    files.dedup_by(|a, b| a.0 == b.0);

    let mut src = String::from("pub(crate) static EMBEDDED: &[(&str, &[u8])] = &[\n");
    for (key, path) in &files {
        src.push_str(&format!("    ({key:?}, include_bytes!({:?})),\n", path));
    }
    src.push_str("];\n");
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("embedded_assets.rs");
    std::fs::write(out, src).unwrap();
}
