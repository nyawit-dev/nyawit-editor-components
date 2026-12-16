# Material Design 3

Komponen tambahan mengikuti spesifikasi Material Design 3 (referensi: [sumber-figma.md](../design-references/sumber-figma.md)), diimplementasikan clean-room di `nyawit_components::material3` dengan warna token tema Hutan Malam/Siang. Komponen lama katalog tidak diubah; kelompok ini hanya menambah yang sebelumnya belum ada.

## Badge

Lencana titik/angka (maks 999+) untuk menandai notifikasi pada ikon atau item navigasi.

```rust
use nyawit_components::material3::Badge;

let titik = Badge::dot();
let angka = Badge::count(24);
let penuh = Badge::count(1500);
assert!(titik.is_dot());
assert_eq!(angka.label().as_deref(), Some("24"));
assert_eq!(penuh.label().as_deref(), Some("999+"));
```

## Fab

Floating Action Button: tombol aksi utama melayang, ukuran Small/Medium/Large.

```rust
use nyawit_components::material3::{Fab, FabSize};

let mut fab = Fab::new("+");
fab.size = FabSize::Large;
assert_eq!(fab.size.diameter(), 96.0);
```

## ExtendedFab

FAB memanjang dengan label teks; bisa diciutkan menjadi FAB biasa.

```rust
use nyawit_components::material3::ExtendedFab;

let mut fab = ExtendedFab::new("Tulis").with_icon("✎");
assert!(fab.expanded);
assert!(!fab.toggle_expanded());
```

## Card

Kartu konten Elevated/Filled/Outlined dengan header, isi, dan baris aksi.

```rust
use nyawit_components::material3::{Card, CardVariant};

let mut kartu = Card::new("Hutan Nyawit", "Ringkasan kondisi hutan hari ini.");
kartu.variant = CardVariant::Outlined;
kartu.actions = vec!["Bagikan".into(), "Jelajahi".into()];
assert_eq!(kartu.actions.len(), 2);
```

## NavigationBar

Bilah navigasi bawah: ikon + label dengan indikator pill pada tujuan terpilih.

```rust
use nyawit_components::material3::{Badge, NavigationBar, NavigationItem};

let mut bar = NavigationBar::new(vec![
    NavigationItem::new("⌂", "Beranda"),
    NavigationItem::new("✉", "Pesan").with_badge(Badge::count(3)),
]);
assert!(bar.select(1));
assert_eq!(bar.selected_item().unwrap().label, "Pesan");
```

## NavigationRail

Rel navigasi tegak untuk layar lebar: ikon + label + indikator pill.

```rust
use nyawit_components::material3::{NavigationItem, NavigationRail};

let mut rail = NavigationRail::new(vec![
    NavigationItem::new("⌂", "Beranda"),
    NavigationItem::new("⌕", "Cari"),
]);
assert!(rail.select(1));
```

## NavigationDrawer

Laci navigasi samping dengan judul, item pill penuh, dan badge.

```rust
use nyawit_components::material3::{Badge, NavigationDrawer, NavigationItem};

let mut drawer = NavigationDrawer::new(vec![
    NavigationItem::new("✉", "Kotak masuk").with_badge(Badge::count(24)),
    NavigationItem::new("➤", "Terkirim"),
]);
drawer.title = Some("Surat".into());
drawer.open = true;
assert!(drawer.select(1));
```

## TopAppBar

Bilah aplikasi atas Small/Medium/Large/CenterAligned dengan aksi.

```rust
use nyawit_components::material3::{TopAppBar, TopAppBarVariant};

let mut bar = TopAppBar::new("Hutan Nyawit");
bar.variant = TopAppBarVariant::Large;
bar.actions = vec!["⌕".into(), "⋮".into()];
assert_eq!(bar.variant.height(), 152.0);
```

## BottomAppBar

Bilah aplikasi bawah dengan aksi dan FAB opsional.

