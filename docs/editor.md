# Editor kode

![Preview CodeEditor](previews/code-editor.svg)

`CodeEditor` di katalog adalah facade `EditorState` crate `nyawit-editor`:
rope buffer, selection, undo/redo, highlight, dan tema dalam satu entitas
yang digerakkan `Action`.

```rust
use nyawit_editor::{Action, EditorState, Language, Theme};

let mut editor = EditorState::with_text("fn main() {\n    println!(\"halo\");\n}\n", Language::Rust);
editor.set_theme(Theme::hutan_malam());
editor.apply(Action::MoveDocumentEnd { extend: false });
editor.apply(Action::InsertChar('\n'));
let effect = editor.apply(Action::Undo);
assert!(effect.text_changed);
let spans = editor.highlights().to_vec(); // Vec<HighlightSpan { range, kind }>
let cursor = editor.cursor_position();    // Position { line, column }
```

## Bagian editor

| Bagian | Dokumentasi |
| --- | --- |
| Gutter (nomor baris, fold, diagnostik, Git) | [components/editor.md](components/editor.md#gutter) |
| Minimap | [components/editor.md](components/editor.md#minimap) |
| InlineDiagnostics | [components/editor.md](components/editor.md#inlinediagnostics) |
| CompletionPopup | [components/editor.md](components/editor.md#completionpopup) |
| HoverPopup | [components/editor.md](components/editor.md#hoverpopup) |
| FindReplaceBar | [components/editor.md](components/editor.md#findreplacebar) |
| Tab/TabBar, TreeView, Scrollbar | [components/navigasi.md](components/navigasi.md) |
| DiagnosticIndicator, GitStatusIndicator | [components/diagnostik-git.md](components/diagnostik-git.md) |

## Menggambar dari state

Adapter membaca: teks per baris dari `editor.buffer()`, rentang berwarna
dari `editor.highlights()` dipetakan `theme.color_for(span.kind)`,
kursor/selection dari `editor.selection()`, dan menggambar ulang bila
`EditorEffect::changed()`. Model perintah gambar katalog/editor ada di
crate `nyawit-editor-gpui` (`paint_showcase`, `paint_editor`), dan render
GPUI native-nya (`ShowcaseView`: gutter, span highlight per baris, kursor,
selection, minimap, ketikan keyboard) bisa dilihat lewat
`cargo run -p nyawit-showcase`.

Kustomisasi tema/keymap/action: [kustomisasi.md](kustomisasi.md).
