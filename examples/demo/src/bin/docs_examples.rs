//! Contoh dokumentasi yang diverifikasi compiler. Lihat docs/components/.
#![allow(dead_code, unused_variables, unused_mut)]
use nyawit_components::collab::*;
use nyawit_components::editor_advanced::*;
use nyawit_components::general::*;
use nyawit_components::*;
use nyawit_editor::{Action, EditorState, Language};

fn contoh_label() {
    let mut label = Label::new("Judul proyek");
    label.size = Size::Large;
    label.tone = Tone::Accent;
}

fn contoh_icon() {
    let icon = Icon::new("folder");
}

fn contoh_divider() {
    let divider = Divider::horizontal();
    let vertical = Divider::vertical();
}

fn contoh_avatar() {
    let avatar = Avatar::new("Ringga Mungo");
    assert_eq!(avatar.initials(), "RM");
}

fn contoh_chip() {
    let mut chip = Chip::new("rust");
    chip.tone = Tone::Accent;
    chip.removable = true;
}

fn contoh_button() {
    let mut button = Button::new("Simpan");
    button.tone = Tone::Accent;
    assert!(button.is_enabled());
}

fn contoh_icon_button() {
    let mut button = IconButton::new("settings");
    button.tooltip = Some("Pengaturan".into());
}

fn contoh_toggle() {
    let mut toggle = Toggle::default();
    assert!(toggle.flip());
}

fn contoh_switch() {
    let mut switch = Switch::default();
    switch.flip();
}

fn contoh_checkbox() {
    let mut checkbox = Checkbox::new("Setuju");
    checkbox.toggle();
}

fn contoh_tooltip() {
    let mut tooltip = Tooltip::new("Simpan berkas");
    tooltip.delay_ms = 300;
}

fn contoh_tab() {
    let mut tab = Tab::new("main.rs");
    tab.dirty = true;
}

fn contoh_tab_bar() {
    let mut bar = TabBar::default();
    bar.tabs = vec![Tab::new("main.rs"), Tab::new("lib.rs")];
    bar.activate(1);
}

fn contoh_list() {
    let mut list = List::default();
    list.items = vec![ListItem::new("Satu"), ListItem::new("Dua")];
    list.highlight_next();
}

fn contoh_tree_view() {
    let mut tree = TreeNode::new("src");
    tree.children.push(TreeNode::new("main.rs"));
    tree.expanded = true;
    assert_eq!(tree.visible_count(), 2);
}

fn contoh_scrollbar() {
    let bar = Scrollbar {
        position: 0.25,
        viewport_ratio: 0.4,
        visible: true,
    };
    assert!(bar.is_scrollable());
}

fn contoh_breadcrumb() {
    let crumbs = Breadcrumb::from_labels(["proyek", "src", "main.rs"]);
    assert_eq!(crumbs.path_text(), "proyek / src / main.rs");
}

fn contoh_pagination() {
    let mut pages = Pagination::new(9);
    pages.set_page(3);
    assert!(pages.can_next());
}

fn contoh_segmented_control() {
    let mut segmented = SegmentedControl::from_labels(["Hari", "Minggu", "Bulan"]);
    segmented.select(1);
}

fn contoh_dropdown() {
    let mut dropdown = Dropdown::default();
    dropdown.items = vec![MenuItem::new("Satu"), MenuItem::new("Dua")];
    dropdown.show();
}

fn contoh_context_menu() {
    let mut menu = ContextMenu::default();
    menu.items = vec![
        MenuItem::new("Salin"),
        MenuItem::separator(),
        MenuItem::new("Tempel"),
    ];
    menu.show();
}

fn contoh_popover() {
    let mut popover = Popover::new("Isi panel");
    popover.title = Some("Info".into());
    popover.open = true;
}

fn contoh_modal() {
    let mut modal = Modal::new("Konfirmasi", "Lanjutkan?");
    assert!(modal.dismiss());
}

fn contoh_notification() {
    let note = Notification::new("Tersimpan", "Berkas berhasil disimpan.");
}

fn contoh_banner() {
    let mut banner = Banner::new("Ada pembaruan");
    banner.tone = Tone::Warning;
    banner.dismiss();
}

fn contoh_callout() {
    let mut callout = Callout::new("Gunakan Ctrl+K.");
    callout.title = Some("Tips".into());
}

fn contoh_data_table() {
    let mut table = DataTable::default();
    table.headers = vec!["Nama".into()];
    table.rows = vec![vec!["b".into()], vec!["a".into()]];
    table.sort_by(0);
}

fn contoh_text_field() {
    let mut field = TextField::new("cari…");
    field.insert('a');
    assert_eq!(field.display(), "a");
}

fn contoh_progress_bar() {
    let mut progress = ProgressBar::new(0.6);
    assert_eq!(progress.percent_text(), "60%");
}

