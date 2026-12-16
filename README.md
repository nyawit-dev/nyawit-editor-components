# nyawit-editor-components

Kumpulan **67 komponen UI** framework-agnostic dan **editor kode Rust clean-room** bertema **Hutan** (**Hutan Malam** & **Hutan Siang**), lengkap dengan renderer native **GPUI (`nyawit-editor-gpui`)** dan aplikasi sampel interaktif (**`nyawit-showcase`** & **`nyawit-editor-demo`**).

![Katalog 67 Komponen Nyawit](docs/previews/katalog.png)

## Fitur Utama

- **67 Komponen Katalog (`nyawit-components`)**: Dasar, Kontrol, Navigasi, Overlay & Pemberitahuan, Data & Input, Kolaborasi & Agen, Diagnostik & Git, serta Komponen Editor Lanjutan.
- **Mesin Editor (`nyawit-editor` + `nyawit-editor-core`)**: Buffer *Rope*, indeks baris UTF-8, multi-kursor sungguhan, transaksi undo/redo, cari/ganti regex, folding, bracket matching, klien LSP dasar, `Keymap`, dan registry bahasa (Rust, JSON, Kotlin, TypeScript, JavaScript, Python, Markdown, YAML, TOML + bahasa custom; grammar `tree-sitter` opsional per bahasa atau tokenizer fallback).
- **Tema Hutan (`nyawit-editor-theme`)**: Token warna UI + `SyntaxTheme` untuk **Hutan Malam** (gelap) dan **Hutan Siang** (terang) dengan rasio kontras terjaga, plus `Density` global (density + font scale ala Compose).
- **Kustomisasi Per-Komponen Dinamis (`nyawit-components::style`)**: seluruh 67 komponen bisa dioverride per-instance ala Material 3 — warna per keadaan, radius per sudut, padding, ukuran, font, elevasi, alpha — lewat `.styled()` builder, lengkap dengan scale visual (`Modifier.scale`: uniform/XY/pivot, layout tidak berubah) dan density/font scale per-komponen. Lihat [docs/kustomisasi.md](docs/kustomisasi.md).
- **Render Native GPUI (`nyawit-editor-gpui`)**: `ShowcaseView` menggambar seluruh 67 komponen + `CodeEditor` interaktif lengkap (seleksi mouse presisi, gulir minimap & scrollbar, lipat blok, popup pelengkapan, cari/ganti, serta tombol **`</>`** pada tiap komponen untuk melihat contoh kode Rust-nya langsung di editor).

## Struktur Workspace

| Crate / Paket | Peran |
| --- | --- |
| [`crates/nyawit-editor-core`](crates/nyawit-editor-core) | Struktur teks *Rope*, indeks baris, seleksi, transaksi undo/redo |
| [`crates/nyawit-editor-theme`](crates/nyawit-editor-theme) | `Color`, `TokenKind`, `Theme` Hutan Malam & Hutan Siang |
| [`crates/nyawit-editor-highlight`](crates/nyawit-editor-highlight) | Registry bahasa + highlighter 9 bahasa bawaan & custom (grammar `tree-sitter` opsional per bahasa + fallback tokenizer, injection Markdown) |
| [`crates/nyawit-editor`](crates/nyawit-editor) | Facade `EditorState`, `Action`, dan `Keymap` |
| [`crates/nyawit-components`](crates/nyawit-components) | Model state dan perilaku untuk 67 komponen antarmuka |
| [`crates/nyawit-editor-gpui`](crates/nyawit-editor-gpui) | Renderer GPUI native (`ShowcaseView`, `GpuiEditorAdapter`, `component_examples`) |
| [`examples/showcase`](examples/showcase) | Aplikasi sampel GPUI interaktif: 67 komponen + CodeEditor + tombol `</>` & `--contoh` |
| [`examples/demo`](examples/demo) | Demo editor terminal ANSI + biner verifikasi 67 contoh kode (`docs_examples`) |

## Menjalankan Aplikasi Sampel & Contoh Kode

```sh
# 1. Jalankan aplikasi showcase GPUI (klik komponen atau klik </> untuk lihat contoh kode Rust)
cargo run -p nyawit-showcase

# 2. Cetak contoh kode komponen lewat CLI showcase
cargo run -p nyawit-showcase -- --list
cargo run -p nyawit-showcase -- --contoh Button

# 3. Jalankan demo terminal ANSI & pemeriksaan 67 contoh kode terverifikasi compiler
cargo run -p nyawit-editor-demo
cargo run -p nyawit-editor-demo --bin docs_examples
```

## Instalasi dari crates.io

```sh
cargo add nyawit-components nyawit-editor
```

Atau tambahkan ke `Cargo.toml`:

```toml
[dependencies]
nyawit-components = "0.2"
nyawit-editor = "0.2"
```

## Dokumentasi

- [Pusat Dokumentasi & Indeks Katalog](docs/README.md)
- [Panduan Memulai](docs/memulai.md)
- [Arsitektur Clean-Room](docs/arsitektur.md)
- [Kustomisasi Tema, Ukuran, & Keymap](docs/kustomisasi.md)
- [Arsitektur & Rendering Editor Kode](docs/editor.md)
- [Asal-Usul & Lisensi (`GPL-3.0-or-later`)](docs/PROVENANCE.md)

## Lisensi & Provenance

Repo ini berlisensi **GPL-3.0-or-later** atas pilihan pemilik Nyawit Dev. Seluruh komponen, mesin editor, dan renderer GPUI dibangun **clean-room** oleh Nyawit Dev tanpa menyalin kode proyek GPL pihak lain; lihat [docs/PROVENANCE.md](docs/PROVENANCE.md).

> Catatan: gambar pratinjau katalog lama di `docs/previews/*.png` adalah tangkapan layar asli jendela `nyawit-showcase` GPUI; 18 pratinjau kelompok Material Design 3 adalah mockup bertema Hutan yang digambar sendiri (lingkungan build headless).
