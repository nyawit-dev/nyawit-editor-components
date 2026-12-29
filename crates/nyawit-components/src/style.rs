//! Kustomisasi per-komponen dinamis ala Material 3 + scale ala Compose.
//!
//! Setiap komponen katalog bisa dibungkus [`Styled`] lewat
//! [`StyleExt::styled`], lalu disesuaikan per-instance tanpa mengubah
//! tema global, mirip parameter `colors`/`shape`/`contentPadding`/
//! `elevation` pada komponen Material 3 di Compose:
//!
//! ```rust
//! use nyawit_components::{Button, ComponentState, StyleExt};
//! use nyawit_editor_theme::{Color, Theme};
//!
//! let theme = Theme::hutan_malam();
//! let tombol = Button::filled("Simpan")
//!     .styled()
//!     .background(Color::rgb(0x7C, 0x3A, 0xED))
//!     .shape(8.0)
//!     .height(48.0)
//!     .scale(1.2);
//! let gaya = tombol.resolve(&theme, ComponentState::Enabled);
//! assert_eq!(gaya.background, Color::rgb(0x7C, 0x3A, 0xED));
//! assert_eq!(gaya.shape.top_left, 8.0);
//! assert_eq!(gaya.height, Some(48.0));
//! assert_eq!(gaya.visual_height(48.0), 48.0 * 1.2);
//! ```
//!
//! Dua jenis scale dibedakan tegas seperti di Compose:
//!
//! - **Scale visual** ([`Scale`], seperti `Modifier.scale` /
//!   `graphicsLayer`): hanya gambar akhir yang membesar/mengecil dari
//!   titik pivot ([`TransformOrigin`]); ukuran layout dan tetangga
//!   tidak berubah. Hasilnya terbaca lewat
//!   [`ResolvedStyle::visual_width`]/[`ResolvedStyle::visual_height`]
//!   dan [`ResolvedStyle::transform_offset`].
//! - **Density scale** ([`Density`], seperti `LocalDensity`): mengubah
//!   dp/sp menjadi piksel logis sehingga ukuran layout, padding,
//!   radius, dan font benar-benar berubah. Diatur global lewat
//!   `Theme::with_density`/`with_font_scale`, dan bisa dioverride
//!   per-komponen lewat [`Styled::density`]/[`Styled::font_scale`].
//!
//! [`Styled::view`] menembus ke dalam komponen, bukan hanya membungkus
//! permukaannya: sebelum komponen menggambar dirinya, override warna
//! teks per-keadaan, ukuran font, alpha, dan density/font-scale
//! dipasang sebagai [`RenderStyleContext`] aktif, dan helper teks
//! katalog membaca konteks itu saat membangun element. Ukuran font
//! override adalah ukuran dasar komponen (seperti
//! [`ResolvedStyle::font_size`]); teks turunan yang lebih besar/kecil
//! di dalam komponen diskalakan proporsional agar hierarkinya tetap.
//! Scale visual diterapkan widget pembungkus yang menggambar isi
//! dengan transformasi renderer dari pivot, tanpa mengubah layout,
//! dan memetakan balik posisi kursor untuk interaksi.
//!
//! Batas yang jujur: renderer iced hanya menyediakan transformasi
//! scale seragam, jadi `scale_xy` non-seragam dirender dengan faktor
//! seragam rata-rata geometris kedua sumbu (lihat
//! [`Scale::render_factor`]); nilai persisnya tetap terbaca lewat
//! [`Styled::resolve`]. Overlay (tooltip/menu melayang) dan permukaan
//! internal komponen tidak ikut diskalakan/diredupkan alpha, dan
//! warna semantik di dalam komponen (mis. teks redup, aksen, error)
//! ikut tertimpa bila warna teks override diisi — itu memang arti
//! override per-instance. Teks yang dibangun komponen di luar helper
//! katalog pada closure gaya yang tidak menangkap konteks juga tidak
//! tertimpa; daftarnya menyusut seiring helper bersama dipakai.

use std::cell::RefCell;
use std::ops::{Deref, DerefMut};

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer::{self, Renderer as _};
use iced::advanced::widget::{tree, Operation, Tree, Widget};
use iced::advanced::{mouse, overlay, Clipboard, Shell};
use iced::widget::container;
use iced::{
    Background, Border, Element, Event, Length, Point, Rectangle, Shadow, Size, Transformation,
    Vector,
};
use nyawit_editor_theme::{Color, Theme};

use crate::extra::{
    ButtonGroup, ColorPicker, FabMenu, NumberInput, RangeSlider, Select, SideSheet, SplitButton,
};
use crate::git_graph::GitLogGraph;
use crate::native::{iced_color, ComponentEvent};

pub use nyawit_editor_theme::Density;

use crate::collab::{
    AgentMessage, AgentPanel, AgentThread, DiagnosticIndicator, Facepile, GitStatusIndicator,
    GitStatusSummary, KeybindingDisplay, ParticipantAvatar, PromptInput, ToolCallCard,
};
use crate::editor_advanced::{
    CompletionItem, CompletionPopup, DiagnosticSummary, EditorChrome, EditorStatusBar,
    FindReplaceBar, Gutter, HoverPopup, InlineDiagnostics, Minimap, StickyScroll,
};
use crate::general::{
    Accordion, Breadcrumb, Image, MarkdownPreview, Pagination, ProgressBar, RadioButton,
    RadioGroup, SegmentedControl, Slider, Spinner, Splitter, Thumbnail,
};
use crate::material3::{
    geometry, Badge, BottomAppBar, BottomSheet, Card, Carousel, DatePicker, Dialog, ExtendedFab,
    Fab, NavigationBar, NavigationDrawer, NavigationRail, ProgressIndicator, SearchBar, SearchView,
    Snackbar, SnackbarHost, TimePicker, TopAppBar,
};
use crate::{
    Avatar, Banner, Button, ButtonState, Callout, Checkbox, Chip, DataTable, Divider, Icon,
    IconButton, Label, List, Menu, Modal, Notification, Popover, Scrollbar, Tab, TabBar, TextField,
    Toggle, Tooltip, TreeNode,
};

/// Keadaan interaksi untuk resolusi warna per-keadaan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ComponentState {
    #[default]
    Enabled,
    Disabled,
    Hover,
    Pressed,
    Selected,
    Focused,
}

impl From<ButtonState> for ComponentState {
    fn from(state: ButtonState) -> Self {
        match state {
            ButtonState::Normal => Self::Enabled,
            ButtonState::Hover => Self::Hover,
            ButtonState::Pressed => Self::Pressed,
            ButtonState::Disabled => Self::Disabled,
        }
    }
}

impl From<crate::material3::InteractionState> for ComponentState {
    fn from(state: crate::material3::InteractionState) -> Self {
        use crate::material3::InteractionState as S;
        match state {
            S::Enabled => Self::Enabled,
            S::Hover => Self::Hover,
            S::Focus => Self::Focused,
            S::Pressed | S::Dragged => Self::Pressed,
            S::Disabled => Self::Disabled,
        }
    }
}

/// Radius sudut per sudut, dalam dp (sebelum density).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct CornerRadius {
    pub top_left: f32,
    pub top_right: f32,
    pub bottom_right: f32,
    pub bottom_left: f32,
}

impl CornerRadius {
    pub const ZERO: Self = Self {
        top_left: 0.0,
        top_right: 0.0,
        bottom_right: 0.0,
        bottom_left: 0.0,
    };

    /// Radius sama di keempat sudut.
    pub const fn all(radius: f32) -> Self {
        Self {
            top_left: radius,
            top_right: radius,
            bottom_right: radius,
            bottom_left: radius,
        }
    }

    /// Radius per sudut: kiri-atas, kanan-atas, kanan-bawah, kiri-bawah.
    pub const fn only(top_left: f32, top_right: f32, bottom_right: f32, bottom_left: f32) -> Self {
        Self {
            top_left,
            top_right,
            bottom_right,
            bottom_left,
        }
    }

    /// Radius hanya sudut atas (mis. bottom sheet).
    pub const fn top(radius: f32) -> Self {
        Self::only(radius, radius, 0.0, 0.0)
    }

    /// Radius hanya sudut bawah.
    pub const fn bottom(radius: f32) -> Self {
        Self::only(0.0, 0.0, radius, radius)
    }

    fn scaled(self, factor: f32) -> Self {
        Self::only(
            self.top_left * factor,
            self.top_right * factor,
            self.bottom_right * factor,
            self.bottom_left * factor,
        )
    }
}

/// Padding konten per sisi, dalam dp (sebelum density).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Padding {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
}

impl Padding {
    pub const ZERO: Self = Self {
        left: 0.0,
        top: 0.0,
        right: 0.0,
        bottom: 0.0,
    };

    /// Padding sama di keempat sisi.
    pub const fn all(value: f32) -> Self {
        Self {
            left: value,
            top: value,
            right: value,
            bottom: value,
        }
    }

    /// Padding horizontal dan vertikal terpisah.
    pub const fn symmetric(horizontal: f32, vertical: f32) -> Self {
        Self {
            left: horizontal,
            top: vertical,
            right: horizontal,
            bottom: vertical,
        }
    }

    /// Padding per sisi: kiri, atas, kanan, bawah.
    pub const fn only(left: f32, top: f32, right: f32, bottom: f32) -> Self {
        Self {
            left,
            top,
            right,
            bottom,
        }
    }

    fn scaled(self, factor: f32) -> Self {
        Self::only(
            self.left * factor,
            self.top * factor,
            self.right * factor,
            self.bottom * factor,
        )
    }
}

/// Faktor scale yang aman digambar: NaN/tak hingga menjadi
/// identitas (1.0), negatif menjadi 0, dan nilai raksasa dijepit
/// agar transformasi renderer tidak meluber ke tak hingga.
fn sanitize_scale_factor(factor: f32) -> f32 {
    if factor.is_finite() {
        factor.clamp(0.0, 1_000_000.0)
    } else {
        1.0
    }
}

/// Alpha yang aman: NaN/tak hingga berarti buram penuh, bukan
/// transparan total.
fn sanitize_alpha(alpha: f32) -> f32 {
    if alpha.is_finite() {
        alpha.clamp(0.0, 1.0)
    } else {
        1.0
    }
}

/// Geometri dp yang aman: NaN/tak hingga/negatif menjadi 0.
fn sanitize_geometry(value: f32) -> f32 {
    if value.is_finite() {
        value.max(0.0)
    } else {
        0.0
    }
}

/// Titik pivot scale visual, fraksi 0.0..=1.0 dari ukuran layout,
/// seperti `TransformOrigin` di Compose.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TransformOrigin {
    pub x: f32,
    pub y: f32,
}

impl TransformOrigin {
    pub const CENTER: Self = Self { x: 0.5, y: 0.5 };
    pub const TOP_START: Self = Self { x: 0.0, y: 0.0 };
    pub const TOP_CENTER: Self = Self { x: 0.5, y: 0.0 };
    pub const TOP_END: Self = Self { x: 1.0, y: 0.0 };
    pub const CENTER_START: Self = Self { x: 0.0, y: 0.5 };
    pub const CENTER_END: Self = Self { x: 1.0, y: 0.5 };
    pub const BOTTOM_START: Self = Self { x: 0.0, y: 1.0 };
    pub const BOTTOM_CENTER: Self = Self { x: 0.5, y: 1.0 };
    pub const BOTTOM_END: Self = Self { x: 1.0, y: 1.0 };

    /// Pivot bebas; nilai dijepit ke 0.0..=1.0.
    pub fn new(x: f32, y: f32) -> Self {
        let sanitize = |value: f32| {
            if value.is_finite() {
                value.clamp(0.0, 1.0)
            } else {
                0.5
            }
        };
        Self {
            x: sanitize(x),
            y: sanitize(y),
        }
    }
}

impl Default for TransformOrigin {
    fn default() -> Self {
        Self::CENTER
    }
}

/// Scale visual seperti `Modifier.scale`/`graphicsLayer` di Compose:
/// gambar akhir diskalakan dari pivot, layout tidak berubah.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Scale {
    pub scale_x: f32,
    pub scale_y: f32,
    pub origin: TransformOrigin,
}

impl Scale {
    pub const IDENTITY: Self = Self {
        scale_x: 1.0,
        scale_y: 1.0,
        origin: TransformOrigin::CENTER,
    };

    /// Scale seragam kedua sumbu dari tengah.
    pub fn uniform(scale: f32) -> Self {
        Self::xy(scale, scale)
    }

    /// Scale X dan Y terpisah dari tengah.
    pub fn xy(scale_x: f32, scale_y: f32) -> Self {
        Self {
            scale_x: sanitize_scale_factor(scale_x),
            scale_y: sanitize_scale_factor(scale_y),
            origin: TransformOrigin::CENTER,
        }
    }

    /// Scale seragam dari pivot tertentu.
    pub fn with_origin(scale: f32, origin: TransformOrigin) -> Self {
        Self {
            origin,
            ..Self::uniform(scale)
        }
    }

    /// Scale X/Y terpisah dari pivot tertentu.
    pub fn xy_with_origin(scale_x: f32, scale_y: f32, origin: TransformOrigin) -> Self {
        Self {
            origin,
            ..Self::xy(scale_x, scale_y)
        }
    }

    pub fn is_identity(self) -> bool {
        self.scale_x == 1.0 && self.scale_y == 1.0
    }

    /// Lebar visual dari lebar layout.
    pub fn visual_width(self, layout_width: f32) -> f32 {
        layout_width * sanitize_scale_factor(self.scale_x)
    }

    /// Tinggi visual dari tinggi layout.
    pub fn visual_height(self, layout_height: f32) -> f32 {
        layout_height * sanitize_scale_factor(self.scale_y)
    }

    /// Geser gambar visual agar pivot tetap di tempatnya:
    /// `origin * (layout - visual)` per sumbu.
    pub fn transform_offset(self, layout_width: f32, layout_height: f32) -> (f32, f32) {
        (
            TransformOrigin::new(self.origin.x, self.origin.y).x
                * (layout_width - self.visual_width(layout_width)),
            TransformOrigin::new(self.origin.x, self.origin.y).y
                * (layout_height - self.visual_height(layout_height)),
        )
    }

    /// Faktor seragam yang benar-benar dipakai menggambar.
    ///
    /// Renderer iced hanya menyediakan transformasi scale seragam,
    /// jadi scale X/Y yang berbeda dirender dengan rata-rata
    /// geometrisnya (luas gambar tetap sama); nilai per-sumbu yang
    /// persis tetap tersedia lewat [`Scale::visual_width`] dan
    /// [`Scale::visual_height`] untuk perhitungan sendiri.
    pub fn render_factor(self) -> f32 {
        let scale_x = sanitize_scale_factor(self.scale_x);
        let scale_y = sanitize_scale_factor(self.scale_y);
        if scale_x == scale_y {
            scale_x
        } else {
            (scale_x * scale_y).sqrt()
        }
    }

