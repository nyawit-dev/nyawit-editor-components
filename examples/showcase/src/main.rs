//! Showcase native iced Nyawit: katalog 76 komponen + panel editor kode
//! dalam satu jendela, tema Hutan Malam/Siang.
//!
//! Susunan dan data awal mengikuti showcase GPUI sebelum migrasi
//! (`crates/nyawit-editor-gpui/src/view.rs` lama): header panel (logo,
//! judul, pill, status, tombol tema) tanpa pencarian, katalog kartu
//! dua kolom berkelompok yang bisa digulir (Dasar, Kontrol, Navigasi,
//! Overlay, Data & Masukan, Kolaborasi/Agen/Diagnostik/Git, Material
//! Design 3, Kustomisasi & Scale, Editor) tanpa sidebar dan tanpa
//! kartu detail, dan panel editor sungguhan 520px di kanan dengan
//! toolbar, bilah cari, popup penyelesaian, dan status bar. Tombol
//! `</>` pada tiap kartu membuka contoh kode komponen itu sebagai tab
//! `contoh.rs` di panel editor, persis perilaku lama. Jendela
//! 1320x860 seperti lama.
//!
//! Perbedaan eksplisit dari versi GPUI: pill header berbunyi "iced
//! native" (bukan "GPUI native") dan token "GPUI" pada data contoh
//! diganti "iced"; font terbundel Inter/JetBrains Mono didaftarkan
//! saat boot dan Inter menjadi `default_font`; scale visual
//! kustomisasi digambar
//! dengan kotak layout tetap dan visual diskala dari pivot tengah
//! sejauh yang bisa dilakukan iced; modal overlay jendela penuh.
//!
//! Jalankan jendela showcase: `cargo run -p nyawit-showcase`
//! Cetak contoh kode komponen: `cargo run -p nyawit-showcase -- --contoh Button`
//! Screenshot permukaan tertentu: `NYAWIT_SHOWCASE_PAGE=DatePicker
//! NYAWIT_SHOWCASE_THEME=siang cargo run -p nyawit-showcase`
//! (PAGE membuka contoh kode komponen itu di panel editor).

use iced::alignment::{Horizontal, Vertical};
use iced::border::Radius;
use iced::font::Weight;
use iced::widget::{button, column, container, mouse_area, row, scrollable, space, stack, text};
use iced::{
    window, Background, Border, Color as IcedColor, Element, Font, Length, Padding, Shadow,
    Size as WindowSize, Subscription, Vector,
};
use nyawit_components::collab::{
    AgentMessage, AgentPanel, AgentRole, AgentThread, DiagnosticCounts, DiagnosticIndicator,
    Facepile, GitFileStatus, GitStatusIndicator, KeybindingDisplay, ParticipantAvatar, Platform,
    PresenceStatus,
};
use nyawit_components::editor_advanced::{
    CompletionItem, CompletionKind, CompletionPopup, Diagnostic, EditorChrome, EditorStatusBar,
    FindReplaceBar, FoldMarker, GitMarker, Gutter, HoverPopup, InlineDiagnostics, Minimap,
    Severity, StickyScope, StickyScroll,
};
use nyawit_components::examples::{code_example_for, COMPONENT_EXAMPLES};
use nyawit_components::extra::{
    Accessible, ButtonGroup, ColorPicker, FabMenu, FocusOrder, MenuAction, NumberInput,
    RangeSlider, Select, SelectOption, SideSheet, SplitButton, VirtualWindow,
};
use nyawit_components::general::{
    Accordion, AccordionItem, Breadcrumb, Image, Key as ComponentKey, MarkdownPreview, Pagination,
    ProgressBar, RadioGroup, SegmentedControl, Slider, Spinner, Splitter, Thumbnail,
};
use nyawit_components::git_graph::{GitGraphCommit, GitGraphLabel, GitLogGraph};
use nyawit_components::material3::{
    Badge, BottomAppBar, BottomSheet, Card, Carousel, CarouselItem, DatePicker, Dialog,
    ExtendedFab, Fab, NavigationBar, NavigationDrawer, NavigationItem, NavigationRail,
    ProgressIndicator, ProgressKind, SearchView, Snackbar, TimePicker, TopAppBar,
};
use nyawit_components::{
    Avatar, Banner, Button, Callout, Checkbox, Chip, ComponentEvent, ComponentState, ContextMenu,
    CornerRadius, DataTable, Divider, Dropdown, Icon, IconButton, Label, List, ListItem, MenuItem,
    Modal, Notification, Popover, Scrollbar, Size, StyleExt, Styled, Switch, Tab, TabBar,
    TextField, Toggle, Tone, Tooltip, TreeNode,
};
use nyawit_editor::{
    Action, CodeActionMenu, CodeEditor, CodeEditorEvent, CompletionKey, DiagnosticSeverity,
    EditorDiagnostic, EditorInlayHint, EditorState, InlayHintKind, Language, LspCodeAction,
    LspCommand, LspParameterInformation, LspRange, LspSignatureHelp, LspSignatureInformation,
    LspTextEdit, LspWorkspaceEdit, ParameterLabel, SignatureHelpPopup, SoftWrap,
};
use nyawit_editor_theme::{Color, Density, Theme};

/// Kelompok katalog mengikuti section showcase lama, urut tampilnya.
/// ExtendedFab menumpang kartu Fab dan SearchView kartu SearchBar,
/// seperti lama.
const GROUPS: &[(&str, &[&str])] = &[
    ("Dasar", &["Label", "Icon", "Divider", "Avatar", "Chip"]),
    (
        "Kontrol",
        &[
            "Button",
            "IconButton",
            "Toggle",
            "Switch",
            "Checkbox",
            "Tooltip",
        ],
    ),
    (
        "Navigasi",
        &[
            "Tab",
            "TabBar",
            "List",
            "TreeView",
            "Scrollbar",
            "Breadcrumb",
            "Pagination",
            "SegmentedControl",
        ],
    ),
    (
        "Overlay",
        &[
            "Dropdown",
            "ContextMenu",
            "Popover",
            "Modal",
            "Notification",
            "Banner",
            "Callout",
        ],
    ),
    (
        "Data & Masukan",
        &[
            "DataTable",
            "TextField",
            "ProgressBar",
            "Spinner",
            "Slider",
            "RadioGroup",
            "Accordion",
            "Splitter",
            "Thumbnail",
            "MarkdownPreview",
        ],
    ),
    (
        "Kolaborasi, Agen, Diagnostik & Git",
        &[
            "Facepile",
            "ParticipantAvatar",
            "AgentPanel",
            "KeybindingDisplay",
            "DiagnosticIndicator",
            "GitStatusIndicator",
            "GitLogGraph",
        ],
    ),
    (
        "Material Design 3",
        &[
            "Badge",
            "Fab",
            "Card",
            "NavigationBar",
            "NavigationRail",
            "NavigationDrawer",
            "TopAppBar",
            "BottomAppBar",
            "SearchBar",
            "Dialog",
            "BottomSheet",
            "Snackbar",
            "DatePicker",
            "TimePicker",
            "Carousel",
            "ProgressIndicator",
        ],
    ),
    (
        "Tambahan, Aksesibilitas & Virtualisasi",
        &[
            "Select",
            "NumberInput",
            "ColorPicker",
            "RangeSlider",
            "SplitButton",
            "ButtonGroup",
            "FabMenu",
            "SideSheet",
        ],
    ),
    (
        "Editor",
        &[
            "Gutter",
            "Minimap",
            "InlineDiagnostics",
            "CompletionPopup",
            "HoverPopup",
            "FindReplaceBar",
            "EditorChrome",
            "StickyScroll",
            "CodeEditor",
        ],
    ),
];

const SAMPLE_MAIN: &str = "// Nyawit Editor — ketik di sini!\nuse std::collections::HashMap;\n\n#[derive(Debug)]\nstruct Hutan {\n    nama: String,\n    pohon: u32,\n    sehat: bool,\n}\n\nimpl Hutan {\n    fn tanam(&mut self, jumlah: u32) {\n        self.pohon += jumlah;\n        println!(\"{}: {} pohon\", self.nama, self.pohon);\n    }\n}\n\nfn main() {\n    let mut hutan = Hutan {\n        nama: \"Rimba Nyawit\".to_string(),\n        pohon: 1_250,\n        sehat: true,\n    };\n    hutan.tanam(75);\n    let status = if hutan.sehat { \"hijau\" } else { \"kritis\" };\n    println!(\"status hutan: {status}\");\n}\n";
const SAMPLE_THEME: &str = "use nyawit_editor_theme::{Color, Theme};\n\npub fn pilih_tema(gelap: bool) -> Theme {\n    if gelap {\n        Theme::hutan_malam()\n    } else {\n        Theme::hutan_siang()\n    }\n}\n\npub fn aksen(theme: &Theme) -> Color {\n    theme.accent\n}\n";
const SAMPLE_README: &str = "# nyawit-editor-components\n\nKatalog **76 komponen** UI dan editor kode clean-room.\n\n- Tema Hutan Malam (gelap) & Hutan Siang (terang)\n- Registry bahasa: Rust, Kotlin, TypeScript, Python, YAML, TOML, JSON\n- Multi-kursor, find/replace regex, folding, LSP dasar\n\n```rust\nfn main() {\n    println!(\"hutan tetap berdiri\");\n}\n```\n";
const SAMPLE_KOTLIN: &str = "// Kotlin — bahasa adalah data terdaftar\ndata class Pohon(val nama: String, val umur: Int = 3)\n\nfun tanam(pohon: Pohon): String {\n    return \"Menanam ${pohon.nama} umur ${pohon.umur}\"\n}\n\nfun main() {\n    val hutan = listOf(Pohon(\"rimba\"), Pohon(\"sawit\", 5))\n    hutan.forEach { println(tanam(it)) }\n}\n";
const SAMPLE_TYPESCRIPT: &str = "// TypeScript — registry yang sama\ninterface Pohon {\n  nama: string;\n  umur: number;\n}\n\nconst tanam = (pohon: Pohon): string =>\n  `Menanam ${pohon.nama} umur ${pohon.umur}`;\n\nconst hutan: Pohon[] = [{ nama: \"rimba\", umur: 3 }];\nconsole.log(hutan.map(tanam));\n";
const SAMPLE_PYTHON: &str = "# Python — folding indentasi\nfrom dataclasses import dataclass\n\n\n@dataclass\nclass Pohon:\n    nama: str\n    umur: int = 3\n\n    def tanam(self) -> str:\n        return f\"Menanam {self.nama} umur {self.umur}\"\n\n\nif __name__ == \"__main__\":\n    print(Pohon(\"rimba\").tanam())\n";
const SAMPLE_TOML: &str = "# TOML — kunci dan tabel\n[paket]\nnama = \"nyawit-editor\"\nversi = \"0.4.0\"\n\n[dependensi]\nregex = \"1\"\nserde_json = \"1\"\n\n[fitur]\ntree-sitter-all = true\n";
#[derive(Debug, Clone)]
enum Message {
    /// Tombol `</>`: buka contoh kode di panel editor (tab contoh.rs).
    OpenCode(&'static str),
    ToggleTheme,
    /// Interaksi komponen katalog; nama komponen + event-nya.
    Component(&'static str, ComponentEvent),
    /// Event editor panel kanan.
    EditorEvent(CodeEditorEvent),
    /// Tombol kecil pratinjau/toolbar; nama aksi di `App::act`.
    Act(&'static str),
    /// Preset kustomisasi: (jenis, nilai) 0=scale 1=density 2=font.
    Customize(u8, f32),
    /// Pintasan aplikasi yang diteruskan editor (Ctrl+F/H/S/Space,
    /// Ctrl+=/-, Escape) — hanya event yang tidak ditangkap widget.
    Key(iced::keyboard::Event),
    /// Ukuran jendela berubah; dipakai menyesuaikan lebar panel
    /// editor, truncation status header, dan tinggi viewport editor
    /// untuk menjaga kursor tetap terlihat.
    WindowResized(f32, f32),
}

/// Target fokus keyboard tingkat aplikasi untuk mencegah listener
/// global membajak tombol navigasi saat editor, input teks, atau
/// modal sedang aktif.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum KeyboardTarget {
    /// Fokus berada di `CodeEditor` panel kanan.
    Editor,
    /// Fokus berada di kolom input teks katalog (`TextField`,
    /// `FindReplaceBar`, `AgentPanel`, `SearchBar`, `SearchView`,
    /// atau sub-input `NumberInput`/`ColorPicker`).
    TextInput,
    /// Fokus berada di kontrol komponen tambahan (`extra_focus`).
    ExtraControls,
}

fn can_forward_key_to_extra(
    target: KeyboardTarget,
    modal_open: bool,
    editor_find_open: bool,
    editor_completion_open: bool,
    signature_open: bool,
    code_action_open: bool,
) -> bool {
    !modal_open
        && !editor_find_open
        && !editor_completion_open
        && !signature_open
        && !code_action_open
        && target == KeyboardTarget::ExtraControls
}

fn editor_panel_width(window_width: f32) -> f32 {
    (window_width * 0.40).clamp(320.0, 520.0)
}

fn header_status_max_width(window_width: f32) -> f32 {
    (window_width - 520.0).clamp(140.0, 460.0)
}

fn truncate_status(status: &str, max_chars: usize) -> String {
    if status.chars().count() <= max_chars {
        return status.to_owned();
    }
    let keep = max_chars.saturating_sub(1);
    let prefix: String = status.chars().take(keep).collect();
    format!("{}…", prefix.trim_end())
}

/// Daftar bagian katalog untuk `--list`, menyertakan `ExtendedFab`
/// dan `SearchView` yang berbagi kartu dengan `Fab` dan `SearchBar`.
fn list_sections() -> Vec<(&'static str, Vec<&'static str>)> {
    let mut sections = Vec::with_capacity(GROUPS.len());
    for (title, names) in GROUPS {
        let mut items = Vec::with_capacity(names.len() + 2);
        for &name in *names {
            items.push(name);
            match name {
                "Fab" => items.push("ExtendedFab"),
                "SearchBar" => items.push("SearchView"),
                _ => {}
            }
        }
        sections.push((*title, items));
    }
    sections
}

fn resolve_example_cli(name: Option<&str>) -> Result<&'static str, String> {
    let Some(name) = name else {
        return Err("--contoh butuh nama komponen".into());
    };
    code_example_for(name).ok_or_else(|| format!("komponen {name} tidak dikenal"))
}

/// Palet showcase, pemetaan sama seperti `Pal::from_theme` versi GPUI.
#[derive(Debug, Clone, Copy)]
struct Pal {
    bg: IcedColor,
    panel: IcedColor,
    raised: IcedColor,
    hover: IcedColor,
    border: IcedColor,
    fg: IcedColor,
    muted: IcedColor,
    faint: IcedColor,
    accent: IcedColor,
    accent_bg: IcedColor,
    danger: IcedColor,
    warning: IcedColor,
}

fn iced_color(color: Color) -> IcedColor {
    IcedColor::from_rgba8(color.r, color.g, color.b, f32::from(color.a) / 255.0)
}

impl Pal {
    fn from_theme(theme: &Theme) -> Self {
        Self {
            bg: iced_color(theme.background),
            panel: iced_color(theme.current_line),
            raised: iced_color(theme.current_line.blend(theme.foreground, 0.07)),
            hover: iced_color(theme.current_line.blend(theme.foreground, 0.14)),
            border: iced_color(theme.border),
            fg: iced_color(theme.foreground),
            muted: iced_color(theme.syntax.comment),
            faint: iced_color(theme.line_number),
            accent: iced_color(theme.accent),
            accent_bg: iced_color(theme.background.blend(theme.accent, 0.28)),
            danger: iced_color(theme.syntax.error),
            warning: iced_color(theme.syntax.number),
        }
    }
}

fn txt<'a>(content: impl Into<String>, size: f32, color: IcedColor) -> Element<'a, Message> {
    text(content.into()).size(size).color(color).into()
}

fn bold<'a>(content: impl Into<String>, size: f32, color: IcedColor) -> Element<'a, Message> {
    text(content.into())
        .size(size)
        .color(color)
        .font(Font {
            weight: iced::font::Weight::Bold,
            ..Font::DEFAULT
        })
        .into()
}

fn semibold<'a>(content: impl Into<String>, size: f32, color: IcedColor) -> Element<'a, Message> {
    text(content.into())
        .size(size)
        .color(color)
        .font(Font {
            weight: iced::font::Weight::Semibold,
            ..Font::DEFAULT
        })
        .into()
}

/// Tombol kecil lama: tinggi 24, padding-x 8, radius 5, semibold
/// 11.5; aktif aksen lembut berbingkai aksen, lain `raised`.
fn small_btn<'a>(
    label: impl Into<String>,
    pal: Pal,
    active: bool,
    message: Message,
) -> Element<'a, Message> {
    let (bg, fg, border) = if active {
        (pal.accent_bg, pal.accent, pal.accent)
    } else {
        (pal.raised, pal.fg, pal.border)
    };
    button(semibold(label.into(), 11.5, fg))
        .padding([0.0, 8.0])
        .height(24.0)
        .on_press(message)
        .style(move |_, status| button::Style {
            background: Some(Background::Color(match status {
                button::Status::Hovered | button::Status::Pressed if !active => pal.hover,
                _ => bg,
            })),
            text_color: fg,
            border: Border {
                color: border,
                width: 1.0,
                radius: 5.0.into(),
            },
            shadow: Shadow::default(),
            snap: false,
        })
        .into()
}

/// Tombol lama: tinggi 30, padding-x 12, radius 7, semibold 12.5.
fn btn<'a>(
    label: impl Into<String>,
    pal: Pal,
    bg: IcedColor,
    fg: IcedColor,
    message: Message,
) -> Element<'a, Message> {
    button(semibold(label.into(), 12.5, fg))
        .padding([0.0, 12.0])
        .height(30.0)
        .on_press(message)
        .style(move |_, status| button::Style {
            background: Some(Background::Color(match status {
                button::Status::Hovered | button::Status::Pressed => pal.hover,
                _ => bg,
            })),
            text_color: fg,
            border: Border {
                color: pal.border,
                width: 1.0,
                radius: 7.0.into(),
            },
            shadow: Shadow::default(),
            snap: false,
        })
        .into()
}

/// Pil lama: padding 8x2, radius penuh, semibold 11.
fn pill<'a>(label: String, fg: IcedColor, bg: IcedColor) -> Element<'a, Message> {
    container(semibold(label, 11.0, fg))
        .padding([2.0, 8.0])
        .style(move |_| container::Style {
            text_color: Some(fg),
            background: Some(Background::Color(bg)),
            border: Border {
                color: bg,
                width: 0.0,
                radius: 999.0.into(),
            },
            shadow: Shadow::default(),
            snap: false,
        })
        .into()
}

/// Petakan event komponen katalog ke pesan showcase.
fn map<'a>(name: &'static str, element: Element<'a, ComponentEvent>) -> Element<'a, Message> {
    element.map(move |event| Message::Component(name, event))
}

/// Satu dokumen tab editor panel kanan.
#[derive(Debug, Clone)]
struct TabDocument {
    text: String,
    language: Language,
}

