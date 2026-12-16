# Komponen Navigasi

Kelompok ini berisi 8 komponen. Semua komponen adalah model state/perilaku framework-agnostic bertema Hutan; adapter (GPUI/terminal) yang menggambarnya. Kustomisasi umum (ukuran, nada, tema) dijelaskan di [../kustomisasi.md](../kustomisasi.md).

## Tab

![Preview Tab](../previews/tab.svg)

Satu tab dokumen: judul, dirty, closable.

```rust
let mut tab = Tab::new("main.rs");
tab.dirty = true;
```

**Kustomisasi:** ubah field publik pada struct-nya (mis. `size`, `tone`, `disabled` bila ada) sebelum diserahkan ke adapter; warna mengikuti token tema aktif Hutan Malam/Hutan Siang, bukan warna hardcode. Contoh di atas diverifikasi compiler di `examples/demo/src/bin/docs_examples.rs`.

## TabBar

![Preview TabBar](../previews/tab-bar.svg)

Deretan tab, aktivasi dan penutupan aman.

```rust
let mut bar = TabBar::default();
bar.tabs = vec![Tab::new("main.rs"), Tab::new("lib.rs")];
bar.activate(1);
```

**Kustomisasi:** ubah field publik pada struct-nya (mis. `size`, `tone`, `disabled` bila ada) sebelum diserahkan ke adapter; warna mengikuti token tema aktif Hutan Malam/Hutan Siang, bukan warna hardcode. Contoh di atas diverifikasi compiler di `examples/demo/src/bin/docs_examples.rs`.

## List

![Preview List](../previews/list.svg)

Daftar baris dengan sorotan keyboard melewati disabled.

```rust
let mut list = List::default();
list.items = vec![ListItem::new("Satu"), ListItem::new("Dua")];
list.highlight_next();
```

**Kustomisasi:** ubah field publik pada struct-nya (mis. `size`, `tone`, `disabled` bila ada) sebelum diserahkan ke adapter; warna mengikuti token tema aktif Hutan Malam/Hutan Siang, bukan warna hardcode. Contoh di atas diverifikasi compiler di `examples/demo/src/bin/docs_examples.rs`.

## TreeView

![Preview TreeView](../previews/tree-view.svg)

Pohon berkas/folder yang bisa dibuka-tutup.

```rust
let mut tree = TreeNode::new("src");
tree.children.push(TreeNode::new("main.rs"));
tree.expanded = true;
assert_eq!(tree.visible_count(), 2);
```

**Kustomisasi:** ubah field publik pada struct-nya (mis. `size`, `tone`, `disabled` bila ada) sebelum diserahkan ke adapter; warna mengikuti token tema aktif Hutan Malam/Hutan Siang, bukan warna hardcode. Contoh di atas diverifikasi compiler di `examples/demo/src/bin/docs_examples.rs`.

## Scrollbar

![Preview Scrollbar](../previews/scrollbar.svg)

Posisi dan ukuran thumb scrollbar ternormalisasi.

```rust
let bar = Scrollbar { position: 0.25, viewport_ratio: 0.4, visible: true };
assert!(bar.is_scrollable());
```

**Kustomisasi:** ubah field publik pada struct-nya (mis. `size`, `tone`, `disabled` bila ada) sebelum diserahkan ke adapter; warna mengikuti token tema aktif Hutan Malam/Hutan Siang, bukan warna hardcode. Contoh di atas diverifikasi compiler di `examples/demo/src/bin/docs_examples.rs`.

## Breadcrumb

![Preview Breadcrumb](../previews/breadcrumb.svg)

Jejak navigasi hierarki dengan pemotongan cerdas.

```rust
let crumbs = Breadcrumb::from_labels(["proyek", "src", "main.rs"]);
assert_eq!(crumbs.path_text(), "proyek / src / main.rs");
```

**Kustomisasi:** ubah field publik pada struct-nya (mis. `size`, `tone`, `disabled` bila ada) sebelum diserahkan ke adapter; warna mengikuti token tema aktif Hutan Malam/Hutan Siang, bukan warna hardcode. Contoh di atas diverifikasi compiler di `examples/demo/src/bin/docs_examples.rs`.

## Pagination

![Preview Pagination](../previews/pagination.svg)

Navigasi halaman dengan jendela nomor dan elipsis.

```rust
let mut pages = Pagination::new(9);
pages.set_page(3);
assert!(pages.can_next());
```

**Kustomisasi:** ubah field publik pada struct-nya (mis. `size`, `tone`, `disabled` bila ada) sebelum diserahkan ke adapter; warna mengikuti token tema aktif Hutan Malam/Hutan Siang, bukan warna hardcode. Contoh di atas diverifikasi compiler di `examples/demo/src/bin/docs_examples.rs`.

## SegmentedControl

![Preview SegmentedControl](../previews/segmented-control.svg)

Pilihan segmen tunggal, navigasi keyboard.

```rust
let mut segmented = SegmentedControl::from_labels(["Hari", "Minggu", "Bulan"]);
segmented.select(1);
```

**Kustomisasi:** ubah field publik pada struct-nya (mis. `size`, `tone`, `disabled` bila ada) sebelum diserahkan ke adapter; warna mengikuti token tema aktif Hutan Malam/Hutan Siang, bukan warna hardcode. Contoh di atas diverifikasi compiler di `examples/demo/src/bin/docs_examples.rs`.
