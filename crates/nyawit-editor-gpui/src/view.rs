//! Render GPUI native: katalog 49 komponen + panel editor kode.
//!
//! Semua bentuk digambar sebagai element GPUI sungguhan (`div` berlapis
//! dengan warna tema Hutan), bukan mockup: tombol bisa diklik, saklar
//! berbalik, tab/list/radio/segmented/pagination/accordion berubah,
//! slider & progress bergerak, dropdown/modal/banner/notification
//! membuka-menutup, text field dan editor menerima ketikan keyboard.

use gpui::{
    div, prelude::*, px, rgba, size, AnyElement, App, Bounds, Context, FocusHandle, FontWeight,
    Hsla, KeyDownEvent, Render, SharedString, TitlebarOptions, Window, WindowBounds, WindowOptions,
};
use nyawit_components::general::{
    Accordion, AccordionItem, Pagination, ProgressBar, RadioGroup, SegmentedControl, Slider,
    Splitter,
};
use nyawit_components::{
    Banner, Checkbox, DataTable, List, ListItem, Menu, MenuItem, Modal, Tab, TabBar, TextField,
    Toggle, Tone,
};
use nyawit_editor_theme::{Color, Theme};

use crate::{Action, EditorElementModel, GpuiEditorAdapter, Language};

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

