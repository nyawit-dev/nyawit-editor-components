# nyawit-editor-components

Kumpulan **76 komponen UI** iced native dan **editor kode Rust clean-room** bertema **Hutan** (**Hutan Malam** & **Hutan Siang**), tanpa adapter, lengkap dengan aplikasi sampel interaktif (**`nyawit-showcase`** & **`nyawit-editor-demo`**).

![Katalog 76 Komponen Nyawit](docs/previews/katalog.png)

## Fitur Utama

- **76 Komponen Katalog (`nyawit-components`)**: Dasar, Kontrol, Navigasi, Overlay & Pemberitahuan, Data & Input, Kolaborasi & Agen, Diagnostik & Git, Komponen Editor Lanjutan, plus 8 komponen baru di 0.4.0 (Select/DropDown, NumberInput, ColorPicker, RangeSlider, SplitButton, ButtonGroup, FabMenu, SideSheet). Seluruh katalog sudah direview: semantik aksesibilitas (`Semantics`/`Accessible`), navigasi keyboard (panah, Enter, Escape, Home/End, PageUp/PageDown, Tab), dan `Styled::view` penuh. List/Tree/DataTable mendukung virtualisasi jendela (`VirtualWindow`) untuk data besar.
- **Mesin Editor (`nyawit-editor` + `nyawit-editor-core`)**: Buffer *Rope*, indeks baris UTF-8, multi-kursor sungguhan, transaksi undo/redo, cari/ganti regex, folding, bracket matching, soft-wrap baris visual, minimap tekstur token, sticky scroll, `EditorChrome`, klien LSP dengan inlay hint + signature help + code action, kontrol ala editor modern (Zed) dengan `Keymap` yang bisa dikustomisasi host (termasuk chord), gulir teks sangat panjang sampai baris terakhir, klik ganda memblok kata / klik tiga kali memblok baris, dan registry bahasa (Rust, JSON, Kotlin, TypeScript, JavaScript, Python, Markdown, YAML, TOML + bahasa custom; grammar `tree-sitter` opsional per bahasa atau tokenizer fallback).
- **Tema Hutan (`nyawit-editor-theme`)**: Token warna UI + `SyntaxTheme` untuk **Hutan Malam** (gelap) dan **Hutan Siang** (terang) dengan rasio kontras terjaga, plus `Density` global (density + font scale ala Compose), font terbundel Inter + JetBrains Mono (SIL OFL 1.1, berkas resmi ikut repo), dan motion bawaan (`nyawit_components::motion`: easing/durasi Material, `Tween`, ripple, Spinner/Progress tak tentu beranimasi sendiri, reduced-motion).
- **Kustomisasi Per-Komponen Dinamis (`nyawit-components::style`)**: seluruh 76 komponen bisa dioverride per-instance ala Material 3 — warna per keadaan, radius per sudut, padding, ukuran, font, elevasi, alpha — lewat `.styled()` builder, lengkap dengan scale visual (`Modifier.scale`: uniform/XY/pivot, layout tidak berubah) dan density/font scale per-komponen. Lihat [docs/kustomisasi.md](docs/kustomisasi.md).
- **Native iced, tanpa adapter**: tiap komponen menggambar dirinya lewat `view(&self, theme) -> iced::Element<'_, ComponentEvent>`; editor adalah widget iced native `CodeEditor` di `nyawit-editor`. Showcase iced menampilkan seluruh 76 komponen hidup + tombol **`</>`** untuk melihat contoh kode Rust-nya di editor.

## Struktur Workspace

| Crate / Paket | Peran |
| --- | --- |
| [`crates/nyawit-editor-core`](crates/nyawit-editor-core) | Struktur teks *Rope*, indeks baris, seleksi, transaksi undo/redo |
| [`crates/nyawit-editor-theme`](crates/nyawit-editor-theme) | `Color`, `TokenKind`, `Theme` Hutan Malam & Hutan Siang |
| [`crates/nyawit-editor-highlight`](crates/nyawit-editor-highlight) | Registry bahasa + highlighter 9 bahasa bawaan & custom (grammar `tree-sitter` opsional per bahasa + fallback tokenizer, injection Markdown) |
| [`crates/nyawit-editor`](crates/nyawit-editor) | `EditorState`, `Action`, `Keymap`, dan widget iced native `CodeEditor` |
| [`crates/nyawit-components`](crates/nyawit-components) | 76 komponen iced native (state, perilaku, `view()` iced) + contoh kode (`examples`) |
| [`examples/showcase`](examples/showcase) | Aplikasi sampel iced interaktif: 76 komponen + CodeEditor + tombol `</>` & `--contoh` |
| [`examples/demo`](examples/demo) | Demo editor terminal ANSI + biner verifikasi 76 contoh kode (`docs_examples`) |

## Menjalankan Aplikasi Sampel & Contoh Kode

```sh
# 1. Jalankan aplikasi showcase iced (klik komponen atau klik </> untuk lihat contoh kode Rust)
cargo run -p nyawit-showcase

# 2. Cetak contoh kode komponen lewat CLI showcase
cargo run -p nyawit-showcase -- --list
cargo run -p nyawit-showcase -- --contoh Button

# 3. Jalankan demo terminal ANSI & pemeriksaan 76 contoh kode terverifikasi compiler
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
nyawit-components = "0.3" # versi workspace saat ini 0.4.0, belum diterbitkan
nyawit-editor = "0.3"
```

## Dokumentasi

- [Pusat Dokumentasi & Indeks Katalog](docs/README.md)
- [Panduan Memulai](docs/memulai.md)
- [Arsitektur Clean-Room](docs/arsitektur.md)
- [Kustomisasi Tema, Ukuran, & Keymap](docs/kustomisasi.md)
- [Arsitektur & Rendering Editor Kode](docs/editor.md)
- [Asal-Usul & Lisensi (`GPL-3.0-or-later`)](docs/PROVENANCE.md)

## Lisensi & Provenance

Repo ini berlisensi **GPL-3.0-or-later** atas pilihan pemilik Nyawit Dev. Seluruh komponen iced native dan mesin editor dibangun **clean-room** oleh Nyawit Dev tanpa menyalin kode proyek GPL pihak lain; lihat [docs/PROVENANCE.md](docs/PROVENANCE.md).

> Catatan: gambar katalog di atas adalah tangkapan layar showcase iced 0.4.0. Sebagian gambar pratinjau per komponen lama di `docs/previews/*.png` berasal dari showcase sebelum migrasi iced.

## Font Terbundel

Tema bawaan memakai Inter (UI) dan JetBrains Mono (mono) yang terbundel di `nyawit-editor-theme` (SIL OFL 1.1). Daftarkan byte-nya ke builder iced saat boot (disarankan):

```rust
let theme = nyawit_editor_theme::Theme::hutan_malam();
let mut app = iced::application(boot, update, view);
for bytes in nyawit_components::fonts::registration_bytes(&theme) {
    app = app.font(bytes);
}
let app = app.default_font(nyawit_components::fonts::ui_font(&theme));
```

Atau muat saat runtime lewat `nyawit_components::fonts::load_bundled_fonts(&theme)` (mengembalikan `Task` `iced::font::load`). Untuk kembali ke font sistem pakai `Theme::with_system_fonts`.
