# Komponen Data & Input

Sepuluh komponen untuk menampilkan data tabular, menerima masukan pengguna, mengukur progres, membagi tata letak panel, hingga merender dokumen Markdown. Semua contoh diverifikasi compiler lewat [docs_examples.rs](../../examples/demo/src/bin/docs_examples.rs).

---

## DataTable

Tabel terstruktur dengan pengurutan kolom bolak-balik (*ascending/descending*).

![Pratinjau DataTable](../previews/data-table.png)

```rust
use nyawit_components::DataTable;

let mut tabel = DataTable {
    headers: vec!["Berkas".into(), "Bahasa".into(), "Baris".into()],
    rows: vec![
        vec!["theme.rs".into(), "Rust".into(), "184".into()],
        vec!["main.rs".into(), "Rust".into(), "312".into()],
        vec!["Cargo.toml".into(), "TOML".into(), "41".into()],
    ],
    sort_column: None,
    ascending: true,
};
tabel.sort_by(0);
assert_eq!(tabel.rows[0][0], "Cargo.toml");
assert_eq!(tabel.sort_column, Some(0));
```

**Kustomisasi & API:**
- `headers: Vec<String>`, `rows: Vec<Vec<String>>`.
- `sort_by(column)` — mengurutkan kolom yang diklik secara menaik; mengklik kolom yang sama membalik `ascending`.

---

## TextField

Kolom input satu baris dengan *placeholder*, mode kata sandi (`secret`), status galat validasi, serta operasi penyuntingan teks.

![Pratinjau TextField](../previews/text-field.png)

```rust
use nyawit_components::TextField;

let mut input = TextField {
    value: String::new(),
    placeholder: "Cari simbol atau ketik perintah...".into(),
    secret: false,
    disabled: false,
    error: None,
};
input.set_value("EditorState");
assert_eq!(input.display(), "EditorState");

input.toggle_secret();
assert_eq!(input.display(), "•••••••••••");

input.clear();
assert_eq!(input.value, "");
```

**Kustomisasi & API:**
- `insert(s)`, `backspace()`, `set_value(s)`, `clear()`, `toggle_secret()`.
- `display()` — mengembalikan teks asli atau deretan `•` ketika `secret == true`.
- `error: Option<String>` — menampilkan pesan validasi merah di bawah kotak input.

---

## ProgressBar

Indikator capaian proses deterministik maupun *indeterminate* dengan pemformatan persentase otomatis.

![Pratinjau ProgressBar](../previews/progress-bar.png)

```rust
use nyawit_components::general::ProgressBar;

let mut prog = ProgressBar::new(0.25);
prog.advance(0.45);
assert_eq!(prog.percent_text(), "70%");

prog.complete();
assert_eq!(prog.percent_text(), "100%");
```

**Kustomisasi & API:**
- `ProgressBar::new(fraction)` atau `ProgressBar::indeterminate()`.
- `set_percent(p)`, `advance(delta)`, `complete()`, `reset()`, `percent_text()`.

---

## Spinner

Indikator putar beranimasi untuk proses latar belakang seperti indeksasi simbol atau sinkronisasi repositori.

![Pratinjau Spinner](../previews/spinner.png)

```rust
use nyawit_components::general::Spinner;

let mut spin = Spinner::new();
spin.start();
spin.tick(0.1);
spin.tick(0.1);
assert!(spin.running);
assert!(spin.fraction() > 0.0);

spin.stop();
assert!(!spin.running);
```

**Kustomisasi & API:**
- `start()`, `stop()`, `toggle()`.
- `tick(delta_seconds)` — memajukan `angle_degrees`; gunakan `fraction()` (`0.0..1.0`) untuk menggambar posisi jarum/busur putar.

---

## Slider

Penggeser nilai numerik dengan batas minimum/maksimum, kelipatan langkah (`with_step`), serta kontrol keyboard.

![Pratinjau Slider](../previews/slider.png)

```rust
use nyawit_components::general::{Key, Slider};

let mut ukuran_font = Slider::new(14.0, 10.0, 24.0).with_step(1.0);
ukuran_font.increment();
assert!((ukuran_font.value - 15.0).abs() < 1e-6);

ukuran_font.handle_key(Key::Home);
assert!((ukuran_font.value - 10.0).abs() < 1e-6);
```

**Kustomisasi & API:**
- `Slider::new(value, min, max).with_step(step)`.
- `increment()`, `decrement()`, `to_min()`, `to_max()`, `set_fraction(f)`, `handle_key(Key)`.