/// State showcase: instance nyata komponen + editor panel kanan,
/// data awal sama seperti showcase lama.
struct App {
    theme: Theme,
    active_code_component: Option<&'static str>,
    status: String,
    clicks: u32,
    loading_btn: Button,
    labels: Vec<Label>,
    icons: Vec<Icon>,
    divider_h: Divider,
    divider_v: Divider,
    avatar_main: Avatar,
    buttons: Vec<Button>,
    icon_buttons: Vec<IconButton>,
    badges: Vec<Badge>,
    fab: Fab,
    keybindings: Vec<KeybindingDisplay>,
    diagnostic_indicator: DiagnosticIndicator,
    inline_single: InlineDiagnostics,
    chips: Vec<Chip>,
    chip_biasa: Chip,
    chip_styled: Styled<Chip>,
    chip_selected: bool,
    toggle: Toggle,
    switch: Switch,
    checkbox: Checkbox,
    checkbox_indeterminate: Checkbox,
    tooltip: Tooltip,
    tooltip_open: bool,
    tab_bar: TabBar,
    tab_docs: Vec<TabDocument>,
    list: List,
    tree: TreeNode,
    scrollbar: Scrollbar,
    breadcrumb: Breadcrumb,
    dropdown: Dropdown,
    context_menu: ContextMenu,
    popover: Popover,
    modal: Modal,
    modal_open: bool,
    notification: Notification,
    notification_visible: bool,
    banner: Banner,
    callout: Callout,
    table: DataTable,
    table_selected_row: Option<usize>,
    text_field: TextField,
    progress: ProgressBar,
    spinner: Spinner,
    slider: Slider,
    radio: RadioGroup,
    segmented: SegmentedControl,
    pagination: Pagination,
    accordion: Accordion,
    splitter: Splitter,
    thumbnail: Thumbnail,
    markdown: MarkdownPreview,
    facepile: Facepile,
    participant: ParticipantAvatar,
    agent_panel: AgentPanel,
    keybinding_platform: Platform,
    git_items: Vec<GitStatusIndicator>,
    git_graph: GitLogGraph,
    gutter: Gutter,
    minimap: Minimap,
    diagnostics: InlineDiagnostics,
    editor_diagnostics: Vec<EditorDiagnostic>,
    completion: CompletionPopup,
    hover: HoverPopup,
    signature_popup: SignatureHelpPopup,
    code_action_menu: CodeActionMenu,
    editor_inlay_hints: Vec<EditorInlayHint>,
    find_replace: FindReplaceBar,
    editor_chrome: EditorChrome,
    sticky_scroll: StickyScroll,
    editor: EditorState,
    editor_font_size: f32,
    editor_relative_numbers: bool,
    editor_find_open: bool,
    editor_completion_open: bool,
    editor_show_minimap: bool,
    editor_soft_wrap: bool,
    editor_scroll_line: usize,
    editor_window_width: f32,
    editor_window_height: f32,
    editor_base_lines: Vec<String>,
    nav_bar: NavigationBar,
    nav_rail: NavigationRail,
    nav_drawer: NavigationDrawer,
    top_bar: TopAppBar,
    bottom_bar: BottomAppBar,
    search_view: SearchView,
    dialog: Dialog,
    bottom_sheet: BottomSheet,
    snackbar: Snackbar,
    date_picker: DatePicker,
    time_picker: TimePicker,
    time_use_24_hour: bool,
    carousel: Carousel,
    extended_fab: ExtendedFab,
    m3_card: Card,
    m3_progress: ProgressIndicator,
    extra_select: Select,
    extra_number: NumberInput,
    extra_color: ColorPicker,
    extra_range: RangeSlider,
    extra_split: SplitButton,
    extra_group: ButtonGroup,
    extra_fab: FabMenu,
    extra_sheet: SideSheet,
    extra_focus: FocusOrder,
    keyboard_target: KeyboardTarget,
    virtual_list: List,
    virtual_offset: f32,
    custom_scale: f32,
    custom_density: f32,
    custom_font_scale: f32,
}

fn editor_diagnostics_from(diagnostics: &InlineDiagnostics) -> Vec<EditorDiagnostic> {
    diagnostics
        .items()
        .iter()
        .map(|diagnostic| EditorDiagnostic {
            line: diagnostic.line,
            severity: match diagnostic.severity {
                Severity::Error => DiagnosticSeverity::Error,
                Severity::Warning => DiagnosticSeverity::Warning,
                Severity::Info => DiagnosticSeverity::Information,
                Severity::Hint => DiagnosticSeverity::Hint,
            },
            message: diagnostic.message.clone(),
        })
        .collect()
}

/// URI dokumen demo untuk edit code action showcase.
const DEMO_DOCUMENT_URI: &str = "file:///showcase/main.rs";

/// Inlay hint demo showcase (data contoh, bukan server LSP):
/// petunjuk tipe sesudah `let mut hutan`/`let status` dan nama
/// parameter sebelum argumen `hutan.tanam(75)`, dicari ulang dari
/// teks saat ini supaya tetap menempel sesudah penyuntingan.
fn demo_inlay_hints(text: &str) -> Vec<EditorInlayHint> {
    let mut hints = Vec::new();
    if let Some(index) = text.find("let mut hutan") {
        hints.push(
            EditorInlayHint::new(index + "let mut hutan".len(), ": Hutan")
                .with_kind(InlayHintKind::Type),
        );
    }
    if let Some(index) = text.find("hutan.tanam(") {
        hints.push(
            EditorInlayHint::new(index + "hutan.tanam(".len(), "jumlah: ")
                .with_kind(InlayHintKind::Parameter),
        );
    }
    if let Some(index) = text.find("let status") {
        hints.push(
            EditorInlayHint::new(index + "let status".len(), ": &str")
                .with_kind(InlayHintKind::Type),
        );
    }
    hints.sort_by_key(|hint| hint.offset);
    hints
}

/// Bantuan tanda tangan demo showcase: parameter aktif dihitung dari
/// koma tingkat atas sebelum kursor di dalam kurung terdalam;
/// `None` bila kursor di luar panggilan mana pun.
fn demo_signature_help(text: &str, cursor: usize) -> Option<LspSignatureHelp> {
    let mut end = cursor.min(text.len());
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    let mut depth = 0_i32;
    let mut commas = 0_usize;
    for ch in text[..end].chars() {
        match ch {
            '(' => {
                depth += 1;
                if depth == 1 {
                    commas = 0;
                }
            }
            ')' => depth = (depth - 1).max(0),
            ',' if depth == 1 => commas += 1,
            _ => {}
        }
    }
    if depth == 0 {
        return None;
    }
    let parameter = |label: &str, documentation: Option<&str>| LspParameterInformation {
        label: ParameterLabel::Text(label.to_owned()),
        documentation: documentation.map(str::to_owned),
    };
    Some(LspSignatureHelp {
        signatures: vec![LspSignatureInformation {
            label: "fn tanam(&mut self, jumlah: u32)".to_owned(),
            documentation: Some("Demo showcase — data contoh, bukan server LSP.".to_owned()),
            parameters: vec![
                parameter("&mut self", None),
                parameter("jumlah: u32", Some("berapa pohon ditanam")),
            ],
            active_parameter: None,
        }],
        active_signature: Some(0),
        // Parameter pertama adalah penerima &mut self, jadi argumen
        // pertama yang diketik adalah parameter kedua.
        active_parameter: Some(commas + 1),
    })
}

impl App {
    fn new() -> Self {
        let siang = std::env::var("NYAWIT_SHOWCASE_THEME")
            .is_ok_and(|value| value.eq_ignore_ascii_case("siang"));
        let theme = if siang {
            Theme::hutan_siang()
        } else {
            Theme::hutan_malam()
        };
        let page = std::env::var("NYAWIT_SHOWCASE_PAGE").ok().and_then(|page| {
            COMPONENT_EXAMPLES
                .iter()
                .map(|(name, _)| *name)
                .find(|name| name.eq_ignore_ascii_case(page.trim()))
        });

        let mut accordion = Accordion::new(vec![
            AccordionItem::new("Apa itu Nyawit?", "Library komponen clean-room Nyawit Dev."),
            AccordionItem::new("Lisensi?", "GPL-3.0-or-later, pilihan pemilik."),
            AccordionItem::new("Render?", "iced native, tema Hutan."),
        ]);
        accordion.expand(0);

        let mut checkbox = Checkbox::new("Tampilkan minimap");
        checkbox.checked = true;
        let mut checkbox_indeterminate = Checkbox::new("Pilih semua berkas");
        checkbox_indeterminate.set_indeterminate();

        let mut tree = TreeNode::new("crates");
        tree.expanded = true;
        let mut comp_dir = TreeNode::new("nyawit-components");
        comp_dir.expanded = true;
        comp_dir.children.push(TreeNode::new("lib.rs"));
        comp_dir.children.push(TreeNode::new("general.rs"));
        let mut iced_dir = TreeNode::new("nyawit-editor");
        iced_dir.expanded = true;
        iced_dir.children.push(TreeNode::new("lib.rs"));
        iced_dir.children.push(TreeNode::new("view.rs"));
        tree.children.push(comp_dir);
        tree.children.push(iced_dir);
        tree.children.push(TreeNode::new("README.md"));

        let mut list = List {
            items: vec![
                ListItem {
                    detail: Some("rope · undo/redo".into()),
                    ..ListItem::new("nyawit-editor-core")
                },
                ListItem {
                    detail: Some("76 komponen".into()),
                    selected: true,
                    ..ListItem::new("nyawit-components")
                },
                ListItem {
                    detail: Some("render native".into()),
                    ..ListItem::new("nyawit-editor")
                },
                ListItem {
                    detail: Some("tema Hutan".into()),
                    ..ListItem::new("nyawit-editor-theme")
                },
            ],
            highlighted: Some(1),
        };
        list.select(1);

        let mut context_menu = ContextMenu {
            items: vec![
                MenuItem::new("Salin baris"),
                MenuItem {
                    checked: Some(true),
                    shortcut: Some("Alt+Z".into()),
                    ..MenuItem::new("Bungkus baris")
                },
                MenuItem::separator(),
                MenuItem {
                    disabled: true,
                    ..MenuItem::new("Format (nonaktif)")
                },
            ],
            open: true,
            highlighted: 0,
        };
        context_menu.show();

        let mut popover = Popover::new("Render native katalog + editor, tema Hutan.");
        popover.title = Some("nyawit-editor".into());
        popover.open = true;

        let mut modal = Modal::new(
            "Hapus berkas?",
            "Berkas contoh.rs akan dihapus permanen dari workspace.",
        );
        modal.open = false;

        let mut banner = Banner::new("Tema Hutan Malam aktif");
        banner.tone = Tone::Accent;

        let mut callout = Callout::new("Klik editor di kanan lalu ketik; Ctrl+Z untuk undo.");
        callout.title = Some("Tips".into());

        let chips = vec![
            Chip {
                removable: true,
                tone: Tone::Accent,
                ..Chip::new("Rust")
            },
            Chip {
                tone: Tone::Neutral,
                ..Chip::new("iced")
            },
            Chip {
                tone: Tone::Warning,
                ..Chip::new("GPL-3.0")
            },
        ];

        let mut participant = ParticipantAvatar::new("Ringga", 0);
        participant.speaking = true;

        let facepile = Facepile {
            participants: vec![
                ParticipantAvatar::new("Ringga Mungo", 0),
                ParticipantAvatar::new("Nyawit Dev", 2),
                ParticipantAvatar::new("Sawit Wijaya", 6),
                ParticipantAvatar::new("Ayu Lestari", 1),
                ParticipantAvatar::new("Budi Santoso", 3),
                ParticipantAvatar::new("Citra Dewi", 4),
                ParticipantAvatar::new("Damar", 5),
            ],
            max_visible: 3,
            ..Facepile::default()
        };

        let mut agent_panel = AgentPanel::new();
        let mut thread = AgentThread::new("thread-1", "Review Komponen");
        thread.add_message(AgentMessage::new(
            AgentRole::Assistant,
            "✓ 76 komponen lulus & siap dipakai.",
        ));
        agent_panel.add_thread(thread);
        agent_panel.prompt.placeholder = "Tanya agen…".into();

        let git_items = vec![
            GitStatusIndicator {
                staged: true,
                additions: 412,
                deletions: 38,
                ..GitStatusIndicator::new("src/view.rs", GitFileStatus::Modified)
            },
            GitStatusIndicator::new("examples/showcase/", GitFileStatus::Added),
            GitStatusIndicator::new("stub.rs", GitFileStatus::Deleted),
        ];

        let commits = vec![
            GitGraphCommit::new("merge", ["main", "fitur", "docs"]).head(),
            GitGraphCommit::new("main", ["base"]),
            GitGraphCommit::new("fitur", ["base"]),
            GitGraphCommit::new("docs", ["base"]),
            GitGraphCommit::new("base", [] as [&str; 0]),
        ];
        let mut git_graph = GitLogGraph::new(&commits);
        git_graph.labels = vec![
            GitGraphLabel::new("merge", "Merge branch 'fitur'", ""),
            GitGraphLabel::new("main", "fix(ui): panel notifikasi", ""),
            GitGraphLabel::new("fitur", "feat(ui): sidebar collection", ""),
            GitGraphLabel::new("docs", "docs: checklist paritas", ""),
            GitGraphLabel::new("base", "chore: workspace awal", ""),
        ];

        let mut gutter = Gutter::new(5);
        gutter.set_current_line(Some(2));
        gutter.set_fold(1, Some(FoldMarker::Expanded));
        gutter.set_fold(3, Some(FoldMarker::Collapsed));
        gutter.raise_diagnostic(2, Severity::Error);
        gutter.set_git(3, Some(GitMarker::Added));

        let mut minimap = Minimap::new(120, 10);
        minimap.set_viewport(24, 30);

        let mut diagnostics = InlineDiagnostics::new();
        diagnostics.add(
            Diagnostic::new(18, Severity::Error, "variabel `x` tidak dipakai").with_source("rustc"),
        );
        diagnostics.add(
            Diagnostic::new(23, Severity::Error, "tipe tidak cocok pada argumen")
                .with_source("rustc"),
        );
        diagnostics.add(
            Diagnostic::new(11, Severity::Warning, "fungsi `tanam` jarang dipanggil")
                .with_source("clippy"),
        );
        diagnostics.add(
            Diagnostic::new(4, Severity::Info, "pertimbangkan #[derive(Clone)]")
                .with_source("nyawit"),
        );
        let editor_diagnostics = editor_diagnostics_from(&diagnostics);

        let mut completion = CompletionPopup::new(vec![
            CompletionItem::new("println!", CompletionKind::Snippet).with_detail("makro"),
            CompletionItem::new("print!", CompletionKind::Snippet).with_detail("makro"),
            CompletionItem::new("eprintln!", CompletionKind::Snippet).with_detail("makro"),
            CompletionItem::new("format!", CompletionKind::Function).with_detail("makro"),
        ]);
        completion.open_with("");
        completion.select_index(0);

        let mut hover = HoverPopup::new("Menambah pohon ke hutan ini.")
            .with_title("fn tanam(&mut self, jumlah: u32)");
        hover.show(11, 7);

        let mut find_replace = FindReplaceBar::new();
        find_replace.open(true);
        find_replace.set_query("hutan");
        find_replace.set_replacement("rimba");
        find_replace.search(SAMPLE_MAIN);

        let mut chrome_tabs = TabBar::default();
        chrome_tabs.add(Tab::new("main.rs"));
        chrome_tabs.add(Tab::new("lib.rs"));
        let editor_chrome = EditorChrome::new(
            chrome_tabs,
            Breadcrumb::from_labels(["nyawit", "src", "main.rs"]),
            EditorStatusBar::new(4, 8, "Rust"),
        );
        let mut sticky_scroll = StickyScroll::new();
        sticky_scroll.update(
            &[
                StickyScope::new(0, 40, "fn main()"),
                StickyScope::new(2, 20, "if siap"),
            ],
            10,
            4,
        );

        let mut progress = ProgressBar::new(0.65);
        progress.label = Some("Mengunduh tema".into());
        progress.show_percent = true;

        let mut slider = Slider::new(65.0, 0.0, 100.0).with_step(5.0);
        slider.label = Some("Kecerahan".into());
        slider.show_value = true;

        let mut spinner = Spinner::new();
        spinner.start();

        let mut editor = EditorState::with_text(SAMPLE_MAIN, Language::Rust);
        editor.set_theme(theme.clone());

        let mut app = Self {
            theme: theme.clone(),
            active_code_component: None,
            status: "Klik komponen, atau langsung ketik di editor →".into(),
            clicks: 0,
            loading_btn: Button::surface("Muat ulang"),
            labels: vec![
                Label {
                    text: theme.name.clone(),
                    size: Size::Large,
                    tone: Tone::Neutral,
                    muted: false,
                },
                Label::new("Label biasa 13px"),
                Label {
                    text: "Label redup / keterangan".into(),
                    size: Size::Small,
                    tone: Tone::Neutral,
                    muted: true,
                },
                Label {
                    text: "Label aksen".into(),
                    size: Size::Small,
                    tone: Tone::Accent,
                    muted: false,
                },
            ],
            icons: ["home", "settings", "search", "edit", "git-branch", "star"]
                .iter()
                .map(|icon| Icon::new(*icon))
                .collect(),
            divider_h: Divider::horizontal(),
            divider_v: Divider::vertical(),
            avatar_main: Avatar::new("Ringga Mungo"),
            buttons: vec![
                Button { tone: Tone::Accent, ..Button::filled("Simpan (0)") },
                Button::surface("Batal"),
                Button {
                    tone: Tone::Danger,
                    ..Button::filled("Hapus")
                },
                Button::filled("Nonaktif").disabled(),
            ],
            icon_buttons: [
                ("＋", "Tambah item"),
                ("⟳", "Muat ulang"),
                ("⚙", "Pengaturan"),
                ("✕", "Tutup"),
            ]
            .iter()
            .map(|(icon, tip)| IconButton {
                tooltip: Some((*tip).into()),
                ..IconButton::new(*icon)
            })
            .collect(),
            badges: vec![
                Badge::dot(),
                Badge::count(1),
                Badge::count(24),
                Badge::count(1000),
            ],
            fab: Fab::new("＋"),
            keybindings: vec![
                KeybindingDisplay::parse("ctrl+k ctrl+s", Platform::current())
                    .unwrap_or_else(|| KeybindingDisplay::new(vec![], Platform::current())),
                KeybindingDisplay::parse("ctrl+shift+p", Platform::current())
                    .unwrap_or_else(|| KeybindingDisplay::new(vec![], Platform::current())),
            ],
            diagnostic_indicator: DiagnosticIndicator::new(DiagnosticCounts::default()),
            inline_single: InlineDiagnostics::new(),
            chips,
            chip_biasa: Chip::new("Chip biasa"),
            chip_styled: Chip::new("Styled::view")
                .styled()
                .background(Color::rgb(0x7C, 0x3A, 0xED))
                .shape(8.0)
                .padding(10.0)
                .elevation(4.0),
            chip_selected: true,
            toggle: Toggle {
                on: true,
                disabled: false,
            },
            switch: Switch {
                on: theme.is_dark,
                disabled: false,
            },
            checkbox,
            checkbox_indeterminate,
            tooltip: Tooltip::new("Simpan berkas (Ctrl+S)"),
            tooltip_open: true,
            tab_bar: TabBar {
                tabs: vec![
                    Tab {
                        title: "main.rs".into(),
                        dirty: true,
                        closable: true,
                    },
                    Tab::new("tema.rs"),
                    Tab::new("README.md"),
                    Tab::new("main.kt"),
                    Tab::new("app.ts"),
                    Tab::new("hutan.py"),
                    Tab::new("data.toml"),
                ],
                active: 0,
            },
            tab_docs: vec![
                TabDocument {
                    text: SAMPLE_MAIN.into(),
                    language: Language::Rust,
                },
                TabDocument {
                    text: SAMPLE_THEME.into(),
                    language: Language::Rust,
                },
                TabDocument {
                    text: SAMPLE_README.into(),
                    language: Language::Markdown,
                },
                TabDocument {
                    text: SAMPLE_KOTLIN.into(),
                    language: Language::Kotlin,
                },
                TabDocument {
                    text: SAMPLE_TYPESCRIPT.into(),
                    language: Language::TypeScript,
                },
                TabDocument {
                    text: SAMPLE_PYTHON.into(),
                    language: Language::Python,
                },
                TabDocument {
                    text: SAMPLE_TOML.into(),
                    language: Language::Toml,
                },
            ],
            list,
            tree,
            scrollbar: Scrollbar {
                position: 0.25,
                viewport_ratio: 0.4,
                visible: true,
            },
            breadcrumb: Breadcrumb::from_labels([
                "nyawit-dev",
                "nyawit-editor",
                "crates",
                "iced",
            ]),
            dropdown: Dropdown {
                items: vec![
                    MenuItem {
                        shortcut: Some("Ctrl+O".into()),
                        ..MenuItem::new("Buka berkas")
                    },
                    MenuItem {
                        shortcut: Some("Ctrl+S".into()),
                        ..MenuItem::new("Simpan")
                    },
                    MenuItem::separator(),
                    MenuItem::new("Tutup"),
                ],
                open: false,
                highlighted: 0,
            },
            context_menu,
            popover,
            modal,
            notification: Notification::new("Build berhasil", "76 komponen ter-render iced."),
            notification_visible: true,
            banner,
            callout,
            table: DataTable {
                headers: vec!["Komponen".into(), "Kelompok".into()],
                rows: vec![
                    vec!["Button".into(), "Kontrol".into()],
                    vec!["Avatar".into(), "Dasar".into()],
                    vec!["TabBar".into(), "Navigasi".into()],
                    vec!["Modal".into(), "Overlay".into()],
                ],
                sort_column: None,
                ascending: true,
            },
            table_selected_row: None,
            text_field: {
                let mut field = TextField::new("Ketik nama proyek…");
                field.value = "nyawit-editor".into();
                field
            },
            progress,
            spinner,
            slider,
            radio: RadioGroup::from_labels(["Hutan", "Sungai", "Gunung"]),
            segmented: SegmentedControl::from_labels(["Hari", "Minggu", "Bulan"]),
            pagination: Pagination::new(12),
            accordion,
            splitter: Splitter::new(0.42),
            thumbnail: Thumbnail::from_image(Image::with_dimensions(
                "hutan.png",
                "Ilustrasi Hutan",
                240,
                160,
            )),
            markdown: MarkdownPreview::new(
                "# Nyawit Editor\n\nKomponen **clean-room** *tema Hutan*.\n\n```rust\ncargo run -p nyawit-showcase\n```",
            ),
            facepile,
            participant,
            agent_panel,
            keybinding_platform: Platform::current(),
            git_items,
            git_graph,
            gutter,
            minimap,
            diagnostics,
            editor_diagnostics,
            completion,
            hover,
            signature_popup: SignatureHelpPopup::new(),
            code_action_menu: CodeActionMenu::new(),
            editor_inlay_hints: demo_inlay_hints(SAMPLE_MAIN),
            find_replace,
            editor_chrome,
            sticky_scroll,
            editor,
            editor_font_size: 13.0,
            modal_open: false,
            editor_relative_numbers: false,
            editor_find_open: false,
            editor_completion_open: false,
            editor_show_minimap: true,
            editor_soft_wrap: false,
            editor_scroll_line: 0,
            editor_window_width: 1320.0,
            editor_window_height: 860.0,
            editor_base_lines: SAMPLE_MAIN.lines().map(str::to_owned).collect(),
            nav_bar: NavigationBar::new(vec![
                NavigationItem::new("⌂", "Beranda"),
                NavigationItem::new("✉", "Pesan").with_badge(Badge::count(3)),
                NavigationItem::new("★", "Favorit").with_badge(Badge::dot()),
                NavigationItem::new("⚙", "Setelan"),
            ]),
            nav_rail: NavigationRail::new(vec![
                NavigationItem::new("⌂", "Beranda"),
                NavigationItem::new("⌕", "Cari"),
                NavigationItem::new("✎", "Tulis"),
            ]),
            nav_drawer: {
                let mut drawer = NavigationDrawer::new(vec![
                    NavigationItem::new("✉", "Kotak masuk").with_badge(Badge::count(24)),
                    NavigationItem::new("➤", "Terkirim"),
                    NavigationItem::new("🗑", "Sampah"),
                ]);
                drawer.title = Some("Surat".into());
                drawer.open = true;
                drawer
            },
            top_bar: {
                let mut bar = TopAppBar::new("Hutan Nyawit");
                bar.actions = vec!["⌕".into(), "⋮".into()];
                bar
            },
            bottom_bar: {
                let mut bar = BottomAppBar::new(vec![
                    "☰".into(),
                    "⌕".into(),
                    "✎".into(),
                    "⋮".into(),
                ]);
                bar.fab_icon = Some("＋".into());
                bar
            },
            search_view: SearchView::new(
                "Cari komponen…",
                vec![
                    "Button".into(),
                    "Card".into(),
                    "Carousel".into(),
                    "Checkbox".into(),
                    "Dialog".into(),
                ],
            ),
            dialog: {
                let mut dialog =
                    Dialog::basic("Hapus berkas?", "Berkas contoh.rs akan dihapus permanen.");
                dialog.icon = Some("🗑".into());
                dialog.open = false;
                dialog
            },
            bottom_sheet: {
                let mut sheet = BottomSheet::new("Bagikan ke…  ·  Salin tautan  ·  Unduh");
                sheet.title = Some("Bagikan".into());
                sheet
            },
            snackbar: Snackbar::new("Berkas tersimpan").with_action("Urungkan"),
            date_picker: {
                let mut picker = DatePicker::new(2026, 12);
                picker.select_day(16);
                picker
            },
            time_picker: TimePicker::new(22, 30),
            time_use_24_hour: true,
            carousel: Carousel::new(vec![
                CarouselItem::new("Hutan Malam"),
                CarouselItem::new("Hutan Siang"),
                CarouselItem::new("Rimba Sawit"),
            ]),
            extended_fab: ExtendedFab::new("Buat baru").with_icon("＋"),
            m3_card: {
                let mut card = Card::new(
                    "Kartu Material 3",
                    "Radius 12, padding 16, header avatar dan aksi, tombol di bawah.",
                );
                card.subtitle = Some("Elevated · Filled · Outlined".into());
                card.header_avatar = Some("RM".into());
                card.header_action = Some("⋮".into());
                card.actions = vec!["Buka".into(), "Bagikan".into()];
                card
            },
            m3_progress: ProgressIndicator::linear(0.65),
            extra_select: {
                let mut select = Select::new(
                    "Tema",
                    vec![
                        SelectOption::new("Hutan Malam"),
                        SelectOption::new("Hutan Siang"),
                        SelectOption::new("Rimba (segera)").disabled(),
                    ],
                );
                select.select(0);
                select.focused = true;
                select
            },
            extra_number: NumberInput::new("Jumlah pohon", 250.0, 0.0, 10_000.0).with_step(25.0),
            extra_color: ColorPicker::new("Warna aksen", Color::rgb(0x2E, 0x7D, 0x32)),
            extra_range: RangeSlider::new("Rentang harga", 20.0, 80.0, 0.0, 100.0).with_step(5.0),
            extra_split: SplitButton::new(
                "Simpan",
                vec![
                    MenuAction::new("Simpan sebagai…"),
                    MenuAction::new("Ekspor PDF"),
                ],
            ),
            extra_group: ButtonGroup::new(
                "Rata teks",
                vec![
                    MenuAction::new("Kiri"),
                    MenuAction::new("Tengah"),
                    MenuAction::new("Kanan"),
                ],
            ),
            extra_fab: FabMenu::new(
                "Buat baru",
                vec![
                    MenuAction::with_icon("file", "Berkas"),
                    MenuAction::with_icon("folder", "Folder"),
                ],
            ),
            extra_sheet: SideSheet::new(
                "Detail berkas",
                "lib.rs — katalog komponen Nyawit. Escape menutup panel ini.",
            ),
            extra_focus: {
                let mut order = FocusOrder::new([
                    "Select",
                    "NumberInput",
                    "ColorPicker",
                    "RangeSlider",
                    "SplitButton",
                    "ButtonGroup",
                    "FabMenu",
                    "SideSheet",
                ]);
                order.focus("Select");
                order
            },
            keyboard_target: KeyboardTarget::Editor,
            virtual_list: List {
                items: (0..5_000)
                    .map(|index| ListItem::new(format!("baris-{index:04}.rs")))
                    .collect(),
                highlighted: Some(0),
            },
            virtual_offset: 0.0,
            custom_scale: 1.25,
            custom_density: 1.0,
            custom_font_scale: 1.0,
        };
        app.sync_diagnostics();
        let initial_status = app.status.clone();
        app.sync_extra_focus();
        app.status = initial_status;
        if let Some(name) = page {
            app.open_component_code(name);
        }
        app
    }

