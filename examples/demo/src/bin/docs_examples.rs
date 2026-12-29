//! Semua contoh kode di dokumentasi (`docs/components/*.md`).
//! File ini diverifikasi oleh compiler melalui `cargo run -p nyawit-editor-demo --bin docs_examples`.

use nyawit_components::collab::{
    AgentPanel, AgentThread, DiagnosticCounts, DiagnosticIndicator, DiagnosticSeverity, Facepile,
    GitFileStatus, GitStatusIndicator, GitStatusSummary, KeybindingDisplay, ParticipantAvatar,
    Platform, PresenceStatus,
};
use nyawit_components::editor_advanced::{
    CompletionItem, CompletionKind, CompletionPopup, Diagnostic, FindReplaceBar, FoldMarker,
    GitMarker, Gutter, HoverPopup, InlineDiagnostics, Minimap, Severity,
};
use nyawit_components::extra::{
    ButtonGroup, ColorPicker, FabMenu, MenuAction, NumberInput, RangeSlider, Select, SelectOption,
    SideSheet, SplitButton,
};
use nyawit_components::general::{
    Accordion, Breadcrumb, BreadcrumbItem, Key, MarkdownPreview, Pagination, ProgressBar,
    RadioGroup, SegmentedControl, Slider, Spinner, Splitter, Thumbnail,
};
use nyawit_components::git_graph::{git_lane_color, GitGraphCommit, GitLogGraph};
use nyawit_components::material3::{
    Badge, BottomAppBar, BottomSheet, Card, CardVariant, Carousel, CarouselItem, DatePicker,
    Dialog, ExtendedFab, Fab, FabSize, NavigationBar, NavigationDrawer, NavigationItem,
    NavigationRail, ProgressIndicator, SearchBar, SearchView, Snackbar, SnackbarHost, TimePicker,
    TopAppBar, TopAppBarVariant,
};
use nyawit_components::style::{
    ComponentColors, ComponentState, CornerRadius, Density, Padding, StateColors, StyleExt,
    TransformOrigin,
};
use nyawit_components::{
    Avatar, Banner, Button, ButtonState, Callout, Checkbox, Chip, ContextMenu, DataTable, Divider,
    Dropdown, Icon, IconButton, Label, List, ListItem, MenuItem, Modal, Notification, Popover,
    Scrollbar, Size, Switch, Tab, TabBar, TextField, Toggle, Tone, Tooltip, TreeNode,
};
use nyawit_editor::{
    Action, Color, EditorState, FindQuery, Language, LanguageConfig, LanguageDefinition,
    LanguageId, LanguageRegistry, Position, Selection, Theme, TokenRule,
};

fn main() {
    // Dasar
    contoh_label();
    contoh_icon();
    contoh_divider();
    contoh_avatar();
    contoh_chip();

    // Kontrol
    contoh_button();
    contoh_icon_button();
    contoh_toggle();
    contoh_switch();
    contoh_checkbox();
    contoh_tooltip();

    // Navigasi
    contoh_tab();
    contoh_tab_bar();
    contoh_list();
    contoh_tree_view();
    contoh_scrollbar();
    contoh_breadcrumb();
    contoh_pagination();
    contoh_segmented_control();

    // Overlay
    contoh_dropdown();
    contoh_context_menu();
    contoh_popover();
    contoh_modal();
    contoh_notification();
    contoh_banner();
    contoh_callout();

    // Data & Input
    contoh_data_table();
    contoh_text_field();
    contoh_progress_bar();
    contoh_spinner();
    contoh_slider();
    contoh_radio_group();
    contoh_accordion();
    contoh_splitter();
    contoh_thumbnail();
    contoh_markdown_preview();

    // Kolaborasi & Agen
    contoh_facepile();
    contoh_participant_avatar();
    contoh_agent_panel();
    contoh_keybinding_display();

    // Diagnostik & Git
    contoh_diagnostic_indicator();
    contoh_git_status_indicator();
    contoh_git_log_graph();

    // Editor & CodeEditor
    contoh_gutter();
    contoh_minimap();
    contoh_inline_diagnostics();
    contoh_completion_popup();
    contoh_hover_popup();
    contoh_find_replace_bar();
    contoh_code_editor();
    contoh_bahasa_custom();
    contoh_override_capture();
    contoh_multi_kursor();
    contoh_cari_ganti_regex();
    contoh_folding_bracket();

    // Material Design 3
    contoh_m3_badge();
    contoh_m3_fab();
    contoh_m3_extendedfab();
    contoh_m3_card();
    contoh_m3_navigationbar();
    contoh_m3_navigationrail();
    contoh_m3_navigationdrawer();
    contoh_m3_topappbar();
    contoh_m3_bottomappbar();
    contoh_m3_searchbar();
    contoh_m3_searchview();
    contoh_m3_dialog();
    contoh_m3_bottomsheet();
    contoh_m3_snackbar();
    contoh_m3_datepicker();
    contoh_m3_timepicker();
    contoh_m3_carousel();
    contoh_m3_progressindicator();

    // Tambahan (extra)
    contoh_select();
    contoh_number_input();
    contoh_color_picker();
    contoh_range_slider();
    contoh_split_button();
    contoh_button_group();
    contoh_fab_menu();
    contoh_side_sheet();

    // Kustomisasi per-komponen & scale
    contoh_kustomisasi_per_komponen();
    contoh_scale_visual();
    contoh_density_font_scale();

    println!("Semua 76 contoh komponen dan 8 contoh panduan di dokumentasi terverifikasi!");
}

