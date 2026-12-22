//! Kumpulan contoh kode Rust untuk seluruh 68 komponen Nyawit.
//!
//! Dipakai oleh showcase GPUI (`</>`) dan binary sampel `nyawit-showcase`
//! agar setiap komponen langsung memiliki contoh penggunaan nyata.

/// Daftar berurutan `(nama_komponen, cuplikan_rust)` untuk 68 komponen.
pub const COMPONENT_EXAMPLES: &[(&str, &str)] = &[
    (
        "Label",
        r#"use nyawit_components::{Label, Size, Tone};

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
};"#,
    ),
    (
        "Icon",
        r#"use nyawit_components::{Icon, Size};

let ikon_cari = Icon {
    name: "search".into(),
    size: Size::Medium,
};
let ikon_peringatan = Icon {
    name: "warning".into(),
    size: Size::Small,
};"#,
    ),
    (
        "Divider",
        r#"use nyawit_components::Divider;

let pemisah_datar = Divider::horizontal();
let pemisah_tegak = Divider::vertical();
assert_ne!(pemisah_datar, pemisah_tegak);"#,
    ),
    (
        "Avatar",
        r#"use nyawit_components::Avatar;

let sari = Avatar::new("Sari Kusuma");
let adi = Avatar::new("Adi");
assert_eq!(sari.initials(), "SK");
assert_eq!(adi.initials(), "A");"#,
    ),
    (
        "Chip",
        r#"use nyawit_components::{Chip, Tone};

let tag = Chip {
    label: "Rust 2024".into(),
    tone: Tone::Accent,
    removable: true,
};
assert!(tag.removable);"#,
    ),
    (
        "Button",
        r#"use nyawit_components::{Button, ButtonState, Size};
use nyawit_editor_theme::Theme;

let theme = Theme::hutan_siang();
let simpan = Button::filled("Enabled");
let permukaan = Button::surface("Enabled");
let unggah = Button { size: Size::Large, ..Button::filled("Upload") }
    .with_leading_icon("upload");
let nonaktif = Button::filled("Disabled").disabled();
assert_eq!(simpan.style(&theme, ButtonState::Normal).background, theme.primary);
assert!(permukaan.style(&theme, ButtonState::Normal).shadow);
assert_eq!(unggah.height(), 44.0);
assert!(!nonaktif.is_enabled());"#,
    ),
    (
        "IconButton",
        r#"use nyawit_components::{IconButton, Size};

let tombol = IconButton {
    icon: "search".into(),
    tooltip: Some("Cari di berkas (Ctrl+F)".into()),
    size: Size::Small,
    disabled: false,
};
assert_eq!(tombol.icon, "search");"#,
    ),
    (
        "Toggle",
        r#"use nyawit_components::Toggle;

let mut simpan_otomatis = Toggle {
    on: false,
    disabled: false,
};
simpan_otomatis.flip();
assert!(simpan_otomatis.on);"#,
    ),
    (
        "Switch",
        r#"use nyawit_components::Switch;

let mut mode_terang = Switch {
    on: false,
    disabled: false,
};
mode_terang.flip();
assert!(mode_terang.on);"#,
    ),
    (
        "Checkbox",
        r#"use nyawit_components::Checkbox;

let mut pilih_semua = Checkbox {
    checked: false,
    indeterminate: true,
    disabled: false,
    label: Some("Tampilkan minimap".into()),
};
pilih_semua.toggle();
assert!(pilih_semua.checked);
pilih_semua.set_indeterminate();"#,
    ),
    (
        "Tooltip",
        r#"use nyawit_components::Tooltip;

let tip = Tooltip {
    text: "Jalankan test workspace (Ctrl+Shift+T)".into(),
    delay_ms: 400,
};
assert_eq!(tip.delay_ms, 400);"#,
    ),
    (
        "Tab",
        r#"use nyawit_components::Tab;

let tab = Tab {
    title: "main.rs".into(),
    dirty: true,
    closable: true,
};
assert!(tab.dirty);"#,
    ),
    (
        "TabBar",
        r#"use nyawit_components::{Tab, TabBar};

let mut bar = TabBar {
    tabs: vec![
        Tab::new("main.rs"),
        Tab { dirty: true, ..Tab::new("lib.rs") },
    ],
    active: 0,
};
bar.add(Tab::new("theme.rs"));
bar.activate_next();
bar.close(1);"#,
    ),
    (
        "List",
        r#"use nyawit_components::{List, ListItem};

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
daftar.select(2);"#,
    ),
    (
        "TreeView",
        r#"use nyawit_components::TreeNode;

let mut akar = TreeNode::new("crates");
akar.expanded = true;
akar.children.push(TreeNode::new("nyawit-editor"));
akar.children.push(TreeNode::new("nyawit-components"));
assert_eq!(akar.visible_count(), 3);
akar.toggle_visible_at(0);"#,
    ),
    (
        "Scrollbar",
        r#"use nyawit_components::Scrollbar;

let mut gulir = Scrollbar {
    position: 0.0,
    viewport_ratio: 0.25,
    visible: true,
};
gulir.set_position(0.25);
gulir.scroll_by(0.15);
let thumb_px = gulir.thumb_size(200.0);"#,
    ),
    (
        "Breadcrumb",
        r#"use nyawit_components::general::{Breadcrumb, BreadcrumbItem};

let mut jalur = Breadcrumb::from_labels(["nyawit", "crates", "editor", "lib.rs"]);
jalur.push(BreadcrumbItem::new("EditorState"));
jalur.navigate_to(2);
assert_eq!(jalur.path_text(), "nyawit / crates / editor");"#,
    ),
    (
        "Pagination",
        r#"use nyawit_components::general::{Key, Pagination};

let mut paginasi = Pagination::from_items(100, 10);
paginasi.next_page();
paginasi.next_page();
assert_eq!(paginasi.page, 3);
paginasi.handle_key(Key::Left);"#,
    ),
    (
        "SegmentedControl",
        r#"use nyawit_components::general::{Key, SegmentedControl};

let mut segmen = SegmentedControl::from_labels(["Ringkas", "Lengkap", "Diff"]);
segmen.select_next();
assert_eq!(segmen.selected, Some(1));
segmen.handle_key(Key::Right);"#,
    ),
    (
        "Dropdown",
        r#"use nyawit_components::{Dropdown, MenuItem};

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
menu.dismiss();"#,
    ),
    (
        "ContextMenu",
        r#"use nyawit_components::{ContextMenu, MenuItem};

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
menu.next();"#,
    ),
    (
        "Popover",
        r#"use nyawit_components::Popover;

let pop = Popover {
    title: Some("Pintasan Editor".into()),
    body: "Tekan Ctrl+/ untuk komentar baris atau Ctrl+D seleksi kata.".into(),
    open: true,
};
assert!(pop.open);"#,
    ),
    (
        "Modal",
        r#"use nyawit_components::Modal;

let mut modal = Modal {
    title: "Simpan Perubahan?".into(),
    body: "Berkas main.rs memiliki perubahan yang belum disimpan.".into(),
    dismissible: true,
    open: true,
};
modal.dismiss();
assert!(!modal.open);"#,
    ),
    (
        "Notification",
        r#"use nyawit_components::{Notification, Tone};

let notif = Notification {
    title: "Berkas Tersimpan".into(),
    body: "Perubahan di main.rs berhasil ditulis ke disk.".into(),
    tone: Tone::Success,
    timeout_ms: Some(3_000),
};"#,
    ),
    (
        "Banner",
        r#"use nyawit_components::{Banner, Tone};

let mut banner = Banner {
    message: "Mode baca-saja aktif: sunting dinonaktifkan sementara.".into(),
    tone: Tone::Warning,
    dismissible: true,
    dismissed: false,
};
banner.dismiss();"#,
    ),
    (
        "Callout",
        r#"use nyawit_components::{Callout, Tone};

let callout = Callout {
    title: Some("Catatan Keamanan".into()),
    body: "Pastikan token akses tidak ikut di-commit ke repositori.".into(),
    tone: Tone::Accent,
};"#,
    ),
    (
        "DataTable",
        r#"use nyawit_components::DataTable;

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
tabel.sort_by(0);"#,
    ),
    (
        "TextField",
        r#"use nyawit_components::TextField;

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
input.clear();"#,
    ),
    (
        "ProgressBar",
        r#"use nyawit_components::general::ProgressBar;

let mut prog = ProgressBar::new(0.25);
prog.advance(0.45);
assert_eq!(prog.percent_text(), "70%");
prog.complete();"#,
    ),
    (
        "Spinner",
        r#"use nyawit_components::general::Spinner;

let mut spin = Spinner::new();
spin.start();
spin.tick(0.1);
assert!(spin.running);
spin.stop();"#,
    ),
    (
        "Slider",
        r#"use nyawit_components::general::{Key, Slider};

let mut ukuran_font = Slider::new(14.0, 10.0, 24.0).with_step(1.0);
ukuran_font.increment();
ukuran_font.handle_key(Key::Home);"#,
    ),
    (
        "RadioGroup",
        r#"use nyawit_components::general::{Key, RadioGroup};

let mut pilih_tema = RadioGroup::from_labels(["Hutan Malam", "Hutan Siang", "Kontras"]);
pilih_tema.select(1);
pilih_tema.handle_key(Key::Down);"#,
    ),
    (
        "Accordion",
        r#"use nyawit_components::general::Accordion;

let mut akordeon = Accordion::from_pairs([
    ("Tampilan Editor", "Atur ukuran font, minimap, dan nomor baris relatif."),
    ("Pintasan Keyboard", "Ctrl+F cari, Ctrl+/ komentar, Ctrl+D seleksi kata."),
]);
akordeon.toggle(0);
akordeon.allow_multiple = true;
akordeon.expand_all();"#,
    ),
    (
        "Splitter",
        r#"use nyawit_components::general::Splitter;

let mut pemisah = Splitter::new(0.55);
let kiri = pemisah.first_size(1200.0);
let kanan = pemisah.second_size(1200.0);
assert!(kiri > kanan);
pemisah.nudge(0.05);"#,
    ),
    (
        "Thumbnail",
        r#"use nyawit_components::general::Thumbnail;

let mut thumb = Thumbnail::new("docs/previews/code-editor.png", "Pratinjau");
thumb.toggle_selected();
assert!(thumb.selected);"#,
    ),
    (
        "MarkdownPreview",
        r###"use nyawit_components::general::MarkdownPreview;

let mut preview = MarkdownPreview::new(
    "# Panduan Nyawit\n\nGunakan `EditorState` dengan [tema Hutan](docs/README.md).",
);
assert_eq!(preview.headings().len(), 1);
preview.set_source("## Bagian Baru\nIsi ringkas");"###,
    ),
    (
        "Facepile",
        r#"use nyawit_components::collab::{Facepile, ParticipantAvatar};

let mut kolaborator = Facepile::new(vec![
    ParticipantAvatar::new("Sari Kusuma", 0),
    ParticipantAvatar::new("Budi Santoso", 1),
    ParticipantAvatar::new("Rina Wijaya", 2),
    ParticipantAvatar::new("Dewi Lestari", 3),
]);
kolaborator.max_visible = 3;
assert_eq!(kolaborator.overflow_label().as_deref(), Some("+1"));"#,
    ),
    (
        "ParticipantAvatar",
        r#"use nyawit_components::collab::{ParticipantAvatar, PresenceStatus};

let mut peserta = ParticipantAvatar::new("Budi Santoso", 1);
peserta.status = PresenceStatus::Online;
peserta.speaking = true;
assert!(peserta.ring_visible());"#,
    ),
    (
        "AgentPanel",
        r#"use nyawit_components::collab::{AgentPanel, AgentThread};

let mut panel = AgentPanel::new();
panel.add_thread(AgentThread::new("t1", "Refactor Highlighter"));
panel.prompt.insert("Tambahkan contoh lengkap di docs");
let terkirim = panel.submit_prompt();
assert!(terkirim.is_some());"#,
    ),
    (
        "KeybindingDisplay",
        r#"use nyawit_components::collab::{KeybindingDisplay, Platform};

let simpan = KeybindingDisplay::parse("Ctrl+S", Platform::Linux).unwrap();
assert_eq!(simpan.format(), "Ctrl+S");"#,
    ),
    (
        "DiagnosticIndicator",
        r#"use nyawit_components::collab::{
    DiagnosticCounts, DiagnosticIndicator, DiagnosticSeverity,
};