    /// Tema efektif sesudah preset density/font-scale kustomisasi.
    fn effective_theme(&self) -> Theme {
        self.theme
            .clone()
            .with_density_factor(self.custom_density)
            .with_font_scale(self.custom_font_scale)
    }
}

impl App {
    fn sync_diagnostics(&mut self) {
        let summary = self.diagnostics.summary();
        self.diagnostic_indicator = DiagnosticIndicator::new(DiagnosticCounts {
            errors: summary.errors,
            warnings: summary.warnings,
            infos: summary.infos,
            hints: summary.hints,
        });
        self.inline_single = InlineDiagnostics::new();
        if let Some(first) = self.diagnostics.items().first() {
            self.inline_single.add(first.clone());
        }
    }

    fn toggle_theme(&mut self) {
        self.theme = if self.theme.is_dark {
            Theme::hutan_siang()
        } else {
            Theme::hutan_malam()
        };
        self.editor.set_theme(self.effective_theme());
        self.banner.message = format!("{} aktif", self.theme.name);
        if let Some(label) = self.labels.first_mut() {
            label.text = self.theme.name.clone();
        }
        self.banner.dismissed = false;
        self.switch.on = self.theme.is_dark;
        self.status = format!("Tema {}", self.theme.name);
    }

    fn save_active_tab_doc(&mut self) {
        if let Some(doc) = self.tab_docs.get_mut(self.tab_bar.active) {
            doc.text = self.editor.text();
        }
    }

    fn load_active_tab_doc(&mut self) {
        if let Some(doc) = self.tab_docs.get(self.tab_bar.active).cloned() {
            self.editor.set_language(doc.language);
            self.editor.set_text(&doc.text);
            self.editor.unfold_all();
            self.editor_scroll_line = 0;
            self.editor_base_lines = doc.text.lines().map(str::to_owned).collect();
            self.editor_inlay_hints = demo_inlay_hints(&doc.text);
            self.signature_popup.hide();
            self.code_action_menu.close();
            self.refresh_find();
        }
    }

    fn mark_dirty(&mut self) {
        if let Some(tab) = self.tab_bar.tabs.get_mut(self.tab_bar.active) {
            tab.dirty = true;
        }
    }

    /// Tutup tab berdasarkan judul; dokumen hanya dibuang bila tab
    /// benar-benar tertutup (tab tak bisa ditutup tidak menggeser
    /// dokumen tab lain), dan editor hanya dimuat ulang bila tab
    /// aktif berubah.
    fn close_tab_by_title(&mut self, title: &str) {
        if self.tab_bar.tabs.len() <= 1 {
            self.status = "Minimal 1 tab tetap terbuka".into();
            return;
        }
        let Some(index) = self.tab_bar.tabs.iter().position(|tab| tab.title == title) else {
            return;
        };
        let was_active = index == self.tab_bar.active;
        self.save_active_tab_doc();
        if !self.tab_bar.close(index) {
            self.status = format!("Tab {title} tidak bisa ditutup");
            return;
        }
        if index < self.tab_docs.len() {
            self.tab_docs.remove(index);
        }
        if was_active {
            self.load_active_tab_doc();
        }
        self.status = format!("Tab {title} ditutup");
    }

    /// Ganti seluruh teks editor lewat Insert agar undo terjaga dan
    /// kursor tidak kembali ke awal seperti `set_text`.
    fn replace_editor_text(&mut self, new_text: &str) {
        let len = self.editor.text().len();
        self.editor
            .set_selection(nyawit_editor::Selection::new(0, len));
        self.editor.apply(Action::Insert(new_text.to_owned()));
        self.mark_dirty();
        self.refresh_find();
        self.jump_to_current_match();
        self.ensure_cursor_visible();
    }

    fn activate_tab(&mut self, index: usize) {
        if index == self.tab_bar.active {
            return;
        }
        self.save_active_tab_doc();
        if self.tab_bar.activate(index) {
            self.load_active_tab_doc();
            if let Some(tab) = self.tab_bar.active_tab() {
                if tab.title != "contoh.rs" {
                    self.active_code_component = None;
                }
                self.status = format!("Tab aktif: {}", tab.title);
            }
        }
    }

    /// Perilaku lama tombol `</>`: contoh kode masuk tab `contoh.rs`.
    fn open_component_code(&mut self, name: &'static str) {
        let Some(snippet) = code_example_for(name) else {
            self.status = format!("Contoh kode untuk {name} belum tersedia");
            return;
        };
        self.save_active_tab_doc();
        let full_text = format!(
            "// Contoh kode: {name}\n// Klik tab lain (main.rs, lib.rs, ...) untuk kembali menyunting.\n\n{snippet}\n"
        );
        if let Some(index) = self
            .tab_bar
            .tabs
            .iter()
            .position(|tab| tab.title == "contoh.rs")
        {
            if let Some(doc) = self.tab_docs.get_mut(index) {
                doc.text = full_text;
                doc.language = Language::Rust;
            }
            if let Some(tab) = self.tab_bar.tabs.get_mut(index) {
                tab.dirty = false;
            }
            self.tab_bar.activate(index);
        } else {
            self.tab_bar.add(Tab::new("contoh.rs"));
            self.tab_docs.push(TabDocument {
                text: full_text,
                language: Language::Rust,
            });
        }
        self.load_active_tab_doc();
        self.active_code_component = Some(name);
        self.keyboard_target = KeyboardTarget::Editor;
        self.status = format!("Contoh kode: {name} → contoh.rs");
    }

    fn refresh_find(&mut self) {
        let text = self.editor.text();
        self.find_replace.search(&text);
    }

    fn jump_to_current_match(&mut self) {
        if let Some(found) = self.find_replace.current_match() {
            self.editor.set_selection(nyawit_editor::Selection::new(
                found.start,
                found.start + found.len(),
            ));
            self.ensure_cursor_visible();
        }
    }