// --- Dasar ---

fn contoh_label() {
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
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = judul.view(&theme);
}

fn contoh_icon() {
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
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = ikon_cari.view(&theme);
}

fn contoh_divider() {
    let pemisah_datar = Divider::horizontal();
    let pemisah_tegak = Divider::vertical();
    assert_ne!(pemisah_datar, pemisah_tegak);
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = pemisah_datar.view(&theme);
}

fn contoh_avatar() {
    let sari = Avatar::new("Sari Kusuma");
    let adi = Avatar::new("Adi");
    assert_eq!(sari.initials(), "SK");
    assert_eq!(adi.initials(), "A");
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = sari.view(&theme);
}

fn contoh_chip() {
    let tag = Chip {
        label: "Rust 2024".into(),
        tone: Tone::Accent,
        removable: true,
    };
    assert_eq!(tag.label, "Rust 2024");
    assert!(tag.removable);
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = tag.view(&theme);
}

// --- Kontrol ---

fn contoh_button() {
    let theme = nyawit_editor_theme::Theme::hutan_siang();
    let simpan = Button::filled("Enabled");
    let permukaan = Button::surface("Enabled");
    let unggah = Button {
        size: Size::Large,
        ..Button::filled("Upload")
    }
    .with_leading_icon("upload");
    let nonaktif = Button::filled("Disabled").disabled();
    assert_eq!(
        simpan
            .style(&theme, ButtonState::Normal)
            .background
            .to_hex(),
        "#0375D2"
    );
    assert!(permukaan.style(&theme, ButtonState::Normal).shadow);
    assert_eq!(unggah.height(), 44.0);
    assert!(!nonaktif.is_enabled());
    // Tampilan iced native:
    let _element = simpan.view(&theme);
}

fn contoh_icon_button() {
    let tombol = IconButton {
        icon: "search".into(),
        tooltip: Some("Cari di berkas (Ctrl+F)".into()),
        size: Size::Small,
        disabled: false,
    };
    assert_eq!(tombol.icon, "search");
    assert_eq!(tombol.tooltip.as_deref(), Some("Cari di berkas (Ctrl+F)"));
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = tombol.view(&theme);
}

fn contoh_toggle() {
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
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = simpan_otomatis.view(&theme);
}

fn contoh_switch() {
    let mut mode_terang = Switch {
        on: false,
        disabled: false,
    };
    mode_terang.flip();
    assert!(mode_terang.on);
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = mode_terang.view(&theme);
}

fn contoh_checkbox() {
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
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = pilih_semua.view(&theme);
}

fn contoh_tooltip() {
    let tip = Tooltip {
        text: "Jalankan test workspace (Ctrl+Shift+T)".into(),
        delay_ms: 400,
    };
    assert_eq!(tip.delay_ms, 400);
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = tip.view(&theme);
}

// --- Navigasi ---

fn contoh_tab() {
    let tab = Tab {
        title: "main.rs".into(),
        dirty: true,
        closable: true,
    };
    assert!(tab.dirty);
    assert!(tab.closable);
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = tab.view(&theme);
}

fn contoh_tab_bar() {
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
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = bar.view(&theme);
}

fn contoh_list() {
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
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = daftar.view(&theme);
}

fn contoh_tree_view() {
    let mut akar = TreeNode::new("crates");
    akar.expanded = true;
    akar.children.push(TreeNode::new("nyawit-editor"));
    akar.children.push(TreeNode::new("nyawit-components"));
    assert_eq!(akar.visible_count(), 3);

    let entri = akar.visible_entries();
    assert_eq!(entri.len(), 3);
    akar.toggle_visible_at(0);
    assert_eq!(akar.visible_count(), 1);
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = akar.view(&theme);
}

fn contoh_scrollbar() {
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
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = gulir.view(&theme);
}

fn contoh_breadcrumb() {
    let mut jalur = Breadcrumb::from_labels(["nyawit", "crates", "editor", "lib.rs"]);
    jalur.push(BreadcrumbItem::new("EditorState"));
    assert_eq!(
        jalur.path_text(),
        "nyawit / crates / editor / lib.rs / EditorState"
    );
    jalur.navigate_to(2);
    assert_eq!(jalur.path_text(), "nyawit / crates / editor");
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = jalur.view(&theme);
}

