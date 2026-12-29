# Rencana & Catatan Teknis `nyawit-editor-components`

Dokumen ini merangkum arsitektur teknis clean-room dan batas desain proyek `nyawit-editor-components`.

> **Lisensi & Provenance**: Seluruh kode dalam repositori ini ditulis **clean-room** oleh Nyawit Dev dengan lisensi **GPL-3.0-or-later** (lihat [PROVENANCE.md](PROVENANCE.md)). Dependensi eksternal memakai lisensi permisif/kompatibel (`tree-sitter` MIT, `iced` Apache-2.0).

## Garis Besar Lapisan

```text
Input Native ──▶ Keymap ──▶ Action ──▶ EditorState (entity)
                                          │
              ┌───────────────────────────┼───────────────────────────┐
              │                           │                           │
        Buffer (Rope)               Highlighter                     Theme
        Indeks baris UTF-8          Span TokenKind             Hutan Malam/Siang
        Selection & Undo/Redo                                   Kontras WCAG
              │                           │                           │
              └───────────────────────────┴───────────────────────────┘
                                          │
                                   CodeEditor
                            baris terlihat + span + selection
                                          │
                           Widget iced native (tanpa adapter)
```

### 1. Text System (`nyawit-editor-core`)
- `Rope`: penyimpanan teks terpartisi dengan validasi batas karakter UTF-8 yang ketat.
- `LineIndex`: pemetaan nomor baris dan offset byte awal baris (`Position { line, column }`).
- `Selection` & `SelectionSet`: jangkar dan kepala dalam offset byte UTF-8, otomatis menggabungkan rentang tumpang tindih.
- `Transaction` & `History`: tumpukan undo/redo terstruktur lengkap dengan pemulihan posisi kursor dan selection.

### 2. Theme System (`nyawit-editor-theme`)
- `TokenKind`: kosakata warna bersama untuk sintaks (keyword, string, number, comment, function, type, variable, property, punctuation, operator, constant, attribute, tag, error, text).
- Preset **Hutan Malam** (gelap) dan **Hutan Siang** (terang) dilengkapi pengujian rasio kontras keterbacaan teks.

### 3. Syntax Highlighting (`nyawit-editor-highlight`)
- Output seragam berupa `Vec<HighlightSpan>` terurut dan bebas tumpang tindih di batas karakter.
- Mendukung fitur opsional `tree-sitter` (Rust & JSON) dan `tree-sitter-all` (Rust, JSON, Python, JavaScript, TypeScript, YAML, TOML), serta tokenizer fallback bawaan (termasuk untuk Kotlin & bahasa custom) agar workspace selalu dapat dikompilasi tanpa toolchain C.

### 4. Katalog 76 Komponen iced Native & Showcase (`nyawit-components` / `examples/showcase`)
- 76 komponen iced native dengan field publik dan metode transisi state teruji di crate `nyawit-components`.
- Aplikasi sampel `nyawit-showcase` (`examples/showcase`) menyajikan seluruh 76 komponen secara interaktif beserta `CodeEditor` dan fitur pemuat contoh kode Rust (`</>`) per komponen.
