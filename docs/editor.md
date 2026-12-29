# Editor Kode

![Pratinjau CodeEditor](previews/code-editor.png)

`CodeEditor` memadukan `EditorState` (`nyawit-editor`), registry bahasa dan pewarnaan sintaks (`nyawit-editor-highlight`), tema `Hutan` (`nyawit-editor-theme`), dan komponen-komponen UI pendukung editor dari `nyawit-components`. Bahasa adalah **data terdaftar**, bukan cabang kode: editor membaca definisi bahasa dari `LanguageRegistry` untuk highlight, komentar, bracket, dan indentasi.

## Bahasa Bawaan

| Bahasa | Ekstensi | Jalur highlight |
| --- | --- | --- |
| Rust | `rs` | tree-sitter (fitur `tree-sitter-rust`) atau fallback |
| JSON | `json`, `jsonc` | tree-sitter (fitur `tree-sitter-json`) atau fallback |
| Kotlin | `kt`, `kts` | fallback tokenizer (crate grammar Kotlin belum kompatibel tree-sitter yang dipakai) |
| TypeScript | `ts`, `mts`, `cts`, `tsx` | tree-sitter (fitur `tree-sitter-typescript`) atau fallback |
| JavaScript | `js`, `mjs`, `cjs`, `jsx` | tree-sitter (fitur `tree-sitter-javascript`) atau fallback |
| Python | `py`, `pyi` | tree-sitter (fitur `tree-sitter-python`) atau fallback |
| Markdown | `md`, `markdown`, `mdx` | fallback + injection pagar kode |
| YAML | `yaml`, `yml` | tree-sitter (fitur `tree-sitter-yaml`) atau fallback |
| TOML | `toml` | tree-sitter (fitur `tree-sitter-toml`) atau fallback |
| Plain Text | `txt`, `text` | tanpa highlight |

Fitur `tree-sitter` mengaktifkan Rust + JSON; `tree-sitter-all` mengaktifkan semua grammar. Grammar dimuat malas: pabrik grammar baru dipanggil pada highlight pertama bahasa itu, bukan saat pendaftaran. Tanpa grammar, tokenizer fallback generik dari konfigurasi bahasa tetap memberi highlight keyword/string/comment/number/function/type/property/tag/attribute dan seterusnya.

Deteksi bahasa dari path memakai nama berkas persis lebih dulu (mis. `Cargo.toml`), lalu ekstensi:

```rust
use std::path::Path;
use nyawit_editor::{Language, LanguageRegistry};

let registry = LanguageRegistry::with_builtins();
let definisi = registry.detect_for_path(Path::new("src/main.kt")).unwrap();
assert_eq!(definisi.id().as_str(), "kotlin");
assert_eq!(Language::from_path(Path::new("app.tsx")), Language::TypeScript);
```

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

## Bahasa Custom

Daftarkan definisi sendiri — ekstensi, konfigurasi leksikal, aturan tokenizer, injection, bahkan grammar tree-sitter dan query highlights bila tersedia — tanpa mengubah kode library:

```rust
use std::sync::Arc;
use nyawit_editor::{
    EditorState, LanguageConfig, LanguageDefinition, LanguageId, LanguageRegistry, TokenRule,
};

let mut registry = LanguageRegistry::with_builtins();
let mut config = LanguageConfig::default();
config.keywords = vec!["tanam".to_owned(), "jaga".to_owned()];
config.line_comments = vec!["--".to_owned()];
registry
    .register(
        LanguageDefinition::new("sawit", "Sawit")
            .with_extensions(["swt"])
            .with_config(config)
            .with_rule(TokenRule::words(["hutan"], "tag")),
    )
    .unwrap();

let mut editor = EditorState::with_registry(
    "tanam hutan -- komentar\n",
    Arc::new(registry),
    LanguageId::new("sawit"),
);
assert!(editor
    .highlights()
    .iter()
    .any(|span| span.capture.as_str() == "keyword"));
```

Aturan tokenizer custom (`TokenRule`) meliputi kata utuh, awalan sampai akhir baris/kata, rentang berpenanda, dan pencocok bebas `fn(&str) -> Option<usize>`. Dengan fitur tree-sitter, `.with_grammar(|| ...)` menerima pabrik grammar malas dan `.with_highlights_query("...")` query capture-nya.

## Capture dan Override Warna

Setiap span membawa nama capture standar (`@keyword`, `@keyword.control`, `@string`, `@function.call`, `@type`, `@comment`, `@number`, `@operator`, `@property`, `@tag`, `@attribute`, …) yang dipetakan ke token tema Hutan. Pengguna bisa menimpa warna per capture tanpa mengubah tema; override `keyword` berlaku juga untuk `keyword.control` kecuali capture spesifik itu punya override sendiri:

```rust
use nyawit_editor::{Color, EditorState, Language};

let mut editor = EditorState::with_text("fn main() { if true { return; } }\n", Language::Rust);
editor.set_capture_override("keyword", Color::rgb(255, 0, 128));
let keyword = editor
    .highlights()
    .iter()
    .find(|span| span.capture.as_str() == "keyword")
    .unwrap()
    .clone();
assert_eq!(editor.span_color(&keyword), Color::rgb(255, 0, 128));
```

## Bahasa Bersarang (Injection)

Pagar kode Markdown di-highlight sebagai bahasa pada pagarnya (`` ```rust ``, `` ```kt ``, dan seterusnya, termasuk bahasa custom terdaftar). Fondasi yang sama mendukung blok berpenanda tetap lewat `InjectionRule::delimited("<script>", "</script>", "javascript")` untuk bahasa induk custom seperti HTML. Batas jujur: injection di dalam string/template bahasa induk dan injection dari query tree-sitter (`injections.scm`) belum didukung; yang bekerja adalah pagar Markdown dan penanda tetap.

## Multi-Kursor

Tambah kursor di atas/bawah (`Ctrl+Alt+↑/↓`), pada kemunculan berikutnya (`Ctrl+D`), atau lewat API; edit, hapus, dan gerakan berlaku serentak untuk semua kursor sebagai satu langkah undo. Kursor yang bertumpuk digabung otomatis.

```rust
use nyawit_editor::{Action, EditorState, Language, Selection};

let mut editor = EditorState::with_text("pohon sawit hutan", Language::PlainText);
editor.set_selection(Selection::cursor(5));
editor.add_cursor(11);
editor.add_cursor(17);
editor.apply(Action::InsertChar('!'));
assert_eq!(editor.text(), "pohon! sawit! hutan!");
editor.apply(Action::Undo);
assert_eq!(editor.text(), "pohon sawit hutan");
assert_eq!(editor.cursor_count(), 3);
```

## Cari dan Ganti

Teks harfiah atau regex (crate `regex`), peka huruf dan kata utuh bisa ditoggle, navigasi next/prev melingkar, semua kecocokan tersedia untuk highlight, dan teks pengganti regex mendukung ekspansi `$1`:

```rust
use nyawit_editor::{EditorState, FindQuery, Language};

let mut editor = EditorState::with_text("pohon 12 dan sawit 3", Language::PlainText);
assert_eq!(editor.search(FindQuery::regex(r"(\w+) (\d+)")).unwrap(), 2);
assert_eq!(editor.find_state().match_ranges().len(), 2);
assert!(editor.replace_current("$2-$1").unwrap());
assert_eq!(editor.text(), "12-pohon dan sawit 3");
assert_eq!(editor.replace_all("$1!").unwrap(), 1);
assert_eq!(editor.text(), "12-pohon dan sawit!");
```

## Folding, Bracket, dan Indentasi

Wilayah lipat dihitung dari pasangan bracket dan kenaikan indentasi (bracket di dalam string/komentar diabaikan). Bracket pasangan ditutup otomatis saat mengetik, mengetik penutup yang sudah ada melompatinya, Backspace di antara pasangan menghapus keduanya, Enter mengindentasi mengikuti baris dan bracket pembuka, dan `Ctrl+/` membalik komentar baris memakai konfigurasi bahasa aktif.

```rust
use nyawit_editor::{Action, EditorState, Language, Selection};

let mut editor = EditorState::with_text("fn main() {\n    tanam();\n}\n", Language::Rust);
assert_eq!(editor.toggle_fold(0), Some(true));
assert_eq!(editor.visible_lines(), vec![0, 2, 3]);
editor.set_selection(Selection::cursor(10));
let (open, _close) = editor.matching_bracket().unwrap();
assert_eq!(open, 10..11);
assert!(!editor.indent_guides().is_empty());

let mut ketik = EditorState::with_text("", Language::Rust);
ketik.apply(Action::InsertChar('('));
assert_eq!(ketik.text(), "()");
assert_eq!(ketik.selection(), Selection::cursor(1));
```

## Klien LSP Dasar

`nyawit_editor::lsp` menyediakan klien JSON-RPC stdio (framing `Content-Length`) untuk proses server sungguhan, plus transport memori untuk server palsu di pengujian. Yang didukung: `initialize`/`initialized`, `didOpen`/`didChange` (sinkronisasi penuh)/`didClose`, `publishDiagnostics` menjadi model diagnostik inline editor, `completion`, `hover`, `shutdown`/`exit`.