fn contoh_pagination() {
    let mut paginasi = Pagination::from_items(100, 10);
    paginasi.next_page();
    paginasi.next_page();
    assert_eq!(paginasi.page, 3);
    assert!(paginasi.item_range().is_some());
    paginasi.handle_key(Key::Left);
    assert_eq!(paginasi.page, 2);
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = paginasi.view(&theme);
}

fn contoh_segmented_control() {
    let mut segmen = SegmentedControl::from_labels(["Ringkas", "Lengkap", "Diff"]);
    segmen.select_next();
    assert_eq!(segmen.selected, Some(1));
    segmen.handle_key(Key::Right);
    assert_eq!(segmen.selected, Some(2));
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = segmen.view(&theme);
}

// --- Overlay ---

fn contoh_dropdown() {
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
    assert_eq!(
        menu.highlighted_item().map(|i| i.label.as_str()),
        Some("Simpan")
    );
    menu.dismiss();
    assert!(!menu.open);
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = menu.view(&theme);
}

fn contoh_context_menu() {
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
    assert_eq!(
        menu.highlighted_item().map(|i| i.label.as_str()),
        Some("Potong")
    );
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = menu.view(&theme);
}

fn contoh_popover() {
    let pop = Popover {
        title: Some("Pintasan Editor".into()),
        body: "Tekan Ctrl+/ untuk komentar baris atau Ctrl+D untuk seleksi kata.".into(),
        open: true,
    };
    assert!(pop.open);
    assert_eq!(pop.title.as_deref(), Some("Pintasan Editor"));
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = pop.view(&theme);
}

fn contoh_modal() {
    let mut modal = Modal {
        title: "Simpan Perubahan?".into(),
        body: "Berkas main.rs memiliki perubahan yang belum disimpan.".into(),
        dismissible: true,
        open: true,
    };
    assert!(modal.open);
    modal.dismiss();
    assert!(!modal.open);
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = modal.view(&theme);
}

fn contoh_notification() {
    let notif = Notification {
        title: "Berkas Tersimpan".into(),
        body: "Perubahan di main.rs berhasil ditulis ke disk.".into(),
        tone: Tone::Success,
        timeout_ms: Some(3_000),
    };
    assert_eq!(notif.tone, Tone::Success);
    assert_eq!(notif.timeout_ms, Some(3_000));
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = notif.view(&theme);
}

fn contoh_banner() {
    let mut banner = Banner {
        message: "Mode baca-saja aktif: sunting dinonaktifkan sementara.".into(),
        tone: Tone::Warning,
        dismissible: true,
        dismissed: false,
    };
    banner.dismiss();
    assert!(banner.dismissed);
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = banner.view(&theme);
}

fn contoh_callout() {
    let callout = Callout {
        title: Some("Catatan Keamanan".into()),
        body: "Pastikan token akses tidak ikut di-commit ke repositori.".into(),
        tone: Tone::Accent,
    };
    assert_eq!(callout.tone, Tone::Accent);
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = callout.view(&theme);
}

// --- Data & Input ---

fn contoh_data_table() {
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
    assert_eq!(tabel.rows[0][0], "Cargo.toml");
    assert_eq!(tabel.sort_column, Some(0));
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = tabel.view(&theme);
}

fn contoh_text_field() {
    let mut input = TextField {
        value: String::new(),
        placeholder: "Cari simbol atau ketik perintah...".into(),
        secret: false,
        disabled: false,
        error: None,
    };
    input.set_value("EditorState");
    assert_eq!(input.display(), "EditorState");
    input.toggle_secret();
    assert_eq!(input.display(), "•••••••••••");
    input.clear();
    assert_eq!(input.value, "");
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = input.view(&theme);
}

fn contoh_progress_bar() {
    let mut prog = ProgressBar::new(0.25);
    prog.advance(0.45);
    assert_eq!(prog.percent_text(), "70%");
    prog.complete();
    assert_eq!(prog.percent_text(), "100%");
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = prog.view(&theme);
}

fn contoh_spinner() {
    let mut spin = Spinner::new();
    spin.start();
    spin.tick(0.1);
    spin.tick(0.1);
    assert!(spin.running);
    assert!(spin.fraction() > 0.0);
    spin.stop();
    assert!(!spin.running);
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = spin.view(&theme);
}

fn contoh_slider() {
    let mut ukuran_font = Slider::new(14.0, 10.0, 24.0).with_step(1.0);
    ukuran_font.increment();
    assert!((ukuran_font.value - 15.0).abs() < 1e-6);
    ukuran_font.handle_key(Key::Home);
    assert!((ukuran_font.value - 10.0).abs() < 1e-6);
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = ukuran_font.view(&theme);
}

fn contoh_radio_group() {
    let mut pilih_tema = RadioGroup::from_labels(["Hutan Malam", "Hutan Siang", "Kontras Tinggi"]);
    pilih_tema.select(1);
    assert_eq!(pilih_tema.selected_value(), Some("Hutan Siang"));
    pilih_tema.handle_key(Key::Down);
    assert_eq!(pilih_tema.selected, Some(2));
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = pilih_tema.view(&theme);
}

