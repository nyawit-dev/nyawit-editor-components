# Komponen Editor

Kelompok ini berisi 7 komponen. Semua komponen adalah model state/perilaku framework-agnostic bertema Hutan; adapter (GPUI/terminal) yang menggambarnya. Kustomisasi umum (ukuran, nada, tema) dijelaskan di [../kustomisasi.md](../kustomisasi.md).

## Gutter

![Preview Gutter](../previews/gutter.svg)

Nomor baris, penanda fold, diagnostik, dan Git.

```rust
let mut gutter = Gutter::new(100);
gutter.set_current_line(Some(0));
assert_eq!(gutter.line_number_label(0).as_deref(), Some("1"));
```

**Kustomisasi:** ubah field publik pada struct-nya (mis. `size`, `tone`, `disabled` bila ada) sebelum diserahkan ke adapter; warna mengikuti token tema aktif Hutan Malam/Hutan Siang, bukan warna hardcode. Contoh di atas diverifikasi compiler di `examples/demo/src/bin/docs_examples.rs`.

## Minimap

![Preview Minimap](../previews/minimap.svg)

Peta mini dokumen dan viewport yang bisa diklik.

```rust
let mut minimap = Minimap::new(500, 50);
minimap.set_viewport(100, 40);
```

**Kustomisasi:** ubah field publik pada struct-nya (mis. `size`, `tone`, `disabled` bila ada) sebelum diserahkan ke adapter; warna mengikuti token tema aktif Hutan Malam/Hutan Siang, bukan warna hardcode. Contoh di atas diverifikasi compiler di `examples/demo/src/bin/docs_examples.rs`.

## InlineDiagnostics

![Preview InlineDiagnostics](../previews/inline-diagnostics.svg)

Diagnostik sebaris per baris dengan ringkasan.

```rust
let mut diagnostics = InlineDiagnostics::new();
diagnostics.add(Diagnostic::new(0, Severity::Warning, "tidak terpakai"));
```

**Kustomisasi:** ubah field publik pada struct-nya (mis. `size`, `tone`, `disabled` bila ada) sebelum diserahkan ke adapter; warna mengikuti token tema aktif Hutan Malam/Hutan Siang, bukan warna hardcode. Contoh di atas diverifikasi compiler di `examples/demo/src/bin/docs_examples.rs`.

## CompletionPopup

![Preview CompletionPopup](../previews/completion-popup.svg)

Popup saran kode dengan filter dan pilihan keyboard.

```rust
let mut popup = CompletionPopup::new(vec![CompletionItem::new("println!", CompletionKind::Snippet)]);
popup.open_with("print");
```

**Kustomisasi:** ubah field publik pada struct-nya (mis. `size`, `tone`, `disabled` bila ada) sebelum diserahkan ke adapter; warna mengikuti token tema aktif Hutan Malam/Hutan Siang, bukan warna hardcode. Contoh di atas diverifikasi compiler di `examples/demo/src/bin/docs_examples.rs`.

## HoverPopup

![Preview HoverPopup](../previews/hover-popup.svg)

Popup info hover dengan penempatan dan batas baris.

```rust
let mut hover = HoverPopup::new("Titik masuk").with_title("fn main()");
hover.show(0, 3);
```

**Kustomisasi:** ubah field publik pada struct-nya (mis. `size`, `tone`, `disabled` bila ada) sebelum diserahkan ke adapter; warna mengikuti token tema aktif Hutan Malam/Hutan Siang, bukan warna hardcode. Contoh di atas diverifikasi compiler di `examples/demo/src/bin/docs_examples.rs`.

## FindReplaceBar

![Preview FindReplaceBar](../previews/find-replace-bar.svg)

Cari/ganti: case, regex, whole-word, navigasi hasil.

```rust
let mut find = FindReplaceBar::new();
find.open(true);
find.set_query("teks");
assert_eq!(find.search("teks dan teks"), 2);
```

**Kustomisasi:** ubah field publik pada struct-nya (mis. `size`, `tone`, `disabled` bila ada) sebelum diserahkan ke adapter; warna mengikuti token tema aktif Hutan Malam/Hutan Siang, bukan warna hardcode. Contoh di atas diverifikasi compiler di `examples/demo/src/bin/docs_examples.rs`.

## CodeEditor

![Preview CodeEditor](../previews/code-editor.svg)

Editor kode: rope, selection, undo/redo, highlight, tema.

```rust
let mut editor = EditorState::with_text("fn main() {}\n", Language::Rust);
editor.apply(Action::SelectAll);
assert!(!editor.selected_text().is_empty());
```

**Kustomisasi:** ubah field publik pada struct-nya (mis. `size`, `tone`, `disabled` bila ada) sebelum diserahkan ke adapter; warna mengikuti token tema aktif Hutan Malam/Hutan Siang, bukan warna hardcode. Contoh di atas diverifikasi compiler di `examples/demo/src/bin/docs_examples.rs`.