---

## RadioGroup

Kelompok pilihan tunggal dengan dukungan navigasi panah dan nilai string langsung.

![Pratinjau RadioGroup](../previews/radio-group.png)

```rust
use nyawit_components::general::{Key, RadioGroup};

let mut pilih_tema = RadioGroup::from_labels(["Hutan Malam", "Hutan Siang", "Kontras Tinggi"]);
pilih_tema.select(1);
assert_eq!(pilih_tema.selected_value(), Some("Hutan Siang"));

pilih_tema.handle_key(Key::Down);
assert_eq!(pilih_tema.selected, Some(2));
```

**Kustomisasi & API:**
- `from_labels([...])` atau `RadioGroup::new(options)`.
- `select(idx)`, `select_value("...")`, `select_next()`, `selected_value()`, `handle_key(Key::Up | Key::Down)`.

---

## Accordion

Daftar seksi konten yang dapat dibuka-tutup secara eksklusif maupun serempak.

![Pratinjau Accordion](../previews/accordion.png)

```rust
use nyawit_components::general::Accordion;

let mut akordeon = Accordion::from_pairs([
    ("Tampilan Editor", "Atur ukuran font, minimap, dan nomor baris relatif."),
    ("Pintasan Keyboard", "Ctrl+F cari, Ctrl+/ komentar, Ctrl+D seleksi kata."),
]);
akordeon.toggle(0);
assert!(akordeon.items[0].expanded);

akordeon.allow_multiple = true;
akordeon.expand_all();
assert!(akordeon.items.iter().all(|s| s.expanded));
```

**Kustomisasi & API:**
- `from_pairs([("judul", "isi"), ...])`.
- `allow_multiple: bool` — default `false` (hanya satu seksi terbuka); ubah ke `true` untuk mengizinkan beberapa seksi terbuka sekaligus.
- `expand(i)`, `collapse(i)`, `toggle(i)`, `expand_all()`, `collapse_all()`.

---

## Splitter

Pembagi panel horizontal atau vertikal dengan rasio terukur dan dukungan seret (*drag*) maupun geser keyboard.

![Pratinjau Splitter](../previews/splitter.png)

```rust
use nyawit_components::general::Splitter;

let mut pemisah = Splitter::new(0.55);
let kiri = pemisah.first_size(1200.0);
let kanan = pemisah.second_size(1200.0);
assert!(kiri > kanan);

pemisah.nudge(0.05);
assert!((pemisah.ratio - 0.60).abs() < 1e-4);
```

**Kustomisasi & API:**
- `Splitter::new(ratio)` (horizontal) atau `Splitter::vertical(ratio)`.
- `first_size(total_px)`, `second_size(total_px)`, `set_ratio(r)`, `nudge(delta)`, `begin_drag()`, `drag_to(pos, total)`, `end_drag()`.

---

## Thumbnail

Kartu pratinjau gambar ringkas dengan status seleksi dan ukuran sisi persegi yang konsisten.

![Pratinjau Thumbnail](../previews/thumbnail.png)

```rust
use nyawit_components::general::Thumbnail;

let mut thumb = Thumbnail::new("docs/previews/code-editor.png", "Pratinjau CodeEditor");
thumb.toggle_selected();
assert!(thumb.selected);
assert!(thumb.edge() > 0.0);
```

**Kustomisasi & API:**
- `Thumbnail::new(src, alt)` atau `Thumbnail::from_image(...)`.
- `select()`, `toggle_selected()`, `edge()`, `handle_key(Key)`.

---

## MarkdownPreview

Parser sekaligus penampil dokumen Markdown ringan yang mengekstrak heading, tautan, gambar, teks polos, dan jumlah kata.

![Pratinjau MarkdownPreview](../previews/markdown-preview.png)

```rust
use nyawit_components::general::MarkdownPreview;

let mut preview = MarkdownPreview::new(
    "# Panduan Nyawit\n\nGunakan `EditorState` dengan [tema Hutan](docs/README.md).",
);
assert_eq!(preview.headings().len(), 1);
assert_eq!(preview.links().len(), 1);
assert!(preview.word_count() >= 7);

preview.set_source("## Bagian Baru\nIsi ringkas");
assert_eq!(preview.headings()[0].0, 2);
```

**Kustomisasi & API:**
- `set_source(md)` — mengganti isi dokumen dan mem-parse ulang struktur heading & tautan.
- `headings()`, `links()`, `images()`, `word_count()`, `plain_text()`.
