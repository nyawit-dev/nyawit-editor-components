# Memulai

## Syarat

Rust 1.90+ (edition 2021). Tidak ada dependensi sistem untuk crate inti;
highlight tree-sitter opsional di balik fitur `tree-sitter`.

## Instalasi

Belum diterbitkan ke crates.io. Pakai dependensi Git:

```toml
[dependencies]
nyawit-components = { git = "https://github.com/nyawit-dev/nyawit-editor-components" }
nyawit-editor = { git = "https://github.com/nyawit-dev/nyawit-editor-components" }
# highlight tree-sitter (opsional):
# nyawit-editor = { git = "https://github.com/nyawit-dev/nyawit-editor-components", features = ["tree-sitter"] }
```

Atau clone dan pakai path lokal selama pengembangan:

```sh
git clone https://github.com/nyawit-dev/nyawit-editor-components
cd nyawit-editor-components
cargo test
```

## Contoh pertama

```rust
use nyawit_components::{Button, Size, Tone};
use nyawit_editor::{Action, EditorState, Language, Theme};

let mut button = Button::new("Simpan");
button.tone = Tone::Accent;
button.size = Size::Large;
assert!(button.is_enabled());

let mut editor = EditorState::with_text("fn main() {}\n", Language::Rust);
editor.set_theme(Theme::hutan_malam());
editor.apply(Action::SelectAll);
assert!(!editor.highlights().is_empty());
```

Komponen hanya menyimpan state dan perilaku. Adapter Anda (GPUI, terminal,
web) membaca field publiknya, menggambar dengan token tema aktif, dan
menerjemahkan input native menjadi pemanggilan metode komponen / `Action`
editor. Lihat [arsitektur](arsitektur.md).

## Demo

```sh
cargo run -p nyawit-editor-demo                 # demo terminal interaktif
cargo run -p nyawit-editor-demo -- --theme light
cargo run -p nyawit-editor-demo -- --smoke      # pemeriksaan headless
cargo run -p nyawit-editor-demo --bin docs_examples  # 49 contoh dokumentasi
```

Demo terpisah dari library dan tidak diterbitkan.
