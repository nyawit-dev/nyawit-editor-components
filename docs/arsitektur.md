# Arsitektur

Pola yang ditiru dari editor modern (cara Zed), implementasi clean-room
sendiri:

1. **State sebagai entitas** — komponen dan `EditorState` menyimpan state;
   render adalah fungsi dari state, bukan widget yang saling memegang
   referensi.
2. **Action sebagai kosakata bersama** — keyboard, menu, dan command
   palette menghasilkan `Action` yang sama untuk editor; komponen katalog
   menerima pemanggilan metode (`flip`, `select`, `handle_key`, …).
3. **Tema sebagai token** — warna/ukuran dari `Theme` + `Size`/`Tone`,
   komponen tidak meng-hardcode warna.
4. **Adapter menggambar** — GPUI/terminal menerjemahkan input native,
   menerapkan action, lalu menggambar ulang dari state.

## Crate

| Crate | Isi | Dependensi |
| --- | --- | --- |
| `nyawit-editor-core` | Rope, indeks baris, selection/multi-selection, transaksi, undo/redo | — |
| `nyawit-editor-theme` | `Color`, `TokenKind`, `Theme` Hutan Malam/Siang | — |
| `nyawit-editor-highlight` | Highlight Rust/JSON: tree-sitter opsional + fallback tokenizer | theme, tree-sitter (opsional) |
| `nyawit-editor` | Facade `EditorState`, `Action`, `Keymap` | core, theme, highlight |
| `nyawit-components` | Katalog 49 komponen (lihat [katalog](README.md#katalog-komponen-49)) | theme |
| `nyawit-editor-gpui` | Render GPUI native (gpui 0.3): `ShowcaseView` katalog 49 komponen + panel editor, model element/viewport + perintah gambar; di luar default-members | editor, components, gpui |

## Aliran data editor

```text
input native ──adapter──▶ KeyEvent ──Keymap──▶ Action
                                                  │
                              EditorState.apply(action) ──▶ EditorEffect
                                                  │
adapter menggambar: buffer per baris + span highlight + selection + tema
```

`EditorEffect { text_changed, selection_changed }` memberi tahu adapter
apakah perlu menggambar ulang.

## Status

Terverifikasi: build, tes workspace, demo terminal, 49 contoh dokumentasi,
check/clippy crate GPUI + showcase di CI (dengan deps grafis Linux).
Jendela GPUI native ada di `examples/showcase/` (`cargo run -p nyawit-showcase`).
Belum: shaping teks tingkat lanjut, gulir halus editor, LSP. Preview
dokumentasi adalah mockup SVG, bukan tangkapan layar.