let hitungan = DiagnosticCounts::from_severities([
    DiagnosticSeverity::Error,
    DiagnosticSeverity::Warning,
]);
let indikator = DiagnosticIndicator::new(hitungan);
assert_eq!(indikator.counts.errors, 1);"#,
    ),
    (
        "GitStatusIndicator",
        r#"use nyawit_components::collab::{GitFileStatus, GitStatusIndicator, GitStatusSummary};

let mut berkas = GitStatusIndicator::new("src/view.rs", GitFileStatus::Modified);
berkas.staged = true;
berkas.additions = 48;
berkas.deletions = 12;
let ringkasan = GitStatusSummary::from_indicators(&[berkas.clone()]);
assert_eq!(berkas.diff_label().as_deref(), Some("+48 −12"));
assert_eq!(ringkasan.modified, 1);"#,
    ),
    (
        "GitLogGraph",
        r#"use nyawit_components::git_graph::{git_lane_color, GitGraphCommit, GitLogGraph};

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
);"#,
    ),
    (
        "Gutter",
        r#"use nyawit_components::editor_advanced::{FoldMarker, GitMarker, Gutter, Severity};

let mut gutter = Gutter::new(20);
gutter.relative_line_numbers = true;
gutter.set_current_line(Some(5));
gutter.set_fold(3, Some(FoldMarker::Expanded));
gutter.set_git(5, Some(GitMarker::Modified));
gutter.raise_diagnostic(8, Severity::Error);
gutter.toggle_fold(3);"#,
    ),
    (
        "Minimap",
        r#"use nyawit_components::editor_advanced::Minimap;

let mut minimap = Minimap::new(120, 24);
minimap.set_viewport(30, 24);
let target = minimap.click_row(12);
assert!(target.unwrap_or(0) > 0);"#,
    ),
    (
        "InlineDiagnostics",
        r#"use nyawit_components::editor_advanced::{Diagnostic, InlineDiagnostics, Severity};

let mut diag = InlineDiagnostics::new();
diag.add(Diagnostic::new(12, Severity::Error, "tipe tidak cocok"));
diag.add(Diagnostic::new(5, Severity::Warning, "variabel tak terpakai"));
assert_eq!(diag.affected_lines(), vec![5, 12]);"#,
    ),
    (
        "CompletionPopup",
        r#"use nyawit_components::editor_advanced::{
    CompletionItem, CompletionKind, CompletionPopup,
};