    /// Transformasi renderer untuk menggambar isi `bounds` ter-scale
    /// dari titik pivot, tanpa mengubah ukuran layout-nya.
    pub fn transformation(self, bounds: Rectangle) -> Transformation {
        let pivot = self.pivot(bounds);
        Transformation::translate(pivot.x, pivot.y)
            * Transformation::scale(self.render_factor())
            * Transformation::translate(-pivot.x, -pivot.y)
    }

    /// Titik pivot absolut di dalam `bounds`.
    pub fn pivot(self, bounds: Rectangle) -> Point {
        let origin = TransformOrigin::new(self.origin.x, self.origin.y);
        Point::new(
            bounds.x + origin.x * bounds.width,
            bounds.y + origin.y * bounds.height,
        )
    }
}

impl Default for Scale {
    fn default() -> Self {
        Self::IDENTITY
    }
}

/// Override warna satu keadaan; `None` berarti ikut tema/keadaan dasar.
/// `border: Some(None)` berarti border dihilangkan secara eksplisit.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ComponentColors {
    pub background: Option<Color>,
    pub foreground: Option<Color>,
    pub border: Option<Option<Color>>,
}

impl ComponentColors {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn background(mut self, color: Color) -> Self {
        self.background = Some(color);
        self
    }

    pub fn foreground(mut self, color: Color) -> Self {
        self.foreground = Some(color);
        self
    }

    pub fn border(mut self, color: Color) -> Self {
        self.border = Some(Some(color));
        self
    }

    pub fn no_border(mut self) -> Self {
        self.border = Some(None);
        self
    }

    fn apply_to(self, style: &mut ResolvedStyle) {
        if let Some(background) = self.background {
            style.background = background;
        }
        if let Some(foreground) = self.foreground {
            style.foreground = foreground;
        }
        if let Some(border) = self.border {
            style.border = border;
        }
    }
}

/// Override warna per keadaan, seperti `ButtonColors` di Material 3:
/// keadaan khusus menimpa `enabled`, yang tidak diisi ikut tema.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct StateColors {
    pub enabled: ComponentColors,
    pub disabled: ComponentColors,
    pub hover: ComponentColors,
    pub pressed: ComponentColors,
    pub selected: ComponentColors,
    pub focused: ComponentColors,
}

impl StateColors {
    pub fn new() -> Self {
        Self::default()
    }

    fn for_state(self, state: ComponentState) -> ComponentColors {
        match state {
            ComponentState::Enabled => self.enabled,
            ComponentState::Disabled => self.disabled,
            ComponentState::Hover => self.hover,
            ComponentState::Pressed => self.pressed,
            ComponentState::Selected => self.selected,
            ComponentState::Focused => self.focused,
        }
    }

    fn resolve_state(&self, state: ComponentState) -> ComponentColors {
        let specific = self.for_state(state);
        ComponentColors {
            background: specific.background.or(self.enabled.background),
            foreground: specific.foreground.or(self.enabled.foreground),
            border: specific.border.or(self.enabled.border),
        }
    }

    fn has_interactive_overrides(&self) -> bool {
        let any = |colors: ComponentColors| {
            colors.background.is_some() || colors.foreground.is_some() || colors.border.is_some()
        };
        any(self.hover)
            || any(self.pressed)
            || any(self.focused)
            || any(self.selected)
            || any(self.disabled)
    }
}

/// Override gaya per-instance. Semua field opsional; yang kosong
/// berarti perilaku bawaan komponen + tema persis seperti semula.
/// Nilai geometri dalam dp/sp, dikonversi density saat resolusi.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct StyleOverride {
    pub colors: StateColors,
    pub shape: Option<CornerRadius>,
    pub padding: Option<Padding>,
    pub width: Option<f32>,
    pub height: Option<f32>,
    pub font_size: Option<f32>,
    pub elevation: Option<f32>,
    pub alpha: Option<f32>,
    pub scale: Scale,
    pub density: Option<Density>,
}

impl StyleOverride {
    pub fn new() -> Self {
        Self::default()
    }

    /// Apakah override ini kosong (perilaku bawaan persis).
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    pub fn colors(mut self, colors: StateColors) -> Self {
        self.colors = colors;
        self
    }

    /// Warna latar keadaan enabled.
    pub fn background(mut self, color: Color) -> Self {
        self.colors.enabled.background = Some(color);
        self
    }

    /// Warna teks/ikon keadaan enabled.
    pub fn foreground(mut self, color: Color) -> Self {
        self.colors.enabled.foreground = Some(color);
        self
    }

    /// Warna border keadaan enabled.
    pub fn border(mut self, color: Color) -> Self {
        self.colors.enabled.border = Some(Some(color));
        self
    }

    /// Hilangkan border secara eksplisit.
    pub fn no_border(mut self) -> Self {
        self.colors.enabled.border = Some(None);
        self
    }

    pub fn disabled_background(mut self, color: Color) -> Self {
        self.colors.disabled.background = Some(color);
        self
    }

    pub fn disabled_foreground(mut self, color: Color) -> Self {
        self.colors.disabled.foreground = Some(color);
        self
    }

    pub fn hover_background(mut self, color: Color) -> Self {
        self.colors.hover.background = Some(color);
        self
    }

    pub fn hover_foreground(mut self, color: Color) -> Self {
        self.colors.hover.foreground = Some(color);
        self
    }

    pub fn pressed_background(mut self, color: Color) -> Self {
        self.colors.pressed.background = Some(color);
        self
    }

    pub fn pressed_foreground(mut self, color: Color) -> Self {
        self.colors.pressed.foreground = Some(color);
        self
    }

    pub fn selected_background(mut self, color: Color) -> Self {
        self.colors.selected.background = Some(color);
        self
    }

    pub fn selected_foreground(mut self, color: Color) -> Self {
        self.colors.selected.foreground = Some(color);
        self
    }

    /// Radius sudut sama di keempat sudut (dp).
    pub fn shape(mut self, radius: f32) -> Self {
        self.shape = Some(CornerRadius::all(radius));
        self
    }

    /// Radius per sudut (dp).
    pub fn corners(mut self, corners: CornerRadius) -> Self {
        self.shape = Some(corners);
        self
    }

    /// Padding konten sama di keempat sisi (dp).
    pub fn padding(mut self, value: f32) -> Self {
        self.padding = Some(Padding::all(value));
        self
    }

    /// Padding konten per sisi (dp).
    pub fn content_padding(mut self, padding: Padding) -> Self {
        self.padding = Some(padding);
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }

    /// Lebar dan tinggi sekaligus (dp).
    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.width = Some(width);
        self.height = Some(height);
        self
    }

    pub fn font_size(mut self, font_size: f32) -> Self {
        self.font_size = Some(font_size);
        self
    }

    /// Elevasi/bayangan (dp); 0 berarti tanpa bayangan.
    pub fn elevation(mut self, elevation: f32) -> Self {
        self.elevation = Some(elevation);
        self
    }

    /// Opasitas keseluruhan 0.0..=1.0.
    pub fn alpha(mut self, alpha: f32) -> Self {
        self.alpha = Some(sanitize_alpha(alpha));
        self
    }

    /// Scale visual seragam dari tengah (layout tidak berubah).
    pub fn scale(mut self, scale: f32) -> Self {
        self.scale = Scale::uniform(scale);
        self
    }

    /// Scale visual X/Y terpisah dari tengah.
    pub fn scale_xy(mut self, scale_x: f32, scale_y: f32) -> Self {
        self.scale = Scale::xy(scale_x, scale_y);
        self
    }

    /// Scale visual seragam dari pivot tertentu.
    pub fn scale_with_origin(mut self, scale: f32, origin: TransformOrigin) -> Self {
        self.scale = Scale::with_origin(scale, origin);
        self
    }

    /// Scale visual lengkap.
    pub fn scale_transform(mut self, scale: Scale) -> Self {
        self.scale = scale;
        self
    }

    /// Override density layout per-komponen (mengubah ukuran layout).
    pub fn density(mut self, density: Density) -> Self {
        self.density = Some(density);
        self
    }

    /// Override faktor density saja; font scale ikut tema.
    pub fn density_factor(mut self, factor: f32) -> Self {
        let base = self.density.unwrap_or_default();
        self.density = Some(base.with_density(factor));
        self
    }

    /// Override font scale saja; density ikut tema saat resolusi
    /// bila belum diatur per-komponen.
    pub fn font_scale(mut self, font_scale: f32) -> Self {
        let base = self.density.unwrap_or_default();
        self.density = Some(base.with_font_scale(font_scale));
        self
    }

    /// Gabungkan override ini di atas gaya dasar komponen untuk satu
    /// keadaan, dengan density tema sebagai cadangan. Nilai geometri
    /// hasil akhir dalam piksel logis (sudah dikali density).
    pub fn apply(
        &self,
        base: ResolvedStyle,
        state: ComponentState,
        theme_density: Density,
    ) -> ResolvedStyle {
        // Density field publik bisa rusak; normalkan lewat
        // konstruktornya (NaN/tak hingga menjadi 1.0, jepit
        // 0.25..=4.0).
        let raw_density = self.density.unwrap_or(theme_density);
        let density = Density::new(raw_density.density, raw_density.font_scale);
        let mut style = base;
        self.colors.enabled.apply_to(&mut style);
        if state != ComponentState::Enabled {
            self.colors.for_state(state).apply_to(&mut style);
        }
        if let Some(shape) = self.shape {
            style.shape = shape;
        }
        if let Some(padding) = self.padding {
            style.padding = padding;
        }
        if let Some(width) = self.width {
            style.width = Some(width);
        }
        if let Some(height) = self.height {
            style.height = Some(height);
        }
        if let Some(font_size) = self
            .font_size
            .filter(|size| size.is_finite() && *size > 0.0)
        {
            style.font_size = font_size;
        }
        if let Some(elevation) = self.elevation {
            style.elevation = sanitize_geometry(elevation);
        }
        if let Some(alpha) = self.alpha {
            style.alpha = sanitize_alpha(alpha);
        }
        style.scale = Scale {
            scale_x: sanitize_scale_factor(self.scale.scale_x),
            scale_y: sanitize_scale_factor(self.scale.scale_y),
            origin: TransformOrigin::new(self.scale.origin.x, self.scale.origin.y),
        };
        style.density = density;
        style.shape = CornerRadius::only(
            sanitize_geometry(style.shape.top_left),
            sanitize_geometry(style.shape.top_right),
            sanitize_geometry(style.shape.bottom_right),
            sanitize_geometry(style.shape.bottom_left),
        )
        .scaled(density.density);
        style.padding = Padding::only(
            sanitize_geometry(style.padding.left),
            sanitize_geometry(style.padding.top),
            sanitize_geometry(style.padding.right),
            sanitize_geometry(style.padding.bottom),
        )
        .scaled(density.density);
        style.width = style
            .width
            .filter(|value| value.is_finite())
            .map(|value| density.dp(value.max(0.0)));
        style.height = style
            .height
            .filter(|value| value.is_finite())
            .map(|value| density.dp(value.max(0.0)));
        style.font_size = density.sp(style.font_size);
        style.elevation = density.dp(style.elevation);
        style
    }
}

/// Gaya akhir hasil resolusi tema + komponen + override.
/// Geometri dalam piksel logis; `scale` adalah scale visual terpisah.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResolvedStyle {
    pub background: Color,
    pub foreground: Color,
    pub border: Option<Color>,
    pub shape: CornerRadius,
    pub padding: Padding,
    pub width: Option<f32>,
    pub height: Option<f32>,
    pub font_size: f32,
    pub elevation: f32,
    pub alpha: f32,
    pub scale: Scale,
    pub density: Density,
}

impl ResolvedStyle {
    /// Gaya dasar dari dua warna; geometri bawaan netral.
    pub fn new(background: Color, foreground: Color) -> Self {
        Self {
            background,
            foreground,
            border: None,
            shape: CornerRadius::ZERO,
            padding: Padding::ZERO,
            width: None,
            height: None,
            font_size: 13.0,
            elevation: 0.0,
            alpha: 1.0,
            scale: Scale::IDENTITY,
            density: Density::DEFAULT,
        }
    }

    /// Permukaan panel tema (latar `current_line`, teks `foreground`).
    pub fn surface(theme: &Theme) -> Self {
        Self::new(theme.current_line, theme.foreground)
    }

    /// Latar aplikasi tema.
    pub fn background(theme: &Theme) -> Self {
        Self::new(theme.background, theme.foreground)
    }

    /// Wadah tonal primer tema.
    pub fn container(theme: &Theme) -> Self {
        Self::new(theme.primary_container, theme.on_primary_container)
    }

    /// Aksen primer tema.
    pub fn primary(theme: &Theme) -> Self {
        Self::new(theme.primary, theme.on_primary)
    }

    pub fn with_shape(mut self, shape: CornerRadius) -> Self {
        self.shape = shape;
        self
    }

    pub fn with_padding(mut self, padding: Padding) -> Self {
        self.padding = padding;
        self
    }

    pub fn with_height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }

    pub fn with_width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    pub fn with_font_size(mut self, font_size: f32) -> Self {
        self.font_size = font_size;
        self
    }

    pub fn with_elevation(mut self, elevation: f32) -> Self {
        self.elevation = elevation;
        self
    }

    pub fn with_border(mut self, border: Option<Color>) -> Self {
        self.border = border;
        self
    }

    /// Apakah elevasi menghasilkan bayangan.
    pub fn has_shadow(&self) -> bool {
        self.elevation > 0.0
    }

    /// Warna latar setelah alpha keseluruhan diterapkan.
    pub fn background_with_alpha(&self) -> Color {
        apply_alpha(self.background, self.alpha)
    }

    /// Warna teks/ikon setelah alpha keseluruhan diterapkan.
    pub fn foreground_with_alpha(&self) -> Color {
        apply_alpha(self.foreground, self.alpha)
    }

    /// Lebar visual (setelah scale visual) dari lebar layout.
    pub fn visual_width(&self, layout_width: f32) -> f32 {
        self.scale.visual_width(layout_width)
    }

    /// Tinggi visual (setelah scale visual) dari tinggi layout.
    pub fn visual_height(&self, layout_height: f32) -> f32 {
        self.scale.visual_height(layout_height)
    }

    /// Ukuran visual dari ukuran layout.
    pub fn visual_size(&self, layout_width: f32, layout_height: f32) -> (f32, f32) {
        (
            self.visual_width(layout_width),
            self.visual_height(layout_height),
        )
    }

    /// Geser gambar visual agar pivot scale tetap di tempatnya.
    pub fn transform_offset(&self, layout_width: f32, layout_height: f32) -> (f32, f32) {
        self.scale.transform_offset(layout_width, layout_height)
    }
}

