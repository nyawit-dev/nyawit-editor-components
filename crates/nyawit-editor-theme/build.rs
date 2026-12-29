//! Menyematkan byte font terbundel dari `assets/fonts/` bila berkasnya
//! ada. Bila berkas belum ditaruh (unduhan resmi belum dilakukan),
//! konstanta byte-nya kosong dan crate tetap ter-build: pendaftaran
//! font melewati byte kosong dan tema jatuh ke font sistem. Lihat
//! `assets/fonts/README.md` untuk daftar berkas dan URL resminya.

use std::fmt::Write as _;
use std::path::PathBuf;

/// (nama konstanta byte, nama berkas aset)
const FONT_FILES: [(&str, &str); 8] = [
    ("INTER_REGULAR_BYTES", "Inter-Regular.ttf"),
    ("INTER_MEDIUM_BYTES", "Inter-Medium.ttf"),
    ("INTER_SEMIBOLD_BYTES", "Inter-SemiBold.ttf"),
    ("INTER_BOLD_BYTES", "Inter-Bold.ttf"),
    ("INTER_ITALIC_BYTES", "Inter-Italic.ttf"),
    ("JETBRAINS_MONO_REGULAR_BYTES", "JetBrainsMono-Regular.ttf"),
    ("JETBRAINS_MONO_BOLD_BYTES", "JetBrainsMono-Bold.ttf"),
    ("JETBRAINS_MONO_ITALIC_BYTES", "JetBrainsMono-Italic.ttf"),
];

fn main() {
    let manifest_dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let fonts_dir = manifest_dir.join("assets").join("fonts");
    let out_dir = PathBuf::from(std::env::var("OUT_DIR").unwrap());

    let mut generated =
        String::from("// Dibangkitkan build.rs nyawit-editor-theme; jangan diedit.\n");
    for (constant, file_name) in FONT_FILES {
        let path = fonts_dir.join(file_name);
        // Berkas yang belum ada pun dipantau, agar menaruhnya memicu
        // build ulang tanpa menyentuh kode.
        println!("cargo:rerun-if-changed={}", path.display());
        if path.is_file() {
            let _ = writeln!(
                generated,
                "pub const {constant}: &[u8] = include_bytes!({path:?});"
            );
        } else {
            println!(
                "cargo:warning=font terbundel {file_name} belum ada di assets/fonts/; \
                 tema jatuh ke font sistem (lihat assets/fonts/README.md)"
            );
            let _ = writeln!(generated, "pub const {constant}: &[u8] = &[];");
        }
    }

    std::fs::write(out_dir.join("bundled_font_bytes.rs"), generated)
        .expect("menulis bundled_font_bytes.rs");
}
