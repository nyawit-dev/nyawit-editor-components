# Arsitektur Clean-Room

`nyawit-editor-components` menerapkan pola arsitektur editor modern yang dibangun **clean-room** oleh Nyawit Dev:

1. **Komponen iced Native** — Setiap komponen (`nyawit-components`) menyimpan state-nya dan menggambar dirinya sendiri lewat `view(&self, theme) -> iced::Element<'_, ComponentEvent>`, tanpa adapter.
2. **Action & Method Terstruktur** — Keyboard, klik mouse, menu, maupun toolbar mengubah state editor lewat `Action`, dan mengubah state komponen lewat method spesifik (`flip()`, `toggle()`, `sort_by()`, `handle_key()`, `open(true)`).
3. **Tema Berbasis Token** — Seluruh warna UI dan sintaks dipetakan melalui `Theme` (`nyawit-editor-theme`), `Size`, dan `Tone`; tidak ada warna statis terikat di model komponen.
4. **Editor Widget iced** — `CodeEditor` di `nyawit-editor` adalah widget iced native di atas `EditorState`; pointer/keyboard diterjemahkan menjadi `Action`/`Selection` yang diterapkan aplikasi ke state.

## Susunan Crate

| Crate | Tanggung Jawab | Dependensi Utama |
| --- | --- | --- |
| `nyawit-editor-core` | Rope UTF-8, `LineIndex`, `Selection` / `SelectionSet`, `Transaction`, riwayat undo/redo | — |
| `nyawit-editor-theme` | `Color` (kontras WCAG), `TokenKind`, preset `Theme::hutan_malam()` & `Theme::hutan_siang()` | — |
| `nyawit-editor-highlight` | Registry bahasa dan penghasil `Vec<HighlightSpan>` bercapture untuk 9 bahasa bawaan + custom (grammar `tree-sitter` opsional per bahasa + tokenizer fallback + injection) | theme, (opsional `tree-sitter`) |
| `nyawit-editor` | `EditorState`, `Action`, `Keymap`, `EditorEffect`, widget iced `CodeEditor` | core, theme, highlight, iced |
| `nyawit-components` | 76 komponen iced native katalog + contoh kode (`examples`) | theme, iced |

## Aliran Data Editor

```text
Input Native (Mouse / Keyboard)
   │
   ▼  (Widget iced native)
KeyEvent ──Keymap──▶ Action / Selection
                        │
                        ▼
               EditorState.apply(action) ──▶ EditorEffect { text_changed, selection_changed }
                        │
                        ▼
Render iced: baris terlihat + HighlightSpan + selection + Theme + Gutter + Minimap
```

## Status Proyek

- **Tersedia & Teruji**: seluruh unit test workspace inti (`nyawit-editor-core`, `nyawit-editor-theme`, `nyawit-editor-highlight`, `nyawit-editor`, `nyawit-components`, `nyawit-editor-demo`), unit test & clippy `nyawit-components` + `nyawit-showcase`, serta pemeriksaan compiler seluruh 76 contoh kode (`docs_examples`).
- **Showcase Interaktif**: jendela native iced `nyawit-showcase` menampilkan 76 komponen hidup dan pemuat contoh kode Rust (`</>`) per komponen di `CodeEditor`.
- **Gambar Dokumentasi**: gambar komponen lama di `docs/previews/*.png` berasal dari showcase sebelum migrasi iced, sedangkan pratinjau Material Design 3 adalah mockup bertema Hutan (bukan tangkapan layar). Untuk tampilan iced asli seluruh 76 komponen (termasuk 8 komponen `extra`), jalankan `cargo run -p nyawit-showcase`.
