# Komponen Editor & CodeEditor

Tujuh komponen khusus penyuntingan kode yang digabung menjadi pengalaman editor lengkap bertema **Hutan**. Semua contoh Rust diverifikasi compiler lewat [docs_examples.rs](../../examples/demo/src/bin/docs_examples.rs).

---

## Gutter

Margin kiri editor yang merender nomor baris (absolut maupun relatif), penanda lipatan kode (`FoldMarker`), status baris Git (`GitMarker`), dan titik tingkat diagnostik (`Severity`).

![Pratinjau Gutter](../previews/gutter.png)

```rust
use nyawit_components::editor_advanced::{FoldMarker, GitMarker, Gutter, Severity};

let mut gutter = Gutter::new(20);
gutter.relative_line_numbers = true;
gutter.set_current_line(Some(5)); // 0-based (tampil sebagai baris 6)
gutter.set_fold(3, Some(FoldMarker::Expanded));
gutter.set_git(5, Some(GitMarker::Modified));
gutter.raise_diagnostic(8, Severity::Error);

assert_eq!(gutter.line_number_label(5).as_deref(), Some("6"));
assert_eq!(gutter.line_number_label(7).as_deref(), Some("2"));
gutter.toggle_fold(3);
```

**Kustomisasi & API:**
- `relative_line_numbers: bool` — menampilkan jarak baris dari kursor aktif, sementara baris aktif tetap menampilkan angka absolut.
- `set_fold(line, Some(FoldMarker::Expanded | Collapsed))` & `toggle_fold(line)`.
- `set_git(line, Some(GitMarker::Added | Modified | Deleted))` & `raise_diagnostic(line, Severity)`.

---

## Minimap

Peta mini kode sumber di sisi kanan editor untuk melihat struktur file secara menyeluruh dan melompat cepat ke baris tujuan dengan klik atau gulir.

![Pratinjau Minimap](../previews/minimap.png)

```rust
use nyawit_components::editor_advanced::Minimap;

let mut minimap = Minimap::new(120, 24);
minimap.set_viewport(30, 24);
let target_baris = minimap.click_row(12);
assert!(target_baris.unwrap_or(0) > 0);

let _rect = minimap.viewport_rect();
```

**Kustomisasi & API:**
- `set_viewport(first_line, visible_lines)` — menyinkronkan posisi bingkai viewport pada minimap.
- `click_row(row)` & `line_for_y(y_px, height_px)` — mengonversi posisi klik pada minimap ke indeks baris target.

---

## InlineDiagnostics

Kumpulan pesan diagnostik sebaris yang dapat ditempel langsung di ujung baris bermasalah, terurut rapi per baris dan tingkat keparahan.

![Pratinjau InlineDiagnostics](../previews/inline-diagnostics.png)

```rust
use nyawit_components::editor_advanced::{Diagnostic, InlineDiagnostics, Severity};

let mut diag = InlineDiagnostics::new();
diag.add(Diagnostic::new(
    12,
    Severity::Error,
    "tipe tidak cocok: mengharapkan `u32`",
));
diag.add(Diagnostic::new(
    5,
    Severity::Warning,
    "variabel tidak pernah dibaca",
));
assert_eq!(diag.for_line(12).len(), 1);
assert_eq!(diag.affected_lines(), vec![5, 12]);
```

**Kustomisasi & API:**
- `Diagnostic::new(line, Severity, message)` — mendefinisikan satu isu kode.
- `for_line(line)`, `display_for_line(line)`, `summary()`, `affected_lines()`.

---

## CompletionPopup

Popup pelengkapan otomatis (*autocomplete*) dengan pemfilteran inkremental berbasis prefiks, ikon `CompletionKind`, navigasi pilih, dan ekstraksi teks sisipan.

![Pratinjau CompletionPopup](../previews/completion-popup.png)

```rust
use nyawit_components::editor_advanced::{CompletionItem, CompletionKind, CompletionPopup};

let mut popup = CompletionPopup::new(vec![
    CompletionItem::new("println!", CompletionKind::Snippet),
    CompletionItem::new("EditorState", CompletionKind::Type),
    CompletionItem::new("ensure_cursor_visible", CompletionKind::Method),
]);
popup.open_with("ed");
popup.select_next();
let teks = popup.accept_insert_text();
assert!(teks.is_some());
```

