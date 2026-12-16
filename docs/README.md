# Dokumentasi nyawit-editor-components

Library komponen UI + editor kode Rust clean-room Nyawit Dev, tema Hutan,
lisensi GPL-3.0-or-later.

![Katalog 49 komponen](previews/katalog.svg)

## Mulai

- [Memulai](memulai.md) — instalasi, contoh pertama, menjalankan demo
- [Arsitektur](arsitektur.md) — crate, aliran state/action/adapter
- [Kustomisasi](kustomisasi.md) — tema Hutan Malam/Siang, token, ukuran,
  nada, keymap, action
- [Editor kode](editor.md) — `EditorState`, highlight, gutter/minimap,
  completion, find/replace
- [Plan](PLAN.md) dan [Provenance](PROVENANCE.md) — roadmap dan catatan
  clean-room/lisensi

## Katalog komponen (49)

| Kelompok | Komponen |
| --- | --- |
| [Dasar](components/dasar.md) | Label, Icon, Divider, Avatar, Chip |
| [Kontrol](components/kontrol.md) | Button, IconButton, Toggle, Switch, Checkbox, Tooltip |
| [Navigasi](components/navigasi.md) | Tab, TabBar, List, TreeView, Scrollbar, Breadcrumb, Pagination, SegmentedControl |
| [Overlay](components/overlay.md) | Dropdown, ContextMenu, Popover, Modal, Notification, Banner, Callout |
| [Data & masukan](components/data-input.md) | DataTable, TextField, ProgressBar, Spinner, Slider, RadioGroup, Accordion, Splitter, Thumbnail, MarkdownPreview |
| [Kolaborasi & agen](components/kolaborasi-agen.md) | Facepile, ParticipantAvatar, AgentPanel, KeybindingDisplay |
| [Diagnostik & Git](components/diagnostik-git.md) | DiagnosticIndicator, GitStatusIndicator |
| [Editor](components/editor.md) | Gutter, Minimap, InlineDiagnostics, CompletionPopup, HoverPopup, FindReplaceBar, CodeEditor |

Setiap halaman komponen berisi preview SVG, deskripsi, contoh Rust yang
diverifikasi compiler (`examples/demo/src/bin/docs_examples.rs`, jalankan
`cargo run -p nyawit-editor-demo --bin docs_examples`), dan catatan
kustomisasi.

> Status jujur: model komponen framework-agnostic, plus render GPUI native
> sungguhan di crate `nyawit-editor-gpui` — jalankan
> `cargo run -p nyawit-showcase` untuk jendela katalog 49 komponen + editor.
> Preview di dokumentasi tetap mockup SVG bertema Hutan, bukan tangkapan layar.
