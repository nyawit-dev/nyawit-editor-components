# Provenance

Repo ini berlisensi **GPL-3.0-or-later** atas pilihan pemilik Nyawit Dev (copyright Nyawit Dev).

Komponen dibangun **clean-room oleh Nyawit Dev sendiri**: katalog dan perilaku komponen UI editor modern ditiru dari pengamatan luar, tanpa menyalin kode Zed atau proyek GPL lain. Kode vendor Zed yang sempat masuk pada 2026-12-16 telah dihapus seluruhnya pada keputusan clean-room yang sama.

## Font terbundel

Tema bawaan memakai dua font berlisensi bebas **SIL Open Font License
1.1**, yang teks lisensinya ikut terbundel di
`crates/nyawit-editor-theme/assets/fonts/`:

- **Inter** (font UI) — The Inter Project Authors,
  <https://github.com/rsms/inter>, rilis resmi v4.1
  (`Inter-4.1.zip`, berkas `extras/ttf/Inter-{Regular,Medium,SemiBold,Bold,Italic}.ttf`).
  Lisensi: `LICENSE-Inter.txt`.
- **JetBrains Mono** (font mono) — The JetBrains Mono Project Authors,
  <https://github.com/JetBrains/JetBrainsMono>, rilis resmi v2.304 (`JetBrainsMono-2.304.zip`, berkas
  `fonts/ttf/JetBrainsMono-{Regular,Bold,Italic}.ttf`).
  Lisensi: `LICENSE-JetBrainsMono.txt`.

Kedua font **bukan** bagian dari lisensi GPL repo ini; keduanya tetap
di bawah SIL OFL 1.1 masing-masing, termasuk bila berkas `.ttf`-nya
ditaruh di `assets/fonts/` dan disematkan ke biner. Pengguna dapat
kembali ke font sistem lewat `Theme::with_system_fonts()`.

Status berkas: berkas `.ttf` resmi kedua font diunduh dari rilis
resmi di atas pada 2026-12-29 dan terbundel di
`crates/nyawit-editor-theme/assets/fonts/`.
