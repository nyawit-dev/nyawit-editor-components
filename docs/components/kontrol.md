# Komponen Kontrol

Enam komponen interaksi langsung yang dipakai di toolbar, dialog, maupun panel pengaturan. Semua contoh di bawah diverifikasi compiler lewat [docs_examples.rs](../../examples/demo/src/bin/docs_examples.rs).

---

## Button

Tombol aksi utama dengan dukungan nada semantik (`Tone`), tiga ukuran (`Size`), status nonaktif, dan indikator muat (`loading`).

![Pratinjau Button](../previews/button.png)

```rust
use nyawit_components::{Button, Size, Tone};

let simpan = Button {
    label: "Simpan".into(),
    tone: Tone::Accent,
    size: Size::Medium,
    disabled: false,
    loading: false,
};
let proses = Button {
    loading: true,
    ..Button::new("Mengirim")
};
assert!(simpan.is_enabled());
assert!(!proses.is_enabled());
```

**Kustomisasi & API:**
- `tone: Tone` — `Neutral` (sekunder), `Accent` (aksi utama), `Success`, `Warning`, `Danger`.
- `size: Size` — `Small`, `Medium`, `Large`.
- `disabled: bool` & `loading: bool` — keduanya menonaktifkan klik saat aktif (`is_enabled()` mengembalikan `false`).

---

## IconButton

Tombol ringkas berbasis ikon yang cocok untuk bilah alat editor seperti cari, undo/redo, simpan, atau buka panel.

![Pratinjau IconButton](../previews/icon-button.png)

```rust
use nyawit_components::{IconButton, Size};

let tombol = IconButton {
    icon: "search".into(),
    tooltip: Some("Cari di berkas (Ctrl+F)".into()),
    size: Size::Small,
    disabled: false,
};
assert_eq!(tombol.icon, "search");
assert_eq!(tombol.tooltip.as_deref(), Some("Cari di berkas (Ctrl+F)"));
```

**Kustomisasi & API:**
- `icon: String` — nama/simbol ikon yang dirender di tengah tombol.
- `tooltip: Option<String>` — keterangan yang muncul saat kursor hover di atas tombol.
- `size: Size` & `disabled: bool` — mengatur dimensi tombol dan status aktif.

---

## Toggle

Saklar biner untuk mengaktifkan atau menonaktifkan pengaturan langsung (mis. *auto-save* atau nomor baris relatif).

![Pratinjau Toggle](../previews/toggle.png)

```rust
use nyawit_components::Toggle;

let mut simpan_otomatis = Toggle {
    on: false,
    disabled: false,
};
simpan_otomatis.flip();
assert!(simpan_otomatis.on);

let terkunci = Toggle {
    on: true,
    disabled: true,
};
assert!(terkunci.disabled);
```

**Kustomisasi & API:**
- `on: bool` & `disabled: bool` — keadaan saklar saat ini dan kunci interaksi.
- `flip()` — membalik nilai `on` jika `disabled == false`.

---

## Switch

Alias tipe untuk `Toggle` agar familier bagi pengembang yang membedakan saklar berlabel penuh di form pengaturan atau pengalih tema.

![Pratinjau Switch](../previews/switch.png)

```rust
use nyawit_components::Switch;

let mut mode_terang = Switch {
    on: false,
    disabled: false,
};
mode_terang.flip();
assert!(mode_terang.on);
```

**Kustomisasi & API:**
- Memakai struktur dan method yang sama persis dengan `Toggle` (`on`, `disabled`, `flip()`). Di showcase GPUI, `Switch` terhubung langsung ke pengalih tema **Hutan Malam / Hutan Siang**.

---

## Checkbox

Kotak centang tiga-keadaan (`checked`, tidak tercentang, dan `indeterminate`) dengan label opsional.

![Pratinjau Checkbox](../previews/checkbox.png)

```rust
use nyawit_components::Checkbox;

let mut pilih_semua = Checkbox {
    checked: false,
    indeterminate: true,
    disabled: false,
    label: Some("Tampilkan minimap".into()),
};
assert!(pilih_semua.indeterminate);
pilih_semua.toggle();
assert!(pilih_semua.checked);
assert!(!pilih_semua.indeterminate);

pilih_semua.set_indeterminate();
assert!(pilih_semua.indeterminate);
```

**Kustomisasi & API:**
- `checked: bool`, `indeterminate: bool`, `disabled: bool`, `label: Option<String>`.
- `toggle()` — mengubah `checked` dan otomatis menghapus tanda `indeterminate`.
- `set_indeterminate()` — masuk ke keadaan setengah-terpilih (mengosongkan `checked`).

---

## Tooltip

Petunjuk teks melayang dengan jeda kemunculan (*delay*) yang dapat diatur dalam milidetik.

![Pratinjau Tooltip](../previews/tooltip.png)

```rust
use nyawit_components::Tooltip;

let tip = Tooltip {
    text: "Jalankan test workspace (Ctrl+Shift+T)".into(),
    delay_ms: 400,
};
assert_eq!(tip.delay_ms, 400);
```

**Kustomisasi & API:**
- `text: String` — pesan ringkas + pintasan keyboard bila relevan.
- `delay_ms: u32` — waktu tunggu sebelum tooltip muncul saat pointer diam di atas elemen.
