# Komponen Navigasi

Delapan komponen untuk berpindah antar berkas, menjelajah pohon proyek, menggulir konten panjang, dan memilih sub-tampilan. Semua contoh diverifikasi compiler lewat [docs_examples.rs](../../examples/demo/src/bin/docs_examples.rs).

---

## Tab

Satu unit tab berkas lengkap dengan indikator perubahan yang belum disimpan (`dirty`) dan tombol tutup (`closable`).

![Pratinjau Tab](../previews/tab.png)

```rust
use nyawit_components::Tab;

let tab = Tab {
    title: "main.rs".into(),
    dirty: true,
    closable: true,
};
assert!(tab.dirty);
assert!(tab.closable);
```

**Kustomisasi & API:**
- `title: String` — nama berkas atau panel.
- `dirty: bool` — menampilkan titik penanda bahwa berkas belum disimpan.
- `closable: bool` — mengizinkan tombol tutup `×` muncul di sisi kanan tab.

---

## TabBar

Wadah deretan tab aktif dengan navigasi maju/mundur, penambahan tab baru, pengaktifan indeks, dan penutupan tab yang aman.

![Pratinjau TabBar](../previews/tab-bar.png)

```rust
use nyawit_components::{Tab, TabBar};

let mut bar = TabBar {
    tabs: vec![
        Tab::new("main.rs"),
        Tab {
            dirty: true,
            ..Tab::new("lib.rs")
        },
    ],
    active: 0,
};
bar.add(Tab::new("theme.rs"));
assert_eq!(bar.active, 2);

bar.activate_next();
assert_eq!(bar.active, 0);

bar.activate_previous();
assert_eq!(bar.active, 2);

bar.close(1);
assert_eq!(bar.tabs.len(), 2);
```

**Kustomisasi & API:**
- `add(tab)` — menyisipkan tab baru dan langsung mengaktifkannya.
- `activate(idx)`, `activate_next()`, `activate_previous()` — berpindah tab secara langsung atau memutar (*wrap-around*).
- `close(idx)` — menutup tab jika `closable == true` dan menjaga indeks `active` tetap valid.

---

## List

Daftar vertikal interaktif dengan dukungan item tidak aktif, keterangan detail (`detail`), sorotan keyboard, dan seleksi item.

![Pratinjau List](../previews/list.png)

```rust
use nyawit_components::{List, ListItem};

let mut daftar = List {
    items: vec![
        ListItem::new("main.rs"),
        ListItem::new("lib.rs"),
        ListItem::new("theme.rs"),
    ],
    highlighted: Some(0),
};
daftar.highlight_next();
assert_eq!(daftar.select_highlighted(), Some(1));

daftar.select(2);
assert_eq!(daftar.highlighted, Some(2));
```

**Kustomisasi & API:**
- `ListItem { label, detail, disabled, selected }` — setiap baris dapat dinonaktifkan atau diberi detail tambahan.
- `highlight_next()`, `highlight_previous()` — memindahkan sorotan melewati item yang `disabled`.
- `select(idx)` & `select_highlighted()` — memilih item aktif serta mengembalikan indeks terpilih.

---

## TreeView

Struktur pohon rekursif (`TreeNode`) untuk berkas/folder atau simbol outline, mendukung lipat-buka per simpul dan daftar entri terlihat.

![Pratinjau TreeView](../previews/tree-view.png)

```rust
use nyawit_components::TreeNode;

let mut akar = TreeNode::new("crates");
akar.expanded = true;
akar.children.push(TreeNode::new("nyawit-editor"));
akar.children.push(TreeNode::new("nyawit-components"));
assert_eq!(akar.visible_count(), 3);

let entri = akar.visible_entries();
assert_eq!(entri.len(), 3);

akar.toggle_visible_at(0);
assert_eq!(akar.visible_count(), 1);
```

**Kustomisasi & API:**
- `expanded: bool`, `children: Vec<TreeNode>` — kendali struktur pohon.
- `visible_count()`, `visible_rows()`, `visible_entries()` — meratakan pohon yang terbuka beserta kedalaman indentasi untuk dirender di UI.
- `toggle_expanded()`, `toggle_visible_at(index)` — buka/tutup simpul langsung dari baris yang diklik.

