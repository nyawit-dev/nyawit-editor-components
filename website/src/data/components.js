export const CATEGORIES = [
  { slug: 'dasar', title: 'Dasar', count: 5 },
  { slug: 'kontrol', title: 'Kontrol', count: 6 },
  { slug: 'navigasi', title: 'Navigasi', count: 8 },
  { slug: 'overlay', title: 'Overlay & Pemberitahuan', count: 7 },
  { slug: 'data-input', title: 'Data & Input', count: 10 },
  { slug: 'kolaborasi-agen', title: 'Kolaborasi & Agen', count: 4 },
  { slug: 'diagnostik-git', title: 'Diagnostik & Git', count: 3 },
  { slug: 'editor', title: 'Editor & CodeEditor', count: 7 },
  { slug: 'material3', title: 'Material Design 3', count: 18 },
  { slug: 'tambahan', title: 'Tambahan', count: 8 },
]

export const COMPONENTS = [
  // --- DASAR (5) ---
  {
    slug: 'label',
    name: 'Label',
    category: 'Dasar',
    categorySlug: 'dasar',
    summary: 'Teks antarmuka dengan pilihan ukuran (Size), nada warna semantik (Tone), serta mode muted untuk metadata.',
    code: `use nyawit_components::{Label, Size, Tone};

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
assert!(catatan.muted);`,
    api: [
      { symbol: 'text: String', desc: 'Isi teks yang ditampilkan (konstruktor cepat: Label::new("...")).' },
      { symbol: 'size: Size', desc: 'Ukuran huruf: Small, Medium, atau Large.' },
      { symbol: 'tone: Tone', desc: 'Nada warna semantik: Neutral, Accent, Success, Warning, atau Danger.' },
      { symbol: 'muted: bool', desc: 'Menurunkan kontras teks untuk label sekunder atau keterangan waktu.' },
    ],
  },
  {
    slug: 'icon',
    name: 'Icon',
    category: 'Dasar',
    categorySlug: 'dasar',
    summary: 'Penanda visual berbasis nama ikon yang dimensinya konsisten dengan komponen kontrol dan bilah alat.',
    code: `use nyawit_components::{Icon, Size};

let ikon_cari = Icon {
    name: "search".into(),
    size: Size::Medium,
};
let ikon_peringatan = Icon {
    name: "warning".into(),
    size: Size::Small,
};
assert_eq!(ikon_cari.name, "search");`,
    api: [
      { symbol: 'name: String', desc: 'Nama simbol ikon (mis. "search", "warning", "folder", "git").' },
      { symbol: 'size: Size', desc: 'Dimensi ikon: Small, Medium, atau Large.' },
    ],
  },
  {
    slug: 'divider',
    name: 'Divider',
    category: 'Dasar',
    categorySlug: 'dasar',
    summary: 'Garis pemisah tipis antara kelompok kontrol atau panel editor dalam orientasi horizontal maupun vertikal.',
    code: `use nyawit_components::Divider;

let pemisah_datar = Divider::horizontal();
let pemisah_tegak = Divider::vertical();
assert_ne!(pemisah_datar, pemisah_tegak);`,
    api: [
      { symbol: 'Divider::horizontal()', desc: 'Pemisah antar baris atau seksi konten vertikal.' },
      { symbol: 'Divider::vertical()', desc: 'Pemisah antar tombol atau grup di bilah alat horizontal.' },
    ],
  },
  {
    slug: 'avatar',
    name: 'Avatar',
    category: 'Dasar',
    categorySlug: 'dasar',
    summary: 'Lingkaran identitas pengguna yang otomatis mengekstrak inisial satu atau dua huruf dari nama lengkap.',
    code: `use nyawit_components::Avatar;

let sari = Avatar::new("Sari Kusuma");
let adi = Avatar::new("Adi");
assert_eq!(sari.initials(), "SK");
assert_eq!(adi.initials(), "A");`,
    api: [
      { symbol: 'name: String', desc: 'Nama lengkap pengguna untuk menghasilkan inisial.' },
      { symbol: 'initials() -> String', desc: 'Mengembalikan 2 huruf awal kata pertama & terakhir (atau 1 huruf bila 1 kata).' },
    ],
  },
  {
    slug: 'chip',
    name: 'Chip',
    category: 'Dasar',
    categorySlug: 'dasar',
    summary: 'Badge ringkas untuk menandai bahasa, filter aktif, atau label lisensi dengan opsi tombol lepas.',
    code: `use nyawit_components::{Chip, Tone};

let tag = Chip {
    label: "Rust 2024".into(),
    tone: Tone::Accent,
    removable: true,
};
assert_eq!(tag.label, "Rust 2024");
assert!(tag.removable);`,
    api: [
      { symbol: 'label: String', desc: 'Teks singkat di dalam chip.' },
      { symbol: 'tone: Tone', desc: 'Warna latar & garis tepi semantik.' },
      { symbol: 'removable: bool', desc: 'Menampilkan tombol hapus (×) agar pengguna dapat melepas tag.' },
    ],
  },

  // --- KONTROL (6) ---
  {
    slug: 'button',
    name: 'Button',
    category: 'Kontrol',
    categorySlug: 'kontrol',
    summary: 'Tombol aksi utama dengan nada semantik, tiga ukuran, status nonaktif, dan indikator loading.',
    code: `use nyawit_components::{Button, ButtonState, Size};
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
assert!(!nonaktif.is_enabled());`,
    api: [
      { symbol: 'tone: Tone', desc: 'Neutral, Accent, Success, Warning, atau Danger.' },
      { symbol: 'size: Size', desc: 'Small (22px), Medium (28px), atau Large (34px).' },
      { symbol: 'disabled / loading: bool', desc: 'Keduanya menonaktifkan interaksi sehingga is_enabled() bernilai false.' },
    ],
  },
  {
    slug: 'icon-button',
    name: 'IconButton',
    category: 'Kontrol',
    categorySlug: 'kontrol',
    summary: 'Tombol ringkas berbasis ikon untuk bilah alat editor seperti pencarian, undo/redo, simpan, atau pengaturan.',
    code: `use nyawit_components::{IconButton, Size};

let tombol = IconButton {
    icon: "search".into(),
    tooltip: Some("Cari di berkas (Ctrl+F)".into()),
    size: Size::Small,
    disabled: false,
};
assert_eq!(tombol.icon, "search");`,
    api: [
      { symbol: 'icon: String', desc: 'Nama/simbol ikon di tengah tombol.' },
      { symbol: 'tooltip: Option<String>', desc: 'Teks keterangan saat pointer diarahkan ke tombol.' },
      { symbol: 'size: Size & disabled: bool', desc: 'Mengatur dimensi tombol dan status aktif.' },
    ],
  },
  {
    slug: 'toggle',
    name: 'Toggle',
    category: 'Kontrol',
    categorySlug: 'kontrol',
    summary: 'Saklar biner untuk menyalakan atau mematikan pengaturan langsung dengan pengaman status terkunci.',
    code: `use nyawit_components::Toggle;

let mut simpan_otomatis = Toggle {
    on: false,
    disabled: false,
};
simpan_otomatis.flip();
assert!(simpan_otomatis.on);`,
    api: [
      { symbol: 'on: bool & disabled: bool', desc: 'Menyimpan keadaan aktif serta kunci interaksi.' },
      { symbol: 'flip()', desc: 'Membalik nilai on hanya bila disabled == false.' },
    ],
  },
  {
    slug: 'switch',
    name: 'Switch',
    category: 'Kontrol',
    categorySlug: 'kontrol',
    summary: 'Alias tipe Toggle untuk saklar pengaturan berlabel penuh maupun pengalih tema terang/gelap.',
    code: `use nyawit_components::Switch;

let mut mode_terang = Switch {
    on: false,
    disabled: false,
};
mode_terang.flip();
assert!(mode_terang.on);`,
    api: [
      { symbol: 'Switch = Toggle', desc: 'Berbagi seluruh field dan metode (on, disabled, flip()).' },
      { symbol: 'Showcase iced', desc: 'Terhubung langsung ke pengalih tema Hutan Malam ↔ Hutan Siang.' },
    ],
  },
  {
    slug: 'checkbox',
    name: 'Checkbox',
    category: 'Kontrol',
    categorySlug: 'kontrol',
    summary: 'Kotak centang tiga-keadaan (checked, kosong, dan indeterminate) lengkap dengan label opsional.',
    code: `use nyawit_components::Checkbox;

let mut pilih_semua = Checkbox {
    checked: false,
    indeterminate: true,
    disabled: false,
    label: Some("Tampilkan minimap".into()),
};
pilih_semua.toggle();
assert!(pilih_semua.checked);
pilih_semua.set_indeterminate();
assert!(pilih_semua.indeterminate);`,
    api: [
      { symbol: 'toggle()', desc: 'Mengubah checked dan otomatis menghapus tanda indeterminate.' },
      { symbol: 'set_indeterminate()', desc: 'Masuk ke status setengah terpilih (mengosongkan checked).' },
    ],
  },
  {
    slug: 'tooltip',
    name: 'Tooltip',
    category: 'Kontrol',
    categorySlug: 'kontrol',
    summary: 'Petunjuk singkat melayang dengan jeda kemunculan (delay_ms) yang dapat disesuaikan.',
    code: `use nyawit_components::Tooltip;

let tip = Tooltip {
    text: "Jalankan test workspace (Ctrl+Shift+T)".into(),
    delay_ms: 400,
};
assert_eq!(tip.delay_ms, 400);`,
    api: [
      { symbol: 'text: String', desc: 'Pesan singkat beserta info pintasan.' },
      { symbol: 'delay_ms: u32', desc: 'Waktu tunggu dalam milidetik sebelum tooltip muncul.' },
    ],
  },

  // --- NAVIGASI (8) ---
  {
    slug: 'tab',
    name: 'Tab',
    category: 'Navigasi',
    categorySlug: 'navigasi',
    summary: 'Unit tab dokumen tunggal dilengkapi penanda perubahan belum tersimpan (dirty) dan opsi tutup.',
    code: `use nyawit_components::Tab;

let tab = Tab {
    title: "main.rs".into(),
    dirty: true,
    closable: true,
};
assert!(tab.dirty);
assert!(tab.closable);`,
    api: [
      { symbol: 'title: String', desc: 'Nama berkas atau judul tab.' },
      { symbol: 'dirty: bool', desc: 'Menampilkan titik penanda belum tersimpan.' },
      { symbol: 'closable: bool', desc: 'Menampilkan tombol tutup × di sisi kanan tab.' },
    ],
  },
  {
    slug: 'tab-bar',
    name: 'TabBar',
    category: 'Navigasi',
    categorySlug: 'navigasi',
    summary: 'Wadah deretan tab aktif dengan navigasi maju/mundur, penambahan tab baru, dan penutupan aman.',
    code: `use nyawit_components::{Tab, TabBar};

let mut bar = TabBar {
    tabs: vec![
        Tab::new("main.rs"),
        Tab { dirty: true, ..Tab::new("lib.rs") },
    ],
    active: 0,
};
bar.add(Tab::new("theme.rs"));
bar.activate_next();
bar.activate_previous();
bar.close(1);
assert_eq!(bar.tabs.len(), 2);`,
    api: [
      { symbol: 'add(tab)', desc: 'Menyisipkan tab baru dan langsung mengaktifkannya.' },
      { symbol: 'activate(idx) / activate_next() / activate_previous()', desc: 'Berpindah tab aktif dengan wrap-around.' },
      { symbol: 'close(idx)', desc: 'Menutup tab bila closable == true dan menjaga indeks active tetap valid.' },
    ],
  },
  {
    slug: 'list',
    name: 'List',
    category: 'Navigasi',
    categorySlug: 'navigasi',
    summary: 'Daftar vertikal interaktif dengan item detail, status nonaktif, sorotan keyboard, dan seleksi.',
    code: `use nyawit_components::{List, ListItem};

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
daftar.select(2);`,
    api: [
      { symbol: 'ListItem { label, detail, disabled, selected }', desc: 'Model tiap baris dengan keterangan opsional.' },
      { symbol: 'highlight_next() / highlight_previous()', desc: 'Menggeser sorotan sambil melewati item disabled.' },
      { symbol: 'select(idx) / select_highlighted()', desc: 'Memilih item dan mengembalikan indeksnya.' },
    ],
  },
  {
    slug: 'tree-view',
    name: 'TreeView',
    category: 'Navigasi',
    categorySlug: 'navigasi',
    summary: 'Struktur pohon rekursif (TreeNode) untuk direktori atau outline simbol, lengkap dengan daftar baris datar terlihat.',
    code: `use nyawit_components::TreeNode;

let mut akar = TreeNode::new("crates");
akar.expanded = true;
akar.children.push(TreeNode::new("nyawit-editor"));
akar.children.push(TreeNode::new("nyawit-components"));
assert_eq!(akar.visible_count(), 3);
akar.toggle_visible_at(0);
assert_eq!(akar.visible_count(), 1);`,
    api: [
      { symbol: 'visible_entries() / visible_rows() / visible_count()', desc: 'Menghasilkan entri terlihat beserta tingkat kedalaman indentasi.' },
      { symbol: 'toggle_expanded() / toggle_visible_at(idx)', desc: 'Membuka atau melipat simpul dari baris yang diklik.' },
    ],
  },
  {
    slug: 'scrollbar',
    name: 'Scrollbar',
    category: 'Navigasi',
    categorySlug: 'navigasi',
    summary: 'Model batang gulir terukur untuk menghitung ukuran & offset thumb sesuai proporsi viewport.',
    code: `use nyawit_components::Scrollbar;

let mut gulir = Scrollbar {
    position: 0.0,
    viewport_ratio: 0.25,
    visible: true,
};
gulir.set_position(0.25);
gulir.scroll_by(0.15);
assert!((gulir.thumb_size(200.0) - 50.0).abs() < 1e-4);`,
    api: [
      { symbol: 'set_position(pos) / scroll_by(delta)', desc: 'Menggeser posisi dalam rentang aman 0.0..=1.0.' },
      { symbol: 'thumb_size(track_px) / thumb_offset(track_px)', desc: 'Menghitung ukuran dan koordinat piksel thumb.' },
    ],
  },
  {
    slug: 'breadcrumb',
    name: 'Breadcrumb',
    category: 'Navigasi',
    categorySlug: 'navigasi',
    summary: 'Jejak navigasi hierarkis dari akar proyek ke berkas atau simbol aktif dengan klik segmen.',
    code: `use nyawit_components::general::{Breadcrumb, BreadcrumbItem};

let mut jalur = Breadcrumb::from_labels(["nyawit", "crates", "editor", "lib.rs"]);
jalur.push(BreadcrumbItem::new("EditorState"));
jalur.navigate_to(2);
assert_eq!(jalur.path_text(), "nyawit / crates / editor");`,
    api: [
      { symbol: 'from_labels([...]) / push(BreadcrumbItem)', desc: 'Menyusun atau menambah segmen jalur.' },
      { symbol: 'navigate_to(idx) / path_text() / visible_indices()', desc: 'Memangkas jalur ke segmen terpilih serta merapikan elipsis.' },
    ],
  },
  {
    slug: 'pagination',
    name: 'Pagination',
    category: 'Navigasi',
    categorySlug: 'navigasi',
    summary: 'Navigasi halaman bernomor otomatis dengan elipsis dan penghitung rentang item halaman aktif.',
    code: `use nyawit_components::general::{Key, Pagination};

let mut paginasi = Pagination::from_items(100, 10);
paginasi.next_page();
paginasi.next_page();
assert_eq!(paginasi.page, 3);
paginasi.handle_key(Key::Left);`,
    api: [
      { symbol: 'Pagination::from_items(total, page_size)', desc: 'Otomatis menghitung total halaman dan rentang item.' },
      { symbol: 'page_numbers() / item_range() / handle_key(Key)', desc: 'Navigasi halaman via tombol maupun keyboard.' },
    ],
  },
  {
    slug: 'segmented-control',
    name: 'SegmentedControl',
    category: 'Navigasi',
    categorySlug: 'navigasi',
    summary: 'Pemilih opsi eksklusif berbentuk kapsul sejajar untuk berpindah mode tampilan atau periode.',
    code: `use nyawit_components::general::{Key, SegmentedControl};

let mut segmen = SegmentedControl::from_labels(["Ringkas", "Lengkap", "Diff"]);
segmen.select_next();
assert_eq!(segmen.selected, Some(1));
segmen.handle_key(Key::Right);`,
    api: [
      { symbol: 'from_labels([...])', desc: 'Membangun segmen pilihan dari larik label.' },
      { symbol: 'select(idx) / select_next() / handle_key(Key)', desc: 'Mendukung klik langsung serta panah/Home/End.' },
    ],
  },

  // --- OVERLAY (7) ---
  {
    slug: 'dropdown',
    name: 'Dropdown',
    category: 'Overlay & Pemberitahuan',
    categorySlug: 'overlay',
    summary: 'Menu pilihan dari tombol pemicu dengan separator, pintasan, dan navigasi sorotan keyboard.',
    code: `use nyawit_components::{Dropdown, MenuItem};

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
menu.dismiss();`,
    api: [
      { symbol: 'MenuItem::new(...) / MenuItem::separator()', desc: 'Item mendukung shortcut, disabled, dan checked.' },
      { symbol: 'show() / dismiss() / next() / previous()', desc: 'Otomatis melewati separator dan item nonaktif.' },
    ],
  },
  {
    slug: 'context-menu',
    name: 'ContextMenu',
    category: 'Overlay & Pemberitahuan',
    categorySlug: 'overlay',
    summary: 'Menu klik-kanan (berbagi model Menu dengan Dropdown) untuk aksi cepat di editor maupun explorer.',
    code: `use nyawit_components::{ContextMenu, MenuItem};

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
menu.next();`,
    api: [
      { symbol: 'ContextMenu = Menu', desc: 'Menggunakan API show(), dismiss(), next(), highlighted_item().' },
    ],
  },
  {
    slug: 'popover',
    name: 'Popover',
    category: 'Overlay & Pemberitahuan',
    categorySlug: 'overlay',
    summary: 'Panel mengambang kontekstual di dekat elemen pemicu untuk catatan ringkas atau pintasan.',
    code: `use nyawit_components::Popover;

let pop = Popover {
    title: Some("Pintasan Editor".into()),
    body: "Tekan Ctrl+/ untuk komentar baris atau Ctrl+D untuk seleksi kata.".into(),
    open: true,
};
assert!(pop.open);`,
    api: [
      { symbol: 'title: Option<String>', desc: 'Judul opsional pada kepala panel.' },
      { symbol: 'body: String & open: bool', desc: 'Konten isi serta status tampil.' },
    ],
  },
  {
    slug: 'modal',
    name: 'Modal',
    category: 'Overlay & Pemberitahuan',
    categorySlug: 'overlay',
    summary: 'Dialog tengah layar dengan backdrop gelap dan kontrol keamanan penutupan (dismissible).',
    code: `use nyawit_components::Modal;

let mut modal = Modal {
    title: "Simpan Perubahan?".into(),
    body: "Berkas main.rs memiliki perubahan yang belum disimpan.".into(),
    dismissible: true,
    open: true,
};
modal.dismiss();
assert!(!modal.open);`,
    api: [
      { symbol: 'dismissible: bool', desc: 'Bila false, dismiss() menolak menutup dialog konfirmasi kritis.' },
      { symbol: 'open: bool / dismiss()', desc: 'Mengatur keterbukaan dialog overlay.' },
    ],
  },
  {
    slug: 'notification',
    name: 'Notification',
    category: 'Overlay & Pemberitahuan',
    categorySlug: 'overlay',
    summary: 'Toast pemberitahuan singkat untuk melaporkan hasil simpan, galat, atau status build.',
    code: `use nyawit_components::{Notification, Tone};

let notif = Notification {
    title: "Berkas Tersimpan".into(),
    body: "Perubahan di main.rs berhasil ditulis ke disk.".into(),
    tone: Tone::Success,
    timeout_ms: Some(3_000),
};
assert_eq!(notif.tone, Tone::Success);`,
    api: [
      { symbol: 'tone: Tone', desc: 'Aksen status pemberitahuan (Success, Warning, Danger, Accent).' },
      { symbol: 'timeout_ms: Option<u32>', desc: 'Durasi tutup otomatis atau None bila harus ditutup manual.' },
    ],
  },
  {
    slug: 'banner',
    name: 'Banner',
    category: 'Overlay & Pemberitahuan',
    categorySlug: 'overlay',
    summary: 'Pita pengumuman penuh selebar panel untuk mode baca-saja, pembaruan, atau peringatan global.',
    code: `use nyawit_components::{Banner, Tone};

let mut banner = Banner {
    message: "Mode baca-saja aktif: sunting dinonaktifkan sementara.".into(),
    tone: Tone::Warning,
    dismissible: true,
    dismissed: false,
};
banner.dismiss();
assert!(banner.dismissed);`,
    api: [
      { symbol: 'dismissible / dismissed: bool', desc: 'Mendukung tombol tutup hanya saat diizinkan.' },
    ],
  },
  {
    slug: 'callout',
    name: 'Callout',
    category: 'Overlay & Pemberitahuan',
    categorySlug: 'overlay',
    summary: 'Blok sorotan informasi berbingkai aksen semantik untuk menandai catatan penting atau peringatan keamanan.',
    code: `use nyawit_components::{Callout, Tone};

let callout = Callout {
    title: Some("Catatan Keamanan".into()),
    body: "Pastikan token akses tidak ikut di-commit ke repositori.".into(),
    tone: Tone::Accent,
};
assert_eq!(callout.tone, Tone::Accent);`,
    api: [
      { symbol: 'title: Option<String>', desc: 'Judul blok opsional.' },
      { symbol: 'body: String & tone: Tone', desc: 'Pesan dan warna aksen garis kiri.' },
    ],
  },

  // --- DATA & INPUT (10) ---
  {
    slug: 'data-table',
    name: 'DataTable',
    category: 'Data & Input',
    categorySlug: 'data-input',
    summary: 'Tabel data terstruktur dengan fitur pengurutan kolom menaik dan menurun bolak-balik.',
    code: `use nyawit_components::DataTable;

let mut tabel = DataTable {
    headers: vec!["Berkas".into(), "Bahasa".into(), "Baris".into()],
    rows: vec![
        vec!["theme.rs".into(), "Rust".into(), "184".into()],
        vec!["main.rs".into(), "Rust".into(), "312".into()],
        vec!["Cargo.toml".into(), "TOML".into(), "41".into()],
    ],
    sort_column: None,
    ascending: true,
};
tabel.sort_by(0);
assert_eq!(tabel.rows[0][0], "Cargo.toml");`,
    api: [
      { symbol: 'headers: Vec<String> / rows: Vec<Vec<String>>', desc: 'Kolom header dan matriks isi sel.' },
      { symbol: 'sort_by(column)', desc: 'Mengurutkan kolom; mengklik kolom aktif membalik arah ascending.' },
    ],
  },
  {
    slug: 'text-field',
    name: 'TextField',
    category: 'Data & Input',
    categorySlug: 'data-input',
    summary: 'Kolom masukan teks satu baris dengan placeholder, mode sandi (secret), pesan error, dan pembantu sunting.',
    code: `use nyawit_components::TextField;

let mut input = TextField {
    value: String::new(),
    placeholder: "Cari simbol atau ketik perintah...".into(),
    secret: false,
    disabled: false,
    error: None,
};
input.set_value("EditorState");
input.toggle_secret();
assert_eq!(input.display(), "•••••••••••");
input.clear();`,
    api: [
      { symbol: 'insert(s) / backspace() / set_value(s) / clear()', desc: 'Operasi ubah nilai dengan penjagaan disabled.' },
      { symbol: 'toggle_secret() / display()', desc: 'Mengalihkan tampilan teks asli dan masker bullet.' },
    ],
  },
  {
    slug: 'progress-bar',
    name: 'ProgressBar',
    category: 'Data & Input',
    categorySlug: 'data-input',
    summary: 'Batang progres terukur maupun indeterminate lengkap dengan label persentase otomatis.',
    code: `use nyawit_components::general::ProgressBar;

let mut prog = ProgressBar::new(0.25);
prog.advance(0.45);
assert_eq!(prog.percent_text(), "70%");
prog.complete();
assert_eq!(prog.percent_text(), "100%");`,
    api: [
      { symbol: 'ProgressBar::new(f) / indeterminate()', desc: 'Mendukung nilai pasti maupun animasi tunggu.' },
      { symbol: 'advance(d) / set_percent(p) / complete() / reset()', desc: 'Mengatur progres terjepit di 0%..100%.' },
    ],
  },
  {
    slug: 'spinner',
    name: 'Spinner',
    category: 'Data & Input',
    categorySlug: 'data-input',
    summary: 'Indikator putar beranimasi berbasis waktu untuk tugas latar belakang seperti indeksasi simbol.',
    code: `use nyawit_components::general::Spinner;

let mut spin = Spinner::new();
spin.start();
spin.tick(0.1);
assert!(spin.running);
assert!(spin.fraction() > 0.0);
spin.stop();`,
    api: [
      { symbol: 'start() / stop() / toggle()', desc: 'Kendali aktif atau jeda animasi.' },
      { symbol: 'tick(delta_s) / fraction()', desc: 'Memajukan sudut putar secara mulus dari timer iced.' },
    ],
  },
  {
    slug: 'slider',
    name: 'Slider',
    category: 'Data & Input',
    categorySlug: 'data-input',
    summary: 'Penggeser nilai numerik berbatas min/max, kelipatan langkah (with_step), dan navigasi keyboard.',
    code: `use nyawit_components::general::{Key, Slider};

let mut ukuran_font = Slider::new(14.0, 10.0, 24.0).with_step(1.0);
ukuran_font.increment();
assert!((ukuran_font.value - 15.0).abs() < 1e-6);
ukuran_font.handle_key(Key::Home);`,
    api: [
      { symbol: 'Slider::new(val, min, max).with_step(s)', desc: 'Mengikat nilai ke interval terkuantisasi.' },
      { symbol: 'increment() / decrement() / handle_key(Key)', desc: 'Penyesuaian presisi per step maupun ke ujung batas.' },
    ],
  },
  {
    slug: 'radio-group',
    name: 'RadioGroup',
    category: 'Data & Input',
    categorySlug: 'data-input',
    summary: 'Kelompok opsi pilihan tunggal dengan dukungan navigasi panah serta pembacaan nilai terpilih.',
    code: `use nyawit_components::general::{Key, RadioGroup};

let mut pilih_tema = RadioGroup::from_labels(["Hutan Malam", "Hutan Siang", "Kontras"]);
pilih_tema.select(1);
assert_eq!(pilih_tema.selected_value(), Some("Hutan Siang"));
pilih_tema.handle_key(Key::Down);`,
    api: [
      { symbol: 'select(idx) / select_value(s) / select_next()', desc: 'Mengatur pilihan aktif.' },
      { symbol: 'selected_value() / handle_key(Key)', desc: 'Membaca string aktif dan navigasi panah.' },
    ],
  },
  {
    slug: 'accordion',
    name: 'Accordion',
    category: 'Data & Input',
    categorySlug: 'data-input',
    summary: 'Panel lipat-buka untuk FAQ atau kategori pengaturan, mendukung mode tunggal atau multi-buka.',
    code: `use nyawit_components::general::Accordion;

let mut akordeon = Accordion::from_pairs([
    ("Tampilan Editor", "Atur ukuran font, minimap, dan nomor baris relatif."),
    ("Pintasan Keyboard", "Ctrl+F cari, Ctrl+/ komentar, Ctrl+D seleksi kata."),
]);
akordeon.toggle(0);
akordeon.allow_multiple = true;
akordeon.expand_all();`,
    api: [
      { symbol: 'allow_multiple: bool', desc: 'Default false (eksklusif); set true agar beberapa bagian bisa terbuka serempak.' },
      { symbol: 'toggle(i) / expand(i) / collapse_all() / expand_all()', desc: 'Kontrol keterbukaan per item.' },
    ],
  },
  {
    slug: 'splitter',
    name: 'Splitter',
    category: 'Data & Input',
    categorySlug: 'data-input',
    summary: 'Pembagi tata letak panel horizontal maupun vertikal dengan perhitungan ukuran piksel dan drag.',
    code: `use nyawit_components::general::Splitter;

let mut pemisah = Splitter::new(0.55);
let kiri = pemisah.first_size(1200.0);
let kanan = pemisah.second_size(1200.0);
assert!(kiri > kanan);
pemisah.nudge(0.05);`,
    api: [
      { symbol: 'Splitter::new(r) / Splitter::vertical(r)', desc: 'Membagi wadah berdasar rasio aman.' },
      { symbol: 'first_size(px) / second_size(px) / nudge(d) / drag_to(pos, total)', desc: 'Perhitungan lebar/tinggi dan interaksi geser.' },
    ],
  },
  {
    slug: 'thumbnail',
    name: 'Thumbnail',
    category: 'Data & Input',
    categorySlug: 'data-input',
    summary: 'Kartu pratinjau media atau gambar ringkas dengan status seleksi dan dimensi sisi persegi konsisten.',
    code: `use nyawit_components::general::Thumbnail;

let mut thumb = Thumbnail::new("docs/previews/code-editor.png", "Pratinjau CodeEditor");
thumb.toggle_selected();
assert!(thumb.selected);
assert!(thumb.edge() > 0.0);`,
    api: [
      { symbol: 'Thumbnail::new(src, alt) / from_image(img)', desc: 'Inisialisasi pratinjau gambar.' },
      { symbol: 'select() / toggle_selected() / edge()', desc: 'Seleksi kartu dan panjang sisi standar.' },
    ],
  },
  {
    slug: 'markdown-preview',
    name: 'MarkdownPreview',
    category: 'Data & Input',
    categorySlug: 'data-input',
    summary: 'Parser sekaligus perender dokumen Markdown ringan dengan ekstraksi heading, tautan, gambar, dan kata.',
    code: `use nyawit_components::general::MarkdownPreview;

let mut preview = MarkdownPreview::new(
    "# Panduan Nyawit\\n\\nGunakan \`EditorState\` dengan [tema Hutan](docs/README.md).",
);
assert_eq!(preview.headings().len(), 1);
assert_eq!(preview.links().len(), 1);
preview.set_source("## Bagian Baru\\nIsi ringkas");`,
    api: [
      { symbol: 'set_source(md)', desc: 'Memperbarui dokumen sumber dan mem-parse ulang seluruh blok.' },
      { symbol: 'headings() / links() / images() / word_count() / plain_text()', desc: 'Akses struktur dan statistik isi dokumen.' },
    ],
  },

  // --- KOLABORASI & AGEN (4) ---
  {
    slug: 'facepile',
    name: 'Facepile',
    category: 'Kolaborasi & Agen',
    categorySlug: 'kolaborasi-agen',
    summary: 'Deretan avatar peserta kolaborasi yang otomatis memadatkan sisa pengguna menjadi badge +N.',
    code: `use nyawit_components::collab::{Facepile, ParticipantAvatar};

let mut kolaborator = Facepile::new(vec![
    ParticipantAvatar::new("Sari Kusuma", 0),
    ParticipantAvatar::new("Budi Santoso", 1),
    ParticipantAvatar::new("Rina Wijaya", 2),
    ParticipantAvatar::new("Dewi Lestari", 3),
]);
kolaborator.max_visible = 3;
assert_eq!(kolaborator.overflow_label().as_deref(), Some("+1"));`,
    api: [
      { symbol: 'max_visible: usize', desc: 'Jumlah maksimal avatar penuh sebelum badge overflow +N.' },
      { symbol: 'visible_participants() / overflow_label() / online_count()', desc: 'Data ringkas untuk merender bar kolaborator.' },
    ],
  },
  {
    slug: 'participant-avatar',
    name: 'ParticipantAvatar',
    category: 'Kolaborasi & Agen',
    categorySlug: 'kolaborasi-agen',
    summary: 'Avatar peserta kolaborasi dengan cincin suara aktif (speaking), status kehadiran, dan palet warna unik.',
    code: `use nyawit_components::collab::{ParticipantAvatar, PresenceStatus};

let mut peserta = ParticipantAvatar::new("Budi Santoso", 1);
peserta.status = PresenceStatus::Online;
peserta.speaking = true;
assert!(peserta.ring_visible());`,
    api: [
      { symbol: 'status: PresenceStatus', desc: 'Online, Away, Busy, atau Offline.' },
      { symbol: 'speaking: bool / ring_visible() / accessibility_label()', desc: 'Indikator suara aktif dan warna peserta.' },
    ],
  },
  {
    slug: 'agent-panel',
    name: 'AgentPanel',
    category: 'Kolaborasi & Agen',
    categorySlug: 'kolaborasi-agen',
    summary: 'Panel asisten AI multi-utas untuk mengelola percakapan agen, riwayat pesan, dan PromptInput.',
    code: `use nyawit_components::collab::{AgentPanel, AgentThread};

let mut panel = AgentPanel::new();
panel.add_thread(AgentThread::new("t1", "Refactor Highlighter"));
panel.prompt.insert("Tambahkan contoh lengkap di docs");
let terkirim = panel.submit_prompt();
assert!(terkirim.is_some());`,
    api: [
      { symbol: 'add_thread(...) / active_thread()', desc: 'Manajemen percakapan agen terpisah.' },
      { symbol: 'prompt: PromptInput / submit_prompt() / is_busy()', desc: 'Kotak input pesan lengkap dengan validasi kirim.' },
    ],
  },
  {
    slug: 'keybinding-display',
    name: 'KeybindingDisplay',
    category: 'Kolaborasi & Agen',
    categorySlug: 'kolaborasi-agen',
    summary: 'Parser dan pemformat pintasan keyboard lintas platform (Windows/Linux teks vs simbol macOS).',
    code: `use nyawit_components::collab::{KeybindingDisplay, Platform};

let simpan = KeybindingDisplay::parse("Ctrl+S", Platform::Linux).unwrap();
let komentar = KeybindingDisplay::parse("Ctrl+/", Platform::Windows).unwrap();
assert_eq!(simpan.format(), "Ctrl+S");
assert_eq!(komentar.format(), "Ctrl+/");`,
    api: [
      { symbol: 'parse(spec, Platform) / format()', desc: 'Memformat pintasan atau urutan chord sesuai platform.' },
      { symbol: 'accessibility_label() / is_chord_sequence()', desc: 'Metadata aksesibilitas dan deteksi multi-chord.' },
    ],
  },

  // --- DIAGNOSTIK & GIT (3) ---
  {
    slug: 'diagnostic-indicator',
    name: 'DiagnosticIndicator',
    category: 'Diagnostik & Git',
    categorySlug: 'diagnostik-git',
    summary: 'Ringkasan penghitung Error, Warning, Info, dan Hint untuk bilah status editor.',
    code: `use nyawit_components::collab::{
    DiagnosticCounts, DiagnosticIndicator, DiagnosticSeverity,
};

let hitungan = DiagnosticCounts::from_severities([
    DiagnosticSeverity::Error,
    DiagnosticSeverity::Error,
    DiagnosticSeverity::Warning,
    DiagnosticSeverity::Info,
]);
let indikator = DiagnosticIndicator::new(hitungan);
assert_eq!(indikator.counts.errors, 2);`,
    api: [
      { symbol: 'DiagnosticCounts::from_severities([...])', desc: 'Menghitung total per tingkat DiagnosticSeverity.' },
      { symbol: 'summary() / compact_label()', desc: 'Format teks ringkas untuk bilah status bawah.' },
    ],
  },
  {
    slug: 'git-status-indicator',
    name: 'GitStatusIndicator',
    category: 'Diagnostik & Git',
    categorySlug: 'diagnostik-git',
    summary: 'Indikator status berkas Git, flag staged, statistik baris diff (+/−), dan agregasi repositori.',
    code: `use nyawit_components::collab::{GitFileStatus, GitStatusIndicator, GitStatusSummary};

let mut berkas = GitStatusIndicator::new("src/view.rs", GitFileStatus::Modified);
berkas.staged = true;
berkas.additions = 48;
berkas.deletions = 12;
let ringkasan = GitStatusSummary::from_indicators(&[berkas.clone()]);
assert_eq!(berkas.diff_label().as_deref(), Some("+48 −12"));
assert_eq!(ringkasan.modified, 1);`,
    api: [
      { symbol: 'GitFileStatus::{Added, Modified, Deleted, ...}', desc: 'Status perubahan berkas.' },
      { symbol: 'diff_label() / file_name() / GitStatusSummary::from_indicators(...)', desc: 'Statistik perubahan per berkas dan keseluruhan repo.' },
    ],
  },

  {
    slug: 'git-log-graph',
    name: 'GitLogGraph',
    category: 'Diagnostik & Git',
    categorySlug: 'diagnostik-git',
    summary: 'Grafik lane branch Log Git: warna konsisten per branch, siku merge membulat, titik commit bercincin.',
    code: `use nyawit_components::git_graph::{git_lane_color, GitGraphCommit, GitLogGraph};

let commits = vec![
    GitGraphCommit::new("merge", ["main", "feature"]).head(),
    GitGraphCommit::new("main", ["base"]),
    GitGraphCommit::new("feature", ["base"]),
    GitGraphCommit::new("base", [] as [&str; 0]),
];
let grafik = GitLogGraph::new(&commits);
assert_eq!(grafik.rows[0].lane, 0);
assert_ne!(
    git_lane_color(grafik.rows[0].color, true),
    git_lane_color(grafik.rows[2].color, true)
);`,
    api: [
      { symbol: 'GitLogGraph::new(&commits) / with_style(...)', desc: 'Tata letak lane dari daftar commit terbaru dulu; HEAD selalu lane 0.' },
      { symbol: 'git_lane_color(color, dark)', desc: 'Palet sepuluh warna branch cerah, versi gelap dan terang.' },
      { symbol: 'git_elbow_in_points / git_elbow_out_points', desc: 'Geometri siku membulat lane ke titik commit untuk geometri canvas iced.' },
    ],
  },

  // --- EDITOR & CODEEDITOR (7) ---
  {
    slug: 'gutter',
    name: 'Gutter',
    category: 'Editor & CodeEditor',
    categorySlug: 'editor',
    summary: 'Margin kiri editor untuk nomor baris absolut/relatif, lipat blok kode, penanda Git, dan ikon diagnostik.',
    code: `use nyawit_components::editor_advanced::{FoldMarker, GitMarker, Gutter, Severity};

let mut gutter = Gutter::new(20);
gutter.relative_line_numbers = true;
gutter.set_current_line(Some(5));
gutter.set_fold(3, Some(FoldMarker::Expanded));
gutter.set_git(5, Some(GitMarker::Modified));
gutter.raise_diagnostic(8, Severity::Error);
assert_eq!(gutter.line_number_label(5).as_deref(), Some("6"));`,
    api: [
      { symbol: 'relative_line_numbers: bool / set_current_line(Option<usize>)', desc: 'Mengatur mode penomoran relatif terhadap kursor.' },
      { symbol: 'set_fold(...) / toggle_fold(...) / set_git(...) / raise_diagnostic(...)', desc: 'Penanda lipatan, status Git baris, dan tingkat masalah.' },
    ],
  },
  {
    slug: 'minimap',
    name: 'Minimap',
    category: 'Editor & CodeEditor',
    categorySlug: 'editor',
    summary: 'Peta mini struktur baris dokumen untuk memantau viewport serta melompat cepat dengan klik/gulir.',
    code: `use nyawit_components::editor_advanced::Minimap;

let mut minimap = Minimap::new(120, 24);
minimap.set_viewport(30, 24);
let target_baris = minimap.click_row(12);
assert!(target_baris.unwrap_or(0) > 0);`,
    api: [
      { symbol: 'set_viewport(first_line, visible_lines)', desc: 'Sinkronisasi bingkai viewport aktif.' },
      { symbol: 'click_row(row) / line_for_y(...) / viewport_rect()', desc: 'Konversi koordinat klik menjadi nomor baris tujuan.' },
    ],
  },
  {
    slug: 'inline-diagnostics',
    name: 'InlineDiagnostics',
    category: 'Editor & CodeEditor',
    categorySlug: 'editor',
    summary: 'Penyimpan pesan diagnostik sebaris terurut per baris dan severity untuk ditampilkan di ujung baris kode.',
    code: `use nyawit_components::editor_advanced::{Diagnostic, InlineDiagnostics, Severity};

let mut diag = InlineDiagnostics::new();
diag.add(Diagnostic::new(12, Severity::Error, "tipe tidak cocok"));
diag.add(Diagnostic::new(5, Severity::Warning, "variabel tidak pernah dibaca"));
assert_eq!(diag.affected_lines(), vec![5, 12]);`,
    api: [
      { symbol: 'add(Diagnostic::new(line, Severity, msg))', desc: 'Mendaftarkan masalah pada baris tertentu.' },
      { symbol: 'for_line(line) / affected_lines() / summary()', desc: 'Mengambil pesan untuk renderer dan penghitung status bar.' },
    ],
  },
  {
    slug: 'completion-popup',
    name: 'CompletionPopup',
    category: 'Editor & CodeEditor',
    categorySlug: 'editor',
    summary: 'Popup pelengkapan otomatis inkremental berbasis prefiks dengan ikon tipe simbol dan teks sisipan.',
    code: `use nyawit_components::editor_advanced::{
    CompletionItem, CompletionKind, CompletionPopup,
};

let mut popup = CompletionPopup::new(vec![
    CompletionItem::new("println!", CompletionKind::Snippet),
    CompletionItem::new("EditorState", CompletionKind::Type),
    CompletionItem::new("ensure_cursor_visible", CompletionKind::Method),
]);
popup.open_with("ed");
popup.select_next();
let teks = popup.accept_insert_text();`,
    api: [
      { symbol: 'open_with(prefix) / set_query(q) / filtered_items()', desc: 'Penyaringan cepat saat pengguna mengetik.' },
      { symbol: 'select_next() / accept_insert_text()', desc: 'Navigasi daftar dan menyisipkan teks terpilih.' },
    ],
  },
  {
    slug: 'hover-popup',
    name: 'HoverPopup',
    category: 'Editor & CodeEditor',
    categorySlug: 'editor',
    summary: 'Kartu dokumentasi & tanda tangan simbol yang otomatis menjaga posisinya tetap di dalam viewport editor.',
    code: `use nyawit_components::editor_advanced::HoverPopup;

let mut hover = HoverPopup::new("Menyimpan buffer aktif beserta riwayat undo.")
    .with_title("fn EditorState::apply");
hover.show(12, 8);
assert!(hover.open);
let _posisi = hover.position_px(20.0, 8.5, 48.0, 400.0);`,
    api: [
      { symbol: 'with_title(...) / show(line, col)', desc: 'Menampilkan tooltip dokumentasi di koordinat simbol.' },
      { symbol: 'position_px(line_h, char_w, scroll_y, viewport_h)', desc: 'Membalik penempatan ke atas/bawah bila ruang tepi sempit.' },
    ],
  },
  {
    slug: 'find-replace-bar',
    name: 'FindReplaceBar',
    category: 'Editor & CodeEditor',
    categorySlug: 'editor',
    summary: 'Bilah cari dan ganti dengan opsi case-sensitive, whole-word, penghitung 1/N, dan ganti satuan/massal.',
    code: `use nyawit_components::editor_advanced::FindReplaceBar;

let teks = "let pohon = 10;\\nlet pohon_baru = pohon + 5;";
let mut cari = FindReplaceBar::new();
cari.open(true);
cari.set_query("pohon");
cari.set_replacement("sawit");
cari.search(teks);
assert_eq!(cari.counter_label(), "1/3");
let (hasil, jumlah) = cari.replace_all(teks);
assert_eq!(jumlah, 3);`,
    api: [
      { symbol: 'open(with_replace) / toggle_case_sensitive() / toggle_whole_word()', desc: 'Konfigurasi mode pencarian dan penggantian.' },
      { symbol: 'search(t) / next_match() / replace_current(t) / replace_all(t)', desc: 'Navigasi kecocokan serta pengembalian hasil teks dan jumlah terganti.' },
    ],
  },
  {
    slug: 'code-editor',
    name: 'CodeEditor',
    category: 'Editor & CodeEditor',
    categorySlug: 'editor',
    summary: 'Editor kode terpadu berbasis EditorState (Rope + Undo/Redo + Highlight + Theme Hutan) beserta kontrol mouse & keyboard iced.',
    code: `use nyawit_editor::{Action, EditorState, Language, Position, Selection, Theme};

let mut state = EditorState::with_text(
    "fn main() {\\n    let salam = \\"Halo Nyawit\\";\\n    println!(\\"{salam}\\");\\n}\\n",
    Language::Rust,
);
state.set_theme(Theme::hutan_malam());
state.set_selection(Selection::new(20, 25));
assert_eq!(state.selected_text(), "salam");

state.apply(Action::Insert("pesan".into()));
state.apply(Action::Undo);
assert_eq!(state.cursor_position(), Position::new(1, 13));`,
    api: [
      { symbol: 'EditorState::with_text(s, Language)', desc: 'Menginisialisasi buffer Rope dengan deteksi bahasa Rust/Json/PlainText.' },
      { symbol: 'apply(Action) / set_selection(Selection) / selected_text()', desc: 'Manipulasi kursor, seleksi lintas baris, clipboard, dan undo/redo.' },
      { symbol: 'iced Interaktif (showcase iced)', desc: 'Mendukung seleksi drag mouse, double/triple-click, Ctrl+C/X/V, Ctrl+/, Ctrl+D, Find/Replace, Completion, Gutter & Minimap.' },
    ],
  },
  {
    slug: 'badge',
    name: 'Badge',
    category: 'Material Design 3',
    categorySlug: 'material3',
    summary: "Lencana titik/angka (maks 999+) untuk menandai notifikasi pada ikon atau item navigasi.",
    code: `use nyawit_components::material3::Badge;

let titik = Badge::dot();
let angka = Badge::count(24);
let penuh = Badge::count(1500);
assert!(titik.is_dot());
assert_eq!(angka.label().as_deref(), Some("24"));
assert_eq!(penuh.label().as_deref(), Some("999+"));`,
    api: [
      { symbol: 'nyawit_components::material3::Badge', desc: 'Model state & perilaku clean-room; render iced di seksi Material Design 3 showcase.' },
    ],
  },
  {
    slug: 'fab',
    name: 'Fab',
    category: 'Material Design 3',
    categorySlug: 'material3',
    summary: "Floating Action Button: tombol aksi utama melayang, ukuran Small/Medium/Large.",
    code: `use nyawit_components::material3::{Fab, FabSize};

let mut fab = Fab::new("+");
fab.size = FabSize::Large;
assert_eq!(fab.size.diameter(), 96.0);`,
    api: [
      { symbol: 'nyawit_components::material3::Fab', desc: 'Model state & perilaku clean-room; render iced di seksi Material Design 3 showcase.' },
    ],
  },
  {
    slug: 'extended-fab',
    name: 'ExtendedFab',
    category: 'Material Design 3',
    categorySlug: 'material3',
    summary: "FAB memanjang dengan label teks; bisa diciutkan menjadi FAB biasa.",
    code: `use nyawit_components::material3::ExtendedFab;

let mut fab = ExtendedFab::new("Tulis").with_icon("✎");
assert!(fab.expanded);
assert!(!fab.toggle_expanded());`,
    api: [
      { symbol: 'nyawit_components::material3::ExtendedFab', desc: 'Model state & perilaku clean-room; render iced di seksi Material Design 3 showcase.' },
    ],
  },
  {
    slug: 'card',
    name: 'Card',
    category: 'Material Design 3',
    categorySlug: 'material3',
    summary: "Kartu konten Elevated/Filled/Outlined dengan header, isi, dan baris aksi.",
    code: `use nyawit_components::material3::{Card, CardVariant};

let mut kartu = Card::new("Hutan Nyawit", "Ringkasan kondisi hutan hari ini.");
kartu.variant = CardVariant::Outlined;
kartu.actions = vec!["Bagikan".into(), "Jelajahi".into()];
assert_eq!(kartu.actions.len(), 2);`,
    api: [
      { symbol: 'nyawit_components::material3::Card', desc: 'Model state & perilaku clean-room; render iced di seksi Material Design 3 showcase.' },
    ],
  },
  {
    slug: 'navigation-bar',
    name: 'NavigationBar',
    category: 'Material Design 3',
    categorySlug: 'material3',
    summary: "Bilah navigasi bawah: ikon + label dengan indikator pill pada tujuan terpilih.",
    code: `use nyawit_components::material3::{Badge, NavigationBar, NavigationItem};

let mut bar = NavigationBar::new(vec![
    NavigationItem::new("⌂", "Beranda"),
    NavigationItem::new("✉", "Pesan").with_badge(Badge::count(3)),
]);
assert!(bar.select(1));
assert_eq!(bar.selected_item().unwrap().label, "Pesan");`,
    api: [
      { symbol: 'nyawit_components::material3::NavigationBar', desc: 'Model state & perilaku clean-room; render iced di seksi Material Design 3 showcase.' },
    ],
  },
  {
    slug: 'navigation-rail',
    name: 'NavigationRail',
    category: 'Material Design 3',
    categorySlug: 'material3',
    summary: "Rel navigasi tegak untuk layar lebar: ikon + label + indikator pill.",
    code: `use nyawit_components::material3::{NavigationItem, NavigationRail};

let mut rail = NavigationRail::new(vec![
    NavigationItem::new("⌂", "Beranda"),
    NavigationItem::new("⌕", "Cari"),
]);
assert!(rail.select(1));`,
    api: [
      { symbol: 'nyawit_components::material3::NavigationRail', desc: 'Model state & perilaku clean-room; render iced di seksi Material Design 3 showcase.' },
    ],
  },
  {
    slug: 'navigation-drawer',
    name: 'NavigationDrawer',
    category: 'Material Design 3',
    categorySlug: 'material3',
    summary: "Laci navigasi samping dengan judul, item pill penuh, dan badge.",
    code: `use nyawit_components::material3::{Badge, NavigationDrawer, NavigationItem};

let mut drawer = NavigationDrawer::new(vec![
    NavigationItem::new("✉", "Kotak masuk").with_badge(Badge::count(24)),
    NavigationItem::new("➤", "Terkirim"),
]);
drawer.title = Some("Surat".into());
drawer.open = true;
assert!(drawer.select(1));`,
    api: [
      { symbol: 'nyawit_components::material3::NavigationDrawer', desc: 'Model state & perilaku clean-room; render iced di seksi Material Design 3 showcase.' },
    ],
  },
  {
    slug: 'top-app-bar',
    name: 'TopAppBar',
    category: 'Material Design 3',
    categorySlug: 'material3',
    summary: "Bilah aplikasi atas Small/Medium/Large/CenterAligned dengan aksi.",
    code: `use nyawit_components::material3::{TopAppBar, TopAppBarVariant};

let mut bar = TopAppBar::new("Hutan Nyawit");
bar.variant = TopAppBarVariant::Large;
bar.actions = vec!["⌕".into(), "⋮".into()];
assert_eq!(bar.variant.height(), 152.0);`,
    api: [
      { symbol: 'nyawit_components::material3::TopAppBar', desc: 'Model state & perilaku clean-room; render iced di seksi Material Design 3 showcase.' },
    ],
  },
  {
    slug: 'bottom-app-bar',
    name: 'BottomAppBar',
    category: 'Material Design 3',
    categorySlug: 'material3',
    summary: "Bilah aplikasi bawah dengan aksi dan FAB opsional.",
    code: `use nyawit_components::material3::BottomAppBar;

let mut bar = BottomAppBar::new(vec!["☰".into(), "⌕".into(), "★".into()]);
bar.fab_icon = Some("+".into());
assert_eq!(bar.height(), 80.0);`,
    api: [
      { symbol: 'nyawit_components::material3::BottomAppBar', desc: 'Model state & perilaku clean-room; render iced di seksi Material Design 3 showcase.' },
    ],
  },
  {
    slug: 'search-bar',
    name: 'SearchBar',
    category: 'Material Design 3',
    categorySlug: 'material3',
    summary: "Bilah pencarian pill tinggi 56 dengan kueri dan tombol bersihkan.",
    code: `use nyawit_components::material3::SearchBar;

let mut cari = SearchBar::new("Cari di Nyawit");
cari.set_query("sawit");
assert_eq!(cari.query, "sawit");
cari.clear();
assert!(cari.query.is_empty());`,
    api: [
      { symbol: 'nyawit_components::material3::SearchBar', desc: 'Model state & perilaku clean-room; render iced di seksi Material Design 3 showcase.' },
    ],
  },
  {
    slug: 'search-view',
    name: 'SearchView',
    category: 'Material Design 3',
    categorySlug: 'material3',
    summary: "Tampilan pencarian aktif dengan daftar saran tersaring dari kueri.",
    code: `use nyawit_components::material3::SearchView;

let mut view = SearchView::new("Cari", vec!["sawit".into(), "sagu".into(), "hutan".into()]);
view.activate();
view.bar.set_query("sa");
assert_eq!(view.filtered().len(), 2);`,
    api: [
      { symbol: 'nyawit_components::material3::SearchView', desc: 'Model state & perilaku clean-room; render iced di seksi Material Design 3 showcase.' },
    ],
  },
  {
    slug: 'dialog',
    name: 'Dialog',
    category: 'Material Design 3',
    categorySlug: 'material3',
    summary: "Dialog Basic/FullScreen dengan ikon, judul, isi, dan aksi konfirmasi/batal.",
    code: `use nyawit_components::material3::Dialog;

let mut dialog = Dialog::basic("Hapus berkas?", "Tindakan ini tidak bisa diurungkan.");
dialog.open = true;
dialog.confirm();
assert!(!dialog.open);`,
    api: [
      { symbol: 'nyawit_components::material3::Dialog', desc: 'Model state & perilaku clean-room; render iced di seksi Material Design 3 showcase.' },
    ],
  },
  {
    slug: 'bottom-sheet',
    name: 'BottomSheet',
    category: 'Material Design 3',
    categorySlug: 'material3',
    summary: "Lembar bawah modal dengan drag handle dan fraksi ekspansi.",
    code: `use nyawit_components::material3::BottomSheet;

let mut sheet = BottomSheet::new("Pilihan berbagi");
sheet.set_fraction(0.5);
assert!(sheet.open);
sheet.dismiss();
assert!(!sheet.open);`,
    api: [
      { symbol: 'nyawit_components::material3::BottomSheet', desc: 'Model state & perilaku clean-room; render iced di seksi Material Design 3 showcase.' },
    ],
  },
  {
    slug: 'snackbar',
    name: 'Snackbar',
    category: 'Material Design 3',
    categorySlug: 'material3',
    summary: "Pesan singkat sementara dengan aksi (mis. Urungkan) lewat SnackbarHost.",
    code: `use nyawit_components::material3::{Snackbar, SnackbarHost};

let mut host = SnackbarHost::default();
host.show(Snackbar::new("Berkas dihapus").with_action("Urungkan"));
assert!(host.current.is_some());
host.dismiss_current();
assert!(host.current.is_none());`,
    api: [
      { symbol: 'nyawit_components::material3::Snackbar', desc: 'Model state & perilaku clean-room; render iced di seksi Material Design 3 showcase.' },
    ],
  },
  {
    slug: 'date-picker',
    name: 'DatePicker',
    category: 'Material Design 3',
    categorySlug: 'material3',
    summary: "Pemilih tanggal kalender bulanan (kabisat benar) dengan nama bulan Indonesia.",
    code: `use nyawit_components::material3::DatePicker;

let mut tanggal = DatePicker::new(2026, 12);
assert_eq!(tanggal.days_in_month(), 31);
assert!(tanggal.select_day(16));
assert_eq!(tanggal.selected_text().as_deref(), Some("16 Desember 2026"));`,
    api: [
      { symbol: 'nyawit_components::material3::DatePicker', desc: 'Model state & perilaku clean-room; render iced di seksi Material Design 3 showcase.' },
    ],
  },
  {
    slug: 'time-picker',
    name: 'TimePicker',
    category: 'Material Design 3',
    categorySlug: 'material3',
    summary: "Pemilih waktu 24/12 jam dengan sudut dial jam dan menit.",
    code: `use nyawit_components::material3::TimePicker;

let mut waktu = TimePicker::new(22, 45);
waktu.add_minutes(30);
assert_eq!(waktu.text(), "23:15");`,
    api: [
      { symbol: 'nyawit_components::material3::TimePicker', desc: 'Model state & perilaku clean-room; render iced di seksi Material Design 3 showcase.' },
    ],
  },
  {
    slug: 'carousel',
    name: 'Carousel',
    category: 'Material Design 3',
    categorySlug: 'material3',
    summary: "Korsel item horizontal dengan navigasi sebelum/sesudah.",
    code: `use nyawit_components::material3::{Carousel, CarouselItem};

let mut carousel = Carousel::new(vec![
    CarouselItem::new("Hutan hujan"),
    CarouselItem::new("Sungai"),
]);
assert_eq!(carousel.next_item(), 1);
assert_eq!(carousel.current().unwrap().title, "Sungai");`,
    api: [
      { symbol: 'nyawit_components::material3::Carousel', desc: 'Model state & perilaku clean-room; render iced di seksi Material Design 3 showcase.' },
    ],
  },
  {
    slug: 'progress-indicator',
    name: 'ProgressIndicator',
    category: 'Material Design 3',
    categorySlug: 'material3',
    summary: "Indikator kemajuan Linear/Circular, determinate atau indeterminate.",
    code: `use nyawit_components::material3::ProgressIndicator;

let linear = ProgressIndicator::linear(0.7);
let circular = ProgressIndicator::circular(0.25);
assert_eq!(linear.fraction(), 0.7);
assert_eq!(circular.fraction(), 0.25);`,
    api: [
      { symbol: 'nyawit_components::material3::ProgressIndicator', desc: 'Model state & perilaku clean-room; render iced di seksi Material Design 3 showcase.' },
    ],
  },

  // --- TAMBAHAN (8) ---
  {
    slug: 'select',
    name: 'Select',
    category: 'Tambahan',
    categorySlug: 'tambahan',
    noPreview: true,
    summary: 'Dropdown terpadu (alias DropDown) dengan label, placeholder, opsi yang bisa dinonaktifkan, sorotan keyboard, dan keadaan terbuka/tertutup.',
    code: `use nyawit_components::extra::{Select, SelectOption};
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
assert_eq!(tema.display_text(), "Hutan Siang");`,
    api: [
      { symbol: 'SelectOption::new(...) / .with_value(v, l) / .disabled()', desc: 'Model pilihan dengan nilai terpisah dan status nonaktif.' },
      { symbol: 'open_menu() / close_menu() / toggle_open() / select(idx)', desc: 'Kontrol keterbukaan menu serta pemilihan item.' },
      { symbol: 'selected_option() / display_text() / handle_key(Key)', desc: 'Navigasi panah, Home/End, Enter, Escape, plus dukungan disabled & focused.' },
    ],
  },
  {
    slug: 'number-input',
    name: 'NumberInput',
    category: 'Tambahan',
    categorySlug: 'tambahan',
    noPreview: true,
    summary: 'Masukan angka dengan tombol langkah naik/turun, batas min/max, dukungan format Indonesia (1.250,5), dan pesan galat saat teks tidak sah.',
    code: `use nyawit_components::extra::NumberInput;

let mut jumlah = NumberInput::new("Jumlah pohon", 10.0, 0.0, 1_000.0).with_step(5.0);
jumlah.set_text("1.250,5");
assert!(jumlah.commit_text());
assert_eq!(jumlah.value, 1_000.0);`,
    api: [
      { symbol: 'NumberInput::new(label, val, min, max).with_step(step)', desc: 'Inisialisasi dengan batas aman serta langkah kuantisasi.' },
      { symbol: 'set_value(v) / set_text(s) / commit_text()', desc: 'Mengurai teks (termasuk format Indonesia), menjepit rentang, dan menandai error bila tidak sah.' },
      { symbol: 'handle_key(Key)', desc: 'Panah atas/bawah melangkah, Escape membatalkan suntingan teks.' },
    ],
  },
  {
    slug: 'color-picker',
    name: 'ColorPicker',
    category: 'Tambahan',
    categorySlug: 'tambahan',
    noPreview: true,
    summary: 'Pemilih warna dengan palet swatch bawaan bernuansa hutan, masukan heksadesimal (#RRGGBB), dan model HSV untuk penggeser rona/jenuh/cerah.',
    code: `use nyawit_components::extra::ColorPicker;
use nyawit_editor_theme::Color;

let mut aksen = ColorPicker::new("Warna aksen", Color::rgb(0x2E, 0x7D, 0x32));
aksen.set_hex_text("#FFCA28");
assert!(aksen.commit_hex());
assert_eq!(aksen.color, Color::rgb(0xFF, 0xCA, 0x28));`,
    api: [
      { symbol: 'ColorPicker::new(label, color) / default_swatches()', desc: 'Palet bawaan bernuansa hutan dan sinkronisasi hex_text.' },
      { symbol: 'set_color(c) / select_swatch(i) / set_hex_text(s) / commit_hex()', desc: 'Memilih warna dari swatch atau parsing hex dengan validasi error.' },
      { symbol: 'hsv() / set_hsv(Hsv) / toggle_open() / handle_key(Key)', desc: 'Konversi RGB↔HSV dan penutupan panel dengan Escape.' },
    ],
  },
  {
    slug: 'range-slider',
    name: 'RangeSlider',
    category: 'Tambahan',
    categorySlug: 'tambahan',
    noPreview: true,
    summary: 'Penggeser dua ibu jari (bawah/atas) dalam satu rentang dengan jaminan min <= low <= high <= max, langkah snap, dan perpindahan ibu jari via Tab.',
    code: `use nyawit_components::extra::RangeSlider;
use nyawit_components::general::Key;

let mut harga = RangeSlider::new("Harga", 20.0, 80.0, 0.0, 100.0).with_step(5.0);
assert!(harga.handle_key(Key::Right));
assert!(harga.handle_key(Key::Tab));
assert!(harga.handle_key(Key::Left));
assert_eq!((harga.low, harga.high), (25.0, 75.0));`,
    api: [
      { symbol: 'RangeSlider::new(label, low, high, min, max).with_step(s)', desc: 'Inisialisasi rentang terurut aman dengan snap langkah.' },
      { symbol: 'set_low(v) / set_high(v)', desc: 'Menjaga batas bawah dan atas tetap valid tanpa saling melewati.' },
      { symbol: 'handle_key(Key)', desc: 'Panah menggeser ibu jari aktif, Tab berpindah ibu jari, Home/End ke ujung.' },
    ],
  },
  {
    slug: 'split-button',
    name: 'SplitButton',
    category: 'Tambahan',
    categorySlug: 'tambahan',
    noPreview: true,
    summary: 'Tombol utama yang dipasangkan dengan chevron di sampingnya untuk membuka menu aksi terkait.',
    code: `use nyawit_components::extra::{MenuAction, SplitButton};
use nyawit_components::general::Key;

let mut simpan = SplitButton::new(
    "Simpan",
    vec![MenuAction::new("Simpan sebagai…"), MenuAction::new("Ekspor")],
);
assert!(simpan.handle_key(Key::Down));
assert!(simpan.open);
assert!(simpan.handle_key(Key::Escape));
assert!(!simpan.open);`,
    api: [
      { symbol: 'MenuAction::new(label) / MenuAction::with_icon(icon, label) / .disabled()', desc: 'Aksi tambahan di dalam menu dropdown tombol belah.' },
      { symbol: 'open_menu() / close_menu() / toggle_open() / select_action(i)', desc: 'Kontrol keterbukaan menu dan eksekusi aksi terpilih.' },
      { symbol: 'handle_key(Key) / tone / disabled / focused', desc: 'Navigasi panah, Enter/Space, Escape, serta dukungan tema nada.' },
    ],
  },
  {
    slug: 'button-group',
    name: 'ButtonGroup',
    category: 'Tambahan',
    categorySlug: 'tambahan',
    noPreview: true,
    summary: 'Grup tombol pilihan tunggal mendatar atau tegak dengan fokus bergerak (roving) mengikuti panah.',
    code: `use nyawit_components::extra::{ButtonGroup, MenuAction};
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
assert_eq!(rata.selected, Some(1));`,
    api: [
      { symbol: 'ButtonGroup::new(label, options) / select(idx)', desc: 'Mengatur pilihan tunggal aktif dalam grup tombol.' },
      { symbol: 'orientation: Orientation', desc: 'Mendukung susunan horizontal maupun vertical.' },
      { symbol: 'handle_key(Key)', desc: 'Panah sesuai orientasi memindahkan fokus, Home/End ke ujung, Enter/Space memilih.' },
    ],
  },
  {
    slug: 'fab-menu',
    name: 'FabMenu',
    category: 'Tambahan',
    categorySlug: 'tambahan',
    noPreview: true,
    summary: 'Tombol aksi melayang (FAB) yang membuka menu aksi kecil di atasnya; ikon utama berubah menjadi × saat terbuka.',
    code: `use nyawit_components::extra::{FabMenu, MenuAction};
use nyawit_components::general::Key;

let mut buat = FabMenu::new(
    "Buat baru",
    vec![MenuAction::new("Berkas"), MenuAction::new("Folder")],
);
assert!(buat.handle_key(Key::Enter));
assert!(buat.open);
assert!(buat.handle_key(Key::Escape));
assert!(!buat.open);`,
    api: [
      { symbol: 'FabMenu::new(label, actions) / icon: String', desc: 'Inisialisasi FAB dengan ikon bawaan "add" dan daftar MenuAction.' },
      { symbol: 'toggle_open() / select_action(idx)', desc: 'Membuka/menutup daftar melayang dan memilih aksi aktif.' },
      { symbol: 'handle_key(Key)', desc: 'Enter/Space membuka atau memilih sorotan, Up/Down bernavigasi, Escape menutup.' },
    ],
  },
  {
    slug: 'side-sheet',
    name: 'SideSheet',
    category: 'Tambahan',
    categorySlug: 'tambahan',
    noPreview: true,
    summary: 'Panel lembar sisi (kiri atau kanan) berisi judul dan isi, dapat ditutup lewat tombol × atau Escape.',
    code: `use nyawit_components::extra::SideSheet;
use nyawit_components::general::Key;

let mut detail = SideSheet::new("Detail berkas", "lib.rs — 2.776 baris");
assert!(detail.open);
assert!(detail.handle_key(Key::Escape));
assert!(!detail.open);
detail.show();`,
    api: [
      { symbol: 'SideSheet::new(title, body) / side: SheetSide', desc: 'Menempel di SheetSide::Left atau SheetSide::Right dengan lebar default 320px.' },
      { symbol: 'show() / dismiss() / dismissible: bool', desc: 'Mengatur tampilan panel; jika dismissible == false, dismiss() menolak menutup.' },
      { symbol: 'handle_key(Key)', desc: 'Escape menutup panel bila dismissible.' },
    ],
  },
]
