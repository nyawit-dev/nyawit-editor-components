# Font terbundel

Folder ini tempat berkas font resmi yang disematkan `build.rs` crate
`nyawit-editor-theme`. Lisensi kedua font (SIL OFL 1.1) sudah ada di
sini: `LICENSE-Inter.txt` dan `LICENSE-JetBrainsMono.txt`.

## Status

Berkas `.ttf` resmi sudah terbundel di folder ini (diunduh 2026-12-29
dari rilis resmi di bawah), sehingga `bundled_fonts_available()`
mengembalikan `true` dan tema memakai Inter + JetBrains Mono secara
bawaan. Opsi font sistem tetap tersedia lewat
`Theme::with_system_fonts`.

## Berkas yang dibutuhkan

Dari rilis resmi Inter v4.1
(<https://github.com/rsms/inter/releases/download/v4.1/Inter-4.1.zip>,
folder `extras/ttf/` di dalam zip):

- `Inter-Regular.ttf`
- `Inter-Medium.ttf`
- `Inter-SemiBold.ttf`
- `Inter-Bold.ttf`
- `Inter-Italic.ttf`

Dari rilis resmi JetBrains Mono v2.304
(<https://github.com/JetBrains/JetBrainsMono/releases/download/v2.304/JetBrainsMono-2.304.zip>,
folder `fonts/ttf/` di dalam zip):

- `JetBrainsMono-Regular.ttf`
- `JetBrainsMono-Bold.ttf`
- `JetBrainsMono-Italic.ttf`

Nama berkas harus persis seperti di atas. Setelah ditaruh, catat
versi dan tanggal unduh di `docs/PROVENANCE.md`.