fn card(pal: Pal, title: &str, body: AnyElement) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .w(px(338.0))
        .p(px(14.0))
        .rounded(px(10.0))
        .bg(pal.panel)
        .border_1()
        .border_color(pal.border)
        .child(
            div()
                .text_size(px(10.5))
                .text_color(pal.faint)
                .font_family(UI_FONT)
                .font_weight(FontWeight::BOLD)
                .child(title.to_uppercase()),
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

fn pill(pal: Pal, text: String, fg: Hsla, bg: Hsla) -> AnyElement {
    let _ = pal;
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

/// Sasaran ketikan keyboard saat ini.
#[derive(Clone, Copy, PartialEq, Eq)]
enum FocusTarget {
    None,
    Editor,
    TextField,
}

const SAMPLE_CODE: &str = "// Nyawit Editor — ketik di sini!\nuse std::collections::HashMap;\n\n#[derive(Debug)]\nstruct Hutan {\n    nama: String,\n    pohon: u32,\n    sehat: bool,\n}\n\nimpl Hutan {\n    fn tanam(&mut self, jumlah: u32) {\n        self.pohon += jumlah;\n        println!(\"{}: {} pohon\", self.nama, self.pohon);\n    }\n}\n\nfn main() {\n    let mut hutan = Hutan {\n        nama: \"Rimba Nyawit\".to_string(),\n        pohon: 1_250,\n        sehat: true,\n    };\n    hutan.tanam(75);\n    let status = if hutan.sehat { \"hijau\" } else { \"kritis\" };\n    println!(\"status hutan: {status}\");\n}\n";

/// View showcase: katalog 49 komponen (kiri, bisa digulir) + editor
/// kode sungguhan (kanan) dalam satu jendela GPUI.
pub struct ShowcaseView {
    focus_handle: FocusHandle,
    theme: Theme,
    target: FocusTarget,
    status: String,
    clicks: u32,
    chip_selected: bool,
    toggle: Toggle,
    switch: Toggle,
    checkbox: Checkbox,
    tab_bar: TabBar,
    list: List,
    tree_expanded: bool,
    dropdown: Menu,
    modal: Modal,
    banner: Banner,
    notification_visible: bool,
    table: DataTable,
    text_field: TextField,
    progress: ProgressBar,
    slider: Slider,
    radio: RadioGroup,
    segmented: SegmentedControl,
    pagination: Pagination,
    accordion: Accordion,
    splitter: Splitter,
    completion_selected: usize,
    editor: GpuiEditorAdapter,
}

impl ShowcaseView {
    /// Membuat showcase dengan tema Hutan Malam dan state awal katalog.
    pub fn new(cx: &mut Context<Self>) -> Self {
        let mut editor = GpuiEditorAdapter::with_text(SAMPLE_CODE, Language::Rust);
        editor.set_visible_line_count(30);
        let mut accordion = Accordion::new(vec![
            AccordionItem::new("Apa itu Nyawit?", "Library komponen clean-room Nyawit Dev."),
            AccordionItem::new("Lisensi?", "GPL-3.0-or-later, pilihan pemilik."),
            AccordionItem::new("Render?", "GPUI native, tema Hutan."),
        ]);
        accordion.expand(0);
        let mut checkbox = Checkbox::new("Tampilkan minimap");
        checkbox.checked = true;
        Self {
            focus_handle: cx.focus_handle(),
            theme: Theme::hutan_malam(),
            target: FocusTarget::Editor,
            status: "Klik komponen, atau langsung ketik di editor →".to_owned(),
            clicks: 0,
            chip_selected: true,
            toggle: Toggle {
                on: true,
                disabled: false,
            },
            switch: Toggle {
                on: false,
                disabled: false,
            },
            checkbox,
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
                ],
                active: 0,
            },
            list: List {
                items: vec![
                    ListItem::new("nyawit-editor-core"),
                    ListItem::new("nyawit-components"),
                    ListItem::new("nyawit-editor-gpui"),
                    ListItem::new("nyawit-editor-theme"),
                ],
                highlighted: Some(1),
            },
            tree_expanded: true,
            dropdown: Menu {
                items: vec![
                    MenuItem::new("Buka berkas"),
                    MenuItem::new("Simpan"),
                    MenuItem::separator(),
                    MenuItem::new("Tutup"),
                ],
                open: false,
                highlighted: 0,
            },
            modal: {
                let mut modal = Modal::new(
                    "Hapus berkas?",
                    "Berkas contoh.rs akan dihapus permanen dari workspace.",
                );
                modal.open = false;
                modal
            },
            banner: Banner {
                message: "Tema Hutan Malam aktif".into(),
                tone: Tone::Accent,
                dismissible: true,
                dismissed: false,
            },
            notification_visible: true,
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
            text_field: {
                let mut field = TextField::new("Ketik nama proyek…");
                field.value = "nyawit-editor".into();
                field
            },
            progress: ProgressBar::new(0.65),
            slider: Slider::new(65.0, 0.0, 100.0),
            radio: RadioGroup::from_labels(["Hutan", "Sungai", "Gunung"]),
            segmented: SegmentedControl::from_labels(["Hari", "Minggu", "Bulan"]),
            pagination: Pagination::new(12),
            accordion,
            splitter: Splitter::new(0.42),
            completion_selected: 1,
            editor,
        }
    }

    /// Handle fokus jendela untuk showcase ini.
    pub fn focus_handle(&self) -> FocusHandle {
        self.focus_handle.clone()
    }

    fn pal(&self) -> Pal {
        Pal::from_theme(&self.theme)
    }

    fn on_key(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) {
        let key = event.keystroke.key.as_str();
        let modifiers = event.keystroke.modifiers;
        match self.target {
            FocusTarget::Editor => {
                let extend = modifiers.shift;
                let action = if modifiers.control || modifiers.platform {
                    match key {
                        "z" if modifiers.shift => Some(Action::Redo),
                        "z" => Some(Action::Undo),
                        "y" => Some(Action::Redo),
                        "a" => Some(Action::SelectAll),
                        "s" => {
                            self.status = "Editor: tersimpan (contoh)".into();
                            None
                        }
                        _ => None,
                    }
                } else {
                    match key {
                        "left" => Some(Action::MoveLeft { extend }),
                        "right" => Some(Action::MoveRight { extend }),
                        "up" => Some(Action::MoveUp { extend }),
                        "down" => Some(Action::MoveDown { extend }),
                        "home" => Some(Action::MoveLineStart { extend }),
                        "end" => Some(Action::MoveLineEnd { extend }),
                        "backspace" => Some(Action::DeleteBackward),
                        "delete" => Some(Action::DeleteForward),
                        "enter" => Some(Action::Insert("\n".into())),
                        "tab" => Some(Action::Insert("    ".into())),
                        "escape" => {
                            self.target = FocusTarget::None;
                            None
                        }
                        _ => event
                            .keystroke
                            .key_char
                            .clone()
                            .filter(|text| !text.is_empty())
                            .map(Action::Insert),
                    }
                };
                if let Some(action) = action {
                    self.editor.handle_action(action);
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
            .px(px(14.0))
            .rounded(px(7.0))
            .bg(bg)
            .border_1()
            .border_color(pal.border)
            .text_size(px(13.0))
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
        let chip_bg = if self.chip_selected {
            pal.accent_bg
        } else {
            pal.raised
        };
        let chip_fg = if self.chip_selected {
            pal.accent
        } else {
            pal.muted
        };
        section(
            pal,
            "Dasar",
            vec![
                card(
                    pal,
                    "Label",
                    col(vec![
                        bold_label("Hutan Malam", 17.0, pal.fg),
                        label("Label biasa 13px", 13.0, pal.fg),
                        label("Label redup / keterangan", 12.0, pal.muted),
                        label("Label aksen", 12.0, pal.tone(Tone::Accent, &theme)),
                    ]),
                ),
                card(
                    pal,
                    "Icon",
                    row(["⌂", "⚙", "⌕", "✎", "⎇", "⚠"]
                        .iter()
                        .map(|glyph| {
                            div()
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
                                .child((*glyph).to_owned())
                                .into_any_element()
                        })
                        .collect()),
                ),
                card(
                    pal,
                    "Divider",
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
                    row(vec![
                        avatar(pal, "RM", pal.accent, 40.0),
                        avatar(pal, "ND", pal.info, 34.0),
                        avatar(pal, "SW", pal.warning, 28.0),
                        col(vec![
                            bold_label("Ringga Mungo", 13.0, pal.fg),
                            row(vec![dot(pal.accent, 8.0), label("online", 11.5, pal.muted)]),
                        ]),
                    ]),
                ),
                card(
                    pal,
                    "Chip",
                    row(vec![
                        div()
                            .id("chip-rust")
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(6.0))
                            .px(px(10.0))
                            .py(px(4.0))
                            .rounded(px(999.0))
                            .bg(chip_bg)
                            .border_1()
                            .border_color(if self.chip_selected {
                                pal.accent
                            } else {
                                pal.border
                            })
                            .text_size(px(12.0))
                            .text_color(chip_fg)
                            .font_family(UI_FONT)
                            .font_weight(FontWeight::SEMIBOLD)
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _e, _w, cx| {
                                this.chip_selected = !this.chip_selected;
                                this.status = format!(
                                    "Chip Rust {}",
                                    if this.chip_selected {
                                        "aktif"
                                    } else {
                                        "nonaktif"
                                    }
                                );
                                cx.notify();
                            }))
                            .child("Rust  ×")
                            .into_any_element(),
                        pill(pal, "GPUI".into(), pal.info, pal.raised),
                        pill(pal, "GPL-3.0".into(), pal.warning, pal.raised),
                    ]),
                ),
            ],
        )
    }

    fn section_kontrol(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.pal();
        let toggle_on = self.toggle.on;
        let switch_on = self.switch.on;
        let checked = self.checkbox.checked;
        section(
            pal,
            "Kontrol",
            vec![
                card(
                    pal,
                    "Button",
                    col(vec![
                        row(vec![
                            self.btn(
                                cx,
                                "btn-primary",
                                format!("Simpan ({})", self.clicks),
                                pal.accent,
                                pal.on_accent,
                                |this, _cx| {
                                    this.clicks += 1;
                                    this.status = format!("Tombol Simpan diklik {}×", this.clicks);
                                },
                            ),
                            self.btn(
                                cx,
                                "btn-secondary",
                                "Batal".into(),
                                pal.raised,
                                pal.fg,
                                |this, _cx| this.status = "Tombol Batal diklik".into(),
                            ),
                            self.btn(
                                cx,
                                "btn-danger",
                                "Hapus".into(),
                                pal.danger,
                                pal.bg,
                                |this, _cx| this.status = "Tombol Hapus diklik".into(),
                            ),
                        ]),
                        row(vec![
                            div()
                                .flex()
                                .items_center()
                                .h(px(30.0))
                                .px(px(14.0))
                                .rounded(px(7.0))
                                .bg(pal.raised)
                                .opacity(0.45)
                                .text_size(px(13.0))
                                .text_color(pal.muted)
                                .font_family(UI_FONT)
                                .child("Nonaktif")
                                .into_any_element(),
                            label("⟳ Memuat…", 12.5, pal.muted),
                        ]),
                    ]),
                ),
                card(
                    pal,
                    "IconButton",
                    row(["＋", "⟳", "⚙", "✕"]
                        .iter()
                        .enumerate()
                        .map(|(index, glyph)| {
                            self.btn(
                                cx,
                                &format!("icon-btn-{index}"),
                                (*glyph).to_owned(),
                                pal.raised,
                                pal.fg,
                                move |this, _cx| {
                                    this.status = format!("IconButton #{index} diklik");
                                },
                            )
                        })
                        .collect()),
                ),
                card(
                    pal,
                    "Toggle",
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
                    row(vec![
                        self.switch_el(cx, "switch-main", switch_on, |this, _cx| {
                            this.switch.flip();
                            this.status = format!(
                                "Switch mode gelap {}",
                                if this.switch.on { "hidup" } else { "mati" }
                            );
                        }),
                        label("Mode gelap", 13.0, pal.fg),
                    ]),
                ),
                card(
                    pal,
                    "Checkbox",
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
                                "Checkbox {}",
                                if this.checkbox.checked {
                                    "tercentang"
                                } else {
                                    "kosong"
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
                        .child(label("Tampilkan minimap", 13.0, pal.fg))
                        .into_any_element(),
                ),
                card(
                    pal,
                    "Tooltip",
                    col(vec![div()
                        .flex()
                        .flex_col()
                        .items_start()
                        .gap(px(5.0))
                        .child(
                            div()
                                .px(px(9.0))
                                .py(px(5.0))
                                .rounded(px(6.0))
                                .bg(pal.hover)
                                .border_1()
                                .border_color(pal.border)
                                .text_size(px(11.5))
                                .text_color(pal.fg)
                                .font_family(UI_FONT)
                                .child("Simpan berkas (Ctrl+S)"),
                        )
                        .child(
                            div()
                                .ml(px(18.0))
                                .w(px(9.0))
                                .h(px(9.0))
                                .bg(pal.hover)
                                .border_1()
                                .border_color(pal.border)
                                .into_any_element(),
                        )
                        .child(self.btn(
                            cx,
                            "btn-tooltip",
                            "💾 Simpan".into(),
                            pal.raised,
                            pal.fg,
                            |this, _cx| this.status = "Tooltip: Simpan berkas (Ctrl+S)".into(),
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
        let tabs: Vec<AnyElement> = self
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
                    .gap(px(7.0))
                    .px(px(12.0))
                    .py(px(7.0))
                    .rounded(px(7.0))
                    .bg(if active { pal.accent_bg } else { pal.raised })
                    .border_1()
                    .border_color(if active { pal.accent } else { pal.border })
                    .text_size(px(12.5))
                    .text_color(if active { pal.fg } else { pal.muted })
                    .font_family(UI_FONT)
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _e, _w, cx| {
                        this.tab_bar.activate(index);
                        this.status = format!("Tab aktif: {}", this.tab_bar.tabs[index].title);
                        cx.notify();
                    }))
                    .when(tab.dirty, |el| el.child(dot(pal.warning, 7.0)))
                    .child(tab.title.clone())
                    .child(label("×", 12.0, pal.faint))
                    .into_any_element()
            })
            .collect();
        let list_rows: Vec<AnyElement> = self
            .list
            .items
            .iter()
            .enumerate()
            .map(|(index, item)| {
                let selected = self.list.highlighted == Some(index);
                div()
                    .id(SharedString::from(format!("list-{index}")))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(8.0))
                    .px(px(10.0))
                    .py(px(7.0))
                    .rounded(px(6.0))
                    .bg(if selected { pal.accent_bg } else { pal.panel })
                    .text_size(px(12.5))
                    .text_color(if selected { pal.fg } else { pal.muted })
                    .font_family(MONO_FONT)
                    .cursor_pointer()
                    .hover(|style| style.bg(pal.hover))
                    .on_click(cx.listener(move |this, _e, _w, cx| {
                        this.list.highlighted = Some(index);
                        this.status = format!("List: {}", this.list.items[index].label);
                        cx.notify();
                    }))
                    .child(label("▣", 12.0, pal.accent))
                    .child(item.label.clone())
                    .into_any_element()
            })
            .collect();
        let crumbs: Vec<AnyElement> = ["nyawit-dev", "nyawit-editor", "crates", "gpui"]
            .iter()
            .enumerate()
            .flat_map(|(index, name)| {
                let last = index == 3;
                let mut items = vec![div()
                    .id(SharedString::from(format!("crumb-{index}")))
                    .px(px(4.0))
                    .py(px(2.0))
                    .rounded(px(4.0))
                    .text_size(px(12.5))
                    .text_color(if last { pal.fg } else { pal.info })
                    .font_family(UI_FONT)
                    .font_weight(if last {
                        FontWeight::SEMIBOLD
                    } else {
                        FontWeight::NORMAL
                    })
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _e, _w, cx| {
                        this.status = format!("Breadcrumb ke-{index} diklik");
                        cx.notify();
                    }))
                    .child((*name).to_owned())
                    .into_any_element()];
                if !last {
                    items.push(label("›", 12.5, pal.faint));
                }
                items
            })
            .collect();
        let pages: Vec<AnyElement> = (1..=5usize)
            .map(|page| {
                let active = page == self.pagination.page;
                div()
                    .id(SharedString::from(format!("page-{page}")))
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(px(30.0))
                    .h(px(30.0))
                    .rounded(px(7.0))
                    .bg(if active { pal.accent } else { pal.raised })
                    .border_1()
                    .border_color(pal.border)
                    .text_size(px(12.5))
                    .text_color(if active { pal.on_accent } else { pal.muted })
                    .font_family(UI_FONT)
                    .font_weight(FontWeight::SEMIBOLD)
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _e, _w, cx| {
                        this.pagination.set_page(page);
                        this.status = format!("Halaman {}", this.pagination.page);
                        cx.notify();
                    }))
                    .child(page.to_string())
                    .into_any_element()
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
                    .flex()
                    .items_center()
                    .justify_center()
                    .px(px(16.0))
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
        let tree_rows = if self.tree_expanded {
            vec![
                ("▾ 📁 crates", 0.0, true),
                ("📁 nyawit-components", 18.0, false),
                ("📄 lib.rs", 36.0, false),
                ("📁 nyawit-editor-gpui", 18.0, false),
                ("📄 view.rs", 36.0, false),
            ]
        } else {
            vec![("▸ 📁 crates", 0.0, true)]
        };
        section(
            pal,
            "Navigasi",
            vec![
                card(
                    pal,
                    "Tab",
                    row(vec![div()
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
                        .child(dot(pal.warning, 7.0))
                        .child("main.rs  ×")
                        .into_any_element()]),
                ),
                card(pal, "TabBar", row(tabs)),
                card(pal, "List", col(list_rows)),
                card(
                    pal,
                    "TreeView",
                    col(tree_rows
                        .into_iter()
                        .enumerate()
                        .map(|(index, (text, indent, root))| {
                            div()
                                .id(SharedString::from(format!("tree-{index}")))
                                .flex()
                                .flex_row()
                                .px(px(8.0 + indent))
                                .py(px(4.0))
                                .rounded(px(5.0))
                                .text_size(px(12.5))
                                .text_color(if root { pal.fg } else { pal.muted })
                                .font_family(MONO_FONT)
                                .cursor_pointer()
                                .hover(|style| style.bg(pal.hover))
                                .on_click(cx.listener(move |this, _e, _w, cx| {
                                    if root {
                                        this.tree_expanded = !this.tree_expanded;
                                        this.status = "TreeView crates dibuka/tutup".into();
                                    }
                                    cx.notify();
                                }))
                                .child(text.to_owned())
                                .into_any_element()
                        })
                        .collect()),
                ),
                card(
                    pal,
                    "Scrollbar",
                    row(vec![
                        col(vec![
                            label("Isi yang bisa digulir", 12.5, pal.muted),
                            label("baris 1 · baris 2 · baris 3", 12.0, pal.faint),
                            label("thumb menunjukkan posisi", 12.0, pal.faint),
                        ]),
                        div()
                            .flex()
                            .flex_col()
                            .w(px(10.0))
                            .h(px(76.0))
                            .rounded(px(999.0))
                            .bg(pal.raised)
                            .child(
                                div()
                                    .w(px(10.0))
                                    .h(px(30.0))
                                    .rounded(px(999.0))
                                    .bg(pal.accent)
                                    .into_any_element(),
                            )
                            .into_any_element(),
                    ]),
                ),
                card(pal, "Breadcrumb", row(crumbs)),
                card(
                    pal,
                    "Pagination",
                    row({
                        let mut items = vec![self.btn(
                            cx,
                            "page-prev",
                            "‹".into(),
                            pal.raised,
                            pal.fg,
                            |this, _cx| {
                                this.pagination.previous_page();
                                this.status = format!("Halaman {}", this.pagination.page);
                            },
                        )];
                        items.extend(pages);
                        items.push(self.btn(
                            cx,
                            "page-next",
                            "›".into(),
                            pal.raised,
                            pal.fg,
                            |this, _cx| {
                                this.pagination.next_page();
                                this.status = format!("Halaman {}", this.pagination.page);
                            },
                        ));
                        items
                    }),
                ),
                card(
                    pal,
                    "SegmentedControl",
                    div()
                        .flex()
                        .flex_row()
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

    fn menu_panel(&self, cx: &mut Context<Self>, id_prefix: &str) -> AnyElement {
        let pal = self.pal();
        let items: Vec<AnyElement> = self
            .dropdown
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
                let highlighted = index == self.dropdown.highlighted;
                div()
                    .id(SharedString::from(format!("{id_prefix}-{index}")))
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .px(px(12.0))
                    .py(px(7.0))
                    .rounded(px(6.0))
                    .bg(if highlighted {
                        pal.accent_bg
                    } else {
                        pal.raised
                    })
                    .text_size(px(12.5))
                    .text_color(pal.fg)
                    .font_family(UI_FONT)
                    .cursor_pointer()
                    .hover(|style| style.bg(pal.hover))
                    .on_click(cx.listener(move |this, _e, _w, cx| {
                        this.dropdown.highlighted = index;
                        this.dropdown.open = false;
                        this.status = format!("Menu: {}", this.dropdown.items[index].label);
                        cx.notify();
                    }))
                    .child(item.label.clone())
                    .child(label(
                        match index {
                            0 => "Ctrl+O",
                            1 => "Ctrl+S",
                            _ => "",
                        },
                        11.0,
                        pal.faint,
                    ))
                    .into_any_element()
            })
            .collect();
        div()
            .flex()
            .flex_col()
            .gap(px(2.0))
            .w(px(220.0))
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
                .px(px(12.0))
                .py(px(9.0))
                .rounded(px(8.0))
                .bg(pal.accent_bg)
                .border_1()
                .border_color(pal.accent)
                .child(label("🌿 Tema Hutan Malam aktif", 12.5, pal.fg))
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
                .gap(px(10.0))
                .p(px(12.0))
                .rounded(px(9.0))
                .bg(pal.raised)
                .border_1()
                .border_color(pal.border)
                .child(dot(pal.accent, 10.0))
                .child(col(vec![
                    bold_label("Build berhasil", 13.0, pal.fg),
                    label("49 komponen ter-render GPUI.", 12.0, pal.muted),
                ]))
                .child(
                    div()
                        .id("notification-close")
                        .text_size(px(13.0))
                        .text_color(pal.muted)
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _e, _w, cx| {
                            this.notification_visible = false;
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
        section(
            pal,
            "Overlay",
            vec![
                card(
                    pal,
                    "Dropdown",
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
                                this.dropdown.open = !this.dropdown.open;
                            },
                        )];
                        if dropdown_open {
                            items.push(self.menu_panel(cx, "dropdown-item"));
                        }
                        items
                    }),
                ),
                card(pal, "ContextMenu", self.menu_panel(cx, "context-item")),
                card(
                    pal,
                    "Popover",
                    col(vec![
                        div()
                            .p(px(12.0))
                            .rounded(px(9.0))
                            .bg(pal.raised)
                            .border_1()
                            .border_color(pal.border)
                            .child(col(vec![
                                bold_label("nyawit-editor-gpui", 13.0, pal.fg),
                                label(
                                    "Render native katalog + editor, tema Hutan.",
                                    12.0,
                                    pal.muted,
                                ),
                            ]))
                            .into_any_element(),
                        label("▲ menempel ke pemicunya", 11.5, pal.faint),
                    ]),
                ),
                card(
                    pal,
                    "Modal",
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
                                this.status = "Modal dibuka".into();
                            },
                        ),
                    ]),
                ),
                card(pal, "Notification", notification),
                card(pal, "Banner", banner),
                card(
                    pal,
                    "Callout",
                    div()
                        .flex()
                        .flex_row()
                        .gap(px(10.0))
                        .p(px(12.0))
                        .rounded(px(8.0))
                        .bg(pal.accent_bg)
                        .border_l_2()
                        .border_color(pal.accent)
                        .child(label("💡", 14.0, pal.accent))
                        .child(col(vec![
                            bold_label("Tips", 12.5, pal.fg),
                            label(
                                "Klik editor di kanan lalu ketik; Ctrl+Z untuk undo.",
                                12.0,
                                pal.muted,
                            ),
                        ]))
                        .into_any_element(),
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
                        this.status = "DataTable diurutkan (klik header)".into();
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
            table_rows.push(
                div()
                    .flex()
                    .flex_row()
                    .bg(if row_index % 2 == 0 {
                        pal.panel
                    } else {
                        pal.raised
                    })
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
        let field_text = if self.text_field.value.is_empty() {
            self.text_field.placeholder.clone()
        } else {
            format!(
                "{}{}",
                self.text_field.value,
                if field_focused { "▏" } else { "" }
            )
        };
        let progress_fraction = self.progress.fraction();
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
                    .py(px(9.0))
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
                            .py(px(8.0))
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
        let splitter_first = self.splitter.first_size(300.0);
        section(
            pal,
            "Data & Masukan",
            vec![
                card(
                    pal,
                    "DataTable",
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
                    col(vec![
                        div()
                            .id("text-field-main")
                            .flex()
                            .flex_row()
                            .items_center()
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
                            .into_any_element(),
                        label("Klik lalu ketik; Enter/Esc selesai.", 11.5, pal.faint),
                    ]),
                ),
                card(
                    pal,
                    "ProgressBar",
                    col(vec![
                        row(vec![
                            bold_label("Mengunduh tema", 12.5, pal.fg),
                            label(
                                format!("{:.0}%", progress_fraction * 100.0),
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
                                    .w(px(300.0 * progress_fraction))
                                    .rounded(px(999.0))
                                    .bg(pal.accent)
                                    .into_any_element(),
                            )
                            .into_any_element(),
                        row(vec![
                            self.btn(
                                cx,
                                "progress-minus",
                                "−10%".into(),
                                pal.raised,
                                pal.fg,
                                |this, _cx| {
                                    this.progress.advance(-0.1);
                                },
                            ),
                            self.btn(
                                cx,
                                "progress-plus",
                                "+10%".into(),
                                pal.raised,
                                pal.fg,
                                |this, _cx| {
                                    this.progress.advance(0.1);
                                },
                            ),
                        ]),
                    ]),
                ),
                card(
                    pal,
                    "Spinner",
                    row(vec![
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(4.0))
                            .children(
                                (0..8)
                                    .map(|index| {
                                        div()
                                            .w(px(7.0))
                                            .h(px(7.0))
                                            .rounded(px(999.0))
                                            .bg(pal.accent)
                                            .opacity(0.15 + 0.85 * (index as f32 / 7.0))
                                            .into_any_element()
                                    })
                                    .collect::<Vec<_>>(),
                            )
                            .into_any_element(),
                        label("Memuat katalog…", 12.5, pal.muted),
                    ]),
                ),
                card(
                    pal,
                    "Slider",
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
                                            .w(px(292.0 * slider_fraction))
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
                            self.btn(
                                cx,
                                "slider-minus",
                                "−".into(),
                                pal.raised,
                                pal.fg,
                                |this, _cx| {
                                    this.slider.increment_by(-5);
                                },
                            ),
                            self.btn(
                                cx,
                                "slider-plus",
                                "+".into(),
                                pal.raised,
                                pal.fg,
                                |this, _cx| {
                                    this.slider.increment_by(5);
                                },
                            ),
                        ]),
                    ]),
                ),
                card(pal, "RadioGroup", col(radio_rows)),
                card(pal, "Accordion", col(accordion_rows)),
                card(
                    pal,
                    "Splitter",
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
                                    .child("Panel kiri")
                                    .into_any_element(),
                            )
                            .child(
                                div()
                                    .id("splitter-handle")
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .w(px(10.0))
                                    .h_full()
                                    .bg(pal.hover)
                                    .text_size(px(11.0))
                                    .text_color(pal.muted)
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _e, _w, cx| {
                                        let next = if this.splitter.ratio > 0.6 {
                                            0.3
                                        } else {
                                            this.splitter.ratio + 0.12
                                        };
                                        this.splitter.set_ratio(next);
                                        this.status = "Splitter digeser".into();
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
                        label("Klik pegangan ⋮ untuk menggeser.", 11.5, pal.faint),
                    ]),
                ),
                card(
                    pal,
                    "Thumbnail",
                    col(vec![
                        div()
                            .flex()
                            .flex_col()
                            .items_center()
                            .justify_center()
                            .gap(px(2.0))
                            .h(px(84.0))
                            .rounded(px(8.0))
                            .bg(pal.accent_bg)
                            .border_1()
                            .border_color(pal.border)
                            .child(label("☀", 20.0, pal.warning))
                            .child(label("▲ ▲", 22.0, pal.accent))
                            .into_any_element(),
                        label("hutan.png · 240×160", 11.5, pal.faint),
                    ]),
                ),
                card(
                    pal,
                    "MarkdownPreview",
                    col(vec![
                        bold_label("# Nyawit Editor", 16.0, pal.fg),
                        label("Komponen **clean-room** tema Hutan.", 12.5, pal.muted),
                        div()
                            .px(px(10.0))
                            .py(px(7.0))
                            .rounded(px(6.0))
                            .bg(pal.bg)
                            .border_1()
                            .border_color(pal.border)
                            .text_size(px(11.5))
                            .text_color(pal.accent)
                            .font_family(MONO_FONT)
                            .child("cargo run -p nyawit-showcase")
                            .into_any_element(),
                    ]),
                ),
            ],
        )
    }

    fn section_kolab_diag(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.pal();
        let _ = cx;
        section(
            pal,
            "Kolaborasi, Agen, Diagnostik & Git",
            vec![
                card(
                    pal,
                    "Facepile",
                    row(vec![
                        div()
                            .flex()
                            .flex_row()
                            .child(avatar(pal, "RM", pal.accent, 32.0))
                            .child(
                                div()
                                    .ml(px(-9.0))
                                    .child(avatar(pal, "ND", pal.info, 32.0))
                                    .into_any_element(),
                            )
                            .child(
                                div()
                                    .ml(px(-9.0))
                                    .child(avatar(pal, "SW", pal.warning, 32.0))
                                    .into_any_element(),
                            )
                            .child(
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
                                    .child("+4")
                                    .into_any_element(),
                            )
                            .into_any_element(),
                        label("7 orang di berkas ini", 12.0, pal.muted),
                    ]),
                ),
                card(
                    pal,
                    "ParticipantAvatar",
                    row(vec![
                        div()
                            .relative()
                            .child(avatar(pal, "RM", pal.accent, 40.0))
                            .child(
                                div()
                                    .absolute()
                                    .right(px(0.0))
                                    .bottom(px(0.0))
                                    .w(px(12.0))
                                    .h(px(12.0))
                                    .rounded(px(999.0))
                                    .bg(pal.accent)
                                    .border_1()
                                    .border_color(pal.panel)
                                    .into_any_element(),
                            )
                            .into_any_element(),
                        col(vec![
                            bold_label("Ringga", 13.0, pal.fg),
                            label("sedang mengedit main.rs", 11.5, pal.muted),
                        ]),
                    ]),
                ),
                card(
                    pal,
                    "AgentPanel",
                    col(vec![
                        row(vec![
                            label("🤖", 14.0, pal.accent),
                            bold_label("Agen Nyawit", 12.5, pal.fg),
                            pill(pal, "berjalan".into(), pal.accent, pal.accent_bg),
                        ]),
                        div()
                            .p(px(10.0))
                            .rounded(px(8.0))
                            .bg(pal.raised)
                            .border_1()
                            .border_color(pal.border)
                            .child(col(vec![
                                label("Menjalankan cargo test…", 12.0, pal.muted),
                                label("✓ 49 komponen lulus", 12.0, pal.accent),
                            ]))
                            .into_any_element(),
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .px(px(11.0))
                            .py(px(8.0))
                            .rounded(px(8.0))
                            .bg(pal.bg)
                            .border_1()
                            .border_color(pal.border)
                            .child(label("Tanya agen…", 12.0, pal.faint))
                            .child(label("➤", 12.0, pal.accent))
                            .into_any_element(),
                    ]),
                ),
                card(
                    pal,
                    "KeybindingDisplay",
                    col(vec![
                        row(vec![
                            kbd(pal, "Ctrl"),
                            label("+", 12.0, pal.faint),
                            kbd(pal, "K"),
                        ]),
                        row(vec![
                            kbd(pal, "Ctrl"),
                            label("+", 12.0, pal.faint),
                            kbd(pal, "Shift"),
                            label("+", 12.0, pal.faint),
                            kbd(pal, "P"),
                            label("palet perintah", 11.5, pal.muted),
                        ]),
                    ]),
                ),
                card(
                    pal,
                    "DiagnosticIndicator",
                    row(vec![
                        pill(pal, "✕ 2 error".into(), pal.danger, pal.raised),
                        pill(pal, "⚠ 3 peringatan".into(), pal.warning, pal.raised),
                        pill(pal, "ℹ 1 info".into(), pal.info, pal.raised),
                    ]),
                ),
                card(
                    pal,
                    "GitStatusIndicator",
                    col(vec![
                        row(vec![
                            pill(pal, "M".into(), pal.warning, pal.raised),
                            label("src/view.rs", 12.0, pal.muted),
                            label("+412 −38", 11.5, pal.accent),
                        ]),
                        row(vec![
                            pill(pal, "A".into(), pal.accent, pal.raised),
                            label("examples/showcase/", 12.0, pal.muted),
                        ]),
                        row(vec![
                            pill(pal, "D".into(), pal.danger, pal.raised),
                            label("stub.rs", 12.0, pal.muted),
                        ]),
                    ]),
                ),
            ],
        )
    }
}