**Kustomisasi & API:**
- `CompletionKind` — `Function`, `Method`, `Variable`, `Field`, `Keyword`, `Snippet`, `Module`, `Type`.
- `open_with(prefix)`, `set_query(q)`, `filtered_items()`, `select_next()`, `accept_insert_text()`.

---

## HoverPopup

Kartu dokumentasi atau tanda tangan tipe melayang saat kursor berhenti di atas simbol, dengan perhitungan posisi piksel agar tidak keluar dari viewport.

![Pratinjau HoverPopup](../previews/hover-popup.png)

```rust
use nyawit_components::editor_advanced::HoverPopup;

let mut hover = HoverPopup::new("Menyimpan buffer aktif beserta riwayat undo.")
    .with_title("fn EditorState::apply");
hover.show(12, 8);
assert!(hover.open);

let _posisi = hover.position_px(20.0, 8.5, 48.0, 400.0);
```

**Kustomisasi & API:**
- `with_title(...)`, `show(line, column)`, `placement_for_lines(...)`.
- `position_px(line_height, char_width, scroll_y, viewport_height)` — mengembalikan posisi aman di atas atau di bawah baris jangkar.

---

## FindReplaceBar

Bilah cari dan ganti teks di dalam editor lengkap dengan opsi peka huruf besar/kecil, kecocokan seluruh kata, regex, penghitung hasil (`1/3`), serta ganti satu atau semua. Mesin pencari aslinya adalah `nyawit_editor::FindState` (regex + ekspansi `$1`, satu langkah undo); komponen ini model tampilannya dan menerima hasil lewat `set_matches` seperti di showcase.

![Pratinjau FindReplaceBar](../previews/find-replace-bar.png)

```rust
use nyawit_components::editor_advanced::FindReplaceBar;

let teks = "let pohon = 10;\nlet pohon_baru = pohon + 5;";
let mut cari = FindReplaceBar::new();
cari.open(true);
cari.set_query("pohon");
cari.set_replacement("sawit");
cari.search(teks);
assert_eq!(cari.counter_label(), "1/3");

let (hasil, jumlah) = cari.replace_all(teks);
assert_eq!(jumlah, 3);
assert!(hasil.contains("let sawit = 10;"));
```

**Kustomisasi & API:**
- `open(with_replace: bool)` — membuka mode Cari saja atau Cari & Ganti.
- `toggle_case_sensitive()`, `toggle_whole_word()`, `next_match()`, `previous_match()`, `counter_label()`.
- `replace_current(text)` & `replace_all(text)` — mengembalikan `(teks_baru, jumlah_terganti)`.

---

## CodeEditor

Editor kode lengkap yang memadukan buffer Rope `nyawit-editor` (`EditorState`), pewarnaan sintaks `nyawit-editor-highlight`, tema `nyawit-editor-theme`, gutter lipat/diff/diagnostik, minimap interaktif, popup pelengkapan, bilah cari/ganti, dan status bar.

![Pratinjau CodeEditor](../previews/code-editor.png)

```rust
use nyawit_editor::{Action, EditorState, Language, Position, Selection, Theme};

let mut state = EditorState::with_text(
    "fn main() {\n    let salam = \"Halo Nyawit\";\n    println!(\"{salam}\");\n}\n",
    Language::Rust,
);
state.set_theme(Theme::hutan_malam());
state.set_selection(Selection::new(20, 25));
assert_eq!(state.selected_text(), "salam");

state.apply(Action::Insert("pesan".into()));
assert!(state.can_undo());

state.apply(Action::Undo);
assert_eq!(state.selected_text(), "salam");
assert_eq!(state.cursor_position(), Position::new(1, 13));
assert!(!state.highlights().is_empty());
```

