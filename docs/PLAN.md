# Rencana nyawit-editor

Repo ini adalah komponen library editor kode, bukan aplikasi. Dokumen ini
mencatat arsitektur, batas lisensi, dan roadmap fasenya.

## Batas lisensi

- Implementasi ditulis sendiri, lisensi MIT.
- Tidak ada kode GPL Zed yang disalin, diterjemahkan, atau diadaptasi.
- Dependensi eksternal langsung hanya MIT atau Apache-2.0. Fase-1 memakai
  `tree-sitter`, `tree-sitter-rust`, dan `tree-sitter-json` (MIT), semuanya
  opsional di balik fitur `tree-sitter`. GPUI dari crates.io adalah
  Apache-2.0 bila nanti dihubungkan.
- Pola arsitektur element/entity/action adalah ide umum; yang dipakai adalah
  polanya, bukan kode siapa pun.

## Arsitektur

```text
input native ──> Keymap ──> Action ──> EditorState (entity)
                                          │
              ┌───────────────────────────┼───────────────────────────┐
              │                           │                           │
        Buffer (text)               Highlighter                   Theme
        rope + indeks baris         span TokenKind                warna token
        selection + undo                                          + permukaan
              │                           │                           │
              └───────────────────────────┴───────────────────────────┘
                                          │
                                   element model
                        baris terlihat + span + kursor
                                          │
                          adapter gambar (GPUI / terminal)
```

### Text system (`nyawit-editor-core`)

- `Rope`: teks sebagai potongan string buatan sendiri. Fase-1 memilih
  kebenaran dulu: insert/delete menyentuh potongan terkait lalu menormalkan
  tetangganya. Belum ada pohon seimbang atau berbagi struktural.
- `LineIndex`: offset awal tiap baris, dibangun ulang setelah edit (`O(n)`).
  Fase berikutnya memindahkan ringkasan baris ke simpul rope.
- `Selection`: jangkar dan kepala dalam offset byte UTF-8. `SelectionSet`
  sudah menampung multi-selection dan menggabungkan yang tumpang tindih,
  walaupun facade fase-1 memakai satu selection primer.
- `Transaction`: beberapa edit terurut sebagai satu langkah undo, lengkap
  dengan selection sebelum dan sesudah. `History` menyimpan tumpukan
  undo/redo; edit baru membuang cabang redo.
- Semua offset adalah byte UTF-8 di batas karakter. Kolom adalah offset byte
  dari awal baris, bukan lebar visual; lebar visual urusan lapisan shaping.

### Theme system (`nyawit-editor-theme`)

- `TokenKind` adalah kosakata bersama highlighter dan tema: keyword, string,
  number, comment, function, type, variable, property, punctuation, operator,
  constant, attribute, tag, error, text.
- `Theme` adalah data murni: latar, teks, baris aktif, selection, kursor,
  gutter, nomor baris, bingkai, aksen, dan `SyntaxTheme` per token.
- Bawaan: **Hutan Malam** (gelap) dan **Hutan Siang** (terang), keduanya
  diuji rasio kontras teks utamanya di atas 7:1.
- `Color` mendukung heksadesimal `#RRGGBB[AA]`, luminansi relatif, dan rasio
  kontras WCAG.

### Highlight (`nyawit-editor-highlight`)

- Keluaran selalu `Vec<HighlightSpan>`: rentang byte terurut, tidak tumpang
  tindih, di batas karakter.
- Fitur `tree-sitter`: parser tree-sitter dengan grammar Rust dan JSON;
  simpul pohon dipetakan ke `TokenKind`, termasuk kunci JSON sebagai
  `Property` dan nama fungsi sebagai `Function`.
- Tanpa fitur: tokenizer fallback buatan sendiri untuk Rust dan JSON, supaya
  komponen tetap berfungsi dan teruji tanpa membangun grammar C.
- Bahasa fase-1: Rust, JSON, teks polos. Deteksi dari ekstensi atau nama.

### Entity dan action (`nyawit-editor`)

- `EditorState` adalah entity: buffer, selection, highlighter, tema, cache
  highlight yang ditandai kotor saat teks atau bahasa berubah, dan kolom
  tujuan untuk gerak vertikal.
- `Action` adalah satu-satunya jalan mengubah state dari luar: gerak
  (karakter, kata, baris, dokumen, dengan atau tanpa memperluas selection),
  insert, hapus mundur/maju, undo, redo, pilih semua, pilih kata.
- `apply` mengembalikan `EditorEffect` (`text_changed`, `selection_changed`)
  supaya adapter tahu apakah perlu menggambar ulang.
- `Keymap` memetakan `KeyEvent` logis (bebas toolkit) ke `Action`. Karakter
  tercetak tanpa Ctrl/Alt/Meta menjadi insert. Ikatan bisa diganti pemakai.

### Element dan adapter (`nyawit-editor-gpui`, demo)

- `EditorElementModel` adalah kontrak element: baris yang terlihat beserta
  span-nya, posisi kursor, dan penerapan action. Element menggambar state,
  tidak memilikinya.
- `GpuiEditorAdapter` menyediakan model itu plus viewport yang mengikuti
  kursor dan pemetaan tombol. Dependensi `gpui` 0.3 kini terhubung:
  `ShowcaseView` menggambar katalog 49 komponen + editor sebagai element
  GPUI native interaktif, dijalankan lewat binary `nyawit-showcase`
  (`examples/showcase/`). Crate adapter tetap di luar `default-members`
  workspace agar build komponen inti tidak memberat; CI memasang deps
  grafis Linux dan mengecek crate + showcase secara eksplisit.
- Demo terminal di `examples/demo/` memakai kontrak yang sama untuk
  menggambar ANSI truecolor. Demo bukan bagian library dan tidak diterbitkan.

## Roadmap

### Fase-1 (selesai)

Rope, indeks baris, selection, transaksi undo/redo, tema dua varian,
highlight Rust/JSON, `EditorState`, action, keymap, model element adapter,
demo terminal interaktif dan smoke headless, CI fmt/clippy/test.

### Fase-2: element GPUI sesungguhnya

- Hubungkan `gpui` (Apache-2.0) di balik fitur `gpui`, verifikasi compile di
  Linux, Windows, dan macOS.
- Element editor: shaping teks, gutter nomor baris, kursor berkedip,
  selection, gulir roda tetikus dan scrollbar, klik dan seret untuk memilih.
- Input metode (IME) dan clipboard sistem.
- Verifikasi visual lewat tangkapan layar jendela asli, bukan hanya tes.

### Fase-3: text system yang skalabel

- Rope pohon seimbang dengan ringkasan baris dan karakter per simpul.
- Highlight inkremental: parse ulang hanya rentang yang berubah.
- Multi-kursor aktif di facade, edit serentak di banyak selection.
- Pengelompokan undo per ketikan dan riwayat yang bisa diserialisasi.

### Fase-4: bahasa dan alat

- Grammar tambahan (TOML, Markdown, Kotlin) sebagai fitur terpisah.
- Query highlight tree-sitter resmi per bahasa menggantikan pemetaan simpul
  manual.
- Klien LSP minimal: diagnostik, hover, lompat ke definisi.
- Pencarian dan penggantian, termasuk regex.

### Fase-5: pemolesan komponen

- Konfigurasi editor (tab, indentasi otomatis, bungkus baris) sebagai data.
- Tema dari berkas, bukan hanya bawaan.
- Aksesibilitas: pembaca layar, kontras tinggi, gerak dikurangi.
- Benchmark rope, highlight, dan render; anggaran performa per frame.