fn apply_alpha(color: Color, alpha: f32) -> Color {
    let scaled = (f32::from(color.a) * sanitize_alpha(alpha)).round() as u8;
    color.with_alpha(scaled)
}

/// Faktor font yang aman dipakai menggambar: bukan NaN/tak hingga,
/// dan dijepit agar teks tidak runtuh atau meledak.
fn sanitize_font_factor(factor: f32) -> f32 {
    if factor.is_finite() {
        factor.clamp(0.1, 8.0)
    } else {
        1.0
    }
}

/// Konteks gaya aktif saat komponen menggambar dirinya.
///
/// [`Styled::view`] memasang konteks ini sebelum memanggil
/// `view(&self, theme)` komponen, dan helper teks katalog
/// (`themed_text`, `bold_text`, dan sejenisnya) membacanya lewat
/// [`current_render_context`] sehingga override warna teks, ukuran
/// font, dan alpha benar-benar menembus teks eksplisit di dalam
/// komponen. Komponen kustom di luar katalog bisa ikut membaca
/// konteks yang sama, atau memasangnya sendiri lewat
/// [`with_render_context`] / [`ComponentView::view_with_style`].
///
/// Ukuran font diwakili faktor terhadap ukuran dasar komponen:
/// override `font_size` menetapkan ukuran dasar baru, teks turunan
/// diskalakan proporsional. Density/font-scale override ikut
/// diperhitungkan sebagai rasio terhadap density tema, jadi tanpa
/// override density perilaku lama persis dipertahankan.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RenderStyleContext {
    foregrounds: StateColors,
    font_size: Option<f32>,
    font_scale_factor: f32,
    alpha: f32,
    scale: Scale,
}

impl Default for RenderStyleContext {
    fn default() -> Self {
        Self {
            foregrounds: StateColors::default(),
            font_size: None,
            font_scale_factor: 1.0,
            alpha: 1.0,
            scale: Scale::IDENTITY,
        }
    }
}

impl RenderStyleContext {
    /// Konteks kosong: tidak mengubah teks apa pun.
    pub fn new() -> Self {
        Self::default()
    }

    /// Turunkan konteks dari override per-instance. `base_font_size`
    /// adalah ukuran font dasar komponen (dari
    /// [`ComponentStyle::base_style`]); tanpa itu faktor font
    /// dihitung terhadap 13sp, ukuran teks katalog yang umum.
    pub fn from_override(
        style: &StyleOverride,
        theme: &Theme,
        base_font_size: Option<f32>,
    ) -> Self {
        let density_ratio = style.density.map_or(1.0, |density| {
            (density.density * density.font_scale)
                / (theme.density.density * theme.density.font_scale)
        });
        let font_ratio = style.font_size.map_or(1.0, |font_size| {
            let base = base_font_size.filter(|base| *base > 0.0).unwrap_or(13.0);
            font_size / base
        });
        Self {
            foregrounds: style.colors,
            font_size: style.font_size,
            font_scale_factor: sanitize_font_factor(font_ratio * density_ratio),
            alpha: sanitize_alpha(style.alpha.unwrap_or(1.0)),
            scale: style.scale,
        }
    }

    /// Warna teks keadaan enabled (setelah alpha), bila dioverride.
    pub fn foreground(&self) -> Option<Color> {
        self.foreground_for(ComponentState::Enabled)
    }

    /// Warna teks satu keadaan: override keadaan itu, jatuh ke
    /// override enabled, persis seperti resolusi [`StyleOverride`].
    pub fn foreground_for(&self, state: ComponentState) -> Option<Color> {
        self.foregrounds
            .for_state(state)
            .foreground
            .or(self.foregrounds.enabled.foreground)
            .map(|color| apply_alpha(color, self.alpha))
    }

    /// Warna latar satu keadaan (setelah alpha), jatuh ke enabled.
    pub fn background_for(&self, state: ComponentState) -> Option<Color> {
        self.foregrounds
            .for_state(state)
            .background
            .or(self.foregrounds.enabled.background)
            .map(|color| apply_alpha(color, self.alpha))
    }

    /// Override border satu keadaan (`Some(None)` berarti tanpa border).
    pub fn border_for(&self, state: ComponentState) -> Option<Option<Color>> {
        self.foregrounds
            .for_state(state)
            .border
            .or(self.foregrounds.enabled.border)
            .map(|border| border.map(|color| apply_alpha(color, self.alpha)))
    }

    /// Ukuran font dasar tujuan override, bila diisi.
    pub fn font_size(&self) -> Option<f32> {
        self.font_size
    }

    /// Faktor pengali semua ukuran font di dalam komponen.
    pub fn font_scale_factor(&self) -> f32 {
        self.font_scale_factor
    }

    /// Alpha keseluruhan konteks ini.
    pub fn alpha(&self) -> f32 {
        self.alpha
    }

    /// Scale visual konteks ini.
    pub fn scale(&self) -> Scale {
        self.scale
    }

    /// Apakah konteks ini tidak mengubah apa pun.
    pub fn is_identity(&self) -> bool {
        *self == Self::default()
    }

    /// Terapkan konteks ke warna teks bawaan komponen: override
    /// warna menang, selain itu warna bawaan diredupkan alpha.
    pub fn apply_to_color(&self, color: Color) -> Color {
        self.apply_to_color_for(color, ComponentState::Enabled)
    }

    /// Seperti [`RenderStyleContext::apply_to_color`] untuk satu
    /// keadaan interaksi tertentu.
    pub fn apply_to_color_for(&self, color: Color, state: ComponentState) -> Color {
        self.foreground_for(state)
            .unwrap_or_else(|| apply_alpha(color, self.alpha))
    }

    /// Terapkan konteks ke ukuran font bawaan komponen.
    pub fn apply_to_font_size(&self, size: f32) -> f32 {
        size * self.font_scale_factor
    }

    /// Terapkan konteks ke pasangan ukuran + warna teks sekaligus.
    pub fn apply_to_text(&self, size: f32, color: Color) -> (f32, Color) {
        (self.apply_to_font_size(size), self.apply_to_color(color))
    }

    /// Gabungkan konteks luar (`self`) dengan konteks dalam:
    /// warna/ukuran dalam menang, faktor font dan alpha berkalian,
    /// scale berkalian per sumbu. Dipakai `Styled` bersarang.
    pub fn merged(self, inner: Self) -> Self {
        let foregrounds = StateColors {
            enabled: merge_colors(self.foregrounds.enabled, inner.foregrounds.enabled),
            disabled: merge_colors(self.foregrounds.disabled, inner.foregrounds.disabled),
            hover: merge_colors(self.foregrounds.hover, inner.foregrounds.hover),
            pressed: merge_colors(self.foregrounds.pressed, inner.foregrounds.pressed),
            selected: merge_colors(self.foregrounds.selected, inner.foregrounds.selected),
            focused: merge_colors(self.foregrounds.focused, inner.foregrounds.focused),
        };
        Self {
            foregrounds,
            font_size: inner.font_size.or(self.font_size),
            font_scale_factor: sanitize_font_factor(
                self.font_scale_factor * inner.font_scale_factor,
            ),
            alpha: sanitize_alpha(self.alpha * inner.alpha),
            scale: Scale {
                scale_x: sanitize_scale_factor(
                    sanitize_scale_factor(self.scale.scale_x)
                        * sanitize_scale_factor(inner.scale.scale_x),
                ),
                scale_y: sanitize_scale_factor(
                    sanitize_scale_factor(self.scale.scale_y)
                        * sanitize_scale_factor(inner.scale.scale_y),
                ),
                origin: if inner.scale.is_identity() {
                    self.scale.origin
                } else {
                    inner.scale.origin
                },
            },
        }
    }
}

fn merge_colors(outer: ComponentColors, inner: ComponentColors) -> ComponentColors {
    ComponentColors {
        background: inner.background.or(outer.background),
        foreground: inner.foreground.or(outer.foreground),
        border: inner.border.or(outer.border),
    }
}

// Sudah memakai `const { RefCell::new(Vec::new()) }`; atribut berada di dalam
// `thread_local!` agar Clippy rustc 1.100.1 tidak memicu false positive.
thread_local! {
    /// Tumpukan konteks render thread ini. Hanya dibaca/ditulis
    /// sebentar saat view dibangun (sinkron, satu thread), tidak
    /// pernah ditahan melewati pemanggilan komponen, jadi tidak ada
    /// keadaan yang bocor antar frame atau antar komponen sejajar.
    #[allow(clippy::missing_const_for_thread_local)]
    static RENDER_CONTEXTS: RefCell<Vec<RenderStyleContext>> =
        const { RefCell::new(Vec::new()) };
}

/// Konteks render yang sedang aktif di thread ini, bila ada.
pub fn current_render_context() -> Option<RenderStyleContext> {
    RENDER_CONTEXTS.with(|contexts| contexts.borrow().last().copied())
}

/// Jalankan `build` dengan `context` terpasang, digabung di atas
/// konteks luar yang sedang aktif. Konteks dilepas lagi sesudahnya,
/// termasuk bila `build` panik.
pub fn with_render_context<T>(context: RenderStyleContext, build: impl FnOnce() -> T) -> T {
    struct Guard;
    impl Drop for Guard {
        fn drop(&mut self) {
            RENDER_CONTEXTS.with(|contexts| {
                contexts.borrow_mut().pop();
            });
        }
    }
    RENDER_CONTEXTS.with(|contexts| {
        let mut contexts = contexts.borrow_mut();
        let merged = contexts
            .last()
            .map_or(context, |outer| outer.merged(context));
        contexts.push(merged);
    });
    let _guard = Guard;
    build()
}

/// Komponen yang punya gaya dasar dari tema untuk dioverride.
/// Diimplementasikan seluruh katalog 76 komponen.
pub trait ComponentStyle {
    /// Gaya bawaan komponen ini pada tema + keadaan tertentu,
    /// geometri dalam dp/sp sebelum density.
    fn base_style(&self, theme: &Theme, state: ComponentState) -> ResolvedStyle;

    /// Gaya akhir: dasar komponen digabung override per-instance.
    fn resolved_style(
        &self,
        theme: &Theme,
        state: ComponentState,
        style_override: &StyleOverride,
    ) -> ResolvedStyle {
        style_override.apply(self.base_style(theme, state), state, theme.density)
    }
}

/// Komponen + override gaya per-instance, seperti parameter
/// `colors`/`shape`/`modifier` pada komponen Material 3 Compose.
/// Mengakses field/metode komponen tetap bisa lewat `Deref`.
#[derive(Debug, Clone, PartialEq)]
pub struct Styled<T> {
    pub component: T,
    pub style: StyleOverride,
}

impl<T> Styled<T> {
    pub fn new(component: T) -> Self {
        Self {
            component,
            style: StyleOverride::default(),
        }
    }

    pub fn with_style(component: T, style: StyleOverride) -> Self {
        Self { component, style }
    }

    /// Lepaskan bungkus, kembalikan komponen aslinya.
    pub fn into_inner(self) -> T {
        self.component
    }

    fn map_style(mut self, edit: impl FnOnce(StyleOverride) -> StyleOverride) -> Self {
        self.style = edit(self.style);
        self
    }

    pub fn colors(self, colors: StateColors) -> Self {
        self.map_style(|style| style.colors(colors))
    }

    pub fn background(self, color: Color) -> Self {
        self.map_style(|style| style.background(color))
    }

    pub fn foreground(self, color: Color) -> Self {
        self.map_style(|style| style.foreground(color))
    }

    pub fn border(self, color: Color) -> Self {
        self.map_style(|style| style.border(color))
    }

    pub fn no_border(self) -> Self {
        self.map_style(StyleOverride::no_border)
    }

    pub fn disabled_background(self, color: Color) -> Self {
        self.map_style(|style| style.disabled_background(color))
    }

    pub fn disabled_foreground(self, color: Color) -> Self {
        self.map_style(|style| style.disabled_foreground(color))
    }

    pub fn hover_background(self, color: Color) -> Self {
        self.map_style(|style| style.hover_background(color))
    }

    pub fn hover_foreground(self, color: Color) -> Self {
        self.map_style(|style| style.hover_foreground(color))
    }

    pub fn pressed_background(self, color: Color) -> Self {
        self.map_style(|style| style.pressed_background(color))
    }

    pub fn pressed_foreground(self, color: Color) -> Self {
        self.map_style(|style| style.pressed_foreground(color))
    }

    pub fn selected_background(self, color: Color) -> Self {
        self.map_style(|style| style.selected_background(color))
    }

    pub fn selected_foreground(self, color: Color) -> Self {
        self.map_style(|style| style.selected_foreground(color))
    }

    pub fn shape(self, radius: f32) -> Self {
        self.map_style(|style| style.shape(radius))
    }

    pub fn corners(self, corners: CornerRadius) -> Self {
        self.map_style(|style| style.corners(corners))
    }

    pub fn padding(self, value: f32) -> Self {
        self.map_style(|style| style.padding(value))
    }

    pub fn content_padding(self, padding: Padding) -> Self {
        self.map_style(|style| style.content_padding(padding))
    }

    pub fn width(self, width: f32) -> Self {
        self.map_style(|style| style.width(width))
    }

    pub fn height(self, height: f32) -> Self {
        self.map_style(|style| style.height(height))
    }

    pub fn size(self, width: f32, height: f32) -> Self {
        self.map_style(|style| style.size(width, height))
    }

    pub fn font_size(self, font_size: f32) -> Self {
        self.map_style(|style| style.font_size(font_size))
    }

    pub fn elevation(self, elevation: f32) -> Self {
        self.map_style(|style| style.elevation(elevation))
    }

    pub fn alpha(self, alpha: f32) -> Self {
        self.map_style(|style| style.alpha(alpha))
    }

    /// Scale visual seragam dari tengah; layout tidak berubah.
    pub fn scale(self, scale: f32) -> Self {
        self.map_style(|style| style.scale(scale))
    }

    /// Scale visual X/Y terpisah dari tengah.
    pub fn scale_xy(self, scale_x: f32, scale_y: f32) -> Self {
        self.map_style(|style| style.scale_xy(scale_x, scale_y))
    }

