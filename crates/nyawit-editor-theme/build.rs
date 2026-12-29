//! Menyematkan byte font terbundel dari `assets/fonts/` bila berkasnya
//! ada. Bila berkas belum ditaruh (unduhan resmi belum dilakukan),
//! konstanta byte-nya kosong dan crate tetap ter-build: pendaftaran
//! font melewati byte kosong dan tema jatuh ke font sistem. Lihat
//! `assets/fonts/README.md` untuk daftar berkas dan URL resminya.

use std::fmt::Write as _;
use std::io::Read as _;
use std::path::{Path, PathBuf};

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

/// Memeriksa ukuran > 0 dan magic header TTF/OTF (`\0\x01\0\0`, `OTTO`,
/// `true`, atau koleksi `ttcf`) sebelum berkas font disematkan.
fn validate_font_file(path: &Path) -> Result<(), String> {
    let metadata =
        std::fs::metadata(path).map_err(|err| format!("gagal membaca metadata: {err}"))?;
    if metadata.len() == 0 {
        return Err("ukuran berkas 0 byte".to_owned());
    }
    let mut file =
        std::fs::File::open(path).map_err(|err| format!("gagal membuka berkas: {err}"))?;
    let mut magic = [0u8; 4];
    file.read_exact(&mut magic)
        .map_err(|err| format!("gagal membaca header font (kurang dari 4 byte): {err}"))?;
    let valid = matches!(
        &magic,
        [0x00, 0x01, 0x00, 0x00] | b"OTTO" | b"true" | b"ttcf"
    );
    if !valid {
        return Err(format!(
            "magic header TTF/OTF tidak dikenali: {:02X} {:02X} {:02X} {:02X}",
            magic[0], magic[1], magic[2], magic[3]
        ));
    }
    Ok(())
}

fn main() {
    let manifest_dir = PathBuf::from(
        std::env::var("CARGO_MANIFEST_DIR")
            .expect("variabel lingkungan CARGO_MANIFEST_DIR harus diset oleh Cargo"),
    );
    let fonts_dir = manifest_dir.join("assets").join("fonts");
    let out_dir = PathBuf::from(
        std::env::var("OUT_DIR").expect("variabel lingkungan OUT_DIR harus diset oleh Cargo"),
    );

    let mut generated =
        String::from("// Dibangkitkan build.rs nyawit-editor-theme; jangan diedit.\n");
    for (constant, file_name) in FONT_FILES {
        let path = fonts_dir.join(file_name);
        // Berkas yang belum ada pun dipantau, agar menaruhnya memicu
        // build ulang tanpa menyentuh kode.
        println!("cargo:rerun-if-changed={}", path.display());
        if path.is_file() {
            match validate_font_file(&path) {
                Ok(()) => {
                    let _ = writeln!(
                        generated,
                        "pub const {constant}: &[u8] = include_bytes!({path:?});"
                    );
                }
                Err(reason) => {
                    println!(
                        "cargo:warning=font terbundel {file_name} di assets/fonts/ tidak valid ({reason}); \
                         berkas dilewati dan tema jatuh ke font sistem"
                    );
                    let _ = writeln!(generated, "pub const {constant}: &[u8] = &[];");
                }
            }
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
