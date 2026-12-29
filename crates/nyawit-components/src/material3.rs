//! Komponen Material Design 3, implementasi clean-room Nyawit.
//!
//! Bentuk dan keadaan mengikuti spesifikasi Material Design 3 yang baku
//! serta catatan referensi desain pengguna di `docs/design-references/`.
//! Tidak ada kode atau aset dari berkas Figma yang disalin; warna selalu
//! dipetakan ke token tema Hutan Malam/Siang.

use crate::general::Key;
use crate::motion::{duration, indeterminate_canvas, IndeterminateKind};
use crate::native::{
    accent_bg, context_font_size, context_text_color, context_text_color_for, faint, hover,
    iced_color, icon_glyph, muted, muted_text, on_accent, raised, render_context, themed_text,
    tone_bg, ComponentEvent,
};
use crate::style::ComponentState;
use crate::{Avatar, Tone};
use iced::widget::{
    button, canvas, column, container, progress_bar, row, space, stack, text, text_input, Space,
};
use iced::{Background, Border, Center, Font, Length, Point, Shadow, Vector};

/// Teks tebal/semibold bertema.
fn bold_text<'a>(content: impl Into<String>, size: f32, color: Color, semibold: bool) -> El<'a> {
    text(content.into())
        .size(context_font_size(size))
        .font(Font {
            weight: if semibold {
                iced::font::Weight::Semibold
            } else {
                iced::font::Weight::Bold
            },
            ..Font::DEFAULT
        })
        .color(iced_color(context_text_color(color)))
        .into()
}

/// Tombol kecil lama: tinggi 24, padding-x 8, radius 5, semibold 11.5.
fn small_button<'a>(label: &str, active: bool, theme: &Theme, event: ComponentEvent) -> El<'a> {
    let (bg, fg, border) = if active {
        (accent_bg(theme), theme.accent, theme.accent)
    } else {
        (raised(theme), theme.foreground, theme.border)
    };
    let theme = theme.clone();
    let context = render_context();
    button(bold_text(label.to_owned(), 11.5, fg, true))
        .padding([0.0, 8.0])
        .height(24.0)
        .on_press(event)
        .style(move |_, status| button::Style {
            background: Some(Background::Color(iced_color(match status {
                button::Status::Hovered | button::Status::Pressed if !active => hover(&theme),
                _ => bg,
            }))),
            text_color: iced_color(context_text_color_for(
                context,
                fg,
                match status {
                    button::Status::Hovered => ComponentState::Hover,
                    button::Status::Pressed => ComponentState::Pressed,
                    button::Status::Disabled => ComponentState::Disabled,
                    button::Status::Active => ComponentState::Enabled,
                },
            )),
            border: Border {
                color: iced_color(border),
                width: 1.0,
                radius: 5.0.into(),
            },
            shadow: Shadow::default(),
            snap: false,
        })
        .into()
}

/// Pil tonal lama: padding 8x2 radius penuh semibold 11, klik opsional.
fn tonal_pill<'a>(label: &str, theme: &Theme, event: Option<ComponentEvent>) -> El<'a> {
    let theme = theme.clone();
    let context = render_context();
    button(bold_text(label.to_owned(), 11.0, theme.accent, true))
        .padding([2.0, 8.0])
        .on_press_maybe(event)
        .style(move |_, status| button::Style {
            background: Some(Background::Color(iced_color(match status {
                button::Status::Hovered | button::Status::Pressed => hover(&theme),
                _ => accent_bg(&theme),
            }))),
            text_color: iced_color(context_text_color_for(
                context,
                theme.accent,
                ComponentState::Enabled,
            )),
            border: Border {
                color: iced_color(accent_bg(&theme)),
                width: 0.0,
                radius: 999.0.into(),
            },
            shadow: Shadow::default(),
            snap: false,
        })
        .into()
}
use nyawit_editor_theme::{Color, Theme};

/// Keadaan interaksi standar Material 3.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum InteractionState {
    #[default]
    Enabled,
    Hover,
    Focus,
    Pressed,
    Dragged,
    Disabled,
}

impl InteractionState {
    /// Opasitas state layer di atas warna konten (spesifikasi M3).
    pub const fn state_layer_alpha(self) -> u8 {
        match self {
            Self::Enabled | Self::Disabled => 0,
            Self::Hover => 20,                 // 8%
            Self::Focus | Self::Pressed => 26, // 10%
            Self::Dragged => 41,               // 16%
        }
    }
    /// Opasitas konten nonaktif M3: 38%.
    pub const DISABLED_CONTENT_ALPHA: u8 = 97;
    /// Opasitas wadah nonaktif M3: 12%.
    pub const DISABLED_CONTAINER_ALPHA: u8 = 31;
}

/// Token geometri Material 3 yang dipakai bersama katalog.
pub mod geometry {
    pub const BUTTON_HEIGHT: f32 = 40.0;
    pub const ICON_BUTTON_SIZE: f32 = 40.0;
    pub const ICON_SIZE: f32 = 24.0;
    pub const TOUCH_TARGET: f32 = 48.0;
    pub const CHIP_HEIGHT: f32 = 32.0;
    pub const CHIP_RADIUS: f32 = 8.0;
    pub const CHECKBOX_SIZE: f32 = 18.0;
    pub const CHECKBOX_RADIUS: f32 = 2.0;
    pub const RADIO_SIZE: f32 = 20.0;
    pub const SWITCH_TRACK_W: f32 = 52.0;
    pub const SWITCH_TRACK_H: f32 = 32.0;
    pub const SEGMENTED_HEIGHT: f32 = 40.0;
    pub const SEGMENTED_RADIUS: f32 = 20.0;
    pub const CARD_RADIUS: f32 = 12.0;
    pub const CARD_PADDING: f32 = 16.0;
    pub const DIALOG_RADIUS: f32 = 28.0;
    pub const SHEET_RADIUS: f32 = 28.0;
    pub const MENU_RADIUS: f32 = 4.0;
    pub const TEXT_FIELD_HEIGHT: f32 = 56.0;
    pub const SEARCH_BAR_HEIGHT: f32 = 56.0;
    pub const NAV_BAR_HEIGHT: f32 = 80.0;
    pub const NAV_RAIL_WIDTH: f32 = 80.0;
    pub const NAV_INDICATOR_W: f32 = 64.0;
    pub const NAV_INDICATOR_H: f32 = 32.0;
    pub const TOP_APP_BAR_SMALL: f32 = 64.0;
    pub const TOP_APP_BAR_MEDIUM: f32 = 112.0;
    pub const TOP_APP_BAR_LARGE: f32 = 152.0;
    pub const BOTTOM_APP_BAR_HEIGHT: f32 = 80.0;
    pub const FAB_SIZE: f32 = 56.0;
    pub const FAB_SMALL: f32 = 40.0;
    pub const FAB_LARGE: f32 = 96.0;
    pub const FAB_RADIUS: f32 = 16.0;
    pub const EXTENDED_FAB_HEIGHT: f32 = 56.0;
    pub const LIST_ONE_LINE: f32 = 56.0;
    pub const LIST_TWO_LINE: f32 = 72.0;
    pub const LIST_THREE_LINE: f32 = 88.0;
    pub const TAB_HEIGHT: f32 = 48.0;
    pub const TAB_ICON_HEIGHT: f32 = 64.0;
    pub const SNACKBAR_RADIUS: f32 = 4.0;
    pub const TOOLTIP_RADIUS: f32 = 4.0;
    pub const RICH_TOOLTIP_RADIUS: f32 = 12.0;
    pub const PROGRESS_TRACK: f32 = 4.0;
    pub const SLIDER_TRACK: f32 = 4.0;
}

/// Lencana kecil di sudut ikon: titik, angka, atau "999+".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Badge {
    pub count: Option<u32>,
    pub max: u32,
}

impl Badge {
    pub fn dot() -> Self {
        Self {
            count: None,
            max: 999,
        }
    }
    pub fn count(count: u32) -> Self {
        Self {
            count: Some(count),
            max: 999,
        }
    }
    pub fn is_dot(&self) -> bool {
        self.count.is_none()
    }
    pub fn label(&self) -> Option<String> {
        self.count.map(|c| {
            if c > self.max {
                format!("{}+", self.max)
            } else {
                c.to_string()
            }
        })
    }
    /// Lebar pill: titik 6, satu digit 16, melebar mengikuti label.
    pub fn width(&self) -> f32 {
        match self.label() {
            None => 6.0,
            Some(l) => (16.0 + (l.len().saturating_sub(1) as f32) * 7.0).max(16.0),
        }
    }
    pub fn height(&self) -> f32 {
        if self.is_dot() {
            6.0
        } else {
            16.0
        }
    }
    pub fn background(&self, theme: &Theme) -> Color {
        theme.syntax.error
    }
}

/// Ukuran FAB Material 3.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FabSize {
    Small,
    #[default]
    Medium,
    Large,
}
impl FabSize {
    pub const fn diameter(self) -> f32 {
        match self {
            Self::Small => geometry::FAB_SMALL,
            Self::Medium => geometry::FAB_SIZE,
            Self::Large => geometry::FAB_LARGE,
        }
    }
    pub const fn radius(self) -> f32 {
        match self {
            Self::Small => 12.0,
            Self::Medium => 16.0,
            Self::Large => 28.0,
        }
    }
}

/// Warna wadah FAB.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FabColor {
    #[default]
    PrimaryContainer,
    SecondaryContainer,
    TertiaryContainer,
    Surface,
}

/// Floating action button: aksi utama layar, radius 16, ikon 24.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fab {
    pub icon: String,
    pub size: FabSize,
    pub color: FabColor,
    pub disabled: bool,
    pub tooltip: Option<String>,
}
impl Fab {
    pub fn new(icon: impl Into<String>) -> Self {
        Self {
            icon: icon.into(),
            size: FabSize::default(),
            color: FabColor::default(),
            disabled: false,
            tooltip: None,
        }
    }
    pub fn colors(&self, theme: &Theme) -> (Color, Color) {
        if self.disabled {
            return (
                theme
                    .foreground
                    .with_alpha(InteractionState::DISABLED_CONTAINER_ALPHA),
                theme
                    .foreground
                    .with_alpha(InteractionState::DISABLED_CONTENT_ALPHA),
            );
        }
        match self.color {
            FabColor::PrimaryContainer => (theme.primary_container, theme.on_primary_container),
            FabColor::SecondaryContainer => (theme.surface_variant, theme.foreground),
            FabColor::TertiaryContainer => (theme.accent, theme.on_primary),
            FabColor::Surface => (theme.current_line, theme.primary),
        }
    }
}

/// FAB memanjang dengan ikon + label, tinggi 56, radius 16.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtendedFab {
    pub icon: Option<String>,
    pub label: String,
    pub color: FabColor,
    pub disabled: bool,
    pub expanded: bool,
}
impl ExtendedFab {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            icon: None,
            label: label.into(),
            color: FabColor::default(),
            disabled: false,
            expanded: true,
        }
    }
    pub fn with_icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }
    /// Ciutkan menjadi FAB biasa / bentangkan lagi.
    pub fn toggle_expanded(&mut self) -> bool {
        self.expanded = !self.expanded;
        self.expanded
    }
    pub fn height(&self) -> f32 {
        geometry::EXTENDED_FAB_HEIGHT
    }
}