    /// Scale visual seragam dari pivot tertentu.
    pub fn scale_with_origin(self, scale: f32, origin: TransformOrigin) -> Self {
        self.map_style(|style| style.scale_with_origin(scale, origin))
    }

    pub fn scale_transform(self, scale: Scale) -> Self {
        self.map_style(|style| style.scale_transform(scale))
    }

    /// Density layout per-komponen; mengubah ukuran layout.
    pub fn density(self, density: Density) -> Self {
        self.map_style(|style| style.density(density))
    }

    pub fn density_factor(self, factor: f32) -> Self {
        self.map_style(|style| style.density_factor(factor))
    }

    pub fn font_scale(self, font_scale: f32) -> Self {
        self.map_style(|style| style.font_scale(font_scale))
    }
}

impl<T: ComponentStyle> Styled<T> {
    /// Resolusi gaya akhir untuk tema + keadaan tertentu.
    pub fn resolve(&self, theme: &Theme, state: ComponentState) -> ResolvedStyle {
        self.component.resolved_style(theme, state, &self.style)
    }
}

/// Komponen katalog yang bisa menggambar dirinya sebagai element iced.
///
/// Diimplementasikan seluruh komponen katalog yang punya metode
/// `view(&self, theme)`, sehingga [`Styled::view`] bisa merender
/// komponen apa pun beserta override-nya tanpa aplikasi menulis
/// ulang pembungkus gaya sendiri.
pub trait ComponentView {
    /// Gambar komponen dengan tema yang diberikan.
    fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent>;

    /// Ukuran font dasar komponen, acuan faktor override
    /// `font_size`. Komponen katalog mengisinya dari
    /// [`ComponentStyle::base_style`]; implementasi luar boleh
    /// membiarkannya `None` (acuan 13sp dipakai).
    fn base_font_size(&self, _theme: &Theme) -> Option<f32> {
        None
    }

    /// Keadaan awal komponen untuk pemilihan warna wadah
    /// (mis. disabled/selected) pada [`Styled::view`].
    fn view_state(&self) -> ComponentState {
        ComponentState::Enabled
    }

    /// Gambar komponen dengan konteks gaya terpasang, sehingga
    /// helper teks di dalamnya membaca override warna/ukuran/alpha.
    /// API lama [`ComponentView::view`] tetap jalan tanpa konteks.
    fn view_with_style(
        &self,
        theme: &Theme,
        context: RenderStyleContext,
    ) -> Element<'_, ComponentEvent> {
        with_render_context(context, || self.view(theme))
    }
}

macro_rules! impl_component_view {
    ($($type:ty),* $(,)?) => {
        $(
            impl ComponentView for $type {
                fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
                    // Metode inherent komponen; trait ini hanya
                    // menyeragamkan tanda tangannya.
                    <$type>::view(self, theme)
                }

                fn base_font_size(&self, theme: &Theme) -> Option<f32> {
                    Some(self.base_style(theme, ComponentState::Enabled).font_size)
                }
            }
        )*
    };
}

impl_component_view!(
    Label,
    Icon,
    Divider,
    Avatar,
    Chip,
    Button,
    IconButton,
    Toggle,
    Checkbox,
    Tooltip,
    Tab,
    TabBar,
    List,
    TreeNode,
    Scrollbar,
    Menu,
    Popover,
    Modal,
    Notification,
    Banner,
    Callout,
    DataTable,
    TextField,
    Badge,
    Fab,
    ExtendedFab,
    Card,
    NavigationBar,
    NavigationRail,
    NavigationDrawer,
    TopAppBar,
    BottomAppBar,
    SearchBar,
    SearchView,
    Dialog,
    BottomSheet,
    Snackbar,
    SnackbarHost,
    DatePicker,
    TimePicker,
    Carousel,
    ProgressIndicator,
    ProgressBar,
    Spinner,
    Slider,
    RadioGroup,
    SegmentedControl,
    Breadcrumb,
    Pagination,
    Accordion,
    Splitter,
    Image,
    Thumbnail,
    MarkdownPreview,
    ParticipantAvatar,
    Facepile,
    ToolCallCard,
    AgentMessage,
    AgentThread,
    PromptInput,
    AgentPanel,
    KeybindingDisplay,
    DiagnosticIndicator,
    GitStatusIndicator,
    GitStatusSummary,
    Gutter,
    Minimap,
    DiagnosticSummary,
    InlineDiagnostics,
    CompletionPopup,
    HoverPopup,
    FindReplaceBar,
    StickyScroll,
    EditorStatusBar,
    GitLogGraph,
    Select,
    NumberInput,
    ColorPicker,
    RangeSlider,
    SplitButton,
    ButtonGroup,
    FabMenu,
    SideSheet,
);

impl ComponentView for EditorChrome {
    /// Chrome tanpa area editor host (tab, breadcrumb, bilah cari,
    /// status). Untuk chrome lengkap mengelilingi editor host,
    /// pakai `EditorChrome::view(theme, editor)`; override
    /// [`Styled`] di sini berlaku ke bagian chrome-nya.
    fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        self.view_component(theme, iced::widget::Space::new().into())
    }

    fn base_font_size(&self, theme: &Theme) -> Option<f32> {
        Some(self.base_style(theme, ComponentState::Enabled).font_size)
    }
}

/// Pembungkus scale visual: layout, ukuran, dan pohon state persis
/// isi di dalamnya, tetapi gambar akhir ditransformasikan dari
/// pivot dan posisi kursor dipetakan balik agar hover/klik mengikuti
/// gambar yang terlihat, seperti `graphicsLayer` di Compose.
/// Overlay isi ikut ditransformasikan dan kursornya dipetakan balik
/// terhadap pivot serta translasi yang sama.
struct Scaled<'a> {
    content: Element<'a, ComponentEvent>,
    scale: Scale,
}

fn scale_transformation(pivot: Point, factor: f32) -> Transformation {
    Transformation::translate(pivot.x, pivot.y)
        * Transformation::scale(factor)
        * Transformation::translate(-pivot.x, -pivot.y)
}

fn inverse_scale_cursor(cursor: mouse::Cursor, pivot: Point, factor: f32) -> mouse::Cursor {
    if factor == 0.0 {
        return mouse::Cursor::Unavailable;
    }
    if factor == 1.0 {
        return cursor;
    }
    let map = |point: Point| {
        Point::new(
            pivot.x + (point.x - pivot.x) / factor,
            pivot.y + (point.y - pivot.y) / factor,
        )
    };
    match cursor {
        mouse::Cursor::Available(point) => mouse::Cursor::Available(map(point)),
        mouse::Cursor::Levitating(point) => mouse::Cursor::Levitating(map(point)),
        mouse::Cursor::Unavailable => mouse::Cursor::Unavailable,
    }
}

struct ScaledOverlay<'a> {
    inner: overlay::Element<'a, ComponentEvent, iced::Theme, iced::Renderer>,
    pivot: Point,
    factor: f32,
}

impl overlay::Overlay<ComponentEvent, iced::Theme, iced::Renderer> for ScaledOverlay<'_> {
    fn layout(&mut self, renderer: &iced::Renderer, bounds: Size) -> layout::Node {
        self.inner.as_overlay_mut().layout(renderer, bounds)
    }

    fn draw(
        &self,
        renderer: &mut iced::Renderer,
        theme: &iced::Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
    ) {
        let cursor = inverse_scale_cursor(cursor, self.pivot, self.factor);
        let transformation = scale_transformation(self.pivot, self.factor);
        renderer.with_transformation(transformation, |renderer| {
            self.inner
                .as_overlay()
                .draw(renderer, theme, style, layout, cursor);
        });
    }

    fn operate(
        &mut self,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        self.inner
            .as_overlay_mut()
            .operate(layout, renderer, operation);
    }

    fn update(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, ComponentEvent>,
    ) {
        let cursor = inverse_scale_cursor(cursor, self.pivot, self.factor);
        self.inner
            .as_overlay_mut()
            .update(event, layout, cursor, renderer, clipboard, shell);
    }

    fn mouse_interaction(
        &self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        let cursor = inverse_scale_cursor(cursor, self.pivot, self.factor);
        self.inner
            .as_overlay()
            .mouse_interaction(layout, cursor, renderer)
    }

    fn overlay<'a>(
        &'a mut self,
        layout: Layout<'a>,
        renderer: &iced::Renderer,
    ) -> Option<overlay::Element<'a, ComponentEvent, iced::Theme, iced::Renderer>> {
        let inner = self.inner.as_overlay_mut().overlay(layout, renderer)?;
        Some(overlay::Element::new(Box::new(ScaledOverlay {
            inner,
            pivot: self.pivot,
            factor: self.factor,
        })))
    }

    fn index(&self) -> f32 {
        self.inner.as_overlay().index()
    }
}

impl Scaled<'_> {
    /// Petakan posisi kursor dari ruang visual ke ruang layout.
    fn map_cursor(&self, layout: Layout<'_>, cursor: mouse::Cursor) -> mouse::Cursor {
        let factor = self.scale.render_factor();
        let pivot = self.scale.pivot(layout.bounds());
        inverse_scale_cursor(cursor, pivot, factor)
    }
}

impl Widget<ComponentEvent, iced::Theme, iced::Renderer> for Scaled<'_> {
    fn tag(&self) -> tree::Tag {
        self.content.as_widget().tag()
    }

    fn state(&self) -> tree::State {
        self.content.as_widget().state()
    }

    fn children(&self) -> Vec<Tree> {
        self.content.as_widget().children()
    }

    fn diff(&self, tree: &mut Tree) {
        self.content.as_widget().diff(tree);
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.content.as_widget().size_hint()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        // Layout tidak berubah oleh scale visual.
        self.content.as_widget_mut().layout(tree, renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        self.content
            .as_widget_mut()
            .operate(tree, layout, renderer, operation);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, ComponentEvent>,
        viewport: &Rectangle,
    ) {
        let cursor = self.map_cursor(layout, cursor);
        self.content.as_widget_mut().update(
            tree, event, layout, cursor, renderer, clipboard, shell, viewport,
        );
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        let cursor = self.map_cursor(layout, cursor);
        self.content
            .as_widget()
            .mouse_interaction(tree, layout, cursor, viewport, renderer)
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &iced::Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let cursor = self.map_cursor(layout, cursor);
        let transformation = self.scale.transformation(layout.bounds());
        renderer.with_transformation(transformation, |renderer| {
            self.content
                .as_widget()
                .draw(tree, renderer, theme, style, layout, cursor, viewport);
        });
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, ComponentEvent, iced::Theme, iced::Renderer>> {
        let factor = self.scale.render_factor();
        if factor == 0.0 {
            return None;
        }
        let bounds = layout.bounds();
        let pivot = self.scale.pivot(bounds) + translation;
        let inner =
            self.content
                .as_widget_mut()
                .overlay(tree, layout, renderer, viewport, translation)?;
        if factor == 1.0 {
            return Some(inner);
        }
        Some(overlay::Element::new(Box::new(ScaledOverlay {
            inner,
            pivot,
            factor,
        })))
    }
}

/// Wadah permukaan yang menerapkan override warna per-keadaan
/// (`enabled`, `hover`, `pressed`, `focused`, `selected`, `disabled`)
/// termasuk `border`/`no_border` secara langsung saat interaksi.
struct StyledSurface<'a> {
    content: Element<'a, ComponentEvent>,
    colors: StateColors,
    base_state: ComponentState,
    alpha: f32,
    radius: iced::border::Radius,
    elevation: f32,
}

#[derive(Default)]
struct StyledSurfaceState {
    hovered: bool,
    pressed: bool,
    focused: bool,
}

impl StyledSurface<'_> {
    fn effective_state(&self, state: &StyledSurfaceState) -> ComponentState {
        if self.base_state == ComponentState::Disabled {
            ComponentState::Disabled
        } else if state.pressed {
            ComponentState::Pressed
        } else if state.hovered {
            ComponentState::Hover
        } else if state.focused {
            ComponentState::Focused
        } else {
            self.base_state
        }
    }
}

impl Widget<ComponentEvent, iced::Theme, iced::Renderer> for StyledSurface<'_> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<StyledSurfaceState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(StyledSurfaceState::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.content.as_widget().size_hint()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        self.content
            .as_widget_mut()
            .operate(&mut tree.children[0], layout, renderer, operation);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, ComponentEvent>,
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_mut::<StyledSurfaceState>();
        let prev = (state.hovered, state.pressed, state.focused);
        let over = cursor.is_over(layout.bounds());
        match event {
            Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                state.hovered = over;
            }
            Event::Mouse(mouse::Event::CursorLeft) => {
                state.hovered = false;
                state.pressed = false;
            }
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                state.pressed = over;
                state.focused = over;
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                state.pressed = false;
            }
            _ => {}
        }
        if (state.hovered, state.pressed, state.focused) != prev {
            shell.request_redraw();
        }
        self.content.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        self.content.as_widget().mouse_interaction(
            &tree.children[0],
            layout,
            cursor,
            viewport,
            renderer,
        )
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &iced::Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_ref::<StyledSurfaceState>();
        let resolved = self.colors.resolve_state(self.effective_state(state));
        let background = resolved
            .background
            .map(|color| iced_color(apply_alpha(color, self.alpha)));
        let border_color = resolved
            .border
            .and_then(|border| border)
            .map(|color| iced_color(apply_alpha(color, self.alpha)));
        let shadow = if self.elevation > 0.0 {
            Shadow {
                color: iced::Color::from_rgba(0.0, 0.0, 0.0, 0.35),
                offset: Vector::new(0.0, self.elevation),
                blur_radius: self.elevation * 2.0,
            }
        } else {
            Shadow::default()
        };
        if background.is_some() || border_color.is_some() || self.elevation > 0.0 {
            renderer.fill_quad(
                renderer::Quad {
                    bounds: layout.bounds(),
                    border: Border {
                        color: border_color.unwrap_or(iced::Color::TRANSPARENT),
                        width: if border_color.is_some() { 1.0 } else { 0.0 },
                        radius: self.radius,
                    },
                    shadow,
                    snap: false,
                },
                background.map_or(
                    Background::Color(iced::Color::TRANSPARENT),
                    Background::Color,
                ),
            );
        }
        let child_style = match resolved.foreground {
            Some(color) => renderer::Style {
                text_color: iced_color(apply_alpha(color, self.alpha)),
            },
            None => *style,
        };
        self.content.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            &child_style,
            layout,
            cursor,
            viewport,
        );
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, ComponentEvent, iced::Theme, iced::Renderer>> {
        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}

