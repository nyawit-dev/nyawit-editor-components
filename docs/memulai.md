# Memulai

## Prasyarat

- **Rust 1.90+** (Edition 2021).
- Crate inti teks/tema/highlight tidak membutuhkan dependensi sistem grafis; `nyawit-components` dan `nyawit-editor` bergantung pada `iced 0.14`.
- Fitur `tree-sitter` bersifat opsional di crate `nyawit-editor` / `nyawit-editor-highlight`.
- Showcase iced (`nyawit-showcase`) memakai `iced 0.14` beserta library grafis platform (di Linux membutuhkan paket dev Wayland/X11/xkbcommon/fontconfig seperti di CI).

## Instalasi di Proyek Anda

Pasang langsung dari **crates.io**:

```sh
cargo add nyawit-components nyawit-editor
```

Atau tulis di `Cargo.toml`:

```toml
[dependencies]
nyawit-components = "0.3" # versi workspace saat ini 0.4.0, belum diterbitkan
nyawit-editor = "0.3"

# Opsional: aktifkan parser tree-sitter (Rust + JSON; `tree-sitter-all` untuk semua grammar)
# nyawit-editor = { version = "0.3", features = ["tree-sitter"] }
```

## Contoh Pertama

```rust
use nyawit_components::{Button, ButtonVariant, Size, Tone};
use nyawit_editor::{Action, EditorState, Language, Theme};

fn main() {
    let simpan = Button {
        label: "Simpan".into(),
        variant: ButtonVariant::Filled,
        leading_icon: None,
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

Semua komponen di `nyawit-components` berbentuk struct data + metode state. Setiap komponen menggambar dirinya sendiri: panggil `komponen.view(&theme)` untuk mendapat `iced::Element<'_, ComponentEvent>`, lalu petakan event-nya ke pesan aplikasi Anda. Lanjut baca [arsitektur](arsitektur.md).

## Menjalankan Proyek Sampel

```sh
# 1. Showcase iced native: 76 komponen interaktif + CodeEditor + tombol </> contoh kode
cargo run -p nyawit-showcase

# 2. Cetak contoh kode komponen tertentu langsung dari showcase CLI
cargo run -p nyawit-showcase -- --list
cargo run -p nyawit-showcase -- --contoh CodeEditor

# 3. Demo editor terminal ANSI truecolor
cargo run -p nyawit-editor-demo
cargo run -p nyawit-editor-demo -- --smoke

# 4. Jalankan seluruh 76 contoh dokumentasi (diverifikasi compiler)
cargo run -p nyawit-editor-demo --bin docs_examples
```