/// Varian kartu Material 3.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CardVariant {
    #[default]
    Elevated,
    Filled,
    Outlined,
}

/// Kartu M3: radius 12, padding 16, header avatar + aksi, judul, isi, aksi bawah.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Card {
    pub variant: CardVariant,
    pub title: String,
    pub subtitle: Option<String>,
    pub body: String,
    pub header_avatar: Option<String>,
    pub header_action: Option<String>,
    pub media_label: Option<String>,
    pub actions: Vec<String>,
    pub disabled: bool,
    pub selected: bool,
}
impl Card {
    pub fn new(title: impl Into<String>, body: impl Into<String>) -> Self {
        Self {
            variant: CardVariant::default(),
            title: title.into(),
            subtitle: None,
            body: body.into(),
            header_avatar: None,
            header_action: None,
            media_label: None,
            actions: Vec::new(),
            disabled: false,
            selected: false,
        }
    }
    pub fn colors(&self, theme: &Theme) -> (Color, Option<Color>) {
        if self.disabled {
            return (
                theme
                    .foreground
                    .with_alpha(InteractionState::DISABLED_CONTAINER_ALPHA),
                None,
            );
        }
        match self.variant {
            CardVariant::Elevated => (theme.current_line, None),
            CardVariant::Filled => (theme.surface_variant, None),
            CardVariant::Outlined => (theme.background, Some(theme.border)),
        }
    }
}

/// Satu tujuan navigasi: ikon + label + lencana opsional.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NavigationItem {
    pub icon: String,
    pub label: String,
    pub badge: Option<Badge>,
    pub disabled: bool,
}
impl NavigationItem {
    pub fn new(icon: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            icon: icon.into(),
            label: label.into(),
            badge: None,
            disabled: false,
        }
    }
    pub fn with_badge(mut self, badge: Badge) -> Self {
        self.badge = Some(badge);
        self
    }
}

macro_rules! nav_model {
    ($name:ident, $doc:literal) => {
        #[doc = $doc]
        #[derive(Debug, Clone, PartialEq, Eq, Default)]
        pub struct $name {
            pub items: Vec<NavigationItem>,
            pub selected: usize,
        }
        impl $name {
            pub fn new(items: Vec<NavigationItem>) -> Self {
                Self { items, selected: 0 }
            }
            pub fn select(&mut self, index: usize) -> bool {
                match self.items.get(index) {
                    Some(item) if !item.disabled => {
                        self.selected = index;
                        true
                    }
                    _ => false,
                }
            }
            pub fn selected_item(&self) -> Option<&NavigationItem> {
                self.items.get(self.selected)
            }
        }
    };
}
nav_model!(
    NavigationBar,
    "Bar navigasi bawah M3: tinggi 80, indikator pill 64x32 pada tujuan aktif."
);
nav_model!(
    NavigationRail,
    "Rel navigasi samping M3: lebar 80, ikon + label tegak, FAB opsional di atas."
);

/// Laci navigasi M3 (modal atau standar): lebar 360, item pill penuh.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct NavigationDrawer {
    pub title: Option<String>,
    pub items: Vec<NavigationItem>,
    pub selected: usize,
    pub modal: bool,
    pub open: bool,
}
impl NavigationDrawer {
    pub fn new(items: Vec<NavigationItem>) -> Self {
        Self {
            title: None,
            items,
            selected: 0,
            modal: true,
            open: false,
        }
    }
    pub fn select(&mut self, index: usize) -> bool {
        match self.items.get(index) {
            Some(item) if !item.disabled => {
                self.selected = index;
                if self.modal {
                    self.open = false;
                }
                true
            }
            _ => false,
        }
    }
    pub fn width(&self) -> f32 {
        360.0
    }
    pub fn item_height(&self) -> f32 {
        56.0
    }
    pub fn item_radius(&self) -> f32 {
        28.0
    }
}

/// Varian bilah aplikasi atas M3.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TopAppBarVariant {
    #[default]
    Small,
    Medium,
    Large,
    CenterAligned,
}
impl TopAppBarVariant {
    pub const fn height(self) -> f32 {
        match self {
            Self::Small | Self::CenterAligned => geometry::TOP_APP_BAR_SMALL,
            Self::Medium => geometry::TOP_APP_BAR_MEDIUM,
            Self::Large => geometry::TOP_APP_BAR_LARGE,
        }
    }
}

/// Bilah aplikasi atas: ikon navigasi, judul, aksi kanan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TopAppBar {
    pub variant: TopAppBarVariant,
    pub title: String,
    pub navigation_icon: Option<String>,
    pub actions: Vec<String>,
    pub scrolled: bool,
}
impl TopAppBar {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            variant: TopAppBarVariant::default(),
            title: title.into(),
            navigation_icon: Some("menu".into()),
            actions: Vec::new(),
            scrolled: false,
        }
    }
}

/// Bilah aplikasi bawah: deretan ikon aksi + FAB opsional.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BottomAppBar {
    pub actions: Vec<String>,
    pub fab_icon: Option<String>,
}
impl BottomAppBar {
    pub fn new(actions: Vec<String>) -> Self {
        Self {
            actions,
            fab_icon: None,
        }
    }
    pub fn height(&self) -> f32 {
        geometry::BOTTOM_APP_BAR_HEIGHT
    }
}

/// Bilah pencarian M3: pill penuh tinggi 56, ikon cari + avatar/aksi.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SearchBar {
    pub query: String,
    pub placeholder: String,
    pub leading_icon: String,
    pub trailing_avatar: Option<String>,
    pub disabled: bool,
}
impl SearchBar {
    pub fn new(placeholder: impl Into<String>) -> Self {
        Self {
            query: String::new(),
            placeholder: placeholder.into(),
            leading_icon: "search".into(),
            trailing_avatar: None,
            disabled: false,
        }
    }
    pub fn set_query(&mut self, query: impl Into<String>) {
        if !self.disabled {
            self.query = query.into();
        }
    }
    pub fn clear(&mut self) {
        if !self.disabled {
            self.query.clear();
        }
    }
}

/// Tampilan pencarian aktif: bilah + daftar saran yang tersaring kueri.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SearchView {
    pub bar: SearchBar,
    pub suggestions: Vec<String>,
    pub active: bool,
}
impl SearchView {
    pub fn new(placeholder: impl Into<String>, suggestions: Vec<String>) -> Self {
        Self {
            bar: SearchBar::new(placeholder),
            suggestions,
            active: false,
        }
    }
    pub fn filtered(&self) -> Vec<&str> {
        let q = self.bar.query.to_lowercase();
        self.suggestions
            .iter()
            .map(String::as_str)
            .filter(|s| q.is_empty() || s.to_lowercase().contains(&q))
            .collect()
    }
    pub fn activate(&mut self) {
        self.active = true;
    }
    pub fn deactivate(&mut self) {
        self.active = false;
    }
}

/// Varian dialog M3.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DialogVariant {
    #[default]
    Basic,
    FullScreen,
}

/// Dialog M3: radius 28, ikon opsional, judul, isi, tombol aksi kanan bawah.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dialog {
    pub variant: DialogVariant,
    pub icon: Option<String>,
    pub title: String,
    pub body: String,
    pub confirm_label: String,
    pub dismiss_label: Option<String>,
    pub open: bool,
}
impl Dialog {
    pub fn basic(title: impl Into<String>, body: impl Into<String>) -> Self {
        Self {
            variant: DialogVariant::Basic,
            icon: None,
            title: title.into(),
            body: body.into(),
            confirm_label: "OK".into(),
            dismiss_label: Some("Batal".into()),
            open: true,
        }
    }
    pub fn full_screen(title: impl Into<String>, body: impl Into<String>) -> Self {
        Self {
            variant: DialogVariant::FullScreen,
            ..Self::basic(title, body)
        }
    }
    pub fn dismiss(&mut self) {
        self.open = false;
    }
    pub fn confirm(&mut self) {
        self.open = false;
    }
    pub fn radius(&self) -> f32 {
        match self.variant {
            DialogVariant::Basic => geometry::DIALOG_RADIUS,
            DialogVariant::FullScreen => 0.0,
        }
    }
}

/// Lembar bawah M3: radius atas 28, gagang seret, modal atau standar.
#[derive(Debug, Clone, PartialEq)]
pub struct BottomSheet {
    pub title: Option<String>,
    pub body: String,
    pub modal: bool,
    pub open: bool,
    /// Fraksi tinggi layar yang tertutup lembar, 0.0..=1.0.
    pub expanded_fraction: f32,
}
impl BottomSheet {
    pub fn new(body: impl Into<String>) -> Self {
        Self {
            title: None,
            body: body.into(),
            modal: true,
            open: true,
            expanded_fraction: 0.5,
        }
    }
    pub fn set_fraction(&mut self, fraction: f32) {
        if fraction.is_finite() {
            self.expanded_fraction = fraction.clamp(0.0, 1.0);
        }
        self.open = self.expanded_fraction > 0.0;
    }
    pub fn dismiss(&mut self) {
        self.open = false;
        self.expanded_fraction = 0.0;
    }
    pub fn drag_handle(&self) -> (f32, f32) {
        (32.0, 4.0)
    }
}

/// Snackbar M3: pesan singkat + aksi opsional + tombol tutup.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snackbar {
    pub message: String,
    pub action_label: Option<String>,
    pub show_close: bool,
    pub duration_ms: Option<u32>,
    pub visible: bool,
}
impl Snackbar {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            action_label: None,
            show_close: false,
            duration_ms: Some(4_000),
            visible: true,
        }
    }
    pub fn with_action(mut self, label: impl Into<String>) -> Self {
        self.action_label = Some(label.into());
        self
    }
    pub fn dismiss(&mut self) {
        self.visible = false;
    }
}

/// Antrean snackbar: satu tampil pada satu waktu.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SnackbarHost {
    pub current: Option<Snackbar>,
    pub queue: Vec<Snackbar>,
}
impl SnackbarHost {
    pub fn show(&mut self, snackbar: Snackbar) {
        if self.current.is_none() {
            self.current = Some(snackbar);
        } else {
            self.queue.push(snackbar);
        }
    }
    pub fn dismiss_current(&mut self) {
        self.current = if self.queue.is_empty() {
            None
        } else {
            Some(self.queue.remove(0))
        };
    }
}

