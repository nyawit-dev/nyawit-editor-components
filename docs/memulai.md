# Memulai

## Prasyarat

- **Rust 1.90+** (Edition 2021).
- Crate inti (`nyawit-editor-core`, `nyawit-editor-theme`, `nyawit-editor-highlight`, `nyawit-editor`, `nyawit-components`) tidak membutuhkan dependensi sistem grafis apa pun.
- Fitur `tree-sitter` bersifat opsional di crate `nyawit-editor` / `nyawit-editor-highlight`.
- Showcase GPUI (`nyawit-editor-gpui` & `nyawit-showcase`) memakai `gpui 0.3` beserta library grafis platform (di Linux membutuhkan paket dev Wayland/X11/Vulkan/Fontconfig seperti di CI).

## Instalasi di Proyek Anda

Pasang langsung dari **crates.io**:

```sh
cargo add nyawit-components nyawit-editor
```

Atau tulis di `Cargo.toml`:

```toml
[dependencies]
nyawit-components = "0.2"
nyawit-editor = "0.2"

# Opsional: aktifkan parser tree-sitter (Rust + JSON; `tree-sitter-all` untuk semua grammar)
# nyawit-editor = { version = "0.2", features = ["tree-sitter"] }
```

## Contoh Pertama

```rust
use nyawit_components::{Button, Size, Tone};
use nyawit_editor::{Action, EditorState, Language, Theme};

fn main() {
    let simpan = Button {
        label: "Simpan".into(),
        tone: Tone::Accent,
        size: Size::Large,
        disabled: false,
        loading: false,
    };
    assert!(simpan.is_enabled());

    let mut editor = EditorState::with_text("fn main() {}\n", Language::Rust);
    editor.set_theme(Theme::hutan_malam());
    editor.apply(Action::SelectAll);
    assert!(!editor.highlights().is_empty());
}
```

Semua komponen di `nyawit-components` berbentuk struct data + metode state. Lapisan adapter Anda (baik **GPUI**, terminal, atau target UI lain) membaca field publiknya, mengambil warna dari `Theme`, lalu merender tampilan dari state terkini. Lanjut baca [arsitektur](arsitektur.md).

## Menjalankan Proyek Sampel

```sh
# 1. Showcase GPUI native: 67 komponen interaktif + CodeEditor + tombol </> contoh kode
cargo run -p nyawit-showcase

# 2. Cetak contoh kode komponen tertentu langsung dari showcase CLI
cargo run -p nyawit-showcase -- --list
cargo run -p nyawit-showcase -- --contoh CodeEditor

# 3. Demo editor terminal ANSI truecolor
cargo run -p nyawit-editor-demo
cargo run -p nyawit-editor-demo -- --smoke

# 4. Jalankan seluruh 67 contoh dokumentasi (diverifikasi compiler)
cargo run -p nyawit-editor-demo --bin docs_examples
```