```rust
use nyawit_components::material3::BottomAppBar;

let mut bar = BottomAppBar::new(vec!["☰".into(), "⌕".into(), "★".into()]);
bar.fab_icon = Some("+".into());
assert_eq!(bar.height(), 80.0);
```

## SearchBar

Bilah pencarian pill tinggi 56 dengan kueri dan tombol bersihkan.

```rust
use nyawit_components::material3::SearchBar;

let mut cari = SearchBar::new("Cari di Nyawit");
cari.set_query("sawit");
assert_eq!(cari.query, "sawit");
cari.clear();
assert!(cari.query.is_empty());
```

## SearchView

Tampilan pencarian aktif dengan daftar saran tersaring dari kueri.

```rust
use nyawit_components::material3::SearchView;

let mut view = SearchView::new("Cari", vec!["sawit".into(), "sagu".into(), "hutan".into()]);
view.activate();
view.bar.set_query("sa");
assert_eq!(view.filtered().len(), 2);
```

## Dialog

Dialog Basic/FullScreen dengan ikon, judul, isi, dan aksi konfirmasi/batal.

```rust
use nyawit_components::material3::Dialog;

let mut dialog = Dialog::basic("Hapus berkas?", "Tindakan ini tidak bisa diurungkan.");
dialog.open = true;
dialog.confirm();
assert!(!dialog.open);
```

## BottomSheet

Lembar bawah modal dengan drag handle dan fraksi ekspansi.

```rust
use nyawit_components::material3::BottomSheet;

let mut sheet = BottomSheet::new("Pilihan berbagi");
sheet.set_fraction(0.5);
assert!(sheet.open);
sheet.dismiss();
assert!(!sheet.open);
```

## Snackbar

Pesan singkat sementara dengan aksi (mis. Urungkan) lewat SnackbarHost.

```rust
use nyawit_components::material3::{Snackbar, SnackbarHost};

let mut host = SnackbarHost::default();
host.show(Snackbar::new("Berkas dihapus").with_action("Urungkan"));
assert!(host.current.is_some());
host.dismiss_current();
assert!(host.current.is_none());
```

## DatePicker

Pemilih tanggal kalender bulanan (kabisat benar) dengan nama bulan Indonesia.

```rust
use nyawit_components::material3::DatePicker;

let mut tanggal = DatePicker::new(2026, 12);
assert_eq!(tanggal.days_in_month(), 31);
assert!(tanggal.select_day(16));
assert_eq!(tanggal.selected_text().as_deref(), Some("16 Desember 2026"));
```

## TimePicker

Pemilih waktu 24/12 jam dengan sudut dial jam dan menit.

```rust
use nyawit_components::material3::TimePicker;

let mut waktu = TimePicker::new(22, 45);
waktu.add_minutes(30);
assert_eq!(waktu.text(), "23:15");
```

## Carousel

Korsel item horizontal dengan navigasi sebelum/sesudah.

```rust
use nyawit_components::material3::{Carousel, CarouselItem};

let mut carousel = Carousel::new(vec![
    CarouselItem::new("Hutan hujan"),
    CarouselItem::new("Sungai"),
]);
assert_eq!(carousel.next_item(), 1);
assert_eq!(carousel.current().unwrap().title, "Sungai");
```

## ProgressIndicator

Indikator kemajuan Linear/Circular, determinate atau indeterminate.

```rust
use nyawit_components::material3::ProgressIndicator;

let linear = ProgressIndicator::linear(0.7);
let circular = ProgressIndicator::circular(0.25);
assert_eq!(linear.fraction(), 0.7);
assert_eq!(circular.fraction(), 0.25);
```

> Preview PNG kelompok ini (`docs/previews/badge.png` s.d. `progress-indicator.png`) adalah mockup bertema Hutan yang digambar sendiri, bukan tangkapan layar, karena lingkungan build headless tidak bisa mengambil tangkapan jendela showcase. Bentuk aslinya lihat langsung lewat `cargo run -p nyawit-showcase` seksi "Material Design 3".
