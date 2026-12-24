# Changelog

## 0.3.0 — belum diterbitkan

- **Migrasi penuh ke iced, tanpa adapter**: seluruh 68 komponen
  `nyawit-components` kini komponen iced native (`view(&self, theme)`
  mengembalikan `iced::Element<'_, ComponentEvent>`), editor kode menjadi
  widget iced native `CodeEditor` di `nyawit-editor`, dan crate renderer
  GPUI (`nyawit-editor-gpui`) dihapus. Showcase ditulis ulang sebagai
  aplikasi iced. Versi crates.io 0.3.0 belum diterbitkan.

## 0.2.0 — 2026-12-16

- Katalog naik dari 49 menjadi 67 komponen: 18 komponen Material Design 3 baru
  (Badge, Fab, ExtendedFab, Card, NavigationBar, NavigationRail,
  NavigationDrawer, TopAppBar, BottomAppBar, SearchBar, SearchView, Dialog,
  BottomSheet, Snackbar, DatePicker, TimePicker, Carousel,
  ProgressIndicator).
- Button pill dengan varian Filled, Surface, Tonal, dan Outlined mengikuti
  referensi desain Material Design 3.
- Kustomisasi per-komponen dinamis ala Material 3 untuk seluruh katalog:
  warna per keadaan, radius per sudut, padding per sisi, ukuran, font,
  elevasi, dan alpha lewat builder `styled()`.
- Scale luas ala Compose: scale visual (`scale`, `scale_xy`, pivot
  `TransformOrigin`) serta density dan font scale global/per-komponen.
- Situs dokumentasi dipercantik dan responsif menyeluruh, termasuk halaman
  kustomisasi dan scale.

## 0.1.0 — 2026-12-16

- Rilis pertama: 49 komponen clean-room, mesin editor kode (rope, seleksi,
  undo/redo transaksional, highlight tree-sitter Rust/JSON), tema Hutan
  Malam/Siang, dan renderer GPUI native.
