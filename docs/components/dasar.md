# Komponen Dasar

Lima komponen fondasi tampilan bertema **Hutan** (`nyawit-editor-theme`), siap dipakai secara framework-agnostic maupun dirender native melalui `nyawit-editor-gpui`. Semua contoh di halaman ini diverifikasi compiler lewat [docs_examples.rs](../../examples/demo/src/bin/docs_examples.rs).

---

## Label

Teks antarmuka dengan pilihan ukuran (`Size`) dan nada warna semantik (`Tone`), serta opsi `muted` untuk teks sekunder.

![Pratinjau Label](../previews/label.png)

```rust
use nyawit_components::{Label, Size, Tone};

let judul = Label {
    text: "Nyawit Editor".into(),
    size: Size::Large,
    tone: Tone::Success,
    muted: false,
};
let catatan = Label {
    text: "Terakhir disimpan 2 menit lalu".into(),
    size: Size::Small,
    tone: Tone::Neutral,
    muted: true,
};
assert_eq!(judul.text, "Nyawit Editor");
assert!(catatan.muted);
```

**Kustomisasi & API:**
- `text: String` — isi teks yang ditampilkan (atau bangun cepat lewat `Label::new("...")`).
- `size: Size` — `Small`, `Medium`, atau `Large`.
- `tone: Tone` — `Neutral`, `Accent`, `Success`, `Warning`, atau `Danger`.
- `muted: bool` — menurunkan kontras teks untuk subjudul atau metadata.

---

## Icon

Penanda visual berbasis nama ikon yang konsisten ukurannya dengan komponen kontrol.

![Pratinjau Icon](../previews/icon.png)

```rust
use nyawit_components::{Icon, Size};

let ikon_cari = Icon {
    name: "search".into(),
    size: Size::Medium,
};
let ikon_peringatan = Icon {
    name: "warning".into(),
    size: Size::Small,
};
assert_eq!(ikon_cari.name, "search");
assert_eq!(ikon_peringatan.size, Size::Small);
```

**Kustomisasi & API:**
- `name: String` — pengenal simbol ikon (mis. `"search"`, `"warning"`, `"folder"`, `"git"`).
- `size: Size` — `Small`, `Medium`, `Large`.

---

## Divider

Garis pemisah tipis antara kelompok kontrol atau panel editor, tersedia dalam orientasi datar maupun tegak.

![Pratinjau Divider](../previews/divider.png)

```rust
use nyawit_components::Divider;

let pemisah_datar = Divider::horizontal();
let pemisah_tegak = Divider::vertical();
assert_ne!(pemisah_datar, pemisah_tegak);
```

**Kustomisasi & API:**
- Konstruktor: `Divider::horizontal()` untuk pemisah baris/seksi, `Divider::vertical()` untuk pemisah antar tombol toolbar.

---

## Avatar

Lingkaran identitas pengguna yang otomatis mengekstrak inisial satu atau dua huruf dari nama lengkap.

![Pratinjau Avatar](../previews/avatar.png)

```rust
use nyawit_components::Avatar;

let sari = Avatar::new("Sari Kusuma");
let adi = Avatar::new("Adi");
assert_eq!(sari.initials(), "SK");
assert_eq!(adi.initials(), "A");
```

**Kustomisasi & API:**
- `name: String` — nama tampilan pengguna.
- `initials() -> String` — mengembalikan 2 huruf awal kata pertama dan terakhir (atau 1 huruf bila hanya satu kata).

---

## Chip

Tag atau badge ringkas untuk menandai bahasa, status, atau filter aktif, lengkap dengan opsi tombol hapus.

![Pratinjau Chip](../previews/chip.png)

```rust
use nyawit_components::{Chip, Tone};

let tag = Chip {
    label: "Rust 2024".into(),
    tone: Tone::Accent,
    removable: true,
};
assert_eq!(tag.label, "Rust 2024");
assert!(tag.removable);
```

**Kustomisasi & API:**
- `label: String` — teks singkat di dalam chip.
- `tone: Tone` — nada warna latar dan garis tepi (`Neutral`, `Accent`, `Success`, `Warning`, `Danger`).
- `removable: bool` — menampilkan tombol `×` agar pengguna bisa melepas tag.
