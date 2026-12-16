# Komponen Kontrol

Enam komponen interaksi langsung yang dipakai di toolbar, dialog, maupun panel pengaturan. Semua contoh di bawah diverifikasi compiler lewat [docs_examples.rs](../../examples/demo/src/bin/docs_examples.rs).

---

## Button

Tombol pill radius penuh (tinggi 36/40/44) mengikuti referensi desain SVG: varian `Filled` primer `#0375D2` teks putih, `Surface` permukaan terang `#E8E8E8` teks primer dengan bayangan lembut, dan `Tonal` latar `#CBDCE5` teks `#21323B`, dan `Outlined` tanpa latar border 1px teks primer. Warna dipetakan ke token tema Hutan (`primary`, `on_primary`, `surface_variant`, `primary_container`, `on_primary_container`), jadi tema gelap/terang tetap konsisten. Keadaan nonaktif: latar foreground 12% alfa, teks 38% alfa.

![Pratinjau Button](../previews/button.png)

Versi vektor: [button.svg](../previews/button.svg).

```rust
use nyawit_components::{Button, ButtonState, Size};
use nyawit_editor_theme::Theme;

let theme = Theme::hutan_siang();
let simpan = Button::filled("Enabled");
let permukaan = Button::surface("Enabled");
let unggah = Button { size: Size::Large, ..Button::filled("Upload") }
    .with_leading_icon("upload");
let nonaktif = Button::filled("Disabled").disabled();
assert_eq!(simpan.style(&theme, ButtonState::Normal).background.to_hex(), "#0375D2");
assert!(permukaan.style(&theme, ButtonState::Normal).shadow);
assert_eq!(unggah.height(), 44.0);
assert!(!nonaktif.is_enabled());
```

**Kustomisasi & API:**
- `variant: ButtonVariant` — `Filled`, `Surface`, `Tonal`, `Outlined`; konstruktor `Button::filled/surface/tonal/outlined`.
- `leading_icon: Option<String>` — ikon di depan label, mis. `"upload"` (`.with_leading_icon(...)`).
- `size: Size` — `Small` 36, `Medium` 40, `Large` 44; radius selalu setengah tinggi.
- `style(&theme, ButtonState)` — resolusi warna/geometri untuk `Normal`/`Hover`/`Pressed`/`Disabled`.
- `disabled: bool` & `loading: bool` — keduanya menonaktifkan klik (`is_enabled()` mengembalikan `false`).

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
