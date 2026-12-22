//! Render GPUI native: katalog 68 komponen + panel editor kode.
//!
//! Semua bentuk digambar sebagai element GPUI sungguhan (`div` berlapis
//! dengan warna tema Hutan), bukan mockup: setiap komponen terhubung ke
//! model di `nyawit-components` dan interaktif penuh (klik, geser,
//! gulir, ketik, cari/ganti di editor, kirim prompt agen, dsb.).

use std::cell::Cell;
use std::collections::BTreeSet;
use std::rc::Rc;
use std::time::Duration;

use gpui::{
    canvas, div, font, prelude::*, px, rgba, size, AnyElement, App, Bounds, ClipboardItem, Context,
    FocusHandle, FontWeight, Hsla, KeyDownEvent, MouseButton, MouseDownEvent, MouseMoveEvent,
    Pixels, Point, Render, ScrollDelta, ScrollEvent, SharedString, TextRun, TitlebarOptions,
    Window, WindowBounds, WindowOptions,
};
use nyawit_components::collab::{
    AgentMessage, AgentPanel, AgentRole, AgentThread, DiagnosticCounts, DiagnosticIndicator,
    DiagnosticSeverity, Facepile, GitFileStatus, GitStatusIndicator, GitStatusSummary,
    KeybindingDisplay, ParticipantAvatar, Platform, PresenceStatus,
};
use nyawit_components::editor_advanced::{
    CompletionItem, CompletionKind, CompletionPopup, Diagnostic, FindReplaceBar, FoldMarker,
    GitMarker, Gutter, HoverPopup, InlineDiagnostics, Minimap, Severity,
};
use nyawit_components::general::{
    Accordion, AccordionItem, Breadcrumb, MarkdownBlock, MarkdownPreview, MarkdownSpan, Pagination,
    PaginationItem, ProgressBar, RadioGroup, SegmentedControl, Slider, Spinner, Splitter,
    Thumbnail,
};
use nyawit_components::git_graph::{git_lane_color, GitGraphCommit, GitLogGraph};
use nyawit_components::material3::{
    Badge, BottomAppBar, BottomSheet, Card, CardVariant, Carousel, CarouselItem, DatePicker,
    Dialog, ExtendedFab, Fab, NavigationBar, NavigationDrawer, NavigationItem, NavigationRail,
    ProgressIndicator, ProgressKind, SearchView, Snackbar, SnackbarHost, TimePicker, TopAppBar,
    TopAppBarVariant,
};
use nyawit_components::style::{
    ComponentState, Density, ResolvedStyle, StyleExt, Styled as StyledComponent,
};
use nyawit_components::{
    Avatar, Banner, Button, ButtonState, Callout, Checkbox, Chip, ContextMenu, DataTable, Dropdown,
    IconButton, Label, List, ListItem, MenuItem, Modal, Notification, Popover, Scrollbar, Tab,
    TabBar, TextField, Toggle, Tone, Tooltip, TreeNode,
};
use nyawit_editor_theme::{Color, Theme};

use crate::{Action, EditorElementModel, FindQuery, GpuiEditorAdapter, Language};

/// Mengubah warna tema Nyawit menjadi warna GPUI.
pub fn theme_color(color: Color) -> Hsla {
    rgba(
        (u32::from(color.r) << 24)
            | (u32::from(color.g) << 16)
            | (u32::from(color.b) << 8)
            | u32::from(color.a),
    )
    .into()
}

fn blend(a: Color, b: Color, t: f32) -> Color {
    let mix = |x: u8, y: u8| (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round() as u8;
    Color::rgba(mix(a.r, b.r), mix(a.g, b.g), mix(a.b, b.b), a.a)
}

/// Palet permukaan turunan tema Hutan untuk element GPUI.
#[derive(Clone, Copy)]
struct Pal {
    bg: Hsla,
    panel: Hsla,
    raised: Hsla,
    hover: Hsla,
    border: Hsla,
    fg: Hsla,
    muted: Hsla,
    faint: Hsla,
    accent: Hsla,
    accent_bg: Hsla,
    on_accent: Hsla,
    danger: Hsla,
    warning: Hsla,
    info: Hsla,
    selection: Hsla,
    cursor: Hsla,
    gutter_bg: Hsla,
    current_line: Hsla,
    line_number: Hsla,
    line_number_active: Hsla,
}

impl Pal {
    fn from_theme(theme: &Theme) -> Self {
        Self {
            bg: theme_color(theme.background),
            panel: theme_color(theme.current_line),
            raised: theme_color(blend(theme.current_line, theme.foreground, 0.07)),
            hover: theme_color(blend(theme.current_line, theme.foreground, 0.14)),
            border: theme_color(theme.border),
            fg: theme_color(theme.foreground),
            muted: theme_color(theme.syntax.comment),
            faint: theme_color(theme.line_number),
            accent: theme_color(theme.accent),
            accent_bg: theme_color(blend(theme.background, theme.accent, 0.28)),
            on_accent: theme_color(if theme.is_dark {
                theme.background
            } else {
                Color::rgb(0xFF, 0xFF, 0xFF)
            }),
            danger: theme_color(theme.syntax.error),
            warning: theme_color(theme.syntax.number),
            info: theme_color(theme.syntax.function),
            selection: theme_color(theme.selection),
            cursor: theme_color(theme.cursor),
            gutter_bg: theme_color(theme.gutter_background),
            current_line: theme_color(theme.current_line),
            line_number: theme_color(theme.line_number),
            line_number_active: theme_color(theme.line_number_active),
        }
    }

    fn tone(&self, tone: Tone, theme: &Theme) -> Hsla {
        theme_color(tone.color(theme))
    }
}

const UI_FONT: &str = "Inter";
const MONO_FONT: &str = "JetBrains Mono";
const CARD_WIDTH: f32 = 338.0;
const CARD_INNER_WIDTH: f32 = 308.0;

fn label(text: impl Into<SharedString>, size_px: f32, color: Hsla) -> AnyElement {
    div()
        .text_size(px(size_px))
        .text_color(color)
        .font_family(UI_FONT)
        .child(text.into())
        .into_any_element()
}

fn bold_label(text: impl Into<SharedString>, size_px: f32, color: Hsla) -> AnyElement {
    div()
        .text_size(px(size_px))
        .text_color(color)
        .font_family(UI_FONT)
        .font_weight(FontWeight::SEMIBOLD)
        .child(text.into())
        .into_any_element()
}

fn card(
    pal: Pal,
    title: &str,
    selected: bool,
    code_btn: AnyElement,
    body: AnyElement,
) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .w(px(CARD_WIDTH))
        .p(px(14.0))
        .rounded(px(10.0))
        .bg(pal.panel)
        .border_1()
        .border_color(if selected { pal.accent } else { pal.border })
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_size(px(10.5))
                        .text_color(pal.faint)
                        .font_family(UI_FONT)
                        .font_weight(FontWeight::BOLD)
                        .child(title.to_uppercase()),
                )
                .child(code_btn),
        )
        .child(body)
        .into_any_element()
}

fn section(pal: Pal, title: &str, cards: Vec<AnyElement>) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(bold_label(title.to_owned(), 16.0, pal.fg))
        .child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .gap(px(12.0))
                .children(cards),
        )
        .into_any_element()
}

fn row(children: Vec<AnyElement>) -> AnyElement {
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .flex_wrap()
        .children(children)
        .into_any_element()
}

fn col(children: Vec<AnyElement>) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .children(children)
        .into_any_element()
}

fn avatar(pal: Pal, initials: &str, color: Hsla, diameter: f32) -> AnyElement {
    div()
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .w(px(diameter))
        .h(px(diameter))
        .rounded(px(diameter / 2.0))
        .bg(color)
        .text_size(px(diameter * 0.38))
        .text_color(pal.bg)
        .font_family(UI_FONT)
        .font_weight(FontWeight::BOLD)
        .child(initials.to_owned())
        .into_any_element()
}

fn dot(color: Hsla, diameter: f32) -> AnyElement {
    div()
        .flex_none()
        .w(px(diameter))
        .h(px(diameter))
        .rounded(px(diameter / 2.0))
        .bg(color)
        .into_any_element()
}

fn kbd(pal: Pal, text: &str) -> AnyElement {
    div()
        .px(px(6.0))
        .py(px(2.0))
        .rounded(px(5.0))
        .bg(pal.raised)
        .border_1()
        .border_color(pal.border)
        .text_size(px(11.0))
        .text_color(pal.fg)
        .font_family(MONO_FONT)
        .child(text.to_owned())
        .into_any_element()
}

fn pill(text: String, fg: Hsla, bg: Hsla) -> AnyElement {
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(5.0))
        .px(px(8.0))
        .py(px(2.0))
        .rounded(px(999.0))
        .bg(bg)
        .text_size(px(11.0))
        .text_color(fg)
        .font_family(UI_FONT)
        .font_weight(FontWeight::SEMIBOLD)
        .child(text)
        .into_any_element()
}

fn render_markdown_spans(pal: Pal, spans: &[MarkdownSpan], base_size: f32) -> AnyElement {
    div()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(px(2.0))
        .children(spans.iter().map(|span| {
            if span.code {
                div()
                    .px(px(5.0))
                    .py(px(1.0))
                    .rounded(px(4.0))
                    .bg(pal.bg)
                    .border_1()
                    .border_color(pal.border)
                    .text_size(px(base_size - 1.0))
                    .text_color(pal.accent)
                    .font_family(MONO_FONT)
                    .child(span.text.clone())
                    .into_any_element()
            } else {
                let mut el = div()
                    .text_size(px(base_size))
                    .text_color(if span.is_link() {
                        pal.info
                    } else if span.bold {
                        pal.fg
                    } else {
                        pal.muted
                    })
                    .font_family(UI_FONT);
                if span.bold {
                    el = el.font_weight(FontWeight::SEMIBOLD);
                }
                if span.italic {
                    el = el.italic();
                }
                el.child(span.text.clone()).into_any_element()
            }
        }))
        .into_any_element()
}

fn render_markdown_block(pal: Pal, block: &MarkdownBlock) -> AnyElement {
    match block {
        MarkdownBlock::Heading { level, spans } => {
            let size = match level {
                1 => 16.0,
                2 => 14.0,
                _ => 13.0,
            };
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .children(spans.iter().map(|span| {
                    div()
                        .text_size(px(size))
                        .text_color(pal.fg)
                        .font_family(UI_FONT)
                        .font_weight(FontWeight::BOLD)
                        .child(span.text.clone())
                        .into_any_element()
                }))
                .into_any_element()
        }
        MarkdownBlock::Paragraph { spans } => render_markdown_spans(pal, spans, 12.5),
        MarkdownBlock::CodeBlock { code, .. } => div()
            .px(px(10.0))
            .py(px(7.0))
            .rounded(px(6.0))
            .bg(pal.bg)
            .border_1()
            .border_color(pal.border)
            .text_size(px(11.5))
            .text_color(pal.accent)
            .font_family(MONO_FONT)
            .child(code.clone())
            .into_any_element(),
        MarkdownBlock::Quote { spans } => div()
            .pl(px(8.0))
            .border_l_2()
            .border_color(pal.accent)
            .child(render_markdown_spans(pal, spans, 12.0))
            .into_any_element(),
        MarkdownBlock::List { ordered, items } => col(items
            .iter()
            .enumerate()
            .map(|(index, item)| {
                let bullet = if *ordered {
                    format!("{}.", index + 1)
                } else {
                    "•".to_owned()
                };
                div()
                    .flex()
                    .flex_row()
                    .gap(px(6.0))
                    .child(label(bullet, 12.0, pal.accent))
                    .child(render_markdown_spans(pal, item, 12.0))
                    .into_any_element()
            })
            .collect()),
        MarkdownBlock::ThematicBreak => div().h(px(1.0)).w_full().bg(pal.border).into_any_element(),
    }
}