---

## Scrollbar

Model batang gulir terukur untuk menghitung ukuran dan offset *thumb* sesuai proporsi viewport, serta menggeser posisi gulir.

![Pratinjau Scrollbar](../previews/scrollbar.png)

```rust
use nyawit_components::Scrollbar;

let mut gulir = Scrollbar {
    position: 0.0,
    viewport_ratio: 0.25,
    visible: true,
};
assert!(gulir.is_scrollable());
gulir.set_position(0.25);
gulir.scroll_by(0.15);
assert!((gulir.position - 0.40).abs() < 1e-4);
assert!((gulir.thumb_size(200.0) - 50.0).abs() < 1e-4);
```

**Kustomisasi & API:**
- `position: f32` (0.0..=1.0), `viewport_ratio: f32`, `visible: bool`.
- `set_position(pos)`, `scroll_by(delta)` — mengatur posisi dengan jepitan batas `0.0..=1.0`.
- `thumb_size(track_px)` & `thumb_offset(track_px)` — menghitung koordinat piksel thumb secara presisi.

---

## Breadcrumb

Jejak lokasi hierarkis dari akar proyek hingga berkas atau simbol yang sedang disunting, mendukung klik segmen untuk naik level.

![Pratinjau Breadcrumb](../previews/breadcrumb.png)

```rust
use nyawit_components::general::{Breadcrumb, BreadcrumbItem};

let mut jalur = Breadcrumb::from_labels(["nyawit", "crates", "editor", "lib.rs"]);
jalur.push(BreadcrumbItem::new("EditorState"));
assert_eq!(jalur.path_text(), "nyawit / crates / editor / lib.rs / EditorState");

jalur.navigate_to(2);
assert_eq!(jalur.path_text(), "nyawit / crates / editor");
```

**Kustomisasi & API:**
- `from_labels([...])` & `push(BreadcrumbItem)` — menyusun segmen jalur.
- `navigate_to(index)` — memangkas segmen di bawah indeks yang diklik.
- `visible_indices()` & `path_text()` — memformat jalur lengkap maupun saat diringkas dengan elipsis.

---

## Pagination

Navigasi halaman untuk tabel atau hasil pencarian besar, dilengkapi rentang item (`item_range()`) dan dukungan tombol panah.

![Pratinjau Pagination](../previews/pagination.png)

```rust
use nyawit_components::general::{Key, Pagination};

let mut paginasi = Pagination::from_items(100, 10);
paginasi.next_page();
paginasi.next_page();
assert_eq!(paginasi.page, 3);
assert!(paginasi.item_range().is_some());

paginasi.handle_key(Key::Left);
assert_eq!(paginasi.page, 2);
```

**Kustomisasi & API:**
- `Pagination::new(total_pages)` atau `Pagination::from_items(total_items, page_size)`.
- `set_page(n)`, `next_page()`, `previous_page()`, `handle_key(Key::Left | Key::Right)`.
- `page_numbers()` & `item_range()` — menghitung tombol halaman bernomor (dengan elipsis) dan rentang item halaman aktif.

---

## SegmentedControl

Pemilih opsi eksklusif berbentuk kapsul sejajar untuk mengganti mode tampilan atau filter cepat.

![Pratinjau SegmentedControl](../previews/segmented-control.png)

```rust
use nyawit_components::general::{Key, SegmentedControl};

let mut segmen = SegmentedControl::from_labels(["Ringkas", "Lengkap", "Diff"]);
segmen.select_next();
assert_eq!(segmen.selected, Some(1));

segmen.handle_key(Key::Right);
assert_eq!(segmen.selected, Some(2));
```

**Kustomisasi & API:**
- `from_labels([...])` — membangun segmen dari teks langsung.
- `select(idx)`, `select_next()`, `handle_key(Key::Left | Key::Right | Key::Home | Key::End)`.