/// Pemilih tanggal M3 (kalender bulanan, tanpa dependensi tanggal).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DatePicker {
    pub year: i32,
    pub month: u32,
    pub selected_day: Option<u32>,
}
impl DatePicker {
    pub fn new(year: i32, month: u32) -> Self {
        Self {
            year,
            month: month.clamp(1, 12),
            selected_day: None,
        }
    }
    pub fn is_leap_year(year: i32) -> bool {
        (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
    }
    pub fn days_in_month(&self) -> u32 {
        match self.month {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            _ if Self::is_leap_year(self.year) => 29,
            _ => 28,
        }
    }
    /// Hari dalam seminggu tanggal 1 bulan ini, 0 = Minggu (algoritma Sakamoto).
    pub fn first_weekday(&self) -> u32 {
        let t = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
        let month = self.month.clamp(1, 12);
        let mut y = i64::from(self.year);
        if month < 3 {
            y -= 1;
        }
        // rem_euclid: tahun negatif tidak menghasilkan weekday raksasa
        // yang membuat view menggambar ribuan sel kosong.
        (y + y / 4 - y / 100 + y / 400 + t[(month - 1) as usize] + 1).rem_euclid(7) as u32
    }
    pub fn select_day(&mut self, day: u32) -> bool {
        if (1..=self.days_in_month()).contains(&day) {
            self.selected_day = Some(day);
            true
        } else {
            false
        }
    }
    pub fn next_month(&mut self) {
        self.month = self.month.clamp(1, 12);
        if self.month == 12 {
            self.month = 1;
            self.year = self.year.saturating_add(1);
        } else {
            self.month += 1;
        }
        if let Some(d) = self.selected_day {
            if d > self.days_in_month() {
                self.selected_day = None;
            }
        }
    }
    pub fn previous_month(&mut self) {
        self.month = self.month.clamp(1, 12);
        if self.month == 1 {
            self.month = 12;
            self.year = self.year.saturating_sub(1);
        } else {
            self.month -= 1;
        }
        if let Some(d) = self.selected_day {
            if d > self.days_in_month() {
                self.selected_day = None;
            }
        }
    }
    pub fn month_name(&self) -> &'static str {
        [
            "Januari",
            "Februari",
            "Maret",
            "April",
            "Mei",
            "Juni",
            "Juli",
            "Agustus",
            "September",
            "Oktober",
            "November",
            "Desember",
        ][(self.month.clamp(1, 12) - 1) as usize]
    }
    pub fn selected_text(&self) -> Option<String> {
        self.selected_day
            .map(|d| format!("{d} {} {}", self.month_name(), self.year))
    }
}

/// Pemilih waktu M3 (dial jam + masukan angka, format 24 jam).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimePicker {
    pub hour: u32,
    pub minute: u32,
    pub use_24_hour: bool,
}
impl TimePicker {
    pub fn new(hour: u32, minute: u32) -> Self {
        Self {
            hour: hour % 24,
            minute: minute % 60,
            use_24_hour: true,
        }
    }
    pub fn set_hour(&mut self, hour: u32) {
        self.hour = hour % 24;
    }
    pub fn set_minute(&mut self, minute: u32) {
        self.minute = minute % 60;
    }
    pub fn add_minutes(&mut self, delta: i32) {
        // Normalisasi dulu: field publik bisa berisi jam/menit raksasa
        // yang overflow saat dikali 60.
        let base = (self.hour % 24) as i32 * 60 + (self.minute % 60) as i32;
        let total = base.saturating_add(delta).rem_euclid(24 * 60);
        self.hour = (total / 60) as u32;
        self.minute = (total % 60) as u32;
    }
    pub fn text(&self) -> String {
        if self.use_24_hour {
            format!("{:02}:{:02}", self.hour, self.minute)
        } else {
            let period = if self.hour < 12 { "AM" } else { "PM" };
            let h = match self.hour % 12 {
                0 => 12,
                h => h,
            };
            format!("{h}:{:02} {period}", self.minute)
        }
    }
    /// Sudut jarum jam pada dial, derajat dari arah jam 12 searah jarum jam.
    pub fn hour_angle(&self) -> f32 {
        (self.hour % 12) as f32 * 30.0 + self.minute as f32 * 0.5
    }
    pub fn minute_angle(&self) -> f32 {
        self.minute as f32 * 6.0
    }
}

/// Satu item carousel M3.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CarouselItem {
    pub title: String,
    pub subtitle: Option<String>,
    pub tone: Tone,
}
impl CarouselItem {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            subtitle: None,
            tone: Tone::Accent,
        }
    }
}

/// Carousel M3: deretan kartu besar dengan intipan item berikutnya.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Carousel {
    pub items: Vec<CarouselItem>,
    pub index: usize,
}
impl Carousel {
    pub fn new(items: Vec<CarouselItem>) -> Self {
        Self { items, index: 0 }
    }
    pub fn next_item(&mut self) -> usize {
        if !self.items.is_empty() {
            self.index = (self.index % self.items.len() + 1) % self.items.len();
        }
        self.index
    }
    pub fn previous_item(&mut self) -> usize {
        if !self.items.is_empty() {
            let index = self.index % self.items.len();
            self.index = if index == 0 {
                self.items.len() - 1
            } else {
                index - 1
            };
        }
        self.index
    }
    pub fn current(&self) -> Option<&CarouselItem> {
        self.items.get(self.index)
    }
}

/// Jenis indikator kemajuan M3.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ProgressKind {
    #[default]
    Linear,
    Circular,
}

/// Indikator kemajuan M3 linear/sirkular, tertentu atau tak tentu.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ProgressIndicator {
    pub kind: ProgressKind,
    pub value: Option<f32>,
}
impl ProgressIndicator {
    pub fn linear(value: f32) -> Self {
        Self {
            kind: ProgressKind::Linear,
            value: Some(value.clamp(0.0, 1.0)),
        }
    }
    pub fn circular(value: f32) -> Self {
        Self {
            kind: ProgressKind::Circular,
            value: Some(value.clamp(0.0, 1.0)),
        }
    }
    pub fn indeterminate(kind: ProgressKind) -> Self {
        Self { kind, value: None }
    }
    pub fn fraction(&self) -> f32 {
        match self.value {
            Some(value) if value.is_finite() => value.clamp(0.0, 1.0),
            _ => 0.0,
        }
    }
    pub fn set_value(&mut self, value: f32) {
        if value.is_finite() {
            self.value = Some(value.clamp(0.0, 1.0));
        }
    }
}

// ---------------------------------------------------------------------------
// Keyboard komponen Material 3: aplikasi meneruskan tombol ke
// komponen yang sedang fokus; `true` berarti tombol ditangani.
// ---------------------------------------------------------------------------

impl Fab {
    /// Enter/Space menekan FAB yang aktif.
    pub fn handle_key(&mut self, key: Key) -> bool {
        !self.disabled && matches!(key, Key::Enter | Key::Space)
    }
}

impl ExtendedFab {
    /// Enter/Space membentangkan/menciutkan FAB; nonaktif menolak.
    pub fn handle_key(&mut self, key: Key) -> bool {
        if self.disabled || !matches!(key, Key::Enter | Key::Space) {
            return false;
        }
        self.toggle_expanded();
        true
    }
}

impl Card {
    /// Enter/Space membuka kartu yang aktif.
    pub fn handle_key(&mut self, key: Key) -> bool {
        !self.disabled && matches!(key, Key::Enter | Key::Space)
    }
}

/// Langkah pilihan navigasi ke tujuan aktif berikutnya/sebelumnya,
/// melewati tujuan nonaktif dan berputar di ujung.
fn nav_step(items: &[NavigationItem], selected: usize, forward: bool) -> Option<usize> {
    if items.iter().all(|item| item.disabled) {
        return None;
    }
    let len = items.len();
    let mut index = selected.min(len - 1);
    loop {
        index = if forward {
            (index + 1) % len
        } else if index == 0 {
            len - 1
        } else {
            index - 1
        };
        if !items[index].disabled {
            return Some(index);
        }
    }
}

macro_rules! nav_keyboard {
    ($type:ty) => {
        impl $type {
            /// Panah kiri/kanan (dan atas/bawah) berpindah tujuan,
            /// Home/End ke tujuan aktif pertama/terakhir.
            pub fn handle_key(&mut self, key: Key) -> bool {
                match key {
                    Key::Right | Key::Down => match nav_step(&self.items, self.selected, true) {
                        Some(index) => self.select(index),
                        None => false,
                    },
                    Key::Left | Key::Up => match nav_step(&self.items, self.selected, false) {
                        Some(index) => self.select(index),
                        None => false,
                    },
                    Key::Home => match self.items.iter().position(|item| !item.disabled) {
                        Some(index) => self.select(index),
                        None => false,
                    },
                    Key::End => match self.items.iter().rposition(|item| !item.disabled) {
                        Some(index) => self.select(index),
                        None => false,
                    },
                    _ => false,
                }
            }
        }
    };
}

nav_keyboard!(NavigationBar);
nav_keyboard!(NavigationRail);

impl NavigationDrawer {
    /// Panah atas/bawah berpindah tujuan saat terbuka, Escape
    /// menutup laci. Tertutup menolak semua tombol.
    pub fn handle_key(&mut self, key: Key) -> bool {
        if !self.open {
            return false;
        }
        match key {
            Key::Escape => {
                self.open = false;
                true
            }
            Key::Down | Key::Right => match nav_step(&self.items, self.selected, true) {
                Some(index) => self.select(index),
                None => false,
            },
            Key::Up | Key::Left => match nav_step(&self.items, self.selected, false) {
                Some(index) => self.select(index),
                None => false,
            },
            Key::Home => match self.items.iter().position(|item| !item.disabled) {
                Some(index) => self.select(index),
                None => false,
            },
            Key::End => match self.items.iter().rposition(|item| !item.disabled) {
                Some(index) => self.select(index),
                None => false,
            },
            _ => false,
        }
    }
}

impl SearchBar {
    /// Escape mengosongkan kueri; Enter diterima sebagai kirim.
    /// Nonaktif menolak.
    pub fn handle_key(&mut self, key: Key) -> bool {
        if self.disabled {
            return false;
        }
        match key {
            Key::Escape => {
                self.clear();
                true
            }
            Key::Enter => true,
            _ => false,
        }
    }
}

impl SearchView {
    /// Escape menutup tampilan pencarian aktif; Down membuka
    /// saran. Bilah nonaktif menolak.
    pub fn handle_key(&mut self, key: Key) -> bool {
        if self.bar.disabled {
            return false;
        }
        match key {
            Key::Escape if self.active => {
                self.deactivate();
                true
            }
            Key::Down if !self.active => {
                self.activate();
                true
            }
            Key::Enter if self.active => true,
            _ => false,
        }
    }
}

impl Dialog {
    /// Enter mengonfirmasi, Escape membatalkan; tertutup menolak.
    pub fn handle_key(&mut self, key: Key) -> bool {
        if !self.open {
            return false;
        }
        match key {
            Key::Enter => {
                self.confirm();
                true
            }
            Key::Escape => {
                self.dismiss();
                true
            }
            _ => false,
        }
    }
}

