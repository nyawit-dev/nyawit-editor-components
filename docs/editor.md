# Editor Kode

![Pratinjau CodeEditor](previews/code-editor.png)

`CodeEditor` memadukan `EditorState` (`nyawit-editor`), pewarnaan sintaks (`nyawit-editor-highlight`), tema `Hutan` (`nyawit-editor-theme`), dan komponen-komponen UI pendukung editor dari `nyawit-components`.

## Contoh Pemakaian Dasar

```rust
use nyawit_editor::{Action, EditorState, Language, Position, Selection, Theme};

let mut editor = EditorState::with_text(
    "fn main() {\n    let salam = \"Halo Nyawit\";\n    println!(\"{salam}\");\n}\n",
    Language::Rust,
);
editor.set_theme(Theme::hutan_malam());
editor.set_selection(Selection::new(20, 25));
assert_eq!(editor.selected_text(), "salam");

editor.apply(Action::Insert("pesan".into()));
let effect = editor.apply(Action::Undo);
assert!(effect.text_changed);
assert_eq!(editor.cursor_position(), Position::new(1, 13));
assert!(!editor.highlights().is_empty());
```

## Modul & Komponen Penyusun

| Bagian | Dokumentasi Rinci |
| --- | --- |
| Gutter (nomor baris absolut/relatif, lipat kode, Git diff, diagnostik) | [components/editor.md#gutter](components/editor.md#gutter) |
| Minimap (peta baris & loncat viewport) | [components/editor.md#minimap](components/editor.md#minimap) |
| InlineDiagnostics (pesan sebaris terurut) | [components/editor.md#inlinediagnostics](components/editor.md#inlinediagnostics) |
| CompletionPopup (pelengkapan otomatis) | [components/editor.md#completionpopup](components/editor.md#completionpopup) |
| HoverPopup (kartu tipe/dokumentasi simbol) | [components/editor.md#hoverpopup](components/editor.md#hoverpopup) |
| FindReplaceBar (cari & ganti teks) | [components/editor.md#findreplacebar](components/editor.md#findreplacebar) |
| Tab, TabBar, TreeView, Scrollbar | [components/navigasi.md](components/navigasi.md) |
| DiagnosticIndicator & GitStatusIndicator | [components/diagnostik-git.md](components/diagnostik-git.md) |

## Rendering di Adapter GPUI (`nyawit-editor-gpui`)

Di `ShowcaseView`, `GpuiEditorAdapter` membungkus `EditorState` dan memaparkan:
- Baris terlihat beserta `HighlightSpan` hasil pemetaan `theme.color_for(span.kind)`.
- Seleksi piksel-akurat lewat mouse (`on_mouse_down`, `on_mouse_move`, klik-ganda kata, klik-tiga baris, `Shift+Klik`) maupun keyboard (`Shift+Panah`, `Ctrl+D`, `Ctrl+A`, `Ctrl+C/X/V`).
- Tombol **`</>`** pada bilah header untuk menampilkan contoh kode Rust `CodeEditor`, serta tombol **`</>`** pada seluruh kartu komponen di kiri untuk membuka contoh kode tiap komponen langsung di editor.

Untuk kustomisasi tema, ukuran, dan keymap, lihat [kustomisasi.md](kustomisasi.md).
