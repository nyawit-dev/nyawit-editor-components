# Arsitektur Clean-Room

`nyawit-editor-components` menerapkan pola arsitektur editor modern yang dibangun **clean-room** oleh Nyawit Dev:

1. **State sebagai Entitas Mandiri** — Komponen (`nyawit-components`) dan buffer editor (`EditorState`) menyimpan seluruh state secara murni tanpa referensi silang ke widget UI.
2. **Action & Method Terstruktur** — Keyboard, klik mouse, menu, maupun toolbar mengubah state editor lewat `Action`, dan mengubah state komponen lewat method spesifik (`flip()`, `toggle()`, `sort_by()`, `handle_key()`, `open(true)`).
3. **Tema Berbasis Token** — Seluruh warna UI dan sintaks dipetakan melalui `Theme` (`nyawit-editor-theme`), `Size`, dan `Tone`; tidak ada warna statis terikat di model komponen.
4. **Pemisahan Adapter Render** — `nyawit-editor-gpui` berperan sebagai adapter native GPUI 0.3 yang menerjemahkan pointer/keyboard ke aksi model, sementara crate inti tetap ringan dan bebas dependensi grafis.

## Susunan Crate

| Crate | Tanggung Jawab | Dependensi Utama |
| --- | --- | --- |
| `nyawit-editor-core` | Rope UTF-8, `LineIndex`, `Selection` / `SelectionSet`, `Transaction`, riwayat undo/redo | — |
| `nyawit-editor-theme` | `Color` (kontras WCAG), `TokenKind`, preset `Theme::hutan_malam()` & `Theme::hutan_siang()` | — |
| `nyawit-editor-highlight` | Registry bahasa dan penghasil `Vec<HighlightSpan>` bercapture untuk 9 bahasa bawaan + custom (grammar `tree-sitter` opsional per bahasa + tokenizer fallback + injection) | theme, (opsional `tree-sitter`) |
| `nyawit-editor` | Facade `EditorState`, `Action`, `Keymap`, dan `EditorEffect` | core, theme, highlight |
| `nyawit-components` | 67 komponen katalog (`dasar`, `kontrol`, `navigasi`, `overlay`, `general`, `collab`, `editor_advanced`) | theme |
| `nyawit-editor-gpui` | `ShowcaseView` (67 komponen interaktif + tombol contoh kode `</>` + `CodeEditor`), `GpuiEditorAdapter`, `component_examples` | editor, components, gpui |

## Aliran Data Editor

```text
Input Native (Mouse / Keyboard)
   │
   ▼  (Adapter GPUI / Terminal)
KeyEvent ──Keymap──▶ Action / Selection
                        │
                        ▼
               EditorState.apply(action) ──▶ EditorEffect { text_changed, selection_changed }
                        │
                        ▼
Adapter Render: baris terlihat + HighlightSpan + selection + Theme + Gutter + Minimap
```

## Status Proyek

- **Tersedia & Teruji**: seluruh unit test workspace inti (`nyawit-editor-core`, `nyawit-editor-theme`, `nyawit-editor-highlight`, `nyawit-editor`, `nyawit-components`, `nyawit-editor-demo`), unit test & clippy `nyawit-editor-gpui` + `nyawit-showcase`, serta pemeriksaan compiler seluruh 67 contoh kode (`docs_examples`).
- **Showcase Interaktif**: jendela native GPUI `nyawit-showcase` lengkap dengan seleksi mouse lintas baris, clipboard, komentar baris, lipat kode, cari/ganti, popup pelengkapan, minimap, dan pemuat contoh kode Rust (`</>`) per komponen.
- **Gambar Dokumentasi**: seluruh 50 gambar di `docs/previews/*.png` merupakan tangkapan layar asli dari jendela `nyawit-showcase`.