**Kontrol & Pintasan di iced (`nyawit-components`):**
- **Seleksi Mouse Presisi**: klik & seret untuk menyeleksi teks lintas baris, klik-ganda pilih kata, klik-tiga pilih baris, dan `Shift+Klik` memperluas seleksi.
- **Sunting & Navigasi**: `Ctrl+C/X/V` papan klip, `Ctrl+/` komentar baris, `Ctrl+D` pilih kemunculan kata, `Ctrl+Shift+D/K` duplikat/hapus baris, `Ctrl+Z/Y` undo/redo, *smart Home*, *auto-indent*, dan *auto-closing pairs*.
- **Toolbar & Status Bar**: Cari/Ganti (`🔍` / `Ctrl+F`), Pelengkapan (`✨` / `Ctrl+Space`), nomor baris `Rel`, `Map` minimap, zoom `A−`/`A+`, `↶`/`↷`, Simpan (`💾` / `Ctrl+S`), pemilih bahasa, dan penghitung diagnostik klik-untuk-lompat.

---

## EditorChrome

Chrome editor siap pakai (opsional): merangkai `TabBar` berkas,
`Breadcrumb` simbol, `FindReplaceBar`, area editor host, dan
`EditorStatusBar` menjadi satu kolom. Host lama yang tidak
memakainya tidak berubah sama sekali.

```rust
use nyawit_components::editor_advanced::{EditorChrome, EditorStatusBar};
use nyawit_components::general::{Breadcrumb, BreadcrumbItem, Key};
use nyawit_components::{Tab, TabBar};

let mut tabs = TabBar::default();
tabs.add(Tab::new("main.rs"));
let breadcrumb = Breadcrumb::new(vec![BreadcrumbItem::new("main")]);
let mut chrome = EditorChrome::new(tabs, breadcrumb, EditorStatusBar::new(0, 0, "Rust"));
chrome.set_cursor(4, 8, "Rust");
chrome.find.open(false);
assert!(chrome.handle_key(Key::Escape));
assert!(!chrome.find.is_open());
```

**Kustomisasi & API:**
- `with_find(...)`, `show_tabs(bool)`, `show_breadcrumb(bool)`,
  `show_status(bool)`, `set_cursor(line, column, language)`.
- `view(theme, editor)` merangkai chrome mengelilingi element
  editor host; `view_component(theme, editor)` untuk host
  berpesan `ComponentEvent`.
- `handle_key(Key)`: diteruskan ke bilah cari bila terbuka
  (Escape menutupnya), selain itu ke tab bar.
- `Accessible::semantics()` dan `Styled` tersedia; `Styled::view`
  menggambar chrome tanpa area editor host.

## StickyScroll

Kepala scope/fungsi yang menempel di atas viewport saat dokumen
digulir, menjorok menurut kedalaman. Klik kepala melaporkan
`Selected("StickyScroll", baris_kepala)` agar host menggulir
kembali ke baris itu. `CodeEditor` juga punya sticky scroll
bawaan (`sticky_scroll(true)`); komponen ini untuk host yang
merangkai chrome-nya sendiri.

```rust
use nyawit_components::editor_advanced::{StickyScope, StickyScroll};

let scopes = vec![
    StickyScope::new(0, 40, "fn main()"),
    StickyScope::new(2, 20, "if siap"),
];
let mut sticky = StickyScroll::new();
sticky.update(&scopes, 10, 4);
assert_eq!(sticky.headers.len(), 2);
```

**Kustomisasi & API:**
- `update(scopes, scroll_line, max_headers)`, `is_empty()`.
- `Accessible::semantics()` menyebut kepala terdalam; `Styled`
  tersedia seperti komponen katalog lain.

## EditorStatusBar

Bilah status di kaki chrome: posisi kursor (Baris/Kolom berbasis
satu), bahasa dokumen, jumlah kursor, ringkasan diagnostik, dan
teks tambahan (mis. encoding).

```rust
use nyawit_components::editor_advanced::EditorStatusBar;

let status = EditorStatusBar::new(4, 8, "Rust");
assert_eq!(status.position_label(), "Baris 5, Kolom 9");
```

**Kustomisasi & API:**
- Field `line`, `column`, `language`, `selection_count`,
  `diagnostics`, `extra`.
- `Accessible::semantics()` dan `Styled` tersedia.