    fn ensure_cursor_visible(&mut self) {
        // Tinggi editor diperkirakan dari tinggi jendela sebenarnya
        // dikurangi header, toolbar, dan status bar (plus bilah
        // cari/penyelesaian bila terbuka). Angka tetap 640px yang
        // lama membuat kursor hilang di bawah viewport pada
        // jendela kecil: ensure mengira 31 baris terlihat padahal
        // hanya sekitar 20 yang muat. Widget sendiri juga
        // mengikuti kursor dari tinggi sebenarnya, ini lapisan
        // kedua di sisi aplikasi.
        let mut chrome = 124.0;
        if self.editor_find_open {
            chrome += 64.0;
        }
        if self.editor_completion_open {
            chrome += 64.0;
        }
        let editor_height = (self.editor_window_height - chrome).max(120.0);
        let visible = CodeEditor::visible_rows(editor_height, self.editor_font_size);
        self.editor_scroll_line = nyawit_editor::code_editor::ensure_visible_scroll(
            self.editor_scroll_line,
            self.editor.cursor_position().line,
            visible,
        );
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::OpenCode(name) => self.open_component_code(name),
            Message::ToggleTheme => self.toggle_theme(),
            Message::Component(name, event) => self.apply_component(name, event),
            Message::EditorEvent(event) => {
                self.keyboard_target = KeyboardTarget::Editor;
                match event {
                    CodeEditorEvent::Action(action) => {
                        self.editor.apply(action);
                        self.editor_inlay_hints = demo_inlay_hints(&self.editor.text());
                        if let Some(tab) = self.tab_bar.tabs.get_mut(self.tab_bar.active) {
                            tab.dirty = true;
                        }
                        self.ensure_cursor_visible();
                        self.status = "Editor: ketik, Ctrl+F/C/V/X/Z/S, Ctrl+/".into();
                    }
                    CodeEditorEvent::SetSelection(selection) => {
                        self.editor.set_selection(selection);
                        self.ensure_cursor_visible();
                    }
                    CodeEditorEvent::Scroll(delta) => {
                        self.editor_scroll_line = nyawit_editor::apply_scroll_delta(
                            self.editor_scroll_line,
                            delta,
                            self.editor.buffer().line_count(),
                        );
                    }
                    CodeEditorEvent::CompletionKey(key) => match key {
                        CompletionKey::Previous => {
                            self.completion.select_previous();
                        }
                        CompletionKey::Next => {
                            self.completion.select_next();
                        }
                        CompletionKey::Accept => {
                            if let Some(insert) = self.completion.accept_insert_text() {
                                self.editor.apply(Action::Insert(insert.clone()));
                                self.mark_dirty();
                                self.ensure_cursor_visible();
                                self.status = format!("Disisipkan ke editor: {insert}");
                            }
                            self.editor_completion_open = false;
                            self.completion.open_with("");
                        }
                        CompletionKey::Dismiss => {
                            self.editor_completion_open = false;
                            self.completion.open_with("");
                        }
                    },
                    CodeEditorEvent::SignatureHelpRequested { trigger } => {
                        self.refresh_signature_popup();
                        self.status = format!(
                        "Signature help demo terpicu '{trigger}' — koma memajukan parameter, ) / Escape menutup"
                    );
                    }
                    CodeEditorEvent::SignatureHelpRetrigger => {
                        self.refresh_signature_popup();
                    }
                    CodeEditorEvent::SignatureHelpDismissed => {
                        self.signature_popup.hide();
                    }
                    CodeEditorEvent::CodeActionRequested => {
                        self.open_demo_code_actions();
                    }
                    CodeEditorEvent::CodeActionKey(key) => match key {
                        CompletionKey::Previous => {
                            self.code_action_menu.select_previous();
                        }
                        CompletionKey::Next => {
                            self.code_action_menu.select_next();
                        }
                        CompletionKey::Accept => {
                            self.accept_demo_code_action();
                        }
                        CompletionKey::Dismiss => {
                            self.code_action_menu.close();
                        }
                    },
                }
            }
            Message::Act(action) => self.act(action),
            Message::Customize(kind, value) => {
                match kind {
                    0 => {
                        self.custom_scale = value;
                        self.status = format!("Scale visual {value}x (layout tetap)");
                    }
                    1 => {
                        self.custom_density = value;
                        self.status = format!("Density {value}x (layout berubah)");
                    }
                    _ => {
                        self.custom_font_scale = value;
                        self.status = format!("Font scale {value}x");
                    }
                }
                self.editor.set_theme(self.effective_theme());
            }
            Message::Key(event) => self.handle_app_key(event),
            Message::WindowResized(width, height) => {
                self.editor_window_width = width;
                self.editor_window_height = height;
                self.ensure_cursor_visible();
            }
        }
    }

    fn set_extra_focus_visuals(&mut self) -> Option<String> {
        let focused = self.extra_focus.focused_id().map(str::to_owned);
        let is = |name: &str| focused.as_deref() == Some(name);
        self.extra_select.focused = is("Select");
        self.extra_number.focused = is("NumberInput");
        self.extra_color.focused = is("ColorPicker");
        self.extra_range.focused = is("RangeSlider");
        self.extra_split.focused = is("SplitButton");
        self.extra_group.focused = is("ButtonGroup");
        self.extra_fab.focused = is("FabMenu");
        self.extra_sheet.focused = is("SideSheet");
        focused
    }

    /// Sinkronkan cincin fokus komponen tambahan dengan urutan Tab.
    fn sync_extra_focus(&mut self) {
        if let Some(name) = self.set_extra_focus_visuals() {
            self.status = format!("Fokus: {name} (Tab/Shift+Tab berpindah)");
        }
    }

    fn should_forward_key_to_extra(&self) -> bool {
        can_forward_key_to_extra(
            self.keyboard_target,
            self.modal_open,
            self.editor_find_open,
            self.editor_completion_open,
            self.signature_popup.is_open(),
            self.code_action_menu.is_open(),
        )
    }

    /// Teruskan tombol navigasi ke komponen tambahan yang fokus.
    /// `true` bila tombol ditangani komponen itu.
    fn handle_extra_key(&mut self, key: ComponentKey) -> bool {
        let handled = match self.extra_focus.focused_id() {
            Some("Select") => self.extra_select.handle_key(key),
            Some("NumberInput") => self.extra_number.handle_key(key),
            Some("ColorPicker") => self.extra_color.handle_key(key),
            Some("RangeSlider") => self.extra_range.handle_key(key),
            Some("SplitButton") => self.extra_split.handle_key(key),
            Some("ButtonGroup") => self.extra_group.handle_key(key),
            Some("FabMenu") => self.extra_fab.handle_key(key),
            Some("SideSheet") => self.extra_sheet.handle_key(key),
            _ => false,
        };
        if handled {
            self.status = match self.extra_focus.focused_id() {
                Some("Select") => self.extra_select.accessible_label(),
                Some("NumberInput") => self.extra_number.accessible_label(),
                Some("ColorPicker") => self.extra_color.accessible_label(),
                Some("RangeSlider") => self.extra_range.accessible_label(),
                Some("SplitButton") => self.extra_split.accessible_label(),
                Some("ButtonGroup") => self.extra_group.accessible_label(),
                Some("FabMenu") => self.extra_fab.accessible_label(),
                Some("SideSheet") => self.extra_sheet.accessible_label(),
                _ => self.status.clone(),
            };
        }
        handled
    }

    /// Memperbarui popup bantuan tanda tangan demo dari posisi
    /// kursor saat ini; tertutup bila kursor di luar panggilan.
    fn refresh_signature_popup(&mut self) {
        let position = self.editor.cursor_position();
        match demo_signature_help(&self.editor.text(), self.editor.selection().head) {
            Some(help) => self
                .signature_popup
                .show(help, position.line, position.column),
            None => self.signature_popup.hide(),
        }
    }

    /// Membuka menu code action demo (Ctrl+.): satu edit sungguhan
    /// yang diterapkan ke editor, satu perintah tanpa server, dan
    /// satu action nonaktif beralasan.
    fn open_demo_code_actions(&mut self) {
        let position = self.editor.cursor_position();
        let line_start = self.editor.selection().head - position.column;
        let insert_at = self.editor.byte_to_lsp_position(line_start);
        let edit = LspWorkspaceEdit {
            changes: [(
                DEMO_DOCUMENT_URI.to_owned(),
                vec![LspTextEdit::new(
                    LspRange::point(insert_at),
                    "// TODO: periksa baris ini\n",
                )],
            )]
            .into_iter()
            .collect(),
            ..LspWorkspaceEdit::default()
        };
        let actions = vec![
            LspCodeAction {
                title: "Sisipkan komentar TODO di baris ini".to_owned(),
                kind: Some("quickfix".to_owned()),
                is_preferred: true,
                edit: Some(edit),
                ..LspCodeAction::default()
            },
            LspCodeAction {
                title: "Jalankan perintah server (demo)".to_owned(),
                kind: Some("source".to_owned()),
                command: Some(LspCommand {
                    title: "Jalankan perintah server (demo)".to_owned(),
                    command: "nyawit.demo.tanam".to_owned(),
                    arguments: Vec::new(),
                }),
                ..LspCodeAction::default()
            },
            LspCodeAction {
                title: "Ekstrak fungsi dari seleksi".to_owned(),
                kind: Some("refactor.extract".to_owned()),
                disabled_reason: Some("seleksi kosong".to_owned()),
                ..LspCodeAction::default()
            },
        ];
        self.code_action_menu
            .open_with(actions, position.line, position.column);
        self.status = "Menu code action demo — ↑/↓ pilih, Enter jalankan, Escape tutup".into();
    }

    /// Menjalankan code action demo terpilih: edit diterapkan ke
    /// editor sebagai satu undo, perintah hanya dilaporkan karena
    /// showcase tidak menjalankan server LSP.
    fn accept_demo_code_action(&mut self) {
        let Some(action) = self.code_action_menu.accept() else {
            return;
        };
        if let Some(edit) = &action.edit {
            match self
                .editor
                .apply_workspace_edit(edit, DEMO_DOCUMENT_URI, true)
            {
                Ok(count) => {
                    self.mark_dirty();
                    self.editor_inlay_hints = demo_inlay_hints(&self.editor.text());
                    self.ensure_cursor_visible();
                    self.status =
                        format!("Code action diterapkan: {} ({count} edit)", action.title);
                }
                Err(error) => {
                    self.status = format!("Code action ditolak: {error}");
                }
            }
        } else if let Some(command) = &action.command {
            self.status = format!(
                "Perintah demo (showcase tanpa server LSP): {}",
                command.command
            );
        }
    }

    /// Pintasan yang sengaja diteruskan widget editor ke aplikasi.
    fn handle_app_key(&mut self, event: iced::keyboard::Event) {
        let iced::keyboard::Event::KeyPressed {
            key,
            modifiers,
            physical_key,
            ..
        } = event
        else {
            return;
        };
        let command = modifiers.control() || modifiers.logo();
        if !command {
            // Navigasi komponen tambahan: Tab/Shift+Tab urutan fokus,
            // panah/Enter/Escape ke komponen yang fokus. Editor tetap
            // menerima tombolnya sendiri lewat widget-nya; di sini
            // hanya tombol navigasi yang diteruskan.
            if self.should_forward_key_to_extra() {
                let named = match key.as_ref() {
                    iced::keyboard::Key::Named(named) => Some(named),
                    _ => None,
                };
                if let Some(named) = named {
                    use iced::keyboard::key::Named;
                    let component_key = match named {
                        Named::Tab if modifiers.shift() => Some(ComponentKey::BackTab),
                        Named::Tab => Some(ComponentKey::Tab),
                        Named::ArrowDown => Some(ComponentKey::Down),
                        Named::ArrowUp => Some(ComponentKey::Up),
                        Named::ArrowLeft => Some(ComponentKey::Left),
                        Named::ArrowRight => Some(ComponentKey::Right),
                        Named::Home => Some(ComponentKey::Home),
                        Named::End => Some(ComponentKey::End),
                        Named::PageUp => Some(ComponentKey::PageUp),
                        Named::PageDown => Some(ComponentKey::PageDown),
                        Named::Enter => Some(ComponentKey::Enter),
                        Named::Space => Some(ComponentKey::Space),
                        Named::Escape => Some(ComponentKey::Escape),
                        _ => None,
                    };
                    if let Some(component_key) = component_key {
                        if matches!(component_key, ComponentKey::Tab | ComponentKey::BackTab) {
                            // RangeSlider memakai Tab untuk berpindah ibu
                            // jari sebelum fokus pindah komponen.
                            if self.extra_focus.is_focused("RangeSlider")
                                && self.extra_range.handle_key(component_key)
                            {
                                self.status = self.extra_range.accessible_label();
                                return;
                            }
                            self.extra_focus.handle_key(component_key);
                            self.sync_extra_focus();
                            return;
                        }
                        if self.handle_extra_key(component_key)
                            && component_key == ComponentKey::Escape
                        {
                            return;
                        }
                    }
                }
            }
            if matches!(
                key.as_ref(),
                iced::keyboard::Key::Named(iced::keyboard::key::Named::Escape)
            ) {
                if self.modal_open {
                    self.act("modal-dismiss");
                } else if self.editor_completion_open {
                    self.editor_completion_open = false;
                    self.completion.open_with("");
                } else if self.editor_find_open {
                    self.editor_find_open = false;
                }
            }
            return;
        }
        if self.modal_open {
            return;
        }
        if matches!(
            key.as_ref(),
            iced::keyboard::Key::Named(iced::keyboard::key::Named::Space)
        ) {
            self.act("editor-completion");
            return;
        }
        let Some(ch) = key.to_latin(physical_key).map(|ch| ch.to_ascii_lowercase()) else {
            return;
        };
        match ch {
            'f' => {
                self.editor_find_open = true;
                self.find_replace.open(false);
                self.refresh_find();
                self.status = "Cari di editor".into();
            }
            'h' => {
                self.editor_find_open = true;
                self.find_replace.open(true);
                self.refresh_find();
                self.status = "Cari & Ganti di editor".into();
            }
            's' => self.act("editor-save"),
            '=' | '+' => self.act("font-plus"),
            '-' => self.act("font-minus"),
            _ => {}
        }
    }

    /// Aksi tombol kecil pratinjau/toolbar, perilaku lama.
    fn act(&mut self, action: &'static str) {
        match action {
            "sheet-open" => {
                self.extra_sheet.show();
                self.keyboard_target = KeyboardTarget::ExtraControls;
                self.extra_focus.focus("SideSheet");
                self.set_extra_focus_visuals();
                self.status = self.extra_sheet.accessible_label();
            }
            "virtual-down" => {
                self.virtual_offset += 10.0 * List::ROW_HEIGHT;
                let window = VirtualWindow::new(
                    self.virtual_list.items.len(),
                    List::ROW_HEIGHT,
                    224.0,
                    self.virtual_offset,
                    2,
                );
                self.virtual_offset = window.scroll_offset;
                self.status = format!(
                    "VirtualList: menggambar baris {}–{} dari {}",
                    window.start + 1,
                    window.end,
                    window.total
                );
            }
            "virtual-up" => {
                self.virtual_offset = (self.virtual_offset - 10.0 * List::ROW_HEIGHT).max(0.0);
                let window = VirtualWindow::new(
                    self.virtual_list.items.len(),
                    List::ROW_HEIGHT,
                    224.0,
                    self.virtual_offset,
                    2,
                );
                self.status = format!(
                    "VirtualList: menggambar baris {}–{} dari {}",
                    window.start + 1,
                    window.end,
                    window.total
                );
            }
            "modal-keep" => {}
            "modal-dismiss" => {
                self.modal_open = false;
                self.modal.dismiss();
                self.status = "Modal ditutup".into();
            }
            "custom-click" => {
                self.status = "Tombol kustom diklik".into();
            }
            "tooltip-toggle" => {
                self.tooltip_open = !self.tooltip_open;
                self.status = if self.tooltip_open {
                    "Tooltip tampil".into()
                } else {
                    "Tooltip sembunyi".into()
                };
            }
            "tab-dirty" => {
                let active = self.tab_bar.active;
                if let Some(tab) = self.tab_bar.tabs.get_mut(active) {
                    tab.dirty = !tab.dirty;
                    self.status = format!("Tab {} dirty: {}", tab.title, tab.dirty);
                }
            }
            "tab-add" => {
                // Nomor terkecil yang belum dipakai: judul duplikat
                // membuat penutupan tab mengenai tab yang salah.
                let mut number = 1;
                while self
                    .tab_bar
                    .tabs
                    .iter()
                    .any(|tab| tab.title == format!("baru_{number}.rs"))
                {
                    number += 1;
                }
                let title = format!("baru_{number}.rs");
                self.save_active_tab_doc();
                self.tab_bar.add(Tab::new(title.clone()));
                self.tab_docs.push(TabDocument {
                    text: format!("// {title}\n"),
                    language: Language::Rust,
                });
                self.load_active_tab_doc();
                self.status = format!("Tab baru: {title}");
            }
            "list-prev" => {
                self.list.highlight_previous();
                if let Some(index) = self.list.highlighted {
                    self.list.select(index);
                    if let Some(item) = self.list.items.get(index) {
                        self.status = format!("List: {}", item.label);
                    }
                }
            }
            "list-next" => {
                self.list.highlight_next();
                if let Some(index) = self.list.highlighted {
                    self.list.select(index);
                    if let Some(item) = self.list.items.get(index) {
                        self.status = format!("List: {}", item.label);
                    }
                }
            }
            "scroll-up" => {
                self.scrollbar.scroll_by(-0.25);
                self.status = format!("Scrollbar {:.0}%", self.scrollbar.position * 100.0);
            }
            "scroll-down" => {
                self.scrollbar.scroll_by(0.25);
                self.status = format!("Scrollbar {:.0}%", self.scrollbar.position * 100.0);
            }
            "breadcrumb-reset" => {
                self.breadcrumb =
                    Breadcrumb::from_labels(["nyawit-dev", "nyawit-editor", "crates", "iced"]);
                self.status = "Breadcrumb direset".into();
            }
            "dropdown-toggle" => {
                if self.dropdown.open {
                    self.dropdown.dismiss();
                } else {
                    self.dropdown.show();
                }
                self.status = "Dropdown Berkas".into();
            }
            "popover-toggle" => {
                self.popover.open = !self.popover.open;
                self.status = if self.popover.open {
                    "Popover terbuka".into()
                } else {
                    "Popover tertutup".into()
                };
            }
            "modal-open" => {
                self.modal.open = true;
                self.modal_open = true;
                self.status = "Modal dibuka".into();
            }
            "notification-restore" => {
                self.notification_visible = true;
                self.status = "Notifikasi tampil".into();
            }
            "banner-restore" => {
                self.banner.dismissed = false;
                self.status = "Banner tampil".into();
            }
            "callout-tone" => {
                self.callout.tone = match self.callout.tone {
                    Tone::Accent => Tone::Warning,
                    Tone::Warning => Tone::Danger,
                    Tone::Danger => Tone::Success,
                    _ => Tone::Accent,
                };
                self.status = format!("Callout nada {:?}", self.callout.tone);
            }
            "textfield-secret" => {
                let secret = self.text_field.toggle_secret();
                self.status = if secret {
                    "TextField mode sandi".into()
                } else {
                    "TextField mode teks".into()
                };
            }
            "textfield-clear" => {
                self.text_field.clear();
                self.status = "TextField dibersihkan".into();
            }
            "progress-minus" => {
                self.progress.indeterminate = false;
                self.progress.set_value(self.progress.fraction() - 0.1);
                self.status = format!("ProgressBar {}", self.progress.percent_text());
            }
            "progress-plus" => {
                self.progress.indeterminate = false;
                self.progress.set_value(self.progress.fraction() + 0.1);
                self.status = format!("ProgressBar {}", self.progress.percent_text());
            }
            "progress-indeterminate" => {
                self.progress.indeterminate = !self.progress.indeterminate;
                self.status = "ProgressBar tak tentu".into();
            }
            "spinner-toggle" => {
                if self.spinner.running {
                    self.spinner.stop();
                } else {
                    self.spinner.start();
                }
                self.status = if self.spinner.running {
                    "Spinner berputar".into()
                } else {
                    "Spinner dijeda".into()
                };
            }
            "slider-min" => {
                self.slider.set_value(self.slider.min);
                self.status = format!("Slider: {}", self.slider.value_text());
            }
            "slider-minus" => {
                self.slider.set_value(self.slider.value - 5.0);
                self.status = format!("Slider: {}", self.slider.value_text());
            }
            "slider-plus" => {
                self.slider.set_value(self.slider.value + 5.0);
                self.status = format!("Slider: {}", self.slider.value_text());
            }
            "slider-max" => {
                self.slider.set_value(self.slider.max);
                self.status = format!("Slider: {}", self.slider.value_text());
            }
            "splitter-left" => {
                self.splitter.set_ratio(self.splitter.ratio - 0.1);
                self.status = format!("Splitter {:.0}%", self.splitter.ratio * 100.0);
            }
            "splitter-half" => {
                self.splitter.set_ratio(0.5);
                self.status = "Splitter 50%".into();
            }
            "splitter-right" => {
                self.splitter.set_ratio(self.splitter.ratio + 0.1);
                self.status = format!("Splitter {:.0}%", self.splitter.ratio * 100.0);
            }
            "facepile-add" => {
                let index = self.facepile.total() + 1;
                self.facepile
                    .add(ParticipantAvatar::new(format!("User {index}"), index));
                self.status = self.facepile.summary();
            }
            "facepile-pop" => {
                if self.facepile.participants.len() > 1 {
                    self.facepile.participants.pop();
                }
                self.status = self.facepile.summary();
            }
            "keybinding-win" => {
                self.keybinding_platform = Platform::Windows;
                self.keybindings = vec![
                    KeybindingDisplay::parse("ctrl+k ctrl+s", self.keybinding_platform)
                        .unwrap_or_else(|| {
                            KeybindingDisplay::new(vec![], self.keybinding_platform)
                        }),
                    KeybindingDisplay::parse("ctrl+shift+p", self.keybinding_platform)
                        .unwrap_or_else(|| {
                            KeybindingDisplay::new(vec![], self.keybinding_platform)
                        }),
                ];
            }
            "keybinding-mac" => {
                self.keybinding_platform = Platform::MacOs;
                self.keybindings = vec![
                    KeybindingDisplay::parse("ctrl+k ctrl+s", self.keybinding_platform)
                        .unwrap_or_else(|| {
                            KeybindingDisplay::new(vec![], self.keybinding_platform)
                        }),
                    KeybindingDisplay::parse("ctrl+shift+p", self.keybinding_platform)
                        .unwrap_or_else(|| {
                            KeybindingDisplay::new(vec![], self.keybinding_platform)
                        }),
                ];
            }
            "keybinding-linux" => {
                self.keybinding_platform = Platform::Linux;
                self.keybindings = vec![
                    KeybindingDisplay::parse("ctrl+k ctrl+s", self.keybinding_platform)
                        .unwrap_or_else(|| {
                            KeybindingDisplay::new(vec![], self.keybinding_platform)
                        }),
                    KeybindingDisplay::parse("ctrl+shift+p", self.keybinding_platform)
                        .unwrap_or_else(|| {
                            KeybindingDisplay::new(vec![], self.keybinding_platform)
                        }),
                ];
            }
            "gutter-relative" => {
                self.gutter.relative_line_numbers = !self.gutter.relative_line_numbers;
                self.status = format!("Gutter relatif: {}", self.gutter.relative_line_numbers);
            }
            "diag-add" => {
                self.diagnostics
                    .add(Diagnostic::new(10, Severity::Info, "saran optimasi loop"));
                self.editor_diagnostics = editor_diagnostics_from(&self.diagnostics);
                self.sync_diagnostics();
                self.status = "Diagnostik info ditambah".into();
            }
            "diag-clear" => {
                if self.diagnostics.is_empty() {
                    self.diagnostics.add(
                        Diagnostic::new(18, Severity::Error, "variabel `x` tidak dipakai")
                            .with_source("rustc"),
                    );
                } else {
                    self.diagnostics.clear();
                }
                self.editor_diagnostics = editor_diagnostics_from(&self.diagnostics);
                self.sync_diagnostics();
                self.status = "Diagnostik dibersihkan".into();
            }
            "completion-insert" => {
                if let Some(text) = self
                    .completion
                    .selected_item()
                    .map(|item| item.insert_text.clone())
                {
                    self.editor.apply(Action::Insert(text.clone()));
                    self.mark_dirty();
                    self.ensure_cursor_visible();
                    self.status = format!("Disisipkan ke editor: {text}");
                }
            }
            "hover-toggle" => {
                if self.hover.is_open() {
                    self.hover.hide();
                } else {
                    self.hover.show(11, 7);
                }
            }
            "card-elevated" => {
                self.m3_card.variant = nyawit_components::material3::CardVariant::Elevated;
                self.status = "Card Elevated".into();
            }
            "card-filled" => {
                self.m3_card.variant = nyawit_components::material3::CardVariant::Filled;
                self.status = "Card Filled".into();
            }
            "card-outlined" => {
                self.m3_card.variant = nyawit_components::material3::CardVariant::Outlined;
                self.status = "Card Outlined".into();
            }
            "topbar-small" => {
                self.top_bar.variant = nyawit_components::material3::TopAppBarVariant::Small;
            }
            "topbar-medium" => {
                self.top_bar.variant = nyawit_components::material3::TopAppBarVariant::Medium;
            }
            "topbar-large" => {
                self.top_bar.variant = nyawit_components::material3::TopAppBarVariant::Large;
            }
            "topbar-center" => {
                self.top_bar.variant =
                    nyawit_components::material3::TopAppBarVariant::CenterAligned;
            }
            "search-clear" => {
                self.search_view.bar.clear();
                self.status = "Kueri dibersihkan".into();
            }
            "dialog-open" => {
                self.dialog.open = true;
                self.status = "Dialog dibuka".into();
            }
            "sheet-half" => {
                self.bottom_sheet.set_fraction(0.5);
                self.status = "BottomSheet setengah".into();
            }
            "sheet-full" => {
                self.bottom_sheet.set_fraction(1.0);
                self.status = "BottomSheet penuh".into();
            }
            "sheet-close" => {
                self.bottom_sheet.dismiss();
                self.status = "BottomSheet ditutup".into();
            }
            "snackbar-show" => {
                self.snackbar = Snackbar::new("Perubahan tersimpan").with_action("Urungkan");
                self.status = "Snackbar tampil".into();
            }
            "time-minus" => {
                self.time_picker.add_minutes(-15);
                self.status = format!("Waktu: {}", self.time_picker.text());
            }
            "time-plus" => {
                self.time_picker.add_minutes(15);
                self.status = format!("Waktu: {}", self.time_picker.text());
            }
            "time-format" => {
                self.time_use_24_hour = !self.time_use_24_hour;
                self.time_picker.use_24_hour = self.time_use_24_hour;
                self.status = format!("Waktu: {}", self.time_picker.text());
            }
            "progress-ind-minus" => {
                let value = (self.m3_progress.fraction() - 0.1).clamp(0.0, 1.0);
                self.m3_progress.set_value(value);
            }
            "progress-ind-plus" => {
                let value = (self.m3_progress.fraction() + 0.1).clamp(0.0, 1.0);
                self.m3_progress.set_value(value);
            }
            "progress-ind-kind" => {
                self.m3_progress.kind = match self.m3_progress.kind {
                    ProgressKind::Linear => ProgressKind::Circular,
                    ProgressKind::Circular => ProgressKind::Linear,
                };
            }
            "editor-find" => {
                self.editor_find_open = !self.editor_find_open;
                if self.editor_find_open {
                    self.find_replace.open(true);
                    self.refresh_find();
                    self.status = "Cari & Ganti di editor".into();
                }
            }
            "editor-completion" => {
                self.editor_completion_open = !self.editor_completion_open;
                if self.editor_completion_open {
                    self.completion.open_with("");
                }
            }
            "editor-relative" => {
                self.editor_relative_numbers = !self.editor_relative_numbers;
                self.status = format!(
                    "Nomor baris relatif: {}",
                    if self.editor_relative_numbers {
                        "nyala"
                    } else {
                        "mati"
                    }
                );
            }
            "editor-minimap" => {
                self.editor_show_minimap = !self.editor_show_minimap;
                self.checkbox.checked = self.editor_show_minimap;
            }
            "editor-wrap" => {
                self.editor_soft_wrap = !self.editor_soft_wrap;
                self.status = format!(
                    "Soft-wrap + sticky scroll: {} (inlay hint ikut menentukan putus baris)",
                    if self.editor_soft_wrap {
                        "nyala"
                    } else {
                        "mati"
                    }
                );
            }
            "font-minus" => {
                self.editor_font_size = (self.editor_font_size - 1.0).clamp(11.0, 18.0);
                self.status = format!("Ukuran font editor {:.0}px", self.editor_font_size);
            }
            "font-plus" => {
                self.editor_font_size = (self.editor_font_size + 1.0).clamp(11.0, 18.0);
                self.status = format!("Ukuran font editor {:.0}px", self.editor_font_size);
            }
            "editor-undo" => {
                self.editor.apply(Action::Undo);
                self.status = "Editor: urungkan".into();
            }
            "editor-redo" => {
                self.editor.apply(Action::Redo);
                self.status = "Editor: ulangi".into();
            }
            "editor-save" => {
                self.save_active_tab_doc();
                if let Some(tab) = self.tab_bar.tabs.get_mut(self.tab_bar.active) {
                    tab.dirty = false;
                }
                self.editor_base_lines = self.editor.text().lines().map(str::to_owned).collect();
                self.status = "Editor: tersimpan".into();
            }
            "editor-language" => {
                let all = Language::ALL;
                let current = self.editor.language();
                let next = all
                    .iter()
                    .position(|language| *language == current)
                    .map_or(Language::Rust, |index| all[(index + 1) % all.len()]);
                self.editor.set_language(next);
                if let Some(doc) = self.tab_docs.get_mut(self.tab_bar.active) {
                    doc.language = next;
                }
                self.status = format!("Bahasa editor: {}", next.name());
            }
            "diag-next" => {
                if let Some(first) = self.diagnostics.items().first() {
                    self.editor_scroll_line = first.line.saturating_sub(4);
                    self.status = format!("Baris {}: {}", first.line + 1, first.message);
                }
            }
            _ => {}
        }
    }

    /// Terapkan event komponen ke instance state terkait, perilaku lama.
    fn apply_component(&mut self, name: &'static str, event: ComponentEvent) {
        match (name, &event) {
            ("NumberInput" | "ColorPicker", ComponentEvent::TextChanged(_, _)) => {
                self.keyboard_target = KeyboardTarget::TextInput;
                self.extra_focus.focus(name);
                self.set_extra_focus_visuals();
            }
            (
                "Select" | "NumberInput" | "ColorPicker" | "RangeSlider" | "SplitButton"
                | "ButtonGroup" | "FabMenu" | "SideSheet",
                _,
            ) => {
                self.keyboard_target = KeyboardTarget::ExtraControls;
                self.extra_focus.focus(name);
                self.set_extra_focus_visuals();
            }
            ("TextField" | "FindReplaceBar" | "AgentPanel" | "SearchBar" | "SearchView", _) => {
                self.keyboard_target = KeyboardTarget::TextInput;
            }
            ("CompletionPopup", _) => {
                self.keyboard_target = KeyboardTarget::Editor;
            }
            _ => {}
        }
        match (name, event) {
            ("Label", ComponentEvent::Pressed(label)) => {
                self.status = format!("Label: {label}");
            }
            ("Icon", ComponentEvent::Pressed(icon)) => {
                self.status = format!("Icon: {icon}");
            }
            ("Avatar", ComponentEvent::Pressed(name)) => {
                self.status = format!("Avatar: {name}");
            }
            ("Chip", ComponentEvent::Pressed(label)) => {
                if label == "Rust" {
                    self.chip_selected = !self.chip_selected;
                    self.status = format!("Chip Rust terpilih: {}", self.chip_selected);
                } else {
                    self.status = format!("Chip {label} diklik");
                }
            }
            ("Button", ComponentEvent::Pressed(label)) => match label.as_str() {
                "Muat ulang" => {
                    self.loading_btn.loading = !self.loading_btn.loading;
                    self.status = if self.loading_btn.loading {
                        "Button: sedang memuat…".into()
                    } else {
                        "Button: siap diklik".into()
                    };
                }
                "Upload" => self.status = "Button upload diklik".into(),
                _ => {
                    self.clicks += 1;
                    if label.starts_with("Simpan") {
                        if let Some(button) = self.buttons.first_mut() {
                            button.label = format!("Simpan ({})", self.clicks);
                        }
                    }
                    self.status = format!("Button {label} diklik {}×", self.clicks);
                }
            },
            ("IconButton", ComponentEvent::Pressed(icon)) => {
                self.status = format!("IconButton: {icon}");
            }
            ("Toggle", ComponentEvent::Toggled(_, on)) => {
                self.toggle.on = on;
                self.status = format!("Toggle {}", if on { "hidup" } else { "mati" });
            }
            ("Switch", ComponentEvent::Toggled(_, on)) => {
                self.switch.on = on;
                if on != self.theme.is_dark {
                    self.toggle_theme();
                }
            }
            ("Checkbox", ComponentEvent::Toggled(label, checked)) => {
                if label == "Tampilkan minimap" {
                    self.checkbox.checked = checked;
                    self.editor_show_minimap = checked;
                    self.status = format!("Minimap editor: {checked}");
                } else if self.checkbox_indeterminate.indeterminate {
                    self.checkbox_indeterminate.indeterminate = false;
                    self.checkbox_indeterminate.checked = true;
                    self.status = "Pilih semua berkas: tercentang".into();
                } else if self.checkbox_indeterminate.checked {
                    self.checkbox_indeterminate.checked = false;
                    self.status = "Pilih semua berkas: kosong".into();
                } else {
                    self.checkbox_indeterminate.set_indeterminate();
                    self.status = "Pilih semua berkas: sebagian".into();
                }
            }
            ("Tab", ComponentEvent::Pressed(title)) => {
                self.status = format!("Tab {title} dipilih");
            }
            ("Tab", ComponentEvent::Dismissed(title)) => self.close_tab_by_title(&title),
            ("TabBar", ComponentEvent::Selected(_, index)) => self.activate_tab(index),
            ("TabBar", ComponentEvent::Dismissed(title)) => self.close_tab_by_title(&title),
            ("List", ComponentEvent::Selected(_, index)) => {
                if self.list.select(index) {
                    if let Some(item) = self.list.items.get(index) {
                        self.status = format!("List: {}", item.label);
                    }
                }
            }
            ("TreeView", ComponentEvent::Toggled(path, _))
            | ("TreeView", ComponentEvent::Pressed(path)) => {
                // Identitas jalur unik: dua daun `lib.rs` di folder
                // berbeda tidak lagi tertukar.
                if let Some(index) = self
                    .tree
                    .visible_paths()
                    .iter()
                    .position(|candidate| candidate == &path)
                {
                    self.tree.toggle_visible_at(index);
                }
                self.status = format!("TreeView: {path}");
            }
            ("Scrollbar", ComponentEvent::ValueChanged(_, value)) => {
                self.scrollbar.set_position(value);
                self.status = format!("Scrollbar {:.0}%", value * 100.0);
            }
            ("Breadcrumb", ComponentEvent::Selected(_, index)) => {
                self.breadcrumb.navigate_to(index);
                let path = self
                    .breadcrumb
                    .items
                    .iter()
                    .map(|item| item.label.as_str())
                    .collect::<Vec<_>>()
                    .join(" / ");
                self.status = format!("Breadcrumb: {path}");
            }
            ("Pagination", ComponentEvent::Selected(_, page)) => {
                self.pagination.set_page(page);
                self.status = format!(
                    "Halaman {} dari {}",
                    self.pagination.page, self.pagination.total_pages
                );
            }
            ("SegmentedControl", ComponentEvent::Selected(_, index)) => {
                self.segmented.select(index);
                self.status = format!(
                    "Segmented: {}",
                    self.segmented
                        .selected_segment()
                        .map_or("-", |segment| segment.label.as_str())
                );
            }
            ("Dropdown", ComponentEvent::Selected(_, index)) => {
                if let Some(item) = self.dropdown.items.get(index) {
                    self.dropdown.highlighted = index;
                    let label = item.label.clone();
                    self.dropdown.dismiss();
                    self.status = format!("Dropdown: {label}");
                }
            }
            ("ContextMenu", ComponentEvent::Selected(_, index)) => {
                if let Some(item) = self.context_menu.items.get_mut(index) {
                    self.context_menu.highlighted = index;
                    if let Some(checked) = item.checked {
                        item.checked = Some(!checked);
                    }
                    self.status = format!("ContextMenu: {}", item.label);
                }
            }
            ("Modal", ComponentEvent::Dismissed(_)) => {
                self.modal.dismiss();
                self.modal.open = false;
                self.modal_open = false;
                self.status = "Modal dibatalkan".into();
            }
            ("Modal", ComponentEvent::Pressed(_)) => {
                self.modal.open = false;
                self.modal_open = false;
                self.status = "Berkas dihapus".into();
            }
            ("Notification", ComponentEvent::Dismissed(_)) => {
                self.notification_visible = false;
                self.status = "Notifikasi ditutup".into();
            }
            ("Banner", ComponentEvent::Dismissed(_)) => {
                self.banner.dismiss();
                self.status = "Banner ditutup.".into();
            }
            ("DataTable", ComponentEvent::Selected(_, column)) => {
                self.table.sort_by(column);
                self.status = format!("DataTable diurutkan menurut kolom {column}");
            }
            ("DataTable", ComponentEvent::Pressed(first_cell)) => {
                if let Some(index) = self
                    .table
                    .rows
                    .iter()
                    .position(|row| row.first() == Some(&first_cell))
                {
                    self.table_selected_row = Some(index);
                    self.status = format!("DataTable baris: {first_cell}");
                }
            }
            ("TextField", ComponentEvent::TextChanged(_, value))
            | ("TextField", ComponentEvent::Submitted(_, value)) => {
                self.text_field.set_value(value);
            }
            ("Slider", ComponentEvent::ValueChanged(_, value)) => {
                self.slider.set_value(value);
                self.status = format!("Slider: {}", self.slider.value_text());
            }
            ("RadioGroup", ComponentEvent::Selected(_, index)) => {
                self.radio.select(index);
                self.status = format!("Radio: {}", self.radio.selected_value().unwrap_or("-"));
            }
            ("Accordion", ComponentEvent::Selected(_, index)) => {
                self.accordion.toggle(index);
                if let Some(item) = self.accordion.items.get(index) {
                    self.status = format!("Accordion: {}", item.title);
                }
            }
            ("Splitter", ComponentEvent::ValueChanged(_, ratio)) => {
                self.splitter.set_ratio(ratio);
                self.status = format!("Splitter {:.0}%", self.splitter.ratio * 100.0);
            }
            ("Splitter", ComponentEvent::Pressed(_)) => {
                self.splitter.set_ratio(0.5);
                self.status = "Splitter 50%".into();
            }
            ("Thumbnail", ComponentEvent::Pressed(alt)) => {
                self.thumbnail.toggle_selected();
                self.status = if self.thumbnail.selected {
                    "Thumbnail dipilih".into()
                } else {
                    "Thumbnail batal dipilih".into()
                };
                let _ = alt;
            }
            ("MarkdownPreview", ComponentEvent::Pressed(link)) => {
                self.status = format!("Markdown tautan: {link}");
            }
            ("ParticipantAvatar", ComponentEvent::Pressed(_)) => {
                self.participant.status = match self.participant.status {
                    PresenceStatus::Online => PresenceStatus::Away,
                    PresenceStatus::Away => PresenceStatus::Busy,
                    PresenceStatus::Busy => PresenceStatus::Offline,
                    PresenceStatus::Offline => PresenceStatus::Online,
                };
                self.participant.speaking = self.participant.status == PresenceStatus::Online;
                self.status = self.participant.accessibility_label();
            }
            ("AgentPanel", ComponentEvent::TextChanged(_, value)) => {
                self.agent_panel.prompt.value = value;
            }
            ("AgentPanel", ComponentEvent::Submitted(_, value)) => {
                self.agent_panel.prompt.value = value;
                if let Some(prompt) = self.agent_panel.submit_prompt() {
                    if let Some(thread) = self.agent_panel.active_thread_mut() {
                        thread.add_message(AgentMessage::new(
                            AgentRole::Assistant,
                            format!("Menerima \"{prompt}\" — 76 komponen aktif."),
                        ));
                    }
                    self.status = format!("Agen membalas: {prompt}");
                }
            }
            ("GitStatusIndicator", ComponentEvent::Pressed(path)) => {
                if let Some(item) = self.git_items.iter_mut().find(|item| item.path == path) {
                    item.staged = !item.staged;
                    self.status = item.label();
                }
            }
            ("GitLogGraph", ComponentEvent::Selected(_, index)) => {
                self.status = match self.git_graph.labels.get(index) {
                    Some(label) => format!("Commit {}", label.message),
                    None => format!("Commit baris {}", index + 1),
                };
            }
            ("Gutter", ComponentEvent::Selected(_, line)) => {
                if self.gutter.toggle_fold(line).is_some() {
                    self.status = format!("Gutter: lipat baris {}", line + 1);
                } else {
                    self.gutter.set_current_line(Some(line));
                    self.status = format!("Gutter: baris {}", line + 1);
                }
            }
            ("Minimap", ComponentEvent::ValueChanged(_, fraction)) => {
                let row = (fraction * self.minimap.rows() as f32) as usize;
                if let Some(target) = self.minimap.click_row(row) {
                    self.status = format!("Minimap: lompat ke baris {}", target + 1);
                }
            }
            ("InlineDiagnostics", ComponentEvent::Selected(_, index)) => {
                if let Some(diagnostic) = self.diagnostics.items().get(index) {
                    self.status = format!("Baris {}: {}", diagnostic.line + 1, diagnostic.message);
                }
            }
            ("CompletionPopup", ComponentEvent::Selected(_, position)) => {
                self.completion.select_index(position);
                if let Some(insert) = self.completion.accept_insert_text() {
                    self.editor.apply(Action::Insert(insert.clone()));
                    self.mark_dirty();
                    self.ensure_cursor_visible();
                    self.status = format!("Disisipkan ke editor: {insert}");
                }
                self.editor_completion_open = false;
                self.completion.open_with("");
            }
            ("FindReplaceBar", ComponentEvent::TextChanged(id, value)) => {
                if id.ends_with("replacement") {
                    self.find_replace.set_replacement(value);
                } else {
                    self.find_replace.set_query(value);
                }
                self.refresh_find();
                self.status = format!("Find: {}", self.find_replace.counter_label());
            }
            ("FindReplaceBar", ComponentEvent::Submitted(_, _)) => {
                self.find_replace.next_match();
                self.jump_to_current_match();
                self.status = format!("Find: {}", self.find_replace.counter_label());
            }
            ("FindReplaceBar", ComponentEvent::Pressed(id)) => {
                match id.rsplit(':').next().unwrap_or_default() {
                    "toggle-case" => {
                        self.find_replace.toggle_case_sensitive();
                        self.refresh_find();
                    }
                    "toggle-regex" => {
                        self.find_replace.toggle_regex();
                        self.refresh_find();
                    }
                    "toggle-word" => {
                        self.find_replace.toggle_whole_word();
                        self.refresh_find();
                    }
                    "previous" => {
                        self.find_replace.previous_match();
                        self.jump_to_current_match();
                    }
                    "next" => {
                        self.find_replace.next_match();
                        self.jump_to_current_match();
                    }
                    "replace" => {
                        let text = self.editor.text();
                        if let Some((new_text, _)) = self.find_replace.replace_current(&text) {
                            self.replace_editor_text(&new_text);
                            self.status = "Diganti 1 kecocokan".into();
                        } else {
                            self.status = "Tidak ada kecocokan aktif".into();
                        }
                    }
                    "replace-all" => {
                        let text = self.editor.text();
                        let (new_text, count) = self.find_replace.replace_all(&text);
                        self.replace_editor_text(&new_text);
                        self.status = format!("Diganti semua: {count}");
                    }
                    _ => {}
                }
            }
            ("Fab", ComponentEvent::Pressed(icon)) => {
                self.status = format!("Fab {icon} diklik");
            }
            ("ExtendedFab", ComponentEvent::Pressed(_)) => {
                self.extended_fab.toggle_expanded();
                self.status = format!(
                    "ExtendedFab {}",
                    if self.extended_fab.expanded {
                        "diperluas"
                    } else {
                        "diciutkan"
                    }
                );
            }
            ("Card", ComponentEvent::Pressed(action)) => {
                self.status = format!("Card: {action}");
            }
            ("NavigationBar", ComponentEvent::Selected(label, index)) => {
                self.nav_bar.select(index);
                self.status = format!("NavigationBar: {label}");
            }
            ("NavigationRail", ComponentEvent::Selected(label, index)) => {
                self.nav_rail.select(index);
                self.status = format!("NavigationRail: {label}");
            }
            ("NavigationDrawer", ComponentEvent::Selected(label, index)) => {
                self.nav_drawer.select(index);
                self.nav_drawer.open = true;
                self.status = format!("NavigationDrawer: {label}");
            }
            ("NavigationDrawer", ComponentEvent::Pressed(_)) => {
                self.nav_drawer.open = true;
                self.status = "NavigationDrawer dibuka".into();
            }
            ("BottomSheet", ComponentEvent::Pressed(_)) => {
                self.bottom_sheet.open = true;
                self.bottom_sheet.set_fraction(0.5);
                self.status = "BottomSheet dibuka".into();
            }
            ("TopAppBar", ComponentEvent::Pressed(action)) => {
                self.status = format!("TopAppBar: {action}");
            }
            ("BottomAppBar", ComponentEvent::Pressed(action)) => {
                self.status = format!("BottomAppBar: {action}");
            }
            ("SearchBar", ComponentEvent::TextChanged(_, value)) => {
                self.search_view.bar.set_query(value);
            }
            ("SearchBar", ComponentEvent::Submitted(_, value)) => {
                self.search_view.bar.set_query(value);
                self.status = format!("SearchBar: {}", self.search_view.bar.query);
            }
            ("SearchBar", ComponentEvent::Selected(suggestion, _)) => {
                self.search_view.bar.set_query(suggestion.clone());
                self.status = format!("SearchBar: {suggestion}");
            }
            ("SearchBar", ComponentEvent::Dismissed(_)) => {
                self.search_view.bar.clear();
                self.status = "Kueri dibersihkan".into();
            }
            ("SearchBar", ComponentEvent::Pressed(avatar)) => {
                self.status = format!("SearchBar avatar: {avatar}");
            }
            ("Dialog", ComponentEvent::Pressed(label)) => {
                if self.dialog.open {
                    self.dialog.confirm();
                    self.status = format!("Dialog: {label}");
                } else {
                    self.dialog.open = true;
                    self.status = "Dialog dibuka".into();
                }
            }
            ("Dialog", ComponentEvent::Dismissed(_)) => {
                self.dialog.dismiss();
                self.status = "Dialog dibatalkan".into();
            }
            ("Snackbar", ComponentEvent::Pressed(action)) => {
                self.snackbar.dismiss();
                self.status = format!("Snackbar: {action}");
            }
            ("Snackbar", ComponentEvent::Dismissed(_)) => {
                self.snackbar.dismiss();
                self.status = "Snackbar ditutup".into();
            }
            ("DatePicker", ComponentEvent::Selected(_, day)) => {
                self.date_picker.select_day(day as u32);
                self.status = format!(
                    "Tanggal: {}",
                    self.date_picker.selected_text().unwrap_or_default()
                );
            }
            ("DatePicker", ComponentEvent::Pressed(id)) => {
                if id.ends_with("previous") {
                    self.date_picker.previous_month();
                } else if id.ends_with("next") {
                    self.date_picker.next_month();
                }
                self.status = format!(
                    "{} {}",
                    self.date_picker.month_name(),
                    self.date_picker.year
                );
            }
            ("Carousel", ComponentEvent::Selected(title, index)) => {
                if index < self.carousel.items.len() {
                    self.carousel.index = index;
                }
                self.status = format!("Carousel: {title}");
            }
            ("Select", ComponentEvent::Toggled(_, open)) => {
                if open {
                    self.extra_select.open_menu();
                } else {
                    self.extra_select.close_menu();
                }
                self.status = self.extra_select.accessible_label();
            }
            ("Select", ComponentEvent::Selected(_, index)) => {
                self.extra_select.select(index);
                self.status = self.extra_select.accessible_label();
            }
            ("NumberInput", ComponentEvent::TextChanged(_, value)) => {
                self.extra_number.set_text(value);
            }
            ("NumberInput", ComponentEvent::Submitted(_, _)) => {
                self.extra_number.commit_text();
                self.status = self.extra_number.accessible_label();
            }
            ("NumberInput", ComponentEvent::ValueChanged(_, value)) => {
                self.extra_number.set_value(f64::from(value));
                self.status = self.extra_number.accessible_label();
            }
            ("ColorPicker", ComponentEvent::Toggled(_, open)) => {
                self.extra_color.open = open;
                self.status = self.extra_color.accessible_label();
            }
            ("ColorPicker", ComponentEvent::Selected(_, index)) => {
                self.extra_color.select_swatch(index);
                self.status = self.extra_color.accessible_label();
            }
            ("ColorPicker", ComponentEvent::TextChanged(_, value)) => {
                self.extra_color.set_hex_text(value);
            }
            ("ColorPicker", ComponentEvent::Submitted(_, _)) => {
                self.extra_color.commit_hex();
                self.status = self.extra_color.accessible_label();
            }
            ("ColorPicker", ComponentEvent::ValueChanged(id, value)) => {
                let mut hsv = self.extra_color.hsv();
                if id.ends_with(":hue") {
                    hsv.hue = value;
                } else if id.ends_with(":saturation") {
                    hsv.saturation = value;
                } else if id.ends_with(":value") {
                    hsv.value = value;
                }
                self.extra_color.set_hsv(hsv);
                self.status = self.extra_color.accessible_label();
            }
            ("RangeSlider", ComponentEvent::ValueChanged(id, value)) => {
                if id.ends_with(":low") {
                    self.extra_range.set_low(value);
                } else {
                    self.extra_range.set_high(value);
                }
                self.status = self.extra_range.accessible_label();
            }
            ("SplitButton", ComponentEvent::Pressed(label)) => {
                self.status = format!("SplitButton: {label}");
            }
            ("SplitButton", ComponentEvent::Toggled(_, open)) => {
                if open {
                    self.extra_split.open_menu();
                } else {
                    self.extra_split.close_menu();
                }
                self.status = self.extra_split.accessible_label();
            }
            ("SplitButton", ComponentEvent::Selected(_, index)) => {
                self.extra_split.select_action(index);
                self.status = format!(
                    "SplitButton aksi: {}",
                    self.extra_split
                        .actions
                        .get(index)
                        .map(|action| action.label.as_str())
                        .unwrap_or_default()
                );
            }
            ("ButtonGroup", ComponentEvent::Selected(_, index)) => {
                self.extra_group.select(index);
                self.status = self.extra_group.accessible_label();
            }
            ("FabMenu", ComponentEvent::Toggled(_, open)) => {
                self.extra_fab.open = open;
                if open {
                    self.extra_fab.highlighted = Some(0);
                }
                self.status = self.extra_fab.accessible_label();
            }
            ("FabMenu", ComponentEvent::Selected(_, index)) => {
                self.extra_fab.select_action(index);
                self.status = format!(
                    "FabMenu aksi: {}",
                    self.extra_fab
                        .actions
                        .get(index)
                        .map(|action| action.label.as_str())
                        .unwrap_or_default()
                );
            }
            ("SideSheet", ComponentEvent::Dismissed(_)) => {
                self.extra_sheet.dismiss();
                self.status = "SideSheet ditutup (tombol Buka lagi di kartunya)".into();
            }
            ("VirtualList", ComponentEvent::Selected(_, index)) => {
                self.virtual_list.select(index);
                self.status = format!(
                    "VirtualList: baris {} dari {} (hanya jendela terlihat yang digambar)",
                    index + 1,
                    self.virtual_list.items.len()
                );
            }
            (_, event) => {
                self.status = format!("{name}: {event:?}");
            }
        }
    }
}

