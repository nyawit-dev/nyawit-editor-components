# Komponen Tambahan

Delapan komponen katalog di modul `extra`: pilihan terpadu, masukan
angka dan warna, rentang nilai, tombol belah/grup, menu FAB, dan
lembar sisi. Semuanya menyimpan state + logika di struct, menggambar
diri lewat `view(&self, theme)`, mendukung keyboard lewat
`handle_key(Key)`, keterangan aksesibel lewat trait `Accessible`
(`semantics()`/`accessible_label()`), dan kustomisasi per-instance
lewat `Styled` (`komponen.styled()...`). Contoh kode yang sama
tersedia di showcase lewat tombol `</>` pada kartu komponennya.

---

## Select

Dropdown terpadu (alias `DropDown`): label, placeholder, opsi yang
bisa nonaktif, sorotan keyboard, dan keadaan terbuka/tertutup.

```rust
use nyawit_components::extra::{Select, SelectOption};
use nyawit_components::general::Key;

let mut tema = Select::new(
    "Tema",
    vec![
        SelectOption::new("Hutan Malam"),
        SelectOption::new("Hutan Siang"),
    ],
);
assert!(tema.handle_key(Key::Down));
assert!(tema.handle_key(Key::Down));
assert!(tema.handle_key(Key::Enter));
assert_eq!(tema.display_text(), "Hutan Siang");
```

**Kustomisasi & API:**
- `SelectOption::new(...)`, `.disabled()`, `.with_value(...)`.
- `open_menu()`, `close_menu()`, `toggle_open()`, `select(idx)`,
  `select_highlighted()`, `selected_option()`, `display_text()`,
  `handle_key(Key)` (panah, Home/End, Enter, Escape).
- Field `disabled` dan `focused` (cincin fokus) dihormati view.

---

## NumberInput

Masukan angka dengan tombol langkah naik/turun, batas min/max,
teks yang bisa diketik (format Indonesia `1.250,5` diterima), dan
pesan galat saat teks tidak sah.

```rust
use nyawit_components::extra::NumberInput;

let mut jumlah = NumberInput::new("Jumlah pohon", 10.0, 0.0, 1_000.0).with_step(5.0);
jumlah.set_text("1.250,5");
assert!(jumlah.commit_text());
assert_eq!(jumlah.value, 1_000.0);
```

**Kustomisasi & API:**
- `with_step(...)`, `increment()`, `decrement()`, `set_value(...)`,
  `set_text(...)`, `commit_text()`, `revert_text()`, `value_text()`.
- `handle_key(Key)`: panah atas/bawah melangkah, Escape membatalkan
  suntingan teks. Field `error`, `disabled`, `focused`.

---

## ColorPicker

Pemilih warna: swatch bawaan, masukan hex (`#RRGGBB`), dan model
HSV untuk penggeser rona/jenuh/nilai.

```rust
use nyawit_components::extra::ColorPicker;
use nyawit_editor_theme::Color;

let mut aksen = ColorPicker::new("Warna aksen", Color::rgb(0x2E, 0x7D, 0x32));
aksen.set_hex_text("#FFCA28");
assert!(aksen.commit_hex());
assert_eq!(aksen.color, Color::rgb(0xFF, 0xCA, 0x28));
```

**Kustomisasi & API:**
- `set_color(...)`, `select_swatch(idx)`, `set_hex_text(...)`,
  `commit_hex()`, `hsv()`, `set_hsv(...)`, `toggle_open()`.
- `handle_key(Key)`: Escape menutup panel. Field `error` untuk hex
  tidak sah, `disabled`, `focused`.

---

## RangeSlider

Penggeser dua ibu jari (bawah/atas) dalam satu rentang, dengan
langkah snap dan perpindahan ibu jari lewat Tab.

```rust
use nyawit_components::extra::RangeSlider;
use nyawit_components::general::Key;

let mut harga = RangeSlider::new("Harga", 20.0, 80.0, 0.0, 100.0).with_step(5.0);
assert!(harga.handle_key(Key::Right));
assert!(harga.handle_key(Key::Tab));
assert!(harga.handle_key(Key::Left));
assert_eq!((harga.low, harga.high), (25.0, 75.0));
```

**Kustomisasi & API:**
- `with_step(...)`, `set_low(...)`, `set_high(...)`, `nudge(...)`,
  `switch_thumb()`, `contains(...)`, `span()`.
- `handle_key(Key)`: panah menggeser ibu jari aktif, Tab berpindah
  ibu jari, Home/End ke ujung. Field `disabled`, `focused`.

---

## SplitButton

Tombol utama plus chevron yang membuka menu aksi terkait.

```rust
use nyawit_components::extra::{MenuAction, SplitButton};
use nyawit_components::general::Key;

let mut simpan = SplitButton::new(
    "Simpan",
    vec![MenuAction::new("Simpan sebagai…"), MenuAction::new("Ekspor")],
);
assert!(simpan.handle_key(Key::Down));
assert!(simpan.open);
assert!(simpan.handle_key(Key::Escape));
assert!(!simpan.open);
```

**Kustomisasi & API:**
- `MenuAction::new(...)`, `MenuAction::with_icon(icon, label)`, `.disabled()`.
- `open_menu()`, `close_menu()`, `toggle_open()`,
  `select_action(idx)`, `handle_key(Key)` (panah, Enter, Escape).
- Field `tone`, `disabled`, `focused`.

---

## ButtonGroup

Grup tombol pilihan tunggal mendatar/tegak dengan fokus bergerak
(roving) mengikuti panah.

```rust
use nyawit_components::extra::{ButtonGroup, MenuAction};
use nyawit_components::general::Key;

let mut rata = ButtonGroup::new(
    "Rata teks",
    vec![
        MenuAction::new("Kiri"),
        MenuAction::new("Tengah"),
        MenuAction::new("Kanan"),
    ],
);
assert!(rata.handle_key(Key::Right));
assert!(rata.handle_key(Key::Enter));
assert_eq!(rata.selected, Some(1));
```

**Kustomisasi & API:**
- `select(idx)`, `focus_next()`, `focus_previous()`,
  `handle_key(Key)` (panah sesuai orientasi, Home/End, Enter/Space).
- Field `orientation`, `disabled`, `focused`.

---

## FabMenu

FAB yang membuka daftar aksi melayang di atasnya.

```rust
use nyawit_components::extra::{FabMenu, MenuAction};
use nyawit_components::general::Key;

let mut buat = FabMenu::new(
    "Buat baru",
    vec![MenuAction::new("Berkas"), MenuAction::new("Folder")],
);
assert!(buat.handle_key(Key::Enter));
assert!(buat.open);
assert!(buat.handle_key(Key::Escape));
assert!(!buat.open);
```

**Kustomisasi & API:**
- `toggle_open()`, `close()`, `select_action(idx)`,
  `handle_key(Key)` (Enter/Space membuka, panah memilih, Escape
  menutup). Field `icon`, `disabled`, `focused`.

---

## SideSheet

Lembar sisi (kiri/kanan) berisi judul dan isi, bisa ditutup
dengan tombol × atau Escape.

```rust
use nyawit_components::extra::SideSheet;
use nyawit_components::general::Key;

let mut detail = SideSheet::new("Detail berkas", "lib.rs — 2.776 baris");
assert!(detail.open);
assert!(detail.handle_key(Key::Escape));
assert!(!detail.open);
detail.show();
```

**Kustomisasi & API:**
- `show()`, `dismiss()`, `handle_key(Key)` (Escape menutup).
- Field `side` (`SheetSide::Left`/`Right`), `width`, `dismissible`,
  `focused`.
