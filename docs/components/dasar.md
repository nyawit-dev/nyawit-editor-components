# Komponen Dasar

Kelompok ini berisi 5 komponen. Semua komponen adalah model state/perilaku framework-agnostic bertema Hutan; adapter (GPUI/terminal) yang menggambarnya. Kustomisasi umum (ukuran, nada, tema) dijelaskan di [../kustomisasi.md](../kustomisasi.md).

## Label

![Preview Label](../previews/label.svg)

Teks statis dengan ukuran, nada, dan mode redup.

```rust
let mut label = Label::new("Judul proyek");
label.size = Size::Large;
label.tone = Tone::Accent;
```

**Kustomisasi:** ubah field publik pada struct-nya (mis. `size`, `tone`, `disabled` bila ada) sebelum diserahkan ke adapter; warna mengikuti token tema aktif Hutan Malam/Hutan Siang, bukan warna hardcode. Contoh di atas diverifikasi compiler di `examples/demo/src/bin/docs_examples.rs`.

## Icon

![Preview Icon](../previews/icon.svg)

Ikon bernama; adapter memetakan nama ke aset ikonnya.

```rust
let icon = Icon::new("folder");
```

**Kustomisasi:** ubah field publik pada struct-nya (mis. `size`, `tone`, `disabled` bila ada) sebelum diserahkan ke adapter; warna mengikuti token tema aktif Hutan Malam/Hutan Siang, bukan warna hardcode. Contoh di atas diverifikasi compiler di `examples/demo/src/bin/docs_examples.rs`.

## Divider

![Preview Divider](../previews/divider.svg)

Garis pemisah horizontal atau vertikal.

```rust
let divider = Divider::horizontal();
let vertical = Divider::vertical();
```

**Kustomisasi:** ubah field publik pada struct-nya (mis. `size`, `tone`, `disabled` bila ada) sebelum diserahkan ke adapter; warna mengikuti token tema aktif Hutan Malam/Hutan Siang, bukan warna hardcode. Contoh di atas diverifikasi compiler di `examples/demo/src/bin/docs_examples.rs`.

## Avatar

![Preview Avatar](../previews/avatar.svg)

Avatar pengguna dengan inisial otomatis dari nama.

```rust
let avatar = Avatar::new("Ringga Mungo");
assert_eq!(avatar.initials(), "RM");
```

**Kustomisasi:** ubah field publik pada struct-nya (mis. `size`, `tone`, `disabled` bila ada) sebelum diserahkan ke adapter; warna mengikuti token tema aktif Hutan Malam/Hutan Siang, bukan warna hardcode. Contoh di atas diverifikasi compiler di `examples/demo/src/bin/docs_examples.rs`.

## Chip

![Preview Chip](../previews/chip.svg)

Label kecil berbentuk pil untuk tag/filter, bisa dihapus.

```rust
let mut chip = Chip::new("rust");
chip.tone = Tone::Accent;
chip.removable = true;
```

**Kustomisasi:** ubah field publik pada struct-nya (mis. `size`, `tone`, `disabled` bila ada) sebelum diserahkan ke adapter; warna mengikuti token tema aktif Hutan Malam/Hutan Siang, bukan warna hardcode. Contoh di atas diverifikasi compiler di `examples/demo/src/bin/docs_examples.rs`.
