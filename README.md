# nyawit-editor-components

Library komponen UI + editor kode Rust **clean-room** Nyawit Dev: katalog
**49 komponen** dan editor kode (rope, selection, undo/redo, highlight
tree-sitter, tema Hutan), dibangun sendiri dengan pola editor modern.
Repo ini hanya berisi komponen library, bukan aplikasi; satu-satunya program
adalah demo terminal terpisah di `examples/demo/`.

![Katalog 49 komponen](docs/previews/katalog.svg)

Dokumentasi lengkap: **[docs/](docs/README.md)** — preview, cara memakai,
dan cara kustomisasi semua komponen.

## Instalasi

Belum diterbitkan ke crates.io; pakai dependensi Git (Rust 1.90+):

```toml
[dependencies]
nyawit-components = { git = "https://github.com/nyawit-dev/nyawit-editor-components" }
nyawit-editor = { git = "https://github.com/nyawit-dev/nyawit-editor-components" }
```

## Contoh cepat

```rust
use nyawit_components::{Button, Tone};
use nyawit_editor::{Action, EditorState, Language, Theme};

let mut button = Button::new("Simpan");
button.tone = Tone::Accent;

let mut editor = EditorState::with_text("fn main() {}\n", Language::Rust);
editor.set_theme(Theme::hutan_malam());
editor.apply(Action::SelectAll);
assert!(!editor.highlights().is_empty());
```

## Katalog komponen

| Kelompok | Isi |
| --- | --- |
| [Dasar](docs/components/dasar.md) | Label, Icon, Divider, Avatar, Chip |
| [Kontrol](docs/components/kontrol.md) | Button, IconButton, Toggle, Switch, Checkbox, Tooltip |
| [Navigasi](docs/components/navigasi.md) | Tab, TabBar, List, TreeView, Scrollbar, Breadcrumb, Pagination, SegmentedControl |
| [Overlay](docs/components/overlay.md) | Dropdown, ContextMenu, Popover, Modal, Notification, Banner, Callout |
| [Data & masukan](docs/components/data-input.md) | DataTable, TextField, ProgressBar, Spinner, Slider, RadioGroup, Accordion, Splitter, Thumbnail, MarkdownPreview |
| [Kolaborasi & agen](docs/components/kolaborasi-agen.md) | Facepile, ParticipantAvatar, AgentPanel, KeybindingDisplay |
| [Diagnostik & Git](docs/components/diagnostik-git.md) | DiagnosticIndicator, GitStatusIndicator |
| [Editor](docs/components/editor.md) | Gutter, Minimap, InlineDiagnostics, CompletionPopup, HoverPopup, FindReplaceBar, CodeEditor |

Setiap komponen punya preview SVG, contoh Rust terverifikasi compiler, dan
catatan kustomisasi di halaman kelompoknya. Panduan:
[memulai](docs/memulai.md) · [arsitektur](docs/arsitektur.md) ·
[kustomisasi tema/keymap](docs/kustomisasi.md) · [editor](docs/editor.md).

## Crate

| Crate | Isi |
| --- | --- |
| `nyawit-editor-core` | Rope, indeks baris, selection, transaksi, undo/redo |
| `nyawit-editor-theme` | Token tema Hutan Malam (gelap) & Hutan Siang (terang) |
| `nyawit-editor-highlight` | Highlight Rust/JSON, tree-sitter opsional + fallback |
| `nyawit-editor` | Facade `EditorState`, `Action`, `Keymap` |
| `nyawit-components` | Katalog 49 komponen UI |
| `nyawit-editor-gpui` | Model element/perintah gambar; GPUI native belum dihubungkan |

## Demo & pengembangan

```sh
cargo run -p nyawit-editor-demo                  # demo terminal
cargo run -p nyawit-editor-demo -- --smoke       # pemeriksaan headless
cargo run -p nyawit-editor-demo --bin docs_examples
cargo fmt --all && cargo clippy --all-targets -- -D warnings && cargo test
```

Status jujur: komponen adalah model state/perilaku framework-agnostic +
model perintah gambar; jendela GPUI native belum dihubungkan dan preview
dokumentasi adalah mockup SVG bertema Hutan, bukan tangkapan layar.

## Lisensi

GPL-3.0-or-later atas pilihan pemilik Nyawit Dev (copyright Nyawit Dev),
dibangun clean-room tanpa menyalin kode Zed atau proyek GPL lain. Lihat
[LICENSE](LICENSE) dan [docs/PROVENANCE.md](docs/PROVENANCE.md).
