# Dokumentasi nyawit-editor-components

Pusat dokumentasi resmi **67 komponen UI** dan **editor kode Rust** bertema **Hutan**. Seluruh contoh kode Rust pada dokumentasi diverifikasi oleh compiler melalui [docs_examples.rs](../examples/demo/src/bin/docs_examples.rs), dan tersedia langsung di aplikasi sampel `nyawit-showcase` lewat tombol **`</>`** pada tiap kartu komponen.

![Katalog 67 Komponen Nyawit](previews/katalog.png)

## Panduan Utama

| Dokumen | Topik |
| --- | --- |
| [Memulai](memulai.md) | Instalasi dependensi, contoh pertama, dan cara menjalankan sampel GPUI/CLI |
| [Arsitektur](arsitektur.md) | Aliran data entity/action/tema, susunan crate, dan lapisan adapter |
| [Kustomisasi](kustomisasi.md) | Token tema Hutan Malam/Siang, membuat tema sendiri, `Size`, `Tone`, `Keymap` |
| [Editor Kode](editor.md) | Cara kerja `EditorState`, rendering buffer, selection, gutter, dan minimap |
| [Provenance](PROVENANCE.md) | Status clean-room dan lisensi `GPL-3.0-or-later` |

## Katalog 67 Komponen

| Kelompok | Daftar Komponen | Dokumentasi |
| --- | --- | --- |
| **Dasar** (5) | `Label`, `Icon`, `Divider`, `Avatar`, `Chip` | [dasar.md](components/dasar.md) |
| **Kontrol** (6) | `Button`, `IconButton`, `Toggle`, `Switch`, `Checkbox`, `Tooltip` | [kontrol.md](components/kontrol.md) |
| **Navigasi** (8) | `Tab`, `TabBar`, `List`, `TreeView`, `Scrollbar`, `Breadcrumb`, `Pagination`, `SegmentedControl` | [navigasi.md](components/navigasi.md) |
| **Overlay & Pemberitahuan** (7) | `Dropdown`, `ContextMenu`, `Popover`, `Modal`, `Notification`, `Banner`, `Callout` | [overlay.md](components/overlay.md) |
| **Data & Input** (10) | `DataTable`, `TextField`, `ProgressBar`, `Spinner`, `Slider`, `RadioGroup`, `Accordion`, `Splitter`, `Thumbnail`, `MarkdownPreview` | [data-input.md](components/data-input.md) |
| **Kolaborasi & Agen** (4) | `Facepile`, `ParticipantAvatar`, `AgentPanel`, `KeybindingDisplay` | [kolaborasi-agen.md](components/kolaborasi-agen.md) |
| **Diagnostik & Git** (2) | `DiagnosticIndicator`, `GitStatusIndicator` | [diagnostik-git.md](components/diagnostik-git.md) |
| **Material Design 3** (18) | `Badge`, `Fab`, `ExtendedFab`, `Card`, `NavigationBar`, `NavigationRail`, `NavigationDrawer`, `TopAppBar`, `BottomAppBar`, `SearchBar`, `SearchView`, `Dialog`, `BottomSheet`, `Snackbar`, `DatePicker`, `TimePicker`, `Carousel`, `ProgressIndicator` | [material3.md](components/material3.md) |
| **Editor & CodeEditor** (7) | `Gutter`, `Minimap`, `InlineDiagnostics`, `CompletionPopup`, `HoverPopup`, `FindReplaceBar`, `CodeEditor` | [editor.md](components/editor.md) |

## Melihat Contoh Kode di Sampel Proyek

- **Lewat GUI (`nyawit-showcase`)**: jalankan `cargo run -p nyawit-showcase`, lalu klik tombol **`</>`** pada kartu komponen mana pun untuk memuat contoh Rust-nya di tab `contoh.rs` pada panel `CodeEditor`.
- **Lewat Terminal Showcase**: jalankan `cargo run -p nyawit-showcase -- --contoh TabBar` (atau `--list` untuk daftar seluruh 67 komponen).
- **Verifikasi Seluruh Contoh**: jalankan `cargo run -p nyawit-editor-demo --bin docs_examples`.

> Seluruh gambar pada `docs/previews/*.png` merupakan tangkapan layar asli dari jendela `nyawit-showcase` GPUI.