fn contoh_spinner() {
    let mut spinner = Spinner::new();
    spinner.start();
    spinner.tick(0.25);
}

fn contoh_slider() {
    let mut slider = Slider::new(25.0, 0.0, 100.0).with_step(5.0);
    slider.increment();
}

fn contoh_radio_group() {
    let mut radio = RadioGroup::from_labels(["Kecil", "Besar"]);
    radio.select(0);
}

fn contoh_accordion() {
    let mut accordion = Accordion::from_pairs([("Satu", "Isi satu"), ("Dua", "Isi dua")]);
    accordion.expand(0);
}

fn contoh_splitter() {
    let mut splitter = Splitter::new(0.3);
    assert!((splitter.first_size(100.0) - 30.0).abs() < 0.01);
}

fn contoh_thumbnail() {
    let mut thumb = Thumbnail::new("foto.png", "Foto");
    thumb.select();
}

fn contoh_markdown_preview() {
    let preview = MarkdownPreview::new("# Judul\n\nIsi **tebal**.");
    assert_eq!(preview.headings().len(), 1);
}

fn contoh_facepile() {
    let pile = Facepile::new(vec![
        ParticipantAvatar::new("Ringga Mungo", 0),
        ParticipantAvatar::new("Ayu B", 1),
    ]);
    assert_eq!(pile.total(), 2);
}

fn contoh_participant_avatar() {
    let person = ParticipantAvatar::new("Ringga Mungo", 0);
    assert_eq!(person.initials(), "RM");
}

fn contoh_agent_panel() {
    let mut panel = AgentPanel::new();
    panel.add_thread(AgentThread::new("1", "Utas baru"));
}

fn contoh_keybinding_display() {
    let keys = KeybindingDisplay::parse("ctrl+k", Platform::Windows).unwrap();
    assert_eq!(keys.format(), "Ctrl+K");
}

fn contoh_diagnostic_indicator() {
    let counts =
        DiagnosticCounts::from_severities([DiagnosticSeverity::Error, DiagnosticSeverity::Warning]);
    let indicator = DiagnosticIndicator::new(counts);
}

fn contoh_git_status_indicator() {
    let status = GitStatusIndicator::new("src/main.rs", GitFileStatus::Modified);
    assert_eq!(status.file_name(), "main.rs");
}

fn contoh_gutter() {
    let mut gutter = Gutter::new(100);
    gutter.set_current_line(Some(0));
    assert_eq!(gutter.line_number_label(0).as_deref(), Some("1"));
}

fn contoh_minimap() {
    let mut minimap = Minimap::new(500, 50);
    minimap.set_viewport(100, 40);
}

fn contoh_inline_diagnostics() {
    let mut diagnostics = InlineDiagnostics::new();
    diagnostics.add(Diagnostic::new(0, Severity::Warning, "tidak terpakai"));
}

fn contoh_completion_popup() {
    let mut popup = CompletionPopup::new(vec![CompletionItem::new(
        "println!",
        CompletionKind::Snippet,
    )]);
    popup.open_with("print");
}

fn contoh_hover_popup() {
    let mut hover = HoverPopup::new("Titik masuk").with_title("fn main()");
    hover.show(0, 3);
}

fn contoh_find_replace_bar() {
    let mut find = FindReplaceBar::new();
    find.open(true);
    find.set_query("teks");
    assert_eq!(find.search("teks dan teks"), 2);
}

fn contoh_code_editor() {
    let mut editor = EditorState::with_text("fn main() {}\n", Language::Rust);
    editor.apply(Action::SelectAll);
    assert!(!editor.selected_text().is_empty());
}

fn main() {
    contoh_label();
    contoh_icon();
    contoh_divider();
    contoh_avatar();
    contoh_chip();
    contoh_button();
    contoh_icon_button();
    contoh_toggle();
    contoh_switch();
    contoh_checkbox();
    contoh_tooltip();
    contoh_tab();
    contoh_tab_bar();
    contoh_list();
    contoh_tree_view();
    contoh_scrollbar();
    contoh_breadcrumb();
    contoh_pagination();
    contoh_segmented_control();
    contoh_dropdown();
    contoh_context_menu();
    contoh_popover();
    contoh_modal();
    contoh_notification();
    contoh_banner();
    contoh_callout();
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
    contoh_facepile();
    contoh_participant_avatar();
    contoh_agent_panel();
    contoh_keybinding_display();
    contoh_diagnostic_indicator();
    contoh_git_status_indicator();
    contoh_gutter();
    contoh_minimap();
    contoh_inline_diagnostics();
    contoh_completion_popup();
    contoh_hover_popup();
    contoh_find_replace_bar();
    contoh_code_editor();
    println!("49 contoh dokumentasi OK");
}
