//! Komponen Material Design 3, implementasi clean-room Nyawit.
//!
//! Bentuk dan keadaan mengikuti spesifikasi Material Design 3 yang baku
//! serta catatan referensi desain pengguna di `docs/design-references/`.
//! Tidak ada kode atau aset dari berkas Figma yang disalin; warna selalu
//! dipetakan ke token tema Hutan Malam/Siang.

use crate::Tone;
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
        let mut y = self.year;
        if self.month < 3 {
            y -= 1;
        }
        ((y + y / 4 - y / 100 + y / 400 + t[(self.month - 1) as usize] + 1) % 7) as u32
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
        if self.month == 12 {
            self.month = 1;
            self.year += 1;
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
        if self.month == 1 {
            self.month = 12;
            self.year -= 1;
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
        ][(self.month - 1) as usize]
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
        let total = (self.hour as i32 * 60 + self.minute as i32 + delta).rem_euclid(24 * 60);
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
            self.index = (self.index + 1) % self.items.len();
        }
        self.index
    }
    pub fn previous_item(&mut self) -> usize {
        if !self.items.is_empty() {
            self.index = if self.index == 0 {
                self.items.len() - 1
            } else {
                self.index - 1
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
        self.value.unwrap_or(0.0).clamp(0.0, 1.0)
    }
    pub fn set_value(&mut self, value: f32) {
        if value.is_finite() {
            self.value = Some(value.clamp(0.0, 1.0));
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
        assert_eq!(MATERIAL3_CATALOG.len(), 18);
    }
}
