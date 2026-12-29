# Dokumentasi nyawit-editor-components

Pusat dokumentasi resmi **76 komponen UI** dan **editor kode Rust** bertema **Hutan**. Seluruh contoh kode Rust pada dokumentasi diverifikasi oleh compiler melalui [docs_examples.rs](../examples/demo/src/bin/docs_examples.rs), dan tersedia langsung di aplikasi sampel `nyawit-showcase` lewat tombol **`</>`** pada tiap kartu komponen.

![Katalog 76 Komponen Nyawit](previews/katalog.png)

## Panduan Utama

| Dokumen | Topik |
| --- | --- |
| [Memulai](memulai.md) | Instalasi dependensi, contoh pertama, dan cara menjalankan sampel iced/CLI |
| [Arsitektur](arsitektur.md) | Aliran data entity/action/tema, susunan crate, dan widget iced |
| [Kustomisasi](kustomisasi.md) | Token tema Hutan Malam/Siang, membuat tema sendiri, `Size`, `Tone`, `Keymap` |
| [Editor Kode](editor.md) | Cara kerja `EditorState`, rendering buffer, selection, gutter, dan minimap |
| [Provenance](PROVENANCE.md) | Status clean-room dan lisensi `GPL-3.0-or-later` |

## Katalog 76 Komponen

| Kelompok | Daftar Komponen | Dokumentasi |
| --- | --- | --- |
| **Dasar** (5) | `Label`, `Icon`, `Divider`, `Avatar`, `Chip` | [dasar.md](components/dasar.md) |
| **Kontrol** (6) | `Button`, `IconButton`, `Toggle`, `Switch`, `Checkbox`, `Tooltip` | [kontrol.md](components/kontrol.md) |
| **Navigasi** (8) | `Tab`, `TabBar`, `List`, `TreeView`, `Scrollbar`, `Breadcrumb`, `Pagination`, `SegmentedControl` | [navigasi.md](components/navigasi.md) |
| **Overlay & Pemberitahuan** (7) | `Dropdown`, `ContextMenu`, `Popover`, `Modal`, `Notification`, `Banner`, `Callout` | [overlay.md](components/overlay.md) |
| **Data & Input** (10) | `DataTable`, `TextField`, `ProgressBar`, `Spinner`, `Slider`, `RadioGroup`, `Accordion`, `Splitter`, `Thumbnail`, `MarkdownPreview` | [data-input.md](components/data-input.md) |
| **Kolaborasi & Agen** (4) | `Facepile`, `ParticipantAvatar`, `AgentPanel`, `KeybindingDisplay` | [kolaborasi-agen.md](components/kolaborasi-agen.md) |
| **Diagnostik & Git** (3) | `DiagnosticIndicator`, `GitStatusIndicator`, `GitLogGraph` | [diagnostik-git.md](components/diagnostik-git.md) |
| **Material Design 3** (18) | `Badge`, `Fab`, `ExtendedFab`, `Card`, `NavigationBar`, `NavigationRail`, `NavigationDrawer`, `TopAppBar`, `BottomAppBar`, `SearchBar`, `SearchView`, `Dialog`, `BottomSheet`, `Snackbar`, `DatePicker`, `TimePicker`, `Carousel`, `ProgressIndicator` | [material3.md](components/material3.md) |
| **Editor & CodeEditor** (7) | `Gutter`, `Minimap`, `InlineDiagnostics`, `CompletionPopup`, `HoverPopup`, `FindReplaceBar`, `CodeEditor` | [editor.md](components/editor.md) |
| **Tambahan** (8) | `Select`, `NumberInput`, `ColorPicker`, `RangeSlider`, `SplitButton`, `ButtonGroup`, `FabMenu`, `SideSheet` | [tambahan.md](components/tambahan.md) |

## Melihat Contoh Kode di Sampel Proyek

- **Lewat GUI (`nyawit-showcase`)**: jalankan `cargo run -p nyawit-showcase`, lalu klik tombol **`</>`** pada kartu komponen mana pun untuk memuat contoh Rust-nya di tab `contoh.rs` pada panel `CodeEditor`.
- **Lewat Terminal Showcase**: jalankan `cargo run -p nyawit-showcase -- --contoh TabBar` (atau `--list` untuk daftar seluruh 76 komponen).
- **Verifikasi Seluruh Contoh**: jalankan `cargo run -p nyawit-editor-demo --bin docs_examples`.

> Catatan gambar pratinjau: gambar komponen lama di `docs/previews/*.png` berasal dari showcase sebelum migrasi iced, sedangkan pratinjau kelompok Material Design 3 merupakan mockup bertema Hutan (bukan tangkapan layar). Delapan komponen `extra` belum memiliki gambar statis. Untuk melihat tampilan iced asli seluruh 76 komponen secara langsung, jalankan `cargo run -p nyawit-showcase`.