let mut popup = CompletionPopup::new(vec![
    CompletionItem::new("println!", CompletionKind::Snippet),
    CompletionItem::new("EditorState", CompletionKind::Type),
]);
popup.open_with("ed");
popup.select_next();
let sisip = popup.accept_insert_text();"#,
    ),
    (
        "HoverPopup",
        r#"use nyawit_components::editor_advanced::HoverPopup;

let mut hover = HoverPopup::new("Menyimpan buffer aktif beserta riwayat undo.")
    .with_title("fn EditorState::apply");
hover.show(12, 8);
let _pos = hover.position_px(20.0, 8.5, 48.0, 400.0);"#,
    ),
    (
        "FindReplaceBar",
        r#"use nyawit_components::editor_advanced::FindReplaceBar;

let teks = "let pohon = 10;\nlet pohon_baru = pohon + 5;";
let mut cari = FindReplaceBar::new();
cari.open(true);
cari.set_query("pohon");
cari.set_replacement("sawit");
cari.search(teks);
let (hasil, jumlah) = cari.replace_all(teks);
assert_eq!(jumlah, 3);"#,
    ),
    (
        "CodeEditor",
        r#"use nyawit_editor::{Action, EditorState, Language, Position, Selection, Theme};

let mut state = EditorState::with_text(
    "fn main() {\n    let salam = \"Halo Nyawit\";\n    println!(\"{salam}\");\n}\n",
    Language::Rust,
);
state.set_theme(Theme::hutan_malam());
state.set_selection(Selection::new(20, 25));
assert_eq!(state.selected_text(), "salam");

state.apply(Action::Insert("pesan".into()));
state.apply(Action::Undo);
assert_eq!(state.cursor_position(), Position::new(1, 13));"#,
    ),
    (
        "Badge",
        r#"use nyawit_components::material3::Badge;

let titik = Badge::dot();
let angka = Badge::count(24);
let penuh = Badge::count(1500);
assert!(titik.is_dot());
assert_eq!(angka.label().as_deref(), Some("24"));
assert_eq!(penuh.label().as_deref(), Some("999+"));"#,
    ),
    (
        "Fab",
        r#"use nyawit_components::material3::{Fab, FabSize};

let mut fab = Fab::new("+");
fab.size = FabSize::Large;
assert_eq!(fab.size.diameter(), 96.0);"#,
    ),
    (
        "ExtendedFab",
        r#"use nyawit_components::material3::ExtendedFab;

let mut fab = ExtendedFab::new("Tulis").with_icon("✎");
assert!(fab.expanded);
assert!(!fab.toggle_expanded());"#,
    ),
    (
        "Card",
        r#"use nyawit_components::material3::{Card, CardVariant};

let mut kartu = Card::new("Hutan Nyawit", "Ringkasan kondisi hutan hari ini.");
kartu.variant = CardVariant::Outlined;
kartu.actions = vec!["Bagikan".into(), "Jelajahi".into()];
assert_eq!(kartu.actions.len(), 2);"#,
    ),
    (
        "NavigationBar",
        r#"use nyawit_components::material3::{Badge, NavigationBar, NavigationItem};

let mut bar = NavigationBar::new(vec![
    NavigationItem::new("⌂", "Beranda"),
    NavigationItem::new("✉", "Pesan").with_badge(Badge::count(3)),
]);
assert!(bar.select(1));
assert_eq!(bar.selected_item().unwrap().label, "Pesan");"#,
    ),
    (
        "NavigationRail",
        r#"use nyawit_components::material3::{NavigationItem, NavigationRail};

let mut rail = NavigationRail::new(vec![
    NavigationItem::new("⌂", "Beranda"),
    NavigationItem::new("⌕", "Cari"),
]);
assert!(rail.select(1));"#,
    ),
    (
        "NavigationDrawer",
        r#"use nyawit_components::material3::{Badge, NavigationDrawer, NavigationItem};

let mut drawer = NavigationDrawer::new(vec![
    NavigationItem::new("✉", "Kotak masuk").with_badge(Badge::count(24)),
    NavigationItem::new("➤", "Terkirim"),
]);
drawer.title = Some("Surat".into());
drawer.open = true;
assert!(drawer.select(1));"#,
    ),
    (
        "TopAppBar",
        r#"use nyawit_components::material3::{TopAppBar, TopAppBarVariant};

let mut bar = TopAppBar::new("Hutan Nyawit");
bar.variant = TopAppBarVariant::Large;
bar.actions = vec!["⌕".into(), "⋮".into()];
assert_eq!(bar.variant.height(), 152.0);"#,
    ),
    (
        "BottomAppBar",
        r#"use nyawit_components::material3::BottomAppBar;

let mut bar = BottomAppBar::new(vec!["☰".into(), "⌕".into(), "★".into()]);
bar.fab_icon = Some("+".into());
assert_eq!(bar.height(), 80.0);"#,
    ),
    (
        "SearchBar",
        r#"use nyawit_components::material3::SearchBar;

let mut cari = SearchBar::new("Cari di Nyawit");
cari.set_query("sawit");
assert_eq!(cari.query, "sawit");
cari.clear();
assert!(cari.query.is_empty());"#,
    ),
    (
        "SearchView",
        r#"use nyawit_components::material3::SearchView;

let mut view = SearchView::new("Cari", vec!["sawit".into(), "sagu".into(), "hutan".into()]);
view.activate();
view.bar.set_query("sa");
assert_eq!(view.filtered().len(), 2);"#,
    ),
    (
        "Dialog",
        r#"use nyawit_components::material3::Dialog;

let mut dialog = Dialog::basic("Hapus berkas?", "Tindakan ini tidak bisa diurungkan.");
dialog.open = true;
dialog.confirm();
assert!(!dialog.open);"#,
    ),
    (
        "BottomSheet",
        r#"use nyawit_components::material3::BottomSheet;

let mut sheet = BottomSheet::new("Pilihan berbagi");
sheet.set_fraction(0.5);
assert!(sheet.open);
sheet.dismiss();
assert!(!sheet.open);"#,
    ),
    (
        "Snackbar",
        r#"use nyawit_components::material3::{Snackbar, SnackbarHost};

let mut host = SnackbarHost::default();
host.show(Snackbar::new("Berkas dihapus").with_action("Urungkan"));
assert!(host.current.is_some());
host.dismiss_current();
assert!(host.current.is_none());"#,
    ),
    (
        "DatePicker",
        r#"use nyawit_components::material3::DatePicker;

let mut tanggal = DatePicker::new(2026, 12);
assert_eq!(tanggal.days_in_month(), 31);
assert!(tanggal.select_day(16));
assert_eq!(tanggal.selected_text().as_deref(), Some("16 Desember 2026"));"#,
    ),
    (
        "TimePicker",
        r#"use nyawit_components::material3::TimePicker;

let mut waktu = TimePicker::new(22, 45);
waktu.add_minutes(30);
assert_eq!(waktu.text(), "23:15");"#,
    ),
    (
        "Carousel",
        r#"use nyawit_components::material3::{Carousel, CarouselItem};

let mut carousel = Carousel::new(vec![
    CarouselItem::new("Hutan hujan"),
    CarouselItem::new("Sungai"),
]);
assert_eq!(carousel.next_item(), 1);
assert_eq!(carousel.current().unwrap().title, "Sungai");"#,
    ),
    (
        "ProgressIndicator",
        r#"use nyawit_components::material3::ProgressIndicator;

let linear = ProgressIndicator::linear(0.7);
let circular = ProgressIndicator::circular(0.25);
assert_eq!(linear.fraction(), 0.7);
assert_eq!(circular.fraction(), 0.25);"#,
    ),
];

/// Mengambil contoh kode Rust untuk komponen tertentu berdasarkan namanya.
pub fn code_example_for(name: &str) -> Option<&'static str> {
    COMPONENT_EXAMPLES
        .iter()
        .find(|(component, _)| component.eq_ignore_ascii_case(name))
        .map(|(_, code)| *code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn covers_all_catalog_components() {
        assert_eq!(COMPONENT_EXAMPLES.len(), nyawit_components::CATALOG.len());
        for name in nyawit_components::CATALOG {
            let code = code_example_for(name)
                .unwrap_or_else(|| panic!("contoh kode untuk `{name}` belum ada"));
            assert!(!code.trim().is_empty(), "contoh `{name}` kosong");
        }
    }
}