fn subscription(_app: &App) -> Subscription<Message> {
    // Spinner dan indikator tak tentu beranimasi sendiri lewat
    // canvas motion (meminta redraw berikutnya); host tidak perlu
    // timer tick lagi. Resize jendela tetap didengarkan agar
    // perkiraan tinggi editor untuk ensure kursor mengikuti
    // tinggi sebenarnya.
    let keyboard = iced::keyboard::listen().map(Message::Key);
    let resized = iced::window::resize_events()
        .map(|(_id, size)| Message::WindowResized(size.width, size.height));
    Subscription::batch([keyboard, resized])
}

fn col<'a>(children: Vec<Element<'a, Message>>) -> Element<'a, Message> {
    column(children).spacing(8.0).width(Length::Fill).into()
}

fn row8<'a>(children: Vec<Element<'a, Message>>) -> Element<'a, Message> {
    row(children).spacing(8.0).align_y(Vertical::Center).into()
}

/// Pratinjau hidup satu komponen, komposisi kartu lama.
fn preview<'a>(name: &'static str, app: &'a App, theme: &Theme, pal: Pal) -> Element<'a, Message> {
    match name {
        "Label" => col(
            app.labels
                .iter()
                .map(|label| map("Label", label.view(theme)))
                .collect(),
        ),
        "Icon" => row8(
            app.icons
                .iter()
                .map(|icon| map("Icon", icon.view(theme)))
                .collect(),
        ),
        "Divider" => col(vec![
            txt("Di atas garis", 12.5, pal.muted),
            map("Divider", app.divider_h.view(theme)),
            row8(vec![
                txt("Kiri", 12.5, pal.muted),
                container(map("Divider", app.divider_v.view(theme)))
                    .width(1.0)
                    .height(20.0)
                    .into(),
                txt("Kanan", 12.5, pal.muted),
            ]),
        ]),
        "Avatar" => row(vec![
            map("Avatar", app.avatar_main.view(theme)),
            map(
                "Avatar",
                Avatar::initials_element("ND".to_string(), theme, 34.0, theme.syntax.function),
            ),
            map(
                "Avatar",
                Avatar::initials_element("SW".to_string(), theme, 28.0, theme.syntax.number),
            ),
            column(vec![
                txt("Ringga Mungo", 13.0, pal.fg),
                txt("● daring", 11.5, pal.accent),
            ])
            .spacing(8.0)
            .into(),
        ])
        .spacing(12.0)
        .align_y(Vertical::Center)
        .into(),
        "Chip" => row8(
            app.chips
                .iter()
                .enumerate()
                .map(|(index, chip)| {
                    if index == 0 {
                        map("Chip", chip.view_selected(theme, app.chip_selected))
                    } else {
                        map("Chip", chip.view(theme))
                    }
                })
                .collect(),
        ),
        "Button" => col(vec![
            row8(
                app.buttons[..3]
                    .iter()
                    .map(|button| map("Button", button.view(theme)))
                    .collect(),
            ),
            row8(vec![
                map("Button", app.buttons[3].view(theme)),
                map("Button", app.loading_btn.view(theme)),
            ]),
        ]),
        "IconButton" => row8(
            app.icon_buttons
                .iter()
                .map(|button| map("IconButton", button.view(theme)))
                .collect(),
        ),
        "Toggle" => row8(vec![
            map("Toggle", app.toggle.view(theme)),
            txt(
                if app.toggle.on { "Hidup" } else { "Mati" },
                12.5,
                pal.fg,
            ),
        ]),
        "Switch" => row8(vec![
            map("Switch", app.switch.view(theme)),
            txt(
                format!(
                    "Mode {} ({})",
                    if app.theme.is_dark { "gelap" } else { "terang" },
                    app.theme.name
                ),
                12.5,
                pal.fg,
            ),
        ]),
        "Checkbox" => col(vec![
            map("Checkbox", app.checkbox.view(theme)),
            map("Checkbox", app.checkbox_indeterminate.view(theme)),
        ]),
        "Tooltip" => {
            let mut children: Vec<Element<'_, Message>> = Vec::new();
            if app.tooltip_open {
                children.push(
                    column(vec![
                        container(txt(app.tooltip.text.clone(), 11.5, pal.fg))
                            .padding([5.0, 10.0])
                            .style(move |_| container::Style {
                                text_color: Some(pal.fg),
                                background: Some(Background::Color(pal.hover)),
                                border: Border {
                                    color: pal.accent,
                                    width: 1.0,
                                    radius: 6.0.into(),
                                },
                                shadow: Shadow::default(),
                                snap: false,
                            })
                            .into(),
                        container(txt("▾", 11.0, pal.accent))
                            .padding([0.0, 14.0])
                            .into(),
                    ])
                    .spacing(0.0)
                    .into(),
                );
            }
            children.push(small_btn(
                if app.tooltip_open {
                    "💾 Simpan (tutup tip)"
                } else {
                    "💾 Simpan (buka tip)"
                },
                pal,
                false,
                Message::Act("tooltip-toggle"),
            ));
            col(children)
        }
        "Tab" => row8(vec![
            match app.tab_bar.active_tab() {
                Some(tab) => map("Tab", tab.view(theme)),
                None => txt("Tidak ada tab", 12.5, pal.muted),
            },
            small_btn("Dirty", pal, false, Message::Act("tab-dirty")),
        ]),
        "TabBar" => row8(vec![
            map("TabBar", app.tab_bar.view(theme)),
            small_btn("+", pal, false, Message::Act("tab-add")),
        ]),
        "List" => col(vec![
            map("List", app.list.view(theme)),
            row8(vec![
                small_btn("↑ Sebelumnya", pal, false, Message::Act("list-prev")),
                small_btn("↓ Berikutnya", pal, false, Message::Act("list-next")),
            ]),
            txt(
                format!(
                    "Virtualisasi: {} baris, hanya jendela terlihat yang digambar",
                    app.virtual_list.items.len()
                ),
                12.0,
                pal.muted,
            ),
            container(
                scrollable(map(
                    "VirtualList",
                    app.virtual_list.view_window(theme, app.virtual_offset, 224.0),
                ))
                .height(224.0),
            )
            .height(224.0)
            .into(),
            row8(vec![
                small_btn("↑ Gulir virtual", pal, false, Message::Act("virtual-up")),
                small_btn("↓ Gulir virtual", pal, false, Message::Act("virtual-down")),
            ]),
        ]),
        "TreeView" => map("TreeView", app.tree.view(theme)),
        "Scrollbar" => row(vec![
            map("Scrollbar", app.scrollbar.view(theme)),
            column(vec![
                txt("Isi yang bisa digulir", 12.5, pal.muted),
                txt(
                    format!("Posisi {:.0}%", app.scrollbar.position * 100.0),
                    12.0,
                    pal.faint,
                ),
                row8(vec![
                    small_btn("▲", pal, false, Message::Act("scroll-up")),
                    small_btn("▼", pal, false, Message::Act("scroll-down")),
                ]),
            ])
            .spacing(8.0)
            .into(),
        ])
        .spacing(12.0)
        .into(),
        "Breadcrumb" => {
            let mut children = vec![map("Breadcrumb", app.breadcrumb.view(theme))];
            if app.breadcrumb.items.len() < 4 {
                children.push(small_btn(
                    "↺",
                    pal,
                    false,
                    Message::Act("breadcrumb-reset"),
                ));
            }
            row8(children)
        }
        "Pagination" => map("Pagination", app.pagination.view(theme)),
        "SegmentedControl" => map("SegmentedControl", app.segmented.view(theme)),
        "Dropdown" => col(vec![
            btn(
                if app.dropdown.open {
                    "Berkas ▴"
                } else {
                    "Berkas ▾"
                },
                pal,
                pal.raised,
                pal.fg,
                Message::Act("dropdown-toggle"),
            ),
            if app.dropdown.open {
                map("Dropdown", app.dropdown.view(theme))
            } else {
                space().height(0.0).into()
            },
        ]),
        "ContextMenu" => map("ContextMenu", app.context_menu.view(theme)),
        "Popover" => col(vec![
            small_btn(
                if app.popover.open {
                    "Tutup popover"
                } else {
                    "Buka popover"
                },
                pal,
                false,
                Message::Act("popover-toggle"),
            ),
            if app.popover.open {
                map("Popover", app.popover.view(theme))
            } else {
                space().height(0.0).into()
            },
        ]),
        "Modal" => col(vec![
            txt("Dialog di tengah jendela + backdrop.", 12.5, pal.muted),
            btn(
                "Buka modal",
                pal,
                pal.accent_bg,
                pal.accent,
                Message::Act("modal-open"),
            ),
        ]),
        "Notification" => {
            if app.notification_visible {
                map("Notification", app.notification.view(theme))
            } else {
                btn(
                    "Tampilkan notifikasi",
                    pal,
                    pal.raised,
                    pal.fg,
                    Message::Act("notification-restore"),
                )
            }
        }
        "Banner" => {
            if app.banner.dismissed {
                col(vec![
                    txt("Banner ditutup.", 12.5, pal.muted),
                    btn(
                        "Tampilkan lagi",
                        pal,
                        pal.raised,
                        pal.fg,
                        Message::Act("banner-restore"),
                    ),
                ])
            } else {
                map("Banner", app.banner.view(theme))
            }
        }
        "Callout" => col(vec![
            map("Callout", app.callout.view(theme)),
            small_btn("Ganti nada", pal, false, Message::Act("callout-tone")),
        ]),
        "DataTable" => map(
            "DataTable",
            app.table.view_selected(theme, app.table_selected_row),
        ),
        "TextField" => col(vec![
            map("TextField", app.text_field.view(theme)),
            row8(vec![
                small_btn(
                    if app.text_field.secret { "Teks" } else { "Sandi" },
                    pal,
                    false,
                    Message::Act("textfield-secret"),
                ),
                small_btn("×", pal, false, Message::Act("textfield-clear")),
            ]),
        ]),
        "ProgressBar" => col(vec![
            map("ProgressBar", app.progress.view(theme)),
            txt(
                format!("{:.0}% selesai", app.progress.value * 100.0),
                11.5,
                pal.muted,
            ),
            row8(vec![
                small_btn("−10%", pal, false, Message::Act("progress-minus")),
                small_btn("+10%", pal, false, Message::Act("progress-plus")),
                small_btn(
                    "Tak tentu",
                    pal,
                    app.progress.indeterminate,
                    Message::Act("progress-indeterminate"),
                ),
            ]),
        ]),
        "Spinner" => row8(vec![
            map("Spinner", app.spinner.view(theme)),
            txt(
                if app.spinner.running {
                    "Berputar…"
                } else {
                    "Dijeda"
                },
                12.5,
                pal.fg,
            ),
            small_btn(
                if app.spinner.running { "Jeda" } else { "Putar" },
                pal,
                false,
                Message::Act("spinner-toggle"),
            ),
        ]),
        "Slider" => col(vec![
            map("Slider", app.slider.view(theme)),
            row8(vec![
                small_btn("Min", pal, false, Message::Act("slider-min")),
                small_btn("−5", pal, false, Message::Act("slider-minus")),
                small_btn("+5", pal, false, Message::Act("slider-plus")),
                small_btn("Max", pal, false, Message::Act("slider-max")),
            ]),
        ]),
        "RadioGroup" => map("RadioGroup", app.radio.view(theme)),
        "Accordion" => map("Accordion", app.accordion.view(theme)),
        "Splitter" => col(vec![
            map("Splitter", app.splitter.view(theme)),
            row8(vec![
                small_btn("◀", pal, false, Message::Act("splitter-left")),
                small_btn("50%", pal, false, Message::Act("splitter-half")),
                small_btn("▶", pal, false, Message::Act("splitter-right")),
            ]),
        ]),
        "Thumbnail" => row8(vec![
            map("Thumbnail", app.thumbnail.view(theme)),
            txt("Ilustrasi Hutan", 12.5, pal.fg),
        ]),
        "MarkdownPreview" => map("MarkdownPreview", app.markdown.view(theme)),
        "Facepile" => col(vec![
            map("Facepile", app.facepile.view(theme)),
            row8(vec![
                small_btn("+ Peserta", pal, false, Message::Act("facepile-add")),
                small_btn("−", pal, false, Message::Act("facepile-pop")),
            ]),
        ]),
        "ParticipantAvatar" => map("ParticipantAvatar", app.participant.view(theme)),
        "AgentPanel" => map("AgentPanel", app.agent_panel.view(theme)),
        "KeybindingDisplay" => col(vec![
            row8(vec![
                map("KeybindingDisplay", app.keybindings[0].view(theme)),
                txt("simpan semua", 11.5, pal.muted),
            ]),
            row8(vec![
                map("KeybindingDisplay", app.keybindings[1].view(theme)),
                txt("palet perintah", 11.5, pal.muted),
            ]),
            row8(vec![
                small_btn(
                    "Win",
                    pal,
                    app.keybinding_platform == Platform::Windows,
                    Message::Act("keybinding-win"),
                ),
                small_btn(
                    "macOS",
                    pal,
                    app.keybinding_platform == Platform::MacOs,
                    Message::Act("keybinding-mac"),
                ),
                small_btn(
                    "Linux",
                    pal,
                    app.keybinding_platform == Platform::Linux,
                    Message::Act("keybinding-linux"),
                ),
            ]),
        ]),
        "DiagnosticIndicator" => {
            map("DiagnosticIndicator", app.diagnostic_indicator.view(theme))
        }
        "GitStatusIndicator" => col(
            app.git_items
                .iter()
                .map(|item| map("GitStatusIndicator", item.view(theme)))
                .collect(),
        ),
        "GitLogGraph" => map("GitLogGraph", app.git_graph.view(theme)),
        "Badge" => col(vec![
            row(
                app.badges
                    .iter()
                    .map(|badge| map("Badge", badge.view(theme)))
                    .collect::<Vec<_>>(),
            )
            .spacing(14.0)
            .align_y(Vertical::Center)
            .into(),
            txt("titik · 1 · 24 · 999+", 12.0, pal.muted),
        ]),
        "ExtendedFab" => map("ExtendedFab", app.extended_fab.view(theme)),
        "SearchView" => map("SearchView", app.search_view.view(theme)),
        "Fab" => row8(vec![
            map("Fab", app.fab.view(theme)),
            map("ExtendedFab", app.extended_fab.view(theme)),
        ]),
        "Card" => col(vec![
            map("Card", app.m3_card.view(theme)),
            row8(vec![
                small_btn("Elevated", pal, false, Message::Act("card-elevated")),
                small_btn("Filled", pal, false, Message::Act("card-filled")),
                small_btn("Outlined", pal, false, Message::Act("card-outlined")),
            ]),
        ]),
        "NavigationBar" => map("NavigationBar", app.nav_bar.view(theme)),
        "NavigationRail" => map("NavigationRail", app.nav_rail.view(theme)),
        "NavigationDrawer" => map("NavigationDrawer", app.nav_drawer.view(theme)),
        "TopAppBar" => col(vec![
            map("TopAppBar", app.top_bar.view(theme)),
            row8(vec![
                small_btn("Small", pal, false, Message::Act("topbar-small")),
                small_btn("Medium", pal, false, Message::Act("topbar-medium")),
                small_btn("Large", pal, false, Message::Act("topbar-large")),
                small_btn("Center", pal, false, Message::Act("topbar-center")),
            ]),
        ]),
        "BottomAppBar" => map("BottomAppBar", app.bottom_bar.view(theme)),
        "SearchBar" => col(vec![
            // SearchView sudah menampilkan saran terfilter; daftar
            // manual kedua membuat saran tampil dobel dan basi.
            map("SearchBar", app.search_view.view(theme)),
            small_btn(
                "Bersihkan kueri",
                pal,
                false,
                Message::Act("search-clear"),
            ),
        ]),
        "Dialog" => {
            if app.dialog.open {
                map("Dialog", app.dialog.view(theme))
            } else {
                row8(vec![
                    txt("Dialog tertutup", 12.5, pal.muted),
                    small_btn("Buka dialog", pal, false, Message::Act("dialog-open")),
                ])
            }
        }
        "BottomSheet" => col(vec![
            map("BottomSheet", app.bottom_sheet.view(theme)),
            row8(vec![
                small_btn("Setengah", pal, false, Message::Act("sheet-half")),
                small_btn("Penuh", pal, false, Message::Act("sheet-full")),
                small_btn("Tutup", pal, false, Message::Act("sheet-close")),
            ]),
        ]),
        "Snackbar" => {
            if app.snackbar.visible {
                map("Snackbar", app.snackbar.view(theme))
            } else {
                small_btn(
                    "Tampilkan lagi",
                    pal,
                    false,
                    Message::Act("snackbar-show"),
                )
            }
        }
        "DatePicker" => map("DatePicker", app.date_picker.view(theme)),
        "TimePicker" => col(vec![
            map("TimePicker", app.time_picker.view(theme)),
            row8(vec![
                small_btn("-15 mnt", pal, false, Message::Act("time-minus")),
                small_btn("+15 mnt", pal, false, Message::Act("time-plus")),
                small_btn(
                    if app.time_use_24_hour {
                        "24 jam"
                    } else {
                        "12 jam"
                    },
                    pal,
                    false,
                    Message::Act("time-format"),
                ),
            ]),
        ]),
        "Carousel" => map("Carousel", app.carousel.view(theme)),
        "ProgressIndicator" => col(vec![
            map("ProgressIndicator", app.m3_progress.view(theme)),
            row8(vec![
                small_btn("-10%", pal, false, Message::Act("progress-ind-minus")),
                small_btn("+10%", pal, false, Message::Act("progress-ind-plus")),
                small_btn(
                    match app.m3_progress.kind {
                        ProgressKind::Linear => "Linear",
                        ProgressKind::Circular => "Sirkular",
                    },
                    pal,
                    false,
                    Message::Act("progress-ind-kind"),
                ),
            ]),
        ]),
        "Select" => col(vec![
            map("Select", app.extra_select.view(theme)),
            txt(app.extra_select.accessible_label(), 11.5, pal.faint),
        ]),
        "NumberInput" => col(vec![
            map("NumberInput", app.extra_number.view(theme)),
            txt(app.extra_number.accessible_label(), 11.5, pal.faint),
        ]),
        "ColorPicker" => col(vec![
            map("ColorPicker", app.extra_color.view(theme)),
            txt(app.extra_color.accessible_label(), 11.5, pal.faint),
        ]),
        "RangeSlider" => col(vec![
            map("RangeSlider", app.extra_range.view(theme)),
            txt(app.extra_range.accessible_label(), 11.5, pal.faint),
        ]),
        "SplitButton" => col(vec![
            map("SplitButton", app.extra_split.view(theme)),
            txt(app.extra_split.accessible_label(), 11.5, pal.faint),
        ]),
        "ButtonGroup" => col(vec![
            map("ButtonGroup", app.extra_group.view(theme)),
            txt(app.extra_group.accessible_label(), 11.5, pal.faint),
        ]),
        "FabMenu" => col(vec![
            map("FabMenu", app.extra_fab.view(theme)),
            txt(app.extra_fab.accessible_label(), 11.5, pal.faint),
        ]),
        "SideSheet" => {
            if app.extra_sheet.open {
                col(vec![
                    map("SideSheet", app.extra_sheet.view(theme)),
                    txt(app.extra_sheet.accessible_label(), 11.5, pal.faint),
                ])
            } else {
                row8(vec![
                    txt("SideSheet tertutup", 12.5, pal.muted),
                    small_btn("Buka lagi", pal, false, Message::Act("sheet-open")),
                ])
            }
        }
        "Gutter" => row(vec![
            map("Gutter", app.gutter.view(theme)),
            column(vec![
                small_btn(
                    "Relatif",
                    pal,
                    app.gutter.relative_line_numbers,
                    Message::Act("gutter-relative"),
                ),
                txt("Klik baris untuk lipat", 11.0, pal.faint),
            ])
            .spacing(8.0)
            .into(),
        ])
        .spacing(12.0)
        .into(),
        "Minimap" => row(vec![
            map("Minimap", app.minimap.view(theme)),
            column(vec![
                txt("Klik baris minimap", 12.0, pal.fg),
                txt(
                    format!(
                        "Viewport brs {}–{}",
                        app.minimap.viewport_start + 1,
                        app.minimap.viewport_end()
                    ),
                    11.0,
                    pal.faint,
                ),
            ])
            .spacing(8.0)
            .into(),
        ])
        .spacing(12.0)
        .into(),
        "InlineDiagnostics" => {
            let mut children: Vec<Element<'_, Message>> = vec![text("let x = hutan.pohon;")
                .size(12.5)
                .font(Font::MONOSPACE)
                .color(pal.fg)
                .into()];
            if !app.diagnostics.is_empty() {
                children.push(map("InlineDiagnostics", app.inline_single.view(theme)));
            } else {
                children.push(txt("✓ Tidak ada diagnostik", 12.0, pal.accent));
            }
            children.push(row8(vec![
                small_btn("+ Info", pal, false, Message::Act("diag-add")),
                small_btn("Bersihkan", pal, false, Message::Act("diag-clear")),
            ]));
            col(children)
        }
        "CompletionPopup" => col(vec![
            map("CompletionPopup", app.completion.view(theme)),
            small_btn(
                "Sisipkan ke editor",
                pal,
                false,
                Message::Act("completion-insert"),
            ),
        ]),
        "HoverPopup" => {
            let mut children = vec![small_btn(
                if app.hover.is_open() {
                    "Sembunyikan hover"
                } else {
                    "Tampilkan hover"
                },
                pal,
                app.hover.is_open(),
                Message::Act("hover-toggle"),
            )];
            if app.hover.is_open() {
                children.push(map("HoverPopup", app.hover.view(theme)));
            }
            col(children)
        }
        "FindReplaceBar" => map("FindReplaceBar", app.find_replace.view(theme)),
        "EditorChrome" => col(vec![
            map(
                "EditorChrome",
                app.editor_chrome
                    .view_component(theme, app.labels[0].view(theme)),
            ),
            txt(app.editor_chrome.accessible_label(), 11.5, pal.muted),
        ]),
        "StickyScroll" => col(vec![
            map("StickyScroll", app.sticky_scroll.view(theme)),
            txt(app.sticky_scroll.accessible_label(), 11.5, pal.muted),
        ]),
        "CodeEditor" => col(vec![
            txt("Editor sungguhan ada di panel kanan →", 12.5, pal.fg),
            txt(
                "Gutter, highlight sintaksis, kursor, minimap, gulir mouse, dan Find/Replace aktif.",
                12.0,
                pal.muted,
            ),
        ]),
        _ => txt(format!("{name} belum ada pratinjaunya"), 12.5, pal.danger),
    }
}