impl BottomSheet {
    /// Escape menutup; panah atas/bawah mengatur fraksi tinggi
    /// seperempat layar. Tertutup menolak.
    pub fn handle_key(&mut self, key: Key) -> bool {
        if !self.open {
            return false;
        }
        match key {
            Key::Escape => {
                self.dismiss();
                true
            }
            Key::Up => {
                self.set_fraction(self.expanded_fraction + 0.25);
                true
            }
            Key::Down => {
                self.set_fraction(self.expanded_fraction - 0.25);
                true
            }
            _ => false,
        }
    }
}

impl Snackbar {
    /// Escape (atau Enter pada aksi) menutup snackbar tampil.
    pub fn handle_key(&mut self, key: Key) -> bool {
        if !self.visible {
            return false;
        }
        match key {
            Key::Escape => {
                self.dismiss();
                true
            }
            Key::Enter if self.action_label.is_some() => {
                self.dismiss();
                true
            }
            _ => false,
        }
    }
}

impl SnackbarHost {
    /// Escape menutup snackbar yang tampil dan memajukan antrean.
    pub fn handle_key(&mut self, key: Key) -> bool {
        if key != Key::Escape || self.current.is_none() {
            return false;
        }
        self.dismiss_current();
        true
    }
}

impl DatePicker {
    /// Panah kiri/kanan berpindah hari (melewati batas bulan),
    /// atas/bawah seminggu, PageUp/PageDown sebulan, Home/End ke
    /// awal/akhir bulan. Belum ada hari terpilih: panah memilih
    /// tanggal 1 dulu.
    pub fn handle_key(&mut self, key: Key) -> bool {
        let day = self.selected_day.unwrap_or(1);
        match key {
            Key::Right => self.move_day(day, 1),
            Key::Left => self.move_day(day, -1),
            Key::Down => self.move_day(day, 7),
            Key::Up => self.move_day(day, -7),
            Key::PageDown => {
                self.next_month();
                if self.selected_day.is_none() {
                    self.select_day(day.min(self.days_in_month()));
                }
                true
            }
            Key::PageUp => {
                self.previous_month();
                if self.selected_day.is_none() {
                    self.select_day(day.min(self.days_in_month()));
                }
                true
            }
            Key::Home => self.select_day(1),
            Key::End => self.select_day(self.days_in_month()),
            _ => false,
        }
    }

    fn move_day(&mut self, day: u32, delta: i32) -> bool {
        let target = day as i32 + delta;
        if target < 1 {
            self.previous_month();
            let last = self.days_in_month() as i32;
            self.select_day((last + target).clamp(1, last) as u32)
        } else if target > self.days_in_month() as i32 {
            let overflow = target - self.days_in_month() as i32;
            self.next_month();
            self.select_day(overflow.clamp(1, self.days_in_month() as i32) as u32)
        } else {
            self.select_day(target as u32)
        }
    }
}

impl TimePicker {
    /// Panah atas/bawah mengubah jam, kiri/kanan menit
    /// (Shift tidak dibedakan: PageUp/PageDown melompat 15 menit).
    pub fn handle_key(&mut self, key: Key) -> bool {
        match key {
            Key::Up => {
                self.add_minutes(60);
                true
            }
            Key::Down => {
                self.add_minutes(-60);
                true
            }
            Key::Right => {
                self.add_minutes(1);
                true
            }
            Key::Left => {
                self.add_minutes(-1);
                true
            }
            Key::PageUp => {
                self.add_minutes(15);
                true
            }
            Key::PageDown => {
                self.add_minutes(-15);
                true
            }
            Key::Home => {
                self.set_hour(0);
                self.set_minute(0);
                true
            }
            _ => false,
        }
    }
}

impl Carousel {
    /// Panah kiri/kanan berpindah item, Home/End ke ujung.
    /// Carousel kosong menolak.
    pub fn handle_key(&mut self, key: Key) -> bool {
        if self.items.is_empty() {
            return false;
        }
        match key {
            Key::Right | Key::Down => {
                self.next_item();
                true
            }
            Key::Left | Key::Up => {
                self.previous_item();
                true
            }
            Key::Home => {
                self.index = 0;
                true
            }
            Key::End => {
                self.index = self.items.len() - 1;
                true
            }
            _ => false,
        }
    }
}

// ---------------------------------------------------------------------------
// View iced native (tanpa adapter)
//
// Setiap komponen menggambar dirinya sendiri dari modelnya dan melaporkan
// interaksi sebagai [`ComponentEvent`]. String identitas peristiwa adalah
// label/nama yang terlihat (atau nama komponen bila tidak ada label), agar
// aplikasi bisa membedakan beberapa instance sejenis.
// ---------------------------------------------------------------------------

type El<'a> = iced::Element<'a, ComponentEvent>;

/// Gaya tombol M3: latar opsional (transparan untuk tombol teks/ikon),
/// warna konten, garis tepi opsional, dan radius sudut.
#[derive(Debug, Clone, Copy)]
struct Btn {
    bg: Option<Color>,
    fg: Color,
    border: Option<Color>,
    radius: f32,
}

impl Btn {
    fn filled(bg: Color, fg: Color, radius: f32) -> Self {
        Self {
            bg: Some(bg),
            fg,
            border: None,
            radius,
        }
    }
    fn text(fg: Color) -> Self {
        Self {
            bg: None,
            fg,
            border: None,
            radius: 20.0,
        }
    }
}

/// Tombol bertema Hutan; `event: None` berarti nonaktif (disabled).
/// `hover` adalah warna state layer saat hover/ditekan.
fn m3_button<'a>(
    content: El<'a>,
    style: Btn,
    hover: Color,
    event: Option<ComponentEvent>,
) -> button::Button<'a, ComponentEvent> {
    let Btn {
        bg,
        fg,
        border,
        radius,
    } = style;
    let context = render_context();
    button(content)
        .padding(0.0)
        .on_press_maybe(event)
        .style(move |_, status| {
            let background = match status {
                button::Status::Hovered | button::Status::Pressed => {
                    Some(Background::Color(iced_color(hover)))
                }
                button::Status::Active | button::Status::Disabled => {
                    bg.map(|c| Background::Color(iced_color(c)))
                }
            };
            button::Style {
                background,
                text_color: iced_color(context_text_color_for(
                    context,
                    fg,
                    match status {
                        button::Status::Hovered => ComponentState::Hover,
                        button::Status::Pressed => ComponentState::Pressed,
                        button::Status::Disabled => ComponentState::Disabled,
                        button::Status::Active => ComponentState::Enabled,
                    },
                )),
                border: Border {
                    color: border.map_or(iced::Color::TRANSPARENT, iced_color),
                    width: if border.is_some() { 1.0 } else { 0.0 },
                    radius: radius.into(),
                },
                shadow: Shadow::default(),
                snap: false,
            }
        })
}

/// Isi yang dipusatkan memenuhi wadahnya (untuk tombol/wadah berukuran tetap).
fn centered<'a>(content: El<'a>) -> El<'a> {
    container(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Center)
        .align_y(Center)
        .into()
}

/// Glif ikon katalog sebagai teks bertema.
fn glyph<'a>(name: &str, size: f32, color: Color) -> El<'a> {
    themed_text(icon_glyph(name).to_owned(), size, color)
}

/// Wadah berwarna bebas (di luar permukaan/latar standar tema).
fn boxed<'a>(
    content: El<'a>,
    fg: Color,
    bg: Color,
    border: Option<Color>,
    radius: f32,
) -> container::Container<'a, ComponentEvent> {
    let fg = context_text_color(fg);
    container(content).style(move |_| container::Style {
        text_color: Some(iced_color(fg)),
        background: Some(Background::Color(iced_color(bg))),
        border: Border {
            color: border.map_or(iced::Color::TRANSPARENT, iced_color),
            width: if border.is_some() { 1.0 } else { 0.0 },
            radius: radius.into(),
        },
        shadow: Shadow::default(),
        snap: false,
    })
}

/// Keadaan tertutup lama: label redup 12.5 + tombol kecil pembuka.
/// `button_label` menyebut komponennya ("Buka dialog", "Buka laci",
/// "Buka lembar") agar tidak semua berbunyi dialog.
fn closed_state<'a>(
    theme: &Theme,
    label: String,
    button_label: &str,
    event: ComponentEvent,
) -> El<'a> {
    row(vec![
        themed_text(label, 12.5, muted(theme)),
        small_button(button_label, false, theme, event),
    ])
    .align_y(Center)
    .spacing(8.0)
    .into()
}

/// Isi tujuan lama: pil ikon 64x32 (terpilih aksen lembut, lain
/// panel), ikon 17 (terpilih aksen, lain redup), badge melayang di
/// kanan atas pil, label 11.5 (terpilih foreground, lain redup).
fn nav_item_content<'a>(item: &'a NavigationItem, active: bool, theme: &Theme) -> El<'a> {
    let icon_fg = if item.disabled {
        faint(theme)
    } else if active {
        theme.accent
    } else {
        muted(theme)
    };
    let pill_bg = if active && !item.disabled {
        accent_bg(theme)
    } else {
        theme.current_line
    };
    let label_color = if active && !item.disabled {
        theme.foreground
    } else {
        muted(theme)
    };
    let mut layers: Vec<El<'a>> = vec![boxed(
        centered(glyph(&item.icon, 17.0, icon_fg)),
        icon_fg,
        pill_bg,
        None,
        16.0,
    )
    .width(geometry::NAV_INDICATOR_W)
    .height(geometry::NAV_INDICATOR_H)
    .into()];
    if let Some(badge) = &item.badge {
        layers.push(
            container(badge.view(theme))
                .width(Length::Fill)
                .height(Length::Fill)
                .align_x(iced::alignment::Horizontal::Right)
                .align_y(iced::alignment::Vertical::Top)
                .padding([0.0, 8.0])
                .into(),
        );
    }
    column(vec![
        stack(layers)
            .width(geometry::NAV_INDICATOR_W)
            .height(geometry::NAV_INDICATOR_H)
            .into(),
        themed_text(item.label.clone(), 11.5, label_color),
    ])
    .spacing(3.0)
    .align_x(Center)
    .into()
}

impl Badge {
    /// Pil kecil berwarna error; titik 6px bila tanpa angka.
    pub fn view(&self, theme: &Theme) -> iced::Element<'_, ComponentEvent> {
        let label = self.label().unwrap_or_default();
        boxed(
            centered(bold_text(label, 10.0, on_accent(theme), false)),
            on_accent(theme),
            self.background(theme),
            None,
            self.height() / 2.0,
        )
        .width(self.width())
        .height(self.height())
        .into()
    }
}

impl Fab {
    /// Tombol aksi utama; klik melaporkan `Pressed` (tooltip atau nama ikon).
    pub fn view(&self, theme: &Theme) -> iced::Element<'_, ComponentEvent> {
        let (bg, fg) = self.colors(theme);
        let diameter = self.size.diameter();
        let glyph_size = match self.size {
            FabSize::Small => 20.0,
            FabSize::Medium => 24.0,
            FabSize::Large => 36.0,
        };
        let identity = self.tooltip.clone().unwrap_or_else(|| self.icon.clone());
        m3_button(
            centered(glyph(&self.icon, glyph_size, fg)),
            Btn::filled(bg, fg, self.size.radius()),
            hover(theme),
            (!self.disabled).then_some(ComponentEvent::Pressed(identity)),
        )
        .width(diameter)
        .height(diameter)
        .into()
    }
}