fn contoh_accordion() {
    let mut akordeon = Accordion::from_pairs([
        (
            "Tampilan Editor",
            "Atur ukuran font, minimap, dan nomor baris relatif.",
        ),
        (
            "Pintasan Keyboard",
            "Ctrl+F cari, Ctrl+/ komentar, Ctrl+D seleksi kata.",
        ),
    ]);
    akordeon.toggle(0);
    assert!(akordeon.items[0].expanded);
    akordeon.allow_multiple = true;
    akordeon.expand_all();
    assert!(akordeon.items.iter().all(|s| s.expanded));
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = akordeon.view(&theme);
}

fn contoh_splitter() {
    let mut pemisah = Splitter::new(0.55);
    let kiri = pemisah.first_size(1200.0);
    let kanan = pemisah.second_size(1200.0);
    assert!(kiri > kanan);
    pemisah.nudge(0.05);
    assert!((pemisah.ratio - 0.60).abs() < 1e-4);
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = pemisah.view(&theme);
}

fn contoh_thumbnail() {
    let mut thumb = Thumbnail::new("docs/previews/code-editor.png", "Pratinjau CodeEditor");
    thumb.toggle_selected();
    assert!(thumb.selected);
    assert!(thumb.edge() > 0.0);
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = thumb.view(&theme);
}

fn contoh_markdown_preview() {
    let mut preview = MarkdownPreview::new(
        "# Panduan Nyawit\n\nGunakan `EditorState` dengan [tema Hutan](docs/README.md).",
    );
    assert_eq!(preview.headings().len(), 1);
    assert_eq!(preview.links().len(), 1);
    assert!(preview.word_count() >= 7);
    preview.set_source("## Bagian Baru\nIsi ringkas");
    assert_eq!(preview.headings()[0].0, 2);
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = preview.view(&theme);
}

// --- Kolaborasi & Agen ---

fn contoh_facepile() {
    let mut kolaborator = Facepile::new(vec![
        ParticipantAvatar::new("Sari Kusuma", 0),
        ParticipantAvatar::new("Budi Santoso", 1),
        ParticipantAvatar::new("Rina Wijaya", 2),
        ParticipantAvatar::new("Dewi Lestari", 3),
    ]);
    kolaborator.max_visible = 3;
    assert_eq!(kolaborator.visible_participants().len(), 3);
    assert_eq!(kolaborator.overflow_label().as_deref(), Some("+1"));
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = kolaborator.view(&theme);
}

fn contoh_participant_avatar() {
    let mut peserta = ParticipantAvatar::new("Budi Santoso", 1);
    peserta.status = PresenceStatus::Online;
    peserta.speaking = true;
    assert!(peserta.ring_visible());
    assert!(!peserta.accessibility_label().is_empty());
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = peserta.view(&theme);
}

fn contoh_agent_panel() {
    let mut panel = AgentPanel::new();
    let thread = AgentThread::new("t1", "Refactor Highlighter");
    panel.add_thread(thread);
    panel.prompt.insert("Tambahkan contoh lengkap di docs");
    let terkirim = panel.submit_prompt();
    assert_eq!(
        terkirim.as_deref(),
        Some("Tambahkan contoh lengkap di docs")
    );
    assert!(panel.active_thread().is_some());
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = panel.view(&theme);
}

fn contoh_keybinding_display() {
    let simpan = KeybindingDisplay::parse("Ctrl+S", Platform::Linux).unwrap();
    let komentar = KeybindingDisplay::parse("Ctrl+/", Platform::Windows).unwrap();
    assert_eq!(simpan.format(), "Ctrl+S");
    assert_eq!(komentar.format(), "Ctrl+/");
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = simpan.view(&theme);
}

// --- Diagnostik & Git ---

fn contoh_diagnostic_indicator() {
    let hitungan = DiagnosticCounts::from_severities([
        DiagnosticSeverity::Error,
        DiagnosticSeverity::Error,
        DiagnosticSeverity::Warning,
        DiagnosticSeverity::Info,
    ]);
    let indikator = DiagnosticIndicator::new(hitungan);
    assert_eq!(indikator.counts.errors, 2);
    assert_eq!(indikator.counts.warnings, 1);
    assert!(!indikator.counts.compact_label().is_empty());
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = indikator.view(&theme);
}

fn contoh_git_status_indicator() {
    let mut berkas = GitStatusIndicator::new("src/view.rs", GitFileStatus::Modified);
    berkas.staged = true;
    berkas.additions = 48;
    berkas.deletions = 12;
    let ringkasan = GitStatusSummary::from_indicators(&[berkas.clone()]);
    assert_eq!(berkas.file_name(), "view.rs");
    assert_eq!(berkas.diff_label().as_deref(), Some("+48 −12"));
    assert_eq!(ringkasan.modified, 1);
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = berkas.view(&theme);
}