impl<T: ComponentView> Styled<T> {
    /// Gambar komponen beserta override gaya per-instance ini.
    ///
    /// Override kosong merender komponen persis seperti
    /// `komponen.view(theme)` tanpa pembungkus tambahan. Override
    /// terisi diterapkan dua lapis:
    ///
    /// 1. Ke dalam komponen, lewat [`RenderStyleContext`] yang
    ///    terpasang saat komponen menggambar dirinya: warna teks
    ///    per-keadaan, ukuran font (proporsional terhadap ukuran
    ///    dasar komponen), alpha teks, dan density/font-scale
    ///    menembus teks eksplisit di dalam komponen.
    /// 2. Sebagai permukaan pembungkus di sekelilingnya: warna
    ///    latar, border, radius sudut, padding, lebar, tinggi, dan
    ///    bayangan elevasi.
    ///
    /// Scale visual menggambar hasil akhir ter-transformasi dari
    /// pivot tanpa mengubah layout; kursor dipetakan balik agar
    /// interaksi mengikuti gambar. Batasnya: scale X/Y non-seragam
    /// dirender seragam dengan rata-rata geometris (renderer iced
    /// tidak menyediakan transformasi non-seragam), overlay tidak
    /// ikut ter-scale, dan permukaan internal komponen tidak
    /// diredupkan alpha — hanya teksnya.
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        if self.style.is_empty() {
            return self.component.view(theme);
        }
        let context = RenderStyleContext::from_override(
            &self.style,
            theme,
            self.component.base_font_size(theme),
        );
        let themed;
        let theme = match self.style.density {
            Some(density) => {
                themed = theme.clone().with_density(density);
                &themed
            }
            None => theme,
        };
        let inner = self.component.view_with_style(theme, context);
        let style = &self.style;
        let base_state = self.component.view_state();
        let colors = style.colors.resolve_state(base_state);
        let alpha = sanitize_alpha(style.alpha.unwrap_or(1.0));
        // Geometri override dalam dp: kalikan density yang berlaku
        // (override per-komponen atau tema), sama seperti
        // StyleOverride::apply, bukan dipakai mentah sebagai piksel.
        let raw_density = style.density.unwrap_or(theme.density);
        let density = Density::new(raw_density.density, raw_density.font_scale);
        let background = colors.background.map(|color| apply_alpha(color, alpha));
        let foreground = colors.foreground.map(|color| apply_alpha(color, alpha));
        let border_color = colors
            .border
            .and_then(|border| border)
            .map(|color| apply_alpha(color, alpha));
        let shape = style
            .shape
            .unwrap_or(CornerRadius::ZERO)
            .scaled(density.density);
        let shape = CornerRadius::only(
            sanitize_geometry(shape.top_left),
            sanitize_geometry(shape.top_right),
            sanitize_geometry(shape.bottom_right),
            sanitize_geometry(shape.bottom_left),
        );
        let radius = iced::border::Radius {
            top_left: shape.top_left,
            top_right: shape.top_right,
            bottom_right: shape.bottom_right,
            bottom_left: shape.bottom_left,
        };
        let elevation = density.dp(sanitize_geometry(style.elevation.unwrap_or(0.0)));
        let interactive_surface = style.colors.has_interactive_overrides();
        let mut element = container(inner).style(move |_| {
            if interactive_surface {
                container::Style {
                    text_color: foreground.map(iced_color),
                    ..container::Style::default()
                }
            } else {
                container::Style {
                    text_color: foreground.map(iced_color),
                    background: background.map(|color| Background::Color(iced_color(color))),
                    border: Border {
                        color: border_color.map_or(iced::Color::TRANSPARENT, iced_color),
                        width: if border_color.is_some() { 1.0 } else { 0.0 },
                        radius,
                    },
                    shadow: if elevation > 0.0 {
                        Shadow {
                            color: iced::Color::from_rgba(0.0, 0.0, 0.0, 0.35),
                            offset: Vector::new(0.0, elevation),
                            blur_radius: elevation * 2.0,
                        }
                    } else {
                        Shadow::default()
                    },
                    snap: false,
                }
            }
        });
        if let Some(padding) = style.padding {
            element = element.padding(iced::Padding {
                top: density.dp(sanitize_geometry(padding.top)),
                right: density.dp(sanitize_geometry(padding.right)),
                bottom: density.dp(sanitize_geometry(padding.bottom)),
                left: density.dp(sanitize_geometry(padding.left)),
            });
        }
        if let Some(width) = style.width.filter(|value| value.is_finite()) {
            element = element.width(Length::Fixed(density.dp(width.max(0.0))));
        }
        if let Some(height) = style.height.filter(|value| value.is_finite()) {
            element = element.height(Length::Fixed(density.dp(height.max(0.0))));
        }
        let mut element: Element<'_, ComponentEvent> = element.into();
        if interactive_surface {
            element = Element::new(StyledSurface {
                content: element,
                colors: style.colors,
                base_state,
                alpha,
                radius,
                elevation,
            });
        }
        if style.scale.is_identity() {
            element
        } else {
            Element::new(Scaled {
                content: element,
                scale: style.scale,
            })
        }
    }
}

impl<T> Deref for Styled<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.component
    }
}

impl<T> DerefMut for Styled<T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.component
    }
}

/// Pintu masuk kustomisasi untuk semua komponen katalog:
/// `komponen.styled().background(...).scale(...)`.
pub trait StyleExt: ComponentStyle + Sized {
    fn styled(self) -> Styled<Self> {
        Styled::new(self)
    }

    fn with_style(self, style: StyleOverride) -> Styled<Self> {
        Styled::with_style(self, style)
    }
}

impl<T: ComponentStyle> StyleExt for T {}

macro_rules! impl_component_style {
    ($($type:ty => $body:expr);* $(;)?) => {
        $(
            impl ComponentStyle for $type {
                fn base_style(&self, theme: &Theme, state: ComponentState) -> ResolvedStyle {
                    let _ = state;
                    #[allow(clippy::redundant_closure_call)]
                    ($body)(self, theme, state)
                }
            }
        )*
    };
}

fn disabled_dim(style: ResolvedStyle, theme: &Theme, state: ComponentState) -> ResolvedStyle {
    if state == ComponentState::Disabled {
        ResolvedStyle {
            background: theme.foreground.with_alpha(31),
            foreground: theme.foreground.with_alpha(97),
            elevation: 0.0,
            ..style
        }
    } else {
        style
    }
}