impl ExtendedFab {
    /// FAB memanjang ikon + label; ciut menjadi ikon saja bila tidak
    /// `expanded`. Klik melaporkan `Pressed(label)`.
    pub fn view(&self, theme: &Theme) -> iced::Element<'_, ComponentEvent> {
        let (bg, fg) = Fab {
            icon: String::new(),
            size: FabSize::Medium,
            color: self.color,
            disabled: self.disabled,
            tooltip: None,
        }
        .colors(theme);
        let event = (!self.disabled).then(|| ComponentEvent::Pressed(self.label.clone()));
        if !self.expanded {
            let icon = self.icon.as_deref().unwrap_or("add");
            return m3_button(
                centered(glyph(icon, 24.0, fg)),
                Btn::filled(bg, fg, geometry::FAB_RADIUS),
                hover(theme),
                event,
            )
            .width(geometry::FAB_SIZE)
            .height(geometry::FAB_SIZE)
            .into();
        }
        let mut parts: Vec<El<'_>> = Vec::new();
        if let Some(icon) = &self.icon {
            parts.push(glyph(icon, 24.0, fg));
        }
        parts.push(bold_text(self.label.clone(), 14.0, fg, true));
        m3_button(
            row(parts).spacing(8.0).align_y(Center).into(),
            Btn::filled(bg, fg, geometry::FAB_RADIUS),
            hover(theme),
            event,
        )
        .padding([0.0, 20.0])
        .height(self.height())
        .into()
    }
}

impl Card {
    /// Kartu lama: padding 16, radius 12, jarak 8; kepala avatar 40
    /// aksen inisial penuh, judul tebal 14, subjudul redup 11.5, aksi
    /// kepala "⋮" 16 redup di kanan; isi redup 12.5; aksi bawah pil
    /// tonal. Klik isi `Pressed(title)`, aksi `Pressed(aksi)`.
    pub fn view(&self, theme: &Theme) -> iced::Element<'_, ComponentEvent> {
        let (bg, border) = self.colors(theme);
        let border = if self.selected && !self.disabled {
            Some(theme.accent)
        } else {
            border
        };
        let mut parts: Vec<El<'_>> = Vec::new();
        if self.header_avatar.is_some() || self.subtitle.is_some() || self.header_action.is_some() {
            let mut header: Vec<El<'_>> = Vec::new();
            if let Some(avatar) = &self.header_avatar {
                header.push(Avatar::initials_element(
                    Avatar::new(avatar.clone()).initials(),
                    theme,
                    40.0,
                    theme.accent,
                ));
            }
            let mut titles: Vec<El<'_>> =
                vec![bold_text(self.title.clone(), 14.0, theme.foreground, false)];
            if let Some(subtitle) = &self.subtitle {
                titles.push(themed_text(subtitle.clone(), 11.5, muted(theme)));
            }
            header.push(column(titles).spacing(8.0).into());
            header.push(space::horizontal().into());
            if let Some(action) = &self.header_action {
                header.push(glyph(action, 16.0, muted(theme)));
            }
            parts.push(row(header).spacing(8.0).align_y(Center).into());
        } else {
            parts.push(bold_text(self.title.clone(), 14.0, theme.foreground, false));
        }
        if let Some(media) = &self.media_label {
            parts.push(
                boxed(
                    centered(muted_text(format!("▦ {media}"), 14.0, theme)),
                    muted(theme),
                    raised(theme),
                    None,
                    8.0,
                )
                .width(Length::Fill)
                .height(120.0)
                .into(),
            );
        }
        if !self.body.is_empty() {
            parts.push(themed_text(self.body.clone(), 12.5, muted(theme)));
        }
        let theme_owned = theme.clone();
        let main = m3_button(
            column(parts).spacing(8.0).width(Length::Fill).into(),
            Btn {
                bg: None,
                fg: theme.foreground,
                border: None,
                radius: geometry::CARD_RADIUS,
            },
            hover(theme),
            (!self.disabled).then(|| ComponentEvent::Pressed(self.title.clone())),
        )
        .width(Length::Fill);
        let mut outer: Vec<El<'_>> = vec![main.into()];
        if !self.actions.is_empty() {
            let actions: Vec<El<'_>> = self
                .actions
                .iter()
                .map(|action| {
                    tonal_pill(
                        action,
                        theme,
                        (!self.disabled).then(|| ComponentEvent::Pressed(action.clone())),
                    )
                })
                .collect();
            outer.push(row(actions).spacing(8.0).align_y(Center).into());
        }
        boxed(
            column(outer).spacing(8.0).width(Length::Fill).into(),
            theme_owned.foreground,
            bg,
            border,
            geometry::CARD_RADIUS,
        )
        .padding(geometry::CARD_PADDING)
        .width(Length::Fill)
        .into()
    }
}

impl NavigationBar {
    /// Bar bawah tinggi 80; item klik melaporkan `Selected(label, indeks)`.
    pub fn view(&self, theme: &Theme) -> iced::Element<'_, ComponentEvent> {
        if self.items.is_empty() {
            return muted_text("NavigationBar kosong", 13.0, theme);
        }
        let items: Vec<El<'_>> = self
            .items
            .iter()
            .enumerate()
            .map(|(index, item)| {
                m3_button(
                    nav_item_content(item, index == self.selected, theme),
                    Btn::text(theme.foreground),
                    hover(theme),
                    (!item.disabled).then(|| ComponentEvent::Selected(item.label.clone(), index)),
                )
                .width(Length::FillPortion(1))
                .height(64.0)
                .into()
            })
            .collect();
        boxed(
            row(items).spacing(8.0).align_y(Center).into(),
            theme.foreground,
            theme.current_line,
            None,
            12.0,
        )
        .padding([8.0, 8.0])
        .width(Length::Fill)
        .height(geometry::NAV_BAR_HEIGHT)
        .align_y(Center)
        .into()
    }
}

impl NavigationRail {
    /// Rel samping lebar 80; item klik melaporkan `Selected(label, indeks)`.
    pub fn view(&self, theme: &Theme) -> iced::Element<'_, ComponentEvent> {
        if self.items.is_empty() {
            return muted_text("NavigationRail kosong", 13.0, theme);
        }
        let items: Vec<El<'_>> = self
            .items
            .iter()
            .enumerate()
            .map(|(index, item)| {
                m3_button(
                    nav_item_content(item, index == self.selected, theme),
                    Btn::text(theme.foreground),
                    hover(theme),
                    (!item.disabled).then(|| ComponentEvent::Selected(item.label.clone(), index)),
                )
                .width(Length::Fill)
                .height(64.0)
                .into()
            })
            .collect();
        boxed(
            column(items)
                .spacing(14.0)
                .align_x(Center)
                .width(Length::Fill)
                .into(),
            theme.foreground,
            theme.current_line,
            None,
            12.0,
        )
        .padding([12.0, 4.0])
        .width(geometry::NAV_RAIL_WIDTH)
        .into()
    }
}

impl NavigationDrawer {
    /// Laci lama tanpa wadah: judul tebal 14, item tinggi 56 padding-x
    /// 16 radius 28 (terpilih aksen lembut, lain panel), ikon 17
    /// redup, label 13, badge sesudah label. Klik
    /// `Selected(label, indeks)`. Tertutup: label + tombol buka.
    pub fn view(&self, theme: &Theme) -> iced::Element<'_, ComponentEvent> {
        let identity = self
            .title
            .clone()
            .unwrap_or_else(|| "NavigationDrawer".to_owned());
        if !self.open {
            return closed_state(
                theme,
                format!("{identity} tertutup"),
                "Buka laci",
                ComponentEvent::Pressed(identity),
            );
        }
        let title = self.title.clone().unwrap_or_else(|| "Menu".to_owned());
        let mut parts: Vec<El<'_>> = vec![bold_text(title, 14.0, theme.foreground, false)];
        if self.items.is_empty() {
            parts.push(muted_text("Tidak ada tujuan navigasi", 13.0, theme));
        }
        for (index, item) in self.items.iter().enumerate() {
            let active = index == self.selected && !item.disabled;
            let text_fg = if item.disabled {
                faint(theme)
            } else {
                theme.foreground
            };
            let icon_fg = if item.disabled {
                faint(theme)
            } else {
                muted(theme)
            };
            let mut row_parts: Vec<El<'_>> = vec![
                glyph(&item.icon, 17.0, icon_fg),
                themed_text(item.label.clone(), 13.0, text_fg),
            ];
            if let Some(badge) = &item.badge {
                row_parts.push(badge.view(theme));
            }
            let mut style = Btn::text(text_fg);
            style.radius = self.item_radius();
            style.bg = Some(if active {
                accent_bg(theme)
            } else {
                theme.current_line
            });
            parts.push(
                m3_button(
                    row(row_parts).spacing(12.0).align_y(Center).into(),
                    style,
                    hover(theme),
                    (!item.disabled).then(|| ComponentEvent::Selected(item.label.clone(), index)),
                )
                .padding([0.0, 16.0])
                .width(Length::Fill)
                .height(self.item_height())
                .into(),
            );
        }
        column(parts).spacing(8.0).width(Length::Fill).into()
    }
}

impl TopAppBar {
    /// Bilah atas lama: tinggi varian dibatasi maks 112, padding-x 16, radius
    /// 12, panel, jarak 12; ikon nav 18 foreground, judul tebal 17,
    /// aksi 17 redup sesudah judul. Klik ikon `Pressed(nama)`.
    pub fn view(&self, theme: &Theme) -> iced::Element<'_, ComponentEvent> {
        let mut parts: Vec<El<'_>> = Vec::new();
        if let Some(icon) = &self.navigation_icon {
            parts.push(
                m3_button(
                    glyph(icon, 18.0, theme.foreground),
                    Btn::text(theme.foreground),
                    hover(theme),
                    Some(ComponentEvent::Pressed(icon.clone())),
                )
                .padding([4.0, 4.0])
                .into(),
            );
        }
        parts.push(bold_text(self.title.clone(), 17.0, theme.foreground, false));
        for action in &self.actions {
            parts.push(
                m3_button(
                    glyph(action, 17.0, muted(theme)),
                    Btn::text(muted(theme)),
                    hover(theme),
                    Some(ComponentEvent::Pressed(action.clone())),
                )
                .padding([4.0, 4.0])
                .into(),
            );
        }
        boxed(
            row(parts).spacing(12.0).align_y(Center).into(),
            theme.foreground,
            theme.current_line,
            None,
            12.0,
        )
        .padding([0.0, 16.0])
        .width(Length::Fill)
        .height(self.variant.height().min(112.0))
        .align_y(Center)
        .into()
    }
}