fn contoh_git_log_graph() {
    let commits = vec![
        GitGraphCommit::new("merge", ["main", "feature"]).head(),
        GitGraphCommit::new("main", ["base"]),
        GitGraphCommit::new("feature", ["base"]),
        GitGraphCommit::new("base", [] as [&str; 0]),
    ];
    let grafik = GitLogGraph::new(&commits);
    assert_eq!(grafik.rows[0].lane, 0, "HEAD selalu di lane 0");
    assert_eq!(grafik.lanes(), 2);
    assert_ne!(
        git_lane_color(grafik.rows[0].color, true),
        git_lane_color(grafik.rows[2].color, true),
        "branch yang berdekatan berbeda warna"
    );
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = grafik.view(&theme);
}

// --- Editor & CodeEditor ---

fn contoh_gutter() {
    let mut gutter = Gutter::new(20);
    gutter.relative_line_numbers = true;
    gutter.set_current_line(Some(5));
    gutter.set_fold(3, Some(FoldMarker::Expanded));
    gutter.set_git(5, Some(GitMarker::Modified));
    gutter.raise_diagnostic(8, Severity::Error);
    assert_eq!(gutter.line_number_label(5).as_deref(), Some("6"));
    assert_eq!(gutter.line_number_label(7).as_deref(), Some("2"));
    gutter.toggle_fold(3);
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = gutter.view(&theme);
}

fn contoh_minimap() {
    let mut minimap = Minimap::new(120, 24);
    minimap.set_viewport(30, 24);
    let target_baris = minimap.click_row(12);
    assert!(target_baris.unwrap_or(0) > 0);
    let _rect = minimap.viewport_rect();
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = minimap.view(&theme);
}

fn contoh_inline_diagnostics() {
    let mut diag = InlineDiagnostics::new();
    diag.add(Diagnostic::new(
        12,
        Severity::Error,
        "tipe tidak cocok: mengharapkan `u32`",
    ));
    diag.add(Diagnostic::new(
        5,
        Severity::Warning,
        "variabel tidak pernah dibaca",
    ));
    assert_eq!(diag.for_line(12).len(), 1);
    assert_eq!(diag.affected_lines(), vec![5, 12]);
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = diag.view(&theme);
}

fn contoh_completion_popup() {
    let mut popup = CompletionPopup::new(vec![
        CompletionItem::new("println!", CompletionKind::Snippet),
        CompletionItem::new("EditorState", CompletionKind::Type),
        CompletionItem::new("ensure_cursor_visible", CompletionKind::Method),
    ]);
    popup.open_with("ed");
    popup.select_next();
    let teks = popup.accept_insert_text();
    assert!(teks.is_some());
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = popup.view(&theme);
}

fn contoh_hover_popup() {
    let mut hover = HoverPopup::new("Menyimpan buffer aktif beserta riwayat undo.")
        .with_title("fn EditorState::apply");
    hover.show(12, 8);
    assert!(hover.open);
    let _posisi = hover.position_px(20.0, 8.5, 48.0, 400.0);
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = hover.view(&theme);
}

fn contoh_find_replace_bar() {
    let teks = "let pohon = 10;\nlet pohon_baru = pohon + 5;";
    let mut cari = FindReplaceBar::new();
    cari.open(true);
    cari.set_query("pohon");
    cari.set_replacement("sawit");
    cari.search(teks);
    assert_eq!(cari.counter_label(), "1/3");
    let (hasil, jumlah) = cari.replace_all(teks);
    assert_eq!(jumlah, 3);
    assert!(hasil.contains("let sawit = 10;"));
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = cari.view(&theme);
}

fn contoh_code_editor() {
    let mut state = EditorState::with_text(
        "fn main() {\n    let salam = \"Halo Nyawit\";\n    println!(\"{salam}\");\n}\n",
        Language::Rust,
    );
    state.set_theme(Theme::hutan_malam());
    state.set_selection(Selection::new(20, 25));
    assert_eq!(state.selected_text(), "salam");

    state.apply(Action::Insert("pesan".into()));
    assert!(state.can_undo());
    state.apply(Action::Undo);
    assert_eq!(state.selected_text(), "salam");
    assert_eq!(state.cursor_position(), Position::new(1, 13));
    assert!(!state.highlights().is_empty());
    // Widget editor iced native:
    let _element = nyawit_editor::CodeEditor::new(&state).view();
}

fn contoh_m3_badge() {
    let titik = Badge::dot();
    let angka = Badge::count(24);
    let penuh = Badge::count(1500);
    assert!(titik.is_dot());
    assert_eq!(angka.label().as_deref(), Some("24"));
    assert_eq!(penuh.label().as_deref(), Some("999+"));
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = angka.view(&theme);
}

fn contoh_m3_fab() {
    let mut fab = Fab::new("+");
    fab.size = FabSize::Large;
    assert_eq!(fab.size.diameter(), 96.0);
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = fab.view(&theme);
}