/// Sasaran ketikan keyboard saat ini.
#[derive(Clone, Copy, PartialEq, Eq)]
enum FocusTarget {
    None,
    Editor,
    TextField,
    AgentPrompt,
    FindQuery,
    FindReplace,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum EditorDragMode {
    Char,
    Word {
        anchor_start: usize,
        anchor_end: usize,
    },
    Line {
        anchor_start: usize,
        anchor_end: usize,
    },
}

#[derive(Clone)]
struct TabDocument {
    text: String,
    language: Language,
}

const SAMPLE_MAIN: &str = "// Nyawit Editor — ketik di sini!\nuse std::collections::HashMap;\n\n#[derive(Debug)]\nstruct Hutan {\n    nama: String,\n    pohon: u32,\n    sehat: bool,\n}\n\nimpl Hutan {\n    fn tanam(&mut self, jumlah: u32) {\n        self.pohon += jumlah;\n        println!(\"{}: {} pohon\", self.nama, self.pohon);\n    }\n}\n\nfn main() {\n    let mut hutan = Hutan {\n        nama: \"Rimba Nyawit\".to_string(),\n        pohon: 1_250,\n        sehat: true,\n    };\n    hutan.tanam(75);\n    let status = if hutan.sehat { \"hijau\" } else { \"kritis\" };\n    println!(\"status hutan: {status}\");\n}\n";

const SAMPLE_THEME: &str = "use nyawit_editor_theme::{Color, Theme};\n\npub fn pilih_tema(gelap: bool) -> Theme {\n    if gelap {\n        Theme::hutan_malam()\n    } else {\n        Theme::hutan_siang()\n    }\n}\n\npub fn aksen(theme: &Theme) -> Color {\n    theme.accent\n}\n";

const SAMPLE_README: &str = "# nyawit-editor-components\n\nKatalog **68 komponen** UI dan editor kode clean-room.\n\n- Tema Hutan Malam (gelap) & Hutan Siang (terang)\n- Registry bahasa: Rust, Kotlin, TypeScript, Python, YAML, TOML, JSON\n- Multi-kursor, find/replace regex, folding, LSP dasar\n\n```rust\nfn main() {\n    println!(\"hutan tetap berdiri\");\n}\n```\n\n```python\ndef tanam(n: int) -> str:\n    return f\"{n} pohon\"\n```\n";

const SAMPLE_KOTLIN: &str = "// Kotlin — bahasa adalah data terdaftar\ndata class Pohon(val nama: String, val umur: Int = 3)\n\nfun tanam(pohon: Pohon): String {\n    return \"Menanam ${pohon.nama} umur ${pohon.umur}\"\n}\n\nfun main() {\n    val hutan = listOf(Pohon(\"rimba\"), Pohon(\"sawit\", 5))\n    hutan.forEach { println(tanam(it)) }\n}\n";

const SAMPLE_TYPESCRIPT: &str = "// TypeScript — registry yang sama\ninterface Pohon {\n  nama: string;\n  umur: number;\n}\n\nconst tanam = (pohon: Pohon): string =>\n  `Menanam ${pohon.nama} umur ${pohon.umur}`;\n\nconst hutan: Pohon[] = [{ nama: \"rimba\", umur: 3 }];\nconsole.log(hutan.map(tanam));\n";

const SAMPLE_PYTHON: &str = "# Python — folding indentasi\nfrom dataclasses import dataclass\n\n\n@dataclass\nclass Pohon:\n    nama: str\n    umur: int = 3\n\n    def tanam(self) -> str:\n        return f\"Menanam {self.nama} umur {self.umur}\"\n\n\nif __name__ == \"__main__\":\n    print(Pohon(\"rimba\").tanam())\n";

const SAMPLE_TOML: &str = "# TOML — kunci dan tabel\n[paket]\nnama = \"nyawit-editor\"\nversi = \"0.2.0\"\n\n[dependensi]\nregex = \"1\"\nserde_json = \"1\"\n\n[fitur]\ntree-sitter-all = true\n";

/// View showcase: katalog 68 komponen (kiri, bisa digulir) + editor
/// kode sungguhan (kanan) dalam satu jendela GPUI.
pub struct ShowcaseView {
    focus_handle: FocusHandle,
    theme: Theme,
    target: FocusTarget,
    status: String,
    clicks: u32,
    loading_btn: Button,
    chips: Vec<Chip>,
    chip_selected: bool,
    toggle: Toggle,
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
    notification: Notification,
    notification_visible: bool,
    banner: Banner,
    callout: Callout,
    table: DataTable,
    table_selected_row: Option<usize>,
    text_field: TextField,
    progress: ProgressBar,
    spinner: Spinner,
    spinner_task_running: bool,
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
    gutter: Gutter,
    minimap_model: Minimap,
    diagnostics: InlineDiagnostics,
    completion: CompletionPopup,
    hover: HoverPopup,
    find_replace: FindReplaceBar,
    editor: GpuiEditorAdapter,
    editor_font_size: f32,
    editor_relative_numbers: bool,
    editor_find_open: bool,
    editor_completion_open: bool,
    editor_base_lines: Vec<String>,
    editor_dragging: bool,
    editor_drag_mode: EditorDragMode,
    editor_code_bounds: Rc<Cell<Bounds<Pixels>>>,
    editor_visible_line_numbers: Vec<usize>,
    active_code_component: Option<String>,
    m3_nav_bar: NavigationBar,
    m3_nav_rail: NavigationRail,
    m3_drawer: NavigationDrawer,
    m3_top_bar: TopAppBar,
    m3_search: SearchView,
    m3_dialog: Dialog,
    m3_sheet: BottomSheet,
    m3_snackbars: SnackbarHost,
    m3_date: DatePicker,
    m3_time: TimePicker,
    m3_carousel: Carousel,
    m3_extended_fab: ExtendedFab,
    m3_card: Card,
    m3_progress: ProgressIndicator,
    custom_scale: f32,
    custom_density: f32,
    custom_font_scale: f32,
}

impl ShowcaseView {
    /// Membuat showcase dengan tema Hutan Malam dan state awal katalog.
    pub fn new(cx: &mut Context<Self>) -> Self {
        let mut editor = GpuiEditorAdapter::with_text(SAMPLE_MAIN, Language::Rust);
        editor.set_visible_line_count(30);

        let mut accordion = Accordion::new(vec![
            AccordionItem::new("Apa itu Nyawit?", "Library komponen clean-room Nyawit Dev."),
            AccordionItem::new("Lisensi?", "GPL-3.0-or-later, pilihan pemilik."),
            AccordionItem::new("Render?", "GPUI native, tema Hutan."),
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
        let mut gpui_dir = TreeNode::new("nyawit-editor-gpui");
        gpui_dir.expanded = true;
        gpui_dir.children.push(TreeNode::new("lib.rs"));
        gpui_dir.children.push(TreeNode::new("view.rs"));
        tree.children.push(comp_dir);
        tree.children.push(gpui_dir);
        tree.children.push(TreeNode::new("README.md"));

        let mut list = List {
            items: vec![
                ListItem {
                    detail: Some("rope · undo/redo".into()),
                    ..ListItem::new("nyawit-editor-core")
                },
                ListItem {
                    detail: Some("68 komponen".into()),
                    selected: true,
                    ..ListItem::new("nyawit-components")
                },
                ListItem {
                    detail: Some("render native".into()),
                    ..ListItem::new("nyawit-editor-gpui")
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
        popover.title = Some("nyawit-editor-gpui".into());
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

        let mut chips = vec![
            Chip {
                removable: true,
                tone: Tone::Accent,
                ..Chip::new("Rust")
            },
            Chip {
                tone: Tone::Neutral,
                ..Chip::new("GPUI")
            },
            Chip {
                tone: Tone::Warning,
                ..Chip::new("GPL-3.0")
            },
        ];
        chips[0].tone = Tone::Accent;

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
            "✓ 68 komponen lulus & siap dipakai.",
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

        let mut gutter = Gutter::new(5);
        gutter.set_current_line(Some(2));
        gutter.set_fold(1, Some(FoldMarker::Expanded));
        gutter.set_fold(3, Some(FoldMarker::Collapsed));
        gutter.raise_diagnostic(2, Severity::Error);
        gutter.set_git(3, Some(GitMarker::Added));

        let mut minimap_model = Minimap::new(120, 10);
        minimap_model.set_viewport(24, 30);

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

        let mut view = Self {
            focus_handle: cx.focus_handle(),
            theme: Theme::hutan_malam(),
            target: FocusTarget::Editor,
            status: "Klik komponen, atau langsung ketik di editor →".to_owned(),
            clicks: 0,
            loading_btn: Button::new("Muat ulang"),
            chips,
            chip_selected: true,
            toggle: Toggle {
                on: true,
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
                    Tab {
                        title: "tema.rs".into(),
                        dirty: false,
                        closable: true,
                    },
                    Tab {
                        title: "README.md".into(),
                        dirty: false,
                        closable: true,
                    },
                    Tab {
                        title: "main.kt".into(),
                        dirty: false,
                        closable: true,
                    },
                    Tab {
                        title: "app.ts".into(),
                        dirty: false,
                        closable: true,
                    },
                    Tab {
                        title: "hutan.py".into(),
                        dirty: false,
                        closable: true,
                    },
                    Tab {
                        title: "data.toml".into(),
                        dirty: false,
                        closable: true,
                    },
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
            breadcrumb: Breadcrumb::from_labels(["nyawit-dev", "nyawit-editor", "crates", "gpui"]),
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
            notification: Notification::new("Build berhasil", "68 komponen ter-render GPUI."),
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
            progress: ProgressBar::new(0.65),
            spinner: Spinner::new(),
            spinner_task_running: false,
            slider: Slider::new(65.0, 0.0, 100.0).with_step(5.0),
            radio: RadioGroup::from_labels(["Hutan", "Sungai", "Gunung"]),
            segmented: SegmentedControl::from_labels(["Hari", "Minggu", "Bulan"]),
            pagination: Pagination::new(12),
            accordion,
            splitter: Splitter::new(0.42),
            thumbnail: Thumbnail::from_image(
                nyawit_components::general::Image::with_dimensions(
                    "hutan.png",
                    "Ilustrasi Hutan",
                    240,
                    160,
                ),
            ),
            markdown: MarkdownPreview::new(
                "# Nyawit Editor\n\nKomponen **clean-room** *tema Hutan*.\n\n```rust\ncargo run -p nyawit-showcase\n```",
            ),
            facepile,
            participant,
            agent_panel,
            keybinding_platform: Platform::current(),
            git_items,
            gutter,
            minimap_model,
            diagnostics,
            completion,
            hover,
            find_replace,
            editor,
            editor_font_size: 13.0,
            editor_relative_numbers: false,
            editor_find_open: false,
            editor_completion_open: false,
            editor_base_lines: SAMPLE_MAIN.lines().map(str::to_owned).collect(),
            editor_dragging: false,
            editor_drag_mode: EditorDragMode::Char,
            editor_code_bounds: Rc::new(Cell::new(Bounds::default())),
            editor_visible_line_numbers: Vec::new(),
            active_code_component: None,
            m3_nav_bar: NavigationBar::new(vec![
                NavigationItem::new("⌂", "Beranda"),
                NavigationItem::new("✉", "Pesan").with_badge(Badge::count(3)),
                NavigationItem::new("★", "Favorit").with_badge(Badge::dot()),
                NavigationItem::new("⚙", "Setelan"),
            ]),
            m3_nav_rail: NavigationRail::new(vec![
                NavigationItem::new("⌂", "Beranda"),
                NavigationItem::new("⌕", "Cari"),
                NavigationItem::new("✎", "Tulis"),
            ]),
            m3_drawer: {
                let mut drawer = NavigationDrawer::new(vec![
                    NavigationItem::new("✉", "Kotak masuk").with_badge(Badge::count(24)),
                    NavigationItem::new("➤", "Terkirim"),
                    NavigationItem::new("🗑", "Sampah"),
                ]);
                drawer.title = Some("Surat".into());
                drawer.open = true;
                drawer
            },
            m3_top_bar: {
                let mut bar = TopAppBar::new("Hutan Nyawit");
                bar.actions = vec!["⌕".into(), "⋮".into()];
                bar
            },
            m3_search: SearchView::new(
                "Cari komponen…",
                vec!["Button".into(), "Card".into(), "Carousel".into(), "Checkbox".into(), "Dialog".into()],
            ),
            m3_dialog: {
                let mut dialog = Dialog::basic("Hapus berkas?", "Berkas contoh.rs akan dihapus permanen.");
                dialog.icon = Some("🗑".into());
                dialog.open = false;
                dialog
            },
            m3_sheet: {
                let mut sheet = BottomSheet::new("Bagikan ke…  ·  Salin tautan  ·  Unduh");
                sheet.title = Some("Bagikan".into());
                sheet
            },
            m3_snackbars: {
                let mut host = SnackbarHost::default();
                host.show(Snackbar::new("Berkas tersimpan").with_action("Urungkan"));
                host
            },
            m3_date: {
                let mut picker = DatePicker::new(2026, 12);
                picker.select_day(16);
                picker
            },
            m3_time: TimePicker::new(22, 30),
            m3_carousel: Carousel::new(vec![
                CarouselItem::new("Hutan Malam"),
                CarouselItem::new("Hutan Siang"),
                CarouselItem::new("Rimba Sawit"),
            ]),
            m3_extended_fab: ExtendedFab::new("Buat baru").with_icon("＋"),
            m3_card: {
                let mut card = Card::new("Kartu Material 3", "Radius 12, padding 16, header avatar dan aksi, tombol di bawah.");
                card.subtitle = Some("Elevated · Filled · Outlined".into());
                card.header_avatar = Some("RM".into());
                card.header_action = Some("⋮".into());
                card.actions = vec!["Buka".into(), "Bagikan".into()];
                card
            },
            m3_progress: ProgressIndicator::linear(0.65),
            custom_scale: 1.25,
            custom_density: 1.0,
            custom_font_scale: 1.0,
        };
        view.ensure_spinner_loop(cx);
        view
    }

    /// Handle fokus jendela untuk showcase ini.
    pub fn focus_handle(&self) -> FocusHandle {
        self.focus_handle.clone()
    }

    fn pal(&self) -> Pal {
        Pal::from_theme(&self.theme)
    }

    fn ensure_spinner_loop(&mut self, cx: &mut Context<Self>) {
        if self.spinner_task_running || !self.spinner.running {
            return;
        }
        self.spinner_task_running = true;
        cx.spawn(async move |this, cx| loop {
            cx.background_executor()
                .timer(Duration::from_millis(90))
                .await;
            let keep_going = this.update(cx, |view, cx| {
                if !view.spinner.running {
                    view.spinner_task_running = false;
                    return false;
                }
                view.spinner.tick(0.09);
                cx.notify();
                true
            });
            if !matches!(keep_going, Ok(true)) {
                break;
            }
        })
        .detach();
    }

    fn toggle_theme(&mut self) {
        self.theme = if self.theme.is_dark {
            Theme::hutan_siang()
        } else {
            Theme::hutan_malam()
        };
        let theme = self.theme.clone();
        self.editor.state_mut().set_theme(theme);
        self.banner.message = format!("{} aktif", self.theme.name);
        self.status = format!("Tema {}", self.theme.name);
    }

    fn save_active_tab_doc(&mut self) {
        if let Some(doc) = self.tab_docs.get_mut(self.tab_bar.active) {
            doc.text = self.editor.state().text();
        }
    }

    fn load_active_tab_doc(&mut self) {
        if let Some(doc) = self.tab_docs.get(self.tab_bar.active).cloned() {
            let state = self.editor.state_mut();
            state.set_language(doc.language);
            state.set_text(&doc.text);
            self.editor.set_scroll_line(0);
            self.editor.state_mut().unfold_all();
            self.editor_base_lines = doc.text.lines().map(str::to_owned).collect();
            self.refresh_find();
        }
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

    fn open_component_code(&mut self, name: &str) {
        let Some(snippet) = crate::component_examples::code_example_for(name) else {
            return;
        };
        self.save_active_tab_doc();
        let full_text = format!(
            "// Contoh kode: {name}\n// Klik tab lain (main.rs, lib.rs, ...) untuk kembali menyunting.\n\n{snippet}\n"
        );
        if let Some(idx) = self
            .tab_bar
            .tabs
            .iter()
            .position(|t| t.title == "contoh.rs")
        {
            if let Some(doc) = self.tab_docs.get_mut(idx) {
                doc.text = full_text;
                doc.language = Language::Rust;
            }
            if let Some(tab) = self.tab_bar.tabs.get_mut(idx) {
                tab.dirty = false;
            }
            self.tab_bar.activate(idx);
        } else {
            self.tab_bar.add(Tab::new("contoh.rs"));
            self.tab_docs.push(TabDocument {
                text: full_text,
                language: Language::Rust,
            });
        }
        self.load_active_tab_doc();
        self.active_code_component = Some(name.to_owned());
        self.status = format!("Contoh kode: {name} → contoh.rs");
    }

    fn code_btn(&self, cx: &mut Context<Self>, pal: Pal, title: &str) -> AnyElement {
        let title_owned = title.to_owned();
        let selected = self.active_code_component.as_deref() == Some(title);
        div()
            .id(SharedString::from(format!("code-{title}")))
            .px(px(6.0))
            .py(px(1.5))
            .rounded(px(5.0))
            .bg(if selected { pal.accent_bg } else { pal.raised })
            .border_1()
            .border_color(if selected { pal.accent } else { pal.border })
            .text_size(px(9.5))
            .font_family(MONO_FONT)
            .text_color(if selected { pal.accent } else { pal.muted })
            .cursor_pointer()
            .hover(|style| style.border_color(pal.accent).text_color(pal.accent))
            .on_click(cx.listener(move |this, _e, _w, cx| {
                this.open_component_code(&title_owned);
                cx.notify();
            }))
            .child("</>")
            .into_any_element()
    }

    fn find_query(&self) -> FindQuery {
        FindQuery {
            pattern: self.find_replace.query.clone(),
            use_regex: self.find_replace.use_regex,
            case_sensitive: self.find_replace.case_sensitive,
            whole_word: self.find_replace.whole_word,
        }
    }

    fn sync_find_bar(&mut self) {
        let state = self.editor.state().find_state();
        let matches: Vec<nyawit_components::editor_advanced::FindMatch> = state
            .matches()
            .iter()
            .map(|found| nyawit_components::editor_advanced::FindMatch {
                start: found.range.start,
                end: found.range.end,
            })
            .collect();
        let current = state.current_index();
        self.find_replace.set_matches(matches, current);
    }

    fn refresh_find(&mut self) {
        let query = self.find_query();
        match self.editor.state_mut().refresh_search(query) {
            Ok(_) => {
                self.find_replace.last_error = None;
                self.sync_find_bar();
            }
            Err(error) => {
                self.find_replace.last_error = Some(error.to_string());
                self.find_replace.set_matches(Vec::new(), None);
            }
        }
    }

    fn jump_to_current_match(&mut self) {
        if let Some(found) = self.editor.state().find_state().current_match().cloned() {
            let line = self
                .editor
                .state()
                .buffer()
                .byte_to_position(found.range.start)
                .line;
            self.editor.set_scroll_line(line.saturating_sub(4));
        }
    }

    fn find_step(&mut self, forward: bool) {
        if forward {
            self.editor.state_mut().find_next();
        } else {
            self.editor.state_mut().find_previous();
        }
        self.sync_find_bar();
        self.jump_to_current_match();
        self.status = format!("Find: {}", self.find_replace.counter_label());
    }

    fn replace_one(&mut self) {
        self.refresh_find();
        let replacement = self.find_replace.replacement.clone();
        match self.editor.state_mut().replace_current(&replacement) {
            Ok(true) => {
                self.mark_editor_dirty();
                self.jump_to_current_match();
                self.status = "Diganti 1 kecocokan".into();
            }
            Ok(false) => {
                self.status = "Tidak ada kecocokan aktif".into();
            }
            Err(error) => {
                self.status = error.to_string();
            }
        }
    }

    fn replace_all_matches(&mut self) {
        self.refresh_find();
        let replacement = self.find_replace.replacement.clone();
        match self.editor.state_mut().replace_all(&replacement) {
            Ok(count) => {
                if count > 0 {
                    self.mark_editor_dirty();
                }
                self.status = format!("Diganti semua: {count}");
            }
            Err(error) => {
                self.status = error.to_string();
            }
        }
    }

    fn submit_agent_prompt(&mut self) {
        if let Some(prompt) = self.agent_panel.submit_prompt() {
            let reply = format!("Menerima \"{}\" — 68 komponen aktif.", prompt);
            if let Some(thread) = self.agent_panel.active_thread_mut() {
                thread.add_message(AgentMessage::new(AgentRole::Assistant, reply));
            }
            self.status = format!("Agen membalas: {prompt}");
        }
    }

    fn mark_editor_dirty(&mut self) {
        if let Some(tab) = self.tab_bar.tabs.get_mut(self.tab_bar.active) {
            tab.dirty = true;
        }
        self.save_active_tab_doc();
        self.refresh_find();
    }

    fn save_active_editor(&mut self) {
        if let Some(tab) = self.tab_bar.tabs.get_mut(self.tab_bar.active) {
            tab.dirty = false;
        }
        self.save_active_tab_doc();
        self.editor_base_lines = self
            .editor
            .state()
            .text()
            .lines()
            .map(str::to_owned)
            .collect();
        self.status = "Editor: tersimpan".into();
    }

    fn cycle_editor_language(&mut self) {
        let current = self.editor.state().language();
        let index = Language::ALL
            .iter()
            .position(|language| *language == current)
            .unwrap_or(0);
        let next = Language::ALL[(index + 1) % Language::ALL.len()];
        self.editor.state_mut().set_language(next);
        if let Some(doc) = self.tab_docs.get_mut(self.tab_bar.active) {
            doc.language = next;
        }
        self.status = format!("Bahasa editor: {}", next.name());
    }

    fn jump_to_next_diagnostic(&mut self) {
        let items = self.diagnostics.items();
        if items.is_empty() {
            self.status = "Tidak ada diagnostik".into();
            return;
        }
        let cur_line = self.editor.cursor_position().line;
        let target = items
            .iter()
            .find(|d| d.line > cur_line)
            .unwrap_or(&items[0])
            .clone();
        if let Some(range) = self.editor.state().buffer().line_range(target.line) {
            let offset = range.start + target.column.unwrap_or(0).min(range.len());
            self.editor
                .state_mut()
                .set_selection(nyawit_editor::Selection::cursor(offset));
            self.editor.set_scroll_line(target.line.saturating_sub(4));
            self.target = FocusTarget::Editor;
            self.status = format!("Baris {}: {}", target.line + 1, target.message);
        }
    }

    fn selected_line_bounds(&self) -> (usize, usize) {
        let selection = self.editor.state().selection().range();
        let start_line = self
            .editor
            .state()
            .buffer()
            .byte_to_position(selection.start)
            .line;
        let mut end_line = self
            .editor
            .state()
            .buffer()
            .byte_to_position(selection.end)
            .line;
        if selection.end > selection.start {
            if let Some(range) = self.editor.state().buffer().line_range(end_line) {
                if selection.end == range.start && end_line > start_line {
                    end_line -= 1;
                }
            }
        }
        (start_line, end_line)
    }

    fn smart_home(&mut self, extend: bool) {
        let pos = self.editor.cursor_position();
        let Some(range) = self.editor.state().buffer().line_range(pos.line) else {
            return;
        };
        let Some(line_text) = self.editor.state().buffer().line_text(pos.line) else {
            return;
        };
        let indent_bytes = line_text.len() - line_text.trim_start().len();
        let first_non_ws = range.start + indent_bytes;
        let head = self.editor.state().selection().head;
        let target = if head == first_non_ws || indent_bytes == line_text.len() {
            range.start
        } else {
            first_non_ws
        };
        let next_sel = if extend {
            self.editor.state().selection().extend_to(target)
        } else {
            nyawit_editor::Selection::cursor(target)
        };
        self.editor.state_mut().set_selection(next_sel);
    }

    fn toggle_line_comment(&mut self) {
        self.editor.handle_action(Action::ToggleLineComment);
        self.mark_editor_dirty();
    }

    fn indent_or_outdent(&mut self, outdent: bool) {
        let selection = self.editor.state().selection();
        if !outdent && selection.is_empty() {
            self.editor.handle_action(Action::Insert("    ".into()));
            self.mark_editor_dirty();
            return;
        }
        let (start_line, end_line) = self.selected_line_bounds();
        let mut updated = Vec::new();
        for line in start_line..=end_line {
            let Some(text) = self.editor.state().buffer().line_text(line) else {
                continue;
            };
            if outdent {
                let remove = text.chars().take(4).take_while(|&c| c == ' ').count();
                updated.push(text[remove..].to_owned());
            } else {
                updated.push(format!("    {text}"));
            }
        }
        let Some(start_range) = self.editor.state().buffer().line_range(start_line) else {
            return;
        };
        let Some(end_range) = self.editor.state().buffer().line_range(end_line) else {
            return;
        };
        self.editor
            .state_mut()
            .set_selection(nyawit_editor::Selection::new(
                start_range.start,
                end_range.end,
            ));
        self.editor
            .handle_action(Action::Insert(updated.join("\n")));
        self.mark_editor_dirty();
    }

    fn duplicate_current_line(&mut self) {
        let line = self.editor.cursor_position().line;
        let Some(range) = self.editor.state().buffer().line_range(line) else {
            return;
        };
        let Some(text) = self.editor.state().buffer().line_text(line) else {
            return;
        };
        self.editor
            .state_mut()
            .set_selection(nyawit_editor::Selection::cursor(range.end));
        self.editor
            .handle_action(Action::Insert(format!("\n{text}")));
        self.mark_editor_dirty();
    }

    fn delete_current_line(&mut self) {
        let buffer_lines = self.editor.state().buffer().line_count();
        let line = self.editor.cursor_position().line;
        let Some(range) = self.editor.state().buffer().line_range(line) else {
            return;
        };
        let len = self.editor.state().buffer().len_bytes();
        let del_range = if line + 1 < buffer_lines {
            range.start..(range.end + 1).min(len)
        } else if line > 0 {
            range.start.saturating_sub(1)..range.end
        } else {
            range
        };
        self.editor
            .state_mut()
            .set_selection(nyawit_editor::Selection::new(
                del_range.start,
                del_range.end,
            ));
        self.editor.handle_action(Action::DeleteBackward);
        self.mark_editor_dirty();
    }

    fn smart_enter(&mut self) {
        self.editor.handle_action(Action::Insert(
            "
"
            .into(),
        ));
        self.mark_editor_dirty();
    }

    fn insert_editor_text_smart(&mut self, text: &str) {
        let mut chars = text.chars();
        match (chars.next(), chars.next()) {
            (Some(ch), None) => {
                self.editor.handle_action(Action::InsertChar(ch));
            }
            _ => {
                self.editor.handle_action(Action::Insert(text.to_owned()));
            }
        }
        self.mark_editor_dirty();
    }

    fn copy_editor(&mut self, cx: &mut Context<Self>, cut: bool) {
        let selection = self.editor.state().selection();
        let text = if selection.is_empty() {
            let line = self.editor.cursor_position().line;
            let Some(line_text) = self.editor.state().buffer().line_text(line) else {
                return;
            };
            format!("{line_text}\n")
        } else {
            self.editor.state().selected_text()
        };
        cx.write_to_clipboard(ClipboardItem::new_string(text.clone()));
        if cut {
            if selection.is_empty() {
                self.delete_current_line();
            } else {
                self.editor.handle_action(Action::DeleteBackward);
                self.mark_editor_dirty();
            }
            self.status = "Editor: dipotong ke clipboard".into();
        } else {
            self.status = format!("Editor: disalin ({} byte)", text.len());
        }
    }

    fn paste_editor(&mut self, cx: &mut Context<Self>) {
        if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
            let normalized = text.replace("\r\n", "\n");
            self.editor.handle_action(Action::Insert(normalized));
            self.mark_editor_dirty();
            self.status = "Editor: ditempel dari clipboard".into();
        }
    }

    fn editor_offset_at(&self, position: Point<Pixels>, window: &Window) -> usize {
        if self.editor_visible_line_numbers.is_empty() {
            return 0;
        }
        let bounds = self.editor_code_bounds.get();
        let line_h = (self.editor_font_size * 1.55).round();
        let rel_y = f32::from(position.y - bounds.origin.y) - 8.0;
        let row_idx = if rel_y <= 0.0 {
            0
        } else {
            ((rel_y / line_h).floor() as usize).min(self.editor_visible_line_numbers.len() - 1)
        };
        let line_number = self.editor_visible_line_numbers[row_idx];
        let Some(line_range) = self.editor.state().buffer().line_range(line_number) else {
            return 0;
        };
        let line_text = self
            .editor
            .state()
            .buffer()
            .line_text(line_number)
            .unwrap_or_default();
        let text_origin_x = bounds.origin.x + px(66.0 + 10.0);
        let rel_x = position.x - text_origin_x;
        if rel_x <= px(0.0) || line_text.is_empty() {
            return line_range.start;
        }

        let mut expanded = String::with_capacity(line_text.len());
        let mut exp_to_orig = Vec::with_capacity(line_text.len() + 1);
        for (orig_idx, ch) in line_text.char_indices() {
            if ch == '\t' {
                for _ in 0..4 {
                    expanded.push(' ');
                    exp_to_orig.push(orig_idx);
                }
            } else {
                let start = expanded.len();
                expanded.push(ch);
                for _ in start..expanded.len() {
                    exp_to_orig.push(orig_idx);
                }
            }
        }
        exp_to_orig.push(line_text.len());

        let layout = window.text_system().layout_line(
            &expanded,
            px(self.editor_font_size),
            &[TextRun {
                len: expanded.len(),
                font: font(MONO_FONT),
                ..Default::default()
            }],
            None,
        );
        let exp_idx = layout.closest_index_for_x(rel_x).min(expanded.len());
        let orig_offset = exp_to_orig.get(exp_idx).copied().unwrap_or(line_text.len());
        line_range.start + orig_offset
    }

    fn word_range_at(&self, offset: usize) -> (usize, usize) {
        let mut probe = self.editor.state().clone();
        probe.set_selection(nyawit_editor::Selection::cursor(offset));
        probe.apply(Action::SelectWord);
        let r = probe.selection().range();
        (r.start, r.end)
    }

    fn line_selection_bounds(&self, offset: usize) -> (usize, usize) {
        let buffer = self.editor.state().buffer();
        let line = buffer.byte_to_position(offset).line;
        let Some(range) = buffer.line_range(line) else {
            return (offset, offset);
        };
        let total = buffer.len_bytes();
        let end = if range.end < total {
            (range.end + 1).min(total)
        } else {
            range.end
        };
        (range.start, end)
    }

    fn handle_editor_mouse_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        window.focus(&self.focus_handle, cx);
        self.target = FocusTarget::Editor;
        self.editor_completion_open = false;
        let offset = self.editor_offset_at(event.position, window);
        match event.click_count {
            3.. => {
                let (start, end) = self.line_selection_bounds(offset);
                self.editor
                    .state_mut()
                    .set_selection(nyawit_editor::Selection::new(start, end));
                self.editor_drag_mode = EditorDragMode::Line {
                    anchor_start: start,
                    anchor_end: end,
                };
            }
            2 => {
                let (start, end) = self.word_range_at(offset);
                self.editor
                    .state_mut()
                    .set_selection(nyawit_editor::Selection::new(start, end));
                self.editor_drag_mode = EditorDragMode::Word {
                    anchor_start: start,
                    anchor_end: end,
                };
            }
            _ => {
                let next_sel = if event.modifiers.shift {
                    self.editor.state().selection().extend_to(offset)
                } else {
                    nyawit_editor::Selection::cursor(offset)
                };
                self.editor.state_mut().set_selection(next_sel);
                self.editor_drag_mode = EditorDragMode::Char;
            }
        }
        self.editor_dragging = true;
    }

    fn handle_editor_mouse_move(&mut self, event: &MouseMoveEvent, window: &Window) {
        if !self.editor_dragging || !event.dragging() {
            return;
        }
        let bounds = self.editor_code_bounds.get();
        if event.position.y < bounds.origin.y + px(8.0) {
            self.editor.scroll_by(-1);
        } else if event.position.y > bounds.bottom() - px(8.0) {
            self.editor.scroll_by(1);
        }
        let offset = self.editor_offset_at(event.position, window);
        let next_sel = match self.editor_drag_mode {
            EditorDragMode::Char => self.editor.state().selection().extend_to(offset),
            EditorDragMode::Word {
                anchor_start,
                anchor_end,
            } => {
                let (ws, we) = self.word_range_at(offset);
                if offset >= anchor_start {
                    nyawit_editor::Selection::new(anchor_start, we.max(anchor_end))
                } else {
                    nyawit_editor::Selection::new(anchor_end, ws.min(anchor_start))
                }
            }
            EditorDragMode::Line {
                anchor_start,
                anchor_end,
            } => {
                let (ls, le) = self.line_selection_bounds(offset);
                if offset >= anchor_start {
                    nyawit_editor::Selection::new(anchor_start, le.max(anchor_end))
                } else {
                    nyawit_editor::Selection::new(anchor_end, ls.min(anchor_start))
                }
            }
        };
        self.editor.state_mut().set_selection(next_sel);
    }

    fn on_key(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) {
        let key = event.keystroke.key.as_str();
        let modifiers = event.keystroke.modifiers;
        if self.modal.open && key == "escape" {
            self.modal.dismiss();
            self.status = "Modal ditutup (Esc)".into();
            cx.notify();
            return;
        }
        match self.target {
            FocusTarget::Editor => {
                if self.editor_completion_open && !modifiers.control && !modifiers.platform {
                    match key {
                        "up" => {
                            self.completion.select_previous();
                            cx.notify();
                            return;
                        }
                        "down" => {
                            self.completion.select_next();
                            cx.notify();
                            return;
                        }
                        "enter" | "tab" => {
                            if let Some(insert) = self.completion.accept_insert_text() {
                                self.editor.handle_action(Action::Insert(insert.clone()));
                                self.mark_editor_dirty();
                                self.status = format!("Completion: {insert}");
                            }
                            self.editor_completion_open = false;
                            cx.notify();
                            return;
                        }
                        "escape" => {
                            self.editor_completion_open = false;
                            cx.notify();
                            return;
                        }
                        _ => {}
                    }
                }
                let extend = modifiers.shift;
                if modifiers.alt && (modifiers.control || modifiers.platform) {
                    match key {
                        "up" => {
                            self.editor.handle_action(Action::AddCursorAbove);
                            self.status = format!(
                                "Multi-kursor: {} kursor",
                                self.editor.state().cursor_count()
                            );
                        }
                        "down" => {
                            self.editor.handle_action(Action::AddCursorBelow);
                            self.status = format!(
                                "Multi-kursor: {} kursor",
                                self.editor.state().cursor_count()
                            );
                        }
                        _ => {}
                    }
                } else if modifiers.control || modifiers.platform {
                    match key {
                        "z" if modifiers.shift => {
                            self.editor.handle_action(Action::Redo);
                            self.refresh_find();
                        }
                        "z" => {
                            self.editor.handle_action(Action::Undo);
                            self.refresh_find();
                        }
                        "y" => {
                            self.editor.handle_action(Action::Redo);
                            self.refresh_find();
                        }
                        "a" => {
                            self.editor.handle_action(Action::SelectAll);
                        }
                        "c" => self.copy_editor(cx, false),
                        "x" => self.copy_editor(cx, true),
                        "v" => self.paste_editor(cx),
                        "s" => self.save_active_editor(),
                        "d" if modifiers.shift => self.duplicate_current_line(),
                        "d" => {
                            self.editor.handle_action(Action::AddNextOccurrence);
                            self.status = format!(
                                "Multi-kursor: {} kursor",
                                self.editor.state().cursor_count()
                            );
                        }
                        "k" if modifiers.shift => self.delete_current_line(),
                        "/" => self.toggle_line_comment(),
                        "f" => {
                            self.editor_find_open = true;
                            self.find_replace.open(false);
                            self.target = FocusTarget::FindQuery;
                            self.status = "Cari di editor (Esc kembali)".into();
                        }
                        "h" => {
                            self.editor_find_open = true;
                            self.find_replace.open(true);
                            self.target = FocusTarget::FindQuery;
                            self.status = "Cari & Ganti di editor".into();
                        }
                        "space" => {
                            self.editor_completion_open = !self.editor_completion_open;
                            if self.editor_completion_open {
                                self.completion.open_with("");
                            }
                        }
                        "=" | "+" => {
                            self.editor_font_size = (self.editor_font_size + 1.0).min(18.0);
                        }
                        "-" => {
                            self.editor_font_size = (self.editor_font_size - 1.0).max(11.0);
                        }
                        "left" => {
                            self.editor.handle_action(Action::MoveWordLeft { extend });
                        }
                        "right" => {
                            self.editor.handle_action(Action::MoveWordRight { extend });
                        }
                        "home" => {
                            self.editor
                                .handle_action(Action::MoveDocumentStart { extend });
                        }
                        "end" => {
                            self.editor
                                .handle_action(Action::MoveDocumentEnd { extend });
                        }
                        _ => {}
                    }
                } else {
                    match key {
                        "left" => {
                            self.editor.handle_action(Action::MoveLeft { extend });
                        }
                        "right" => {
                            self.editor.handle_action(Action::MoveRight { extend });
                        }
                        "up" => {
                            self.editor.handle_action(Action::MoveUp { extend });
                        }
                        "down" => {
                            self.editor.handle_action(Action::MoveDown { extend });
                        }
                        "home" => self.smart_home(extend),
                        "end" => {
                            self.editor.handle_action(Action::MoveLineEnd { extend });
                        }
                        "pageup" => {
                            for _ in 0..12 {
                                self.editor.handle_action(Action::MoveUp { extend });
                            }
                        }
                        "pagedown" => {
                            for _ in 0..12 {
                                self.editor.handle_action(Action::MoveDown { extend });
                            }
                        }
                        "backspace" => {
                            if self
                                .editor
                                .handle_action(Action::DeleteBackward)
                                .text_changed
                            {
                                self.mark_editor_dirty();
                            }
                        }
                        "delete" => {
                            if self
                                .editor
                                .handle_action(Action::DeleteForward)
                                .text_changed
                            {
                                self.mark_editor_dirty();
                            }
                        }
                        "enter" => self.smart_enter(),
                        "tab" => self.indent_or_outdent(modifiers.shift),
                        "escape" => {
                            if self.editor.state().cursor_count() > 1 {
                                self.editor.handle_action(Action::RemoveSecondaryCursors);
                            } else {
                                self.editor_find_open = false;
                                self.editor_completion_open = false;
                                self.target = FocusTarget::None;
                            }
                        }
                        _ => {
                            if let Some(text) =
                                event.keystroke.key_char.clone().filter(|t| !t.is_empty())
                            {
                                self.insert_editor_text_smart(&text);
                            }
                        }
                    }
                }
            }
            FocusTarget::TextField => match key {
                "backspace" => {
                    self.text_field.backspace();
                }
                "enter" | "escape" => self.target = FocusTarget::None,
                _ => {
                    if let Some(text) = &event.keystroke.key_char {
                        for ch in text.chars() {
                            self.text_field.insert(ch);
                        }
                    }
                }
            },
            FocusTarget::AgentPrompt => match key {
                "backspace" => {
                    self.agent_panel.prompt.backspace();
                }
                "enter" => {
                    self.submit_agent_prompt();
                }
                "escape" => {
                    self.agent_panel.prompt.focused = false;
                    self.target = FocusTarget::None;
                }
                _ => {
                    if let Some(text) = &event.keystroke.key_char {
                        if !text.is_empty() {
                            self.agent_panel.prompt.insert(text);
                        }
                    }
                }
            },
            FocusTarget::FindQuery => match key {
                "backspace" => {
                    let mut q = self.find_replace.query.clone();
                    q.pop();
                    self.find_replace.set_query(q);
                    self.refresh_find();
                }
                "enter" => {
                    self.find_step(true);
                }
                "escape" => self.target = FocusTarget::None,
                _ => {
                    if let Some(text) = &event.keystroke.key_char {
                        if !text.is_empty() {
                            let mut q = self.find_replace.query.clone();
                            q.push_str(text);
                            self.find_replace.set_query(q);
                            self.refresh_find();
                        }
                    }
                }
            },
            FocusTarget::FindReplace => match key {
                "backspace" => {
                    let mut r = self.find_replace.replacement.clone();
                    r.pop();
                    self.find_replace.set_replacement(r);
                }
                "enter" | "escape" => self.target = FocusTarget::None,
                _ => {
                    if let Some(text) = &event.keystroke.key_char {
                        if !text.is_empty() {
                            let mut r = self.find_replace.replacement.clone();
                            r.push_str(text);
                            self.find_replace.set_replacement(r);
                        }
                    }
                }
            },
            FocusTarget::None => {}
        }
        cx.notify();
    }
}

impl ShowcaseView {
    fn btn(
        &self,
        cx: &mut Context<Self>,
        id: &str,
        text: String,
        bg: Hsla,
        fg: Hsla,
        action: impl Fn(&mut Self, &mut Context<Self>) + 'static,
    ) -> AnyElement {
        let pal = self.pal();
        div()
            .id(SharedString::from(id.to_owned()))
            .flex()
            .items_center()
            .justify_center()
            .h(px(30.0))
            .px(px(12.0))
            .rounded(px(7.0))
            .bg(bg)
            .border_1()
            .border_color(pal.border)
            .text_size(px(12.5))
            .text_color(fg)
            .font_family(UI_FONT)
            .font_weight(FontWeight::SEMIBOLD)
            .cursor_pointer()
            .hover(|style| style.opacity(0.85))
            .active(|style| style.opacity(0.7))
            .on_click(cx.listener(move |this, _event, _window, cx| {
                action(this, cx);
                cx.notify();
            }))
            .child(text)
            .into_any_element()
    }

    /// Tombol pill sesuai referensi desain: radius penuh, tinggi 40/44,
    /// varian filled/surface/tonal, ikon depan opsional, state hover/pressed.
    fn pill_btn(
        &self,
        cx: &mut Context<Self>,
        id: &str,
        button: &Button,
        action: impl Fn(&mut Self, &mut Context<Self>) + 'static,
    ) -> AnyElement {
        let theme = self.theme.clone();
        let normal = button.style(&theme, ButtonState::Normal);
        let hover = button.style(&theme, ButtonState::Hover);
        let pressed = button.style(&theme, ButtonState::Pressed);
        let enabled = button.is_enabled();
        let text = if button.loading {
            format!("⟳ {}", button.label)
        } else {
            button.label.clone()
        };
        let mut el = div()
            .id(SharedString::from(id.to_owned()))
            .flex()
            .flex_row()
            .items_center()
            .justify_center()
            .gap(px(8.0))
            .h(px(normal.height))
            .px(px(normal.padding_x))
            .rounded(px(normal.radius))
            .bg(theme_color(normal.background))
            .text_size(px(normal.font_size))
            .text_color(theme_color(normal.foreground))
            .font_family(UI_FONT)
            .font_weight(FontWeight::SEMIBOLD);
        if normal.shadow {
            el = el.shadow_sm();
        }
        if let Some(border) = normal.border {
            el = el.border_1().border_color(theme_color(border));
        }
        if let Some(icon) = &button.leading_icon {
            let glyph = if icon == "upload" {
                "⇪"
            } else {
                icon.as_str()
            };
            el = el.child(label(
                glyph.to_owned(),
                normal.font_size + 2.0,
                theme_color(normal.foreground),
            ));
        }
        el = el.child(text);
        if enabled {
            el = el
                .cursor_pointer()
                .hover(move |style| style.bg(theme_color(hover.background)))
                .active(move |style| style.bg(theme_color(pressed.background)))
                .on_click(cx.listener(move |this, _event, _window, cx| {
                    action(this, cx);
                    cx.notify();
                }));
        }
        el.into_any_element()
    }

    fn small_btn(
        &self,
        cx: &mut Context<Self>,
        id: &str,
        text: String,
        active: bool,
        action: impl Fn(&mut Self, &mut Context<Self>) + 'static,
    ) -> AnyElement {
        let pal = self.pal();
        div()
            .id(SharedString::from(id.to_owned()))
            .flex()
            .items_center()
            .justify_center()
            .h(px(24.0))
            .px(px(8.0))
            .rounded(px(5.0))
            .bg(if active { pal.accent_bg } else { pal.raised })
            .border_1()
            .border_color(if active { pal.accent } else { pal.border })
            .text_size(px(11.5))
            .text_color(if active { pal.accent } else { pal.fg })
            .font_family(UI_FONT)
            .font_weight(FontWeight::SEMIBOLD)
            .cursor_pointer()
            .hover(|style| style.opacity(0.85))
            .on_click(cx.listener(move |this, _event, _window, cx| {
                action(this, cx);
                cx.notify();
            }))
            .child(text)
            .into_any_element()
    }

    fn switch_el(
        &self,
        cx: &mut Context<Self>,
        id: &str,
        on: bool,
        action: impl Fn(&mut Self, &mut Context<Self>) + 'static,
    ) -> AnyElement {
        let pal = self.pal();
        div()
            .id(SharedString::from(id.to_owned()))
            .flex()
            .flex_row()
            .items_center()
            .w(px(44.0))
            .h(px(24.0))
            .px(px(3.0))
            .rounded(px(999.0))
            .bg(if on { pal.accent } else { pal.hover })
            .border_1()
            .border_color(pal.border)
            .cursor_pointer()
            .on_click(cx.listener(move |this, _event, _window, cx| {
                action(this, cx);
                cx.notify();
            }))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .w_full()
                    .when(on, |el| el.justify_end())
                    .child(dot(if on { pal.on_accent } else { pal.muted }, 18.0)),
            )
            .into_any_element()
    }

    fn section_dasar(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.pal();
        let theme = self.theme.clone();
        let label_heading = Label::new(theme.name.clone());
        let mut label_muted = Label::new("Label redup / keterangan");
        label_muted.muted = true;
        let mut label_accent = Label::new("Label aksen");
        label_accent.tone = Tone::Accent;

        let avatars = [
            (Avatar::new("Ringga Mungo"), pal.accent, 40.0),
            (Avatar::new("Nyawit Dev"), pal.info, 34.0),
            (Avatar::new("Sawit Wijaya"), pal.warning, 28.0),
        ];

        let mut chip_els: Vec<AnyElement> = self
            .chips
            .iter()
            .enumerate()
            .map(|(index, chip)| {
                let is_primary = index == 0;
                let active = !is_primary || self.chip_selected;
                let fg = if active {
                    pal.tone(chip.tone, &theme)
                } else {
                    pal.muted
                };
                let bg = if is_primary && self.chip_selected {
                    pal.accent_bg
                } else {
                    pal.raised
                };
                let mut el = div()
                    .id(SharedString::from(format!("chip-{index}")))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(5.0))
                    .h(px(32.0))
                    .px(px(12.0))
                    .rounded(px(8.0))
                    .bg(bg)
                    .border_1()
                    .border_color(if is_primary && self.chip_selected {
                        pal.accent
                    } else {
                        pal.border
                    })
                    .text_size(px(12.0))
                    .text_color(fg)
                    .font_family(UI_FONT)
                    .font_weight(FontWeight::SEMIBOLD)
                    .cursor_pointer()
                    .child(chip.label.clone());
                if chip.removable {
                    el = el.child("×").on_click(cx.listener(move |this, _e, _w, cx| {
                        if index == 0 {
                            this.chip_selected = !this.chip_selected;
                            this.status = format!(
                                "Chip {} {}",
                                this.chips[0].label,
                                if this.chip_selected {
                                    "aktif"
                                } else {
                                    "nonaktif"
                                }
                            );
                        }
                        cx.notify();
                    }));
                } else {
                    el = el.on_click(cx.listener(move |this, _e, _w, cx| {
                        this.status = format!("Chip {} diklik", this.chips[index].label);
                        cx.notify();
                    }));
                }
                el.into_any_element()
            })
            .collect();
        if self.chips.is_empty() {
            chip_els.push(self.small_btn(
                cx,
                "chip-restore",
                "Pulihkan".into(),
                false,
                |this, _| {
                    this.chip_selected = true;
                },
            ));
        }

        let icons = [
            ("⌂", "home"),
            ("⚙", "settings"),
            ("⌕", "search"),
            ("✎", "edit"),
            ("⎇", "git-branch"),
            ("★", "star"),
        ];

        section(
            pal,
            "Dasar",
            vec![
                card(
                    pal,
                    "Label",
                    self.active_code_component.as_deref() == Some("Label"),
                    self.code_btn(cx, pal, "Label"),
                    col(vec![
                        bold_label(label_heading.text, 17.0, pal.fg),
                        label("Label biasa 13px", 13.0, pal.fg),
                        label(label_muted.text, 12.0, pal.muted),
                        label(label_accent.text, 12.0, pal.tone(label_accent.tone, &theme)),
                    ]),
                ),
                card(
                    pal,
                    "Icon",
                    self.active_code_component.as_deref() == Some("Icon"),
                    self.code_btn(cx, pal, "Icon"),
                    row(icons
                        .iter()
                        .enumerate()
                        .map(|(index, (glyph, name))| {
                            let icon_name = (*name).to_owned();
                            div()
                                .id(SharedString::from(format!("icon-tile-{index}")))
                                .flex()
                                .items_center()
                                .justify_center()
                                .w(px(34.0))
                                .h(px(34.0))
                                .rounded(px(8.0))
                                .bg(pal.raised)
                                .border_1()
                                .border_color(pal.border)
                                .text_size(px(16.0))
                                .text_color(pal.accent)
                                .cursor_pointer()
                                .hover(|style| style.bg(pal.hover))
                                .on_click(cx.listener(move |this, _e, _w, cx| {
                                    this.status = format!("Icon: {icon_name}");
                                    cx.notify();
                                }))
                                .child((*glyph).to_owned())
                                .into_any_element()
                        })
                        .collect()),
                ),
                card(
                    pal,
                    "Divider",
                    self.active_code_component.as_deref() == Some("Divider"),
                    self.code_btn(cx, pal, "Divider"),
                    col(vec![
                        label("Di atas garis", 12.5, pal.muted),
                        div().h(px(1.0)).w_full().bg(pal.border).into_any_element(),
                        row(vec![
                            label("Kiri", 12.5, pal.muted),
                            div()
                                .w(px(1.0))
                                .h(px(18.0))
                                .bg(pal.border)
                                .into_any_element(),
                            label("Kanan", 12.5, pal.muted),
                        ]),
                    ]),
                ),
                card(
                    pal,
                    "Avatar",
                    self.active_code_component.as_deref() == Some("Avatar"),
                    self.code_btn(cx, pal, "Avatar"),
                    row(vec![
                        avatar(pal, &avatars[0].0.initials(), avatars[0].1, avatars[0].2),
                        avatar(pal, &avatars[1].0.initials(), avatars[1].1, avatars[1].2),
                        avatar(pal, &avatars[2].0.initials(), avatars[2].1, avatars[2].2),
                        col(vec![
                            bold_label("Ringga Mungo", 13.0, pal.fg),
                            row(vec![dot(pal.accent, 8.0), label("daring", 11.5, pal.muted)]),
                        ]),
                    ]),
                ),
                card(
                    pal,
                    "Chip",
                    self.active_code_component.as_deref() == Some("Chip"),
                    self.code_btn(cx, pal, "Chip"),
                    row(chip_els),
                ),
            ],
        )
    }

    fn section_kontrol(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.pal();
        let toggle_on = self.toggle.on;
        let dark_on = self.theme.is_dark;
        let checked = self.checkbox.checked;
        let indet_state = (
            self.checkbox_indeterminate.checked,
            self.checkbox_indeterminate.indeterminate,
        );
        let icon_buttons = [
            IconButton {
                tooltip: Some("Tambah item".into()),
                ..IconButton::new("＋")
            },
            IconButton {
                tooltip: Some("Muat ulang".into()),
                ..IconButton::new("⟳")
            },
            IconButton {
                tooltip: Some("Pengaturan".into()),
                ..IconButton::new("⚙")
            },
            IconButton {
                tooltip: Some("Tutup".into()),
                ..IconButton::new("✕")
            },
        ];

        section(
            pal,
            "Kontrol",
            vec![
                card(
                    pal,
                    "Button",
                    self.active_code_component.as_deref() == Some("Button"),
                    self.code_btn(cx, pal, "Button"),
                    col(vec![
                        row(vec![
                            self.pill_btn(
                                cx,
                                "btn-filled",
                                &Button::filled("Enabled"),
                                |this, _cx| {
                                    this.clicks += 1;
                                    this.status = format!("Button filled diklik {}×", this.clicks);
                                },
                            ),
                            self.pill_btn(
                                cx,
                                "btn-surface",
                                &Button::surface("Enabled"),
                                |this, _cx| {
                                    this.status = "Button surface diklik".into();
                                },
                            ),
                        ]),
                        row(vec![
                            self.pill_btn(
                                cx,
                                "btn-tonal",
                                &Button::tonal("Enabled"),
                                |this, _cx| {
                                    this.status = "Button tonal diklik".into();
                                },
                            ),
                            self.pill_btn(
                                cx,
                                "btn-disabled",
                                &Button::filled("Disabled").disabled(),
                                |this, _cx| this.status = "Button nonaktif".into(),
                            ),
                        ]),
                        row(vec![
                            self.pill_btn(
                                cx,
                                "btn-upload",
                                &Button {
                                    size: nyawit_components::Size::Large,
                                    ..Button::filled("Upload")
                                }
                                .with_leading_icon("upload"),
                                |this, _cx| this.status = "Button upload diklik".into(),
                            ),
                            self.pill_btn(
                                cx,
                                "btn-loading",
                                &self.loading_btn.clone(),
                                |this, _cx| {
                                    this.loading_btn.loading = !this.loading_btn.loading;
                                    this.status = if this.loading_btn.loading {
                                        "Button: sedang memuat…".into()
                                    } else {
                                        "Button: siap diklik".into()
                                    };
                                },
                            ),
                        ]),
                    ]),
                ),
                card(
                    pal,
                    "IconButton",
                    self.active_code_component.as_deref() == Some("IconButton"),
                    self.code_btn(cx, pal, "IconButton"),
                    row(icon_buttons
                        .into_iter()
                        .enumerate()
                        .map(|(index, ib)| {
                            let tip = ib.tooltip.unwrap_or_default();
                            self.btn(
                                cx,
                                &format!("icon-btn-{index}"),
                                ib.icon,
                                pal.raised,
                                pal.fg,
                                move |this, _cx| {
                                    this.status = format!("IconButton: {tip}");
                                },
                            )
                        })
                        .collect()),
                ),
                card(
                    pal,
                    "Toggle",
                    self.active_code_component.as_deref() == Some("Toggle"),
                    self.code_btn(cx, pal, "Toggle"),
                    row(vec![
                        self.switch_el(cx, "toggle-main", toggle_on, |this, _cx| {
                            this.toggle.flip();
                            this.status =
                                format!("Toggle {}", if this.toggle.on { "hidup" } else { "mati" });
                        }),
                        label(if toggle_on { "Hidup" } else { "Mati" }, 13.0, pal.fg),
                    ]),
                ),
                card(
                    pal,
                    "Switch",
                    self.active_code_component.as_deref() == Some("Switch"),
                    self.code_btn(cx, pal, "Switch"),
                    row(vec![
                        self.switch_el(cx, "switch-main", dark_on, |this, _cx| {
                            this.toggle_theme();
                        }),
                        label(
                            if dark_on {
                                "Mode gelap (Hutan Malam)"
                            } else {
                                "Mode terang (Hutan Siang)"
                            },
                            12.5,
                            pal.fg,
                        ),
                    ]),
                ),
                card(
                    pal,
                    "Checkbox",
                    self.active_code_component.as_deref() == Some("Checkbox"),
                    self.code_btn(cx, pal, "Checkbox"),
                    col(vec![
                        div()
                            .id("checkbox-main")
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(9.0))
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _e, _w, cx| {
                                this.checkbox.toggle();
                                this.status = format!(
                                    "Minimap editor {}",
                                    if this.checkbox.checked {
                                        "ditampilkan"
                                    } else {
                                        "disembunyikan"
                                    }
                                );
                                cx.notify();
                            }))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .w(px(19.0))
                                    .h(px(19.0))
                                    .rounded(px(5.0))
                                    .bg(if checked { pal.accent } else { pal.raised })
                                    .border_1()
                                    .border_color(if checked { pal.accent } else { pal.border })
                                    .text_size(px(12.0))
                                    .text_color(pal.on_accent)
                                    .font_weight(FontWeight::BOLD)
                                    .child(if checked { "✓" } else { "" }),
                            )
                            .child(label(
                                self.checkbox.label.clone().unwrap_or_default(),
                                12.5,
                                pal.fg,
                            ))
                            .into_any_element(),
                        div()
                            .id("checkbox-indet")
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(9.0))
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _e, _w, cx| {
                                if this.checkbox_indeterminate.indeterminate {
                                    this.checkbox_indeterminate.toggle();
                                } else if this.checkbox_indeterminate.checked {
                                    this.checkbox_indeterminate.checked = false;
                                } else {
                                    this.checkbox_indeterminate.set_indeterminate();
                                }
                                cx.notify();
                            }))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .w(px(19.0))
                                    .h(px(19.0))
                                    .rounded(px(5.0))
                                    .bg(if indet_state.0 || indet_state.1 {
                                        pal.accent
                                    } else {
                                        pal.raised
                                    })
                                    .border_1()
                                    .border_color(if indet_state.0 || indet_state.1 {
                                        pal.accent
                                    } else {
                                        pal.border
                                    })
                                    .text_size(px(12.0))
                                    .text_color(pal.on_accent)
                                    .font_weight(FontWeight::BOLD)
                                    .child(if indet_state.1 {
                                        "—"
                                    } else if indet_state.0 {
                                        "✓"
                                    } else {
                                        ""
                                    }),
                            )
                            .child(label("Pilih semua (indeterminate)", 12.5, pal.muted))
                            .into_any_element(),
                    ]),
                ),
                card(
                    pal,
                    "Tooltip",
                    self.active_code_component.as_deref() == Some("Tooltip"),
                    self.code_btn(cx, pal, "Tooltip"),
                    col(vec![div()
                        .flex()
                        .flex_col()
                        .items_start()
                        .gap(px(4.0))
                        .when(self.tooltip_open, |el| {
                            el.child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .items_start()
                                    .child(
                                        div()
                                            .px(px(10.0))
                                            .py(px(5.0))
                                            .rounded(px(6.0))
                                            .bg(pal.hover)
                                            .border_1()
                                            .border_color(pal.accent)
                                            .text_size(px(11.5))
                                            .text_color(pal.fg)
                                            .font_family(UI_FONT)
                                            .child(self.tooltip.text.clone()),
                                    )
                                    .child(
                                        div()
                                            .ml(px(14.0))
                                            .text_size(px(10.0))
                                            .text_color(pal.accent)
                                            .child("▾"),
                                    ),
                            )
                        })
                        .child(self.btn(
                            cx,
                            "btn-tooltip",
                            if self.tooltip_open {
                                "💾 Simpan (tutup tip)".into()
                            } else {
                                "💾 Simpan (buka tip)".into()
                            },
                            pal.raised,
                            pal.fg,
                            |this, _cx| {
                                this.tooltip_open = !this.tooltip_open;
                                this.status = format!("Tooltip: {}", this.tooltip.text);
                            },
                        ))
                        .into_any_element()]),
                ),
            ],
        )
    }
}

