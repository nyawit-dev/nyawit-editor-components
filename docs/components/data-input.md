# Komponen Data & masukan

Kelompok ini berisi 10 komponen. Semua komponen adalah model state/perilaku framework-agnostic bertema Hutan; adapter (GPUI/terminal) yang menggambarnya. Kustomisasi umum (ukuran, nada, tema) dijelaskan di [../kustomisasi.md](../kustomisasi.md).

## DataTable

![Preview DataTable](../previews/data-table.svg)

Tabel data terurut per kolom, arah berbalik saat diklik lagi.

```rust
let mut table = DataTable::default();
table.headers = vec!["Nama".into()];
table.rows = vec![vec!["b".into()], vec!["a".into()]];
table.sort_by(0);
```

**Kustomisasi:** ubah field publik pada struct-nya (mis. `size`, `tone`, `disabled` bila ada) sebelum diserahkan ke adapter; warna mengikuti token tema aktif Hutan Malam/Hutan Siang, bukan warna hardcode. Contoh di atas diverifikasi compiler di `examples/demo/src/bin/docs_examples.rs`.

## TextField

![Preview TextField](../previews/text-field.svg)

Masukan teks satu baris, mode rahasia, placeholder, error.

```rust
let mut field = TextField::new("cari…");
field.insert('a');
assert_eq!(field.display(), "a");
```

**Kustomisasi:** ubah field publik pada struct-nya (mis. `size`, `tone`, `disabled` bila ada) sebelum diserahkan ke adapter; warna mengikuti token tema aktif Hutan Malam/Hutan Siang, bukan warna hardcode. Contoh di atas diverifikasi compiler di `examples/demo/src/bin/docs_examples.rs`.

## ProgressBar

![Preview ProgressBar](../previews/progress-bar.svg)

Kemajuan tertentu/indeterminate, nilai terjepit 0..=1.

```rust
let mut progress = ProgressBar::new(0.6);
assert_eq!(progress.percent_text(), "60%");
```

**Kustomisasi:** ubah field publik pada struct-nya (mis. `size`, `tone`, `disabled` bila ada) sebelum diserahkan ke adapter; warna mengikuti token tema aktif Hutan Malam/Hutan Siang, bukan warna hardcode. Contoh di atas diverifikasi compiler di `examples/demo/src/bin/docs_examples.rs`.

## Spinner

![Preview Spinner](../previews/spinner.svg)

Indikator memuat berputar berbasis waktu.

```rust
let mut spinner = Spinner::new();
spinner.start();
spinner.tick(0.25);
```

**Kustomisasi:** ubah field publik pada struct-nya (mis. `size`, `tone`, `disabled` bila ada) sebelum diserahkan ke adapter; warna mengikuti token tema aktif Hutan Malam/Hutan Siang, bukan warna hardcode. Contoh di atas diverifikasi compiler di `examples/demo/src/bin/docs_examples.rs`.

## Slider

![Preview Slider](../previews/slider.svg)

Geser nilai dalam rentang dengan langkah dan keyboard.

```rust
let mut slider = Slider::new(25.0, 0.0, 100.0).with_step(5.0);
slider.increment();
```

**Kustomisasi:** ubah field publik pada struct-nya (mis. `size`, `tone`, `disabled` bila ada) sebelum diserahkan ke adapter; warna mengikuti token tema aktif Hutan Malam/Hutan Siang, bukan warna hardcode. Contoh di atas diverifikasi compiler di `examples/demo/src/bin/docs_examples.rs`.

## RadioGroup

![Preview RadioGroup](../previews/radio-group.svg)

Pilihan tunggal radio, navigasi keyboard.

```rust
let mut radio = RadioGroup::from_labels(["Kecil", "Besar"]);
radio.select(0);
```

**Kustomisasi:** ubah field publik pada struct-nya (mis. `size`, `tone`, `disabled` bila ada) sebelum diserahkan ke adapter; warna mengikuti token tema aktif Hutan Malam/Hutan Siang, bukan warna hardcode. Contoh di atas diverifikasi compiler di `examples/demo/src/bin/docs_examples.rs`.

## Accordion

![Preview Accordion](../previews/accordion.svg)

Panel lipat; satu atau banyak terbuka.

```rust
let mut accordion = Accordion::from_pairs([("Satu", "Isi satu"), ("Dua", "Isi dua")]);
accordion.expand(0);
```

**Kustomisasi:** ubah field publik pada struct-nya (mis. `size`, `tone`, `disabled` bila ada) sebelum diserahkan ke adapter; warna mengikuti token tema aktif Hutan Malam/Hutan Siang, bukan warna hardcode. Contoh di atas diverifikasi compiler di `examples/demo/src/bin/docs_examples.rs`.

## Splitter

![Preview Splitter](../previews/splitter.svg)

Pembagi panel yang bisa diseret dan di-collapse.

```rust
let mut splitter = Splitter::new(0.3);
assert!((splitter.first_size(100.0) - 30.0).abs() < 0.01);
```

**Kustomisasi:** ubah field publik pada struct-nya (mis. `size`, `tone`, `disabled` bila ada) sebelum diserahkan ke adapter; warna mengikuti token tema aktif Hutan Malam/Hutan Siang, bukan warna hardcode. Contoh di atas diverifikasi compiler di `examples/demo/src/bin/docs_examples.rs`.

## Thumbnail

![Preview Thumbnail](../previews/thumbnail.svg)

Gambar kecil terpilih dengan rasio dan keadaan muat.

```rust
let mut thumb = Thumbnail::new("foto.png", "Foto");
thumb.select();
```

**Kustomisasi:** ubah field publik pada struct-nya (mis. `size`, `tone`, `disabled` bila ada) sebelum diserahkan ke adapter; warna mengikuti token tema aktif Hutan Malam/Hutan Siang, bukan warna hardcode. Contoh di atas diverifikasi compiler di `examples/demo/src/bin/docs_examples.rs`.

## MarkdownPreview

![Preview MarkdownPreview](../previews/markdown-preview.svg)

Pratinjau Markdown: heading, tautan, gambar, hitung kata.

```rust
let preview = MarkdownPreview::new("# Judul\n\nIsi **tebal**.");
assert_eq!(preview.headings().len(), 1);
```

**Kustomisasi:** ubah field publik pada struct-nya (mis. `size`, `tone`, `disabled` bila ada) sebelum diserahkan ke adapter; warna mengikuti token tema aktif Hutan Malam/Hutan Siang, bukan warna hardcode. Contoh di atas diverifikasi compiler di `examples/demo/src/bin/docs_examples.rs`.
