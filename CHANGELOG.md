# Changelog

## 0.3.0 — belum diterbitkan

- **Migrasi penuh ke iced, tanpa adapter**: seluruh 68 komponen
  `nyawit-components` kini komponen iced native (`view(&self, theme)`
  mengembalikan `iced::Element<'_, ComponentEvent>`), editor kode menjadi
  widget iced native `CodeEditor` di `nyawit-editor`, dan crate renderer
  GPUI (`nyawit-editor-gpui`) dihapus. Showcase ditulis ulang sebagai
  aplikasi iced. Versi crates.io 0.3.0 belum diterbitkan.
- **`Styled::view` menerapkan override sungguhan**: trait `ComponentView`
  menyeragamkan `view(&self, theme)` seluruh komponen katalog, dan
  `komponen.styled()....view(theme)` kini merender komponen beserta
  override latar, teks bawaan, border, radius, padding, ukuran, alpha,
  elevasi, dan density-nya; override kosong merender persis seperti
  semula tanpa pembungkus. Warna teks/ukuran font eksplisit di dalam
  komponen dan scale visual tetap lewat `Styled::resolve`.
- **Inlay hint, signature help, dan code action LSP**: klien LSP
  kini meminta `textDocument/inlayHint` (+ resolve),
  `textDocument/signatureHelp` dengan konteks pemicu, dan
  `textDocument/codeAction` (+ resolve, `workspace/executeCommand`,
  konteks diagnostik ber-`data`, edit `changes`/`documentChanges`
  beserta operasi berkas dan anotasi), serta menjawab request
  server ke klien (`workspace/applyEdit` lewat penangan aplikasi,
  refresh, konfigurasi). Widget `CodeEditor` menggambar inlay hint
  sebagai teks sisipan non-buffer yang menggeser teks sesudahnya,
  popup bantuan tanda tangan berparameter-aktif-tersorot saat
  mengetik kurung/koma, dan menu code action Ctrl+.; modelnya di
  `nyawit_editor::assist`, edit diterapkan satu undo lewat
  `EditorState::apply_workspace_edit`. Showcase mencontohkannya
  dengan data demo.
- **Font terbundel + motion bawaan**: tema menyediakan font UI Inter
  dan font mono JetBrains Mono (keduanya SIL OFL 1.1, lisensi ikut
  terbundel) dengan opsi kembali ke font sistem
  (`Theme::with_system_fonts`); pendaftaran iced lewat
  `nyawit_components::fonts` (`Application::font`/`default_font` saat
  boot atau `iced::font::load` saat runtime). Berkas `.ttf` resmi
  belum masuk repo (unduhan gagal dari lingkungan build; lihat
  `docs/PROVENANCE.md`), mekanismenya siap drop-in dan sementara
  jatuh ke font sistem. Modul `nyawit_components::motion` baru:
  easing Material (standard/decelerate/accelerate), token durasi,
  `Tween` berbasis `Instant`, state-layer beranimasi, ripple
  permukaan interaktif, dan Spinner/ProgressIndicator/ProgressBar
  tak tentu yang berputar/meluncur meminta redraw sendiri tanpa
  tick host (API lama `Spinner::tick` tetap ada). Reduced-motion
  lewat `Theme::with_reduced_motion(true)` atau saklar global
  mematikan animasi non-esensial.
- **Gulir teks panjang, klik ganda, dan keymap fleksibel**: widget
  `CodeEditor` melacak baris visual pertama di dalam dirinya, jadi
  roda mouse, bilah gulir, minimap, dan kepala sticky mencapai baris
  visual terakhir (termasuk baris lanjutan soft-wrap satu baris
  buffer sangat panjang) walaupun aplikasi mengabaikan event gulir
  atau menjepitnya per baris buffer; kursor yang berpindah keluar
  viewport diikuti berdasarkan tinggi widget sebenarnya, roda
  mendatar/Shift+roda menggeser baris panjang tanpa wrap, dan
  PageUp/PageDown bergerak satu halaman viewport. Klik ganda
  memilih kata/angka/tanda baca yang benar-benar diklik (di atas
  inlay hint: kata yang dianotasinya), klik tiga kali memilih baris
  utuh, seret memperluas per kata/baris. Kontrol keyboard
  sepenuhnya dari `Keymap` yang bisa dikustomisasi aplikasi
  (`CodeEditor::with_keymap`): ikat ulang/hapus ikatan dan urutan
  chord (mis. Ctrl+K Ctrl+0); popup penyelesaian, menu code
  action, dan bantuan tanda tangan tetap mengambil tombol
  navigasinya mendahului keymap.
- **Grid editor karakter gabungan**: tanda combining, pemilih variasi,
  ZWJ, dan kontrol kini nol sel (sebelumnya satu sel), sehingga kolom
  kursor/seleksi tidak bergeser pada teks beraksen gabungan dan emoji
  berurutan; lebar preedit IME memakai kolom visual yang sama.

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