fn contoh_m3_extendedfab() {
    let mut fab = ExtendedFab::new("Tulis").with_icon("✎");
    assert!(fab.expanded);
    assert!(!fab.toggle_expanded());
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = fab.view(&theme);
}

fn contoh_m3_card() {
    let mut kartu = Card::new("Hutan Nyawit", "Ringkasan kondisi hutan hari ini.");
    kartu.variant = CardVariant::Outlined;
    kartu.actions = vec!["Bagikan".into(), "Jelajahi".into()];
    assert_eq!(kartu.actions.len(), 2);
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = kartu.view(&theme);
}

fn contoh_m3_navigationbar() {
    let mut bar = NavigationBar::new(vec![
        NavigationItem::new("⌂", "Beranda"),
        NavigationItem::new("✉", "Pesan").with_badge(Badge::count(3)),
    ]);
    assert!(bar.select(1));
    assert_eq!(bar.selected_item().unwrap().label, "Pesan");
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = bar.view(&theme);
}

fn contoh_m3_navigationrail() {
    let mut rail = NavigationRail::new(vec![
        NavigationItem::new("⌂", "Beranda"),
        NavigationItem::new("⌕", "Cari"),
    ]);
    assert!(rail.select(1));
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = rail.view(&theme);
}

fn contoh_m3_navigationdrawer() {
    let mut drawer = NavigationDrawer::new(vec![
        NavigationItem::new("✉", "Kotak masuk").with_badge(Badge::count(24)),
        NavigationItem::new("➤", "Terkirim"),
    ]);
    drawer.title = Some("Surat".into());
    drawer.open = true;
    assert!(drawer.select(1));
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = drawer.view(&theme);
}

fn contoh_m3_topappbar() {
    let mut bar = TopAppBar::new("Hutan Nyawit");
    bar.variant = TopAppBarVariant::Large;
    bar.actions = vec!["⌕".into(), "⋮".into()];
    assert_eq!(bar.variant.height(), 152.0);
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = bar.view(&theme);
}

fn contoh_m3_bottomappbar() {
    let mut bar = BottomAppBar::new(vec!["☰".into(), "⌕".into(), "★".into()]);
    bar.fab_icon = Some("+".into());
    assert_eq!(bar.height(), 80.0);
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = bar.view(&theme);
}

fn contoh_m3_searchbar() {
    let mut cari = SearchBar::new("Cari di Nyawit");
    cari.set_query("sawit");
    assert_eq!(cari.query, "sawit");
    cari.clear();
    assert!(cari.query.is_empty());
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = cari.view(&theme);
}

fn contoh_m3_searchview() {
    let mut view = SearchView::new("Cari", vec!["sawit".into(), "sagu".into(), "hutan".into()]);
    view.activate();
    view.bar.set_query("sa");
    assert_eq!(view.filtered().len(), 2);
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = view.view(&theme);
}

fn contoh_m3_dialog() {
    let mut dialog = Dialog::basic("Hapus berkas?", "Tindakan ini tidak bisa diurungkan.");
    dialog.open = true;
    dialog.confirm();
    assert!(!dialog.open);
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = dialog.view(&theme);
}

fn contoh_m3_bottomsheet() {
    let mut sheet = BottomSheet::new("Pilihan berbagi");
    sheet.set_fraction(0.5);
    assert!(sheet.open);
    sheet.dismiss();
    assert!(!sheet.open);
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = sheet.view(&theme);
}

fn contoh_m3_snackbar() {
    let mut host = SnackbarHost::default();
    host.show(Snackbar::new("Berkas dihapus").with_action("Urungkan"));
    assert!(host.current.is_some());
    host.dismiss_current();
    assert!(host.current.is_none());
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = host.view(&theme);
}

fn contoh_m3_datepicker() {
    let mut tanggal = DatePicker::new(2026, 12);
    assert_eq!(tanggal.days_in_month(), 31);
    assert!(tanggal.select_day(16));
    assert_eq!(tanggal.selected_text().as_deref(), Some("16 Desember 2026"));
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = tanggal.view(&theme);
}

fn contoh_m3_timepicker() {
    let mut waktu = TimePicker::new(22, 45);
    waktu.add_minutes(30);
    assert_eq!(waktu.text(), "23:15");
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = waktu.view(&theme);
}

fn contoh_m3_carousel() {
    let mut carousel = Carousel::new(vec![
        CarouselItem::new("Hutan hujan"),
        CarouselItem::new("Sungai"),
    ]);
    assert_eq!(carousel.next_item(), 1);
    assert_eq!(carousel.current().unwrap().title, "Sungai");
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = carousel.view(&theme);
}

fn contoh_m3_progressindicator() {
    let linear = ProgressIndicator::linear(0.7);
    let circular = ProgressIndicator::circular(0.25);
    assert_eq!(linear.fraction(), 0.7);
    assert_eq!(circular.fraction(), 0.25);
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = linear.view(&theme);
}