impl ShowcaseView {
    fn section_navigasi(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.pal();
        let active_tab = self.tab_bar.active_tab().cloned();
        let mut tabs: Vec<AnyElement> = self
            .tab_bar
            .tabs
            .iter()
            .enumerate()
            .map(|(index, tab)| {
                let active = index == self.tab_bar.active;
                div()
                    .id(SharedString::from(format!("tab-{index}")))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(5.0))
                    .px(px(8.0))
                    .py(px(5.0))
                    .rounded(px(7.0))
                    .bg(if active { pal.accent_bg } else { pal.raised })
                    .border_1()
                    .border_color(if active { pal.accent } else { pal.border })
                    .text_size(px(11.5))
                    .text_color(if active { pal.fg } else { pal.muted })
                    .font_family(UI_FONT)
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _e, _w, cx| {
                        this.activate_tab(index);
                        cx.notify();
                    }))
                    .when(tab.dirty, |el| el.child(dot(pal.warning, 6.0)))
                    .child(tab.title.clone())
                    .when(tab.closable, |el| {
                        el.child(
                            div()
                                .id(SharedString::from(format!("tab-close-{index}")))
                                .px(px(2.0))
                                .text_color(pal.faint)
                                .hover(|s| s.text_color(pal.danger))
                                .on_click(cx.listener(move |this, _e, _w, cx| {
                                    cx.stop_propagation();
                                    if this.tab_bar.tabs.len() > 1 {
                                        this.save_active_tab_doc();
                                        let removed = this.tab_bar.tabs[index].title.clone();
                                        if this.tab_bar.close(index) {
                                            this.tab_docs.remove(index);
                                            if removed == "contoh.rs" {
                                                this.active_code_component = None;
                                            }
                                            this.load_active_tab_doc();
                                            this.status = format!("Tab {removed} ditutup");
                                        }
                                    } else {
                                        this.status = "Minimal 1 tab tetap terbuka".into();
                                    }
                                    cx.notify();
                                }))
                                .child("×"),
                        )
                    })
                    .into_any_element()
            })
            .collect();
        tabs.push(self.small_btn(cx, "tab-add", "+".into(), false, |this, _| {
            let next_num = this.tab_bar.tabs.len() + 1;
            let title = format!("baru_{next_num}.rs");
            this.save_active_tab_doc();
            this.tab_docs.push(TabDocument {
                text: format!("// Berkas {title}\nfn contoh_{next_num}() -> &'static str {{\n    \"Nyawit\"\n}}\n"),
                language: Language::Rust,
            });
            this.tab_bar.add(Tab::new(title.clone()));
            this.load_active_tab_doc();
            this.status = format!("Tab {title} ditambahkan");
        }));

        let list_rows: Vec<AnyElement> = self
            .list
            .items
            .iter()
            .enumerate()
            .map(|(index, item)| {
                let highlighted = self.list.highlighted == Some(index);
                div()
                    .id(SharedString::from(format!("list-{index}")))
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .px(px(10.0))
                    .py(px(6.0))
                    .rounded(px(6.0))
                    .bg(if highlighted {
                        pal.accent_bg
                    } else {
                        pal.panel
                    })
                    .text_size(px(12.0))
                    .text_color(if highlighted { pal.fg } else { pal.muted })
                    .font_family(MONO_FONT)
                    .cursor_pointer()
                    .hover(|style| style.bg(pal.hover))
                    .on_click(cx.listener(move |this, _e, _w, cx| {
                        this.list.select(index);
                        this.status = format!("List: {}", this.list.items[index].label);
                        cx.notify();
                    }))
                    .child(row(vec![
                        label(if item.selected { "●" } else { "▣" }, 11.0, pal.accent),
                        label(
                            item.label.clone(),
                            12.0,
                            if highlighted { pal.fg } else { pal.muted },
                        ),
                    ]))
                    .when_some(item.detail.clone(), |el, detail| {
                        el.child(label(detail, 10.5, pal.faint))
                    })
                    .into_any_element()
            })
            .collect();

        let crumbs_len = self.breadcrumb.items.len();
        let mut crumbs: Vec<AnyElement> = self
            .breadcrumb
            .items
            .iter()
            .enumerate()
            .flat_map(|(index, item)| {
                let last = index + 1 == crumbs_len;
                let mut els = vec![div()
                    .id(SharedString::from(format!("crumb-{index}")))
                    .px(px(4.0))
                    .py(px(2.0))
                    .rounded(px(4.0))
                    .text_size(px(12.0))
                    .text_color(if last { pal.fg } else { pal.info })
                    .font_family(UI_FONT)
                    .font_weight(if last {
                        FontWeight::SEMIBOLD
                    } else {
                        FontWeight::NORMAL
                    })
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _e, _w, cx| {
                        if this.breadcrumb.navigate_to(index) {
                            this.status = format!("Breadcrumb: {}", this.breadcrumb.path_text());
                        }
                        cx.notify();
                    }))
                    .child(item.label.clone())
                    .into_any_element()];
                if !last {
                    els.push(label("›", 12.0, pal.faint));
                }
                els
            })
            .collect();
        if crumbs_len < 4 {
            crumbs.push(
                self.small_btn(cx, "crumb-reset", "↺".into(), false, |this, _| {
                    this.breadcrumb =
                        Breadcrumb::from_labels(["nyawit-dev", "nyawit-editor", "crates", "gpui"]);
                    this.status = "Breadcrumb dipulihkan".into();
                }),
            );
        }

        let page_items: Vec<AnyElement> = self
            .pagination
            .page_numbers()
            .into_iter()
            .enumerate()
            .map(|(slot, item)| match item {
                PaginationItem::Page(page) => {
                    let active = page == self.pagination.page;
                    div()
                        .id(SharedString::from(format!("page-{page}")))
                        .flex()
                        .items_center()
                        .justify_center()
                        .w(px(28.0))
                        .h(px(28.0))
                        .rounded(px(7.0))
                        .bg(if active { pal.accent } else { pal.raised })
                        .border_1()
                        .border_color(pal.border)
                        .text_size(px(12.0))
                        .text_color(if active { pal.on_accent } else { pal.muted })
                        .font_family(UI_FONT)
                        .font_weight(FontWeight::SEMIBOLD)
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _e, _w, cx| {
                            this.pagination.set_page(page);
                            this.status = format!(
                                "Halaman {} / {}",
                                this.pagination.page, this.pagination.total_pages
                            );
                            cx.notify();
                        }))
                        .child(page.to_string())
                        .into_any_element()
                }
                PaginationItem::Ellipsis => div()
                    .id(SharedString::from(format!("page-ellipsis-{slot}")))
                    .px(px(4.0))
                    .text_size(px(12.0))
                    .text_color(pal.faint)
                    .child("…")
                    .into_any_element(),
            })
            .collect();

        let segments: Vec<AnyElement> = self
            .segmented
            .segments
            .iter()
            .enumerate()
            .map(|(index, segment)| {
                let selected = self.segmented.selected == Some(index);
                div()
                    .id(SharedString::from(format!("segment-{index}")))
                    .flex_1()
                    .flex()
                    .items_center()
                    .justify_center()
                    .py(px(6.0))
                    .rounded(px(6.0))
                    .bg(if selected { pal.accent } else { pal.panel })
                    .text_size(px(12.5))
                    .text_color(if selected { pal.on_accent } else { pal.muted })
                    .font_family(UI_FONT)
                    .font_weight(FontWeight::SEMIBOLD)
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _e, _w, cx| {
                        this.segmented.select(index);
                        this.status =
                            format!("Segmented: {}", this.segmented.segments[index].label);
                        cx.notify();
                    }))
                    .child(segment.label.clone())
                    .into_any_element()
            })
            .collect();

        let tree_rows: Vec<AnyElement> = self
            .tree
            .visible_entries()
            .into_iter()
            .enumerate()
            .map(|(row_index, (depth, node))| {
                let is_dir = !node.children.is_empty();
                let prefix = if is_dir {
                    if node.expanded {
                        "▾ 📁 "
                    } else {
                        "▸ 📁 "
                    }
                } else {
                    "  📄 "
                };
                let label_text = format!("{prefix}{}", node.label);
                div()
                    .id(SharedString::from(format!("tree-{row_index}")))
                    .flex()
                    .flex_row()
                    .px(px(8.0 + depth as f32 * 16.0))
                    .py(px(4.0))
                    .rounded(px(5.0))
                    .text_size(px(12.0))
                    .text_color(if is_dir { pal.fg } else { pal.muted })
                    .font_family(MONO_FONT)
                    .cursor_pointer()
                    .hover(|style| style.bg(pal.hover))
                    .on_click(cx.listener(move |this, _e, _w, cx| {
                        if let Some(expanded) = this.tree.toggle_visible_at(row_index) {
                            this.status = format!(
                                "TreeView: folder {}",
                                if expanded { "dibuka" } else { "ditutup" }
                            );
                        } else {
                            this.status = "TreeView: berkas dipilih".into();
                        }
                        cx.notify();
                    }))
                    .child(label_text)
                    .into_any_element()
            })
            .collect();

        let scroll_track = 76.0f32;
        let thumb_h = self.scrollbar.thumb_size(scroll_track).max(14.0);
        let thumb_y = self.scrollbar.thumb_offset(scroll_track);

        section(
            pal,
            "Navigasi",
            vec![
                card(
                    pal,
                    "Tab",
                    self.active_code_component.as_deref() == Some("Tab"),
                    self.code_btn(cx, pal, "Tab"),
                    row(vec![
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(7.0))
                            .px(px(12.0))
                            .py(px(7.0))
                            .rounded(px(7.0))
                            .bg(pal.accent_bg)
                            .border_1()
                            .border_color(pal.accent)
                            .text_size(px(12.5))
                            .text_color(pal.fg)
                            .font_family(UI_FONT)
                            .when(active_tab.as_ref().is_some_and(|t| t.dirty), |el| {
                                el.child(dot(pal.warning, 7.0))
                            })
                            .child(format!(
                                "{}  ×",
                                active_tab
                                    .as_ref()
                                    .map_or("main.rs", |tab| tab.title.as_str())
                            ))
                            .into_any_element(),
                        self.small_btn(cx, "tab-dirty-toggle", "Dirty".into(), false, |this, _| {
                            if let Some(tab) = this.tab_bar.tabs.get_mut(this.tab_bar.active) {
                                tab.dirty = !tab.dirty;
                            }
                        }),
                    ]),
                ),
                card(
                    pal,
                    "TabBar",
                    self.active_code_component.as_deref() == Some("TabBar"),
                    self.code_btn(cx, pal, "TabBar"),
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(5.0))
                        .overflow_hidden()
                        .children(tabs)
                        .into_any_element(),
                ),
                card(
                    pal,
                    "List",
                    self.active_code_component.as_deref() == Some("List"),
                    self.code_btn(cx, pal, "List"),
                    col(vec![
                        col(list_rows),
                        row(vec![
                            self.small_btn(
                                cx,
                                "list-prev",
                                "↑ Sebelumnya".into(),
                                false,
                                |this, _| {
                                    if let Some(idx) = this.list.highlight_previous() {
                                        this.list.select(idx);
                                        this.status =
                                            format!("List: {}", this.list.items[idx].label);
                                    }
                                },
                            ),
                            self.small_btn(
                                cx,
                                "list-next",
                                "↓ Berikutnya".into(),
                                false,
                                |this, _| {
                                    if let Some(idx) = this.list.highlight_next() {
                                        this.list.select(idx);
                                        this.status =
                                            format!("List: {}", this.list.items[idx].label);
                                    }
                                },
                            ),
                        ]),
                    ]),
                ),
                card(
                    pal,
                    "TreeView",
                    self.active_code_component.as_deref() == Some("TreeView"),
                    self.code_btn(cx, pal, "TreeView"),
                    col(tree_rows),
                ),
                card(
                    pal,
                    "Scrollbar",
                    self.active_code_component.as_deref() == Some("Scrollbar"),
                    self.code_btn(cx, pal, "Scrollbar"),
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .w_full()
                        .gap(px(12.0))
                        .child(
                            div()
                                .flex_1()
                                .child(col(vec![
                                    label("Isi yang bisa digulir", 12.5, pal.muted),
                                    label(
                                        format!("Posisi {:.0}%", self.scrollbar.position * 100.0),
                                        12.0,
                                        pal.faint,
                                    ),
                                    row(vec![
                                        self.small_btn(
                                            cx,
                                            "scroll-up",
                                            "▲".into(),
                                            false,
                                            |this, _| {
                                                this.scrollbar.scroll_by(-0.25);
                                            },
                                        ),
                                        self.small_btn(
                                            cx,
                                            "scroll-down",
                                            "▼".into(),
                                            false,
                                            |this, _| {
                                                this.scrollbar.scroll_by(0.25);
                                            },
                                        ),
                                    ]),
                                ]))
                                .into_any_element(),
                        )
                        .child(
                            div()
                                .relative()
                                .flex_none()
                                .w(px(10.0))
                                .h(px(scroll_track))
                                .rounded(px(999.0))
                                .bg(pal.raised)
                                .child(
                                    div()
                                        .absolute()
                                        .left(px(0.0))
                                        .top(px(thumb_y))
                                        .w(px(10.0))
                                        .h(px(thumb_h))
                                        .rounded(px(999.0))
                                        .bg(pal.accent)
                                        .into_any_element(),
                                )
                                .into_any_element(),
                        )
                        .into_any_element(),
                ),
                card(
                    pal,
                    "Breadcrumb",
                    self.active_code_component.as_deref() == Some("Breadcrumb"),
                    self.code_btn(cx, pal, "Breadcrumb"),
                    row(crumbs),
                ),
                card(
                    pal,
                    "Pagination",
                    self.active_code_component.as_deref() == Some("Pagination"),
                    self.code_btn(cx, pal, "Pagination"),
                    row({
                        let mut items = vec![self.small_btn(
                            cx,
                            "page-prev",
                            "‹".into(),
                            false,
                            |this, _cx| {
                                this.pagination.previous_page();
                                this.status = format!(
                                    "Halaman {} / {}",
                                    this.pagination.page, this.pagination.total_pages
                                );
                            },
                        )];
                        items.extend(page_items);
                        items.push(self.small_btn(
                            cx,
                            "page-next",
                            "›".into(),
                            false,
                            |this, _cx| {
                                this.pagination.next_page();
                                this.status = format!(
                                    "Halaman {} / {}",
                                    this.pagination.page, this.pagination.total_pages
                                );
                            },
                        ));
                        items
                    }),
                ),
                card(
                    pal,
                    "SegmentedControl",
                    self.active_code_component.as_deref() == Some("SegmentedControl"),
                    self.code_btn(cx, pal, "SegmentedControl"),
                    div()
                        .flex()
                        .flex_row()
                        .w_full()
                        .gap(px(3.0))
                        .p(px(3.0))
                        .rounded(px(8.0))
                        .bg(pal.raised)
                        .border_1()
                        .border_color(pal.border)
                        .children(segments)
                        .into_any_element(),
                ),
            ],
        )
    }

    fn render_menu(
        &self,
        cx: &mut Context<Self>,
        menu: &Dropdown,
        id_prefix: &str,
        is_dropdown: bool,
    ) -> AnyElement {
        let pal = self.pal();
        let items: Vec<AnyElement> = menu
            .items
            .iter()
            .enumerate()
            .map(|(index, item)| {
                if item.separator {
                    return div()
                        .h(px(1.0))
                        .mx(px(8.0))
                        .my(px(4.0))
                        .bg(pal.border)
                        .into_any_element();
                }
                let highlighted = index == menu.highlighted;
                let prefix = match item.checked {
                    Some(true) => "✓ ",
                    Some(false) => "  ",
                    None => "",
                };
                let mut row_el = div()
                    .id(SharedString::from(format!("{id_prefix}-{index}")))
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .px(px(10.0))
                    .py(px(6.0))
                    .rounded(px(6.0))
                    .bg(if highlighted && !item.disabled {
                        pal.accent_bg
                    } else {
                        pal.raised
                    })
                    .text_size(px(12.5))
                    .text_color(if item.disabled { pal.faint } else { pal.fg })
                    .font_family(UI_FONT)
                    .child(format!("{prefix}{}", item.label))
                    .child(label(
                        item.shortcut.clone().unwrap_or_default(),
                        11.0,
                        pal.faint,
                    ));
                if !item.disabled {
                    row_el = row_el
                        .cursor_pointer()
                        .hover(|style| style.bg(pal.hover))
                        .on_click(cx.listener(move |this, _e, _w, cx| {
                            let target = if is_dropdown {
                                &mut this.dropdown
                            } else {
                                &mut this.context_menu
                            };
                            target.highlighted = index;
                            if let Some(checked) = target.items[index].checked {
                                target.items[index].checked = Some(!checked);
                            }
                            if is_dropdown {
                                target.dismiss();
                            }
                            this.status = format!("Menu: {}", target.items[index].label);
                            cx.notify();
                        }));
                }
                row_el.into_any_element()
            })
            .collect();
        div()
            .flex()
            .flex_col()
            .gap(px(2.0))
            .w_full()
            .p(px(5.0))
            .rounded(px(9.0))
            .bg(pal.raised)
            .border_1()
            .border_color(pal.border)
            .children(items)
            .into_any_element()
    }

    fn section_overlay(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.pal();
        let theme = self.theme.clone();
        let dropdown_open = self.dropdown.open;
        let banner = if self.banner.dismissed {
            col(vec![
                label("Banner ditutup.", 12.5, pal.muted),
                self.btn(
                    cx,
                    "banner-restore",
                    "Tampilkan lagi".into(),
                    pal.raised,
                    pal.fg,
                    |this, _cx| this.banner.dismissed = false,
                ),
            ])
        } else {
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .w_full()
                .px(px(12.0))
                .py(px(9.0))
                .rounded(px(8.0))
                .bg(pal.accent_bg)
                .border_1()
                .border_color(pal.accent)
                .child(label(format!("🌿 {}", self.banner.message), 12.5, pal.fg))
                .child(
                    div()
                        .id("banner-close")
                        .px(px(6.0))
                        .text_size(px(13.0))
                        .text_color(pal.muted)
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _e, _w, cx| {
                            this.banner.dismiss();
                            this.status = "Banner ditutup".into();
                            cx.notify();
                        }))
                        .child("×"),
                )
                .into_any_element()
        };

        let notification = if self.notification_visible {
            div()
                .flex()
                .flex_row()
                .items_start()
                .justify_between()
                .w_full()
                .gap(px(10.0))
                .p(px(12.0))
                .rounded(px(9.0))
                .bg(pal.raised)
                .border_1()
                .border_color(pal.border)
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .flex_1()
                        .gap(px(10.0))
                        .child(dot(pal.accent, 10.0))
                        .child(col(vec![
                            bold_label(self.notification.title.clone(), 13.0, pal.fg),
                            label(self.notification.body.clone(), 12.0, pal.muted),
                        ]))
                        .into_any_element(),
                )
                .child(
                    div()
                        .id("notification-close")
                        .px(px(4.0))
                        .text_size(px(13.0))
                        .text_color(pal.muted)
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _e, _w, cx| {
                            this.notification_visible = false;
                            this.status = "Notifikasi ditutup".into();
                            cx.notify();
                        }))
                        .child("×"),
                )
                .into_any_element()
        } else {
            self.btn(
                cx,
                "notification-restore",
                "Tampilkan notifikasi".into(),
                pal.raised,
                pal.fg,
                |this, _cx| this.notification_visible = true,
            )
        };

        let callout_color = pal.tone(self.callout.tone, &theme);

        section(
            pal,
            "Overlay",
            vec![
                card(
                    pal,
                    "Dropdown",
                    self.active_code_component.as_deref() == Some("Dropdown"),
                    self.code_btn(cx, pal, "Dropdown"),
                    col({
                        let mut items = vec![self.btn(
                            cx,
                            "dropdown-toggle",
                            if dropdown_open {
                                "Berkas  ▴".into()
                            } else {
                                "Berkas  ▾".into()
                            },
                            pal.raised,
                            pal.fg,
                            |this, _cx| {
                                if this.dropdown.open {
                                    this.dropdown.dismiss();
                                } else {
                                    this.dropdown.show();
                                }
                            },
                        )];
                        if dropdown_open {
                            items.push(self.render_menu(cx, &self.dropdown, "dropdown-item", true));
                        }
                        items
                    }),
                ),
                card(
                    pal,
                    "ContextMenu",
                    self.active_code_component.as_deref() == Some("ContextMenu"),
                    self.code_btn(cx, pal, "ContextMenu"),
                    self.render_menu(cx, &self.context_menu, "context-item", false),
                ),
                card(
                    pal,
                    "Popover",
                    self.active_code_component.as_deref() == Some("Popover"),
                    self.code_btn(cx, pal, "Popover"),
                    col({
                        let mut els = vec![self.small_btn(
                            cx,
                            "popover-toggle",
                            if self.popover.open {
                                "Tutup popover".into()
                            } else {
                                "Buka popover".into()
                            },
                            self.popover.open,
                            |this, _| {
                                this.popover.open = !this.popover.open;
                            },
                        )];
                        if self.popover.open {
                            els.push(
                                div()
                                    .p(px(12.0))
                                    .rounded(px(9.0))
                                    .bg(pal.raised)
                                    .border_1()
                                    .border_color(pal.border)
                                    .child(col(vec![
                                        bold_label(
                                            self.popover.title.clone().unwrap_or_default(),
                                            13.0,
                                            pal.fg,
                                        ),
                                        label(self.popover.body.clone(), 12.0, pal.muted),
                                    ]))
                                    .into_any_element(),
                            );
                        }
                        els
                    }),
                ),
                card(
                    pal,
                    "Modal",
                    self.active_code_component.as_deref() == Some("Modal"),
                    self.code_btn(cx, pal, "Modal"),
                    col(vec![
                        label("Dialog di tengah jendela + backdrop.", 12.5, pal.muted),
                        self.btn(
                            cx,
                            "modal-open",
                            "Buka modal".into(),
                            pal.accent,
                            pal.on_accent,
                            |this, _cx| {
                                this.modal.open = true;
                                this.status = "Modal dibuka (Esc untuk tutup)".into();
                            },
                        ),
                    ]),
                ),
                card(
                    pal,
                    "Notification",
                    self.active_code_component.as_deref() == Some("Notification"),
                    self.code_btn(cx, pal, "Notification"),
                    notification,
                ),
                card(
                    pal,
                    "Banner",
                    self.active_code_component.as_deref() == Some("Banner"),
                    self.code_btn(cx, pal, "Banner"),
                    banner,
                ),
                card(
                    pal,
                    "Callout",
                    self.active_code_component.as_deref() == Some("Callout"),
                    self.code_btn(cx, pal, "Callout"),
                    col(vec![
                        div()
                            .flex()
                            .flex_row()
                            .gap(px(10.0))
                            .p(px(12.0))
                            .rounded(px(8.0))
                            .bg(pal.accent_bg)
                            .border_l_2()
                            .border_color(callout_color)
                            .child(label("💡", 14.0, callout_color))
                            .child(col(vec![
                                bold_label(
                                    self.callout.title.clone().unwrap_or_else(|| "Info".into()),
                                    12.5,
                                    pal.fg,
                                ),
                                label(self.callout.body.clone(), 12.0, pal.muted),
                            ]))
                            .into_any_element(),
                        row(vec![self.small_btn(
                            cx,
                            "callout-tone",
                            "Ganti nada".into(),
                            false,
                            |this, _| {
                                this.callout.tone = match this.callout.tone {
                                    Tone::Accent => Tone::Warning,
                                    Tone::Warning => Tone::Danger,
                                    Tone::Danger => Tone::Success,
                                    _ => Tone::Accent,
                                };
                            },
                        )]),
                    ]),
                ),
            ],
        )
    }
}