impl_component_style! {
    Label => |this: &Label, theme: &Theme, _state| {
        let foreground = if this.muted { theme.syntax.comment } else { this.tone.color(theme) };
        ResolvedStyle::new(theme.background.with_alpha(0), foreground)
            .with_font_size(this.size.font_size())
            .with_height(this.size.height())
    };
    Icon => |this: &Icon, theme: &Theme, _state| {
        ResolvedStyle::new(theme.background.with_alpha(0), theme.foreground)
            .with_font_size(this.size.font_size())
            .with_width(this.size.height())
            .with_height(this.size.height())
    };
    Divider => |_this: &Divider, theme: &Theme, _state| {
        ResolvedStyle::new(theme.border, theme.border).with_height(1.0)
    };
    Avatar => |_this: &Avatar, theme: &Theme, _state| {
        ResolvedStyle::container(theme)
            .with_shape(CornerRadius::all(20.0))
            .with_width(40.0)
            .with_height(40.0)
            .with_font_size(14.0)
    };
    Chip => |this: &Chip, theme: &Theme, state| {
        disabled_dim(
            ResolvedStyle::new(theme.surface_variant, this.tone.color(theme))
                .with_shape(CornerRadius::all(geometry::CHIP_RADIUS))
                .with_padding(Padding::symmetric(12.0, 6.0))
                .with_height(geometry::CHIP_HEIGHT)
                .with_font_size(13.0)
                .with_border(Some(theme.border)),
            theme,
            state,
        )
    };
    IconButton => |this: &IconButton, theme: &Theme, state| {
        let state = if this.disabled { ComponentState::Disabled } else { state };
        disabled_dim(
            ResolvedStyle::new(theme.background.with_alpha(0), theme.foreground)
                .with_shape(CornerRadius::all(geometry::ICON_BUTTON_SIZE / 2.0))
                .with_width(geometry::ICON_BUTTON_SIZE)
                .with_height(geometry::ICON_BUTTON_SIZE)
                .with_font_size(geometry::ICON_SIZE),
            theme,
            state,
        )
    };
    Toggle => |this: &Toggle, theme: &Theme, state| {
        let state = if this.disabled { ComponentState::Disabled } else { state };
        let (background, foreground) = if this.on {
            (theme.primary, theme.on_primary)
        } else {
            (theme.surface_variant, theme.foreground)
        };
        disabled_dim(
            ResolvedStyle::new(background, foreground)
                .with_shape(CornerRadius::all(geometry::SWITCH_TRACK_H / 2.0))
                .with_width(geometry::SWITCH_TRACK_W)
                .with_height(geometry::SWITCH_TRACK_H)
                .with_border(Some(theme.border)),
            theme,
            state,
        )
    };
    Checkbox => |this: &Checkbox, theme: &Theme, state| {
        let state = if this.disabled { ComponentState::Disabled } else { state };
        let (background, foreground) = if this.checked || this.indeterminate {
            (theme.primary, theme.on_primary)
        } else {
            (theme.background.with_alpha(0), theme.foreground)
        };
        disabled_dim(
            ResolvedStyle::new(background, foreground)
                .with_shape(CornerRadius::all(geometry::CHECKBOX_RADIUS))
                .with_width(geometry::CHECKBOX_SIZE)
                .with_height(geometry::CHECKBOX_SIZE)
                .with_font_size(13.0)
                .with_border(Some(theme.foreground)),
            theme,
            state,
        )
    };
    Tooltip => |_this: &Tooltip, theme: &Theme, _state| {
        ResolvedStyle::new(theme.foreground, theme.background)
            .with_shape(CornerRadius::all(geometry::TOOLTIP_RADIUS))
            .with_padding(Padding::symmetric(8.0, 4.0))
            .with_font_size(12.0)
            .with_elevation(2.0)
    };
    Tab => |_this: &Tab, theme: &Theme, state| {
        let foreground = if state == ComponentState::Selected {
            theme.primary
        } else {
            theme.foreground
        };
        ResolvedStyle::new(theme.background.with_alpha(0), foreground)
            .with_padding(Padding::symmetric(16.0, 12.0))
            .with_height(geometry::TAB_HEIGHT)
            .with_font_size(14.0)
    };
    TabBar => |_this: &TabBar, theme: &Theme, _state| {
        ResolvedStyle::background(theme)
            .with_height(geometry::TAB_HEIGHT)
            .with_font_size(14.0)
            .with_border(Some(theme.border))
    };
    List => |_this: &List, theme: &Theme, _state| {
        ResolvedStyle::background(theme)
            .with_padding(Padding::symmetric(16.0, 8.0))
            .with_font_size(14.0)
    };
    TreeNode => |_this: &TreeNode, theme: &Theme, state| {
        let background = if state == ComponentState::Selected {
            theme.primary_container
        } else {
            theme.background.with_alpha(0)
        };
        ResolvedStyle::new(background, theme.foreground)
            .with_shape(CornerRadius::all(4.0))
            .with_padding(Padding::symmetric(8.0, 4.0))
            .with_height(28.0)
            .with_font_size(13.0)
    };
    Scrollbar => |_this: &Scrollbar, theme: &Theme, _state| {
        ResolvedStyle::new(theme.border, theme.foreground)
            .with_shape(CornerRadius::all(4.0))
            .with_width(8.0)
    };
    Menu => |_this: &Menu, theme: &Theme, _state| {
        ResolvedStyle::surface(theme)
            .with_shape(CornerRadius::all(geometry::MENU_RADIUS))
            .with_padding(Padding::symmetric(0.0, 8.0))
            .with_font_size(14.0)
            .with_elevation(3.0)
            .with_border(Some(theme.border))
    };
    Popover => |_this: &Popover, theme: &Theme, _state| {
        ResolvedStyle::surface(theme)
            .with_shape(CornerRadius::all(12.0))
            .with_padding(Padding::all(16.0))
            .with_font_size(14.0)
            .with_elevation(3.0)
            .with_border(Some(theme.border))
    };
    Modal => |_this: &Modal, theme: &Theme, _state| {
        ResolvedStyle::surface(theme)
            .with_shape(CornerRadius::all(geometry::DIALOG_RADIUS))
            .with_padding(Padding::all(24.0))
            .with_font_size(14.0)
            .with_elevation(6.0)
    };
    Notification => |this: &Notification, theme: &Theme, _state| {
        ResolvedStyle::surface(theme)
            .with_shape(CornerRadius::all(12.0))
            .with_padding(Padding::all(16.0))
            .with_font_size(14.0)
            .with_elevation(3.0)
            .with_border(Some(this.tone.color(theme)))
    };
    Banner => |this: &Banner, theme: &Theme, _state| {
        ResolvedStyle::new(theme.primary_container, this.tone.color(theme))
            .with_padding(Padding::symmetric(16.0, 12.0))
            .with_font_size(14.0)
    };
    Callout => |this: &Callout, theme: &Theme, _state| {
        ResolvedStyle::surface(theme)
            .with_shape(CornerRadius::all(8.0))
            .with_padding(Padding::all(12.0))
            .with_font_size(13.0)
            .with_border(Some(this.tone.color(theme)))
    };
    DataTable => |_this: &DataTable, theme: &Theme, _state| {
        ResolvedStyle::background(theme)
            .with_padding(Padding::symmetric(16.0, 8.0))
            .with_font_size(13.0)
            .with_border(Some(theme.border))
    };
    TextField => |this: &TextField, theme: &Theme, state| {
        let state = if this.disabled { ComponentState::Disabled } else { state };
        let border = if this.error.is_some() {
            theme.syntax.error
        } else if state == ComponentState::Focused {
            theme.primary
        } else {
            theme.border
        };
        disabled_dim(
            ResolvedStyle::new(theme.surface_variant, theme.foreground)
                .with_shape(CornerRadius::only(4.0, 4.0, 0.0, 0.0))
                .with_padding(Padding::symmetric(16.0, 8.0))
                .with_height(geometry::TEXT_FIELD_HEIGHT)
                .with_font_size(16.0)
                .with_border(Some(border)),
            theme,
            state,
        )
    };
    ProgressBar => |_this: &ProgressBar, theme: &Theme, _state| {
        ResolvedStyle::new(theme.surface_variant, theme.primary)
            .with_shape(CornerRadius::all(geometry::PROGRESS_TRACK / 2.0))
            .with_height(geometry::PROGRESS_TRACK)
    };
    Spinner => |_this: &Spinner, theme: &Theme, _state| {
        ResolvedStyle::new(theme.background.with_alpha(0), theme.primary)
            .with_width(geometry::ICON_SIZE)
            .with_height(geometry::ICON_SIZE)
    };
    Slider => |this: &Slider, theme: &Theme, state| {
        let state = if this.disabled { ComponentState::Disabled } else { state };
        disabled_dim(
            ResolvedStyle::new(theme.surface_variant, theme.primary)
                .with_shape(CornerRadius::all(geometry::SLIDER_TRACK / 2.0))
                .with_height(geometry::TOUCH_TARGET)
                .with_font_size(12.0),
            theme,
            state,
        )
    };
    RadioButton => |this: &RadioButton, theme: &Theme, state| {
        let state = if this.disabled { ComponentState::Disabled } else { state };
        let foreground = if state == ComponentState::Selected { theme.primary } else { theme.foreground };
        disabled_dim(
            ResolvedStyle::new(theme.background.with_alpha(0), foreground)
                .with_shape(CornerRadius::all(geometry::RADIO_SIZE / 2.0))
                .with_width(geometry::RADIO_SIZE)
                .with_height(geometry::RADIO_SIZE)
                .with_font_size(14.0),
            theme,
            state,
        )
    };
    RadioGroup => |_this: &RadioGroup, theme: &Theme, _state| {
        ResolvedStyle::background(theme).with_font_size(14.0)
    };
    SegmentedControl => |_this: &SegmentedControl, theme: &Theme, _state| {
        ResolvedStyle::new(theme.background.with_alpha(0), theme.foreground)
            .with_shape(CornerRadius::all(geometry::SEGMENTED_RADIUS))
            .with_height(geometry::SEGMENTED_HEIGHT)
            .with_font_size(14.0)
            .with_border(Some(theme.border))
    };
    Breadcrumb => |_this: &Breadcrumb, theme: &Theme, _state| {
        ResolvedStyle::new(theme.background.with_alpha(0), theme.foreground)
            .with_font_size(14.0)
            .with_height(32.0)
    };
    Pagination => |_this: &Pagination, theme: &Theme, _state| {
        ResolvedStyle::background(theme)
            .with_shape(CornerRadius::all(20.0))
            .with_font_size(14.0)
            .with_height(40.0)
    };
    Accordion => |_this: &Accordion, theme: &Theme, _state| {
        ResolvedStyle::surface(theme)
            .with_shape(CornerRadius::all(12.0))
            .with_padding(Padding::all(16.0))
            .with_font_size(14.0)
            .with_border(Some(theme.border))
    };
    Splitter => |_this: &Splitter, theme: &Theme, _state| {
        ResolvedStyle::new(theme.border, theme.foreground).with_width(4.0)
    };
    Image => |_this: &Image, theme: &Theme, _state| {
        ResolvedStyle::surface(theme).with_shape(CornerRadius::all(12.0))
    };
    Thumbnail => |_this: &Thumbnail, theme: &Theme, _state| {
        ResolvedStyle::surface(theme)
            .with_shape(CornerRadius::all(8.0))
            .with_width(96.0)
            .with_height(96.0)
    };
    MarkdownPreview => |_this: &MarkdownPreview, theme: &Theme, _state| {
        ResolvedStyle::background(theme)
            .with_padding(Padding::all(16.0))
            .with_font_size(14.0)
    };
    Facepile => |_this: &Facepile, theme: &Theme, _state| {
        ResolvedStyle::new(theme.background.with_alpha(0), theme.foreground)
            .with_height(32.0)
            .with_font_size(12.0)
    };
    ParticipantAvatar => |_this: &ParticipantAvatar, theme: &Theme, _state| {
        ResolvedStyle::container(theme)
            .with_shape(CornerRadius::all(16.0))
            .with_width(32.0)
            .with_height(32.0)
            .with_font_size(12.0)
    };
    AgentPanel => |_this: &AgentPanel, theme: &Theme, _state| {
        ResolvedStyle::surface(theme)
            .with_padding(Padding::all(12.0))
            .with_font_size(13.0)
            .with_border(Some(theme.border))
    };
    PromptInput => |_this: &PromptInput, theme: &Theme, _state| {
        ResolvedStyle::new(theme.surface_variant, theme.foreground)
            .with_shape(CornerRadius::all(16.0))
            .with_padding(Padding::symmetric(16.0, 12.0))
            .with_font_size(14.0)
            .with_border(Some(theme.border))
    };
    ToolCallCard => |_this: &ToolCallCard, theme: &Theme, _state| {
        ResolvedStyle::surface(theme)
            .with_shape(CornerRadius::all(8.0))
            .with_padding(Padding::all(12.0))
            .with_font_size(12.0)
            .with_border(Some(theme.border))
    };
    AgentMessage => |_this: &AgentMessage, theme: &Theme, _state| {
        ResolvedStyle::background(theme)
            .with_padding(Padding::symmetric(12.0, 8.0))
            .with_font_size(13.0)
    };
    AgentThread => |_this: &AgentThread, theme: &Theme, _state| {
        ResolvedStyle::background(theme)
            .with_padding(Padding::all(10.0))
            .with_font_size(15.0)
    };
    KeybindingDisplay => |_this: &KeybindingDisplay, theme: &Theme, _state| {
        ResolvedStyle::new(theme.surface_variant, theme.foreground)
            .with_shape(CornerRadius::all(4.0))
            .with_padding(Padding::symmetric(6.0, 2.0))
            .with_font_size(12.0)
            .with_border(Some(theme.border))
    };
    DiagnosticIndicator => |_this: &DiagnosticIndicator, theme: &Theme, _state| {
        ResolvedStyle::new(theme.background.with_alpha(0), theme.syntax.error)
            .with_font_size(12.0)
            .with_height(20.0)
    };
    GitStatusIndicator => |_this: &GitStatusIndicator, theme: &Theme, _state| {
        ResolvedStyle::new(theme.background.with_alpha(0), theme.accent)
            .with_font_size(12.0)
            .with_height(20.0)
    };
    GitStatusSummary => |_this: &GitStatusSummary, theme: &Theme, _state| {
        ResolvedStyle::surface(theme)
            .with_padding(Padding::symmetric(12.0, 8.0))
            .with_font_size(12.0)
    };
    Gutter => |_this: &Gutter, theme: &Theme, _state| {
        ResolvedStyle::new(theme.gutter_background, theme.line_number)
            .with_padding(Padding::symmetric(8.0, 0.0))
            .with_font_size(12.0)
    };
    Minimap => |_this: &Minimap, theme: &Theme, _state| {
        ResolvedStyle::new(theme.gutter_background, theme.foreground)
            .with_width(80.0)
            .with_font_size(4.0)
    };
    InlineDiagnostics => |_this: &InlineDiagnostics, theme: &Theme, _state| {
        ResolvedStyle::new(theme.background.with_alpha(0), theme.syntax.error)
            .with_font_size(12.0)
    };
    DiagnosticSummary => |_this: &DiagnosticSummary, theme: &Theme, _state| {
        ResolvedStyle::new(theme.background.with_alpha(0), theme.foreground)
            .with_font_size(12.0)
            .with_height(20.0)
    };
    CompletionPopup => |_this: &CompletionPopup, theme: &Theme, _state| {
        ResolvedStyle::surface(theme)
            .with_shape(CornerRadius::all(8.0))
            .with_padding(Padding::symmetric(0.0, 4.0))
            .with_font_size(13.0)
            .with_elevation(3.0)
            .with_border(Some(theme.border))
    };
    CompletionItem => |_this: &CompletionItem, theme: &Theme, state| {
        let background = if state == ComponentState::Selected {
            theme.primary_container
        } else {
            theme.background.with_alpha(0)
        };
        ResolvedStyle::new(background, theme.foreground)
            .with_padding(Padding::symmetric(12.0, 6.0))
            .with_height(28.0)
            .with_font_size(13.0)
    };
    HoverPopup => |_this: &HoverPopup, theme: &Theme, _state| {
        ResolvedStyle::surface(theme)
            .with_shape(CornerRadius::all(8.0))
            .with_padding(Padding::all(12.0))
            .with_font_size(13.0)
            .with_elevation(3.0)
            .with_border(Some(theme.border))
    };
    FindReplaceBar => |_this: &FindReplaceBar, theme: &Theme, _state| {
        ResolvedStyle::surface(theme)
            .with_shape(CornerRadius::all(8.0))
            .with_padding(Padding::symmetric(12.0, 8.0))
            .with_font_size(13.0)
            .with_elevation(2.0)
            .with_border(Some(theme.border))
    };
    StickyScroll => |_this: &StickyScroll, theme: &Theme, _state| {
        ResolvedStyle::new(theme.current_line, theme.foreground)
            .with_padding(Padding::symmetric(8.0, 3.0))
            .with_font_size(12.0)
            .with_border(Some(theme.border))
    };
    EditorStatusBar => |_this: &EditorStatusBar, theme: &Theme, _state| {
        ResolvedStyle::surface(theme)
            .with_padding(Padding::symmetric(12.0, 4.0))
            .with_height(24.0)
            .with_font_size(12.0)
            .with_border(Some(theme.border))
    };
    EditorChrome => |_this: &EditorChrome, theme: &Theme, _state| {
        ResolvedStyle::background(theme)
            .with_padding(Padding::all(6.0))
            .with_font_size(13.0)
    };
    Badge => |this: &Badge, theme: &Theme, _state| {
        ResolvedStyle::new(this.background(theme), Color::rgb(0xEB, 0xEA, 0xEA))
            .with_shape(CornerRadius::all(this.height() / 2.0))
            .with_width(this.width())
            .with_height(this.height())
            .with_font_size(11.0)
    };
    Fab => |this: &Fab, theme: &Theme, state| {
        let (background, foreground) = this.colors(theme);
        disabled_dim(
            ResolvedStyle::new(background, foreground)
                .with_shape(CornerRadius::all(this.size.radius()))
                .with_width(this.size.diameter())
                .with_height(this.size.diameter())
                .with_font_size(24.0)
                .with_elevation(3.0),
            theme,
            state,
        )
    };
    ExtendedFab => |this: &ExtendedFab, theme: &Theme, state| {
        disabled_dim(
            ResolvedStyle::container(theme)
                .with_shape(CornerRadius::all(geometry::FAB_RADIUS))
                .with_padding(Padding::symmetric(20.0, 0.0))
                .with_height(this.height())
                .with_font_size(14.0)
                .with_elevation(3.0),
            theme,
            state,
        )
    };
    Card => |this: &Card, theme: &Theme, state| {
        let state = if this.disabled { ComponentState::Disabled } else { state };
        let (background, border) = this.colors(theme);
        disabled_dim(
            ResolvedStyle::new(background, theme.foreground)
                .with_shape(CornerRadius::all(geometry::CARD_RADIUS))
                .with_padding(Padding::all(geometry::CARD_PADDING))
                .with_font_size(14.0)
                .with_elevation(if border.is_some() { 0.0 } else { 1.0 })
                .with_border(border),
            theme,
            state,
        )
    };
    NavigationBar => |_this: &NavigationBar, theme: &Theme, _state| {
        ResolvedStyle::surface(theme)
            .with_height(geometry::NAV_BAR_HEIGHT)
            .with_font_size(12.0)
    };
    NavigationRail => |_this: &NavigationRail, theme: &Theme, _state| {
        ResolvedStyle::surface(theme)
            .with_width(geometry::NAV_RAIL_WIDTH)
            .with_font_size(12.0)
    };
    NavigationDrawer => |this: &NavigationDrawer, theme: &Theme, _state| {
        ResolvedStyle::surface(theme)
            .with_shape(CornerRadius::only(0.0, 16.0, 16.0, 0.0))
            .with_padding(Padding::symmetric(12.0, 12.0))
            .with_width(this.width())
            .with_font_size(14.0)
            .with_elevation(1.0)
    };
    TopAppBar => |this: &TopAppBar, theme: &Theme, _state| {
        ResolvedStyle::surface(theme)
            .with_padding(Padding::symmetric(16.0, 0.0))
            .with_height(this.variant.height())
            .with_font_size(22.0)
    };
    BottomAppBar => |_this: &BottomAppBar, theme: &Theme, _state| {
        ResolvedStyle::surface(theme)
            .with_padding(Padding::symmetric(16.0, 0.0))
            .with_height(geometry::BOTTOM_APP_BAR_HEIGHT)
            .with_font_size(14.0)
    };
    SearchBar => |_this: &SearchBar, theme: &Theme, _state| {
        ResolvedStyle::new(theme.surface_variant, theme.foreground)
            .with_shape(CornerRadius::all(geometry::SEARCH_BAR_HEIGHT / 2.0))
            .with_padding(Padding::symmetric(16.0, 0.0))
            .with_height(geometry::SEARCH_BAR_HEIGHT)
            .with_font_size(16.0)
            .with_elevation(1.0)
    };
    SearchView => |_this: &SearchView, theme: &Theme, _state| {
        ResolvedStyle::surface(theme)
            .with_shape(CornerRadius::all(geometry::SEARCH_BAR_HEIGHT / 2.0))
            .with_padding(Padding::all(16.0))
            .with_font_size(16.0)
            .with_elevation(2.0)
    };
    Dialog => |_this: &Dialog, theme: &Theme, _state| {
        ResolvedStyle::surface(theme)
            .with_shape(CornerRadius::all(geometry::DIALOG_RADIUS))
            .with_padding(Padding::all(24.0))
            .with_font_size(14.0)
            .with_elevation(6.0)
    };
    BottomSheet => |_this: &BottomSheet, theme: &Theme, _state| {
        ResolvedStyle::surface(theme)
            .with_shape(CornerRadius::top(geometry::SHEET_RADIUS))
            .with_padding(Padding::all(16.0))
            .with_font_size(14.0)
            .with_elevation(1.0)
    };
    Snackbar => |_this: &Snackbar, theme: &Theme, _state| {
        ResolvedStyle::new(theme.foreground, theme.background)
            .with_shape(CornerRadius::all(geometry::SNACKBAR_RADIUS))
            .with_padding(Padding::symmetric(16.0, 14.0))
            .with_font_size(14.0)
            .with_elevation(3.0)
    };
    SnackbarHost => |_this: &SnackbarHost, theme: &Theme, _state| {
        ResolvedStyle::new(theme.background.with_alpha(0), theme.foreground)
            .with_font_size(14.0)
    };
    DatePicker => |_this: &DatePicker, theme: &Theme, _state| {
        ResolvedStyle::surface(theme)
            .with_shape(CornerRadius::all(geometry::DIALOG_RADIUS))
            .with_padding(Padding::all(24.0))
            .with_font_size(14.0)
            .with_elevation(6.0)
    };
    TimePicker => |_this: &TimePicker, theme: &Theme, _state| {
        ResolvedStyle::surface(theme)
            .with_shape(CornerRadius::all(geometry::DIALOG_RADIUS))
            .with_padding(Padding::all(24.0))
            .with_font_size(14.0)
            .with_elevation(6.0)
    };
    Carousel => |_this: &Carousel, theme: &Theme, _state| {
        ResolvedStyle::surface(theme)
            .with_shape(CornerRadius::all(16.0))
            .with_padding(Padding::all(16.0))
            .with_font_size(14.0)
    };
    ProgressIndicator => |_this: &ProgressIndicator, theme: &Theme, _state| {
        ResolvedStyle::new(theme.surface_variant, theme.primary)
            .with_shape(CornerRadius::all(geometry::PROGRESS_TRACK / 2.0))
            .with_height(geometry::PROGRESS_TRACK)
    };
    GitLogGraph => |_this: &GitLogGraph, theme: &Theme, _state| {
        ResolvedStyle::background(theme).with_font_size(12.0)
    };
    Select => |this: &Select, theme: &Theme, state| {
        let state = if this.disabled { ComponentState::Disabled } else { state };
        disabled_dim(
            ResolvedStyle::new(theme.surface_variant, theme.foreground)
                .with_shape(CornerRadius::all(7.0))
                .with_padding(Padding::symmetric(11.0, 8.0))
                .with_height(36.0)
                .with_font_size(13.0)
                .with_border(Some(if this.focused || this.open {
                    theme.primary
                } else {
                    theme.border
                })),
            theme,
            state,
        )
    };
    NumberInput => |this: &NumberInput, theme: &Theme, state| {
        let state = if this.disabled { ComponentState::Disabled } else { state };
        disabled_dim(
            ResolvedStyle::new(theme.background, theme.foreground)
                .with_shape(CornerRadius::all(7.0))
                .with_padding(Padding::symmetric(11.0, 8.0))
                .with_height(36.0)
                .with_font_size(13.0)
                .with_border(Some(if this.error.is_some() {
                    theme.syntax.error
                } else if this.focused {
                    theme.primary
                } else {
                    theme.border
                })),
            theme,
            state,
        )
    };
    ColorPicker => |this: &ColorPicker, theme: &Theme, state| {
        let state = if this.disabled { ComponentState::Disabled } else { state };
        disabled_dim(
            ResolvedStyle::new(this.color, theme.foreground)
                .with_shape(CornerRadius::all(7.0))
                .with_height(36.0)
                .with_font_size(13.0)
                .with_border(Some(theme.border)),
            theme,
            state,
        )
    };
    RangeSlider => |this: &RangeSlider, theme: &Theme, state| {
        let state = if this.disabled { ComponentState::Disabled } else { state };
        disabled_dim(
            ResolvedStyle::new(theme.surface_variant, theme.primary)
                .with_shape(CornerRadius::all(geometry::SLIDER_TRACK / 2.0))
                .with_height(geometry::SLIDER_TRACK)
                .with_font_size(12.0),
            theme,
            state,
        )
    };
    SplitButton => |this: &SplitButton, theme: &Theme, state| {
        let state = if this.disabled { ComponentState::Disabled } else { state };
        disabled_dim(
            ResolvedStyle::new(theme.primary, theme.on_primary)
                .with_shape(CornerRadius::all(18.0))
                .with_padding(Padding::symmetric(16.0, 0.0))
                .with_height(36.0)
                .with_font_size(13.0),
            theme,
            state,
        )
    };
    ButtonGroup => |this: &ButtonGroup, theme: &Theme, state| {
        let state = if this.disabled { ComponentState::Disabled } else { state };
        disabled_dim(
            ResolvedStyle::new(theme.surface_variant, theme.foreground)
                .with_shape(CornerRadius::all(8.0))
                .with_padding(Padding::symmetric(14.0, 0.0))
                .with_height(34.0)
                .with_font_size(12.5)
                .with_border(Some(theme.border)),
            theme,
            state,
        )
    };
    FabMenu => |this: &FabMenu, theme: &Theme, state| {
        let state = if this.disabled { ComponentState::Disabled } else { state };
        disabled_dim(
            ResolvedStyle::new(theme.primary, theme.on_primary)
                .with_shape(CornerRadius::all(geometry::FAB_RADIUS))
                .with_width(52.0)
                .with_height(52.0)
                .with_font_size(20.0)
                .with_elevation(3.0),
            theme,
            state,
        )
    };
    SideSheet => |this: &SideSheet, theme: &Theme, _state| {
        ResolvedStyle::surface(theme)
            .with_shape(CornerRadius::all(12.0))
            .with_padding(Padding::all(16.0))
            .with_width(this.width)
            .with_font_size(12.5)
            .with_elevation(6.0)
            .with_border(Some(theme.border))
    };
}