fn code_btn<'a>(name: &'static str, pal: Pal, active: bool) -> Element<'a, Message> {
    let bg = if active { pal.accent_bg } else { pal.raised };
    let fg = if active { pal.accent } else { pal.muted };
    button(text("</>").size(9.5).font(Font::MONOSPACE).color(fg))
        .padding([2.0, 6.0])
        .style(move |_, status| {
            let hovered = matches!(status, button::Status::Hovered);
            button::Style {
                background: Some(Background::Color(if hovered { pal.hover } else { bg })),
                text_color: fg,
                border: Border {
                    color: if active { pal.accent } else { pal.border },
                    width: 1.0,
                    radius: 5.0.into(),
                },
                shadow: Shadow::default(),
                snap: false,
            }
        })
        .on_press(Message::OpenCode(name))
        .into()
}

fn card<'a>(name: &'static str, app: &'a App, theme: &Theme, pal: Pal) -> Element<'a, Message> {
    let active = app.active_code_component == Some(name);
    let mut header_items: Vec<Element<'a, Message>> = vec![container(
        text(name.to_uppercase())
            .size(10.5)
            .font(Font {
                weight: Weight::Bold,
                ..Font::DEFAULT
            })
            .color(pal.faint),
    )
    .width(Length::Fill)
    .into()];
    if code_example_for(name).is_some() {
        header_items.push(code_btn(name, pal, active));
    }
    container(
        column(vec![
            row(header_items)
                .spacing(8.0)
                .align_y(Vertical::Center)
                .into(),
            preview(name, app, theme, pal),
        ])
        .spacing(10.0)
        .width(Length::Fill),
    )
    .width(338.0)
    .padding(14.0)
    .style(move |_| container::Style {
        text_color: Some(pal.fg),
        background: Some(Background::Color(pal.panel)),
        border: Border {
            color: if active { pal.accent } else { pal.border },
            width: 1.0,
            radius: 10.0.into(),
        },
        shadow: Shadow::default(),
        snap: false,
    })
    .into()
}

