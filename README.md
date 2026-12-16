# nyawit-editor-components

Library komponen UI + editor kode Rust **clean-room** Nyawit Dev: katalog
**49 komponen** dan editor kode (rope, selection, undo/redo, highlight
tree-sitter, tema Hutan), dibangun sendiri dengan pola editor modern.
Repo ini berisi komponen library, bukan aplikasi; program contohnya terpisah:
demo terminal di `examples/demo/` dan **showcase jendela native GPUI** di
`examples/showcase/` yang menggambar seluruh katalog + editor kode.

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
| `nyawit-editor-gpui` | Render GPUI native (gpui 0.3) katalog 49 komponen + editor; di luar default-members |

## Demo & pengembangan

```sh
cargo run -p nyawit-showcase                     # jendela native GPUI: 49 komponen + editor
cargo run -p nyawit-editor-demo --bin nyawit-editor-demo  # demo terminal
cargo run -p nyawit-editor-demo --bin nyawit-editor-demo -- --smoke  # headless
cargo run -p nyawit-editor-demo --bin docs_examples
cargo fmt --all && cargo clippy --all-targets -- -D warnings && cargo test
```

Status jujur: model komponen tetap framework-agnostic, dan kini ada render
GPUI native sungguhan (`nyawit-editor-gpui` + showcase): bentuk komponen
digambar element GPUI bertema Hutan, interaktif (klik/ketik), editor dengan
gutter, highlight, kursor, dan minimap. Preview di dokumentasi tetap mockup
SVG bertema Hutan, bukan tangkapan layar. Showcase butuh pustaka sistem
grafis (Linux: libwayland/libxkbcommon-x11/libvulkan/fontconfig, sama seperti
CI) dan sengaja di luar `default-members` agar build inti tetap ringan.

## Lisensi

GPL-3.0-or-later atas pilihan pemilik Nyawit Dev (copyright Nyawit Dev),
dibangun clean-room tanpa menyalin kode Zed atau proyek GPL lain. Lihat
[LICENSE](LICENSE) dan [docs/PROVENANCE.md](docs/PROVENANCE.md).