impl BottomAppBar {
    /// Bilah bawah lama: aksi 19 redup jarak 18, tinggi 80 padding-x
    /// 16 radius 12 panel, spacer, FAB 56 radius 16 glif 22.
    pub fn view(&self, theme: &Theme) -> iced::Element<'_, ComponentEvent> {
        let mut parts: Vec<El<'_>> = self
            .actions
            .iter()
            .map(|action| {
                m3_button(
                    glyph(action, 19.0, muted(theme)),
                    Btn::text(muted(theme)),
                    hover(theme),
                    Some(ComponentEvent::Pressed(action.clone())),
                )
                .padding([4.0, 4.0])
                .into()
            })
            .collect();
        if parts.is_empty() && self.fab_icon.is_none() {
            parts.push(muted_text("BottomAppBar kosong", 13.0, theme));
        }
        parts.push(space::horizontal().into());
        if let Some(fab_icon) = &self.fab_icon {
            let (bg, fg) = Fab {
                icon: fab_icon.clone(),
                size: FabSize::Medium,
                color: FabColor::default(),
                disabled: false,
                tooltip: None,
            }
            .colors(theme);
            parts.push(
                m3_button(
                    centered(glyph(fab_icon, 22.0, fg)),
                    Btn::filled(bg, fg, 16.0),
                    hover(theme),
                    Some(ComponentEvent::Pressed(fab_icon.clone())),
                )
                .width(56.0)
                .height(56.0)
                .into(),
            );
        }
        boxed(
            row(parts).spacing(18.0).align_y(Center).into(),
            theme.foreground,
            theme.current_line,
            None,
            12.0,
        )
        .padding([0.0, 16.0])
        .width(Length::Fill)
        .height(self.height())
        .align_y(Center)
        .into()
    }
}

/// Bilah pencarian bersama untuk [`SearchBar`] dan [`SearchView`];
/// `id` menjadi identitas peristiwa teks.
fn search_bar_view<'a>(bar: &SearchBar, theme: &Theme, id: &str) -> El<'a> {
    let fg = if bar.disabled {
        faint(theme)
    } else {
        theme.foreground
    };
    let input_id = id.to_owned();
    let context = render_context();
    let mut input = text_input(&bar.placeholder, &bar.query)
        .padding(0.0)
        .size(context_font_size(14.0))
        .width(Length::Fill)
        .style({
            let (placeholder, value, selection) = (
                muted(theme),
                context_text_color_for(context, fg, ComponentState::Enabled),
                theme.selection,
            );
            move |_, _| text_input::Style {
                background: Background::Color(iced::Color::TRANSPARENT),
                border: Border {
                    color: iced::Color::TRANSPARENT,
                    width: 0.0,
                    radius: 28.0.into(),
                },
                icon: iced_color(placeholder),
                placeholder: iced_color(placeholder),
                value: iced_color(value),
                selection: iced_color(selection),
            }
        });
    if !bar.disabled {
        input = input
            .on_input(move |value| ComponentEvent::TextChanged(input_id.clone(), value))
            .on_submit(ComponentEvent::Submitted(id.to_owned(), bar.query.clone()));
    }
    let mut parts: Vec<El<'a>> = vec![
        glyph(&bar.leading_icon, 18.0, muted(theme)),
        input.into(),
        space::horizontal().into(),
    ];
    if !bar.query.is_empty() && !bar.disabled {
        parts.push(
            m3_button(
                glyph("close", 13.0, muted(theme)),
                Btn::text(muted(theme)),
                hover(theme),
                Some(ComponentEvent::Dismissed(id.to_owned())),
            )
            .padding([4.0, 6.0])
            .into(),
        );
    }
    if let Some(avatar) = &bar.trailing_avatar {
        let initials = Avatar::new(avatar.clone()).initials();
        parts.push(
            m3_button(
                Avatar::initials_element(initials, theme, 32.0, theme.accent),
                Btn::text(theme.foreground),
                hover(theme),
                (!bar.disabled).then(|| ComponentEvent::Pressed(avatar.clone())),
            )
            .padding(0.0)
            .into(),
        );
    }
    boxed(
        row(parts).spacing(12.0).align_y(Center).into(),
        fg,
        raised(theme),
        None,
        999.0,
    )
    .padding([0.0, 16.0])
    .width(Length::Fill)
    .height(geometry::SEARCH_BAR_HEIGHT)
    .align_y(Center)
    .into()
}

impl SearchBar {
    /// Pill pencarian tinggi 56; ketik `TextChanged`, Enter `Submitted`,
    /// tombol × (kueri tak kosong) `Dismissed`, avatar `Pressed`.
    pub fn view(&self, theme: &Theme) -> iced::Element<'_, ComponentEvent> {
        search_bar_view(self, theme, "SearchBar")
    }
}

impl SearchView {
    /// Bilah pencarian + saran tombol kecil "⌕ {nama}" sebaris saat
    /// aktif; klik saran `Selected(saran, indeks asal)`.
    pub fn view(&self, theme: &Theme) -> iced::Element<'_, ComponentEvent> {
        let bar = search_bar_view(&self.bar, theme, "SearchView");
        if !self.active {
            return bar;
        }
        const MAX_SUGGESTIONS: usize = 24;
        let query = self.bar.query.to_lowercase();
        let mut suggestions: Vec<El<'_>> = Vec::new();
        let mut hidden = 0usize;
        for (index, suggestion) in self.suggestions.iter().enumerate() {
            if !query.is_empty() && !suggestion.to_lowercase().contains(&query) {
                continue;
            }
            if suggestions.len() >= MAX_SUGGESTIONS {
                hidden += 1;
                continue;
            }
            suggestions.push(small_button(
                &format!("⌕ {suggestion}"),
                false,
                theme,
                ComponentEvent::Selected(suggestion.clone(), index),
            ));
        }
        if hidden > 0 {
            suggestions.push(muted_text(format!("+{hidden} lainnya"), 12.0, theme));
        }
        if suggestions.is_empty() {
            suggestions.push(muted_text("Tidak ada saran", 13.0, theme));
        }
        column(vec![
            bar,
            row(suggestions).spacing(8.0).align_y(Center).wrap().into(),
        ])
        .spacing(8.0)
        .width(Length::Fill)
        .into()
    }
}

impl Dialog {
    /// Dialog lama: tertutup label "Dialog tertutup" + tombol kecil
    /// "Buka dialog"; terbuka padding 24 radius 28 `raised` bayangan
    /// jarak 10, ikon 22 merah, judul tebal 17, isi redup 13, aksi
    /// pil tonal. Konfirmasi `Pressed(label)`, batal `Dismissed(title)`.
    pub fn view(&self, theme: &Theme) -> iced::Element<'_, ComponentEvent> {
        if !self.open {
            return closed_state(
                theme,
                "Dialog tertutup".to_owned(),
                "Buka dialog",
                ComponentEvent::Pressed(self.title.clone()),
            );
        }
        let mut parts: Vec<El<'_>> = Vec::new();
        if let Some(icon) = &self.icon {
            parts.push(glyph(icon, 22.0, theme.syntax.error));
        }
        parts.push(bold_text(self.title.clone(), 17.0, theme.foreground, false));
        if !self.body.is_empty() {
            parts.push(themed_text(self.body.clone(), 13.0, muted(theme)));
        }
        let mut actions: Vec<El<'_>> = Vec::new();
        if let Some(dismiss) = &self.dismiss_label {
            actions.push(tonal_pill(
                dismiss,
                theme,
                Some(ComponentEvent::Dismissed(self.title.clone())),
            ));
        }
        actions.push(tonal_pill(
            &self.confirm_label,
            theme,
            Some(ComponentEvent::Pressed(self.confirm_label.clone())),
        ));
        parts.push(row(actions).spacing(8.0).align_y(Center).into());
        let theme = theme.clone();
        container(column(parts).spacing(10.0).width(Length::Fill))
            .padding(24.0)
            .width(Length::Fill)
            .style(move |_| container::Style {
                text_color: Some(iced_color(theme.foreground)),
                background: Some(Background::Color(iced_color(raised(&theme)))),
                border: Border {
                    color: iced_color(raised(&theme)),
                    width: 0.0,
                    radius: 28.0.into(),
                },
                shadow: Shadow {
                    color: iced::Color::from_rgba8(0, 0, 0, 0.35),
                    offset: Vector::new(0.0, 8.0),
                    blur_radius: 24.0,
                },
                snap: false,
            })
            .into()
    }
}

impl BottomSheet {
    /// Lembar lama: padding 16, radius atas 28, `raised` bayangan,
    /// jarak 10, gagang seret di tengah (lebar/status mengikuti
    /// `expanded_fraction`), judul tebal 14 + tombol tutup "×"
    /// (`Dismissed(identity)`), isi redup 12.5 rata tengah. Tinggi
    /// minimum lembar mencerminkan `expanded_fraction` (0.0..=1.0).
    /// Tertutup label + tombol buka.
    pub fn view(&self, theme: &Theme) -> iced::Element<'_, ComponentEvent> {
        let identity = self
            .title
            .clone()
            .unwrap_or_else(|| "BottomSheet".to_owned());
        if !self.open {
            return closed_state(
                theme,
                format!("{identity} tertutup"),
                "Buka lembar",
                ComponentEvent::Pressed(identity),
            );
        }
        let fraction = if self.expanded_fraction.is_finite() {
            self.expanded_fraction.clamp(0.0, 1.0)
        } else {
            0.5
        };
        let (handle_w, handle_h) = self.drag_handle();
        let handle_color = if fraction >= 0.9 {
            theme.accent
        } else {
            muted(theme)
        };
        let handle = row(vec![
            space::horizontal().into(),
            boxed(
                Space::new().width(handle_w).height(handle_h).into(),
                handle_color,
                handle_color,
                None,
                handle_h / 2.0,
            )
            .width(handle_w)
            .height(handle_h)
            .into(),
            space::horizontal().into(),
        ])
        .align_y(Center);
        let close_btn = m3_button(
            centered(themed_text("×", 15.0, muted(theme))),
            Btn::text(muted(theme)),
            hover(theme),
            Some(ComponentEvent::Dismissed(identity.clone())),
        )
        .width(24.0)
        .height(24.0);
        let mut header_parts: Vec<El<'_>> = vec![
            muted_text(
                format!("{}%", (fraction * 100.0).round() as i32),
                11.0,
                theme,
            ),
            space::horizontal().into(),
        ];
        if let Some(title) = &self.title {
            header_parts.push(bold_text(title.clone(), 14.0, theme.foreground, false));
            header_parts.push(space::horizontal().into());
        }
        header_parts.push(close_btn.into());
        let mut parts: Vec<El<'_>> = vec![
            handle.into(),
            row(header_parts)
                .spacing(8.0)
                .width(Length::Fill)
                .align_y(Center)
                .into(),
        ];
        if !self.body.is_empty() {
            parts.push(
                container(themed_text(self.body.clone(), 12.5, muted(theme)))
                    .width(Length::Fill)
                    .align_x(Center)
                    .into(),
            );
        }
        let target_height = 104.0 + fraction * 140.0;
        let theme = theme.clone();
        container(column(parts).spacing(10.0).width(Length::Fill))
            .padding(16.0)
            .width(Length::Fill)
            .height(Length::Fixed(target_height))
            .style(move |_| container::Style {
                text_color: Some(iced_color(theme.foreground)),
                background: Some(Background::Color(iced_color(raised(&theme)))),
                border: Border {
                    color: iced_color(raised(&theme)),
                    width: 0.0,
                    radius: iced::border::Radius {
                        top_left: geometry::SHEET_RADIUS,
                        top_right: geometry::SHEET_RADIUS,
                        bottom_right: 0.0,
                        bottom_left: 0.0,
                    },
                },
                shadow: Shadow {
                    color: iced::Color::from_rgba8(0, 0, 0, 0.35),
                    offset: Vector::new(0.0, 8.0),
                    blur_radius: 24.0,
                },
                snap: false,
            })
            .into()
    }
}