impl ShowcaseView {
    fn section_editor_comp(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let pal = self.pal();
        let completion_items = ["println!", "print!", "panic!", "format!"];
        let completion_rows: Vec<AnyElement> = completion_items
            .iter()
            .enumerate()
            .map(|(index, item)| {
                let selected = index == self.completion_selected;
                div()
                    .id(SharedString::from(format!("completion-{index}")))
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .px(px(11.0))
                    .py(px(6.0))
                    .rounded(px(6.0))
                    .bg(if selected { pal.accent_bg } else { pal.raised })
                    .text_size(px(12.5))
                    .text_color(pal.fg)
                    .font_family(MONO_FONT)
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _e, _w, cx| {
                        this.completion_selected = index;
                        this.status = format!(
                            "Completion: {}",
                            ["println!", "print!", "panic!", "format!"][index]
                        );
                        cx.notify();
                    }))
                    .child((*item).to_owned())
                    .child(label("makro", 10.5, pal.faint))
                    .into_any_element()
            })
            .collect();
        section(
            pal,
            "Editor",
            vec![
                card(
                    pal,
                    "Gutter",
                    div()
                        .flex()
                        .flex_col()
                        .w(px(76.0))
                        .py(px(6.0))
                        .rounded(px(7.0))
                        .bg(pal.gutter_bg)
                        .border_1()
                        .border_color(pal.border)
                        .children(
                            (1..=5usize)
                                .map(|line| {
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .justify_end()
                                        .gap(px(6.0))
                                        .px(px(9.0))
                                        .py(px(2.0))
                                        .bg(if line == 3 {
                                            pal.current_line
                                        } else {
                                            pal.gutter_bg
                                        })
                                        .child(if line == 3 {
                                            dot(pal.danger, 6.0)
                                        } else if line == 4 {
                                            dot(pal.accent, 6.0)
                                        } else {
                                            dot(pal.gutter_bg, 6.0)
                                        })
                                        .child(label(
                                            line.to_string(),
                                            11.5,
                                            if line == 3 {
                                                pal.line_number_active
                                            } else {
                                                pal.line_number
                                            },
                                        ))
                                        .into_any_element()
                                })
                                .collect::<Vec<_>>(),
                        )
                        .into_any_element(),
                ),
                card(
                    pal,
                    "Minimap",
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
                            .children(
                                [38.0f32, 22.0, 44.0, 30.0, 48.0, 18.0, 40.0, 26.0, 34.0, 46.0]
                                    .iter()
                                    .map(|width| {
                                        div()
                                            .h(px(3.0))
                                            .w(px(*width))
                                            .rounded(px(2.0))
                                            .bg(pal.muted)
                                            .opacity(0.65)
                                            .into_any_element()
                                    })
                                    .collect::<Vec<_>>(),
                            )
                            .child(
                                div()
                                    .absolute()
                                    .left(px(2.0))
                                    .top(px(14.0))
                                    .w(px(60.0))
                                    .h(px(34.0))
                                    .rounded(px(4.0))
                                    .border_1()
                                    .border_color(pal.accent)
                                    .into_any_element(),
                            )
                            .into_any_element(),
                        label("kotak = viewport", 11.5, pal.faint),
                    ]),
                ),
                card(
                    pal,
                    "InlineDiagnostics",
                    col(vec![
                        div()
                            .text_size(px(12.5))
                            .text_color(pal.fg)
                            .font_family(MONO_FONT)
                            .child("let x = hutan.pohon;")
                            .into_any_element(),
                        div()
                            .flex()
                            .flex_row()
                            .gap(px(6.0))
                            .px(px(9.0))
                            .py(px(6.0))
                            .rounded(px(6.0))
                            .bg(pal.raised)
                            .border_l_2()
                            .border_color(pal.danger)
                            .child(label("✕", 11.5, pal.danger))
                            .child(label(
                                "variabel `x` tidak dipakai (unused)",
                                11.5,
                                pal.muted,
                            ))
                            .into_any_element(),
                    ]),
                ),
                card(
                    pal,
                    "CompletionPopup",
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .w(px(230.0))
                        .p(px(5.0))
                        .rounded(px(9.0))
                        .bg(pal.raised)
                        .border_1()
                        .border_color(pal.border)
                        .children(completion_rows)
                        .into_any_element(),
                ),
                card(
                    pal,
                    "HoverPopup",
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
                                .child("fn tanam(&mut self, jumlah: u32)")
                                .into_any_element(),
                            label("Menambah pohon ke hutan ini.", 12.0, pal.muted),
                        ]))
                        .into_any_element(),
                ),
                card(
                    pal,
                    "FindReplaceBar",
                    col(vec![
                        row(vec![
                            div()
                                .flex_1()
                                .px(px(10.0))
                                .py(px(7.0))
                                .rounded(px(6.0))
                                .bg(pal.bg)
                                .border_1()
                                .border_color(pal.border)
                                .text_size(px(12.0))
                                .text_color(pal.fg)
                                .font_family(MONO_FONT)
                                .child("hutan")
                                .into_any_element(),
                            label("3/12", 11.5, pal.faint),
                            self.btn(
                                cx,
                                "find-next",
                                "↓".into(),
                                pal.raised,
                                pal.fg,
                                |this, _cx| this.status = "Find: kecocokan berikutnya".into(),
                            ),
                        ]),
                        row(vec![
                            div()
                                .flex_1()
                                .px(px(10.0))
                                .py(px(7.0))
                                .rounded(px(6.0))
                                .bg(pal.bg)
                                .border_1()
                                .border_color(pal.border)
                                .text_size(px(12.0))
                                .text_color(pal.fg)
                                .font_family(MONO_FONT)
                                .child("rimba")
                                .into_any_element(),
                            self.btn(
                                cx,
                                "replace-all",
                                "Ganti semua".into(),
                                pal.raised,
                                pal.fg,
                                |this, _cx| this.status = "Replace: 12 diganti (contoh)".into(),
                            ),
                        ]),
                    ]),
                ),
                card(
                    pal,
                    "CodeEditor",
                    col(vec![
                        label(
                            "Editor sungguhan ada di panel kanan →",
                            12.5,
                            pal.fg,
                        ),
                        label(
                            "Gutter, highlight sintaksis, kursor, minimap, dan ketikan keyboard aktif di sana.",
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
        let cursor = self.editor.state().selection().head;
        let selection = self.editor.state().selection().range();
        let cursor_pos = self.editor.cursor_position();
        let lines = self.editor.visible_lines();
        let total_lines = self.editor.state().buffer().line_count();
        let line_els: Vec<AnyElement> = lines
            .iter()
            .map(|line| {
                let mut points: Vec<usize> = vec![line.range.start, line.range.end];
                for span in &line.spans {
                    points.push(span.range.start.clamp(line.range.start, line.range.end));
                    points.push(span.range.end.clamp(line.range.start, line.range.end));
                }
                if cursor >= line.range.start && cursor <= line.range.end {
                    points.push(cursor);
                }
                points.push(selection.start.clamp(line.range.start, line.range.end));
                points.push(selection.end.clamp(line.range.start, line.range.end));
                points.sort_unstable();
                points.dedup();
                let mut segments: Vec<AnyElement> = Vec::new();
                for window in points.windows(2) {
                    let (start, end) = (window[0], window[1]);
                    if start == cursor && line.is_cursor_line {
                        segments.push(
                            div()
                                .flex_none()
                                .w(px(2.0))
                                .h(px(16.0))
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
                    let in_selection =
                        selection.start < end && start < selection.end && !selection.is_empty();
                    segments.push(
                        div()
                            .flex_none()
                            .text_size(px(13.0))
                            .text_color(color)
                            .font_family(MONO_FONT)
                            .whitespace_nowrap()
                            .when(in_selection, |el| el.bg(pal.selection))
                            .child(text)
                            .into_any_element(),
                    );
                }
                if line.is_cursor_line && cursor == line.range.end {
                    segments.push(
                        div()
                            .flex_none()
                            .w(px(2.0))
                            .h(px(16.0))
                            .bg(pal.cursor)
                            .into_any_element(),
                    );
                }
                if segments.is_empty() {
                    segments.push(label("\u{00a0}", 13.0, pal.fg));
                }
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .h(px(20.0))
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
                            .justify_end()
                            .gap(px(5.0))
                            .w(px(52.0))
                            .h_full()
                            .px(px(8.0))
                            .bg(pal.gutter_bg)
                            .child(label(
                                (line.number + 1).to_string(),
                                11.5,
                                if line.is_cursor_line {
                                    pal.line_number_active
                                } else {
                                    pal.line_number
                                },
                            ))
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
        let minimap_bars: Vec<AnyElement> = (0..total_lines.min(40))
            .map(|index| {
                let len = self
                    .editor
                    .state()
                    .buffer()
                    .line_text(index)
                    .map_or(0, |text| text.chars().count());
                div()
                    .h(px(3.0))
                    .w(px((len as f32 * 1.1).clamp(2.0, 52.0)))
                    .rounded(px(2.0))
                    .bg(if index == cursor_pos.line {
                        pal.accent
                    } else {
                        pal.muted
                    })
                    .opacity(0.7)
                    .into_any_element()
            })
            .collect();
        let focused = self.target == FocusTarget::Editor;
        div()
            .id("editor-panel")
            .flex()
            .flex_col()
            .flex_none()
            .w(px(480.0))
            .h_full()
            .bg(pal.bg)
            .border_l_1()
            .border_color(if focused { pal.accent } else { pal.border })
            .cursor_text()
            .on_click(cx.listener(|this, _e, _w, cx| {
                this.target = FocusTarget::Editor;
                this.status = "Editor fokus — ketik, panah, Ctrl+Z/A/S".into();
                cx.notify();
            }))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(8.0))
                    .px(px(12.0))
                    .py(px(8.0))
                    .bg(pal.panel)
                    .border_b_1()
                    .border_color(pal.border)
                    .child(dot(pal.warning, 8.0))
                    .child(bold_label("main.rs", 12.5, pal.fg))
                    .child(label("CodeEditor · Rust", 11.5, pal.muted))
                    .into_any_element(),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_1()
                    .min_h_0()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w_0()
                            .py(px(8.0))
                            .overflow_hidden()
                            .children(line_els)
                            .into_any_element(),
                    )
                    .child(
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
                    .child(label(
                        format!("Ln {}, Col {}", cursor_pos.line + 1, cursor_pos.column + 1),
                        11.5,
                        pal.muted,
                    ))
                    .child(label(format!("{} · UTF-8", theme.name), 11.5, pal.muted))
                    .into_any_element(),
            )
            .into_any_element()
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
                bold_label("Katalog 49 Komponen", 22.0, pal.fg),
                label(
                    "Bentuk GPUI sungguhan, tema Hutan — klik, geser, dan ketik untuk mencoba.",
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
                        pill(pal, "GPUI native".into(), pal.accent, pal.accent_bg),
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
                                this.theme = if this.theme.is_dark {
                                    Theme::hutan_siang()
                                } else {
                                    Theme::hutan_malam()
                                };
                                let theme = this.theme.clone();
                                this.editor.state_mut().set_theme(theme);
                                this.status = format!("Tema {}", this.theme.name);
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

/// Membuka jendela showcase native (katalog 49 komponen + editor).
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