impl ShowcaseView {
    fn section_data(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.pal();
        let header_cells: Vec<AnyElement> = self
            .table
            .headers
            .iter()
            .enumerate()
            .map(|(index, header)| {
                let sorted = self.table.sort_column == Some(index);
                div()
                    .id(SharedString::from(format!("table-head-{index}")))
                    .flex_1()
                    .px(px(10.0))
                    .py(px(7.0))
                    .text_size(px(11.5))
                    .text_color(if sorted { pal.accent } else { pal.muted })
                    .font_family(UI_FONT)
                    .font_weight(FontWeight::BOLD)
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _e, _w, cx| {
                        this.table.sort_by(index);
                        this.status = format!("DataTable diurutkan menurut kolom {index}");
                        cx.notify();
                    }))
                    .child(format!(
                        "{header}{}",
                        if sorted {
                            if self.table.ascending {
                                " ↑"
                            } else {
                                " ↓"
                            }
                        } else {
                            ""
                        }
                    ))
                    .into_any_element()
            })
            .collect();
        let mut table_rows = vec![div()
            .flex()
            .flex_row()
            .bg(pal.raised)
            .border_b_1()
            .border_color(pal.border)
            .children(header_cells)
            .into_any_element()];
        for (row_index, row_cells) in self.table.rows.iter().enumerate() {
            let selected = self.table_selected_row == Some(row_index);
            table_rows.push(
                div()
                    .id(SharedString::from(format!("table-row-{row_index}")))
                    .flex()
                    .flex_row()
                    .bg(if selected {
                        pal.accent_bg
                    } else if row_index % 2 == 0 {
                        pal.panel
                    } else {
                        pal.raised
                    })
                    .cursor_pointer()
                    .hover(|style| style.bg(pal.hover))
                    .on_click(cx.listener(move |this, _e, _w, cx| {
                        this.table_selected_row = Some(row_index);
                        this.status = format!("DataTable: {}", this.table.rows[row_index][0]);
                        cx.notify();
                    }))
                    .children(
                        row_cells
                            .iter()
                            .map(|cell| {
                                div()
                                    .flex_1()
                                    .px(px(10.0))
                                    .py(px(6.0))
                                    .text_size(px(12.5))
                                    .text_color(pal.fg)
                                    .font_family(UI_FONT)
                                    .child(cell.clone())
                                    .into_any_element()
                            })
                            .collect::<Vec<_>>(),
                    )
                    .into_any_element(),
            );
        }

        let field_focused = self.target == FocusTarget::TextField;
        let field_display = self.text_field.display();
        let field_text = if self.text_field.value.is_empty() {
            field_display
        } else {
            format!("{field_display}{}", if field_focused { "▏" } else { "" })
        };

        let progress_fraction = if self.progress.indeterminate {
            0.4
        } else {
            self.progress.fraction()
        };
        let slider_fraction = self.slider.fraction();

        let radio_rows: Vec<AnyElement> = self
            .radio
            .options
            .iter()
            .enumerate()
            .map(|(index, option)| {
                let selected = self.radio.selected == Some(index);
                div()
                    .id(SharedString::from(format!("radio-{index}")))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(9.0))
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _e, _w, cx| {
                        this.radio.select(index);
                        this.status = format!("Radio: {}", this.radio.options[index].label);
                        cx.notify();
                    }))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .w(px(18.0))
                            .h(px(18.0))
                            .rounded(px(999.0))
                            .bg(pal.raised)
                            .border_1()
                            .border_color(if selected { pal.accent } else { pal.border })
                            .when(selected, |el| el.child(dot(pal.accent, 9.0))),
                    )
                    .child(label(option.label.clone(), 13.0, pal.fg))
                    .into_any_element()
            })
            .collect();

        let accordion_rows: Vec<AnyElement> = self
            .accordion
            .items
            .iter()
            .enumerate()
            .flat_map(|(index, item)| {
                let mut rows = vec![div()
                    .id(SharedString::from(format!("accordion-{index}")))
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .px(px(12.0))
                    .py(px(8.0))
                    .rounded(px(7.0))
                    .bg(pal.raised)
                    .border_1()
                    .border_color(pal.border)
                    .text_size(px(12.5))
                    .text_color(pal.fg)
                    .font_family(UI_FONT)
                    .font_weight(FontWeight::SEMIBOLD)
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _e, _w, cx| {
                        this.accordion.toggle(index);
                        cx.notify();
                    }))
                    .child(item.title.clone())
                    .child(label(
                        if item.expanded { "▴" } else { "▾" },
                        12.0,
                        pal.muted,
                    ))
                    .into_any_element()];
                if item.expanded {
                    rows.push(
                        div()
                            .px(px(12.0))
                            .py(px(6.0))
                            .text_size(px(12.0))
                            .text_color(pal.muted)
                            .font_family(UI_FONT)
                            .child(item.body.clone())
                            .into_any_element(),
                    );
                }
                rows
            })
            .collect();

        let splitter_first = self.splitter.first_size(296.0);
        let active_spinner_dot = ((self.spinner.fraction() * 8.0).floor() as usize) % 8;

        section(
            pal,
            "Data & Masukan",
            vec![
                card(
                    pal,
                    "DataTable",
                    self.active_code_component.as_deref() == Some("DataTable"),
                    self.code_btn(cx, pal, "DataTable"),
                    div()
                        .flex()
                        .flex_col()
                        .rounded(px(8.0))
                        .overflow_hidden()
                        .border_1()
                        .border_color(pal.border)
                        .children(table_rows)
                        .into_any_element(),
                ),
                card(
                    pal,
                    "TextField",
                    self.active_code_component.as_deref() == Some("TextField"),
                    self.code_btn(cx, pal, "TextField"),
                    col(vec![
                        div()
                            .id("text-field-main")
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .h(px(34.0))
                            .px(px(11.0))
                            .rounded(px(7.0))
                            .bg(pal.bg)
                            .border_1()
                            .border_color(if field_focused {
                                pal.accent
                            } else {
                                pal.border
                            })
                            .text_size(px(13.0))
                            .text_color(if self.text_field.value.is_empty() {
                                pal.faint
                            } else {
                                pal.fg
                            })
                            .font_family(UI_FONT)
                            .cursor_text()
                            .on_click(cx.listener(|this, _e, _w, cx| {
                                this.target = FocusTarget::TextField;
                                this.status = "TextField fokus — ketik sekarang".into();
                                cx.notify();
                            }))
                            .child(field_text)
                            .child(row(vec![
                                self.small_btn(
                                    cx,
                                    "tf-secret",
                                    if self.text_field.secret {
                                        "Sandi"
                                    } else {
                                        "Teks"
                                    }
                                    .into(),
                                    self.text_field.secret,
                                    |this, _| {
                                        this.text_field.toggle_secret();
                                    },
                                ),
                                self.small_btn(cx, "tf-clear", "×".into(), false, |this, _| {
                                    this.text_field.clear();
                                }),
                            ]))
                            .into_any_element(),
                        label("Klik untuk ketik; Enter/Esc selesai.", 11.5, pal.faint),
                    ]),
                ),
                card(
                    pal,
                    "ProgressBar",
                    self.active_code_component.as_deref() == Some("ProgressBar"),
                    self.code_btn(cx, pal, "ProgressBar"),
                    col(vec![
                        row(vec![
                            bold_label("Mengunduh tema", 12.5, pal.fg),
                            label(
                                if self.progress.indeterminate {
                                    "tak tentu".into()
                                } else {
                                    self.progress.percent_text()
                                },
                                12.0,
                                pal.muted,
                            ),
                        ]),
                        div()
                            .flex()
                            .flex_row()
                            .w_full()
                            .h(px(9.0))
                            .rounded(px(999.0))
                            .bg(pal.raised)
                            .overflow_hidden()
                            .child(
                                div()
                                    .h_full()
                                    .w(px(CARD_INNER_WIDTH * progress_fraction))
                                    .rounded(px(999.0))
                                    .bg(pal.accent)
                                    .into_any_element(),
                            )
                            .into_any_element(),
                        row(vec![
                            self.small_btn(
                                cx,
                                "progress-minus",
                                "−10%".into(),
                                false,
                                |this, _| {
                                    this.progress.indeterminate = false;
                                    this.progress.advance(-0.1);
                                },
                            ),
                            self.small_btn(cx, "progress-plus", "+10%".into(), false, |this, _| {
                                this.progress.indeterminate = false;
                                this.progress.advance(0.1);
                            }),
                            self.small_btn(
                                cx,
                                "progress-indet",
                                "Tak tentu".into(),
                                self.progress.indeterminate,
                                |this, _| {
                                    this.progress.indeterminate = !this.progress.indeterminate;
                                },
                            ),
                        ]),
                    ]),
                ),
                card(
                    pal,
                    "Spinner",
                    self.active_code_component.as_deref() == Some("Spinner"),
                    self.code_btn(cx, pal, "Spinner"),
                    row(vec![
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(4.0))
                            .children((0..8).map(|index| {
                                let distance = (index + 8 - active_spinner_dot) % 8;
                                let opacity = if self.spinner.running {
                                    1.0 - (distance as f32 / 8.0) * 0.85
                                } else {
                                    0.35
                                };
                                div()
                                    .w(px(7.0))
                                    .h(px(7.0))
                                    .rounded(px(999.0))
                                    .bg(pal.accent)
                                    .opacity(opacity)
                                    .into_any_element()
                            }))
                            .into_any_element(),
                        label(
                            if self.spinner.running {
                                "Berputar…"
                            } else {
                                "Dijeda"
                            },
                            12.5,
                            pal.muted,
                        ),
                        self.small_btn(
                            cx,
                            "spinner-toggle",
                            if self.spinner.running {
                                "Jeda"
                            } else {
                                "Putar"
                            }
                            .into(),
                            self.spinner.running,
                            |this, cx| {
                                this.spinner.toggle();
                                if this.spinner.running {
                                    this.ensure_spinner_loop(cx);
                                }
                            },
                        ),
                    ]),
                ),
                card(
                    pal,
                    "Slider",
                    self.active_code_component.as_deref() == Some("Slider"),
                    self.code_btn(cx, pal, "Slider"),
                    col(vec![
                        row(vec![
                            bold_label("Kecerahan", 12.5, pal.fg),
                            label(self.slider.value_text(), 12.0, pal.muted),
                        ]),
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .w_full()
                            .h(px(20.0))
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .w_full()
                                    .h(px(6.0))
                                    .rounded(px(999.0))
                                    .bg(pal.raised)
                                    .child(
                                        div()
                                            .h_full()
                                            .w(px((CARD_INNER_WIDTH - 18.0) * slider_fraction))
                                            .rounded(px(999.0))
                                            .bg(pal.accent)
                                            .into_any_element(),
                                    )
                                    .child(
                                        div()
                                            .flex_none()
                                            .w(px(18.0))
                                            .h(px(18.0))
                                            .rounded(px(999.0))
                                            .bg(pal.fg)
                                            .border_1()
                                            .border_color(pal.accent)
                                            .into_any_element(),
                                    )
                                    .into_any_element(),
                            )
                            .into_any_element(),
                        row(vec![
                            self.small_btn(cx, "slider-min", "Min".into(), false, |this, _| {
                                this.slider.to_min();
                            }),
                            self.small_btn(cx, "slider-minus", "−5".into(), false, |this, _| {
                                this.slider.decrement();
                            }),
                            self.small_btn(cx, "slider-plus", "+5".into(), false, |this, _| {
                                this.slider.increment();
                            }),
                            self.small_btn(cx, "slider-max", "Max".into(), false, |this, _| {
                                this.slider.to_max();
                            }),
                        ]),
                    ]),
                ),
                card(
                    pal,
                    "RadioGroup",
                    self.active_code_component.as_deref() == Some("RadioGroup"),
                    self.code_btn(cx, pal, "RadioGroup"),
                    col(radio_rows),
                ),
                card(
                    pal,
                    "Accordion",
                    self.active_code_component.as_deref() == Some("Accordion"),
                    self.code_btn(cx, pal, "Accordion"),
                    col(accordion_rows),
                ),
                card(
                    pal,
                    "Splitter",
                    self.active_code_component.as_deref() == Some("Splitter"),
                    self.code_btn(cx, pal, "Splitter"),
                    col(vec![
                        div()
                            .flex()
                            .flex_row()
                            .h(px(64.0))
                            .rounded(px(8.0))
                            .overflow_hidden()
                            .border_1()
                            .border_color(pal.border)
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .w(px(splitter_first))
                                    .h_full()
                                    .bg(pal.accent_bg)
                                    .text_size(px(11.5))
                                    .text_color(pal.fg)
                                    .font_family(UI_FONT)
                                    .child(format!("{:.0}%", self.splitter.ratio * 100.0))
                                    .into_any_element(),
                            )
                            .child(
                                div()
                                    .id("splitter-handle")
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .w(px(12.0))
                                    .h_full()
                                    .bg(pal.hover)
                                    .text_size(px(11.0))
                                    .text_color(pal.muted)
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _e, _w, cx| {
                                        this.splitter.reset();
                                        this.status = "Splitter ke tengah (50%)".into();
                                        cx.notify();
                                    }))
                                    .child("⋮")
                                    .into_any_element(),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .h_full()
                                    .bg(pal.raised)
                                    .text_size(px(11.5))
                                    .text_color(pal.muted)
                                    .font_family(UI_FONT)
                                    .child("Panel kanan")
                                    .into_any_element(),
                            )
                            .into_any_element(),
                        row(vec![
                            self.small_btn(cx, "split-left", "◀".into(), false, |this, _| {
                                this.splitter.nudge(-0.1);
                            }),
                            self.small_btn(cx, "split-reset", "50%".into(), false, |this, _| {
                                this.splitter.reset();
                            }),
                            self.small_btn(cx, "split-right", "▶".into(), false, |this, _| {
                                this.splitter.nudge(0.1);
                            }),
                        ]),
                    ]),
                ),
                card(
                    pal,
                    "Thumbnail",
                    self.active_code_component.as_deref() == Some("Thumbnail"),
                    self.code_btn(cx, pal, "Thumbnail"),
                    col(vec![
                        div()
                            .id("thumb-card")
                            .flex()
                            .flex_col()
                            .items_center()
                            .justify_center()
                            .gap(px(2.0))
                            .h(px(84.0))
                            .rounded(px(8.0))
                            .bg(pal.accent_bg)
                            .border_1()
                            .border_color(if self.thumbnail.selected {
                                pal.accent
                            } else {
                                pal.border
                            })
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _e, _w, cx| {
                                let selected = this.thumbnail.toggle_selected();
                                this.status = if selected {
                                    "Thumbnail dipilih".into()
                                } else {
                                    "Thumbnail batal dipilih".into()
                                };
                                cx.notify();
                            }))
                            .child(label("☀", 20.0, pal.warning))
                            .child(label("▲ ▲", 22.0, pal.accent))
                            .into_any_element(),
                        row(vec![
                            label(
                                format!(
                                    "{} · {}×{}",
                                    self.thumbnail.image.src,
                                    self.thumbnail.image.width.unwrap_or(0),
                                    self.thumbnail.image.height.unwrap_or(0)
                                ),
                                11.5,
                                pal.faint,
                            ),
                            if self.thumbnail.selected {
                                pill("✓ Dipilih".into(), pal.accent, pal.accent_bg)
                            } else {
                                label("Klik pilih", 11.0, pal.muted)
                            },
                        ]),
                    ]),
                ),
                card(
                    pal,
                    "MarkdownPreview",
                    self.active_code_component.as_deref() == Some("MarkdownPreview"),
                    self.code_btn(cx, pal, "MarkdownPreview"),
                    col(self
                        .markdown
                        .blocks
                        .iter()
                        .map(|block| render_markdown_block(pal, block))
                        .collect()),
                ),
            ],
        )
    }

    fn section_kolab_diag(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.pal();
        let theme = self.theme.clone();

        let facepile_avatars: Vec<AnyElement> = self
            .facepile
            .visible_participants()
            .iter()
            .enumerate()
            .map(|(index, person)| {
                let color = match index % 3 {
                    0 => pal.accent,
                    1 => pal.info,
                    _ => pal.warning,
                };
                let el = avatar(pal, &person.initials(), color, 32.0);
                if index == 0 {
                    el
                } else {
                    div().ml(px(-9.0)).child(el).into_any_element()
                }
            })
            .collect();

        let overflow_pill = self.facepile.overflow_label().map(|label_text| {
            div()
                .ml(px(-9.0))
                .flex()
                .items_center()
                .justify_center()
                .w(px(32.0))
                .h(px(32.0))
                .rounded(px(999.0))
                .bg(pal.hover)
                .text_size(px(11.0))
                .text_color(pal.fg)
                .font_family(UI_FONT)
                .font_weight(FontWeight::BOLD)
                .child(label_text)
                .into_any_element()
        });

        let part_tone_color = pal.tone(self.participant.status_tone(), &theme);
        let ring_color = if self.participant.ring_visible() {
            pal.accent
        } else {
            pal.panel
        };

        let agent_messages: Vec<AnyElement> = self
            .agent_panel
            .active_thread()
            .map(|thread| {
                thread
                    .messages
                    .iter()
                    .rev()
                    .take(2)
                    .collect::<Vec<_>>()
                    .into_iter()
                    .rev()
                    .map(|msg| {
                        let color = if msg.role == AgentRole::User {
                            pal.fg
                        } else {
                            pal.accent
                        };
                        label(
                            format!("{}: {}", msg.role.label(), msg.content),
                            11.5,
                            color,
                        )
                    })
                    .collect()
            })
            .unwrap_or_default();

        let agent_focused = self.target == FocusTarget::AgentPrompt;
        let prompt_text = if self.agent_panel.prompt.value.is_empty() {
            self.agent_panel.prompt.placeholder.clone()
        } else {
            format!(
                "{}{}",
                self.agent_panel.prompt.value,
                if agent_focused { "▏" } else { "" }
            )
        };

        let platform = self.keybinding_platform;
        let kb_seq = KeybindingDisplay::parse("ctrl+k ctrl+s", platform)
            .map(|k| k.format())
            .unwrap_or_default();
        let kb_pal = KeybindingDisplay::parse("ctrl+shift+p", platform)
            .map(|k| k.format())
            .unwrap_or_default();

        let diag_summary = self.diagnostics.summary();
        let diag_indicator = DiagnosticIndicator::new(DiagnosticCounts {
            errors: diag_summary.errors,
            warnings: diag_summary.warnings,
            infos: diag_summary.infos,
            hints: diag_summary.hints,
        });

        let git_summary = GitStatusSummary::from_indicators(&self.git_items);

        section(
            pal,
            "Kolaborasi, Agen, Diagnostik & Git",
            vec![
                card(
                    pal,
                    "Facepile",
                    self.active_code_component.as_deref() == Some("Facepile"),
                    self.code_btn(cx, pal, "Facepile"),
                    col(vec![
                        row(vec![
                            div()
                                .flex()
                                .flex_row()
                                .children(facepile_avatars)
                                .children(overflow_pill)
                                .into_any_element(),
                            label(self.facepile.summary(), 12.0, pal.muted),
                        ]),
                        row(vec![
                            self.small_btn(cx, "fp-add", "+ Peserta".into(), false, |this, _| {
                                let idx = this.facepile.total() + 1;
                                this.facepile
                                    .add(ParticipantAvatar::new(format!("User {idx}"), idx));
                            }),
                            self.small_btn(cx, "fp-pop", "−".into(), false, |this, _| {
                                if this.facepile.participants.len() > 1 {
                                    this.facepile.participants.pop();
                                }
                            }),
                        ]),
                    ]),
                ),
                card(
                    pal,
                    "ParticipantAvatar",
                    self.active_code_component.as_deref() == Some("ParticipantAvatar"),
                    self.code_btn(cx, pal, "ParticipantAvatar"),
                    div()
                        .id("participant-card")
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(10.0))
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _e, _w, cx| {
                            this.participant.status = match this.participant.status {
                                PresenceStatus::Online => PresenceStatus::Away,
                                PresenceStatus::Away => PresenceStatus::Busy,
                                PresenceStatus::Busy => PresenceStatus::Offline,
                                PresenceStatus::Offline => PresenceStatus::Online,
                            };
                            this.participant.speaking =
                                this.participant.status == PresenceStatus::Online;
                            this.status = this.participant.accessibility_label();
                            cx.notify();
                        }))
                        .child(
                            div()
                                .relative()
                                .p(px(2.0))
                                .rounded(px(999.0))
                                .border_1()
                                .border_color(ring_color)
                                .child(avatar(pal, &self.participant.initials(), pal.accent, 38.0))
                                .child(
                                    div()
                                        .absolute()
                                        .right(px(0.0))
                                        .bottom(px(0.0))
                                        .w(px(12.0))
                                        .h(px(12.0))
                                        .rounded(px(999.0))
                                        .bg(part_tone_color)
                                        .border_1()
                                        .border_color(pal.panel)
                                        .into_any_element(),
                                ),
                        )
                        .child(col(vec![
                            bold_label(self.participant.name.clone(), 13.0, pal.fg),
                            label(
                                format!("{} · klik ubah status", self.participant.status.label()),
                                11.5,
                                pal.muted,
                            ),
                        ]))
                        .into_any_element(),
                ),
                card(
                    pal,
                    "AgentPanel",
                    self.active_code_component.as_deref() == Some("AgentPanel"),
                    self.code_btn(cx, pal, "AgentPanel"),
                    col(vec![
                        row(vec![
                            label("🤖", 14.0, pal.accent),
                            bold_label("Agen Nyawit", 12.5, pal.fg),
                            pill("siap".into(), pal.accent, pal.accent_bg),
                        ]),
                        div()
                            .p(px(9.0))
                            .rounded(px(8.0))
                            .bg(pal.raised)
                            .border_1()
                            .border_color(pal.border)
                            .child(col(agent_messages))
                            .into_any_element(),
                        div()
                            .id("agent-prompt-box")
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .px(px(10.0))
                            .py(px(6.0))
                            .rounded(px(8.0))
                            .bg(pal.bg)
                            .border_1()
                            .border_color(if agent_focused {
                                pal.accent
                            } else {
                                pal.border
                            })
                            .cursor_text()
                            .on_click(cx.listener(|this, _e, _w, cx| {
                                this.target = FocusTarget::AgentPrompt;
                                this.agent_panel.prompt.focused = true;
                                this.status = "AgentPanel fokus — ketik lalu Enter".into();
                                cx.notify();
                            }))
                            .child(label(
                                prompt_text,
                                12.0,
                                if self.agent_panel.prompt.value.is_empty() {
                                    pal.faint
                                } else {
                                    pal.fg
                                },
                            ))
                            .child(self.small_btn(
                                cx,
                                "agent-send",
                                "➤".into(),
                                false,
                                |this, _| {
                                    this.submit_agent_prompt();
                                },
                            ))
                            .into_any_element(),
                    ]),
                ),
                card(
                    pal,
                    "KeybindingDisplay",
                    self.active_code_component.as_deref() == Some("KeybindingDisplay"),
                    self.code_btn(cx, pal, "KeybindingDisplay"),
                    col(vec![
                        row(vec![
                            kbd(pal, &kb_seq),
                            label("simpan semua", 11.5, pal.muted),
                        ]),
                        row(vec![
                            kbd(pal, &kb_pal),
                            label("palet perintah", 11.5, pal.muted),
                        ]),
                        row(vec![
                            self.small_btn(
                                cx,
                                "kb-win",
                                "Win".into(),
                                platform == Platform::Windows,
                                |this, _| this.keybinding_platform = Platform::Windows,
                            ),
                            self.small_btn(
                                cx,
                                "kb-mac",
                                "macOS".into(),
                                platform == Platform::MacOs,
                                |this, _| this.keybinding_platform = Platform::MacOs,
                            ),
                            self.small_btn(
                                cx,
                                "kb-lin",
                                "Linux".into(),
                                platform == Platform::Linux,
                                |this, _| this.keybinding_platform = Platform::Linux,
                            ),
                        ]),
                    ]),
                ),
                card(
                    pal,
                    "DiagnosticIndicator",
                    self.active_code_component.as_deref() == Some("DiagnosticIndicator"),
                    self.code_btn(cx, pal, "DiagnosticIndicator"),
                    col(vec![
                        row(vec![
                            pill(
                                format!(
                                    "{} {} {}",
                                    DiagnosticSeverity::Error.symbol(),
                                    diag_indicator.counts.errors,
                                    DiagnosticSeverity::Error.label()
                                ),
                                pal.danger,
                                pal.raised,
                            ),
                            pill(
                                format!(
                                    "{} {} {}",
                                    DiagnosticSeverity::Warning.symbol(),
                                    diag_indicator.counts.warnings,
                                    DiagnosticSeverity::Warning.label()
                                ),
                                pal.warning,
                                pal.raised,
                            ),
                            pill(
                                format!(
                                    "{} {} {}",
                                    DiagnosticSeverity::Info.symbol(),
                                    diag_indicator.counts.infos,
                                    DiagnosticSeverity::Info.label()
                                ),
                                pal.info,
                                pal.raised,
                            ),
                        ]),
                        label(diag_indicator.counts.summary(), 11.5, pal.muted),
                    ]),
                ),
                card(
                    pal,
                    "GitStatusIndicator",
                    self.active_code_component.as_deref() == Some("GitStatusIndicator"),
                    self.code_btn(cx, pal, "GitStatusIndicator"),
                    col({
                        let mut rows: Vec<AnyElement> = self
                            .git_items
                            .iter()
                            .enumerate()
                            .map(|(index, item)| {
                                let tone_color = pal.tone(item.tone(), &theme);
                                div()
                                    .id(SharedString::from(format!("git-item-{index}")))
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .cursor_pointer()
                                    .on_click(cx.listener(move |this, _e, _w, cx| {
                                        this.git_items[index].staged =
                                            !this.git_items[index].staged;
                                        this.status = this.git_items[index].label();
                                        cx.notify();
                                    }))
                                    .child(row(vec![
                                        pill(
                                            item.status.letter().to_string(),
                                            tone_color,
                                            pal.raised,
                                        ),
                                        label(item.path.clone(), 12.0, pal.muted),
                                    ]))
                                    .child(label(
                                        item.diff_label().unwrap_or_else(|| {
                                            if item.staged {
                                                "staged".into()
                                            } else {
                                                String::new()
                                            }
                                        }),
                                        11.0,
                                        pal.accent,
                                    ))
                                    .into_any_element()
                            })
                            .collect();
                        rows.push(label(git_summary.summary(), 11.0, pal.faint));
                        rows
                    }),
                ),
                card(
                    pal,
                    "GitLogGraph",
                    self.active_code_component.as_deref() == Some("GitLogGraph"),
                    self.code_btn(cx, pal, "GitLogGraph"),
                    col(vec![{
                        // Grafik lane Log Git dari model library: lane
                        // berwarna per branch, siku merge, titik commit.
                        let contoh = [
                            (
                                "merge",
                                vec!["main", "fitur", "docs"],
                                "Merge branch 'fitur'",
                            ),
                            ("main", vec!["base"], "fix(ui): panel notifikasi"),
                            ("fitur", vec!["base"], "feat(ui): sidebar collection"),
                            ("docs", vec!["base"], "docs: checklist paritas"),
                            ("base", vec![], "chore: workspace awal"),
                        ];
                        let commits: Vec<GitGraphCommit> = contoh
                            .iter()
                            .enumerate()
                            .map(|(i, (id, parents, _))| {
                                let commit = GitGraphCommit::new(*id, parents.iter().copied());
                                if i == 0 {
                                    commit.head()
                                } else {
                                    commit
                                }
                            })
                            .collect();
                        let grafik = GitLogGraph::new(&commits);
                        let row_h = 24.0f32;
                        let mut els: Vec<AnyElement> = Vec::new();
                        for (i, row) in grafik.rows.iter().enumerate() {
                            let cy = i as f32 * row_h + row_h / 2.0;
                            let dot_x = grafik.style.lane_x(row.lane);
                            let mut bar = |x: f32, y: f32, w: f32, h: f32, color: usize| {
                                els.push(
                                    div()
                                        .absolute()
                                        .left(px(x))
                                        .top(px(y))
                                        .w(px(w))
                                        .h(px(h))
                                        .rounded(px(1.0))
                                        .bg(theme_color(git_lane_color(color, theme.is_dark)))
                                        .into_any_element(),
                                );
                            };
                            for seg in &row.passing {
                                bar(
                                    grafik.style.lane_x(seg.lane) - 1.0,
                                    cy - row_h / 2.0,
                                    2.0,
                                    row_h,
                                    seg.color,
                                );
                            }
                            for seg in &row.incoming {
                                let x = grafik.style.lane_x(seg.lane);
                                if seg.lane == row.lane {
                                    bar(x - 1.0, cy - row_h / 2.0, 2.0, row_h / 2.0, seg.color);
                                } else {
                                    bar(x - 1.0, cy - row_h / 2.0, 2.0, row_h / 2.0, seg.color);
                                    bar(dot_x.min(x), cy - 1.0, (x - dot_x).abs(), 2.0, seg.color);
                                }
                            }
                            for seg in &row.outgoing {
                                let x = grafik.style.lane_x(seg.lane);
                                if seg.lane == row.lane {
                                    bar(x - 1.0, cy, 2.0, row_h / 2.0, seg.color);
                                } else {
                                    bar(dot_x.min(x), cy - 1.0, (x - dot_x).abs(), 2.0, seg.color);
                                    bar(x - 1.0, cy, 2.0, row_h / 2.0, seg.color);
                                }
                            }
                            els.push(
                                div()
                                    .absolute()
                                    .left(px(dot_x - 4.0))
                                    .top(px(cy - 4.0))
                                    .w(px(8.0))
                                    .h(px(8.0))
                                    .rounded(px(999.0))
                                    .bg(theme_color(git_lane_color(row.color, theme.is_dark)))
                                    .border_2()
                                    .border_color(pal.panel)
                                    .into_any_element(),
                            );
                            els.push(
                                div()
                                    .absolute()
                                    .left(px(grafik.width() + 8.0))
                                    .top(px(cy - 8.0))
                                    .child(label(contoh[i].2, 11.5, pal.muted))
                                    .into_any_element(),
                            );
                        }
                        div()
                            .relative()
                            .w_full()
                            .h(px(row_h * grafik.rows.len() as f32))
                            .children(els)
                            .into_any_element()
                    }]),
                ),
            ],
        )
    }
}

