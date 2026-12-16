# Komponen Overlay & Pemberitahuan

Tujuh komponen mengambang dan blok peringatan untuk menu aksi, dialog konfirmasi, notifikasi toast, serta catatan penting. Semua contoh diverifikasi compiler lewat [docs_examples.rs](../../examples/demo/src/bin/docs_examples.rs).

---

## Dropdown

Menu daftar pilihan yang dibuka dari tombol pemicu, mendukung separator, pintasan, dan navigasi sorotan keyboard.

![Pratinjau Dropdown](../previews/dropdown.png)

```rust
use nyawit_components::{Dropdown, MenuItem};

let mut menu = Dropdown {
    items: vec![
        MenuItem::new("Buka Berkas"),
        MenuItem::new("Simpan"),
        MenuItem::separator(),
        MenuItem::new("Tutup"),
    ],
    open: false,
    highlighted: 0,
};
menu.show();
menu.next();
assert!(menu.open);
assert_eq!(menu.highlighted_item().map(|i| i.label.as_str()), Some("Simpan"));
menu.dismiss();
assert!(!menu.open);
```

**Kustomisasi & API:**
- `MenuItem::new(...)` & `MenuItem::separator()` — menyusun isi menu (tiap item mendukung `shortcut`, `disabled`, dan `checked`).
- `show()`, `dismiss()`, `next()`, `previous()`, `highlighted_item()`.

---

## ContextMenu

Menu klik-kanan (berbagi model `Menu` dengan `Dropdown`) untuk aksi kontekstual di editor atau daftar berkas.

![Pratinjau ContextMenu](../previews/context-menu.png)

```rust
use nyawit_components::{ContextMenu, MenuItem};

let mut menu = ContextMenu {
    items: vec![
        MenuItem::new("Salin"),
        MenuItem::new("Potong"),
        MenuItem::separator(),
        MenuItem::new("Format Kode"),
    ],
    open: false,
    highlighted: 0,
};
menu.show();
menu.next();
assert_eq!(menu.highlighted_item().map(|i| i.label.as_str()), Some("Potong"));
```

**Kustomisasi & API:**
- Memakai API `Menu`: `open`, `highlighted`, `show()`, `dismiss()`, `next()`, `previous()`, dan `highlighted_item()` yang otomatis melompati `separator` atau item `disabled`.

---

## Popover

Panel informasi melayang di sekitar elemen pemicu, cocok untuk kartu pintasan atau ringkasan pengaturan cepat.

![Pratinjau Popover](../previews/popover.png)

```rust
use nyawit_components::Popover;

let pop = Popover {
    title: Some("Pintasan Editor".into()),
    body: "Tekan Ctrl+/ untuk komentar baris atau Ctrl+D untuk seleksi kata.".into(),
    open: true,
};
assert!(pop.open);
assert_eq!(pop.title.as_deref(), Some("Pintasan Editor"));
```

**Kustomisasi & API:**
- `title: Option<String>` — judul opsional di bagian atas panel.
- `body: String` & `open: bool` — konten utama serta status tampil/sembunyi.

---

## Modal

Dialog tengah layar lengkap dengan backdrop gelap serta kontrol penutupan aman (`dismissible`).

![Pratinjau Modal](../previews/modal.png)

```rust
use nyawit_components::Modal;

let mut modal = Modal {
    title: "Simpan Perubahan?".into(),
    body: "Berkas main.rs memiliki perubahan yang belum disimpan.".into(),
    dismissible: true,
    open: true,
};
assert!(modal.open);
modal.dismiss();
assert!(!modal.open);
```

**Kustomisasi & API:**
- `title: String`, `body: String`, `open: bool`.
- `dismissible: bool` — bila `false`, `dismiss()` tidak menutup paksa dialog konfirmasi kritis.

---

## Notification

Pemberitahuan singkat (*toast*) untuk melaporkan keberhasilan simpan, galat jaringan, atau selesainya proses build.

![Pratinjau Notification](../previews/notification.png)

```rust
use nyawit_components::{Notification, Tone};

let notif = Notification {
    title: "Berkas Tersimpan".into(),
    body: "Perubahan di main.rs berhasil ditulis ke disk.".into(),
    tone: Tone::Success,
    timeout_ms: Some(3_000),
};
assert_eq!(notif.tone, Tone::Success);
assert_eq!(notif.timeout_ms, Some(3_000));
```

**Kustomisasi & API:**
- `tone: Tone` — memberi aksen warna (`Success`, `Warning`, `Danger`, `Accent`, `Neutral`).
- `timeout_ms: Option<u32>` — durasi tutup otomatis (atau `None` agar tetap tampil hingga ditutup manual).

---

## Banner

Pita status penuh selebar panel untuk pengumuman penting (mis. mode *read-only* atau pembaruan tersedia).

![Pratinjau Banner](../previews/banner.png)

```rust
use nyawit_components::{Banner, Tone};

let mut banner = Banner {
    message: "Mode baca-saja aktif: sunting dinonaktifkan sementara.".into(),
    tone: Tone::Warning,
    dismissible: true,
    dismissed: false,
};
banner.dismiss();
assert!(banner.dismissed);
```

**Kustomisasi & API:**
- `message: String`, `tone: Tone`, `dismissible: bool`, `dismissed: bool`.
- `dismiss()` — menyembunyikan banner jika `dismissible == true`.

---

## Callout

Blok sorotan informasi di dalam dokumentasi, panel detail, atau inspektor untuk mempertegas catatan, tips, maupun peringatan.

![Pratinjau Callout](../previews/callout.png)

```rust
use nyawit_components::{Callout, Tone};

let callout = Callout {
    title: Some("Catatan Keamanan".into()),
    body: "Pastikan token akses tidak ikut di-commit ke repositori.".into(),
    tone: Tone::Accent,
};
assert_eq!(callout.tone, Tone::Accent);
```

**Kustomisasi & API:**
- `title: Option<String>` — kepala blok (opsional).
- `body: String` & `tone: Tone` — isi pesan dan garis aksen semantik di sisi kiri.
