# Demo Terminal & Verifikasi Contoh Kode (`nyawit-editor-demo`)

Paket sampel berbasis terminal untuk mencoba `EditorState`, pewarnaan sintaks ANSI truecolor, serta memverifikasi seluruh contoh kode komponen pada dokumentasi.

## Perintah Yang Tersedia

```sh
# Jalankan editor interaktif di terminal
cargo run -p nyawit-editor-demo

# Buka berkas contoh tertentu
cargo run -p nyawit-editor-demo -- --file examples/demo/sample/contoh.rs

# Pemeriksaan headless cepat (untuk CI / smoke test)
cargo run -p nyawit-editor-demo -- --smoke

# Kompilasi & eksekusi seluruh 67 contoh kode komponen sekaligus
cargo run -p nyawit-editor-demo --bin docs_examples
```

## Berkas Penting

- [src/main.rs](src/main.rs) — loop input/render terminal truecolor untuk `EditorState`.
- [sample/contoh.rs](sample/contoh.rs) — skrip Rust sampel bawaan.
- [src/bin/docs_examples.rs](src/bin/docs_examples.rs) — pengujian terintegrasi compiler atas 67 contoh kode komponen (`contoh_label` sampai `contoh_code_editor`).
