# Komponen Kontrol

Kelompok ini berisi 6 komponen. Semua komponen adalah model state/perilaku framework-agnostic bertema Hutan; adapter (GPUI/terminal) yang menggambarnya. Kustomisasi umum (ukuran, nada, tema) dijelaskan di [../kustomisasi.md](../kustomisasi.md).

## Button

![Preview Button](../previews/button.svg)

Tombol teks dengan nada, ukuran, disabled, dan loading.

```rust
let mut button = Button::new("Simpan");
button.tone = Tone::Accent;
assert!(button.is_enabled());
```

**Kustomisasi:** ubah field publik pada struct-nya (mis. `size`, `tone`, `disabled` bila ada) sebelum diserahkan ke adapter; warna mengikuti token tema aktif Hutan Malam/Hutan Siang, bukan warna hardcode. Contoh di atas diverifikasi compiler di `examples/demo/src/bin/docs_examples.rs`.

## IconButton

![Preview IconButton](../previews/icon-button.svg)

Tombol ikon saja dengan tooltip opsional.

```rust
let mut button = IconButton::new("settings");
button.tooltip = Some("Pengaturan".into());
```

**Kustomisasi:** ubah field publik pada struct-nya (mis. `size`, `tone`, `disabled` bila ada) sebelum diserahkan ke adapter; warna mengikuti token tema aktif Hutan Malam/Hutan Siang, bukan warna hardcode. Contoh di atas diverifikasi compiler di `examples/demo/src/bin/docs_examples.rs`.

## Toggle

![Preview Toggle](../previews/toggle.svg)

Saklar on/off; flip menghormati disabled.

```rust
let mut toggle = Toggle::default();
assert!(toggle.flip());
```

**Kustomisasi:** ubah field publik pada struct-nya (mis. `size`, `tone`, `disabled` bila ada) sebelum diserahkan ke adapter; warna mengikuti token tema aktif Hutan Malam/Hutan Siang, bukan warna hardcode. Contoh di atas diverifikasi compiler di `examples/demo/src/bin/docs_examples.rs`.

## Switch

![Preview Switch](../previews/switch.svg)

Nama katalog untuk Toggle, perilaku identik.

```rust
let mut switch = Switch::default();
switch.flip();
```

**Kustomisasi:** ubah field publik pada struct-nya (mis. `size`, `tone`, `disabled` bila ada) sebelum diserahkan ke adapter; warna mengikuti token tema aktif Hutan Malam/Hutan Siang, bukan warna hardcode. Contoh di atas diverifikasi compiler di `examples/demo/src/bin/docs_examples.rs`.

## Checkbox

![Preview Checkbox](../previews/checkbox.svg)

Kotak centang dengan keadaan indeterminate.

```rust
let mut checkbox = Checkbox::new("Setuju");
checkbox.toggle();
```

**Kustomisasi:** ubah field publik pada struct-nya (mis. `size`, `tone`, `disabled` bila ada) sebelum diserahkan ke adapter; warna mengikuti token tema aktif Hutan Malam/Hutan Siang, bukan warna hardcode. Contoh di atas diverifikasi compiler di `examples/demo/src/bin/docs_examples.rs`.

## Tooltip

![Preview Tooltip](../previews/tooltip.svg)

Petunjuk melayang dengan jeda tampil.

```rust
let mut tooltip = Tooltip::new("Simpan berkas");
tooltip.delay_ms = 300;
```

**Kustomisasi:** ubah field publik pada struct-nya (mis. `size`, `tone`, `disabled` bila ada) sebelum diserahkan ke adapter; warna mengikuti token tema aktif Hutan Malam/Hutan Siang, bukan warna hardcode. Contoh di atas diverifikasi compiler di `examples/demo/src/bin/docs_examples.rs`.
