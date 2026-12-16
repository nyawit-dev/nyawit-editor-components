# nyawit-editor-components

Komponen **library** editor kode untuk Nyawit Dev dalam Rust, berlisensi
**GPL-3.0-or-later**. Repo ini **hanya berisi komponen library, bukan
aplikasi**. Crate editor di `crates/` adalah implementasi orisinal Nyawit Dev;
komponen UI Zed disalin apa adanya ke `vendor/zed-ui/` (crate `ui` dari
zed-industries/zed, GPL-3.0-or-later) — lihat
[`docs/PROVENANCE.md`](docs/PROVENANCE.md) untuk asal-usul dan atribusi.

Satu-satunya program yang bisa dijalankan adalah demo terminal terpisah di
`examples/demo/`. Demo itu bukan bagian library, tidak diterbitkan, dan hanya
menunjukkan cara memakai komponennya.

## Crate

| Crate | Isi |
| --- | --- |
| `nyawit-editor-core` | Rope buffer buatan sendiri, indeks baris, selection (termasuk model multi-selection), transaksi edit, undo/redo. Tanpa dependensi. |
| `nyawit-editor-theme` | Token tema, `TokenKind`, tema gelap **Hutan Malam** dan tema terang **Hutan Siang**. Tanpa dependensi. |
| `nyawit-editor-highlight` | Highlight Rust dan JSON. Backend tree-sitter di balik fitur `tree-sitter`; tokenizer fallback buatan sendiri bila fitur mati. |
| `nyawit-editor` | Facade `EditorState` yang menggabungkan buffer, selection, undo, highlight, dan tema, plus `Action` dan `Keymap`. |
| `nyawit-editor-gpui` | Adapter GPUI fase-1 berupa stub terencana: model element, viewport, dan pemetaan tombol. Dependensi `gpui` belum dihubungkan dan crate ini bukan anggota default workspace. |

Dependensi eksternal langsung: `tree-sitter`, `tree-sitter-rust`, dan
`tree-sitter-json` (MIT). GPUI dari crates.io berlisensi Apache-2.0 bila
nanti dihubungkan. Komponen vendored di `vendor/zed-ui/` berlisensi
GPL-3.0-or-later dan saat ini **belum terhubung ke build workspace**
(dependensinya — gpui, theme, icons, dll. dari monorepo Zed — belum
disediakan); ia disertakan sebagai sumber komponen yang akan diintegrasikan
bertahap.

## Memakai library

```rust
use nyawit_editor::{Action, EditorState, Language, Theme};

let mut editor = EditorState::with_text("fn main() {}\n", Language::Rust);
editor.set_theme(Theme::hutan_malam());
editor.apply(Action::SelectAll);
let spans = editor.highlights().to_vec();
assert!(!spans.is_empty());
```

Adapter UI menerjemahkan input native menjadi `Action`, menerapkan action ke
`EditorState`, lalu menggambar ulang dari state: teks per baris dari buffer,
warna dari tema, rentang berwarna dari span highlight, dan kursor/selection
dari `editor.selection()`. Rincian arsitektur dan roadmap ada di
[`docs/PLAN.md`](docs/PLAN.md).

## Menjalankan demo

Demo terminal membuka contoh kode Rust, menggambar highlight ANSI truecolor,
kursor, selection, dan bisa ganti tema. Demo ini terpisah dari library:

```sh
cargo run -p nyawit-editor-demo
cargo run -p nyawit-editor-demo -- --theme light
cargo run -p nyawit-editor-demo -- --file examples/demo/sample/contoh.rs
cargo run -p nyawit-editor-demo -- --smoke
```

`--smoke` adalah pemeriksaan headless: membuka contoh, bergerak, memilih,
menyisipkan, undo, mengganti tema Hutan Malam ke Hutan Siang, mencetak frame
ANSI, lalu keluar dengan status sukses. Mode interaktif membutuhkan terminal;
tombolnya panah untuk bergerak, Shift+panah untuk memilih, Ctrl+A/Z/Y untuk
pilih semua/undo/redo, Ctrl+T ganti tema, dan Ctrl+Q keluar.

## Pengembangan

```sh
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test
cargo test -p nyawit-editor-gpui
cargo test -p nyawit-editor-highlight --features tree-sitter
cargo run -p nyawit-editor-demo -- --smoke
```

`cargo test` tanpa argumen menguji anggota default workspace, yaitu empat
crate library inti. Adapter GPUI dan demo sengaja di luar anggota default
supaya build komponen inti tetap ringan.

## Status fase-1

Selesai: rope, selection, transaksi undo/redo, indeks baris, tema dua varian,
highlight Rust/JSON (fallback dan tree-sitter), `EditorState`, action,
keymap, model element adapter GPUI, dan demo terminal.

Belum: element GPUI yang sesungguhnya, shaping teks, gulir halus, multi-kursor
aktif di facade, LSP, dan pencarian. Visual GPUI belum terverifikasi karena
belum ada jendela yang digambar; yang terverifikasi adalah build, tes, dan
demo terminal.

## Lisensi

GPL-3.0-or-later. Lihat [`LICENSE`](LICENSE) dan [`docs/PROVENANCE.md`](docs/PROVENANCE.md).
