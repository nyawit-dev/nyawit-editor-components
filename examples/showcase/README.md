# Showcase Sampel (`nyawit-showcase`)

Aplikasi contoh native GPUI yang menampilkan seluruh **67 komponen Nyawit** (interaktif) bersama **CodeEditor** bertema **Hutan Malam / Hutan Siang**.

## Menjalankan Showcase

```sh
cargo run -p nyawit-showcase
```

Di dalam jendela showcase:
- **Coba interaksi langsung**: klik tombol, toggle, switch, checkbox, tab bar, tree view, slider, radio group, accordion, tabel, popup pelengkapan, gutter, dan ketik/seleksi di editor kanan.
- **Lihat contoh kode Rust komponen**: klik badge **`</>`** di pojok kanan atas kartu komponen mana pun (atau di bilah header `CodeEditor`) untuk langsung memuat contoh kode Rust komponen tersebut ke tab `contoh.rs` lengkap dengan *syntax highlighting*.
- **Ganti tema**: klik `☀ Hutan Siang` / `🌙 Hutan Malam` di bilah atas atau saklar `Switch`.

## Melihat Contoh Kode lewat Terminal

```sh
# Daftar semua 67 komponen
cargo run -p nyawit-showcase -- --list

# Cetak contoh kode Rust untuk komponen tertentu
cargo run -p nyawit-showcase -- --contoh Button
cargo run -p nyawit-showcase -- --contoh CodeEditor

# Jalankan seluruh 67 contoh terverifikasi sekaligus
cargo run -p nyawit-editor-demo --bin docs_examples
```