impl Snackbar {
    /// Snackbar lama: padding 16x12, radius 4, latar `hover`
    /// bayangan, jarak 12, pesan 13 foreground, aksi pil tonal.
    /// Aksi `Pressed(label)`, × `Dismissed(message)`.
    pub fn view(&self, theme: &Theme) -> iced::Element<'_, ComponentEvent> {
        if !self.visible {
            return muted_text("Snackbar tertutup".to_owned(), 12.5, theme);
        }
        let mut parts: Vec<El<'_>> = vec![
            themed_text(self.message.clone(), 13.0, theme.foreground),
            space::horizontal().into(),
        ];
        if let Some(action) = &self.action_label {
            parts.push(tonal_pill(
                action,
                theme,
                Some(ComponentEvent::Pressed(action.clone())),
            ));
        }
        if self.show_close {
            parts.push(
                m3_button(
                    glyph("close", 13.0, muted(theme)),
                    Btn::text(muted(theme)),
                    raised(theme),
                    Some(ComponentEvent::Dismissed(self.message.clone())),
                )
                .padding([4.0, 6.0])
                .into(),
            );
        }
        let theme = theme.clone();
        container(row(parts).spacing(12.0).align_y(Center))
            .padding([12.0, 16.0])
            .width(Length::Fill)
            .style(move |_| container::Style {
                text_color: Some(iced_color(theme.foreground)),
                background: Some(Background::Color(iced_color(hover(&theme)))),
                border: Border {
                    color: iced_color(hover(&theme)),
                    width: 0.0,
                    radius: 4.0.into(),
                },
                shadow: Shadow {
                    color: iced::Color::from_rgba8(0, 0, 0, 0.35),
                    offset: Vector::new(0.0, 4.0),
                    blur_radius: 12.0,
                },
                snap: false,
            })
            .into()
    }
}

impl SnackbarHost {
    /// Snackbar yang sedang tampil + keterangan jumlah antrean.
    pub fn view(&self, theme: &Theme) -> iced::Element<'_, ComponentEvent> {
        match &self.current {
            None => muted_text("Tidak ada snackbar", 12.5, theme),
            Some(current) => {
                let mut parts: Vec<El<'_>> = vec![current.view(theme)];
                if !self.queue.is_empty() {
                    parts.push(muted_text(
                        format!("+{} snackbar dalam antrean", self.queue.len()),
                        12.0,
                        theme,
                    ));
                }
                column(parts).spacing(4.0).width(Length::Fill).into()
            }
        }
    }
}

impl DatePicker {
    /// Kalender lama: tombol kecil ‹, judul tebal 14 "{bulan} {tahun}",
    /// tombol kecil ›; hari pekan lebar 36 11 redup; tanggal 36
    /// lingkaran (terpilih aksen teks `on_accent`, lain panel
    /// foreground) 12.5; teks terpilih aksen 12.5. Tanggal klik
    /// `Selected("DatePicker:YYYY-MM", hari)`.
    pub fn view(&self, theme: &Theme) -> iced::Element<'_, ComponentEvent> {
        let identity = format!("DatePicker:{}-{:02}", self.year, self.month);
        let header = row(vec![
            small_button(
                "‹",
                false,
                theme,
                ComponentEvent::Pressed("DatePicker:previous".to_owned()),
            ),
            bold_text(
                format!("{} {}", self.month_name(), self.year),
                14.0,
                theme.foreground,
                false,
            ),
            small_button(
                "›",
                false,
                theme,
                ComponentEvent::Pressed("DatePicker:next".to_owned()),
            ),
        ])
        .align_y(Center)
        .spacing(8.0);
        let weekdays: Vec<El<'_>> = ["Min", "Sen", "Sel", "Rab", "Kam", "Jum", "Sab"]
            .iter()
            .map(|day| {
                container(themed_text((*day).to_owned(), 11.0, muted(theme)))
                    .width(36.0)
                    .align_x(Center)
                    .into()
            })
            .collect();
        let mut weeks: Vec<El<'_>> = vec![header.into(), row(weekdays).spacing(0.0).into()];
        let blanks = self.first_weekday();
        let days = self.days_in_month();
        let cells = blanks + days;
        let mut day = 1_u32;
        for week in 0..cells.div_ceil(7) {
            let mut row_cells: Vec<El<'_>> = Vec::new();
            for weekday in 0..7 {
                let cell = week * 7 + weekday;
                if cell < blanks || day > days {
                    row_cells.push(Space::new().width(36.0).height(36.0).into());
                } else {
                    let selected = self.selected_day == Some(day);
                    let (bg, fg) = if selected {
                        (theme.accent, on_accent(theme))
                    } else {
                        (theme.current_line, theme.foreground)
                    };
                    row_cells.push(
                        m3_button(
                            centered(themed_text(day.to_string(), 12.5, fg)),
                            Btn::filled(bg, fg, 18.0),
                            hover(theme),
                            Some(ComponentEvent::Selected(identity.clone(), day as usize)),
                        )
                        .width(36.0)
                        .height(36.0)
                        .into(),
                    );
                    day += 1;
                }
            }
            weeks.push(row(row_cells).spacing(0.0).into());
        }
        if let Some(text) = self.selected_text() {
            weeks.push(themed_text(text, 12.5, theme.accent));
        }
        column(weeks).spacing(8.0).into()
    }
}

impl TimePicker {
    /// Jam interaktif M3: lingkaran dial `raised` menampilkan waktu
    /// saat ini, lengkap tombol −/+ jam (`ValueChanged("TimePicker:hour", h)`),
    /// −/+ menit (`ValueChanged("TimePicker:minute", m)`), dan tombol
    /// toggle AM/PM saat format 12 jam (`Toggled("TimePicker:pm", is_pm)`).
    pub fn view(&self, theme: &Theme) -> iced::Element<'_, ComponentEvent> {
        let hour = self.hour % 24;
        let minute = self.minute % 60;
        let prev_hour = (hour + 23) % 24;
        let next_hour = (hour + 1) % 24;
        let prev_minute = (minute + 59) % 60;
        let next_minute = (minute + 1) % 60;
        let display = boxed(
            centered(bold_text(self.text(), 28.0, theme.foreground, false)),
            theme.foreground,
            raised(theme),
            Some(theme.border),
            80.0,
        )
        .width(160.0)
        .height(160.0);
        let hour_controls = row(vec![
            small_button(
                "−",
                false,
                theme,
                ComponentEvent::ValueChanged("TimePicker:hour".to_owned(), prev_hour as f32),
            ),
            themed_text(format!("{hour:02} j"), 12.0, muted(theme)),
            small_button(
                "+",
                false,
                theme,
                ComponentEvent::ValueChanged("TimePicker:hour".to_owned(), next_hour as f32),
            ),
        ])
        .spacing(6.0)
        .align_y(Center);
        let minute_controls = row(vec![
            small_button(
                "−",
                false,
                theme,
                ComponentEvent::ValueChanged("TimePicker:minute".to_owned(), prev_minute as f32),
            ),
            themed_text(format!("{minute:02} m"), 12.0, muted(theme)),
            small_button(
                "+",
                false,
                theme,
                ComponentEvent::ValueChanged("TimePicker:minute".to_owned(), next_minute as f32),
            ),
        ])
        .spacing(6.0)
        .align_y(Center);
        let mut controls: Vec<El<'_>> = vec![hour_controls.into(), minute_controls.into()];
        if !self.use_24_hour {
            let is_pm = hour >= 12;
            controls.push(small_button(
                if is_pm { "PM" } else { "AM" },
                is_pm,
                theme,
                ComponentEvent::Toggled("TimePicker:pm".to_owned(), !is_pm),
            ));
        }
        column(vec![
            display.into(),
            row(controls).spacing(10.0).align_y(Center).into(),
        ])
        .spacing(10.0)
        .align_x(Center)
        .into()
    }
}

impl Carousel {
    /// Carousel lama: kartu utama 220x140 padding 14 radius 20 aksen
    /// lembut judul tebal 17 (plus subjudul redup bila ada) kiri-bawah,
    /// intipan 56x140 radius 20 `raised` berisi cuplikan judul kartu
    /// berikutnya; bawah tombol kecil ‹ Sebelumnya, "1 / 3" redup 12,
    /// Berikutnya ›. Klik melaporkan `Selected(judul tujuan, indeks)`.
    pub fn view(&self, theme: &Theme) -> iced::Element<'_, ComponentEvent> {
        if self.items.is_empty() {
            return muted_text("Carousel kosong", 12.5, theme);
        }
        let index = self.index.min(self.items.len() - 1);
        let current = &self.items[index];
        let len = self.items.len();
        let previous = if index == 0 { len - 1 } else { index - 1 };
        let next = (index + 1) % len;
        let mut card_lines: Vec<El<'_>> = vec![bold_text(
            current.title.clone(),
            17.0,
            theme.foreground,
            false,
        )];
        if let Some(subtitle) = &current.subtitle {
            if !subtitle.trim().is_empty() {
                card_lines.push(themed_text(subtitle.clone(), 12.0, muted(theme)));
            }
        }
        let main = m3_button(
            container(column(card_lines).spacing(4.0))
                .width(Length::Fill)
                .height(Length::Fill)
                .align_x(iced::alignment::Horizontal::Left)
                .align_y(iced::alignment::Vertical::Bottom)
                .into(),
            Btn::filled(tone_bg(theme, theme.accent), theme.foreground, 20.0),
            hover(theme),
            Some(ComponentEvent::Selected(current.title.clone(), index)),
        )
        .padding(14.0)
        .width(220.0)
        .height(140.0);
        let mut top: Vec<El<'_>> = vec![main.into()];
        if len > 1 {
            let next_item = &self.items[next];
            let peek_label: String = next_item.title.chars().take(6).collect();
            top.push(
                m3_button(
                    container(
                        column(vec![
                            themed_text("›", 14.0, muted(theme)),
                            themed_text(peek_label, 11.0, muted(theme)),
                        ])
                        .spacing(4.0)
                        .align_x(Center),
                    )
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .center_x(Length::Fill)
                    .center_y(Length::Fill)
                    .into(),
                    Btn::filled(raised(theme), theme.foreground, 20.0),
                    hover(theme),
                    Some(ComponentEvent::Selected(next_item.title.clone(), next)),
                )
                .padding(6.0)
                .width(56.0)
                .height(140.0)
                .into(),
            );
        }
        column(vec![
            row(top).spacing(8.0).align_y(Center).into(),
            row(vec![
                small_button(
                    "‹ Sebelumnya",
                    false,
                    theme,
                    ComponentEvent::Selected(self.items[previous].title.clone(), previous),
                ),
                themed_text(format!("{} / {}", index + 1, len), 12.0, muted(theme)),
                small_button(
                    "Berikutnya ›",
                    false,
                    theme,
                    ComponentEvent::Selected(self.items[next].title.clone(), next),
                ),
            ])
            .spacing(8.0)
            .align_y(Center)
            .into(),
        ])
        .spacing(8.0)
        .into()
    }
}