fn contoh_kustomisasi_per_komponen() {
    use nyawit_editor_theme::Color;

    let theme = Theme::hutan_malam();
    // Komponen sama, override beda per-instance ala Material 3:
    // warna per keadaan, bentuk, padding, tinggi, font, elevasi, alpha.
    let ungu = Color::rgb(0x7C, 0x3A, 0xED);
    let tombol = Button::filled("Simpan")
        .styled()
        .background(ungu)
        .hover_background(Color::rgb(0xE8, 0x6B, 0x1E))
        .disabled_background(Color::rgb(0x55, 0x55, 0x55))
        .shape(8.0)
        .content_padding(Padding::symmetric(32.0, 12.0))
        .height(56.0)
        .font_size(18.0)
        .elevation(4.0)
        .alpha(0.95);
    let gaya = tombol.resolve(&theme, ComponentState::Enabled);
    assert_eq!(gaya.background, ungu);
    assert_eq!(gaya.shape, CornerRadius::all(8.0));
    assert_eq!(gaya.height, Some(56.0));
    assert!(gaya.has_shadow());
    assert_eq!(
        tombol.resolve(&theme, ComponentState::Disabled).background,
        Color::rgb(0x55, 0x55, 0x55)
    );

    // Bentuk struct seperti ButtonColors di Compose M3.
    let colors = StateColors {
        enabled: ComponentColors::new().background(ungu),
        disabled: ComponentColors::new().no_border(),
        ..StateColors::default()
    };
    let kartu = Card::new("Judul", "Isi")
        .styled()
        .colors(colors)
        .corners(CornerRadius::only(24.0, 24.0, 4.0, 4.0))
        .padding(32.0);
    assert_eq!(
        kartu.resolve(&theme, ComponentState::Enabled).background,
        ungu
    );
    assert_eq!(
        kartu
            .resolve(&theme, ComponentState::Enabled)
            .shape
            .top_left,
        24.0
    );
}

fn contoh_scale_visual() {
    let theme = Theme::hutan_malam();
    // Scale visual seperti Modifier.scale: layout tetap, gambar membesar.
    let tombol = Button::filled("Besar").styled().height(40.0).scale(1.5);
    let gaya = tombol.resolve(&theme, ComponentState::Enabled);
    assert_eq!(gaya.height, Some(40.0));
    assert_eq!(gaya.visual_height(40.0), 60.0);
    assert_eq!(gaya.transform_offset(100.0, 40.0), (-25.0, -10.0));

    // Scale X/Y terpisah dan pivot bebas.
    let lebar = Button::filled("Lebar")
        .styled()
        .scale_xy(1.4, 0.75)
        .resolve(&theme, ComponentState::Enabled);
    assert_eq!(lebar.visual_size(100.0, 40.0), (140.0, 30.0));
    let sudut = Chip::new("Tag")
        .styled()
        .scale_with_origin(2.0, TransformOrigin::TOP_START)
        .resolve(&theme, ComponentState::Enabled);
    assert_eq!(sudut.transform_offset(80.0, 32.0), (0.0, 0.0));
}

fn contoh_density_font_scale() {
    // Density global lewat tema: layout dan font benar-benar berubah.
    let theme = Theme::hutan_malam().with_density(Density::new(1.3, 1.2));
    let gaya = Button::filled("Simpan")
        .styled()
        .resolve(&theme, ComponentState::Enabled);
    assert_eq!(gaya.height, Some(52.0));
    assert!((gaya.font_size - 14.0 * 1.3 * 1.2).abs() < 0.001);

    // Override per-komponen menimpa density tema.
    let kecil = Button::filled("Simpan")
        .styled()
        .density_factor(1.0)
        .font_scale(1.0)
        .resolve(&theme, ComponentState::Enabled);
    assert_eq!(kecil.height, Some(40.0));
    assert_eq!(kecil.font_size, 14.0);

    // Font scale tema saja: tinggi layout tetap, teks membesar.
    let tema_font = Theme::hutan_malam().with_font_scale(1.5);
    let gaya_font = Chip::new("Tag")
        .styled()
        .resolve(&tema_font, ComponentState::Enabled);
    assert_eq!(gaya_font.height, Some(32.0));
    assert_eq!(gaya_font.font_size, 19.5);
}

fn contoh_bahasa_custom() {
    let mut registry = LanguageRegistry::with_builtins();
    let config = LanguageConfig {
        keywords: vec!["tanam".to_owned(), "jaga".to_owned()],
        line_comments: vec!["--".to_owned()],
        ..LanguageConfig::default()
    };
    registry
        .register(
            LanguageDefinition::new("sawit", "Sawit")
                .with_extensions(["swt"])
                .with_config(config)
                .with_rule(TokenRule::words(["hutan"], "tag")),
        )
        .unwrap();
    let mut editor = EditorState::with_registry(
        "tanam hutan -- komentar\n",
        std::sync::Arc::new(registry),
        LanguageId::new("sawit"),
    );
    assert!(editor
        .highlights()
        .iter()
        .any(|span| span.capture.as_str() == "keyword"));
    assert_eq!(
        Language::from_path(std::path::Path::new("app.tsx")),
        Language::TypeScript
    );
}