fn section<'a>(
    title: &'static str,
    names: &'static [&'static str],
    app: &'a App,
    theme: &Theme,
    pal: Pal,
) -> Element<'a, Message> {
    let mut rows: Vec<Element<'_, Message>> = vec![bold(title, 16.0, pal.fg)];
    for pair in names.chunks(2) {
        let mut cells: Vec<Element<'_, Message>> = pair
            .iter()
            .map(|name| card(name, app, theme, pal))
            .collect();
        if cells.len() == 1 {
            cells.push(space().width(338.0).into());
        }
        rows.push(row(cells).spacing(12.0).into());
    }
    column(rows).spacing(12.0).into()
}

/// Tombol bergaya kustom: kotak layout tetap, visual diskala dari pivot
/// tengah (di iced diskala lewat ukuran visual di dalam kotak layout).
fn styled_btn(
    label: &'static str,
    styled: Styled<Button>,
    theme: &Theme,
    _pal: Pal,
) -> Element<'static, Message> {
    let resolved = styled.resolve(theme, ComponentState::Enabled);
    let width = resolved.width.unwrap_or(110.0);
    let height = resolved.height.unwrap_or(30.0);
    let (scale_x, scale_y) = (resolved.scale.scale_x, resolved.scale.scale_y);
    let visual_width = width * scale_x;
    let visual_height = height * scale_y;
    let font_size = resolved.font_size * scale_y;
    let shape = resolved.shape;
    let (r_tl, r_tr, r_br, r_bl) = (
        shape.top_left,
        shape.top_right,
        shape.bottom_right,
        shape.bottom_left,
    );
    let background = iced_color(resolved.background_with_alpha());
    let foreground = iced_color(resolved.foreground_with_alpha());
    let border = resolved.border.map(iced_color);
    let elevation = resolved.elevation;
    let offset_x = (width - visual_width) / 2.0;
    let offset_y = (height - visual_height) / 2.0;
    let inner = button(
        container(
            text(label)
                .size(font_size)
                .font(Font {
                    weight: Weight::Semibold,
                    ..Font::DEFAULT
                })
                .color(foreground),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Horizontal::Center)
        .align_y(Vertical::Center),
    )
    .width(visual_width)
    .height(visual_height)
    .padding(0.0)
    .style(move |_, status| {
        let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
        button::Style {
            background: Some(Background::Color(background)),
            text_color: foreground,
            border: Border {
                color: border.unwrap_or(IcedColor::TRANSPARENT),
                width: if border.is_some() { 1.5 } else { 0.0 },
                radius: Radius {
                    top_left: r_tl * scale_y,
                    top_right: r_tr * scale_y,
                    bottom_right: r_br * scale_y,
                    bottom_left: r_bl * scale_y,
                },
            },
            shadow: if elevation > 0.0 && hovered {
                Shadow {
                    color: IcedColor::from_rgba(0.0, 0.0, 0.0, 0.35),
                    offset: Vector::new(0.0, elevation),
                    blur_radius: elevation * 2.0,
                }
            } else {
                Shadow::default()
            },
            snap: false,
        }
    })
    .on_press(Message::Act("custom-click"));
    container(inner)
        .width(width)
        .height(height)
        .padding(Padding {
            top: offset_y.max(0.0),
            right: offset_x.max(0.0),
            bottom: offset_y.max(0.0),
            left: offset_x.max(0.0),
        })
        .clip(false)
        .into()
}

fn customize_cards<'a>(app: &'a App, theme: &Theme, pal: Pal) -> Element<'a, Message> {
    let ungu = Color::rgb(0x7C, 0x3A, 0xED);
    let oranye = Color::rgb(0xE8, 0x6B, 0x1E);
    let putih = Color::rgb(0xFF, 0xFF, 0xFF);
    let mut rows: Vec<Element<'_, Message>> = vec![bold("Kustomisasi & Scale", 16.0, pal.fg)];

    let card1 = container(
        column(vec![
            row(vec![
                container(
                    text("OVERRIDE PER-KOMPONEN")
                        .size(10.5)
                        .font(Font {
                            weight: Weight::Bold,
                            ..Font::DEFAULT
                        })
                        .color(pal.faint),
                )
                .width(Length::Fill)
                .into(),
                code_btn("Button", pal, app.active_code_component == Some("Button")),
            ])
            .spacing(8.0)
            .align_y(Vertical::Center)
            .into(),
            col(vec![
                txt(
                    "Komponen sama, override beda: warna, radius, padding, elevasi, alpha.",
                    12.0,
                    pal.muted,
                ),
                row(vec![
                    styled_btn(
                        "Bawaan",
                        Button::filled("Bawaan").styled().width(110.0),
                        theme,
                        pal,
                    ),
                    styled_btn(
                        "Ungu kotak",
                        Button::filled("Ungu kotak")
                            .styled()
                            .width(130.0)
                            .height(48.0)
                            .font_size(15.0)
                            .background(ungu)
                            .hover_background(oranye)
                            .foreground(putih)
                            .shape(8.0)
                            .elevation(4.0),
                        theme,
                        pal,
                    ),
                ])
                .spacing(12.0)
                .align_y(Vertical::Center)
                .into(),
                row(vec![
                    styled_btn(
                        "Outline",
                        Button::surface("Outline")
                            .styled()
                            .width(110.0)
                            .background(Color::rgba(0, 0, 0, 0))
                            .foreground(oranye)
                            .border(oranye)
                            .corners(CornerRadius::only(20.0, 4.0, 20.0, 4.0)),
                        theme,
                        pal,
                    ),
                    styled_btn(
                        "Alpha 55%",
                        Button::filled("Alpha 55%")
                            .styled()
                            .width(110.0)
                            .alpha(0.55),
                        theme,
                        pal,
                    ),
                ])
                .spacing(12.0)
                .align_y(Vertical::Center)
                .into(),
                row8(vec![
                    map("Chip", app.chip_biasa.view(theme)),
                    // Render library langsung: override diterapkan
                    // Styled::view, bukan digambar ulang showcase.
                    map("Chip", app.chip_styled.view(theme)),
                    styled_btn(
                        "Chip kustom",
                        Button::filled("Chip kustom")
                            .styled()
                            .width(140.0)
                            .height(40.0)
                            .font_size(15.0)
                            .background(ungu)
                            .foreground(putih)
                            .shape(16.0),
                        theme,
                        pal,
                    ),
                ]),
            ]),
        ])
        .spacing(10.0)
        .width(Length::Fill),
    )
    .width(338.0)
    .padding(14.0)
    .style(move |_| container::Style {
        text_color: Some(pal.fg),
        background: Some(Background::Color(pal.panel)),
        border: Border {
            color: pal.border,
            width: 1.0,
            radius: 10.0.into(),
        },
        shadow: Shadow::default(),
        snap: false,
    })
    .into();

    let scale_presets: Vec<Element<'_, Message>> = [0.75_f32, 1.0, 1.25, 1.5]
        .iter()
        .map(|value| {
            small_btn(
                format!("{value}x"),
                pal,
                (app.custom_scale - value).abs() < f32::EPSILON,
                Message::Customize(0, *value),
            )
        })
        .collect();
    let card2 = container(
        column(vec![
            row(vec![
                container(
                    text("SCALE VISUAL (MODIFIER.SCALE)")
                        .size(10.5)
                        .font(Font {
                            weight: Weight::Bold,
                            ..Font::DEFAULT
                        })
                        .color(pal.faint),
                )
                .width(Length::Fill)
                .into(),
                code_btn("Button", pal, app.active_code_component == Some("Button")),
            ])
            .spacing(8.0)
            .align_y(Vertical::Center)
            .into(),
            col(vec![
                txt(
                    "Gambar membesar dari pivot tengah; kotak layout dan tetangga tidak bergeser.",
                    12.0,
                    pal.muted,
                ),
                row(scale_presets).spacing(8.0).into(),
                row(vec![
                    styled_btn(
                        "Scale",
                        Button::filled("Scale")
                            .styled()
                            .width(110.0)
                            .scale(app.custom_scale),
                        theme,
                        pal,
                    ),
                    styled_btn(
                        "Tetangga",
                        Button::tonal("Tetangga").styled().width(110.0),
                        theme,
                        pal,
                    ),
                ])
                .spacing(12.0)
                .align_y(Vertical::Center)
                .into(),
                row8(vec![
                    styled_btn(
                        "Scale XY",
                        Button::filled("Scale XY")
                            .styled()
                            .width(110.0)
                            .scale_xy(1.4, 0.75),
                        theme,
                        pal,
                    ),
                    txt("scaleX 1.4 · scaleY 0.75", 11.5, pal.muted),
                ]),
            ]),
        ])
        .spacing(10.0)
        .width(Length::Fill),
    )
    .width(338.0)
    .padding(14.0)
    .style(move |_| container::Style {
        text_color: Some(pal.fg),
        background: Some(Background::Color(pal.panel)),
        border: Border {
            color: pal.border,
            width: 1.0,
            radius: 10.0.into(),
        },
        shadow: Shadow::default(),
        snap: false,
    })
    .into();

    let density_presets: Vec<Element<'_, Message>> = [0.85_f32, 1.0, 1.3]
        .iter()
        .map(|value| {
            small_btn(
                format!("{value}"),
                pal,
                (app.custom_density - value).abs() < f32::EPSILON,
                Message::Customize(1, *value),
            )
        })
        .collect();
    let font_presets: Vec<Element<'_, Message>> = [1.0_f32, 1.3, 1.6]
        .iter()
        .map(|value| {
            small_btn(
                format!("{value}"),
                pal,
                (app.custom_font_scale - value).abs() < f32::EPSILON,
                Message::Customize(2, *value),
            )
        })
        .collect();
    let density_theme = theme
        .clone()
        .with_density(Density::new(app.custom_density, app.custom_font_scale));
    let layout_height = 30.0 * app.custom_density;
    let font_px = 12.5 * app.custom_font_scale;
    let card3 = container(
        column(vec![
            row(vec![
                container(
                    text("DENSITY & FONT SCALE")
                        .size(10.5)
                        .font(Font {
                            weight: Weight::Bold,
                            ..Font::DEFAULT
                        })
                        .color(pal.faint),
                )
                .width(Length::Fill)
                .into(),
                code_btn("Button", pal, app.active_code_component == Some("Button")),
            ])
            .spacing(8.0)
            .align_y(Vertical::Center)
            .into(),
            col(vec![
                txt(
                    "Density mengubah ukuran layout; font scale hanya teks. Berlaku global lewat tema atau per-komponen.",
                    12.0,
                    pal.muted,
                ),
                row8(vec![
                    txt("Density", 11.5, pal.muted),
                    row(density_presets).spacing(8.0).into(),
                ]),
                row8(vec![
                    txt("Font", 11.5, pal.muted),
                    row(font_presets).spacing(8.0).into(),
                ]),
                styled_btn(
                    "Density",
                    Button::filled("Density")
                        .styled()
                        .width(110.0 * app.custom_density)
                        .height(layout_height)
                        .font_size(font_px),
                    &density_theme,
                    pal,
                ),
                txt(
                    format!("tinggi layout {layout_height:.0}px · font {font_px:.0}px"),
                    11.5,
                    pal.muted,
                ),
            ]),
        ])
        .spacing(10.0)
        .width(Length::Fill),
    )
    .width(338.0)
    .padding(14.0)
    .style(move |_| container::Style {
        text_color: Some(pal.fg),
        background: Some(Background::Color(pal.panel)),
        border: Border {
            color: pal.border,
            width: 1.0,
            radius: 10.0.into(),
        },
        shadow: Shadow::default(),
        snap: false,
    })
    .into();

    rows.push(row(vec![card1, card2]).spacing(12.0).into());
    rows.push(
        row(vec![card3, space().width(338.0).into()])
            .spacing(12.0)
            .into(),
    );
    column(rows).spacing(12.0).into()
}