impl ShowcaseView {
    /// Tombol yang digambar dari `ResolvedStyle` hasil override
    /// per-komponen: warna, radius per sudut, padding, tinggi, font,
    /// elevasi, dan alpha semuanya dari model gaya.
    fn styled_btn(
        &self,
        cx: &mut Context<Self>,
        id: &str,
        button: StyledComponent<Button>,
        layout_width: f32,
    ) -> AnyElement {
        let theme = self.theme.clone();
        let normal = button.resolve(&theme, ComponentState::Enabled);
        let hover = button.resolve(&theme, ComponentState::Hover);
        let pressed = button.resolve(&theme, ComponentState::Pressed);
        let height = normal.height.unwrap_or(40.0);
        let visual_w = normal.visual_width(layout_width);
        let visual_h = normal.visual_height(height);
        let (offset_x, offset_y) = normal.transform_offset(layout_width, height);
        let mut el = div()
            .id(SharedString::from(id.to_owned()))
            .absolute()
            .left(px(offset_x))
            .top(px(offset_y))
            .flex()
            .items_center()
            .justify_center()
            .w(px(visual_w))
            .h(px(visual_h))
            .px(px(normal.padding.left * normal.scale.scale_x))
            .rounded_tl(px(normal.shape.top_left * normal.scale.scale_x))
            .rounded_tr(px(normal.shape.top_right * normal.scale.scale_x))
            .rounded_br(px(normal.shape.bottom_right * normal.scale.scale_x))
            .rounded_bl(px(normal.shape.bottom_left * normal.scale.scale_x))
            .bg(theme_color(normal.background_with_alpha()))
            .text_size(px(normal.font_size * normal.scale.scale_y))
            .text_color(theme_color(normal.foreground_with_alpha()))
            .font_family(UI_FONT)
            .font_weight(FontWeight::SEMIBOLD)
            .opacity(normal.alpha)
            .cursor_pointer()
            .hover(move |style| style.bg(theme_color(hover.background_with_alpha())))
            .active(move |style| style.bg(theme_color(pressed.background_with_alpha())))
            .on_click(cx.listener(|this, _event, _window, cx| {
                this.clicks += 1;
                this.status = format!("Tombol kustom diklik {}x", this.clicks);
                cx.notify();
            }))
            .child(button.component.label.clone());
        if normal.elevation >= 4.0 {
            el = el.shadow_lg();
        } else if normal.has_shadow() {
            el = el.shadow_md();
        }
        if let Some(border) = normal.border {
            el = el.border_1().border_color(theme_color(border));
        }
        // Kotak layout tetap: scale visual tidak menggeser tetangga.
        div()
            .relative()
            .flex_none()
            .w(px(layout_width))
            .h(px(height))
            .child(el)
            .into_any_element()
    }

