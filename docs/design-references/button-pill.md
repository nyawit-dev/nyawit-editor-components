# Referensi desain Button (dari Tuan, 2026-12-16)

Dua SVG varian tombol pill yang diberikan Tuan di WhatsApp:

- Bentuk pill radius penuh, tinggi 40–44, lebar mengikuti konten
- Filled primary: latar biru #0375D2, teks putih
- Light surface: latar #E8E8E8, teks biru #0375D2, bayangan halus (drop shadow dy=1, blur 1.5, opacity 0.2)
- Disabled: latar abu-abu 12% (#0375D2 12% / #1F1F1F 12%), teks 38% opacity
- Varian ikon upload di kiri teks, stroke 2, round cap/join
- Label contoh: "Enabled" / "Disabled"
- Warna dipetakan ke token tema Hutan Malam/Siang saat implementasi; geometri dan keadaan mengikuti referensi

Status: dicatat, implementasi berjalan.

Varian tambahan (SVG ketiga):
- Tonal: latar #CBDCE5, teks/ikon #21323B
- Disabled sama: latar 12%, teks 38%

Varian tambahan (SVG keempat):
- Outlined: tanpa latar, border 1px #1C1616, teks/ikon biru #0375D2
- Outlined disabled: border 12% opacity, teks/ikon 38%