fn editor_panel<'a>(app: &'a App, theme: &Theme, pal: Pal) -> Element<'a, Message> {
    let active_title = app
        .tab_bar
        .active_tab()
        .map(|tab| tab.title.clone())
        .unwrap_or_else(|| "main.rs".into());
    let dirty = app.tab_bar.active_tab().is_some_and(|tab| tab.dirty);
    let toolbar = container(
        row(vec![
            container(space())
                .width(8.0)
                .height(8.0)
                .style(move |_| container::Style {
                    text_color: None,
                    background: Some(Background::Color(if dirty {
                        pal.warning
                    } else {
                        pal.accent
                    })),
                    border: Border {
                        radius: 4.0.into(),
                        ..Border::default()
                    },
                    shadow: Shadow::default(),
                    snap: false,
                })
                .into(),
            bold(active_title, 12.5, pal.fg),
            small_btn(
                app.editor.language().name().to_owned(),
                pal,
                false,
                Message::Act("editor-language"),
            ),
            small_btn("</>", pal, false, Message::OpenCode("CodeEditor")),
            space().width(Length::Fill).into(),
            small_btn("🔍", pal, app.editor_find_open, Message::Act("editor-find")),
            small_btn("✨", pal, false, Message::Act("editor-completion")),
            small_btn(
                "Rel",
                pal,
                app.editor_relative_numbers,
                Message::Act("editor-relative"),
            ),
            small_btn(
                "Map",
                pal,
                app.editor_show_minimap,
                Message::Act("editor-minimap"),
            ),
            small_btn(
                "Wrap",
                pal,
                app.editor_soft_wrap,
                Message::Act("editor-wrap"),
            ),
            small_btn("A-", pal, false, Message::Act("font-minus")),
            small_btn("A+", pal, false, Message::Act("font-plus")),
            small_btn("↶", pal, false, Message::Act("editor-undo")),
            small_btn("↷", pal, false, Message::Act("editor-redo")),
            small_btn("💾", pal, false, Message::Act("editor-save")),
        ])
        .spacing(6.0)
        .align_y(Vertical::Center),
    )
    .padding([7.0, 8.0])
    .style(move |_| container::Style {
        text_color: Some(pal.fg),
        background: Some(Background::Color(pal.panel)),
        border: Border {
            color: pal.border,
            width: 0.0,
            radius: 0.0.into(),
        },
        shadow: Shadow::default(),
        snap: false,
    })
    .into();

    let mut editor = CodeEditor::new(&app.editor)
        .scroll_line(app.editor_scroll_line)
        .font_size(app.editor_font_size)
        .relative_numbers(app.editor_relative_numbers)
        .show_minimap(app.editor_show_minimap)
        .show_find_highlights(app.editor_find_open)
        .with_base_lines(&app.editor_base_lines)
        .completion_mode(app.editor_completion_open)
        .inlay_hints(&app.editor_inlay_hints)
        .signature_help(&app.signature_popup)
        .code_action_menu(&app.code_action_menu)
        .soft_wrap(if app.editor_soft_wrap {
            SoftWrap::EditorWidth
        } else {
            SoftWrap::None
        })
        .sticky_scroll(app.editor_soft_wrap)
        .autofocus(true);
    if app.tab_bar.active == 0 {
        editor = editor.diagnostics(&app.editor_diagnostics);
    }
    let editor_element: Element<'_, Message> = editor.view().map(Message::EditorEvent);

    let mut middle: Vec<Element<'_, Message>> = vec![toolbar];
    if app.editor_find_open {
        middle.push(
            container(map("FindReplaceBar", app.find_replace.view(theme)))
                .padding([8.0, 10.0])
                .style(move |_| container::Style {
                    text_color: Some(pal.fg),
                    background: Some(Background::Color(pal.panel)),
                    border: Border::default(),
                    shadow: Shadow::default(),
                    snap: false,
                })
                .into(),
        );
    }
    if app.editor_completion_open {
        middle.push(
            container(
                column(vec![
                    txt("Saran penyelesaian (↑↓ Enter)", 10.5, pal.faint),
                    map("CompletionPopup", app.completion.view(theme)),
                ])
                .spacing(6.0)
                .width(Length::Fill),
            )
            .width(230.0)
            .padding(6.0)
            .style(move |_| container::Style {
                text_color: Some(pal.fg),
                background: Some(Background::Color(pal.raised)),
                border: Border {
                    color: pal.accent,
                    width: 1.0,
                    radius: 8.0.into(),
                },
                shadow: Shadow::default(),
                snap: false,
            })
            .into(),
        );
    }
    middle.push(
        container(editor_element)
            .width(Length::Fill)
            .height(Length::Fill)
            .into(),
    );

    let cursor = app.editor.cursor_position();
    let (line, col) = (cursor.line + 1, cursor.column + 1);
    let errors = app
        .diagnostics
        .items()
        .iter()
        .filter(|d| d.severity == Severity::Error)
        .count();
    let warnings = app
        .diagnostics
        .items()
        .iter()
        .filter(|d| d.severity == Severity::Warning)
        .count();
    let status_bar = container(
        row(vec![
            txt(format!("Ln {line}, Col {col}"), 11.5, pal.muted),
            small_btn(
                format!("✕ {errors} ⚠ {warnings}"),
                pal,
                false,
                Message::Act("diag-next"),
            ),
            space().width(Length::Fill).into(),
            txt(
                format!(
                    "{:.0}px · Spaces: 4 · {} · UTF-8",
                    app.editor_font_size, app.theme.name
                ),
                11.0,
                pal.muted,
            ),
        ])
        .spacing(8.0)
        .align_y(Vertical::Center),
    )
    .padding([6.0, 12.0])
    .style(move |_| container::Style {
        text_color: Some(pal.fg),
        background: Some(Background::Color(pal.panel)),
        border: Border::default(),
        shadow: Shadow::default(),
        snap: false,
    })
    .into();
    middle.push(status_bar);

    container(
        column(middle)
            .spacing(0.0)
            .width(Length::Fill)
            .height(Length::Fill),
    )
    .width(editor_panel_width(app.editor_window_width))
    .height(Length::Fill)
    .style(move |_| container::Style {
        text_color: Some(pal.fg),
        background: Some(Background::Color(pal.bg)),
        border: Border {
            color: pal.border,
            width: 1.0,
            radius: 0.0.into(),
        },
        shadow: Shadow::default(),
        snap: false,
    })
    .into()
}

fn view(app: &App) -> Element<'_, Message> {
    let theme = app.effective_theme();
    let pal = Pal::from_theme(&theme);
    let dark = app.theme.is_dark;

    let status_max_width = header_status_max_width(app.editor_window_width);
    let status_max_chars = ((status_max_width / 6.8) as usize).clamp(20, 68);
    let status_text = truncate_status(&app.status, status_max_chars);

    let header = container(
        row(vec![
            txt("🌿", 17.0, pal.accent),
            bold("Nyawit Editor Components", 15.0, pal.fg),
            pill("iced native".to_string(), pal.accent, pal.accent_bg),
            space().width(Length::Fill).into(),
            container(
                text(status_text)
                    .size(12.0)
                    .color(pal.muted)
                    .wrapping(iced::widget::text::Wrapping::None),
            )
            .max_width(status_max_width)
            .clip(true)
            .into(),
            btn(
                if dark {
                    "☀ Hutan Siang"
                } else {
                    "🌙 Hutan Malam"
                },
                pal,
                pal.raised,
                pal.fg,
                Message::ToggleTheme,
            ),
        ])
        .spacing(10.0)
        .align_y(Vertical::Center),
    )
    .padding([10.0, 16.0])
    .style(move |_| container::Style {
        text_color: Some(pal.fg),
        background: Some(Background::Color(pal.panel)),
        border: Border::default(),
        shadow: Shadow::default(),
        snap: false,
    })
    .into();

    let mut sections: Vec<Element<'_, Message>> = vec![
        bold("Katalog 76 Komponen", 22.0, pal.fg),
        txt(
            "Bentuk iced sungguhan, tema Hutan — klik komponen untuk coba, klik </> untuk lihat contoh kode Rust.",
            13.0,
            pal.muted,
        ),
    ];
    for (title, names) in GROUPS {
        if *title == "Editor" {
            sections.push(customize_cards(app, &theme, pal));
        }
        sections.push(section(title, names, app, &theme, pal));
    }
    let catalog = container(
        scrollable(container(column(sections).spacing(26.0)).padding(18.0))
            .direction(scrollable::Direction::Both {
                vertical: scrollable::Scrollbar::default(),
                horizontal: scrollable::Scrollbar::default(),
            })
            .width(Length::Fill)
            .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .style(move |_| container::Style {
        text_color: Some(pal.fg),
        background: Some(Background::Color(pal.bg)),
        border: Border::default(),
        shadow: Shadow::default(),
        snap: false,
    })
    .into();

    let body = row(vec![catalog, editor_panel(app, &theme, pal)])
        .spacing(0.0)
        .height(Length::Fill)
        .into();

    let base: Element<'_, Message> =
        container(column(vec![header, body]).spacing(0.0).height(Length::Fill))
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_| container::Style {
                text_color: Some(pal.fg),
                background: Some(Background::Color(pal.bg)),
                border: Border::default(),
                shadow: Shadow::default(),
                snap: false,
            })
            .into();

    if app.modal_open {
        let backdrop = button(space().width(Length::Fill).height(Length::Fill))
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(0.0)
            .style(|_, _| button::Style {
                background: Some(Background::Color(IcedColor::from_rgba(0.0, 0.0, 0.0, 0.5))),
                text_color: IcedColor::TRANSPARENT,
                border: Border::default(),
                shadow: Shadow::default(),
                snap: false,
            })
            .on_press(Message::Act("modal-dismiss"));
        // Klik badan modal ditangkap di sini agar tidak tembus ke
        // backdrop dan menutup modal.
        let modal = container(
            mouse_area(map("Modal", app.modal.view(&theme))).on_press(Message::Act("modal-keep")),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Horizontal::Center)
        .align_y(Vertical::Center);
        stack![base, backdrop, modal].into()
    } else {
        base
    }
}

fn print_help() {
    println!("Nyawit Showcase — katalog 76 komponen iced + editor");
    println!();
    println!("Pemakaian:");
    println!("  nyawit-showcase                 buka jendela showcase");
    println!("  nyawit-showcase --list          daftar komponen katalog");
    println!("  nyawit-showcase --contoh <Nama> cetak contoh kode komponen");
    println!("  nyawit-showcase --help          bantuan ini");
    println!();
    println!("Lingkungan:");
    println!("  NYAWIT_SHOWCASE_PAGE=<Nama>     buka contoh kode komponen itu");
    println!("  NYAWIT_SHOWCASE_THEME=siang     mulai dengan tema Hutan Siang");
}

fn main() -> std::process::ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        print_help();
        return std::process::ExitCode::SUCCESS;
    }
    if args.iter().any(|a| a == "--list") {
        for (title, names) in list_sections() {
            println!("{title}");
            for name in names {
                if code_example_for(name).is_some() {
                    println!("  {name}");
                } else {
                    println!("  {name} (belum ada contoh)");
                }
            }
        }
        return std::process::ExitCode::SUCCESS;
    }
    if let Some(pos) = args.iter().position(|a| a == "--contoh" || a == "--kode") {
        return match resolve_example_cli(args.get(pos + 1).map(String::as_str)) {
            Ok(code) => {
                println!("{code}");
                std::process::ExitCode::SUCCESS
            }
            Err(err) => {
                eprintln!("{err}");
                std::process::ExitCode::FAILURE
            }
        };
    }

    // Daftarkan font terbundel tema (Inter + JetBrains Mono) dan
    // jadikan Inter font bawaan; pilihan font sama untuk tema
    // malam/siang, jadi satu tema acuan cukup.
    let font_theme = Theme::hutan_malam();
    let mut app = iced::application(App::new, App::update, view);
    for bytes in nyawit_components::fonts::registration_bytes(&font_theme) {
        app = app.font(bytes);
    }
    match app
        .default_font(nyawit_components::fonts::ui_font(&font_theme))
        .title("Nyawit Showcase — 76 Komponen iced")
        .window(window::Settings {
            size: WindowSize::new(1320.0, 860.0),
            min_size: Some(WindowSize::new(900.0, 560.0)),
            position: window::Position::Centered,
            ..window::Settings::default()
        })
        .theme(|app: &App| {
            if app.theme.is_dark {
                iced::Theme::Dark
            } else {
                iced::Theme::Light
            }
        })
        .subscription(subscription)
        .run()
    {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("gagal menjalankan showcase: {err}");
            std::process::ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_component_code_missing_sets_informative_status() {
        let mut app = App::new();
        let prev = app.active_code_component;
        app.open_component_code("EditorChrome");
        assert_eq!(app.active_code_component, prev);
        assert!(app.status.contains("EditorChrome"));
        assert!(app.status.contains("belum tersedia"));
    }

    #[test]
    fn open_component_code_known_opens_contoh_tab() {
        let mut app = App::new();
        app.keyboard_target = KeyboardTarget::ExtraControls;
        app.open_component_code("Button");
        assert_eq!(app.active_code_component, Some("Button"));
        assert_eq!(
            app.tab_bar.active_tab().map(|tab| tab.title.as_str()),
            Some("contoh.rs")
        );
        assert_eq!(app.keyboard_target, KeyboardTarget::Editor);
    }

    #[test]
    fn list_sections_cover_all_component_examples() {
        let listed: Vec<&'static str> = list_sections()
            .into_iter()
            .flat_map(|(_, names)| names)
            .collect();
        assert!(listed.contains(&"ExtendedFab"));
        assert!(listed.contains(&"SearchView"));
        for (name, _) in COMPONENT_EXAMPLES {
            assert!(
                listed.contains(name),
                "COMPONENT_EXAMPLES memuat {name} yang belum ada di --list"
            );
        }
    }

    #[test]
    fn new_app_syncs_extra_focus_visuals() {
        let mut app = App::new();
        assert!(app.extra_select.focused);
        assert!(!app.extra_number.focused);
        assert!(!app.extra_color.focused);
        assert!(!app.extra_range.focused);
        assert!(!app.extra_split.focused);
        assert!(!app.extra_group.focused);
        assert!(!app.extra_fab.focused);
        assert!(!app.extra_sheet.focused);
        assert_eq!(app.keyboard_target, KeyboardTarget::Editor);

        app.extra_focus.focus("RangeSlider");
        app.sync_extra_focus();
        assert!(!app.extra_select.focused);
        assert!(app.extra_range.focused);
        assert!(app.status.contains("RangeSlider"));
    }

    #[test]
    fn keyboard_guard_blocks_extra_when_input_or_modal_active() {
        assert!(can_forward_key_to_extra(
            KeyboardTarget::ExtraControls,
            false,
            false,
            false,
            false,
            false
        ));
        assert!(!can_forward_key_to_extra(
            KeyboardTarget::Editor,
            false,
            false,
            false,
            false,
            false
        ));
        assert!(!can_forward_key_to_extra(
            KeyboardTarget::TextInput,
            false,
            false,
            false,
            false,
            false
        ));
        assert!(!can_forward_key_to_extra(
            KeyboardTarget::ExtraControls,
            true,
            false,
            false,
            false,
            false
        ));
        assert!(!can_forward_key_to_extra(
            KeyboardTarget::ExtraControls,
            false,
            true,
            false,
            false,
            false
        ));
        assert!(!can_forward_key_to_extra(
            KeyboardTarget::ExtraControls,
            false,
            false,
            true,
            false,
            false
        ));
        assert!(!can_forward_key_to_extra(
            KeyboardTarget::ExtraControls,
            false,
            false,
            false,
            true,
            false
        ));
        assert!(!can_forward_key_to_extra(
            KeyboardTarget::ExtraControls,
            false,
            false,
            false,
            false,
            true
        ));
    }

    #[test]
    fn cli_example_lookup_reports_errors_for_missing_or_unknown() {
        assert!(resolve_example_cli(None).is_err());
        assert!(resolve_example_cli(Some("TidakAda")).is_err());
        assert!(resolve_example_cli(Some("EditorChrome")).is_err());
        assert!(resolve_example_cli(Some("Button")).is_ok());
    }

    #[test]
    fn responsive_layout_and_status_truncation() {
        let min_editor = editor_panel_width(900.0);
        assert!(min_editor <= 360.0);
        assert!(900.0 - min_editor >= 540.0);
        assert_eq!(editor_panel_width(1320.0), 520.0);
        assert_eq!(editor_panel_width(1920.0), 520.0);
        assert_eq!(truncate_status("Siap", 20), "Siap");
        assert_eq!(
            truncate_status("Menu code action demo — ↑/↓ pilih, Enter jalankan", 16),
            "Menu code actio…"
        );
    }
}