    fn section_kustomisasi(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.pal();
        let theme = self.theme.clone();
        let ungu = Color::rgb(0x7C, 0x3A, 0xED);
        let oranye = Color::rgb(0xE8, 0x6B, 0x1E);

        let scale = self.custom_scale;
        let density = self.custom_density;
        let font_scale = self.custom_font_scale;
        let density_theme = theme
            .clone()
            .with_density(Density::new(density, font_scale));
        let density_btn = Button::filled("Density")
            .styled()
            .resolve(&density_theme, ComponentState::Enabled);
        let chip_biasa = Chip::new("Chip biasa")
            .styled()
            .resolve(&theme, ComponentState::Enabled);
        let chip_kustom = Chip::new("Chip kustom")
            .styled()
            .background(ungu)
            .foreground(Color::rgb(0xFF, 0xFF, 0xFF))
            .shape(16.0)
            .height(40.0)
            .font_size(15.0)
            .resolve(&theme, ComponentState::Enabled);
        let chip_el = |text: &str, gaya: ResolvedStyle| {
            div()
                .flex()
                .items_center()
                .justify_center()
                .h(px(gaya.height.unwrap_or(32.0)))
                .px(px(gaya.padding.left))
                .rounded(px(gaya.shape.top_left))
                .bg(theme_color(gaya.background_with_alpha()))
                .text_size(px(gaya.font_size))
                .text_color(theme_color(gaya.foreground_with_alpha()))
                .font_family(UI_FONT)
                .font_weight(FontWeight::SEMIBOLD)
                .child(text.to_owned())
                .into_any_element()
        };

        let scale_presets: Vec<AnyElement> = [0.75_f32, 1.0, 1.25, 1.5]
            .iter()
            .map(|preset| {
                let preset = *preset;
                self.small_btn(
                    cx,
                    &format!("custom-scale-{preset}"),
                    format!("{preset}x"),
                    (scale - preset).abs() < 0.001,
                    move |this, _cx| {
                        this.custom_scale = preset;
                        this.status = format!("Scale visual {preset}x (layout tetap)");
                    },
                )
            })
            .collect();
        let density_presets: Vec<AnyElement> = [0.85_f32, 1.0, 1.3]
            .iter()
            .map(|preset| {
                let preset = *preset;
                self.small_btn(
                    cx,
                    &format!("custom-density-{preset}"),
                    format!("density {preset}x"),
                    (density - preset).abs() < 0.001,
                    move |this, _cx| {
                        this.custom_density = preset;
                        this.status = format!("Density {preset}x (layout berubah)");
                    },
                )
            })
            .collect();
        let font_presets: Vec<AnyElement> = [1.0_f32, 1.3, 1.6]
            .iter()
            .map(|preset| {
                let preset = *preset;
                self.small_btn(
                    cx,
                    &format!("custom-font-{preset}"),
                    format!("font {preset}x"),
                    (font_scale - preset).abs() < 0.001,
                    move |this, _cx| {
                        this.custom_font_scale = preset;
                        this.status = format!("Font scale {preset}x");
                    },
                )
            })
            .collect();

        section(
            pal,
            "Kustomisasi & Scale",
            vec![
                card(
                    pal,
                    "Override per-komponen",
                    false,
                    self.code_btn(cx, pal, "Button"),
                    col(vec![
                        label(
                            "Komponen sama, override beda: warna, radius, padding, elevasi, alpha.",
                            12.0,
                            pal.muted,
                        ),
                        row(vec![
                            self.styled_btn(cx, "custom-btn-default", Button::filled("Bawaan").styled(), 110.0),
                            self.styled_btn(
                                cx,
                                "custom-btn-ungu",
                                Button::filled("Ungu kotak")
                                    .styled()
                                    .background(ungu)
                                    .hover_background(oranye)
                                    .shape(8.0)
                                    .height(48.0)
                                    .font_size(15.0)
                                    .elevation(4.0),
                                130.0,
                            ),
                        ]),
                        row(vec![
                            self.styled_btn(
                                cx,
                                "custom-btn-outline",
                                Button::filled("Outline")
                                    .styled()
                                    .background(Color::rgba(0, 0, 0, 0))
                                    .foreground(oranye)
                                    .border(oranye)
                                    .corners(nyawit_components::CornerRadius::only(20.0, 4.0, 20.0, 4.0)),
                                110.0,
                            ),
                            self.styled_btn(
                                cx,
                                "custom-btn-alpha",
                                Button::filled("Alpha 55%").styled().alpha(0.55),
                                110.0,
                            ),
                        ]),
                        row(vec![
                            chip_el("Chip biasa", chip_biasa),
                            chip_el("Chip kustom", chip_kustom),
                        ]),
                    ]),
                ),
                card(
                    pal,
                    "Scale visual (Modifier.scale)",
                    false,
                    self.code_btn(cx, pal, "Button"),
                    col(vec![
                        label(
                            "Gambar membesar dari pivot tengah; kotak layout dan tetangga tidak bergeser.",
                            12.0,
                            pal.muted,
                        ),
                        row(scale_presets),
                        row(vec![
                            self.styled_btn(
                                cx,
                                "custom-btn-scale",
                                Button::filled("Scale").styled().scale(scale),
                                110.0,
                            ),
                            self.styled_btn(
                                cx,
                                "custom-btn-tetangga",
                                Button::tonal("Tetangga").styled(),
                                110.0,
                            ),
                        ]),
                        row(vec![
                            self.styled_btn(
                                cx,
                                "custom-btn-scale-xy",
                                Button::filled("Scale XY")
                                    .styled()
                                    .scale_xy(1.4, 0.75),
                                110.0,
                            ),
                            label("scaleX 1.4 · scaleY 0.75", 12.0, pal.muted),
                        ]),
                    ]),
                ),
                card(
                    pal,
                    "Density & font scale",
                    false,
                    self.code_btn(cx, pal, "Button"),
                    col(vec![
                        label(
                            "Density mengubah ukuran layout; font scale hanya teks. Berlaku global lewat tema atau per-komponen.",
                            12.0,
                            pal.muted,
                        ),
                        row(density_presets),
                        row(font_presets),
                        row(vec![
                            self.styled_btn(
                                cx,
                                "custom-btn-density",
                                Button::filled("Density")
                                    .styled()
                                    .density(Density::new(density, font_scale)),
                                110.0 * density,
                            ),
                            label(
                                format!(
                                    "tinggi layout {:.0}px · font {:.1}px",
                                    density_btn.height.unwrap_or(0.0),
                                    density_btn.font_size
                                ),
                                12.0,
                                pal.muted,
                            ),
                        ]),
                    ]),
                ),
            ],
        )
    }