fn contoh_override_capture() {
    let mut editor = EditorState::with_text("fn main() { if true { return; } }\n", Language::Rust);
    editor.set_capture_override("keyword", Color::rgb(255, 0, 128));
    let keyword = editor
        .highlights()
        .iter()
        .find(|span| span.capture.as_str() == "keyword")
        .unwrap()
        .clone();
    assert_eq!(editor.span_color(&keyword), Color::rgb(255, 0, 128));
}

fn contoh_multi_kursor() {
    let mut editor = EditorState::with_text("pohon sawit hutan", Language::PlainText);
    editor.set_selection(Selection::cursor(5));
    editor.add_cursor(11);
    editor.add_cursor(17);
    editor.apply(Action::InsertChar('!'));
    assert_eq!(editor.text(), "pohon! sawit! hutan!");
    editor.apply(Action::Undo);
    assert_eq!(editor.text(), "pohon sawit hutan");
    assert_eq!(editor.cursor_count(), 3);
}

fn contoh_cari_ganti_regex() {
    let mut editor = EditorState::with_text("pohon 12 dan sawit 3", Language::PlainText);
    assert_eq!(editor.search(FindQuery::regex(r"(\w+) (\d+)")).unwrap(), 2);
    assert_eq!(editor.find_state().match_ranges().len(), 2);
    assert!(editor.replace_current("$2-$1").unwrap());
    assert_eq!(editor.text(), "12-pohon dan sawit 3");
    assert_eq!(editor.replace_all("$1!").unwrap(), 1);
    assert_eq!(editor.text(), "12-pohon dan sawit!");
}

fn contoh_folding_bracket() {
    let mut editor = EditorState::with_text("fn main() {\n    tanam();\n}\n", Language::Rust);
    assert_eq!(editor.toggle_fold(0), Some(true));
    assert_eq!(editor.visible_lines(), vec![0, 2, 3]);
    editor.set_selection(Selection::cursor(10));
    let (open, _close) = editor.matching_bracket().unwrap();
    assert_eq!(open, 10..11);
    assert!(!editor.indent_guides().is_empty());
    let mut ketik = EditorState::with_text("", Language::Rust);
    ketik.apply(Action::InsertChar('('));
    assert_eq!(ketik.text(), "()");
    assert_eq!(ketik.selection(), Selection::cursor(1));
}

// --- Tambahan (extra) ---

fn contoh_select() {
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
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = tema.view(&theme);
}

fn contoh_number_input() {
    let mut jumlah = NumberInput::new("Jumlah pohon", 10.0, 0.0, 1_000.0).with_step(5.0);
    jumlah.set_text("1.250,5");
    assert!(jumlah.commit_text());
    assert_eq!(jumlah.value, 1_000.0);
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = jumlah.view(&theme);
}

fn contoh_color_picker() {
    let mut aksen = ColorPicker::new("Warna aksen", Color::rgb(0x2E, 0x7D, 0x32));
    aksen.set_hex_text("#FFCA28");
    assert!(aksen.commit_hex());
    assert_eq!(aksen.color, Color::rgb(0xFF, 0xCA, 0x28));
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = aksen.view(&theme);
}

fn contoh_range_slider() {
    let mut harga = RangeSlider::new("Harga", 20.0, 80.0, 0.0, 100.0).with_step(5.0);
    assert!(harga.handle_key(Key::Right));
    assert!(harga.handle_key(Key::Tab));
    assert!(harga.handle_key(Key::Left));
    assert_eq!((harga.low, harga.high), (25.0, 75.0));
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = harga.view(&theme);
}

fn contoh_split_button() {
    let mut simpan = SplitButton::new(
        "Simpan",
        vec![
            MenuAction::new("Simpan sebagai…"),
            MenuAction::new("Ekspor"),
        ],
    );
    assert!(simpan.handle_key(Key::Down));
    assert!(simpan.open);
    assert!(simpan.handle_key(Key::Escape));
    assert!(!simpan.open);
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = simpan.view(&theme);
}

fn contoh_button_group() {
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
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = rata.view(&theme);
}

fn contoh_fab_menu() {
    let mut buat = FabMenu::new(
        "Buat baru",
        vec![MenuAction::new("Berkas"), MenuAction::new("Folder")],
    );
    assert!(buat.handle_key(Key::Enter));
    assert!(buat.open);
    assert!(buat.handle_key(Key::Escape));
    assert!(!buat.open);
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = buat.view(&theme);
}

fn contoh_side_sheet() {
    let mut detail = SideSheet::new("Detail berkas", "lib.rs — 2.776 baris");
    assert!(detail.open);
    assert!(detail.handle_key(Key::Escape));
    assert!(!detail.open);
    detail.show();
    assert!(detail.open);
    // Tampilan iced native:
    let theme = Theme::hutan_malam();
    let _element = detail.view(&theme);
}