struct CircularProgressProgram {
    fraction: f32,
    track: iced::Color,
    bar: iced::Color,
}

impl canvas::Program<ComponentEvent> for CircularProgressProgram {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &iced::Renderer,
        _theme: &iced::Theme,
        bounds: iced::Rectangle,
        _cursor: iced::mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let side = bounds.width.min(bounds.height).max(8.0);
        let stroke_width = 4.0;
        let radius = (side / 2.0 - stroke_width).max(2.0);
        let center = Point::new(bounds.width / 2.0, bounds.height / 2.0);
        let track_path = canvas::Path::circle(center, radius);
        frame.stroke(
            &track_path,
            canvas::Stroke::default()
                .with_color(self.track)
                .with_width(stroke_width),
        );
        let fraction = if self.fraction.is_finite() {
            self.fraction.clamp(0.0, 1.0)
        } else {
            0.0
        };
        if fraction > 0.0 {
            let sweep = fraction * std::f32::consts::TAU;
            let start = -std::f32::consts::FRAC_PI_2;
            let end = start + sweep;
            let arc_path = canvas::Path::new(|builder| {
                builder.arc(canvas::path::Arc {
                    center,
                    radius,
                    start_angle: iced::Radians(start),
                    end_angle: iced::Radians(end),
                });
            });
            frame.stroke(
                &arc_path,
                canvas::Stroke::default()
                    .with_color(self.bar)
                    .with_width(stroke_width)
                    .with_line_cap(canvas::LineCap::Round),
            );
        }
        vec![frame.into_geometry()]
    }
}

impl ProgressIndicator {
    /// Indikator lama: batang tinggi 4 radius penuh trek `hover` isi
    /// aksen; label "Linear {persen}%" redup 12 di atasnya. Sirkular
    /// lingkaran berbingkai aksen berisi persen.
    ///
    /// Bentuk tak tentu (`value: None`) kini beranimasi sendiri
    /// berbasis waktu dan meminta redraw berikutnya tanpa tick host:
    /// linear segmen meluncur, sirkular busur berputar. Bentuk
    /// tertentu dan reduced-motion tampil statis dan tidak meminta
    /// redraw sama sekali.
    pub fn view(&self, theme: &Theme) -> iced::Element<'_, ComponentEvent> {
        let fraction = self.fraction();
        let percent = (fraction * 100.0).round() as i32;
        match self.kind {
            ProgressKind::Linear => {
                let (track, bar) = (hover(theme), theme.accent);
                let bar_element: iced::Element<'_, ComponentEvent> = match self.value {
                    Some(_) => progress_bar(0.0..=1.0, fraction)
                        .girth(4.0)
                        .style(move |_| progress_bar::Style {
                            background: Background::Color(iced_color(track)),
                            bar: Background::Color(iced_color(bar)),
                            border: Border {
                                color: iced::Color::TRANSPARENT,
                                width: 0.0,
                                radius: 2.0.into(),
                            },
                        })
                        .into(),
                    None => indeterminate_canvas(
                        theme,
                        IndeterminateKind::LinearBar,
                        true,
                        bar,
                        track,
                        0.0,
                        duration::EXTRA_LONG_4,
                        Length::Fill,
                        Length::Fixed(4.0),
                    ),
                };
                column(vec![
                    themed_text(
                        if self.value.is_some() {
                            format!("Linear {percent}%")
                        } else {
                            "Linear tak tentu".to_owned()
                        },
                        12.0,
                        muted(theme),
                    ),
                    bar_element,
                ])
                .spacing(8.0)
                .width(Length::Fill)
                .into()
            }
            ProgressKind::Circular => {
                let circle: iced::Element<'_, ComponentEvent> = match self.value {
                    Some(_) => stack(vec![
                        canvas(CircularProgressProgram {
                            fraction,
                            track: iced_color(hover(theme)),
                            bar: iced_color(theme.accent),
                        })
                        .width(56.0)
                        .height(56.0)
                        .into(),
                        container(themed_text(format!("{percent}%"), 13.0, theme.accent))
                            .width(56.0)
                            .height(56.0)
                            .center_x(56.0)
                            .center_y(56.0)
                            .into(),
                    ])
                    .width(56.0)
                    .height(56.0)
                    .into(),
                    None => indeterminate_canvas(
                        theme,
                        IndeterminateKind::CircularArc,
                        true,
                        theme.accent,
                        hover(theme),
                        0.0,
                        duration::EXTRA_LONG_4,
                        Length::Fixed(56.0),
                        Length::Fixed(56.0),
                    ),
                };
                column(vec![
                    circle,
                    themed_text(
                        if self.value.is_some() {
                            format!("Sirkular {percent}%")
                        } else {
                            "Sirkular tak tentu".to_owned()
                        },
                        12.0,
                        muted(theme),
                    ),
                ])
                .spacing(8.0)
                .align_x(Center)
                .into()
            }
        }
    }
}

/// Nama komponen Material 3 tambahan di modul ini.
pub const MATERIAL3_CATALOG: &[&str] = &[
    "Badge",
    "Fab",
    "ExtendedFab",
    "Card",
    "NavigationBar",
    "NavigationRail",
    "NavigationDrawer",
    "TopAppBar",
    "BottomAppBar",
    "SearchBar",
    "SearchView",
    "Dialog",
    "BottomSheet",
    "Snackbar",
    "DatePicker",
    "TimePicker",
    "Carousel",
    "ProgressIndicator",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn badge_labels() {
        assert!(Badge::dot().is_dot());
        assert_eq!(Badge::count(1).label().as_deref(), Some("1"));
        assert_eq!(Badge::count(1000).label().as_deref(), Some("999+"));
        assert_eq!(Badge::count(1).width(), 16.0);
        assert!(Badge::count(1000).width() > 16.0);
    }

    #[test]
    fn fab_geometry_and_disabled_colors() {
        let theme = Theme::hutan_siang();
        let fab = Fab::new("add");
        assert_eq!(fab.size.diameter(), 56.0);
        assert_eq!(fab.size.radius(), 16.0);
        let mut off = fab.clone();
        off.disabled = true;
        assert_eq!(off.colors(&theme).1.a, 97);
        let mut ext = ExtendedFab::new("Buat").with_icon("add");
        assert!(!ext.toggle_expanded());
    }

    #[test]
    fn navigation_selection() {
        let mut bar = NavigationBar::new(vec![
            NavigationItem::new("home", "Beranda").with_badge(Badge::count(3)),
            NavigationItem {
                disabled: true,
                ..NavigationItem::new("lock", "Terkunci")
            },
        ]);
        assert!(!bar.select(1));
        assert!(bar.select(0));
        let mut drawer = NavigationDrawer::new(vec![NavigationItem::new("inbox", "Kotak masuk")]);
        drawer.open = true;
        assert!(drawer.select(0));
        assert!(!drawer.open, "drawer modal menutup setelah memilih");
    }

    #[test]
    fn search_filters_suggestions() {
        let mut view =
            SearchView::new("Cari", vec!["Hutan".into(), "Sawit".into(), "Hujan".into()]);
        view.bar.set_query("hu");
        assert_eq!(view.filtered(), vec!["Hutan", "Hujan"]);
    }

    #[test]
    fn date_picker_calendar_math() {
        let mut picker = DatePicker::new(2024, 2);
        assert_eq!(picker.days_in_month(), 29);
        assert!(picker.select_day(29));
        assert!(!picker.select_day(30));
        assert_eq!(picker.selected_text().as_deref(), Some("29 Februari 2024"));
        // 1 Februari 2024 adalah Kamis (4 bila Minggu = 0).
        assert_eq!(picker.first_weekday(), 4);
        picker.next_month();
        assert_eq!((picker.year, picker.month), (2024, 3));
        let mut dec = DatePicker::new(2026, 12);
        dec.next_month();
        assert_eq!((dec.year, dec.month), (2027, 1));
    }

    #[test]
    fn time_picker_wraps() {
        let mut time = TimePicker::new(23, 50);
        time.add_minutes(20);
        assert_eq!(time.text(), "00:10");
        time.use_24_hour = false;
        assert_eq!(time.text(), "12:10 AM");
        assert_eq!(TimePicker::new(6, 0).hour_angle(), 180.0);
    }

    #[test]
    fn snackbar_queue_and_sheet() {
        let mut host = SnackbarHost::default();
        host.show(Snackbar::new("Satu"));
        host.show(Snackbar::new("Dua").with_action("Urungkan"));
        assert_eq!(host.current.as_ref().unwrap().message, "Satu");
        host.dismiss_current();
        assert_eq!(host.current.as_ref().unwrap().message, "Dua");
        let mut sheet = BottomSheet::new("Isi");
        sheet.set_fraction(1.5);
        assert_eq!(sheet.expanded_fraction, 1.0);
        sheet.dismiss();
        assert!(!sheet.open);
    }

    #[test]
    fn carousel_and_progress() {
        let mut carousel = Carousel::new(vec![CarouselItem::new("A"), CarouselItem::new("B")]);
        assert_eq!(carousel.previous_item(), 1);
        assert_eq!(carousel.next_item(), 0);
        let mut progress = ProgressIndicator::circular(0.5);
        progress.set_value(2.0);
        assert_eq!(progress.fraction(), 1.0);
        let theme = Theme::hutan_malam();
        let _ = progress.view(&theme);
        assert_eq!(MATERIAL3_CATALOG.len(), 18);
    }

    #[test]
    fn time_picker_view_interactive_and_bottom_sheet_fraction() {
        let theme = Theme::hutan_malam();
        let mut time = TimePicker::new(9, 15);
        let _ = time.view(&theme);
        time.use_24_hour = false;
        let _ = time.view(&theme);
        let mut sheet = BottomSheet::new("Isi lembar");
        sheet.title = Some("Judul".to_owned());
        sheet.expanded_fraction = f32::NAN;
        let _ = sheet.view(&theme);
    }
}