    fn section_editor_comp(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.pal();
        let theme = self.theme.clone();

        let filtered_completions = self.completion.filtered_items();
        let selected_completion = self.completion.selected_index();
        let completion_rows: Vec<AnyElement> = filtered_completions
            .iter()
            .enumerate()
            .map(|(index, item)| {
                let selected = selected_completion == Some(index);
                div()
                    .id(SharedString::from(format!("completion-{index}")))
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .px(px(11.0))
                    .py(px(5.0))
                    .rounded(px(6.0))
                    .bg(if selected { pal.accent_bg } else { pal.raised })
                    .text_size(px(12.5))
                    .text_color(pal.fg)
                    .font_family(MONO_FONT)
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _e, _w, cx| {
                        this.completion.select_index(index);
                        if let Some(chosen) = this.completion.selected_item() {
                            this.status = format!("Completion: {}", chosen.label);
                        }
                        cx.notify();
                    }))
                    .child(item.label.clone())
                    .child(label(
                        item.detail
                            .clone()
                            .unwrap_or_else(|| item.kind.label().into()),
                        10.5,
                        pal.faint,
                    ))
                    .into_any_element()
            })
            .collect();

        let minimap_viewport = self.minimap_model.viewport_rect();
        let minimap_rows: Vec<AnyElement> = [
            38.0f32, 22.0, 44.0, 30.0, 48.0, 18.0, 40.0, 26.0, 34.0, 46.0,
        ]
        .iter()
        .enumerate()
        .map(|(row_idx, width)| {
            div()
                .id(SharedString::from(format!("mini-row-{row_idx}")))
                .h(px(4.0))
                .w(px(*width))
                .rounded(px(2.0))
                .bg(pal.muted)
                .opacity(0.65)
                .cursor_pointer()
                .on_click(cx.listener(move |this, _e, _w, cx| {
                    if let Some(target_line) = this.minimap_model.click_row(row_idx) {
                        this.status = format!("Minimap: lompat ke baris {}", target_line + 1);
                    }
                    cx.notify();
                }))
                .into_any_element()
        })
        .collect();
        let vp_top = minimap_viewport.map_or(6.0, |vp| 6.0 + vp.start_row as f32 * 7.0);
        let vp_height =
            minimap_viewport.map_or(22.0, |vp| (vp.height_rows() as f32 * 7.0).max(14.0));

        let first_diag = self.diagnostics.items().first().cloned();
        let find_focused = self.target == FocusTarget::FindQuery;
        let replace_focused = self.target == FocusTarget::FindReplace;

        section(
            pal,
            "Editor",
            vec![
                card(pal, "Gutter", self.active_code_component.as_deref() == Some("Gutter"), self.code_btn(cx, pal, "Gutter"),
                    row(vec![
                        div()
                            .flex()
                            .flex_col()
                            .w(px(92.0))
                            .py(px(6.0))
                            .rounded(px(7.0))
                            .bg(pal.gutter_bg)
                            .border_1()
                            .border_color(pal.border)
                            .children((0..5usize).map(|line| {
                                let is_cur = self.gutter.current_line == Some(line);
                                let fold = self.gutter.fold_marker(line);
                                let diag = self.gutter.diagnostic(line);
                                let num = self
                                    .gutter
                                    .line_number_label(line)
                                    .unwrap_or_default();
                                div()
                                    .id(SharedString::from(format!("gutter-line-{line}")))
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .px(px(8.0))
                                    .py(px(2.0))
                                    .bg(if is_cur { pal.current_line } else { pal.gutter_bg })
                                    .cursor_pointer()
                                    .on_click(cx.listener(move |this, _e, _w, cx| {
                                        if this.gutter.toggle_fold(line).is_some() {
                                            this.status = format!("Gutter: lipat baris {}", line + 1);
                                        } else {
                                            this.gutter.set_current_line(Some(line));
                                        }
                                        cx.notify();
                                    }))
                                    .child(match diag {
                                        Some(sev) => dot(pal.tone(sev.tone(), &theme), 6.0),
                                        None => dot(pal.gutter_bg, 6.0),
                                    })
                                    .child(label(
                                        num,
                                        11.5,
                                        if is_cur {
                                            pal.line_number_active
                                        } else {
                                            pal.line_number
                                        },
                                    ))
                                    .child(label(
                                        fold.map_or(" ", FoldMarker::symbol),
                                        11.0,
                                        pal.muted,
                                    ))
                                    .into_any_element()
                            }))
                            .into_any_element(),
                        col(vec![
                            self.small_btn(
                                cx,
                                "gutter-rel",
                                "Relatif".into(),
                                self.gutter.relative_line_numbers,
                                |this, _| {
                                    this.gutter.relative_line_numbers =
                                        !this.gutter.relative_line_numbers;
                                },
                            ),
                            label("Klik baris untuk lipat", 11.0, pal.faint),
                        ]),
                    ]),
                ),
                card(pal, "Minimap", self.active_code_component.as_deref() == Some("Minimap"), self.code_btn(cx, pal, "Minimap"),
                    row(vec![
                        div()
                            .relative()
                            .flex()
                            .flex_col()
                            .gap(px(3.0))
                            .w(px(64.0))
                            .p(px(6.0))
                            .rounded(px(7.0))
                            .bg(pal.gutter_bg)
                            .border_1()
                            .border_color(pal.border)
                            .children(minimap_rows)
                            .child(
                                div()
                                    .absolute()
                                    .left(px(2.0))
                                    .top(px(vp_top))
                                    .w(px(60.0))
                                    .h(px(vp_height))
                                    .rounded(px(4.0))
                                    .border_1()
                                    .border_color(pal.accent)
                                    .into_any_element(),
                            )
                            .into_any_element(),
                        col(vec![
                            label("Klik baris minimap", 12.0, pal.fg),
                            label(
                                format!(
                                    "Viewport brs {}–{}",
                                    self.minimap_model.viewport_start + 1,
                                    self.minimap_model.viewport_end()
                                ),
                                11.0,
                                pal.faint,
                            ),
                        ]),
                    ]),
                ),
                card(pal, "InlineDiagnostics", self.active_code_component.as_deref() == Some("InlineDiagnostics"), self.code_btn(cx, pal, "InlineDiagnostics"),
                    col(vec![
                        div()
                            .text_size(px(12.5))
                            .text_color(pal.fg)
                            .font_family(MONO_FONT)
                            .child("let x = hutan.pohon;")
                            .into_any_element(),
                        if let Some(diag) = first_diag {
                            let sev_color = pal.tone(diag.severity.tone(), &theme);
                            div()
                                .flex()
                                .flex_row()
                                .gap(px(6.0))
                                .px(px(9.0))
                                .py(px(6.0))
                                .rounded(px(6.0))
                                .bg(pal.raised)
                                .border_l_2()
                                .border_color(sev_color)
                                .child(label("✕", 11.5, sev_color))
                                .child(label(diag.display_text(38), 11.5, pal.muted))
                                .into_any_element()
                        } else {
                            label("✓ Tidak ada diagnostik", 12.0, pal.accent)
                        },
                        row(vec![
                            self.small_btn(cx, "diag-add", "+ Info".into(), false, |this, _| {
                                this.diagnostics.add(Diagnostic::new(
                                    10,
                                    Severity::Info,
                                    "saran optimasi loop",
                                ));
                            }),
                            self.small_btn(cx, "diag-clear", "Bersihkan".into(), false, |this, _| {
                                if this.diagnostics.is_empty() {
                                    this.diagnostics.add(
                                        Diagnostic::new(18, Severity::Error, "variabel `x` tidak dipakai")
                                            .with_source("rustc"),
                                    );
                                } else {
                                    this.diagnostics.clear();
                                }
                            }),
                        ]),
                    ]),
                ),
                card(pal, "CompletionPopup", self.active_code_component.as_deref() == Some("CompletionPopup"), self.code_btn(cx, pal, "CompletionPopup"),
                    col(vec![
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .w_full()
                            .p(px(5.0))
                            .rounded(px(9.0))
                            .bg(pal.raised)
                            .border_1()
                            .border_color(pal.border)
                            .children(completion_rows)
                            .into_any_element(),
                        self.small_btn(
                            cx,
                            "completion-insert",
                            "Sisipkan ke editor".into(),
                            false,
                            |this, _| {
                                if let Some(text) = this.completion.selected_item().map(|i| i.insert_text.clone()) {
                                    this.editor.handle_action(Action::Insert(text.clone()));
                                    this.status = format!("Disisipkan ke editor: {text}");
                                }
                            },
                        ),
                    ]),
                ),
                card(pal, "HoverPopup", self.active_code_component.as_deref() == Some("HoverPopup"), self.code_btn(cx, pal, "HoverPopup"),
                    col({
                        let mut els = vec![self.small_btn(
                            cx,
                            "hover-toggle",
                            if self.hover.is_open() {
                                "Sembunyikan hover".into()
                            } else {
                                "Tampilkan hover".into()
                            },
                            self.hover.is_open(),
                            |this, _| {
                                if this.hover.is_open() {
                                    this.hover.hide();
                                } else {
                                    this.hover.show(11, 7);
                                }
                            },
                        )];
                        if self.hover.is_open() {
                            els.push(
                                div()
                                    .p(px(12.0))
                                    .rounded(px(9.0))
                                    .bg(pal.raised)
                                    .border_1()
                                    .border_color(pal.border)
                                    .child(col(vec![
                                        div()
                                            .text_size(px(12.0))
                                            .text_color(pal.info)
                                            .font_family(MONO_FONT)
                                            .child(self.hover.title.clone().unwrap_or_default())
                                            .into_any_element(),
                                        label(self.hover.body.clone(), 12.0, pal.muted),
                                    ]))
                                    .into_any_element(),
                            );
                        }
                        els
                    }),
                ),
                card(pal, "FindReplaceBar", self.active_code_component.as_deref() == Some("FindReplaceBar"), self.code_btn(cx, pal, "FindReplaceBar"),
                    col(vec![
                        row(vec![
                            div()
                                .id("find-input")
                                .flex_1()
                                .px(px(9.0))
                                .py(px(6.0))
                                .rounded(px(6.0))
                                .bg(pal.bg)
                                .border_1()
                                .border_color(if find_focused {
                                    pal.accent
                                } else {
                                    pal.border
                                })
                                .text_size(px(12.0))
                                .text_color(pal.fg)
                                .font_family(MONO_FONT)
                                .cursor_text()
                                .on_click(cx.listener(|this, _e, _w, cx| {
                                    this.target = FocusTarget::FindQuery;
                                    this.status = "Find: ketik kata kunci".into();
                                    cx.notify();
                                }))
                                .child(if self.find_replace.query.is_empty() {
                                    "Cari…".to_owned()
                                } else {
                                    format!(
                                        "{}{}",
                                        self.find_replace.query,
                                        if find_focused { "▏" } else { "" }
                                    )
                                })
                                .into_any_element(),
                            label(self.find_replace.counter_label(), 11.5, pal.faint),
                            self.small_btn(cx, "find-prev", "↑".into(), false, |this, _| {
                                this.find_step(false);
                            }),
                            self.small_btn(cx, "find-next", "↓".into(), false, |this, _| {
                                this.find_step(true);
                            }),
                        ]),
                        row(vec![
                            div()
                                .id("replace-input")
                                .flex_1()
                                .px(px(9.0))
                                .py(px(6.0))
                                .rounded(px(6.0))
                                .bg(pal.bg)
                                .border_1()
                                .border_color(if replace_focused {
                                    pal.accent
                                } else {
                                    pal.border
                                })
                                .text_size(px(12.0))
                                .text_color(pal.fg)
                                .font_family(MONO_FONT)
                                .cursor_text()
                                .on_click(cx.listener(|this, _e, _w, cx| {
                                    this.target = FocusTarget::FindReplace;
                                    this.status = "Replace: ketik teks pengganti".into();
                                    cx.notify();
                                }))
                                .child(if self.find_replace.replacement.is_empty() {
                                    "Ganti…".to_owned()
                                } else {
                                    format!(
                                        "{}{}",
                                        self.find_replace.replacement,
                                        if replace_focused { "▏" } else { "" }
                                    )
                                })
                                .into_any_element(),
                            self.small_btn(cx, "replace-one", "Ganti".into(), false, |this, _| {
                                this.replace_one();
                            }),
                            self.small_btn(cx, "replace-all", "Semua".into(), false, |this, _| {
                                this.replace_all_matches();
                            }),
                        ]),
                        row(vec![
                            self.small_btn(
                                cx,
                                "find-case",
                                "Aa".into(),
                                self.find_replace.case_sensitive,
                                |this, _| {
                                    this.find_replace.toggle_case_sensitive();
                                    this.refresh_find();
                                },
                            ),
                            self.small_btn(
                                cx,
                                "find-word",
                                "ab".into(),
                                self.find_replace.whole_word,
                                |this, _| {
                                    this.find_replace.toggle_whole_word();
                                    this.refresh_find();
                                },
                            ),
                            self.small_btn(
                                cx,
                                "find-regex",
                                ".*".into(),
                                self.find_replace.use_regex,
                                |this, _| {
                                    this.find_replace.toggle_regex();
                                    this.refresh_find();
                                },
                            ),
                        ]),
                    ]),
                ),
                card(pal, "CodeEditor", self.active_code_component.as_deref() == Some("CodeEditor"), self.code_btn(cx, pal, "CodeEditor"),
                    col(vec![
                        label(
                            "Editor sungguhan ada di panel kanan →",
                            12.5,
                            pal.fg,
                        ),
                        label(
                            "Gutter, highlight sintaksis, kursor, minimap, gulir mouse, dan Find/Replace aktif.",
                            12.0,
                            pal.muted,
                        ),
                        self.btn(
                            cx,
                            "focus-editor",
                            "Fokus ke editor".into(),
                            pal.accent,
                            pal.on_accent,
                            |this, _cx| {
                                this.target = FocusTarget::Editor;
                                this.status = "Editor fokus — ketik sekarang".into();
                            },
                        ),
                    ]),
                ),
            ],
        )
    }

    fn editor_panel(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.pal();
        let theme = self.theme.clone();
        let font_sz = self.editor_font_size;
        let line_h = (font_sz * 1.55).round();
        let cursor = self.editor.state().selection().head;
        let selection = self.editor.state().selection().range();
        let all_selections: Vec<_> = self.editor.state().selections().to_vec();
        let cursor_heads: Vec<usize> = all_selections
            .iter()
            .map(|selection| selection.head)
            .collect();
        let fold_ranges = self.editor.state_mut().fold_state().ranges().to_vec();
        let folded_lines: BTreeSet<usize> = self
            .editor
            .state_mut()
            .fold_state()
            .folded_lines()
            .collect();
        let cursor_pos = self.editor.cursor_position();
        let lines = self.editor.visible_lines();
        let total_lines = self.editor.state().buffer().line_count();
        let scroll_line = self.editor.scroll_line();
        let show_find_highlights = self.editor_find_open
            || matches!(
                self.target,
                FocusTarget::FindQuery | FocusTarget::FindReplace
            );
        let find_matches = if show_find_highlights {
            self.find_replace.matches().to_vec()
        } else {
            Vec::new()
        };
        let current_match = if show_find_highlights {
            self.find_replace.current_match()
        } else {
            None
        };
        let active_tab = self.tab_bar.active_tab().cloned();
        let show_diags = self.tab_bar.active == 0;

        let visible_lines: Vec<_> = lines
            .into_iter()
            .filter(|line| {
                !fold_ranges.iter().any(|range| {
                    folded_lines.contains(&range.start_line) && range.hides(line.number)
                })
            })
            .collect();
        self.editor_visible_line_numbers = visible_lines.iter().map(|line| line.number).collect();

        let line_els: Vec<AnyElement> = visible_lines
            .iter()
            .map(|line| {
                let mut points: Vec<usize> = vec![line.range.start, line.range.end];
                for span in &line.spans {
                    points.push(span.range.start.clamp(line.range.start, line.range.end));
                    points.push(span.range.end.clamp(line.range.start, line.range.end));
                }
                for found in &find_matches {
                    if found.start < line.range.end && found.end > line.range.start {
                        points.push(found.start.clamp(line.range.start, line.range.end));
                        points.push(found.end.clamp(line.range.start, line.range.end));
                    }
                }
                for head in &cursor_heads {
                    if *head >= line.range.start && *head <= line.range.end {
                        points.push(*head);
                    }
                }
                for each in &all_selections {
                    let range = each.range();
                    points.push(range.start.clamp(line.range.start, line.range.end));
                    points.push(range.end.clamp(line.range.start, line.range.end));
                }
                let _ = (cursor, &selection);
                points.sort_unstable();
                points.dedup();
                let mut segments: Vec<AnyElement> = Vec::new();
                for window in points.windows(2) {
                    let (start, end) = (window[0], window[1]);
                    if cursor_heads.contains(&start)
                        && start >= line.range.start
                        && start <= line.range.end
                    {
                        segments.push(
                            div()
                                .flex_none()
                                .w(px(2.0))
                                .h(px(font_sz + 3.0))
                                .bg(pal.cursor)
                                .into_any_element(),
                        );
                    }
                    if start >= end {
                        continue;
                    }
                    let text = line.text[start - line.range.start..end - line.range.start]
                        .replace('\t', "    ")
                        .replace(' ', "\u{00a0}");
                    let color = line
                        .spans
                        .iter()
                        .find(|span| span.range.start <= start && start < span.range.end)
                        .map_or(pal.fg, |span| theme_color(theme.color_for(span.kind)));
                    let in_selection = all_selections.iter().any(|each| {
                        let range = each.range();
                        range.start < end && start < range.end && !range.is_empty()
                    });
                    let is_current_find =
                        current_match.is_some_and(|found| found.start < end && start < found.end);
                    let in_find = find_matches
                        .iter()
                        .any(|found| found.start < end && start < found.end);
                    segments.push(
                        div()
                            .flex_none()
                            .text_size(px(font_sz))
                            .text_color(color)
                            .font_family(MONO_FONT)
                            .whitespace_nowrap()
                            .when(in_selection, |el| el.bg(pal.selection))
                            .when(!in_selection && is_current_find, |el| el.bg(pal.accent))
                            .when(!in_selection && is_current_find, |el| {
                                el.text_color(pal.on_accent)
                            })
                            .when(!in_selection && !is_current_find && in_find, |el| {
                                el.bg(pal.accent_bg)
                            })
                            .child(text)
                            .into_any_element(),
                    );
                }
                if cursor_heads.contains(&line.range.end) {
                    segments.push(
                        div()
                            .flex_none()
                            .w(px(2.0))
                            .h(px(font_sz + 3.0))
                            .bg(pal.cursor)
                            .into_any_element(),
                    );
                }
                if all_selections.iter().any(|each| {
                    let range = each.range();
                    !range.is_empty() && range.start <= line.range.end && range.end > line.range.end
                }) {
                    segments.push(
                        div()
                            .flex_none()
                            .text_size(px(font_sz))
                            .font_family(MONO_FONT)
                            .bg(pal.selection)
                            .child("\u{00a0}")
                            .into_any_element(),
                    );
                } else if segments.is_empty() {
                    segments.push(label("\u{00a0}", font_sz, pal.fg));
                }

                let line_number = line.number;
                let foldable = fold_ranges
                    .iter()
                    .any(|range| range.start_line == line_number);
                let is_folded = folded_lines.contains(&line_number);
                if is_folded {
                    segments.push(
                        div()
                            .ml(px(6.0))
                            .px(px(5.0))
                            .rounded(px(4.0))
                            .bg(pal.raised)
                            .border_1()
                            .border_color(pal.border)
                            .text_size(px(10.5))
                            .text_color(pal.muted)
                            .child("…")
                            .into_any_element(),
                    );
                }

                let line_diag = if show_diags {
                    self.diagnostics
                        .for_line(line_number)
                        .first()
                        .copied()
                        .cloned()
                } else {
                    None
                };
                if let Some(diag) = &line_diag {
                    let sev_color = pal.tone(diag.severity.tone(), &theme);
                    segments.push(
                        div()
                            .ml(px(10.0))
                            .px(px(6.0))
                            .rounded(px(4.0))
                            .bg(pal.raised)
                            .border_l_2()
                            .border_color(sev_color)
                            .text_size(px(10.5))
                            .text_color(sev_color)
                            .whitespace_nowrap()
                            .child(diag.truncated_message(28))
                            .into_any_element(),
                    );
                }

                let git_changed = match self.editor_base_lines.get(line_number) {
                    None => Some(pal.accent),
                    Some(base) if base != &line.text => Some(pal.warning),
                    _ => None,
                };
                let num_text = if self.editor_relative_numbers && line_number != cursor_pos.line {
                    line_number.abs_diff(cursor_pos.line).to_string()
                } else {
                    (line_number + 1).to_string()
                };

                div()
                    .id(SharedString::from(format!("ed-line-{line_number}")))
                    .flex()
                    .flex_row()
                    .items_center()
                    .h(px(line_h))
                    .bg(if line.is_cursor_line {
                        pal.current_line
                    } else {
                        pal.bg
                    })
                    .child(
                        div()
                            .flex_none()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .w(px(66.0))
                            .h_full()
                            .pr(px(5.0))
                            .bg(pal.gutter_bg)
                            .child(
                                div()
                                    .w(px(3.0))
                                    .h_full()
                                    .bg(git_changed.unwrap_or(pal.gutter_bg))
                                    .into_any_element(),
                            )
                            .child(match &line_diag {
                                Some(d) => dot(pal.tone(d.severity.tone(), &theme), 6.0),
                                None => dot(pal.gutter_bg, 6.0),
                            })
                            .child(label(
                                num_text,
                                11.0,
                                if line.is_cursor_line {
                                    pal.line_number_active
                                } else {
                                    pal.line_number
                                },
                            ))
                            .child(
                                div()
                                    .id(SharedString::from(format!("ed-fold-{line_number}")))
                                    .w(px(12.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_size(px(10.5))
                                    .text_color(if foldable { pal.muted } else { pal.gutter_bg })
                                    .when(foldable, |el| {
                                        el.cursor_pointer()
                                            .on_mouse_down(
                                                MouseButton::Left,
                                                cx.listener(|_, _, _, cx| cx.stop_propagation()),
                                            )
                                            .on_click(cx.listener(move |this, _e, _w, cx| {
                                                cx.stop_propagation();
                                                this.editor.state_mut().toggle_fold(line_number);
                                                cx.notify();
                                            }))
                                    })
                                    .child(if !foldable {
                                        " "
                                    } else if is_folded {
                                        "▸"
                                    } else {
                                        "▾"
                                    }),
                            )
                            .into_any_element(),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .px(px(10.0))
                            .overflow_hidden()
                            .children(segments)
                            .into_any_element(),
                    )
                    .into_any_element()
            })
            .collect();

        let minimap_bars: Vec<AnyElement> = (0..total_lines.min(60))
            .map(|index| {
                let len = self
                    .editor
                    .state()
                    .buffer()
                    .line_text(index)
                    .map_or(0, |text| text.chars().count());
                div()
                    .id(SharedString::from(format!("ed-mini-{index}")))
                    .h(px(3.0))
                    .w(px((len as f32 * 1.1).clamp(2.0, 52.0)))
                    .rounded(px(2.0))
                    .bg(if index == cursor_pos.line {
                        pal.accent
                    } else if index >= scroll_line && index < scroll_line + 30 {
                        pal.fg
                    } else {
                        pal.muted
                    })
                    .opacity(0.75)
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _e, _w, cx| {
                        this.editor.set_scroll_line(index.saturating_sub(5));
                        cx.notify();
                    }))
                    .into_any_element()
            })
            .collect();

        let focused = matches!(
            self.target,
            FocusTarget::Editor | FocusTarget::FindQuery | FocusTarget::FindReplace
        );
        let show_minimap = self.checkbox.checked;
        let sel_bytes = selection.end - selection.start;
        let lang_name = self.editor.state().language().name();
        let can_undo = self.editor.state().can_undo();
        let can_redo = self.editor.state().can_redo();
        let diag_sum = self.diagnostics.summary();

        let ed_scroll = Scrollbar {
            position: if total_lines <= 1 {
                0.0
            } else {
                scroll_line as f32 / (total_lines - 1) as f32
            },
            viewport_ratio: (30.0 / total_lines.max(1) as f32).clamp(0.15, 1.0),
            visible: true,
        };
        let scroll_track_h = 620.0f32;
        let scroll_thumb_h = ed_scroll.thumb_size(scroll_track_h).max(28.0);
        let scroll_thumb_y = ed_scroll.thumb_offset(scroll_track_h);

        let find_focused = self.target == FocusTarget::FindQuery;
        let replace_focused = self.target == FocusTarget::FindReplace;
        let completion_rows: Vec<AnyElement> = self
            .completion
            .filtered_items()
            .iter()
            .enumerate()
            .map(|(index, item)| {
                let selected = self.completion.selected_index() == Some(index);
                div()
                    .id(SharedString::from(format!("ed-comp-{index}")))
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .px(px(10.0))
                    .py(px(5.0))
                    .rounded(px(5.0))
                    .bg(if selected { pal.accent_bg } else { pal.panel })
                    .text_size(px(12.0))
                    .text_color(pal.fg)
                    .font_family(MONO_FONT)
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _e, _w, cx| {
                        this.completion.select_index(index);
                        if let Some(insert) = this.completion.accept_insert_text() {
                            this.editor.handle_action(Action::Insert(insert.clone()));
                            this.mark_editor_dirty();
                            this.status = format!("Completion: {insert}");
                        }
                        this.editor_completion_open = false;
                        this.target = FocusTarget::Editor;
                        cx.notify();
                    }))
                    .child(item.label.clone())
                    .child(label(
                        item.detail.clone().unwrap_or_default(),
                        10.5,
                        pal.faint,
                    ))
                    .into_any_element()
            })
            .collect();

        div()
            .id("editor-panel")
            .relative()
            .flex()
            .flex_col()
            .flex_none()
            .w(px(520.0))
            .h_full()
            .bg(pal.bg)
            .border_l_1()
            .border_color(if focused { pal.accent } else { pal.border })
            .cursor_text()
            .on_scroll(cx.listener(|this, event: &ScrollEvent, _window, cx| {
                let delta_lines = match event.delta {
                    ScrollDelta::Lines(point) => (-point.y * 3.0).round() as isize,
                    ScrollDelta::Pixels(point) => (-f32::from(point.y) / 20.0).round() as isize,
                };
                if delta_lines != 0 {
                    this.editor.scroll_by(delta_lines);
                    cx.notify();
                }
            }))
            .on_click(cx.listener(|this, _e, _w, cx| {
                this.target = FocusTarget::Editor;
                this.status = "Editor fokus — ketik, Ctrl+F/C/V/X/Z/S, Ctrl+/".into();
                cx.notify();
            }))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .px(px(8.0))
                    .py(px(7.0))
                    .bg(pal.panel)
                    .border_b_1()
                    .border_color(pal.border)
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(5.0))
                            .child(when_dirty_dot(
                                pal,
                                active_tab.as_ref().is_some_and(|t| t.dirty),
                            ))
                            .child(bold_label(
                                active_tab
                                    .as_ref()
                                    .map_or("main.rs".to_owned(), |t| t.title.clone()),
                                12.5,
                                pal.fg,
                            ))
                            .child(self.small_btn(
                                cx,
                                "ed-lang",
                                lang_name.into(),
                                false,
                                |this, _| {
                                    this.cycle_editor_language();
                                },
                            ))
                            .child(self.small_btn(
                                cx,
                                "ed-code-ex",
                                "</>".into(),
                                self.active_code_component.as_deref() == Some("CodeEditor"),
                                |this, _| {
                                    this.open_component_code("CodeEditor");
                                },
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(4.0))
                            .child(self.small_btn(
                                cx,
                                "ed-find-btn",
                                "🔍".into(),
                                self.editor_find_open,
                                |this, _| {
                                    this.editor_find_open = !this.editor_find_open;
                                    if this.editor_find_open {
                                        this.target = FocusTarget::FindQuery;
                                    } else {
                                        this.target = FocusTarget::Editor;
                                    }
                                },
                            ))
                            .child(self.small_btn(
                                cx,
                                "ed-comp-btn",
                                "✨".into(),
                                self.editor_completion_open,
                                |this, _| {
                                    this.editor_completion_open = !this.editor_completion_open;
                                    if this.editor_completion_open {
                                        this.completion.open_with("");
                                    }
                                    this.target = FocusTarget::Editor;
                                },
                            ))
                            .child(self.small_btn(
                                cx,
                                "ed-rel-btn",
                                "Rel".into(),
                                self.editor_relative_numbers,
                                |this, _| {
                                    this.editor_relative_numbers = !this.editor_relative_numbers;
                                },
                            ))
                            .child(self.small_btn(
                                cx,
                                "ed-map-btn",
                                "Map".into(),
                                show_minimap,
                                |this, _| {
                                    this.checkbox.toggle();
                                },
                            ))
                            .child(self.small_btn(
                                cx,
                                "ed-zoom-out",
                                "A−".into(),
                                false,
                                |this, _| {
                                    this.editor_font_size = (this.editor_font_size - 1.0).max(11.0);
                                },
                            ))
                            .child(self.small_btn(
                                cx,
                                "ed-zoom-in",
                                "A+".into(),
                                false,
                                |this, _| {
                                    this.editor_font_size = (this.editor_font_size + 1.0).min(18.0);
                                },
                            ))
                            .child(self.small_btn(
                                cx,
                                "ed-undo",
                                "↶".into(),
                                can_undo,
                                |this, _| {
                                    this.editor.handle_action(Action::Undo);
                                    this.refresh_find();
                                },
                            ))
                            .child(self.small_btn(
                                cx,
                                "ed-redo",
                                "↷".into(),
                                can_redo,
                                |this, _| {
                                    this.editor.handle_action(Action::Redo);
                                    this.refresh_find();
                                },
                            ))
                            .child(self.small_btn(
                                cx,
                                "ed-save",
                                "💾".into(),
                                false,
                                |this, _| {
                                    this.save_active_editor();
                                },
                            )),
                    )
                    .into_any_element(),
            )
            .when(self.editor_find_open, |el| {
                el.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(6.0))
                        .px(px(10.0))
                        .py(px(8.0))
                        .bg(pal.panel)
                        .border_b_1()
                        .border_color(pal.border)
                        .child(row(vec![
                            div()
                                .id("ed-find-input")
                                .flex_1()
                                .px(px(8.0))
                                .py(px(4.0))
                                .rounded(px(5.0))
                                .bg(pal.bg)
                                .border_1()
                                .border_color(if find_focused { pal.accent } else { pal.border })
                                .text_size(px(12.0))
                                .text_color(pal.fg)
                                .font_family(MONO_FONT)
                                .cursor_text()
                                .on_click(cx.listener(|this, _e, _w, cx| {
                                    cx.stop_propagation();
                                    this.target = FocusTarget::FindQuery;
                                    cx.notify();
                                }))
                                .child(if self.find_replace.query.is_empty() {
                                    "Cari…".to_owned()
                                } else {
                                    format!(
                                        "{}{}",
                                        self.find_replace.query,
                                        if find_focused { "▏" } else { "" }
                                    )
                                })
                                .into_any_element(),
                            label(self.find_replace.counter_label(), 11.0, pal.faint),
                            self.small_btn(
                                cx,
                                "ed-find-case",
                                "Aa".into(),
                                self.find_replace.case_sensitive,
                                |this, _| {
                                    this.find_replace.toggle_case_sensitive();
                                    this.refresh_find();
                                },
                            ),
                            self.small_btn(
                                cx,
                                "ed-find-word",
                                "ab".into(),
                                self.find_replace.whole_word,
                                |this, _| {
                                    this.find_replace.toggle_whole_word();
                                    this.refresh_find();
                                },
                            ),
                            self.small_btn(
                                cx,
                                "ed-find-regex",
                                ".*".into(),
                                self.find_replace.use_regex,
                                |this, _| {
                                    this.find_replace.toggle_regex();
                                    this.refresh_find();
                                },
                            ),
                            self.small_btn(cx, "ed-find-prev", "↑".into(), false, |this, _| {
                                this.find_step(false);
                            }),
                            self.small_btn(cx, "ed-find-next", "↓".into(), false, |this, _| {
                                this.find_step(true);
                            }),
                            self.small_btn(cx, "ed-find-close", "×".into(), false, |this, _| {
                                this.editor_find_open = false;
                                this.target = FocusTarget::Editor;
                            }),
                        ]))
                        .child(row(vec![
                            div()
                                .id("ed-rep-input")
                                .flex_1()
                                .px(px(8.0))
                                .py(px(4.0))
                                .rounded(px(5.0))
                                .bg(pal.bg)
                                .border_1()
                                .border_color(if replace_focused {
                                    pal.accent
                                } else {
                                    pal.border
                                })
                                .text_size(px(12.0))
                                .text_color(pal.fg)
                                .font_family(MONO_FONT)
                                .cursor_text()
                                .on_click(cx.listener(|this, _e, _w, cx| {
                                    cx.stop_propagation();
                                    this.target = FocusTarget::FindReplace;
                                    cx.notify();
                                }))
                                .child(if self.find_replace.replacement.is_empty() {
                                    "Ganti…".to_owned()
                                } else {
                                    format!(
                                        "{}{}",
                                        self.find_replace.replacement,
                                        if replace_focused { "▏" } else { "" }
                                    )
                                })
                                .into_any_element(),
                            self.small_btn(cx, "ed-rep-one", "Ganti".into(), false, |this, _| {
                                this.replace_one();
                            }),
                            self.small_btn(cx, "ed-rep-all", "Semua".into(), false, |this, _| {
                                this.replace_all_matches();
                            }),
                        ]))
                        .into_any_element(),
                )
            })
            .child(
                div()
                    .relative()
                    .flex()
                    .flex_row()
                    .flex_1()
                    .min_h_0()
                    .child(
                        div()
                            .id("ed-code-area")
                            .relative()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w_0()
                            .py(px(8.0))
                            .overflow_hidden()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, event: &MouseDownEvent, window, cx| {
                                    cx.stop_propagation();
                                    this.handle_editor_mouse_down(event, window, cx);
                                    cx.notify();
                                }),
                            )
                            .on_mouse_move(cx.listener(
                                |this, event: &MouseMoveEvent, window, cx| {
                                    if this.editor_dragging {
                                        this.handle_editor_mouse_move(event, window);
                                        cx.notify();
                                    }
                                },
                            ))
                            .on_mouse_up(
                                MouseButton::Left,
                                cx.listener(|this, _event, _window, cx| {
                                    this.editor_dragging = false;
                                    cx.notify();
                                }),
                            )
                            .on_mouse_up_out(
                                MouseButton::Left,
                                cx.listener(|this, _event, _window, cx| {
                                    this.editor_dragging = false;
                                    cx.notify();
                                }),
                            )
                            .child({
                                let bounds_ref = self.editor_code_bounds.clone();
                                div()
                                    .absolute()
                                    .inset_0()
                                    .child(
                                        canvas(
                                            move |bounds, _window, _cx| {
                                                bounds_ref.set(bounds);
                                            },
                                            |_, (), _, _| {},
                                        )
                                        .size_full(),
                                    )
                                    .into_any_element()
                            })
                            .children(line_els)
                            .into_any_element(),
                    )
                    .child(
                        div()
                            .relative()
                            .flex_none()
                            .w(px(6.0))
                            .h_full()
                            .bg(pal.bg)
                            .child(
                                div()
                                    .absolute()
                                    .left(px(1.0))
                                    .top(px(scroll_thumb_y.min(scroll_track_h - scroll_thumb_h)))
                                    .w(px(4.0))
                                    .h(px(scroll_thumb_h))
                                    .rounded(px(999.0))
                                    .bg(pal.border)
                                    .into_any_element(),
                            )
                            .into_any_element(),
                    )
                    .when(show_minimap, |el| {
                        el.child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(3.0))
                                .flex_none()
                                .w(px(64.0))
                                .p(px(6.0))
                                .bg(pal.gutter_bg)
                                .border_l_1()
                                .border_color(pal.border)
                                .children(minimap_bars)
                                .into_any_element(),
                        )
                    })
                    .when(self.editor_completion_open, |el| {
                        el.child(
                            div()
                                .absolute()
                                .left(px(76.0))
                                .bottom(px(14.0))
                                .w(px(230.0))
                                .p(px(6.0))
                                .rounded(px(8.0))
                                .bg(pal.raised)
                                .border_1()
                                .border_color(pal.accent)
                                .flex()
                                .flex_col()
                                .gap(px(3.0))
                                .child(label("Saran penyelesaian (↑↓ Enter)", 10.5, pal.faint))
                                .children(completion_rows)
                                .into_any_element(),
                        )
                    })
                    .into_any_element(),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .px(px(12.0))
                    .py(px(6.0))
                    .bg(pal.panel)
                    .border_t_1()
                    .border_color(pal.border)
                    .child(row(vec![
                        label(
                            if sel_bytes > 0 {
                                format!(
                                    "Ln {}, Col {} ({sel_bytes}B)",
                                    cursor_pos.line + 1,
                                    cursor_pos.column + 1
                                )
                            } else {
                                format!("Ln {}, Col {}", cursor_pos.line + 1, cursor_pos.column + 1)
                            },
                            11.5,
                            pal.muted,
                        ),
                        self.small_btn(
                            cx,
                            "ed-diag-jump",
                            format!("✕ {}  ⚠ {}", diag_sum.errors, diag_sum.warnings),
                            false,
                            |this, _| {
                                this.jump_to_next_diagnostic();
                            },
                        ),
                    ]))
                    .child(label(
                        format!("{:.0}px · Spaces: 4 · {} · UTF-8", font_sz, theme.name),
                        11.0,
                        pal.muted,
                    ))
                    .into_any_element(),
            )
            .into_any_element()
    }

    fn badge_el(&self, pal: Pal, badge: Badge) -> AnyElement {
        let theme = self.theme.clone();
        div()
            .flex()
            .items_center()
            .justify_center()
            .w(px(badge.width()))
            .h(px(badge.height()))
            .rounded(px(999.0))
            .bg(theme_color(badge.background(&theme)))
            .text_size(px(10.0))
            .text_color(pal.on_accent)
            .font_family(UI_FONT)
            .font_weight(FontWeight::BOLD)
            .child(badge.label().unwrap_or_default())
            .into_any_element()
    }

    fn nav_item_el(
        &self,
        cx: &mut Context<Self>,
        pal: Pal,
        id: String,
        item: &NavigationItem,
        selected: bool,
        action: impl Fn(&mut Self, &mut Context<Self>) + 'static,
    ) -> AnyElement {
        let mut icon_box = div()
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .w(px(64.0))
            .h(px(32.0))
            .rounded(px(999.0))
            .bg(if selected { pal.accent_bg } else { pal.panel })
            .text_size(px(17.0))
            .text_color(if selected { pal.accent } else { pal.muted })
            .child(item.icon.clone());
        if let Some(badge) = item.badge {
            icon_box = icon_box.child(
                div()
                    .absolute()
                    .top(px(-2.0))
                    .right(px(8.0))
                    .child(self.badge_el(pal, badge)),
            );
        }
        div()
            .id(SharedString::from(id))
            .flex()
            .flex_col()
            .items_center()
            .gap(px(3.0))
            .cursor_pointer()
            .on_click(cx.listener(move |this, _e, _w, cx| {
                action(this, cx);
                cx.notify();
            }))
            .child(icon_box)
            .child(label(
                item.label.clone(),
                11.5,
                if selected { pal.fg } else { pal.muted },
            ))
            .into_any_element()
    }

    fn section_material3(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.pal();
        let theme = self.theme.clone();

        let nav_bar_items: Vec<AnyElement> = self
            .m3_nav_bar
            .items
            .clone()
            .iter()
            .enumerate()
            .map(|(index, item)| {
                let selected = self.m3_nav_bar.selected == index;
                self.nav_item_el(
                    cx,
                    pal,
                    format!("m3-navbar-{index}"),
                    item,
                    selected,
                    move |this, _| {
                        this.m3_nav_bar.select(index);
                        this.status =
                            format!("NavigationBar: {}", this.m3_nav_bar.items[index].label);
                    },
                )
            })
            .collect();
        let nav_rail_items: Vec<AnyElement> = self
            .m3_nav_rail
            .items
            .clone()
            .iter()
            .enumerate()
            .map(|(index, item)| {
                let selected = self.m3_nav_rail.selected == index;
                self.nav_item_el(
                    cx,
                    pal,
                    format!("m3-rail-{index}"),
                    item,
                    selected,
                    move |this, _| {
                        this.m3_nav_rail.select(index);
                        this.status =
                            format!("NavigationRail: {}", this.m3_nav_rail.items[index].label);
                    },
                )
            })
            .collect();
        let drawer_items: Vec<AnyElement> = self
            .m3_drawer
            .items
            .clone()
            .iter()
            .enumerate()
            .map(|(index, item)| {
                let selected = self.m3_drawer.selected == index;
                let mut el = div()
                    .id(SharedString::from(format!("m3-drawer-{index}")))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(12.0))
                    .h(px(56.0))
                    .px(px(16.0))
                    .rounded(px(28.0))
                    .bg(if selected { pal.accent_bg } else { pal.panel })
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _e, _w, cx| {
                        this.m3_drawer.select(index);
                        this.m3_drawer.open = true;
                        this.status =
                            format!("NavigationDrawer: {}", this.m3_drawer.items[index].label);
                        cx.notify();
                    }))
                    .child(label(item.icon.clone(), 17.0, pal.muted))
                    .child(label(item.label.clone(), 13.0, pal.fg));
                if let Some(badge) = item.badge {
                    el = el.child(self.badge_el(pal, badge));
                }
                el.into_any_element()
            })
            .collect();

        let search_suggestions: Vec<AnyElement> = self
            .m3_search
            .filtered()
            .iter()
            .enumerate()
            .map(|(index, name)| {
                let name = (*name).to_owned();
                self.small_btn(
                    cx,
                    &format!("m3-search-{index}"),
                    format!("⌕ {name}"),
                    false,
                    move |this, _| {
                        this.m3_search.bar.set_query(name.clone());
                        this.status = format!("Search: {name}");
                    },
                )
            })
            .collect();

        let date = self.m3_date;
        let mut calendar: Vec<AnyElement> = Vec::new();
        for _ in 0..date.first_weekday() {
            calendar.push(div().w(px(36.0)).h(px(36.0)).into_any_element());
        }
        for day in 1..=date.days_in_month() {
            let selected = date.selected_day == Some(day);
            calendar.push(
                div()
                    .id(SharedString::from(format!("m3-day-{day}")))
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(px(36.0))
                    .h(px(36.0))
                    .rounded(px(999.0))
                    .bg(if selected { pal.accent } else { pal.panel })
                    .text_size(px(12.5))
                    .text_color(if selected { pal.on_accent } else { pal.fg })
                    .font_family(UI_FONT)
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _e, _w, cx| {
                        this.m3_date.select_day(day);
                        this.status = format!(
                            "DatePicker: {}",
                            this.m3_date.selected_text().unwrap_or_default()
                        );
                        cx.notify();
                    }))
                    .child(day.to_string())
                    .into_any_element(),
            );
        }

        let fab = Fab::new("＋");
        let (fab_bg, fab_fg) = fab.colors(&theme);
        let card_colors = self.m3_card.colors(&theme);
        let bottom_bar = BottomAppBar::new(vec!["☰".into(), "⌕".into(), "✎".into(), "⋮".into()]);
        let snackbar_text = self
            .m3_snackbars
            .current
            .as_ref()
            .map(|s| s.message.clone())
            .unwrap_or_else(|| "Tidak ada snackbar".into());
        let carousel_title = self
            .m3_carousel
            .current()
            .map(|item| item.title.clone())
            .unwrap_or_default();

        section(
            pal,
            "Material Design 3",
            vec![
                card(
                    pal,
                    "Badge",
                    self.active_code_component.as_deref() == Some("Badge"),
                    self.code_btn(cx, pal, "Badge"),
                    row(vec![
                        self.badge_el(pal, Badge::dot()),
                        self.badge_el(pal, Badge::count(1)),
                        self.badge_el(pal, Badge::count(24)),
                        self.badge_el(pal, Badge::count(1000)),
                        label("titik · 1 · 24 · 999+", 12.0, pal.muted),
                    ]),
                ),
                card(
                    pal,
                    "Fab",
                    self.active_code_component.as_deref() == Some("Fab"),
                    self.code_btn(cx, pal, "Fab"),
                    row(vec![
                        div()
                            .id("m3-fab")
                            .flex()
                            .items_center()
                            .justify_center()
                            .w(px(fab.size.diameter()))
                            .h(px(fab.size.diameter()))
                            .rounded(px(fab.size.radius()))
                            .bg(theme_color(fab_bg))
                            .text_size(px(24.0))
                            .text_color(theme_color(fab_fg))
                            .cursor_pointer()
                            .shadow_md()
                            .on_click(cx.listener(|this, _e, _w, cx| {
                                this.status = "FAB diklik".into();
                                cx.notify();
                            }))
                            .child(fab.icon.clone())
                            .into_any_element(),
                        div()
                            .id("m3-extended-fab")
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(8.0))
                            .h(px(56.0))
                            .px(px(20.0))
                            .rounded(px(16.0))
                            .bg(theme_color(fab_bg))
                            .text_size(px(14.0))
                            .text_color(theme_color(fab_fg))
                            .font_family(UI_FONT)
                            .font_weight(FontWeight::SEMIBOLD)
                            .cursor_pointer()
                            .shadow_md()
                            .on_click(cx.listener(|this, _e, _w, cx| {
                                this.m3_extended_fab.toggle_expanded();
                                this.status = if this.m3_extended_fab.expanded {
                                    "ExtendedFAB dibentangkan".into()
                                } else {
                                    "ExtendedFAB diciutkan".into()
                                };
                                cx.notify();
                            }))
                            .child(if self.m3_extended_fab.expanded {
                                format!("＋ {}", self.m3_extended_fab.label)
                            } else {
                                "＋".into()
                            })
                            .into_any_element(),
                    ]),
                ),
                card(
                    pal,
                    "Card",
                    self.active_code_component.as_deref() == Some("Card"),
                    self.code_btn(cx, pal, "Card"),
                    col(vec![
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(8.0))
                            .p(px(16.0))
                            .rounded(px(12.0))
                            .bg(theme_color(card_colors.0))
                            .shadow_sm()
                            .when_some(card_colors.1, |el, border| {
                                el.border_1().border_color(theme_color(border))
                            })
                            .child(row(vec![
                                avatar(
                                    pal,
                                    self.m3_card.header_avatar.as_deref().unwrap_or("?"),
                                    pal.accent,
                                    40.0,
                                ),
                                col(vec![
                                    bold_label(self.m3_card.title.clone(), 14.0, pal.fg),
                                    label(
                                        self.m3_card.subtitle.clone().unwrap_or_default(),
                                        11.5,
                                        pal.muted,
                                    ),
                                ]),
                                label(
                                    self.m3_card.header_action.clone().unwrap_or_default(),
                                    16.0,
                                    pal.muted,
                                ),
                            ]))
                            .child(label(self.m3_card.body.clone(), 12.5, pal.muted))
                            .child(row(self
                                .m3_card
                                .actions
                                .clone()
                                .iter()
                                .enumerate()
                                .map(|(index, action)| {
                                    let action = action.clone();
                                    self.pill_btn(
                                        cx,
                                        &format!("m3-card-action-{index}"),
                                        &Button::tonal(action.clone()),
                                        move |this, _| {
                                            this.status = format!("Card: {action}");
                                        },
                                    )
                                })
                                .collect()))
                            .into_any_element(),
                        row(vec![
                            self.small_btn(
                                cx,
                                "m3-card-elevated",
                                "Elevated".into(),
                                self.m3_card.variant == CardVariant::Elevated,
                                |this, _| this.m3_card.variant = CardVariant::Elevated,
                            ),
                            self.small_btn(
                                cx,
                                "m3-card-filled",
                                "Filled".into(),
                                self.m3_card.variant == CardVariant::Filled,
                                |this, _| this.m3_card.variant = CardVariant::Filled,
                            ),
                            self.small_btn(
                                cx,
                                "m3-card-outlined",
                                "Outlined".into(),
                                self.m3_card.variant == CardVariant::Outlined,
                                |this, _| this.m3_card.variant = CardVariant::Outlined,
                            ),
                        ]),
                    ]),
                ),
                card(
                    pal,
                    "NavigationBar",
                    self.active_code_component.as_deref() == Some("NavigationBar"),
                    self.code_btn(cx, pal, "NavigationBar"),
                    div()
                        .flex()
                        .flex_row()
                        .justify_around()
                        .items_center()
                        .h(px(80.0))
                        .rounded(px(12.0))
                        .bg(pal.panel)
                        .children(nav_bar_items)
                        .into_any_element(),
                ),
                card(
                    pal,
                    "NavigationRail",
                    self.active_code_component.as_deref() == Some("NavigationRail"),
                    self.code_btn(cx, pal, "NavigationRail"),
                    div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(px(14.0))
                        .w(px(80.0))
                        .py(px(12.0))
                        .rounded(px(12.0))
                        .bg(pal.panel)
                        .children(nav_rail_items)
                        .into_any_element(),
                ),
                card(
                    pal,
                    "NavigationDrawer",
                    self.active_code_component.as_deref() == Some("NavigationDrawer"),
                    self.code_btn(cx, pal, "NavigationDrawer"),
                    col({
                        let mut items = vec![bold_label(
                            self.m3_drawer.title.clone().unwrap_or_default(),
                            14.0,
                            pal.fg,
                        )];
                        items.extend(drawer_items);
                        items
                    }),
                ),
                card(
                    pal,
                    "TopAppBar",
                    self.active_code_component.as_deref() == Some("TopAppBar"),
                    self.code_btn(cx, pal, "TopAppBar"),
                    col(vec![
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(12.0))
                            .h(px(self.m3_top_bar.variant.height().min(112.0)))
                            .px(px(16.0))
                            .rounded(px(12.0))
                            .bg(pal.panel)
                            .child(label(
                                self.m3_top_bar.navigation_icon.clone().unwrap_or_default(),
                                18.0,
                                pal.fg,
                            ))
                            .child(bold_label(self.m3_top_bar.title.clone(), 17.0, pal.fg))
                            .children(
                                self.m3_top_bar
                                    .actions
                                    .iter()
                                    .map(|a| label(a.clone(), 17.0, pal.muted)),
                            )
                            .into_any_element(),
                        row(vec![
                            self.small_btn(
                                cx,
                                "m3-top-small",
                                "Small".into(),
                                self.m3_top_bar.variant == TopAppBarVariant::Small,
                                |this, _| this.m3_top_bar.variant = TopAppBarVariant::Small,
                            ),
                            self.small_btn(
                                cx,
                                "m3-top-medium",
                                "Medium".into(),
                                self.m3_top_bar.variant == TopAppBarVariant::Medium,
                                |this, _| this.m3_top_bar.variant = TopAppBarVariant::Medium,
                            ),
                            self.small_btn(
                                cx,
                                "m3-top-large",
                                "Large".into(),
                                self.m3_top_bar.variant == TopAppBarVariant::Large,
                                |this, _| this.m3_top_bar.variant = TopAppBarVariant::Large,
                            ),
                            self.small_btn(
                                cx,
                                "m3-top-center",
                                "Center".into(),
                                self.m3_top_bar.variant == TopAppBarVariant::CenterAligned,
                                |this, _| this.m3_top_bar.variant = TopAppBarVariant::CenterAligned,
                            ),
                        ]),
                    ]),
                ),
                card(
                    pal,
                    "BottomAppBar",
                    self.active_code_component.as_deref() == Some("BottomAppBar"),
                    self.code_btn(cx, pal, "BottomAppBar"),
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(18.0))
                        .h(px(bottom_bar.height()))
                        .px(px(16.0))
                        .rounded(px(12.0))
                        .bg(pal.panel)
                        .children(
                            bottom_bar
                                .actions
                                .iter()
                                .map(|a| label(a.clone(), 19.0, pal.muted)),
                        )
                        .child(div().flex_1().into_any_element())
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_center()
                                .w(px(56.0))
                                .h(px(56.0))
                                .rounded(px(16.0))
                                .bg(theme_color(fab_bg))
                                .text_size(px(22.0))
                                .text_color(theme_color(fab_fg))
                                .child("＋")
                                .into_any_element(),
                        )
                        .into_any_element(),
                ),
                card(
                    pal,
                    "SearchBar",
                    self.active_code_component.as_deref() == Some("SearchBar"),
                    self.code_btn(cx, pal, "SearchBar"),
                    col(vec![
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(12.0))
                            .h(px(56.0))
                            .px(px(16.0))
                            .rounded(px(999.0))
                            .bg(pal.raised)
                            .shadow_sm()
                            .child(label("⌕", 18.0, pal.muted))
                            .child(label(
                                if self.m3_search.bar.query.is_empty() {
                                    self.m3_search.bar.placeholder.clone()
                                } else {
                                    self.m3_search.bar.query.clone()
                                },
                                14.0,
                                pal.fg,
                            ))
                            .child(div().flex_1().into_any_element())
                            .child(avatar(pal, "RM", pal.accent, 32.0))
                            .into_any_element(),
                        row(search_suggestions),
                        self.small_btn(
                            cx,
                            "m3-search-clear",
                            "Bersihkan kueri".into(),
                            false,
                            |this, _| {
                                this.m3_search.bar.clear();
                            },
                        ),
                    ]),
                ),
                card(
                    pal,
                    "Dialog",
                    self.active_code_component.as_deref() == Some("Dialog"),
                    self.code_btn(cx, pal, "Dialog"),
                    col(vec![
                        if self.m3_dialog.open {
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(10.0))
                                .p(px(24.0))
                                .rounded(px(28.0))
                                .bg(pal.raised)
                                .shadow_md()
                                .child(label(
                                    self.m3_dialog.icon.clone().unwrap_or_default(),
                                    22.0,
                                    pal.danger,
                                ))
                                .child(bold_label(self.m3_dialog.title.clone(), 17.0, pal.fg))
                                .child(label(self.m3_dialog.body.clone(), 13.0, pal.muted))
                                .child(row(vec![
                                    self.pill_btn(
                                        cx,
                                        "m3-dialog-dismiss",
                                        &Button::tonal(
                                            self.m3_dialog
                                                .dismiss_label
                                                .clone()
                                                .unwrap_or_default(),
                                        ),
                                        |this, _| {
                                            this.m3_dialog.dismiss();
                                            this.status = "Dialog dibatalkan".into();
                                        },
                                    ),
                                    self.pill_btn(
                                        cx,
                                        "m3-dialog-confirm",
                                        &Button::tonal(self.m3_dialog.confirm_label.clone()),
                                        |this, _| {
                                            this.m3_dialog.confirm();
                                            this.status = "Dialog dikonfirmasi".into();
                                        },
                                    ),
                                ]))
                                .into_any_element()
                        } else {
                            label("Dialog tertutup", 12.5, pal.muted)
                        },
                        self.small_btn(
                            cx,
                            "m3-dialog-open",
                            "Buka dialog".into(),
                            self.m3_dialog.open,
                            |this, _| {
                                this.m3_dialog.open = true;
                            },
                        ),
                    ]),
                ),
                card(
                    pal,
                    "BottomSheet",
                    self.active_code_component.as_deref() == Some("BottomSheet"),
                    self.code_btn(cx, pal, "BottomSheet"),
                    col(vec![
                        div()
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap(px(10.0))
                            .p(px(16.0))
                            .rounded_t(px(28.0))
                            .bg(pal.raised)
                            .shadow_md()
                            .child(
                                div()
                                    .w(px(32.0))
                                    .h(px(4.0))
                                    .rounded(px(999.0))
                                    .bg(pal.muted)
                                    .into_any_element(),
                            )
                            .child(bold_label(
                                self.m3_sheet.title.clone().unwrap_or_default(),
                                14.0,
                                pal.fg,
                            ))
                            .child(label(self.m3_sheet.body.clone(), 12.5, pal.muted))
                            .into_any_element(),
                        row(vec![
                            self.small_btn(
                                cx,
                                "m3-sheet-half",
                                "Setengah".into(),
                                (self.m3_sheet.expanded_fraction - 0.5).abs() < 0.01,
                                |this, _| this.m3_sheet.set_fraction(0.5),
                            ),
                            self.small_btn(
                                cx,
                                "m3-sheet-full",
                                "Penuh".into(),
                                self.m3_sheet.expanded_fraction > 0.9,
                                |this, _| this.m3_sheet.set_fraction(1.0),
                            ),
                            self.small_btn(
                                cx,
                                "m3-sheet-close",
                                "Tutup".into(),
                                !self.m3_sheet.open,
                                |this, _| this.m3_sheet.dismiss(),
                            ),
                        ]),
                    ]),
                ),
                card(
                    pal,
                    "Snackbar",
                    self.active_code_component.as_deref() == Some("Snackbar"),
                    self.code_btn(cx, pal, "Snackbar"),
                    col(vec![
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(12.0))
                            .px(px(16.0))
                            .py(px(12.0))
                            .rounded(px(4.0))
                            .bg(pal.hover)
                            .shadow_md()
                            .child(label(snackbar_text, 13.0, pal.fg))
                            .child(self.pill_btn(
                                cx,
                                "m3-snackbar-action",
                                &Button::tonal("Urungkan"),
                                |this, _| {
                                    this.m3_snackbars.dismiss_current();
                                    this.status = "Snackbar: Urungkan".into();
                                },
                            ))
                            .into_any_element(),
                        self.small_btn(
                            cx,
                            "m3-snackbar-show",
                            "Tampilkan lagi".into(),
                            false,
                            |this, _| {
                                this.m3_snackbars.show(
                                    Snackbar::new("Perubahan tersimpan").with_action("Urungkan"),
                                );
                            },
                        ),
                    ]),
                ),
                card(
                    pal,
                    "DatePicker",
                    self.active_code_component.as_deref() == Some("DatePicker"),
                    self.code_btn(cx, pal, "DatePicker"),
                    col(vec![
                        row(vec![
                            self.small_btn(cx, "m3-date-prev", "‹".into(), false, |this, _| {
                                this.m3_date.previous_month()
                            }),
                            bold_label(
                                format!("{} {}", date.month_name(), date.year),
                                14.0,
                                pal.fg,
                            ),
                            self.small_btn(cx, "m3-date-next", "›".into(), false, |this, _| {
                                this.m3_date.next_month()
                            }),
                        ]),
                        row(vec!["Min", "Sen", "Sel", "Rab", "Kam", "Jum", "Sab"]
                            .into_iter()
                            .map(|d| {
                                div()
                                    .w(px(36.0))
                                    .flex()
                                    .justify_center()
                                    .child(label(d, 11.0, pal.muted))
                                    .into_any_element()
                            })
                            .collect()),
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .w(px(252.0))
                            .children(calendar)
                            .into_any_element(),
                        label(
                            date.selected_text()
                                .unwrap_or_else(|| "Belum memilih tanggal".into()),
                            12.5,
                            pal.accent,
                        ),
                    ]),
                ),
                card(
                    pal,
                    "TimePicker",
                    self.active_code_component.as_deref() == Some("TimePicker"),
                    self.code_btn(cx, pal, "TimePicker"),
                    col(vec![
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .w(px(180.0))
                            .h(px(180.0))
                            .rounded(px(999.0))
                            .bg(pal.raised)
                            .child(bold_label(self.m3_time.text(), 30.0, pal.fg))
                            .into_any_element(),
                        row(vec![
                            self.small_btn(
                                cx,
                                "m3-time-minus",
                                "-15 mnt".into(),
                                false,
                                |this, _| this.m3_time.add_minutes(-15),
                            ),
                            self.small_btn(
                                cx,
                                "m3-time-plus",
                                "+15 mnt".into(),
                                false,
                                |this, _| this.m3_time.add_minutes(15),
                            ),
                            self.small_btn(
                                cx,
                                "m3-time-format",
                                if self.m3_time.use_24_hour {
                                    "24 jam".into()
                                } else {
                                    "12 jam".into()
                                },
                                false,
                                |this, _| {
                                    this.m3_time.use_24_hour = !this.m3_time.use_24_hour;
                                },
                            ),
                        ]),
                    ]),
                ),
                card(
                    pal,
                    "Carousel",
                    self.active_code_component.as_deref() == Some("Carousel"),
                    self.code_btn(cx, pal, "Carousel"),
                    col(vec![
                        row(vec![
                            div()
                                .flex()
                                .items_end()
                                .w(px(220.0))
                                .h(px(140.0))
                                .p(px(14.0))
                                .rounded(px(20.0))
                                .bg(pal.accent_bg)
                                .child(bold_label(carousel_title, 17.0, pal.fg))
                                .into_any_element(),
                            div()
                                .w(px(44.0))
                                .h(px(140.0))
                                .rounded(px(20.0))
                                .bg(pal.raised)
                                .into_any_element(),
                        ]),
                        row(vec![
                            self.small_btn(
                                cx,
                                "m3-carousel-prev",
                                "‹ Sebelumnya".into(),
                                false,
                                |this, _| {
                                    this.m3_carousel.previous_item();
                                },
                            ),
                            label(
                                format!(
                                    "{} / {}",
                                    self.m3_carousel.index + 1,
                                    self.m3_carousel.items.len()
                                ),
                                12.0,
                                pal.muted,
                            ),
                            self.small_btn(
                                cx,
                                "m3-carousel-next",
                                "Berikutnya ›".into(),
                                false,
                                |this, _| {
                                    this.m3_carousel.next_item();
                                },
                            ),
                        ]),
                    ]),
                ),
                card(
                    pal,
                    "ProgressIndicator",
                    self.active_code_component.as_deref() == Some("ProgressIndicator"),
                    self.code_btn(cx, pal, "ProgressIndicator"),
                    col(vec![
                        div()
                            .relative()
                            .h(px(4.0))
                            .w_full()
                            .rounded(px(999.0))
                            .bg(pal.hover)
                            .child(
                                div()
                                    .h(px(4.0))
                                    .w(px(CARD_INNER_WIDTH * self.m3_progress.fraction()))
                                    .rounded(px(999.0))
                                    .bg(pal.accent)
                                    .into_any_element(),
                            )
                            .into_any_element(),
                        row(vec![
                            label(
                                format!(
                                    "Linear {}%",
                                    (self.m3_progress.fraction() * 100.0).round() as i64
                                ),
                                12.0,
                                pal.muted,
                            ),
                            self.small_btn(
                                cx,
                                "m3-progress-dec",
                                "-10%".into(),
                                false,
                                |this, _| {
                                    let v = this.m3_progress.fraction() - 0.1;
                                    this.m3_progress.set_value(v);
                                },
                            ),
                            self.small_btn(
                                cx,
                                "m3-progress-inc",
                                "+10%".into(),
                                false,
                                |this, _| {
                                    let v = this.m3_progress.fraction() + 0.1;
                                    this.m3_progress.set_value(v);
                                },
                            ),
                            self.small_btn(
                                cx,
                                "m3-progress-kind",
                                match self.m3_progress.kind {
                                    ProgressKind::Linear => "Linear".into(),
                                    ProgressKind::Circular => "Sirkular".into(),
                                },
                                false,
                                |this, _| {
                                    this.m3_progress.kind = match this.m3_progress.kind {
                                        ProgressKind::Linear => ProgressKind::Circular,
                                        ProgressKind::Circular => ProgressKind::Linear,
                                    };
                                },
                            ),
                        ]),
                    ]),
                ),
            ],
        )
    }

    fn modal_overlay(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.pal();
        div()
            .id("modal-backdrop")
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .bg(rgba(0x0000_0080))
            .on_click(cx.listener(|this, _e, _w, cx| {
                this.modal.dismiss();
                cx.notify();
            }))
            .child(
                div()
                    .id("modal-panel")
                    .flex()
                    .flex_col()
                    .gap(px(12.0))
                    .w(px(380.0))
                    .p(px(20.0))
                    .rounded(px(12.0))
                    .bg(pal.panel)
                    .border_1()
                    .border_color(pal.border)
                    .on_click(cx.listener(|_this, _e, _w, cx| {
                        cx.stop_propagation();
                    }))
                    .child(bold_label(self.modal.title.clone(), 16.0, pal.fg))
                    .child(label(self.modal.body.clone(), 13.0, pal.muted))
                    .child(row(vec![
                        self.btn(
                            cx,
                            "modal-cancel",
                            "Batal".into(),
                            pal.raised,
                            pal.fg,
                            |this, _cx| {
                                this.modal.dismiss();
                                this.status = "Modal dibatalkan".into();
                            },
                        ),
                        self.btn(
                            cx,
                            "modal-confirm",
                            "Hapus".into(),
                            pal.danger,
                            pal.bg,
                            |this, _cx| {
                                this.modal.dismiss();
                                this.status = "Modal: Hapus dikonfirmasi (contoh)".into();
                            },
                        ),
                    ]))
                    .into_any_element(),
            )
            .into_any_element()
    }
}