/// Button memakai resolusi gaya pill yang sudah ada sebagai dasar,
/// sehingga override menimpa hasil yang sama persis dengan sebelumnya.
impl ComponentStyle for Button {
    fn base_style(&self, theme: &Theme, state: ComponentState) -> ResolvedStyle {
        let button_state = match state {
            ComponentState::Hover => ButtonState::Hover,
            ComponentState::Pressed => ButtonState::Pressed,
            ComponentState::Disabled => ButtonState::Disabled,
            _ => ButtonState::Normal,
        };
        let style = self.style(theme, button_state);
        ResolvedStyle::new(style.background, style.foreground)
            .with_shape(CornerRadius::all(style.radius))
            .with_padding(Padding::symmetric(style.padding_x, 0.0))
            .with_height(style.height)
            .with_font_size(style.font_size)
            .with_elevation(if style.shadow { 1.0 } else { 0.0 })
            .with_border(style.border)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material3::CardVariant;
    use crate::{Size, Tone};

    fn theme() -> Theme {
        Theme::hutan_siang()
    }

    #[test]
    fn default_tanpa_override_sama_persis_dengan_bawaan() {
        let theme = theme();
        let button = Button::filled("Simpan");
        let bawaan = button.style(&theme, ButtonState::Normal);
        let resolved = button
            .clone()
            .styled()
            .resolve(&theme, ComponentState::Enabled);
        assert_eq!(resolved.background, bawaan.background);
        assert_eq!(resolved.foreground, bawaan.foreground);
        assert_eq!(resolved.height, Some(bawaan.height));
        assert_eq!(resolved.shape, CornerRadius::all(bawaan.radius));
        assert_eq!(resolved.padding.left, bawaan.padding_x);
        assert_eq!(resolved.font_size, bawaan.font_size);
        assert_eq!(resolved.border, bawaan.border);
        assert!(resolved.scale.is_identity());
        assert_eq!(resolved.alpha, 1.0);
        assert!(StyleOverride::default().is_empty());
    }

    #[test]
    fn override_warna_bentuk_padding_menang_atas_tema() {
        let theme = theme();
        let ungu = Color::rgb(0x7C, 0x3A, 0xED);
        let resolved = Button::filled("Simpan")
            .styled()
            .background(ungu)
            .foreground(Color::rgb(0xFF, 0xFF, 0xFF))
            .shape(8.0)
            .content_padding(Padding::symmetric(32.0, 12.0))
            .height(56.0)
            .font_size(18.0)
            .elevation(4.0)
            .alpha(0.5)
            .resolve(&theme, ComponentState::Enabled);
        assert_eq!(resolved.background, ungu);
        assert_eq!(resolved.shape, CornerRadius::all(8.0));
        assert_eq!(resolved.padding, Padding::symmetric(32.0, 12.0));
        assert_eq!(resolved.height, Some(56.0));
        assert_eq!(resolved.font_size, 18.0);
        assert_eq!(resolved.elevation, 4.0);
        assert!(resolved.has_shadow());
        assert_eq!(resolved.background_with_alpha().a, 128);
    }

    #[test]
    fn override_per_keadaan_hanya_berlaku_di_keadaannya() {
        let theme = theme();
        let merah = Color::rgb(0xD4, 0x2B, 0x2B);
        let hijau = Color::rgb(0x1E, 0x7A, 0x34);
        let tombol = Button::filled("Hapus")
            .styled()
            .background(hijau)
            .disabled_background(merah)
            .hover_background(Color::rgb(0x03, 0x75, 0xD2));
        assert_eq!(
            tombol.resolve(&theme, ComponentState::Enabled).background,
            hijau
        );
        assert_eq!(
            tombol.resolve(&theme, ComponentState::Disabled).background,
            merah
        );
        assert_eq!(
            tombol.resolve(&theme, ComponentState::Hover).background,
            Color::rgb(0x03, 0x75, 0xD2)
        );
        // Keadaan tanpa override khusus jatuh ke warna enabled override.
        assert_eq!(
            tombol.resolve(&theme, ComponentState::Pressed).background,
            hijau
        );
    }

    #[test]
    fn state_colors_struct_seperti_button_colors_m3() {
        let theme = theme();
        let colors = StateColors {
            enabled: ComponentColors::new().background(Color::rgb(1, 2, 3)),
            disabled: ComponentColors::new()
                .background(Color::rgb(4, 5, 6))
                .no_border(),
            ..StateColors::default()
        };
        let tombol = Button::surface("X").styled().colors(colors);
        assert_eq!(
            tombol.resolve(&theme, ComponentState::Enabled).background,
            Color::rgb(1, 2, 3)
        );
        let disabled = tombol.resolve(&theme, ComponentState::Disabled);
        assert_eq!(disabled.background, Color::rgb(4, 5, 6));
        assert_eq!(disabled.border, None);
    }

    #[test]
    fn radius_per_sudut() {
        let theme = theme();
        let resolved = Card::new("Judul", "Isi")
            .styled()
            .corners(CornerRadius::only(24.0, 24.0, 4.0, 4.0))
            .resolve(&theme, ComponentState::Enabled);
        assert_eq!(resolved.shape.top_left, 24.0);
        assert_eq!(resolved.shape.bottom_right, 4.0);
    }

    #[test]
    fn scale_visual_tidak_mengubah_layout() {
        let theme = theme();
        let resolved = Button::filled("Besar")
            .styled()
            .height(40.0)
            .scale(1.5)
            .resolve(&theme, ComponentState::Enabled);
        // Layout tetap 40, visual 60.
        assert_eq!(resolved.height, Some(40.0));
        assert_eq!(resolved.visual_height(40.0), 60.0);
        assert_eq!(resolved.visual_width(100.0), 150.0);
        // Pivot tengah: geser -10 pada tinggi, -25 pada lebar.
        assert_eq!(resolved.transform_offset(100.0, 40.0), (-25.0, -10.0));
    }

    #[test]
    fn scale_xy_dan_origin() {
        let scale = Scale::xy_with_origin(2.0, 0.5, TransformOrigin::TOP_START);
        assert_eq!(scale.visual_width(50.0), 100.0);
        assert_eq!(scale.visual_height(50.0), 25.0);
        assert_eq!(scale.transform_offset(50.0, 50.0), (0.0, 0.0));
        let bawah = Scale::with_origin(2.0, TransformOrigin::BOTTOM_END);
        assert_eq!(bawah.transform_offset(50.0, 50.0), (-50.0, -50.0));
        assert_eq!(TransformOrigin::new(2.0, -1.0), TransformOrigin::TOP_END);
    }

    #[test]
    fn scale_alpha_origin_rusak_dinormalkan() {
        assert_eq!(Scale::uniform(f32::NAN), Scale::IDENTITY);
        assert_eq!(Scale::uniform(f32::INFINITY), Scale::IDENTITY);
        assert_eq!(Scale::uniform(-2.0).render_factor(), 0.0);
        assert!(Scale::uniform(1e30).render_factor().is_finite());
        assert_eq!(
            TransformOrigin::new(f32::NAN, f32::INFINITY),
            TransformOrigin::CENTER
        );
        // Alpha NaN berarti buram, bukan transparan total.
        let theme = theme();
        let context =
            RenderStyleContext::from_override(&StyleOverride::new().alpha(f32::NAN), &theme, None);
        assert_eq!(context.alpha(), 1.0);
        assert_eq!(context.apply_to_color(Color::rgb(10, 20, 30)).a, 255);
        // Geometri rusak tidak lolos ke resolved style.
        let resolved = Button::filled("X")
            .styled()
            .width(f32::NAN)
            .height(-5.0)
            .padding(f32::NAN)
            .font_size(f32::NAN)
            .resolve(&theme, ComponentState::Enabled);
        assert_eq!(resolved.width, None);
        assert_eq!(resolved.height, Some(0.0));
        assert_eq!(resolved.padding.left, 0.0);
        assert!(resolved.font_size > 0.0);
    }

    #[test]
    fn density_tema_mengubah_layout_dan_font() {
        let theme = Theme::hutan_siang().with_density(Density::new(2.0, 1.5));
        let resolved = Button::filled("Simpan")
            .styled()
            .resolve(&theme, ComponentState::Enabled);
        assert_eq!(resolved.height, Some(80.0));
        assert_eq!(resolved.padding.left, 40.0);
        assert_eq!(resolved.shape.top_left, 40.0);
        assert_eq!(resolved.font_size, 14.0 * 2.0 * 1.5);
        assert_eq!(resolved.density, Density::new(2.0, 1.5));
    }

    #[test]
    fn density_per_komponen_menimpa_tema() {
        let theme = Theme::hutan_siang().with_density_factor(2.0);
        let resolved = Button::filled("Simpan")
            .styled()
            .density_factor(1.0)
            .font_scale(2.0)
            .resolve(&theme, ComponentState::Enabled);
        assert_eq!(resolved.height, Some(40.0));
        assert_eq!(resolved.font_size, 28.0);
    }

    #[test]
    fn font_scale_tema_hanya_mengubah_font() {
        let theme = Theme::hutan_siang().with_font_scale(1.3);
        let resolved = Chip::new("Tag")
            .styled()
            .resolve(&theme, ComponentState::Enabled);
        assert_eq!(resolved.height, Some(geometry::CHIP_HEIGHT));
        assert!((resolved.font_size - 13.0 * 1.3).abs() < 0.001);
    }

    #[test]
    fn seluruh_katalog_bisa_dioverride() {
        let theme = theme();
        let merah = Color::rgb(0xD4, 0x2B, 0x2B);
        macro_rules! cek {
            ($komponen:expr) => {{
                let resolved = $komponen
                    .styled()
                    .background(merah)
                    .shape(6.0)
                    .scale_xy(1.25, 0.75)
                    .resolve(&theme, ComponentState::Enabled);
                assert_eq!(resolved.background, merah);
                assert_eq!(resolved.shape.top_left, 6.0);
                assert_eq!(resolved.scale.scale_x, 1.25);
                assert_eq!(resolved.scale.scale_y, 0.75);
            }};
        }
        cek!(Label::new("x"));
        cek!(Icon::new("search"));
        cek!(Divider::horizontal());
        cek!(Avatar::new("Sari"));
        cek!(Chip::new("tag"));
        cek!(Button::filled("x"));
        cek!(IconButton::new("search"));
        cek!(Toggle::default());
        cek!(Checkbox::new("x"));
        cek!(Tooltip::new("tips"));
        cek!(Tab::new("a.rs"));
        cek!(TabBar::default());
        cek!(List::default());
        cek!(TreeNode::new("root"));
        cek!(Scrollbar::default());
        cek!(Menu::default());
        cek!(Popover::new("isi"));
        cek!(Modal::new("Judul", "Isi"));
        cek!(Notification::new("Judul", "Isi"));
        cek!(Banner::new("pesan"));
        cek!(Callout::new("catatan"));
        cek!(DataTable::default());
        cek!(TextField::new("cari"));
        cek!(ProgressBar::default());
        cek!(Spinner::default());
        cek!(Slider::default());
        cek!(RadioGroup::default());
        cek!(SegmentedControl::default());
        cek!(Breadcrumb::default());
        cek!(Pagination::default());
        cek!(Accordion::default());
        cek!(Splitter::default());
        cek!(Thumbnail::new("foto.png", "Foto"));
        cek!(MarkdownPreview::default());
        cek!(Facepile::default());
        cek!(ParticipantAvatar::new("Sari", 0));
        cek!(AgentPanel::default());
        cek!(KeybindingDisplay::single(
            [crate::collab::Modifier::Control],
            "s",
            crate::collab::Platform::Linux
        ));
        cek!(DiagnosticIndicator::default());
        cek!(GitStatusIndicator::new(
            "src/lib.rs",
            crate::collab::GitFileStatus::Modified
        ));
        cek!(Gutter::default());
        cek!(Minimap::new(100, 20));
        cek!(InlineDiagnostics::default());
        cek!(CompletionPopup::default());
        cek!(HoverPopup::default());
        cek!(FindReplaceBar::default());
        cek!(Badge::count(3));
        cek!(Fab::new("+"));
        cek!(ExtendedFab::new("Buat"));
        cek!(Card::new("j", "i"));
        cek!(NavigationBar::default());
        cek!(NavigationRail::default());
        cek!(NavigationDrawer::default());
        cek!(TopAppBar::new("Judul"));
        cek!(BottomAppBar::default());
        cek!(SearchBar::default());
        cek!(SearchView::default());
        cek!(Dialog::basic("Judul", "Isi"));
        cek!(BottomSheet::new("isi"));
        cek!(Snackbar::new("halo"));
        cek!(DatePicker::new(2026, 12));
        cek!(TimePicker::new(9, 30));
        cek!(Carousel::default());
        cek!(ProgressIndicator::linear(0.5));
        cek!(Select::new("Tema", vec![]));
        cek!(NumberInput::new("Jumlah", 1.0, 0.0, 10.0));
        cek!(ColorPicker::new("Aksen", Color::rgb(0x2E, 0x7D, 0x32)));
        cek!(RangeSlider::new("Harga", 1.0, 9.0, 0.0, 10.0));
        cek!(SplitButton::new(
            "Simpan",
            vec![crate::extra::MenuAction::new("Ekspor")]
        ));
        cek!(ButtonGroup::new(
            "Rata",
            vec![crate::extra::MenuAction::new("Kiri")]
        ));
        cek!(FabMenu::new(
            "Buat",
            vec![crate::extra::MenuAction::new("Berkas")]
        ));
        cek!(SideSheet::new("Detail", "Isi"));
    }

    #[test]
    fn komponen_sama_tampil_beda_karena_override() {
        let theme = theme();
        let biasa = Card {
            variant: CardVariant::Outlined,
            ..Card::new("Judul", "Isi")
        }
        .styled()
        .resolve(&theme, ComponentState::Enabled);
        let khusus = Card {
            variant: CardVariant::Outlined,
            ..Card::new("Judul", "Isi")
        }
        .styled()
        .background(Color::rgb(0x03, 0x75, 0xD2))
        .shape(28.0)
        .padding(32.0)
        .elevation(6.0)
        .scale(1.1)
        .resolve(&theme, ComponentState::Enabled);
        assert_ne!(biasa.background, khusus.background);
        assert_eq!(biasa.shape.top_left, geometry::CARD_RADIUS);
        assert_eq!(khusus.shape.top_left, 28.0);
        assert_eq!(khusus.padding.left, 32.0);
        assert!(khusus.has_shadow());
        assert_eq!(khusus.visual_height(100.0), 110.0);
    }

    #[test]
    fn styled_view_merender_override_dan_kosong() {
        let theme = theme();
        // Override kosong: jalur tanpa pembungkus.
        let biasa = Chip::new("Biasa").styled();
        let _biasa = biasa.view(&theme);
        // Override terisi: permukaan pembungkus diterapkan.
        let kustom = Chip::new("Kustom")
            .styled()
            .background(Color::rgb(0x7C, 0x3A, 0xED))
            .foreground(Color::rgb(0xFF, 0xFF, 0xFF))
            .shape(8.0)
            .padding(12.0)
            .width(160.0)
            .height(48.0)
            .elevation(4.0)
            .alpha(0.9);
        let _kustom = kustom.view(&theme);
        // Density override diteruskan ke tema komponen.
        let padat = Button::filled("Padat").styled().density_factor(1.25);
        let _padat = padat.view(&theme);
        // Komponen dari modul lain ikut ter-cover trait yang sama.
        let label = Label::new("Judul").styled().shape(6.0);
        let _label = label.view(&theme);
    }

    #[test]
    fn konteks_override_warna_teks_dan_ukuran_font() {
        let theme = theme();
        let ungu = Color::rgb(0x7C, 0x3A, 0xED);
        // Ukuran dasar Button 14sp dioverride ke 21sp: faktor 1,5.
        let style = StyleOverride::new().foreground(ungu).font_size(21.0);
        let context = RenderStyleContext::from_override(&style, &theme, Some(14.0));
        assert_eq!(context.foreground(), Some(ungu));
        assert_eq!(context.font_size(), Some(21.0));
        assert_eq!(context.font_scale_factor(), 1.5);
        // Teks dasar tepat mencapai ukuran override, teks turunan
        // diskalakan proporsional, warna eksplisit tertimpa.
        assert_eq!(context.apply_to_text(14.0, theme.foreground), (21.0, ungu));
        assert_eq!(context.apply_to_font_size(10.0), 15.0);
        assert_eq!(context.apply_to_color(theme.syntax.error), ungu);
    }

    #[test]
    fn konteks_warna_per_keadaan_jatuh_ke_enabled() {
        let theme = theme();
        let style = StyleOverride::new()
            .foreground(Color::rgb(1, 2, 3))
            .hover_foreground(Color::rgb(4, 5, 6))
            .disabled_foreground(Color::rgb(7, 8, 9));
        let context = RenderStyleContext::from_override(&style, &theme, Some(14.0));
        assert_eq!(context.foreground(), Some(Color::rgb(1, 2, 3)));
        assert_eq!(
            context.foreground_for(ComponentState::Hover),
            Some(Color::rgb(4, 5, 6))
        );
        assert_eq!(
            context.foreground_for(ComponentState::Disabled),
            Some(Color::rgb(7, 8, 9))
        );
        // Keadaan tanpa override khusus memakai warna enabled.
        assert_eq!(
            context.foreground_for(ComponentState::Pressed),
            Some(Color::rgb(1, 2, 3))
        );
    }

    #[test]
    fn konteks_alpha_dan_density_font_scale() {
        let theme = theme();
        // Alpha meredupkan warna bawaan maupun warna override.
        let style = StyleOverride::new().alpha(0.5);
        let context = RenderStyleContext::from_override(&style, &theme, Some(14.0));
        assert_eq!(context.apply_to_color(Color::rgb(10, 20, 30)).a, 128);
        assert_eq!(context.font_scale_factor(), 1.0);
        // Font-scale override adalah rasio terhadap tema: 2x font
        // tanpa mengubah ukuran dasar yang diminta.
        let style = StyleOverride::new().font_scale(2.0);
        let context = RenderStyleContext::from_override(&style, &theme, Some(14.0));
        assert_eq!(context.font_scale_factor(), 2.0);
        assert_eq!(context.apply_to_font_size(14.0), 28.0);
        // Tema yang sudah ber-font-scale tidak dihitung dua kali.
        let theme_besar = Theme::hutan_siang().with_font_scale(2.0);
        let context =
            RenderStyleContext::from_override(&StyleOverride::new(), &theme_besar, Some(14.0));
        assert_eq!(context.font_scale_factor(), 1.0);
        assert!(context.is_identity());
    }

    #[test]
    fn konteks_bersarang_bergabung_dan_dilepas() {
        let theme = theme();
        let luar = RenderStyleContext::from_override(
            &StyleOverride::new()
                .foreground(Color::rgb(1, 1, 1))
                .font_size(28.0),
            &theme,
            Some(14.0),
        );
        let dalam = RenderStyleContext::from_override(
            &StyleOverride::new().font_size(21.0),
            &theme,
            Some(14.0),
        );
        assert_eq!(current_render_context(), None);
        with_render_context(luar, || {
            let aktif = current_render_context().expect("konteks luar aktif");
            assert_eq!(aktif.font_scale_factor(), 2.0);
            with_render_context(dalam, || {
                let aktif = current_render_context().expect("konteks dalam aktif");
                // Faktor berkalian, warna luar tetap berlaku.
                assert_eq!(aktif.font_scale_factor(), 3.0);
                assert_eq!(aktif.foreground(), Some(Color::rgb(1, 1, 1)));
            });
            // Sesudah konteks dalam dilepas, luar utuh lagi.
            assert_eq!(
                current_render_context().map(|context| context.font_scale_factor()),
                Some(2.0)
            );
        });
        assert_eq!(current_render_context(), None);
    }

    #[test]
    fn scale_render_seragam_dan_xy_geometris() {
        assert_eq!(Scale::uniform(1.5).render_factor(), 1.5);
        assert_eq!(Scale::xy(2.0, 0.5).render_factor(), 1.0);
        assert!((Scale::xy(4.0, 1.0).render_factor() - 2.0).abs() < 0.001);
        // Transformasi dari pivot tengah: pivot tetap, sudut bergerak
        // sejauh faktor scale dari pivot, layout tidak berubah.
        let bounds = Rectangle::new(Point::new(10.0, 20.0), iced::Size::new(100.0, 40.0));
        let transformation = Scale::uniform(2.0).transformation(bounds);
        assert_eq!(
            Point::new(60.0, 40.0) * transformation,
            Point::new(60.0, 40.0)
        );
        assert_eq!(
            Point::new(10.0, 20.0) * transformation,
            Point::new(-40.0, 0.0)
        );
        // Pivot kiri-atas menahan sudut itu di tempatnya.
        let transformation =
            Scale::with_origin(2.0, TransformOrigin::TOP_START).transformation(bounds);
        assert_eq!(
            Point::new(10.0, 20.0) * transformation,
            Point::new(10.0, 20.0)
        );
    }

    #[test]
    fn styled_view_komponen_utama_menembus_teks_dan_scale() {
        let theme = theme();
        let putih = Color::rgb(0xFF, 0xFF, 0xFF);
        // Setiap komponen utama punya ukuran dasar untuk faktor font
        // dan menerima override warna/ukuran/scale saat view dibangun.
        macro_rules! cek {
            ($komponen:expr) => {{
                let komponen = $komponen;
                let base = komponen
                    .base_font_size(&theme)
                    .expect("komponen katalog punya ukuran font dasar");
                assert!(base > 0.0);
                let context = RenderStyleContext::from_override(
                    &StyleOverride::new().foreground(putih).font_size(base * 1.5),
                    &theme,
                    Some(base),
                );
                assert_eq!(context.apply_to_font_size(base), base * 1.5);
                assert_eq!(context.foreground(), Some(putih));
                let styled = komponen
                    .styled()
                    .foreground(putih)
                    .font_size(base * 1.5)
                    .scale(1.25);
                let _element = styled.view(&theme);
            }};
        }
        cek!(Button::filled("Simpan"));
        cek!(TextField::new("cari"));
        cek!(Chip::new("tag"));
        cek!(TabBar::default());
        cek!(Card::new("Judul", "Isi"));
        cek!(List::default());
        cek!(Menu::default());
        cek!(Dialog::basic("Judul", "Isi"));
        // Tiga komponen yang sebelumnya belum punya ComponentStyle
        // kini ikut bisa dioverride dan di-view lewat Styled.
        let utas = AgentThread::new("utas-1", "Judul")
            .styled()
            .foreground(putih)
            .scale(1.1);
        let _utas = utas.view(&theme);
        let ringkasan = DiagnosticSummary {
            errors: 1,
            warnings: 2,
            infos: 0,
            hints: 0,
        }
        .styled()
        .font_size(18.0);
        let _ringkasan = ringkasan.view(&theme);
        let grafik = GitLogGraph::new(&[]).styled().scale(0.9);
        let _grafik = grafik.view(&theme);
    }

    #[test]
    fn view_with_style_memasang_konteks_tanpa_mengubah_api_lama() {
        let theme = theme();
        let label = Label::new("Judul");
        let _biasa = label.view(&theme);
        let context = RenderStyleContext::from_override(
            &StyleOverride::new()
                .foreground(Color::rgb(0xD4, 0x2B, 0x2B))
                .font_size(26.0),
            &theme,
            label.base_font_size(&theme),
        );
        let _kustom = label.view_with_style(&theme, context);
        // Konteks tidak bocor keluar pembangunan view.
        assert_eq!(current_render_context(), None);
    }

    #[test]
    fn styled_deref_ke_komponen() {
        let mut tombol = Button::filled("Simpan").styled().scale(1.2);
        assert_eq!(tombol.label, "Simpan");
        tombol.label = "Ubah".into();
        assert_eq!(tombol.into_inner().label, "Ubah");
        let label = Label {
            size: Size::Large,
            tone: Tone::Accent,
            ..Label::new("Judul")
        }
        .styled()
        .font_size(20.0);
        assert_eq!(label.text, "Judul");
    }
}