Selain itu klien mendukung bantuan penyuntingan server: `textDocument/inlayHint` (+ `inlayHint/resolve`), `textDocument/signatureHelp` dengan konteks pemicu, `textDocument/codeAction` (+ `codeAction/resolve`, konteks diagnostik termasuk `data` server yang dipertahankan utuh, filter `only`, action nonaktif/pilihan utama, edit `changes` maupun `documentChanges` beserta operasi berkas dan anotasi perubahan), dan `workspace/executeCommand`. Request server ke klien dijawab supaya server tidak menggantung: `workspace/applyEdit` diteruskan ke penangan aplikasi (`LspClient::set_apply_edit_handler`), refresh (`workspace/inlayHint/refresh` dan sejenisnya) dicatat sebagai notifikasi, dan metode tak dikenal dijawab error `-32601`.

Permukaan editornya ada di `nyawit_editor::assist` dan widget `CodeEditor`: inlay hint digambar sebagai teks sisipan non-buffer yang menggeser teks sesudahnya (petunjuk parameter sebagai chip, petunjuk tipe redup miring; kolom kursor/seleksi/klik memperhitungkannya, dan lebarnya ikut menentukan pemutusan soft-wrap lewat `VisualLineMap::build_with_inlays` sehingga hint di titik putus pindah bersama karakternya ke baris lanjutan dan jangkar popup signature/code action mengikuti baris visualnya), popup bantuan tanda tangan tampil di atas baris kursor dengan parameter aktif disorot saat mengetik `(` atau `,` (karakter pemicu bisa diganti dari kemampuan server), dan menu code action dibuka dengan Ctrl+. dari posisi kursor/diagnostik lalu dinavigasi ↑/↓/Enter/Escape. Widget menerbitkan event pemicu (`SignatureHelpRequested`, `CodeActionRequested`, dan kawan-kawannya); aplikasi yang berbicara ke server dan memperbarui model `SignatureHelpPopup`/`CodeActionMenu`/`EditorInlayHint`. Edit code action diterapkan ke dokumen dengan `EditorState::apply_workspace_edit` sebagai satu langkah undo; edit dokumen lain, operasi berkas, dan kelompok beranotasi perlu-konfirmasi ditolak utuh dengan alasan `ApplyEditError` supaya aplikasi menanganinya sendiri.

```rust
use nyawit_editor::lsp::{LspClient, LspPosition, StdioTransport};

// Server sungguhan, misalnya rust-analyzer:
let transport = StdioTransport::spawn("rust-analyzer", &[]).unwrap();
let mut client = LspClient::new(transport);
let _capabilities = client.initialize(Some("file:///proyek")).unwrap();
client.did_open("file:///proyek/main.rs", "rust", 1, "fn main() {}\n").unwrap();
let _items = client.completion("file:///proyek/main.rs", LspPosition::new(0, 3)).unwrap();
let _diagnostics = client.diagnostics("file:///proyek/main.rs");
```

Contoh di atas menjalankan proses eksternal sehingga tidak ikut `docs_examples`; jalur yang sama teruji penuh melawan server palsu in-memory di tes `lsp::tests::mock_server_diagnostics_completion_hover` dan `lsp::tests::mock_server_inlay_signature_code_action`. Diagnostik hasil `client.diagnostics(uri)` dipasang ke editor dengan `editor.set_diagnostics(...)`, dan konversi posisi byte ↔ LSP (satuan UTF-16) tersedia lewat `byte_to_lsp_position` / `lsp_position_to_byte`.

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

## Rendering di Widget iced iced (`nyawit-components`)

Di `showcase iced`, `CodeEditor` membungkus `EditorState` dan memaparkan:
- Tab contoh multi-bahasa (Rust, Kotlin, TypeScript, Python, TOML, Markdown) dan tombol ganti bahasa yang mengitari semua bahasa bawaan.
- Baris terlihat beserta `HighlightSpan` hasil pemetaan capture ke tema, kursor dan selection multi-kursor, highlight semua kecocokan find, dan baris tersembunyi lipatan dari `FoldState` model asli.
- Find/replace bar yang memakai `FindState` editor asli (regex, case, kata utuh, replace satu/semua sebagai satu langkah undo).
- Seleksi piksel-akurat lewat mouse maupun keyboard (`Shift+Panah`, `Ctrl+D` kemunculan berikutnya, `Ctrl+Alt+Panah` tambah kursor, `Ctrl+/` komentar, `Ctrl+A`, `Ctrl+C/X/V`).
- Tombol **`</>`** pada bilah header untuk menampilkan contoh kode Rust `CodeEditor`, serta tombol **`</>`** pada seluruh kartu komponen di kiri untuk membuka contoh kode tiap komponen langsung di editor.

Untuk kustomisasi tema, ukuran, keymap, bahasa custom, dan override capture, lihat [kustomisasi.md](kustomisasi.md). Semua contoh Rust di halaman ini (selain spawn LSP eksternal) diverifikasi compiler lewat [docs_examples.rs](../examples/demo/src/bin/docs_examples.rs).
