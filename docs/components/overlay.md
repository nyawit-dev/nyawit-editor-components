# Komponen Overlay & pemberitahuan

Kelompok ini berisi 7 komponen. Semua komponen adalah model state/perilaku framework-agnostic bertema Hutan; adapter (GPUI/terminal) yang menggambarnya. Kustomisasi umum (ukuran, nada, tema) dijelaskan di [../kustomisasi.md](../kustomisasi.md).

## Dropdown

![Preview Dropdown](../previews/dropdown.svg)

Menu pilihan yang dibuka dari pemicu.

```rust
let mut dropdown = Dropdown::default();
dropdown.items = vec![MenuItem::new("Satu"), MenuItem::new("Dua")];
dropdown.show();
```

**Kustomisasi:** ubah field publik pada struct-nya (mis. `size`, `tone`, `disabled` bila ada) sebelum diserahkan ke adapter; warna mengikuti token tema aktif Hutan Malam/Hutan Siang, bukan warna hardcode. Contoh di atas diverifikasi compiler di `examples/demo/src/bin/docs_examples.rs`.

## ContextMenu

![Preview ContextMenu](../previews/context-menu.svg)

Menu klik kanan dengan shortcut dan separator.

```rust
let mut menu = ContextMenu::default();
menu.items = vec![MenuItem::new("Salin"), MenuItem::separator(), MenuItem::new("Tempel")];
menu.show();
```

**Kustomisasi:** ubah field publik pada struct-nya (mis. `size`, `tone`, `disabled` bila ada) sebelum diserahkan ke adapter; warna mengikuti token tema aktif Hutan Malam/Hutan Siang, bukan warna hardcode. Contoh di atas diverifikasi compiler di `examples/demo/src/bin/docs_examples.rs`.

## Popover

![Preview Popover](../previews/popover.svg)

Panel kecil melayang menempel pada pemicu.

```rust
let mut popover = Popover::new("Isi panel");
popover.title = Some("Info".into());
popover.open = true;
```

**Kustomisasi:** ubah field publik pada struct-nya (mis. `size`, `tone`, `disabled` bila ada) sebelum diserahkan ke adapter; warna mengikuti token tema aktif Hutan Malam/Hutan Siang, bukan warna hardcode. Contoh di atas diverifikasi compiler di `examples/demo/src/bin/docs_examples.rs`.

## Modal

![Preview Modal](../previews/modal.svg)

Dialog modal; bisa menolak ditutup bila tidak dismissible.

```rust
let mut modal = Modal::new("Konfirmasi", "Lanjutkan?");
assert!(modal.dismiss());
```

**Kustomisasi:** ubah field publik pada struct-nya (mis. `size`, `tone`, `disabled` bila ada) sebelum diserahkan ke adapter; warna mengikuti token tema aktif Hutan Malam/Hutan Siang, bukan warna hardcode. Contoh di atas diverifikasi compiler di `examples/demo/src/bin/docs_examples.rs`.

## Notification

![Preview Notification](../previews/notification.svg)

Toast sesaat dengan nada dan timeout.

```rust
let note = Notification::new("Tersimpan", "Berkas berhasil disimpan.");
```

**Kustomisasi:** ubah field publik pada struct-nya (mis. `size`, `tone`, `disabled` bila ada) sebelum diserahkan ke adapter; warna mengikuti token tema aktif Hutan Malam/Hutan Siang, bukan warna hardcode. Contoh di atas diverifikasi compiler di `examples/demo/src/bin/docs_examples.rs`.

## Banner

![Preview Banner](../previews/banner.svg)

Spanduk menetap sampai ditutup pengguna.

```rust
let mut banner = Banner::new("Ada pembaruan");
banner.tone = Tone::Warning;
banner.dismiss();
```

**Kustomisasi:** ubah field publik pada struct-nya (mis. `size`, `tone`, `disabled` bila ada) sebelum diserahkan ke adapter; warna mengikuti token tema aktif Hutan Malam/Hutan Siang, bukan warna hardcode. Contoh di atas diverifikasi compiler di `examples/demo/src/bin/docs_examples.rs`.

## Callout

![Preview Callout](../previews/callout.svg)

Kotak sorotan catatan/tips di dalam isi.

```rust
let mut callout = Callout::new("Gunakan Ctrl+K.");
callout.title = Some("Tips".into());
```

**Kustomisasi:** ubah field publik pada struct-nya (mis. `size`, `tone`, `disabled` bila ada) sebelum diserahkan ke adapter; warna mengikuti token tema aktif Hutan Malam/Hutan Siang, bukan warna hardcode. Contoh di atas diverifikasi compiler di `examples/demo/src/bin/docs_examples.rs`.