fn when_dirty_dot(pal: Pal, dirty: bool) -> AnyElement {
    dot(if dirty { pal.warning } else { pal.accent }, 8.0)
}

impl Render for ShowcaseView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let pal = self.pal();
        let dark = self.theme.is_dark;
        let catalog = div()
            .id("catalog-scroll")
            .flex()
            .flex_col()
            .gap(px(26.0))
            .flex_1()
            .min_w_0()
            .h_full()
            .p(px(18.0))
            .overflow_y_scroll()
            .child(col(vec![
                bold_label("Katalog 68 Komponen", 22.0, pal.fg),
                label(
                    "Bentuk GPUI sungguhan, tema Hutan — klik komponen untuk coba, klik </> untuk lihat contoh kode Rust.",
                    13.0,
                    pal.muted,
                ),
            ]))
            .child(self.section_dasar(cx))
            .child(self.section_kontrol(cx))
            .child(self.section_navigasi(cx))
            .child(self.section_overlay(cx))
            .child(self.section_data(cx))
            .child(self.section_kolab_diag(cx))
            .child(self.section_material3(cx))
            .child(self.section_kustomisasi(cx))
            .child(self.section_editor_comp(cx))
            .into_any_element();
        let editor = self.editor_panel(cx);
        let mut root = div()
            .id("showcase-root")
            .relative()
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _window, cx| {
                this.on_key(event, cx);
            }))
            .flex()
            .flex_col()
            .size_full()
            .bg(pal.bg)
            .text_color(pal.fg)
            .font_family(UI_FONT)
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .px(px(16.0))
                    .py(px(10.0))
                    .bg(pal.panel)
                    .border_b_1()
                    .border_color(pal.border)
                    .child(row(vec![
                        label("🌿", 17.0, pal.accent),
                        bold_label("Nyawit Editor Components", 15.0, pal.fg),
                        pill("GPUI native".into(), pal.accent, pal.accent_bg),
                    ]))
                    .child(row(vec![
                        label(self.status.clone(), 12.0, pal.muted),
                        self.btn(
                            cx,
                            "theme-toggle",
                            if dark {
                                "☀ Hutan Siang".into()
                            } else {
                                "🌙 Hutan Malam".into()
                            },
                            pal.raised,
                            pal.fg,
                            |this, _cx| {
                                this.toggle_theme();
                            },
                        ),
                    ]))
                    .into_any_element(),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_1()
                    .min_h_0()
                    .child(catalog)
                    .child(editor)
                    .into_any_element(),
            );
        if self.modal.open {
            root = root.child(self.modal_overlay(cx));
        }
        root
    }
}

/// Membuka jendela showcase native (katalog 68 komponen + editor).
///
/// Dipakai binary `nyawit-showcase`; aplikasi lain bisa membuat
/// [`ShowcaseView`] sendiri di jendelanya.
pub fn run_showcase() {
    gpui_platform::application().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(1320.0), px(860.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(900.0), px(560.0))),
                titlebar: Some(TitlebarOptions {
                    title: Some("Nyawit Editor Components — Showcase GPUI".into()),
                    ..Default::default()
                }),
                app_id: Some("dev.nyawit.editor.showcase".to_string()),
                ..Default::default()
            },
            |window, cx| {
                let view = cx.new(ShowcaseView::new);
                let focus = view.read(cx).focus_handle();
                window.focus(&focus, cx);
                view
            },
        )
        .detach();
        cx.activate(true);
    });
}
