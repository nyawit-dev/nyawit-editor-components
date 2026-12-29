//! Katalog komponen UI Nyawit, implementasi clean-room sendiri di atas
//! **iced** secara native, tanpa adapter.
//!
//! Setiap komponen menyimpan state dan logika interaksinya (mis. navigasi
//! menu, pengurutan tabel, inisial avatar) sekaligus menggambar dirinya
//! sendiri lewat metode `view(&self, theme)` yang mengembalikan
//! `iced::Element<'_, ComponentEvent>` bertema Hutan. Aplikasi iced
//! tinggal menaruh element itu di layout-nya dan memetakan
//! [`ComponentEvent`] ke pesan aplikasinya dengan `Element::map`.

#![allow(missing_docs)]

use nyawit_editor_theme::{Color, Theme};

use crate::general::Key;

pub mod accessibility;
pub mod collab;
pub mod editor_advanced;
pub mod examples;
pub mod extra;
pub mod fonts;
pub mod general;
pub mod git_graph;
pub mod material3;
pub mod motion;
pub mod native;
pub mod style;

pub use extra::{
    Accessible, AccessibleRole, ButtonGroup, ColorPicker, DropDown, FabMenu, FocusOrder, Hsv,
    MenuAction, NumberInput, RangeSlider, RangeThumb, Select, SelectOption, Semantics, SheetSide,
    SideSheet, SplitButton, VirtualWindow,
};
pub use motion::{Easing, Interaction, Ripple, Tween};
pub use native::ComponentEvent;
pub use nyawit_editor_theme::FontChoice;
pub use style::{
    current_render_context, with_render_context, ComponentColors, ComponentState, ComponentStyle,
    ComponentView, CornerRadius, Density, Padding, RenderStyleContext, ResolvedStyle, Scale,
    StateColors, StyleExt, StyleOverride, Styled, TransformOrigin,
};

/// Ukuran standar komponen interaktif.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Size {
    Small,
    #[default]
    Medium,
    Large,
}

impl Size {
    /// Tinggi komponen dalam piksel logis.
    pub const fn height(self) -> f32 {
        match self {
            Size::Small => 22.0,
            Size::Medium => 28.0,
            Size::Large => 34.0,
        }
    }

    /// Padding horizontal dalam piksel logis.
    pub const fn padding_x(self) -> f32 {
        match self {
            Size::Small => 6.0,
            Size::Medium => 10.0,
            Size::Large => 14.0,
        }
    }

    /// Ukuran font dalam piksel logis.
    pub const fn font_size(self) -> f32 {
        match self {
            Size::Small => 11.0,
            Size::Medium => 13.0,
            Size::Large => 15.0,
        }
    }
}

/// Nada semantik komponen, dipetakan ke warna tema Hutan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tone {
    #[default]
    Neutral,
    Accent,
    Success,
    Warning,
    Danger,
}

impl Tone {
    /// Warna nada ini pada tema yang diberikan.
    pub fn color(self, theme: &Theme) -> Color {
        match self {
            Tone::Neutral => theme.foreground,
            Tone::Accent => theme.accent,
            Tone::Success => theme.syntax.string,
            Tone::Warning => theme.syntax.number,
            Tone::Danger => theme.syntax.error,
        }
    }
}

/// Teks label statis.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Label {
    pub text: String,
    pub size: Size,
    pub tone: Tone,
    pub muted: bool,
}

impl Label {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            size: Size::default(),
            tone: Tone::default(),
            muted: false,
        }
    }
}

/// Ikon bernama; `view` menggambar glif teks untuk nama tersebut.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Icon {
    pub name: String,
    pub size: Size,
}

impl Icon {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            size: Size::default(),
        }
    }
}

/// Garis pemisah horizontal atau vertikal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Divider {
    pub vertical: bool,
}

impl Divider {
    pub const fn horizontal() -> Self {
        Self { vertical: false }
    }

    pub const fn vertical() -> Self {
        Self { vertical: true }
    }
}

/// Avatar pengguna; `view` menggambar inisialnya dalam lingkaran.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Avatar {
    pub name: String,
}

impl Avatar {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into() }
    }

    /// Inisial dari kata pertama dan kata terakhir nama, huruf besar.
    /// Nama kosong menghasilkan `"?"`.
    pub fn initials(&self) -> String {
        let mut words = self.name.split_whitespace();
        let first = words.next().and_then(|word| word.chars().next());
        let last = words.last().and_then(|word| word.chars().next());
        match (first, last) {
            (Some(first), Some(last)) => {
                let mut initials = String::new();
                initials.extend(first.to_uppercase());
                initials.extend(last.to_uppercase());
                initials
            }
            (Some(first), None) => first.to_uppercase().collect(),
            _ => "?".to_string(),
        }
    }
}

/// Label kecil berbentuk pil, mis. untuk tag atau filter aktif.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chip {
    pub label: String,
    pub tone: Tone,
    pub removable: bool,
}

impl Chip {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            tone: Tone::default(),
            removable: false,
        }
    }
}

/// Varian visual tombol pill (referensi desain SVG pengguna).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ButtonVariant {
    /// Terisi warna primer tema, teks `on_primary`.
    #[default]
    Filled,
    /// Permukaan terang `surface_variant`, teks primer, bayangan lembut.
    Surface,
    /// Latar `primary_container`, teks `on_primary_container`.
    Tonal,
    /// Tanpa latar, border 1px, teks primer.
    Outlined,
}

/// Keadaan interaksi tombol untuk resolusi gaya.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ButtonState {
    #[default]
    Normal,
    Hover,
    Pressed,
    Disabled,
}

/// Gaya tombol teresolusi dari tema: warna, geometri pill, dan bayangan.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ButtonStyle {
    pub background: Color,
    pub foreground: Color,
    pub height: f32,
    pub radius: f32,
    pub padding_x: f32,
    pub font_size: f32,
    pub shadow: bool,
    pub border: Option<Color>,
}

/// Tombol teks berbentuk pill (radius penuh, tinggi 36/40/44).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Button {
    pub label: String,
    pub variant: ButtonVariant,
    pub leading_icon: Option<String>,
    pub tone: Tone,
    pub size: Size,
    pub disabled: bool,
    pub loading: bool,
}

impl Button {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            variant: ButtonVariant::default(),
            leading_icon: None,
            tone: Tone::default(),
            size: Size::default(),
            disabled: false,
            loading: false,
        }
    }

    pub fn filled(label: impl Into<String>) -> Self {
        Self::new(label)
    }

    pub fn surface(label: impl Into<String>) -> Self {
        Self {
            variant: ButtonVariant::Surface,
            ..Self::new(label)
        }
    }

    pub fn tonal(label: impl Into<String>) -> Self {
        Self {
            variant: ButtonVariant::Tonal,
            ..Self::new(label)
        }
    }

    pub fn with_leading_icon(mut self, icon: impl Into<String>) -> Self {
        self.leading_icon = Some(icon.into());
        self
    }

    pub fn disabled(mut self) -> Self {
        self.disabled = true;
        self
    }

    /// Apakah tombol bisa ditekan saat ini.
    pub const fn is_enabled(&self) -> bool {
        !self.disabled && !self.loading
    }

    /// Tinggi pill: Small 36, Medium 40, Large 44 (referensi 40-44).
    pub const fn height(&self) -> f32 {
        match self.size {
            Size::Small => 36.0,
            Size::Medium => 40.0,
            Size::Large => 44.0,
        }
    }

    /// Radius penuh setengah tinggi.
    pub const fn radius(&self) -> f32 {
        self.height() / 2.0
    }

    /// Resolusi warna/geometri dari token tema Hutan untuk satu keadaan.
    /// Nonaktif: latar foreground 12% alfa, teks foreground 38% alfa.
    pub fn style(&self, theme: &Theme, state: ButtonState) -> ButtonStyle {
        let height = self.height();
        let base = ButtonStyle {
            background: theme.primary,
            foreground: theme.on_primary,
            height,
            radius: height / 2.0,
            padding_x: match self.size {
                Size::Small => 16.0,
                Size::Medium => 20.0,
                Size::Large => 24.0,
            },
            font_size: match self.size {
                Size::Small => 13.0,
                Size::Medium => 14.0,
                Size::Large => 15.0,
            },
            shadow: false,
            border: None,
        };
        if !self.is_enabled() || state == ButtonState::Disabled {
            return ButtonStyle {
                background: if self.variant == ButtonVariant::Outlined {
                    theme.background.with_alpha(0)
                } else {
                    theme.foreground.with_alpha(31)
                },
                foreground: theme.foreground.with_alpha(97),
                shadow: false,
                border: (self.variant == ButtonVariant::Outlined)
                    .then(|| theme.foreground.with_alpha(31)),
                ..base
            };
        }
        // Nada non-netral mewarnai pill seperti katalog lama (Hapus merah,
        // Simpan hijau aksen); netral memakai token primer referensi.
        let tone_color = match self.tone {
            Tone::Neutral => theme.primary,
            tone => tone.color(theme),
        };
        let (background, foreground, shadow, border) = match self.variant {
            ButtonVariant::Filled => (
                tone_color,
                if self.tone == Tone::Neutral {
                    theme.on_primary
                } else if theme.is_dark {
                    theme.background
                } else {
                    Color::rgb(0xFF, 0xFF, 0xFF)
                },
                false,
                None,
            ),
            ButtonVariant::Surface => (
                theme.surface_variant,
                if self.tone == Tone::Neutral {
                    theme.foreground
                } else {
                    tone_color
                },
                true,
                None,
            ),
            ButtonVariant::Tonal => (
                if self.tone == Tone::Neutral {
                    theme.primary_container
                } else {
                    theme.background.blend(tone_color, 0.28)
                },
                if self.tone == Tone::Neutral {
                    theme.on_primary_container
                } else {
                    tone_color
                },
                false,
                None,
            ),
            ButtonVariant::Outlined => (
                theme.background.with_alpha(0),
                tone_color,
                false,
                Some(theme.foreground),
            ),
        };
        let background = match state {
            ButtonState::Normal | ButtonState::Disabled => background,
            ButtonState::Hover if background.a == 0 => theme.foreground.with_alpha(20),
            ButtonState::Pressed if background.a == 0 => theme.foreground.with_alpha(36),
            ButtonState::Hover => background.blend(theme.foreground, 0.08),
            ButtonState::Pressed => background.blend(theme.foreground, 0.14),
        };
        ButtonStyle {
            background,
            foreground,
            shadow: shadow && state != ButtonState::Pressed,
            border,
            ..base
        }
    }
}

impl Button {
    /// Enter/Space menekan tombol yang aktif; `true` bila tekanan
    /// diterima aplikasi (tombol tidak punya state berubah sendiri,
    /// aplikasi menindaklanjuti seperti `ComponentEvent::Pressed`).
    pub fn handle_key(&mut self, key: Key) -> bool {
        self.is_enabled() && matches!(key, Key::Enter | Key::Space)
    }
}

/// Tombol yang hanya berisi ikon, dengan tooltip opsional.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IconButton {
    pub icon: String,
    pub tooltip: Option<String>,
    pub size: Size,
    pub disabled: bool,
}

impl IconButton {
    pub fn new(icon: impl Into<String>) -> Self {
        Self {
            icon: icon.into(),
            tooltip: None,
            size: Size::default(),
            disabled: false,
        }
    }
}

impl IconButton {
    /// Enter/Space menekan tombol ikon yang aktif.
    pub fn handle_key(&mut self, key: Key) -> bool {
        !self.disabled && matches!(key, Key::Enter | Key::Space)
    }
}

/// Saklar on/off. Juga dikenal sebagai `Switch` di katalog.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Toggle {
    pub on: bool,
    pub disabled: bool,
}

impl Toggle {
    /// Balik keadaan saklar; mengembalikan keadaan sesudahnya.
    /// Saklar nonaktif tidak berubah.
    pub fn flip(&mut self) -> bool {
        if !self.disabled {
            self.on = !self.on;
        }
        self.on
    }

    /// Enter/Space membalik saklar; nonaktif menolak.
    pub fn handle_key(&mut self, key: Key) -> bool {
        if self.disabled || !matches!(key, Key::Enter | Key::Space) {
            return false;
        }
        self.flip();
        true
    }
}

/// Nama katalog untuk [`Toggle`].
pub type Switch = Toggle;

/// Kotak centang, mendukung keadaan tak tentu (indeterminate).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Checkbox {
    pub checked: bool,
    pub indeterminate: bool,
    pub disabled: bool,
    pub label: Option<String>,
}

impl Checkbox {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: Some(label.into()),
            ..Self::default()
        }
    }

    /// Balik centang dan bersihkan keadaan tak tentu;
    /// mengembalikan keadaan centang sesudahnya.
    pub fn toggle(&mut self) -> bool {
        if !self.disabled {
            self.checked = !self.checked;
            self.indeterminate = false;
        }
        self.checked
    }

    /// Tetapkan keadaan tak tentu (indeterminate); diabaikan bila nonaktif.
    pub fn set_indeterminate(&mut self) {
        if !self.disabled {
            self.checked = false;
            self.indeterminate = true;
        }
    }

    /// Enter/Space membalik centang; nonaktif menolak.
    pub fn handle_key(&mut self, key: Key) -> bool {
        if self.disabled || !matches!(key, Key::Enter | Key::Space) {
            return false;
        }
        self.toggle();
        true
    }
}

/// Petunjuk kecil yang muncul saat komponen disorot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tooltip {
    pub text: String,
    pub delay_ms: u32,
}

impl Tooltip {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            delay_ms: 500,
        }
    }
}

/// Satu tab dokumen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tab {
    pub title: String,
    pub dirty: bool,
    pub closable: bool,
}

impl Tab {
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            dirty: false,
            closable: true,
        }
    }
}

/// Deretan tab beserta tab aktifnya.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TabBar {
    pub tabs: Vec<Tab>,
    pub active: usize,
}

impl TabBar {
    /// Tab yang sedang aktif, bila ada.
    pub fn active_tab(&self) -> Option<&Tab> {
        self.tabs.get(self.active)
    }

    /// Jadikan tab pada indeks `index` aktif; `false` bila di luar jangkauan.
    pub fn activate(&mut self, index: usize) -> bool {
        if index < self.tabs.len() {
            self.active = index;
            true
        } else {
            false
        }
    }

    /// Tutup tab pada indeks `index`. Tab yang tidak `closable` menolak
    /// ditutup. Indeks aktif digeser agar tetap menunjuk tab yang masuk akal.
    pub fn close(&mut self, index: usize) -> bool {
        let Some(tab) = self.tabs.get(index) else {
            return false;
        };
        if !tab.closable {
            return false;
        }
        self.tabs.remove(index);
        if self.tabs.is_empty() {
            self.active = 0;
        } else if index < self.active || self.active >= self.tabs.len() {
            self.active = self.active.saturating_sub(1).min(self.tabs.len() - 1);
        }
        true
    }

    /// Tambahkan tab baru dan langsung aktifkan; mengembalikan indeksnya.
    pub fn add(&mut self, tab: Tab) -> usize {
        self.tabs.push(tab);
        self.active = self.tabs.len() - 1;
        self.active
    }

    /// Tangani keyboard: Right/Left berpindah tab, Home/End ke
    /// tab pertama/terakhir.
    pub fn handle_key(&mut self, key: crate::general::Key) -> bool {
        use crate::general::Key;
        if self.tabs.is_empty() {
            return false;
        }
        match key {
            Key::Right | Key::Down => {
                self.activate_next();
                true
            }
            Key::Left | Key::Up => {
                self.activate_previous();
                true
            }
            Key::Home => self.activate(0),
            Key::End => self.activate(self.tabs.len() - 1),
            _ => false,
        }
    }

    /// Pindah ke tab berikutnya, berputar ke awal.
    pub fn activate_next(&mut self) -> usize {
        if !self.tabs.is_empty() {
            self.active = (self.active.min(self.tabs.len() - 1) + 1) % self.tabs.len();
        }
        self.active
    }

    /// Pindah ke tab sebelumnya, berputar ke akhir.
    pub fn activate_previous(&mut self) -> usize {
        if !self.tabs.is_empty() {
            self.active = if self.active == 0 || self.active >= self.tabs.len() {
                self.tabs.len() - 1
            } else {
                self.active - 1
            };
        }
        self.active
    }
}

/// Satu baris daftar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListItem {
    pub label: String,
    pub detail: Option<String>,
    pub disabled: bool,
    pub selected: bool,
}

impl ListItem {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            detail: None,
            disabled: false,
            selected: false,
        }
    }
}

/// Daftar baris dengan sorotan yang bisa digerakkan keyboard.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct List {
    pub items: Vec<ListItem>,
    pub highlighted: Option<usize>,
}

impl List {
    /// Geser sorotan ke baris aktif berikutnya, melewati yang nonaktif
    /// dan berputar ke awal. Mengembalikan indeks sorotan baru.
    pub fn highlight_next(&mut self) -> Option<usize> {
        self.step(1)
    }

    /// Geser sorotan ke baris aktif sebelumnya, melewati yang nonaktif
    /// dan berputar ke akhir. Mengembalikan indeks sorotan baru.
    pub fn highlight_previous(&mut self) -> Option<usize> {
        self.step(-1)
    }

    /// Pilih baris pada indeks `index` (sekaligus menyorotnya).
    /// `false` bila di luar jangkauan atau nonaktif.
    pub fn select(&mut self, index: usize) -> bool {
        match self.items.get(index) {
            Some(item) if !item.disabled => {
                for (i, entry) in self.items.iter_mut().enumerate() {
                    entry.selected = i == index;
                }
                self.highlighted = Some(index);
                true
            }
            _ => false,
        }
    }

    /// Pilih baris yang sedang disorot.
    pub fn select_highlighted(&mut self) -> Option<usize> {
        let index = self.highlighted?;
        self.select(index).then_some(index)
    }

    /// Tangani keyboard: Down/Up menggeser sorotan (melewati
    /// nonaktif), Home/End ke ujung, PageUp/PageDown melompat lima
    /// baris, Enter/Space memilih sorotan, Escape membersihkan
    /// sorotan. `true` bila tombol ditangani.
    pub fn handle_key(&mut self, key: crate::general::Key) -> bool {
        use crate::general::Key;
        match key {
            Key::Down => self.highlight_next().is_some(),
            Key::Up => self.highlight_previous().is_some(),
            Key::Home => {
                self.highlighted = self.items.iter().position(|item| !item.disabled);
                self.highlighted.is_some()
            }
            Key::End => {
                self.highlighted = self.items.iter().rposition(|item| !item.disabled);
                self.highlighted.is_some()
            }
            Key::PageDown => {
                let mut moved = false;
                for _ in 0..5 {
                    moved |= self.highlight_next().is_some();
                }
                moved
            }
            Key::PageUp => {
                let mut moved = false;
                for _ in 0..5 {
                    moved |= self.highlight_previous().is_some();
                }
                moved
            }
            Key::Enter | Key::Space => self.select_highlighted().is_some(),
            Key::Escape => {
                let had = self.highlighted.is_some();
                self.highlighted = None;
                had
            }
            _ => false,
        }
    }

    fn step(&mut self, delta: isize) -> Option<usize> {
        let len = self.items.len();
        if len == 0 || self.items.iter().all(|item| item.disabled) {
            self.highlighted = None;
            return None;
        }
        let mut index = match self.highlighted {
            Some(current) => (current % len) as isize,
            None if delta > 0 => -1,
            None => len as isize,
        };
        loop {
            index = (index + delta).rem_euclid(len as isize);
            if !self.items[index as usize].disabled {
                break;
            }
        }
        self.highlighted = Some(index as usize);
        self.highlighted
    }
}

/// Satu simpul pohon (mis. berkas/folder di penjelajah proyek).
/// Juga dikenal sebagai `TreeView` di katalog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeNode {
    pub label: String,
    pub expanded: bool,
    pub children: Vec<TreeNode>,
}

impl TreeNode {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            expanded: false,
            children: Vec::new(),
        }
    }

    /// Jumlah baris yang terlihat dari simpul ini, termasuk dirinya;
    /// anak hanya dihitung bila simpul sedang terbuka.
    pub fn visible_count(&self) -> usize {
        if self.expanded {
            1 + self
                .children
                .iter()
                .map(TreeNode::visible_count)
                .sum::<usize>()
        } else {
            1
        }
    }

    /// Label semua baris yang terlihat, urut dari atas ke bawah,
    /// beserta kedalamannya (0 untuk simpul ini).
    pub fn visible_rows(&self) -> Vec<(usize, &str)> {
        let mut rows = Vec::new();
        self.collect_rows(0, &mut rows);
        rows
    }

    /// Jalur lengkap semua baris yang terlihat (label dipisah `/`),
    /// urut dari atas ke bawah. Berbeda dari [`TreeNode::visible_rows`],
    /// jalur tetap unik walau label daun yang sama muncul di beberapa
    /// folder (mis. dua `lib.rs`), sehingga cocok sebagai identitas
    /// peristiwa klik.
    pub fn visible_paths(&self) -> Vec<String> {
        let mut paths = Vec::new();
        self.collect_paths(&self.label, &mut paths);
        paths
    }

    fn collect_paths(&self, prefix: &str, paths: &mut Vec<String>) {
        paths.push(prefix.to_owned());
        if self.expanded {
            for child in &self.children {
                child.collect_paths(&format!("{prefix}/{}", child.label), paths);
            }
        }
    }

    fn collect_rows<'a>(&'a self, depth: usize, rows: &mut Vec<(usize, &'a str)>) {
        rows.push((depth, self.label.as_str()));
        if self.expanded {
            for child in &self.children {
                child.collect_rows(depth + 1, rows);
            }
        }
    }

    /// Buka/tutup simpul; mengembalikan keadaan sesudahnya.
    pub fn toggle_expanded(&mut self) -> bool {
        self.expanded = !self.expanded;
        self.expanded
    }

    /// Keyboard simpul akar: Right membuka, Left menutup,
    /// Enter/Space membalik. Simpul tanpa anak menolak.
    pub fn handle_key(&mut self, key: Key) -> bool {
        if self.children.is_empty() {
            return false;
        }
        match key {
            Key::Right if !self.expanded => {
                self.expanded = true;
                true
            }
            Key::Left if self.expanded => {
                self.expanded = false;
                true
            }
            Key::Enter | Key::Space => {
                self.toggle_expanded();
                true
            }
            _ => false,
        }
    }

    /// Daftar simpul terlihat beserta kedalamannya (0 untuk simpul ini),
    /// sehingga `view` dapat mengetahui apakah tiap baris punya anak dan
    /// sedang terbuka.
    pub fn visible_entries(&self) -> Vec<(usize, &TreeNode)> {
        let mut entries = Vec::new();
        self.collect_entries(0, &mut entries);
        entries
    }

    /// Baris terlihat pada rentang `start..end` saja, sebagai
    /// `(indeks_terlihat, kedalaman, simpul, jalur)`, untuk
    /// virtualisasi: subpohon yang seluruhnya di luar rentang
    /// dilewati memakai [`TreeNode::visible_count`], jadi pohon
    /// ribuan simpul tidak mengumpulkan semua barisnya.
    pub fn visible_window(
        &self,
        start: usize,
        end: usize,
    ) -> Vec<(usize, usize, &TreeNode, String)> {
        let mut rows = Vec::new();
        let mut counter = 0usize;
        self.collect_window(0, &self.label, start, end, &mut counter, &mut rows);
        rows
    }

    fn collect_window<'a>(
        &'a self,
        depth: usize,
        path: &str,
        start: usize,
        end: usize,
        counter: &mut usize,
        rows: &mut Vec<(usize, usize, &'a TreeNode, String)>,
    ) {
        let count = self.visible_count();
        if *counter + count <= start || *counter >= end {
            *counter += count;
            return;
        }
        let index = *counter;
        *counter += 1;
        if index >= start && index < end {
            rows.push((index, depth, self, path.to_owned()));
        }
        if self.expanded {
            for child in &self.children {
                child.collect_window(
                    depth + 1,
                    &format!("{path}/{}", child.label),
                    start,
                    end,
                    counter,
                    rows,
                );
            }
        }
    }

    fn collect_entries<'a>(&'a self, depth: usize, entries: &mut Vec<(usize, &'a TreeNode)>) {
        entries.push((depth, self));
        if self.expanded {
            for child in &self.children {
                child.collect_entries(depth + 1, entries);
            }
        }
    }

    /// Buka/tutup simpul pada indeks baris terlihat `visible_index`.
    /// Mengembalikan `None` bila indeks di luar jangkauan atau simpul
    /// adalah daun (tidak punya anak).
    pub fn toggle_visible_at(&mut self, visible_index: usize) -> Option<bool> {
        let mut remaining = visible_index;
        match self.toggle_visible_recursive(&mut remaining) {
            std::ops::ControlFlow::Break(result) => result,
            std::ops::ControlFlow::Continue(()) => None,
        }
    }

    fn toggle_visible_recursive(
        &mut self,
        remaining: &mut usize,
    ) -> std::ops::ControlFlow<Option<bool>> {
        if *remaining == 0 {
            let toggled = (!self.children.is_empty()).then(|| self.toggle_expanded());
            return std::ops::ControlFlow::Break(toggled);
        }
        *remaining -= 1;
        if self.expanded {
            for child in &mut self.children {
                child.toggle_visible_recursive(remaining)?;
            }
        }
        std::ops::ControlFlow::Continue(())
    }
}

/// Nama katalog untuk [`TreeNode`].
pub type TreeView = TreeNode;

/// Batang gulir: posisi dan proporsi viewport terhadap seluruh isi.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Scrollbar {
    /// Posisi gulir ternormalisasi, 0.0 (awal) sampai 1.0 (akhir).
    pub position: f32,
    /// Fraksi isi yang terlihat di viewport, 0.0 sampai 1.0.
    pub viewport_ratio: f32,
    pub visible: bool,
}

impl Default for Scrollbar {
    fn default() -> Self {
        Self {
            position: 0.0,
            viewport_ratio: 1.0,
            visible: true,
        }
    }
}

impl Scrollbar {
    /// Panjang thumb untuk jalur (track) sepanjang `track` piksel logis.
    pub fn thumb_size(&self, track: f32) -> f32 {
        track * self.viewport_ratio.clamp(0.0, 1.0)
    }

    /// Jarak thumb dari awal jalur sepanjang `track` piksel logis.
    pub fn thumb_offset(&self, track: f32) -> f32 {
        let travel = (track - self.thumb_size(track)).max(0.0);
        travel * self.position.clamp(0.0, 1.0)
    }

    /// Apakah isi lebih besar dari viewport sehingga perlu digulir.
    pub fn is_scrollable(&self) -> bool {
        self.viewport_ratio < 1.0
    }

    /// Tetapkan posisi gulir ternormalisasi (dijepit ke 0.0..=1.0).
    pub fn set_position(&mut self, position: f32) -> f32 {
        if position.is_finite() {
            self.position = position.clamp(0.0, 1.0);
        }
        self.position
    }

    /// Geser posisi gulir sebesar `delta` (dijepit ke 0.0..=1.0).
    pub fn scroll_by(&mut self, delta: f32) -> f32 {
        if delta.is_finite() {
            self.set_position(self.position + delta);
        }
        self.position
    }

    /// Keyboard gulir: panah selangkah kecil, PageUp/PageDown
    /// sehalaman viewport, Home/End ke ujung. Tersembunyi atau
    /// tidak bisa digulir menolak.
    pub fn handle_key(&mut self, key: Key) -> bool {
        if !self.visible || !self.is_scrollable() {
            return false;
        }
        let page = self.viewport_ratio.clamp(0.05, 1.0);
        match key {
            Key::Down | Key::Right => {
                self.scroll_by(0.05);
                true
            }
            Key::Up | Key::Left => {
                self.scroll_by(-0.05);
                true
            }
            Key::PageDown => {
                self.scroll_by(page);
                true
            }
            Key::PageUp => {
                self.scroll_by(-page);
                true
            }
            Key::Home => {
                self.set_position(0.0);
                true
            }
            Key::End => {
                self.set_position(1.0);
                true
            }
            _ => false,
        }
    }
}

/// Satu entri menu; bisa berupa pemisah (separator).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuItem {
    pub label: String,
    pub shortcut: Option<String>,
    pub disabled: bool,
    pub separator: bool,
    pub checked: Option<bool>,
}

impl MenuItem {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            shortcut: None,
            disabled: false,
            separator: false,
            checked: None,
        }
    }

    /// Entri pemisah antar kelompok menu.
    pub fn separator() -> Self {
        Self {
            label: String::new(),
            shortcut: None,
            disabled: true,
            separator: true,
            checked: None,
        }
    }

    /// Apakah entri ini bisa disorot/dipilih.
    pub const fn is_selectable(&self) -> bool {
        !self.separator && !self.disabled
    }
}

/// Menu melayang dengan sorotan keyboard. Juga dipakai sebagai
/// `Dropdown` dan `ContextMenu` di katalog.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Menu {
    pub items: Vec<MenuItem>,
    pub open: bool,
    pub highlighted: usize,
}

impl Menu {
    /// Tampilkan menu, menyorot entri pertama yang bisa dipilih.
    pub fn show(&mut self) {
        self.open = true;
        if let Some(first) = self.items.iter().position(MenuItem::is_selectable) {
            self.highlighted = first;
        }
    }

    /// Sembunyikan menu.
    pub fn dismiss(&mut self) {
        self.open = false;
    }

    /// Entri yang sedang disorot, bila ada.
    pub fn highlighted_item(&self) -> Option<&MenuItem> {
        self.items.get(self.highlighted)
    }

    /// Geser sorotan ke entri berikutnya yang bisa dipilih,
    /// melewati pemisah/nonaktif dan berputar ke awal.
    pub fn next(&mut self) {
        self.step(1);
    }

    /// Geser sorotan ke entri sebelumnya yang bisa dipilih,
    /// melewati pemisah/nonaktif dan berputar ke akhir.
    pub fn previous(&mut self) {
        self.step(-1);
    }

    /// Tangani keyboard saat menu terbuka: Down/Up menggeser
    /// sorotan, Home/End ke ujung, Escape menutup menu.
    /// Enter/Space tidak memilih di sini (aplikasi membaca
    /// `highlighted` lalu menutup), tetapi dilaporkan tertangani
    /// agar tidak tembus ke komponen di belakangnya.
    pub fn handle_key(&mut self, key: crate::general::Key) -> bool {
        use crate::general::Key;
        if !self.open {
            return false;
        }
        match key {
            Key::Down => {
                self.next();
                true
            }
            Key::Up => {
                self.previous();
                true
            }
            Key::Home => {
                if let Some(first) = self.items.iter().position(MenuItem::is_selectable) {
                    self.highlighted = first;
                }
                true
            }
            Key::End => {
                if let Some(last) = self.items.iter().rposition(MenuItem::is_selectable) {
                    self.highlighted = last;
                }
                true
            }
            Key::Enter | Key::Space => self.highlighted_item().is_some_and(MenuItem::is_selectable),
            Key::Escape => {
                self.dismiss();
                true
            }
            _ => false,
        }
    }

    fn step(&mut self, delta: isize) {
        let len = self.items.len();
        if len == 0 || !self.items.iter().any(MenuItem::is_selectable) {
            return;
        }
        let mut index = self.highlighted as isize;
        loop {
            index = (index + delta).rem_euclid(len as isize);
            if self.items[index as usize].is_selectable() {
                break;
            }
        }
        self.highlighted = index as usize;
    }
}

/// Nama katalog untuk [`Menu`] aksi sementara yang dibuka dari tombol.
///
/// Berbeda dari [`crate::extra::DropDown`] (alias [`crate::extra::Select`])
/// yang merupakan kontrol input pilihan nilai (dropdown terpadu dengan
/// pemicu dan nilai terpilih).
pub type Dropdown = Menu;

/// Nama katalog untuk [`Menu`] yang dibuka dari klik kanan.
pub type ContextMenu = Menu;

/// Panel kecil melayang yang menempel pada pemicunya.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Popover {
    pub title: Option<String>,
    pub body: String,
    pub open: bool,
}

impl Popover {
    pub fn new(body: impl Into<String>) -> Self {
        Self {
            title: None,
            body: body.into(),
            open: false,
        }
    }

    /// Tangani keyboard: Escape menutup popover yang terbuka.
    pub fn handle_key(&mut self, key: crate::general::Key) -> bool {
        match key {
            crate::general::Key::Escape if self.open => {
                self.open = false;
                true
            }
            _ => false,
        }
    }
}

/// Dialog modal yang memblokir interaksi di belakangnya.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Modal {
    pub title: String,
    pub body: String,
    pub dismissible: bool,
    pub open: bool,
}

impl Modal {
    pub fn new(title: impl Into<String>, body: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            body: body.into(),
            dismissible: true,
            open: true,
        }
    }

    /// Tutup dialog; modal yang tidak `dismissible` menolak dan
    /// mengembalikan `false`.
    pub fn dismiss(&mut self) -> bool {
        if self.dismissible {
            self.open = false;
            true
        } else {
            false
        }
    }

    /// Tangani keyboard: Escape menutup dialog yang bisa ditutup.
    pub fn handle_key(&mut self, key: crate::general::Key) -> bool {
        match key {
            crate::general::Key::Escape if self.open => self.dismiss(),
            _ => false,
        }
    }
}

/// Pemberitahuan sesaat (toast).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notification {
    pub title: String,
    pub body: String,
    pub tone: Tone,
    pub timeout_ms: Option<u32>,
}

impl Notification {
    pub fn new(title: impl Into<String>, body: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            body: body.into(),
            tone: Tone::default(),
            timeout_ms: Some(5_000),
        }
    }
}

/// Spanduk pemberitahuan yang menetap sampai ditutup.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Banner {
    pub message: String,
    pub tone: Tone,
    pub dismissible: bool,
    pub dismissed: bool,
}

impl Banner {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            tone: Tone::default(),
            dismissible: true,
            dismissed: false,
        }
    }

    /// Tutup spanduk; mengembalikan apakah spanduk benar-benar tertutup.
    pub fn dismiss(&mut self) -> bool {
        if self.dismissible {
            self.dismissed = true;
            true
        } else {
            false
        }
    }

    /// Escape menutup spanduk yang bisa ditutup dan belum tertutup.
    pub fn handle_key(&mut self, key: Key) -> bool {
        key == Key::Escape && !self.dismissed && self.dismiss()
    }
}

/// Kotak sorotan berisi catatan/tips di dalam isi.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Callout {
    pub title: Option<String>,
    pub body: String,
    pub tone: Tone,
}

impl Callout {
    pub fn new(body: impl Into<String>) -> Self {
        Self {
            title: None,
            body: body.into(),
            tone: Tone::Accent,
        }
    }
}

/// Tabel data yang bisa diurutkan per kolom.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DataTable {
    pub headers: Vec<String>,
    pub rows: Vec<Vec<String>>,
    pub sort_column: Option<usize>,
    pub ascending: bool,
}

impl DataTable {
    /// Urutkan baris menurut kolom `column`. Mengurutkan kolom yang sama
    /// lagi membalik arahnya; kolom baru mulai dari menaik.
    pub fn sort_by(&mut self, column: usize) {
        if self.sort_column == Some(column) {
            self.ascending = !self.ascending;
        } else {
            self.sort_column = Some(column);
            self.ascending = true;
        }
        let ascending = self.ascending;
        self.rows.sort_by(|a, b| {
            let cell_a = a.get(column).map_or("", String::as_str);
            let cell_b = b.get(column).map_or("", String::as_str);
            if ascending {
                cell_a.cmp(cell_b)
            } else {
                cell_b.cmp(cell_a)
            }
        });
    }
}

impl DataTable {
    /// Keyboard urutan: Left/Right berpindah kolom urutan,
    /// Enter membalik arah kolom aktif (kolom pertama bila belum
    /// ada urutan). Tabel tanpa kolom menolak.
    pub fn handle_key(&mut self, key: Key) -> bool {
        if self.headers.is_empty() {
            return false;
        }
        let last = self.headers.len() - 1;
        match key {
            Key::Right => {
                let next = self.sort_column.map_or(0, |column| (column + 1).min(last));
                if self.sort_column != Some(next) {
                    self.sort_by(next);
                }
                true
            }
            Key::Left => {
                let next = self
                    .sort_column
                    .map_or(0, |column| column.saturating_sub(1));
                if self.sort_column != Some(next) {
                    self.sort_by(next);
                }
                true
            }
            Key::Enter | Key::Space => {
                self.sort_by(self.sort_column.unwrap_or(0));
                true
            }
            Key::Home => {
                if self.sort_column != Some(0) {
                    self.sort_by(0);
                }
                true
            }
            Key::End => {
                if self.sort_column != Some(last) {
                    self.sort_by(last);
                }
                true
            }
            _ => false,
        }
    }
}

/// Kolom masukan teks satu baris; mendukung mode rahasia (kata sandi).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TextField {
    pub value: String,
    pub placeholder: String,
    pub secret: bool,
    pub disabled: bool,
    pub error: Option<String>,
}

impl TextField {
    pub fn new(placeholder: impl Into<String>) -> Self {
        Self {
            placeholder: placeholder.into(),
            ..Self::default()
        }
    }

    /// Teks yang ditampilkan: tersamar per karakter pada mode rahasia,
    /// placeholder bila kosong, selain itu nilainya sendiri.
    pub fn display(&self) -> String {
        if self.secret {
            "•".repeat(self.value.chars().count())
        } else if self.value.is_empty() {
            self.placeholder.clone()
        } else {
            self.value.clone()
        }
    }

    /// Tambahkan satu karakter di akhir; diabaikan bila nonaktif.
    pub fn insert(&mut self, character: char) {
        if !self.disabled {
            self.value.push(character);
        }
    }

    /// Hapus karakter terakhir; mengembalikan karakter yang terhapus.
    pub fn backspace(&mut self) -> Option<char> {
        if self.disabled {
            None
        } else {
            self.value.pop()
        }
    }

    /// Kosongkan isi teks; diabaikan bila nonaktif.
    pub fn clear(&mut self) {
        if !self.disabled {
            self.value.clear();
        }
    }

    /// Tetapkan isi teks; diabaikan bila nonaktif.
    pub fn set_value(&mut self, value: impl Into<String>) {
        if !self.disabled {
            self.value = value.into();
        }
    }

    /// Balik mode rahasia (kata sandi) dan kembalikan keadaan barunya.
    pub fn toggle_secret(&mut self) -> bool {
        self.secret = !self.secret;
        self.secret
    }

    /// Keyboard kolom teks di luar pengetikan widget iced:
    /// Escape mengosongkan isi, Enter diterima sebagai kirim
    /// (aplikasi menindaklanjuti). Nonaktif menolak.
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

// ---------------------------------------------------------------------------
// Implementasi native iced: setiap komponen menggambar dirinya sendiri
// lewat `view(&self, theme)` dan melaporkan interaksi sebagai
// [`ComponentEvent`]. String identitas pada event adalah label/judul/nama
// komponen; untuk komponen koleksi (TabBar, List, Menu, DataTable)
// identitasnya nama jenis komponen dan indeksnya posisi yang dipilih.
// Komponen nonaktif tidak memasang handler sama sekali.
// ---------------------------------------------------------------------------

use iced::widget::canvas::{self, Canvas, Frame, Geometry, Path};
use iced::widget::{
    button, checkbox, column, container, row, text, text_input, toggler, tooltip, Space,
};
use iced::{
    Alignment, Background, Border, Element, Length, Point, Shadow, Size as IcedSize, Vector,
};

use crate::native::{
    accent_bg, context_font_size, context_text_color, context_text_color_for, faint, hover,
    iced_color, icon_glyph, muted, on_accent, raised, render_context, themed_text, tone_bg,
};
/// Gaya tombol datar bertema Hutan: latar `bg`, teks `fg`, hover/pressed
/// dicampur sedikit warna foreground tema.
fn flat_button_style(
    theme: &Theme,
    bg: Color,
    fg: Color,
    radius: f32,
    border: Option<Color>,
) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    let theme = theme.clone();
    let context = render_context();
    move |_, status| {
        let background = match status {
            button::Status::Hovered => bg.blend(theme.foreground, 0.08),
            button::Status::Pressed => bg.blend(theme.foreground, 0.14),
            _ => bg,
        };
        let state = match status {
            button::Status::Hovered => ComponentState::Hover,
            button::Status::Pressed => ComponentState::Pressed,
            button::Status::Disabled => ComponentState::Disabled,
            button::Status::Active => ComponentState::Enabled,
        };
        button::Style {
            background: Some(Background::Color(iced_color(background))),
            text_color: iced_color(context_text_color_for(context, fg, state)),
            border: Border {
                color: border.map_or(iced::Color::TRANSPARENT, iced_color),
                width: if border.is_some() { 1.0 } else { 0.0 },
                radius: radius.into(),
            },
            shadow: Shadow::default(),
            snap: false,
        }
    }
}

/// Tombol transparan (ghost) untuk baris daftar/menu/tab dan sejenisnya.
fn ghost_button<'a>(
    content: impl Into<Element<'a, ComponentEvent>>,
    theme: &Theme,
    fg: Color,
    radius: f32,
) -> iced::widget::Button<'a, ComponentEvent> {
    button(content).style(flat_button_style(
        theme,
        theme.background.with_alpha(0),
        fg,
        radius,
        None,
    ))
}

/// Teks tebal (semibold) bertema; override konteks gaya aktif
/// menimpa ukuran dan warnanya seperti `themed_text`.
fn bold_text<'a>(
    content: impl Into<String>,
    size: f32,
    color: Color,
) -> Element<'a, ComponentEvent> {
    text(content.into())
        .size(context_font_size(size))
        .color(iced_color(context_text_color(color)))
        .font(iced::Font {
            weight: iced::font::Weight::Semibold,
            ..iced::Font::default()
        })
        .into()
}

/// Glif ikon untuk nada semantik (notifikasi/banner/callout).
fn tone_icon(tone: Tone) -> String {
    match tone {
        Tone::Success => icon_glyph("check"),
        Tone::Warning => icon_glyph("warning"),
        Tone::Danger => icon_glyph("error"),
        Tone::Accent | Tone::Neutral => icon_glyph("info"),
    }
}

impl Label {
    /// Gambar label seperti kartu Label lama: besar 17px tebal, biasa
    /// 13px, kecil 12px; `muted` memakai warna komentar tema.
    /// Klik melaporkan `Pressed(text)`.
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        let color = if self.muted {
            muted(theme)
        } else {
            self.tone.color(theme)
        };
        let content = match self.size {
            Size::Large => bold_text(self.text.clone(), 17.0, color),
            Size::Medium => themed_text(self.text.clone(), 13.0, color),
            Size::Small => themed_text(self.text.clone(), 12.0, color),
        };
        ghost_button(content, theme, color, 4.0)
            .padding(0)
            .on_press(ComponentEvent::Pressed(self.text.clone()))
            .into()
    }
}

impl Icon {
    /// Gambar ikon dalam kotak permukaan lama: 34x34, radius 8, latar
    /// `raised`, garis tepi tema, glif aksen 16px; klik melaporkan
    /// `Pressed(nama)`.
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        let side = match self.size {
            Size::Small => 28.0,
            Size::Medium => 34.0,
            Size::Large => 40.0,
        };
        let glyph_size = match self.size {
            Size::Small => 14.0,
            Size::Medium => 16.0,
            Size::Large => 19.0,
        };
        button(
            container(themed_text(
                icon_glyph(&self.name),
                glyph_size,
                theme.accent,
            ))
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Alignment::Center)
            .align_y(Alignment::Center),
        )
        .padding(0)
        .width(side)
        .height(side)
        .style(flat_button_style(
            theme,
            raised(theme),
            theme.accent,
            8.0,
            Some(theme.border),
        ))
        .on_press(ComponentEvent::Pressed(self.name.clone()))
        .into()
    }
}

impl Divider {
    /// Gambar garis 1px selebar (atau setinggi) ruang yang tersedia.
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        let theme = theme.clone();
        let line = container(Space::new()).style(move |_| container::Style {
            text_color: None,
            background: Some(Background::Color(iced_color(theme.border))),
            border: Border::default(),
            shadow: Shadow::default(),
            snap: false,
        });
        if self.vertical {
            line.width(1).height(Length::Fill).into()
        } else {
            line.width(Length::Fill).height(1).into()
        }
    }
}

impl Avatar {
    /// Gambar lingkaran terisi warna cerah berinisial gelap seperti lama:
    /// diameter 40, inisial tebal 38% diameter berwarna latar tema.
    /// Warna bergilir aksen/info/peringatan mengikuti inisial pertama
    /// agar tiga avatar katalog lama (RM hijau, ND biru, SW oranye)
    /// tampil sama. Klik melaporkan `Pressed(name)`.
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        let color = match self.initials().chars().next() {
            Some(first) => match (first as u32) % 3 {
                1 => theme.accent,
                0 => theme.syntax.function,
                _ => theme.syntax.number,
            },
            None => theme.accent,
        };
        ghost_button(self.view_sized(theme, 40.0, color), theme, color, 20.0)
            .padding(0)
            .on_press(ComponentEvent::Pressed(self.name.clone()))
            .into()
    }

    /// Seperti [`Avatar::view`] dengan diameter dan warna isian tertentu
    /// (kartu Avatar lama memakai 40/34/28 aksen/info/peringatan).
    pub fn view_sized(
        &self,
        theme: &Theme,
        diameter: f32,
        color: Color,
    ) -> Element<'_, ComponentEvent> {
        Self::initials_element(self.initials(), theme, diameter, color)
    }

    /// Lingkaran inisial avatar sebagai element mandiri (tanpa meminjam
    /// instance), untuk tumpukan/bilah yang membangun avatar sesaat.
    pub fn initials_element(
        initials: String,
        theme: &Theme,
        diameter: f32,
        color: Color,
    ) -> Element<'static, ComponentEvent> {
        let background = theme.background;
        container(bold_text(initials, diameter * 0.38, background))
            .width(diameter)
            .height(diameter)
            .align_x(Alignment::Center)
            .align_y(Alignment::Center)
            .style(move |_| container::Style {
                text_color: Some(iced_color(background)),
                background: Some(Background::Color(iced_color(color))),
                border: Border {
                    color: iced_color(color),
                    width: 0.0,
                    radius: (diameter / 2.0).into(),
                },
                shadow: Shadow::default(),
                snap: false,
            })
            .into()
    }
}

impl Chip {
    /// Gambar chip lama: tinggi 32, padding-x 12, radius 8, latar
    /// `raised` terisi, teks nada tebal 12px, tanda "×" bila
    /// `removable`. Seluruh chip satu tombol melaporkan
    /// `Pressed(label)` seperti klik chip lama.
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        self.chip_view(theme, raised(theme), self.tone.color(theme), theme.border)
    }

    /// Chip utama katalog lama: terpilih terisi warna nada lembut
    /// berbingkai nada; tak terpilih `raised` dengan teks redup.
    pub fn view_selected(&self, theme: &Theme, selected: bool) -> Element<'_, ComponentEvent> {
        let tone = self.tone.color(theme);
        if selected {
            self.chip_view(theme, tone_bg(theme, tone), tone, tone)
        } else {
            self.chip_view(theme, raised(theme), muted(theme), theme.border)
        }
    }

    fn chip_view(
        &self,
        theme: &Theme,
        bg: Color,
        fg: Color,
        border: Color,
    ) -> Element<'_, ComponentEvent> {
        let label = if self.removable {
            format!("{}  ×", self.label)
        } else {
            self.label.clone()
        };
        button(bold_text(label, 12.0, fg))
            .padding([0.0, 12.0])
            .height(32.0)
            .style(flat_button_style(theme, bg, fg, 8.0, Some(border)))
            .on_press(ComponentEvent::Pressed(self.label.clone()))
            .into()
    }
}

impl Button {
    /// Gambar tombol pill sesuai [`Button::style`]; klik melaporkan
    /// `Pressed(label)`. Nonaktif/`loading` tidak bisa ditekan.
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        let resolved = self.style(theme, ButtonState::Normal);
        let mut children: Vec<Element<'_, ComponentEvent>> = Vec::new();
        if self.loading {
            children.push(
                text(format!("⟳ {}", self.label))
                    .size(context_font_size(resolved.font_size))
                    .font(iced::Font {
                        weight: iced::font::Weight::Semibold,
                        ..crate::fonts::ui_font(theme)
                    })
                    .into(),
            );
        } else {
            if let Some(icon) = &self.leading_icon {
                children.push(
                    text(icon_glyph(icon))
                        .size(context_font_size(resolved.font_size + 2.0))
                        .into(),
                );
            }
            children.push(
                text(self.label.clone())
                    .size(context_font_size(resolved.font_size))
                    .font(iced::Font {
                        weight: iced::font::Weight::Semibold,
                        ..crate::fonts::ui_font(theme)
                    })
                    .into(),
            );
        }

        let me = self.clone();
        let theme = theme.clone();
        let context = render_context();
        button(row(children).spacing(8).align_y(Alignment::Center))
            .padding([0.0, resolved.padding_x])
            .height(resolved.height)
            .style(move |_, status| {
                let state = match status {
                    button::Status::Active => ButtonState::Normal,
                    button::Status::Hovered => ButtonState::Hover,
                    button::Status::Pressed => ButtonState::Pressed,
                    button::Status::Disabled => ButtonState::Disabled,
                };
                let style = me.style(&theme, state);
                button::Style {
                    background: Some(Background::Color(iced_color(style.background))),
                    text_color: iced_color(context_text_color_for(
                        context,
                        style.foreground,
                        ComponentState::from(state),
                    )),
                    border: Border {
                        color: style.border.map_or(iced::Color::TRANSPARENT, iced_color),
                        width: if style.border.is_some() { 1.0 } else { 0.0 },
                        radius: style.radius.into(),
                    },
                    shadow: if style.shadow {
                        Shadow {
                            color: iced::Color::from_rgba8(0, 0, 0, 0.18),
                            offset: Vector::new(0.0, 2.0),
                            blur_radius: 6.0,
                        }
                    } else {
                        Shadow::default()
                    },
                    snap: false,
                }
            })
            .on_press_maybe(
                self.is_enabled()
                    .then(|| ComponentEvent::Pressed(self.label.clone())),
            )
            .into()
    }
}

impl IconButton {
    /// Gambar tombol ikon persegi; klik melaporkan `Pressed(icon)`,
    /// tooltip ditampilkan bila ada. Nonaktif tidak bisa ditekan.
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        let fg = if self.disabled {
            theme.line_number
        } else {
            theme.foreground
        };
        // Tombol ikon lama: tinggi 30, padding-x 12, radius 7, latar
        // `raised` berbingkai, glif 12.5px.
        let height = match self.size {
            Size::Small => 26.0,
            Size::Medium => 30.0,
            Size::Large => 34.0,
        };
        let element: Element<'_, ComponentEvent> = button(
            text(icon_glyph(&self.icon))
                .size(context_font_size(12.5))
                .font(iced::Font {
                    weight: iced::font::Weight::Semibold,
                    ..crate::fonts::ui_font(theme)
                }),
        )
        .padding([0.0, 12.0])
        .height(height)
        .style(flat_button_style(
            theme,
            raised(theme),
            fg,
            7.0,
            Some(theme.border),
        ))
        .on_press_maybe((!self.disabled).then(|| ComponentEvent::Pressed(self.icon.clone())))
        .into();
        match &self.tooltip {
            Some(tip) => Tooltip::new(tip.clone()).wrap(theme, element),
            None => element,
        }
    }
}

impl Toggle {
    /// Gambar saklar iced; perubahan melaporkan `Toggled("Toggle", on)`.
    /// Nonaktif tidak memasang handler.
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        let theme = theme.clone();
        let context = render_context();
        toggler(self.on)
            .size(24)
            .on_toggle_maybe(
                (!self.disabled)
                    .then_some(|on: bool| ComponentEvent::Toggled("Toggle".to_string(), on)),
            )
            .style(move |_, status| {
                let is_toggled = match status {
                    toggler::Status::Active { is_toggled }
                    | toggler::Status::Hovered { is_toggled }
                    | toggler::Status::Disabled { is_toggled } => is_toggled,
                };
                toggler::Style {
                    // Saklar lama 44x24: trek aksen/`hover`, ibu jari 18
                    // `on_accent`/redup, bingkai tema.
                    background: Background::Color(iced_color(if is_toggled {
                        theme.accent
                    } else {
                        hover(&theme)
                    })),
                    background_border_width: 1.0,
                    background_border_color: iced_color(theme.border),
                    foreground: Background::Color(iced_color(if is_toggled {
                        on_accent(&theme)
                    } else {
                        muted(&theme)
                    })),
                    foreground_border_width: 0.0,
                    foreground_border_color: iced::Color::TRANSPARENT,
                    text_color: Some(iced_color(context_text_color_for(
                        context,
                        theme.foreground,
                        ComponentState::Enabled,
                    ))),
                    border_radius: None,
                    padding_ratio: 0.125,
                }
            })
            .into()
    }
}

impl Checkbox {
    /// Gambar kotak centang iced (keadaan tak tentu digambar sebagai
    /// tanda "−"); perubahan melaporkan `Toggled(label, checked)`.
    /// Nonaktif tidak memasang handler.
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        let identity = self.label.clone().unwrap_or_else(|| "Checkbox".to_string());
        let disabled = self.disabled;
        let indeterminate = self.indeterminate;
        let theme = theme.clone();
        let context = render_context();
        let mut widget = checkbox(self.checked || self.indeterminate)
            .size(19)
            .text_size(context_font_size(12.5))
            .spacing(9)
            .on_toggle_maybe((!disabled).then_some({
                move |checked: bool| ComponentEvent::Toggled(identity.clone(), checked)
            }))
            .style(move |_, status| {
                let is_checked = match status {
                    checkbox::Status::Active { is_checked }
                    | checkbox::Status::Hovered { is_checked }
                    | checkbox::Status::Disabled { is_checked } => is_checked,
                };
                checkbox::Style {
                    background: Background::Color(iced_color(if is_checked {
                        theme.accent
                    } else {
                        raised(&theme)
                    })),
                    icon_color: iced_color(on_accent(&theme)),
                    border: Border {
                        color: iced_color(if is_checked {
                            theme.accent
                        } else {
                            theme.border
                        }),
                        width: 1.0,
                        radius: 5.0.into(),
                    },
                    text_color: Some(iced_color(context_text_color_for(
                        context,
                        if disabled {
                            theme.line_number
                        } else if indeterminate {
                            muted(&theme)
                        } else {
                            theme.foreground
                        },
                        if disabled {
                            ComponentState::Disabled
                        } else {
                            ComponentState::Enabled
                        },
                    ))),
                }
            });
        if self.indeterminate {
            widget = widget.icon(checkbox::Icon {
                font: iced::Font::default(),
                code_point: '—',
                size: None,
                line_height: iced::widget::text::LineHeight::default(),
                shaping: iced::widget::text::Shaping::default(),
            });
        }
        if let Some(label) = &self.label {
            widget = widget.label(label.clone());
        }
        widget.into()
    }
}

impl Tooltip {
    /// Bungkus `content` dengan tooltip ini (posisi bawah, jeda sesuai
    /// `delay_ms`).
    pub fn wrap<'a>(
        &self,
        theme: &Theme,
        content: impl Into<Element<'a, ComponentEvent>>,
    ) -> Element<'a, ComponentEvent> {
        let theme = theme.clone();
        tooltip(
            content,
            themed_text(self.text.clone(), 11.5, theme.foreground),
            iced::widget::tooltip::Position::Bottom,
        )
        .gap(4)
        .padding(8.0)
        .delay(std::time::Duration::from_millis(u64::from(self.delay_ms)))
        .style(move |_| container::Style {
            text_color: Some(iced_color(theme.foreground)),
            background: Some(Background::Color(iced_color(hover(&theme)))),
            border: Border {
                color: iced_color(theme.accent),
                width: 1.0,
                radius: 6.0.into(),
            },
            shadow: Shadow::default(),
            snap: false,
        })
        .into()
    }

    /// Gambar ikon info yang menampilkan tooltip ini saat disorot.
    /// Untuk menempelkan tooltip pada komponen lain pakai [`Tooltip::wrap`].
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        self.wrap(
            theme,
            themed_text(icon_glyph("info"), 15.0, theme.line_number),
        )
    }
}

/// Titik kecil terisi (penanda kotor/status) seperti `dot` lama.
fn dot_el<'a>(color: Color, diameter: f32) -> Element<'a, ComponentEvent> {
    container(iced::widget::Space::new())
        .width(diameter)
        .height(diameter)
        .style(move |_| container::Style {
            text_color: None,
            background: Some(Background::Color(iced_color(color))),
            border: Border {
                color: iced_color(color),
                width: 0.0,
                radius: (diameter / 2.0).into(),
            },
            shadow: Shadow::default(),
            snap: false,
        })
        .into()
}

impl Tab {
    /// Gambar satu tab aktif lama: latar aksen lembut, bingkai aksen,
    /// padding 12x7, radius 7, titik peringatan bila kotor, judul
    /// 12.5px dan "×" bila bisa ditutup. Klik judul `Pressed(title)`,
    /// klik "×" `Dismissed(title)`.
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        let mut children: Vec<Element<'_, ComponentEvent>> = Vec::new();
        if self.dirty {
            children.push(dot_el(theme.syntax.number, 7.0));
        }
        children.push(
            ghost_button(
                text(self.title.clone()).size(context_font_size(12.5)),
                theme,
                theme.foreground,
                7.0,
            )
            .padding(0)
            .on_press(ComponentEvent::Pressed(self.title.clone()))
            .into(),
        );
        if self.closable {
            children.push(
                ghost_button(
                    text("×").size(context_font_size(12.5)),
                    theme,
                    faint(theme),
                    7.0,
                )
                .padding([0, 2])
                .on_press(ComponentEvent::Dismissed(self.title.clone()))
                .into(),
            );
        }
        container(row(children).spacing(7).align_y(Alignment::Center))
            .padding([7.0, 12.0])
            .style({
                let theme = theme.clone();
                move |_| container::Style {
                    text_color: Some(iced_color(theme.foreground)),
                    background: Some(Background::Color(iced_color(accent_bg(&theme)))),
                    border: Border {
                        color: iced_color(theme.accent),
                        width: 1.0,
                        radius: 7.0.into(),
                    },
                    shadow: Shadow::default(),
                    snap: false,
                }
            })
            .into()
    }
}

impl TabBar {
    /// Gambar deretan tab lama tanpa wadah luar: tab aktif aksen lembut
    /// berbingkai aksen, tak aktif `raised` berbingkai tema, padding
    /// 8x5, radius 7, judul 11.5px, titik peringatan 6px bila kotor.
    /// Klik tab `Selected("TabBar", i)`, "×" `Dismissed(title)`.
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        let mut children: Vec<Element<'_, ComponentEvent>> = Vec::with_capacity(self.tabs.len());
        for (index, tab) in self.tabs.iter().enumerate() {
            let active = index == self.active;
            let fg = if active {
                theme.foreground
            } else {
                muted(theme)
            };
            let mut tab_children: Vec<Element<'_, ComponentEvent>> = Vec::new();
            if tab.dirty {
                tab_children.push(dot_el(theme.syntax.number, 6.0));
            }
            tab_children.push(
                ghost_button(
                    text(tab.title.clone()).size(context_font_size(11.5)),
                    theme,
                    fg,
                    7.0,
                )
                .padding(0)
                // Identitas "TabBar" dipertahankan demi kompatibilitas pemanggil.
                .on_press(ComponentEvent::Selected("TabBar".to_string(), index))
                .into(),
            );
            if tab.closable {
                tab_children.push(
                    ghost_button(
                        text("×").size(context_font_size(11.5)),
                        theme,
                        faint(theme),
                        7.0,
                    )
                    .padding([0, 2])
                    // Peringatan: event Dismissed membawa judul tab; bila ada
                    // judul duplikat, aplikasi sebaiknya membedakan lewat state.
                    .on_press(ComponentEvent::Dismissed(tab.title.clone()))
                    .into(),
                );
            }
            let theme = theme.clone();
            children.push(
                container(row(tab_children).spacing(5).align_y(Alignment::Center))
                    .padding([5.0, 8.0])
                    .style(move |_| container::Style {
                        text_color: Some(iced_color(theme.foreground)),
                        background: Some(Background::Color(iced_color(if active {
                            accent_bg(&theme)
                        } else {
                            raised(&theme)
                        }))),
                        border: Border {
                            color: iced_color(if active { theme.accent } else { theme.border }),
                            width: 1.0,
                            radius: 7.0.into(),
                        },
                        shadow: Shadow::default(),
                        snap: false,
                    })
                    .into(),
            );
        }
        row(children).spacing(5).align_y(Alignment::Center).into()
    }
}

impl List {
    /// Gambar daftar lama tanpa wadah luar: baris padding 10x6 radius 6,
    /// tersorot aksen lembut, penanda "●"/"▣" aksen 11px, label mono
    /// 12px (tersorot foreground, lain redup), detail pudar 10.5px di
    /// kanan. Klik baris `Selected("List", i)`.
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        let mut children: Vec<Element<'_, ComponentEvent>> = Vec::with_capacity(self.items.len());
        for (index, item) in self.items.iter().enumerate() {
            let highlighted = self.highlighted == Some(index);
            let bg = if highlighted {
                accent_bg(theme)
            } else {
                theme.current_line
            };
            let fg = if item.disabled {
                faint(theme)
            } else if highlighted {
                theme.foreground
            } else {
                muted(theme)
            };
            let mut row_children: Vec<Element<'_, ComponentEvent>> = vec![
                themed_text(if item.selected { "●" } else { "▣" }, 11.0, theme.accent),
                text(item.label.clone())
                    .size(context_font_size(12.0))
                    .font(crate::fonts::mono_font(theme))
                    .color(iced_color(context_text_color(fg)))
                    .into(),
            ];
            if let Some(detail) = &item.detail {
                row_children.push(iced::widget::Space::new().width(Length::Fill).into());
                row_children.push(themed_text(detail.clone(), 10.5, faint(theme)));
            }
            children.push(
                button(row(row_children).spacing(8).align_y(Alignment::Center))
                    .padding([6, 10])
                    .width(Length::Fill)
                    .style(flat_button_style(theme, bg, fg, 6.0, None))
                    .on_press_maybe(
                        (!item.disabled)
                            .then(|| ComponentEvent::Selected("List".to_string(), index)),
                    )
                    .into(),
            );
        }
        column(children).spacing(8).width(Length::Fill).into()
    }
}

impl List {
    /// Tinggi baris tetap untuk virtualisasi.
    pub const ROW_HEIGHT: f32 = 32.0;

    /// Gambar hanya baris pada jendela virtual `window` (lihat
    /// [`crate::extra::VirtualWindow`]), diapit spacer agar tinggi
    /// total tetap sama dengan daftar penuh. Untuk data ribuan
    /// baris di dalam `scrollable`: aplikasi memperbarui offset
    /// dari `on_scroll`, menghitung jendela, lalu menggambar ini.
    /// [`List::view`] lama tetap menggambar semua baris.
    pub fn view_virtual(
        &self,
        theme: &Theme,
        window: crate::extra::VirtualWindow,
    ) -> Element<'_, ComponentEvent> {
        let mut children: Vec<Element<'_, ComponentEvent>> = Vec::new();
        if window.top_spacer() > 0.0 {
            children.push(crate::extra::spacer(window.top_spacer()));
        }
        let mut rows: Vec<Element<'_, ComponentEvent>> = Vec::with_capacity(window.len());
        for index in window.range() {
            let Some(item) = self.items.get(index) else {
                continue;
            };
            let highlighted = self.highlighted == Some(index);
            let bg = if highlighted {
                accent_bg(theme)
            } else {
                theme.current_line
            };
            let fg = if item.disabled {
                faint(theme)
            } else if highlighted {
                theme.foreground
            } else {
                muted(theme)
            };
            let mut row_children: Vec<Element<'_, ComponentEvent>> = vec![
                themed_text(if item.selected { "●" } else { "▣" }, 11.0, theme.accent),
                text(item.label.clone())
                    .size(context_font_size(12.0))
                    .font(crate::fonts::mono_font(theme))
                    .color(iced_color(context_text_color(fg)))
                    .into(),
            ];
            if let Some(detail) = &item.detail {
                row_children.push(iced::widget::Space::new().width(Length::Fill).into());
                row_children.push(themed_text(detail.clone(), 10.5, faint(theme)));
            }
            rows.push(
                button(row(row_children).spacing(8).align_y(Alignment::Center))
                    .padding([6, 10])
                    .width(Length::Fill)
                    .height(window.row_height)
                    .style(flat_button_style(theme, bg, fg, 6.0, None))
                    .on_press_maybe(
                        (!item.disabled)
                            .then(|| ComponentEvent::Selected("List".to_string(), index)),
                    )
                    .into(),
            );
        }
        if !rows.is_empty() {
            children.push(column(rows).spacing(8).width(Length::Fill).into());
        }
        if window.bottom_spacer() > 0.0 {
            children.push(crate::extra::spacer(window.bottom_spacer()));
        }
        column(children).width(Length::Fill).into()
    }

    /// Jalan pintas [`List::view_virtual`]: jendela dihitung dari
    /// offset gulir + tinggi viewport dengan overscan 4 baris.
    pub fn view_window(
        &self,
        theme: &Theme,
        scroll_offset: f32,
        viewport_height: f32,
    ) -> Element<'_, ComponentEvent> {
        let window = crate::extra::VirtualWindow::new(
            self.items.len(),
            Self::ROW_HEIGHT,
            viewport_height,
            scroll_offset,
            4,
        );
        self.view_virtual(theme, window)
    }
}

impl TreeNode {
    /// Gambar pohon lama: baris mono 12px padding-y 4 radius 5,
    /// indentasi 8 + kedalaman*16, awalan "▾ 📁 "/"▸ 📁 "/"  📄 ",
    /// folder foreground, berkas redup. Klik folder
    /// `Toggled(jalur, expanded_baru)`, klik berkas `Pressed(jalur)`;
    /// jalur lengkap (lihat [`TreeNode::visible_paths`]) agar label
    /// daun yang sama di folder berbeda tidak tertukar.
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        let mut children: Vec<Element<'_, ComponentEvent>> = Vec::new();
        let paths = self.visible_paths();
        for ((depth, node), path) in self.visible_entries().into_iter().zip(paths) {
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
            let event = if is_dir {
                ComponentEvent::Toggled(path, !node.expanded)
            } else {
                ComponentEvent::Pressed(path)
            };
            let fg = if is_dir {
                theme.foreground
            } else {
                muted(theme)
            };
            children.push(
                button(
                    row(vec![
                        iced::widget::Space::new()
                            .width((depth as f32) * 16.0)
                            .into(),
                        text(format!("{prefix}{}", node.label))
                            .size(context_font_size(12.0))
                            .font(crate::fonts::mono_font(theme))
                            .color(iced_color(context_text_color(fg)))
                            .into(),
                    ])
                    .align_y(Alignment::Center),
                )
                .padding([4.0, 8.0])
                .width(Length::Fill)
                .style(flat_button_style(
                    theme,
                    theme.background.with_alpha(0),
                    fg,
                    5.0,
                    None,
                ))
                .on_press(event)
                .into(),
            );
        }
        column(children).spacing(8).width(Length::Fill).into()
    }
}

impl TreeNode {
    /// Tinggi baris tetap untuk virtualisasi.
    pub const ROW_HEIGHT: f32 = 28.0;

    /// Gambar hanya baris pohon terlihat pada jendela virtual
    /// `window` (total jendela = [`TreeNode::visible_count`]),
    /// diapit spacer setinggi baris yang dilewati. Klik folder
    /// `Toggled(jalur, expanded_baru)`, klik berkas
    /// `Pressed(jalur)`, sama seperti [`TreeNode::view`].
    pub fn view_virtual(
        &self,
        theme: &Theme,
        window: crate::extra::VirtualWindow,
    ) -> Element<'_, ComponentEvent> {
        let mut children: Vec<Element<'_, ComponentEvent>> = Vec::new();
        if window.top_spacer() > 0.0 {
            children.push(crate::extra::spacer(window.top_spacer()));
        }
        let mut rows: Vec<Element<'_, ComponentEvent>> = Vec::with_capacity(window.len());
        for (_index, depth, node, path) in self.visible_window(window.start, window.end) {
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
            let event = if is_dir {
                ComponentEvent::Toggled(path, !node.expanded)
            } else {
                ComponentEvent::Pressed(path)
            };
            let fg = if is_dir {
                theme.foreground
            } else {
                muted(theme)
            };
            rows.push(
                button(
                    row(vec![
                        iced::widget::Space::new()
                            .width((depth as f32) * 16.0)
                            .into(),
                        text(format!("{prefix}{}", node.label))
                            .size(context_font_size(12.0))
                            .font(crate::fonts::mono_font(theme))
                            .color(iced_color(context_text_color(fg)))
                            .into(),
                    ])
                    .align_y(Alignment::Center),
                )
                .padding([4.0, 8.0])
                .width(Length::Fill)
                .height(window.row_height)
                .style(flat_button_style(
                    theme,
                    theme.background.with_alpha(0),
                    fg,
                    5.0,
                    None,
                ))
                .on_press(event)
                .into(),
            );
        }
        if !rows.is_empty() {
            children.push(column(rows).spacing(8).width(Length::Fill).into());
        }
        if window.bottom_spacer() > 0.0 {
            children.push(crate::extra::spacer(window.bottom_spacer()));
        }
        column(children).width(Length::Fill).into()
    }

    /// Jalan pintas [`TreeNode::view_virtual`] dari offset gulir +
    /// tinggi viewport dengan overscan 4 baris.
    pub fn view_window(
        &self,
        theme: &Theme,
        scroll_offset: f32,
        viewport_height: f32,
    ) -> Element<'_, ComponentEvent> {
        let window = crate::extra::VirtualWindow::new(
            self.visible_count(),
            Self::ROW_HEIGHT,
            viewport_height,
            scroll_offset,
            4,
        );
        self.view_virtual(theme, window)
    }
}

/// Program canvas batang gulir lama: trek `raised` lebar 10 radius
/// penuh, thumb aksen; klik/seret melaporkan posisi 0.0..=1.0.
struct ScrollbarProgram {
    position: f32,
    viewport_ratio: f32,
    horizontal: bool,
    track: iced::Color,
    thumb: iced::Color,
}

impl ScrollbarProgram {
    fn safe_ratio(&self) -> f32 {
        if self.viewport_ratio.is_finite() {
            self.viewport_ratio.clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    fn safe_position(&self) -> f32 {
        if self.position.is_finite() {
            self.position.clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    fn value_at(&self, bounds: iced::Rectangle, point: Point) -> f32 {
        if !point.x.is_finite() || !point.y.is_finite() {
            return 0.0;
        }
        let (along, length) = if self.horizontal {
            (point.x, bounds.width)
        } else {
            (point.y, bounds.height)
        };
        if !along.is_finite() || !length.is_finite() || length <= 0.0 {
            return 0.0;
        }
        let thumb = (length * self.safe_ratio()).max(14.0);
        let travel = (length - thumb).max(1.0);
        ((along - thumb / 2.0) / travel).clamp(0.0, 1.0)
    }
}

impl canvas::Program<ComponentEvent> for ScrollbarProgram {
    type State = bool;

    fn update(
        &self,
        dragging: &mut Self::State,
        event: &canvas::Event,
        bounds: iced::Rectangle,
        cursor: iced::mouse::Cursor,
    ) -> Option<canvas::Action<ComponentEvent>> {
        match event {
            canvas::Event::Mouse(iced::mouse::Event::ButtonPressed(iced::mouse::Button::Left)) => {
                let position = cursor.position_in(bounds)?;
                *dragging = true;
                Some(
                    canvas::Action::publish(ComponentEvent::ValueChanged(
                        "Scrollbar".to_string(),
                        self.value_at(bounds, position),
                    ))
                    .and_capture(),
                )
            }
            canvas::Event::Mouse(iced::mouse::Event::CursorMoved { .. }) if *dragging => {
                // Seretan boleh keluar trek: posisi dijepit value_at,
                // bukan berhenti memperbarui begitu kursor keluar.
                let absolute = cursor.position()?;
                let position = Point::new(absolute.x - bounds.x, absolute.y - bounds.y);
                Some(
                    canvas::Action::publish(ComponentEvent::ValueChanged(
                        "Scrollbar".to_string(),
                        self.value_at(bounds, position),
                    ))
                    .and_capture(),
                )
            }
            canvas::Event::Mouse(iced::mouse::Event::ButtonReleased(iced::mouse::Button::Left)) => {
                *dragging = false;
                None
            }
            _ => None,
        }
    }

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &iced::Renderer,
        _theme: &iced::Theme,
        bounds: iced::Rectangle,
        _cursor: iced::mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let length = if self.horizontal {
            bounds.width
        } else {
            bounds.height
        };
        let length = if length.is_finite() && length > 0.0 {
            length
        } else {
            0.0
        };
        let thumb_len = (length * self.safe_ratio()).max(14.0).min(length.max(14.0));
        let offset = (length - thumb_len).max(0.0) * self.safe_position();
        let (track_size, thumb_pos, thumb_size) = if self.horizontal {
            (
                IcedSize::new(bounds.width, 10.0),
                Point::new(offset, 0.0),
                IcedSize::new(thumb_len, 10.0),
            )
        } else {
            (
                IcedSize::new(10.0, bounds.height),
                Point::new(0.0, offset),
                IcedSize::new(10.0, thumb_len),
            )
        };
        frame.fill(
            &Path::rounded_rectangle(Point::ORIGIN, track_size, 5.0.into()),
            self.track,
        );
        frame.fill(
            &Path::rounded_rectangle(thumb_pos, thumb_size, 5.0.into()),
            self.thumb,
        );
        vec![frame.into_geometry()]
    }

    fn mouse_interaction(
        &self,
        _state: &Self::State,
        bounds: iced::Rectangle,
        cursor: iced::mouse::Cursor,
    ) -> iced::mouse::Interaction {
        if cursor.position_over(bounds).is_some() {
            iced::mouse::Interaction::Pointer
        } else {
            iced::mouse::Interaction::default()
        }
    }
}

impl Scrollbar {
    /// Gambar batang gulir vertikal lama: trek 10x76 `raised`, thumb
    /// aksen; klik/seret melaporkan `ValueChanged("Scrollbar", posisi)`
    /// dengan 0.0 di atas. Tidak terlihat bila `visible` false.
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        if !self.visible {
            return Space::new().into();
        }
        Canvas::new(ScrollbarProgram {
            position: self.position,
            viewport_ratio: self.viewport_ratio,
            horizontal: false,
            track: iced_color(raised(theme)),
            thumb: iced_color(theme.accent),
        })
        .width(10.0)
        .height(76.0)
        .into()
    }

    /// Varian horizontal: trek 76x10, 0.0 di kiri.
    pub fn view_horizontal(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        if !self.visible {
            return Space::new().into();
        }
        Canvas::new(ScrollbarProgram {
            position: self.position,
            viewport_ratio: self.viewport_ratio,
            horizontal: true,
            track: iced_color(raised(theme)),
            thumb: iced_color(theme.accent),
        })
        .width(76.0)
        .height(10.0)
        .into()
    }
}

impl Menu {
    /// Gambar menu melayang; klik entri melaporkan
    /// `Selected("Menu", i)`. Pemisah dan entri nonaktif tidak bisa
    /// ditekan, entri tersorot dibedakan latarnya, entri tercentang
    /// ditandai "✓". Menu tertutup tidak menggambar apa pun.
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        if !self.open {
            return Space::new().into();
        }
        let mut children: Vec<Element<'_, ComponentEvent>> = Vec::with_capacity(self.items.len());
        for (index, item) in self.items.iter().enumerate() {
            if item.separator {
                children.push(
                    container(Space::new().height(1))
                        .width(Length::Fill)
                        .style({
                            let t = theme.clone();
                            move |_| container::Style {
                                background: Some(Background::Color(iced_color(t.border))),
                                ..container::Style::default()
                            }
                        })
                        .padding([4, 8])
                        .width(Length::Fill)
                        .into(),
                );
                continue;
            }
            let bg = if index == self.highlighted && item.is_selectable() {
                accent_bg(theme)
            } else {
                raised(theme)
            };
            let fg = if item.disabled {
                faint(theme)
            } else {
                theme.foreground
            };
            let prefix = match item.checked {
                Some(true) => "✓ ",
                Some(false) => "  ",
                None => "",
            };
            let mut row_children: Vec<Element<'_, ComponentEvent>> =
                vec![text(format!("{prefix}{}", item.label))
                    .size(context_font_size(12.5))
                    .color(iced_color(context_text_color(fg)))
                    .into()];
            row_children.push(Space::new().width(Length::Fill).into());
            row_children.push(themed_text(
                item.shortcut.clone().unwrap_or_default(),
                11.0,
                faint(theme),
            ));
            children.push(
                button(row(row_children).spacing(8).align_y(Alignment::Center))
                    .padding([6, 10])
                    .width(Length::Fill)
                    .style(flat_button_style(theme, bg, fg, 6.0, None))
                    .on_press_maybe(
                        item.is_selectable()
                            .then(|| ComponentEvent::Selected("Menu".to_string(), index)),
                    )
                    .into(),
            );
        }
        let theme = theme.clone();
        container(column(children).spacing(2))
            .padding(5)
            .width(Length::Fill)
            .style(move |_| container::Style {
                text_color: Some(iced_color(theme.foreground)),
                background: Some(Background::Color(iced_color(raised(&theme)))),
                border: Border {
                    color: iced_color(theme.border),
                    width: 1.0,
                    radius: 9.0.into(),
                },
                shadow: Shadow::default(),
                snap: false,
            })
            .into()
    }
}

impl Popover {
    /// Gambar panel popover lama: padding 12, radius 9, latar `raised`
    /// berbingkai, judul tebal 13px, isi redup 12px. Tertutup tidak
    /// menggambar apa pun.
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        if !self.open {
            return Space::new().into();
        }
        let mut children: Vec<Element<'_, ComponentEvent>> = Vec::new();
        if let Some(title) = &self.title {
            children.push(bold_text(title.clone(), 13.0, theme.foreground));
        }
        children.push(themed_text(self.body.clone(), 12.0, muted(theme)));
        let theme = theme.clone();
        container(column(children).spacing(8))
            .padding(12)
            .width(Length::Fill)
            .style(move |_| container::Style {
                text_color: Some(iced_color(theme.foreground)),
                background: Some(Background::Color(iced_color(raised(&theme)))),
                border: Border {
                    color: iced_color(theme.border),
                    width: 1.0,
                    radius: 9.0.into(),
                },
                shadow: Shadow::default(),
                snap: false,
            })
            .into()
    }
}

impl Modal {
    /// Gambar dialog modal lama: lebar 380, padding 20, radius 12,
    /// judul tebal 16px, isi redup 13px, tombol "Batal" (`raised`) dan
    /// "Hapus" (merah) tinggi 30 radius 7. Batal melaporkan
    /// `Dismissed(title)`, Hapus `Pressed(title)`. Tertutup tidak
    /// menggambar apa pun; overlay adalah urusan aplikasi.
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        if !self.open {
            return Space::new().into();
        }
        let modal_button = |label: &str, bg: Color, fg: Color, event: ComponentEvent| {
            button(
                text(label.to_owned())
                    .size(context_font_size(12.5))
                    .font(iced::Font {
                        weight: iced::font::Weight::Semibold,
                        ..crate::fonts::ui_font(theme)
                    }),
            )
            .padding([0.0, 12.0])
            .height(30.0)
            .style(flat_button_style(theme, bg, fg, 7.0, Some(theme.border)))
            .on_press(event)
        };
        let mut children: Vec<Element<'_, ComponentEvent>> = vec![
            bold_text(self.title.clone(), 16.0, theme.foreground),
            themed_text(self.body.clone(), 13.0, muted(theme)),
        ];
        // `dismissible: false` hanya menghilangkan Batal; Hapus harus
        // tetap ada agar modal tidak terjebak tanpa jalan keluar.
        let mut actions: Vec<Element<'_, ComponentEvent>> = Vec::new();
        if self.dismissible {
            actions.push(
                modal_button(
                    "Batal",
                    raised(theme),
                    theme.foreground,
                    ComponentEvent::Dismissed(self.title.clone()),
                )
                .into(),
            );
        }
        actions.push(
            modal_button(
                "Hapus",
                theme.syntax.error,
                theme.background,
                ComponentEvent::Pressed(self.title.clone()),
            )
            .into(),
        );
        children.push(row(actions).spacing(8).into());
        let theme = theme.clone();
        container(column(children).spacing(12))
            .padding(20)
            .width(380.0)
            .style(move |_| container::Style {
                text_color: Some(iced_color(theme.foreground)),
                background: Some(Background::Color(iced_color(theme.current_line))),
                border: Border {
                    color: iced_color(theme.border),
                    width: 1.0,
                    radius: 12.0.into(),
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

impl Notification {
    /// Gambar toast lama: padding 12, radius 9, latar `raised`
    /// berbingkai, titik nada 10px, judul tebal 13px, isi redup 12px,
    /// "×" redup melaporkan `Dismissed(title)`.
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        let content = row(vec![
            dot_el(self.tone.color(theme), 10.0),
            column(vec![
                bold_text(self.title.clone(), 13.0, theme.foreground),
                themed_text(self.body.clone(), 12.0, muted(theme)),
            ])
            .spacing(8)
            .width(Length::Fill)
            .into(),
            ghost_button(
                text("×").size(context_font_size(13.0)),
                theme,
                muted(theme),
                6.0,
            )
            .padding([0, 4])
            .on_press(ComponentEvent::Dismissed(self.title.clone()))
            .into(),
        ])
        .spacing(10)
        .align_y(Alignment::Start);
        let theme = theme.clone();
        container(content)
            .padding(12)
            .width(Length::Fill)
            .style(move |_| container::Style {
                text_color: Some(iced_color(theme.foreground)),
                background: Some(Background::Color(iced_color(raised(&theme)))),
                border: Border {
                    color: iced_color(theme.border),
                    width: 1.0,
                    radius: 9.0.into(),
                },
                shadow: Shadow::default(),
                snap: false,
            })
            .into()
    }
}

impl Banner {
    /// Gambar spanduk lama: padding 12x9, radius 8, latar nada lembut
    /// berbingkai nada, ikon daun, pesan 12.5px, "×" redup melaporkan
    /// `Dismissed(message)`. Sudah ditutup tidak menggambar apa pun.
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        if self.dismissed {
            return Space::new().into();
        }
        let tone = self.tone.color(theme);
        let icon = if self.tone == Tone::Accent {
            "🌿".to_string()
        } else {
            tone_icon(self.tone)
        };
        let mut children: Vec<Element<'_, ComponentEvent>> = vec![
            themed_text(format!("{icon} {}", self.message), 12.5, theme.foreground),
            Space::new().width(Length::Fill).into(),
        ];
        if self.dismissible {
            children.push(
                ghost_button(
                    text("×").size(context_font_size(13.0)),
                    theme,
                    muted(theme),
                    6.0,
                )
                .padding([0, 6])
                .on_press(ComponentEvent::Dismissed(self.message.clone()))
                .into(),
            );
        }
        let theme = theme.clone();
        container(row(children).spacing(10).align_y(Alignment::Center))
            .padding([9.0, 12.0])
            .width(Length::Fill)
            .style(move |_| container::Style {
                text_color: Some(iced_color(theme.foreground)),
                background: Some(Background::Color(iced_color(tone_bg(&theme, tone)))),
                border: Border {
                    color: iced_color(tone),
                    width: 1.0,
                    radius: 8.0.into(),
                },
                shadow: Shadow::default(),
                snap: false,
            })
            .into()
    }
}

impl Callout {
    /// Gambar callout lama: padding 12, radius 8, latar nada lembut,
    /// batang kiri 2px warna nada, ikon lampu 14px, judul tebal
    /// 12.5px, isi redup 12px.
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        let tone = self.tone.color(theme);
        let text_children: Vec<Element<'_, ComponentEvent>> = vec![
            bold_text(
                self.title.clone().unwrap_or_else(|| "Info".to_string()),
                12.5,
                theme.foreground,
            ),
            themed_text(self.body.clone(), 12.0, muted(theme)),
        ];
        let theme = theme.clone();
        container(
            row(vec![
                container(Space::new().width(2.0).height(Length::Fill))
                    .style(move |_| container::Style {
                        text_color: None,
                        background: Some(Background::Color(iced_color(tone))),
                        border: Border::default(),
                        shadow: Shadow::default(),
                        snap: false,
                    })
                    .into(),
                themed_text("💡", 14.0, tone),
                column(text_children).spacing(8).width(Length::Fill).into(),
            ])
            .spacing(10),
        )
        .padding(12)
        .width(Length::Fill)
        .style(move |_| container::Style {
            text_color: Some(iced_color(theme.foreground)),
            background: Some(Background::Color(iced_color(tone_bg(&theme, tone)))),
            border: Border {
                color: iced_color(tone_bg(&theme, tone)),
                width: 0.0,
                radius: 8.0.into(),
            },
            shadow: Shadow::default(),
            snap: false,
        })
        .into()
    }
}

impl DataTable {
    /// Gambar tabel lama: kepala `raised` berbingkai bawah, sel kepala
    /// padding 10x7 tebal 11.5px redup (kolom urut aksen dengan panah
    /// ↑/↓), baris zebra genap panel ganjil `raised`, sel padding
    /// 10x6 12.5px. Klik kepala `Selected("DataTable", kolom)`, klik
    /// baris `Pressed(sel pertama)`.
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        self.view_selected(theme, None)
    }

    /// Seperti [`DataTable::view`]; baris terpilih aksen lembut.
    ///
    /// Catatan kompatibilitas: event baris `Pressed(sel_pertama)` dan
    /// event kepala `Selected("DataTable", kolom)` dipertahankan agar
    /// pemanggil lama tetap bekerja. Bila nilai kolom pertama duplikat,
    /// aplikasi sebaiknya mengidentifikasi baris dari sumber data.
    pub fn view_selected(
        &self,
        theme: &Theme,
        selected_row: Option<usize>,
    ) -> Element<'_, ComponentEvent> {
        let mut children: Vec<Element<'_, ComponentEvent>> = Vec::new();
        let mut header_cells: Vec<Element<'_, ComponentEvent>> = Vec::new();
        for (index, header) in self.headers.iter().enumerate() {
            let sorted = self.sort_column == Some(index);
            let arrow = if sorted {
                if self.ascending {
                    " ↑"
                } else {
                    " ↓"
                }
            } else {
                ""
            };
            let fg = if sorted { theme.accent } else { muted(theme) };
            header_cells.push(
                button(
                    container(bold_text(format!("{header}{arrow}"), 11.5, fg)).width(Length::Fill),
                )
                .padding([7, 10])
                .width(Length::FillPortion(1))
                .style(flat_button_style(theme, raised(theme), fg, 0.0, None))
                .on_press(ComponentEvent::Selected("DataTable".to_string(), index))
                .into(),
            );
        }
        let theme_header = theme.clone();
        let theme_rule = theme.clone();
        children.push(
            column(vec![
                container(row(header_cells))
                    .width(Length::Fill)
                    .style(move |_| container::Style {
                        text_color: Some(iced_color(theme_header.foreground)),
                        background: Some(Background::Color(iced_color(raised(&theme_header)))),
                        border: Border::default(),
                        shadow: Shadow::default(),
                        snap: false,
                    })
                    .into(),
                container(iced::widget::Space::new().width(Length::Fill).height(1.0))
                    .width(Length::Fill)
                    .height(1.0)
                    .style(move |_| container::Style {
                        text_color: None,
                        background: Some(Background::Color(iced_color(theme_rule.border))),
                        border: Border::default(),
                        shadow: Shadow::default(),
                        snap: false,
                    })
                    .into(),
            ])
            .width(Length::Fill)
            .into(),
        );
        for (row_index, cells) in self.rows.iter().enumerate() {
            let bg = if selected_row == Some(row_index) {
                accent_bg(theme)
            } else if row_index % 2 == 0 {
                theme.current_line
            } else {
                raised(theme)
            };
            let mut row_cells: Vec<Element<'_, ComponentEvent>> = Vec::new();
            for index in 0..self.headers.len() {
                row_cells.push(
                    container(themed_text(
                        cells.get(index).cloned().unwrap_or_default(),
                        12.5,
                        theme.foreground,
                    ))
                    .padding([6, 10])
                    .width(Length::FillPortion(1))
                    .into(),
                );
            }
            let identity = cells.first().cloned().unwrap_or_default();
            children.push(
                button(row(row_cells))
                    .padding(0)
                    .width(Length::Fill)
                    .style(flat_button_style(theme, bg, theme.foreground, 0.0, None))
                    .on_press(ComponentEvent::Pressed(identity))
                    .into(),
            );
        }
        container(column(children)).width(Length::Fill).into()
    }
}

impl DataTable {
    /// Tinggi baris data tetap untuk virtualisasi (kepala terpisah).
    pub const ROW_HEIGHT: f32 = 32.0;

    /// Gambar kepala tabel + hanya baris data pada jendela virtual
    /// `window`, diapit spacer agar tinggi total tetap sama.
    /// Peristiwa sama seperti [`DataTable::view_selected`].
    pub fn view_virtual(
        &self,
        theme: &Theme,
        selected_row: Option<usize>,
        window: crate::extra::VirtualWindow,
    ) -> Element<'_, ComponentEvent> {
        let mut children: Vec<Element<'_, ComponentEvent>> = Vec::new();
        let mut header_cells: Vec<Element<'_, ComponentEvent>> = Vec::new();
        for (index, header) in self.headers.iter().enumerate() {
            let sorted = self.sort_column == Some(index);
            let arrow = if sorted {
                if self.ascending {
                    " ↑"
                } else {
                    " ↓"
                }
            } else {
                ""
            };
            let fg = if sorted { theme.accent } else { muted(theme) };
            header_cells.push(
                button(
                    container(bold_text(format!("{header}{arrow}"), 11.5, fg)).width(Length::Fill),
                )
                .padding([7, 10])
                .width(Length::FillPortion(1))
                .style(flat_button_style(theme, raised(theme), fg, 0.0, None))
                .on_press(ComponentEvent::Selected("DataTable".to_string(), index))
                .into(),
            );
        }
        let theme_header = theme.clone();
        let theme_rule = theme.clone();
        children.push(
            column(vec![
                container(row(header_cells))
                    .width(Length::Fill)
                    .style(move |_| container::Style {
                        text_color: Some(iced_color(theme_header.foreground)),
                        background: Some(Background::Color(iced_color(raised(&theme_header)))),
                        border: Border::default(),
                        shadow: Shadow::default(),
                        snap: false,
                    })
                    .into(),
                container(iced::widget::Space::new().width(Length::Fill).height(1.0))
                    .width(Length::Fill)
                    .height(1.0)
                    .style(move |_| container::Style {
                        text_color: None,
                        background: Some(Background::Color(iced_color(theme_rule.border))),
                        border: Border::default(),
                        shadow: Shadow::default(),
                        snap: false,
                    })
                    .into(),
            ])
            .width(Length::Fill)
            .into(),
        );
        if window.top_spacer() > 0.0 {
            children.push(crate::extra::spacer(window.top_spacer()));
        }
        for row_index in window.range() {
            let Some(cells) = self.rows.get(row_index) else {
                continue;
            };
            let bg = if selected_row == Some(row_index) {
                accent_bg(theme)
            } else if row_index % 2 == 0 {
                theme.current_line
            } else {
                raised(theme)
            };
            let mut row_cells: Vec<Element<'_, ComponentEvent>> = Vec::new();
            for index in 0..self.headers.len() {
                row_cells.push(
                    container(themed_text(
                        cells.get(index).cloned().unwrap_or_default(),
                        12.5,
                        theme.foreground,
                    ))
                    .padding([6, 10])
                    .width(Length::FillPortion(1))
                    .into(),
                );
            }
            let identity = cells.first().cloned().unwrap_or_default();
            children.push(
                button(row(row_cells))
                    .padding(0)
                    .width(Length::Fill)
                    .height(window.row_height)
                    .style(flat_button_style(theme, bg, theme.foreground, 0.0, None))
                    .on_press(ComponentEvent::Pressed(identity))
                    .into(),
            );
        }
        if window.bottom_spacer() > 0.0 {
            children.push(crate::extra::spacer(window.bottom_spacer()));
        }
        container(column(children)).width(Length::Fill).into()
    }

    /// Jalan pintas [`DataTable::view_virtual`] dari offset gulir +
    /// tinggi viewport dengan overscan 4 baris.
    pub fn view_window(
        &self,
        theme: &Theme,
        selected_row: Option<usize>,
        scroll_offset: f32,
        viewport_height: f32,
    ) -> Element<'_, ComponentEvent> {
        let window = crate::extra::VirtualWindow::new(
            self.rows.len(),
            Self::ROW_HEIGHT,
            viewport_height,
            scroll_offset,
            4,
        );
        self.view_virtual(theme, selected_row, window)
    }
}

impl TextField {
    /// Gambar kolom masukan iced; ketikan melaporkan
    /// `TextChanged(placeholder, nilai)`, Enter melaporkan
    /// `Submitted(placeholder, nilai)`. Mode `secret` menyamarkan teks,
    /// `error` ditampilkan merah di bawah kolom, nonaktif tidak memasang
    /// handler.
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        let identity = if self.placeholder.is_empty() {
            "TextField".to_string()
        } else {
            self.placeholder.clone()
        };
        let disabled = self.disabled;
        let has_error = self.error.is_some();
        let style_theme = theme.clone();
        let context = render_context();
        let input = text_input(&self.placeholder, &self.value)
            .secure(self.secret)
            .size(context_font_size(13.0))
            .padding([8.0, 11.0])
            .width(Length::Fill)
            .on_input_maybe((!disabled).then(|| {
                let identity = identity.clone();
                move |value: String| ComponentEvent::TextChanged(identity.clone(), value)
            }))
            .on_submit_maybe(
                (!disabled).then(|| ComponentEvent::Submitted(identity, self.value.clone())),
            )
            .style(move |_, status| {
                let border_color = if has_error {
                    style_theme.syntax.error
                } else if matches!(status, text_input::Status::Focused { .. }) {
                    style_theme.accent
                } else {
                    style_theme.border
                };
                text_input::Style {
                    background: Background::Color(iced_color(style_theme.background)),
                    border: Border {
                        color: iced_color(border_color),
                        width: 1.0,
                        radius: 7.0.into(),
                    },
                    icon: iced_color(style_theme.line_number),
                    // Placeholder ikut warna override tetapi tetap
                    // lebih redup dari nilai yang diketik.
                    placeholder: iced_color(
                        context
                            .and_then(|context| context.foreground())
                            .map_or(style_theme.line_number, |color| {
                                color.with_alpha((f32::from(color.a) * 0.6).round() as u8)
                            }),
                    ),
                    value: iced_color(context_text_color_for(
                        context,
                        if disabled {
                            style_theme.line_number
                        } else {
                            style_theme.foreground
                        },
                        if disabled {
                            ComponentState::Disabled
                        } else if matches!(status, text_input::Status::Focused { .. }) {
                            ComponentState::Focused
                        } else {
                            ComponentState::Enabled
                        },
                    )),
                    selection: iced_color(style_theme.selection),
                }
            });
        let mut children: Vec<Element<'_, ComponentEvent>> = vec![input.into()];
        if let Some(error) = &self.error {
            children.push(themed_text(error.clone(), 12.0, theme.syntax.error));
        }
        column(children).spacing(4).width(Length::Fill).into()
    }
}

/// Nama seluruh komponen dalam katalog, urut per gelombang pengerjaan.
pub const CATALOG: &[&str] = &[
    "Label",
    "Icon",
    "Divider",
    "Avatar",
    "Chip",
    "Button",
    "IconButton",
    "Toggle",
    "Switch",
    "Checkbox",
    "Tooltip",
    "Tab",
    "TabBar",
    "List",
    "TreeView",
    "Scrollbar",
    "Dropdown",
    "ContextMenu",
    "Popover",
    "Modal",
    "Notification",
    "Banner",
    "Callout",
    "DataTable",
    "TextField",
    "ProgressBar",
    "Spinner",
    "Slider",
    "RadioGroup",
    "SegmentedControl",
    "Breadcrumb",
    "Pagination",
    "Accordion",
    "Splitter",
    "Thumbnail",
    "MarkdownPreview",
    "Facepile",
    "ParticipantAvatar",
    "AgentPanel",
    "KeybindingDisplay",
    "DiagnosticIndicator",
    "GitStatusIndicator",
    "GitLogGraph",
    "Gutter",
    "Minimap",
    "InlineDiagnostics",
    "CompletionPopup",
    "HoverPopup",
    "FindReplaceBar",
    "CodeEditor",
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
    "Select",
    "NumberInput",
    "ColorPicker",
    "RangeSlider",
    "SplitButton",
    "ButtonGroup",
    "FabMenu",
    "SideSheet",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wave1() {
        assert_eq!(
            Avatar {
                name: "Ringga Mungo".into()
            }
            .initials(),
            "RM"
        );
        assert_eq!(Size::Medium.height(), 28.0);
    }

    #[test]
    fn wave2() {
        let mut toggle = Toggle::default();
        assert!(toggle.flip());
        assert!(!Button::new("x").disabled);
    }

    #[test]
    fn wave3() {
        let mut tab_bar = TabBar {
            tabs: vec![
                Tab {
                    title: "a".into(),
                    dirty: false,
                    closable: true,
                },
                Tab {
                    title: "b".into(),
                    dirty: true,
                    closable: true,
                },
            ],
            active: 1,
        };
        assert!(tab_bar.close(1));
        assert_eq!(tab_bar.active, 0);

        let node = TreeNode {
            label: "r".into(),
            expanded: true,
            children: vec![TreeNode {
                label: "c".into(),
                expanded: false,
                children: vec![],
            }],
        };
        assert_eq!(node.visible_count(), 2);
    }

    #[test]
    fn wave4() {
        let mut menu = Menu {
            items: vec![
                MenuItem::new("A"),
                MenuItem::separator(),
                MenuItem::new("B"),
            ],
            open: true,
            highlighted: 0,
        };
        menu.next();
        assert_eq!(menu.highlighted, 2);
    }

    #[test]
    fn wave5() {
        let mut table = DataTable {
            headers: vec!["n".into()],
            rows: vec![vec!["b".into()], vec!["a".into()]],
            sort_column: None,
            ascending: true,
        };
        table.sort_by(0);
        assert_eq!(table.rows[0][0], "a");

        let field = TextField {
            value: "rahasia".into(),
            secret: true,
            ..Default::default()
        };
        assert_eq!(field.display(), "•••••••");
    }

    #[test]
    fn enhanced_component_helpers() {
        let mut checkbox = Checkbox::new("Opsi");
        checkbox.set_indeterminate();
        assert!(checkbox.indeterminate && !checkbox.checked);
        assert!(checkbox.toggle());
        assert!(!checkbox.indeterminate);

        let mut bar = TabBar::default();
        assert_eq!(bar.add(Tab::new("a.rs")), 0);
        assert_eq!(bar.add(Tab::new("b.rs")), 1);
        assert_eq!(bar.activate_next(), 0);
        assert_eq!(bar.activate_previous(), 1);

        let mut list = List {
            items: vec![ListItem::new("x"), ListItem::new("y")],
            highlighted: Some(1),
        };
        assert_eq!(list.select_highlighted(), Some(1));
        assert!(list.items[1].selected && !list.items[0].selected);

        let mut tree = TreeNode::new("root");
        tree.children.push(TreeNode::new("README.md"));
        let mut sub = TreeNode::new("sub");
        sub.children.push(TreeNode::new("leaf.rs"));
        tree.children.push(sub);
        assert_eq!(tree.toggle_visible_at(0), Some(true));
        assert_eq!(tree.visible_entries().len(), 3);
        assert_eq!(tree.toggle_visible_at(1), None);
        assert_eq!(tree.toggle_visible_at(2), Some(true));
        assert_eq!(tree.visible_entries().len(), 4);
        assert_eq!(tree.toggle_visible_at(3), None);

        let mut scroll = Scrollbar {
            position: 0.2,
            viewport_ratio: 0.5,
            visible: true,
        };
        assert!((scroll.scroll_by(0.9) - 1.0).abs() < 0.001);

        let mut input = TextField::new("placeholder");
        input.set_value("halo");
        assert!(input.toggle_secret());
        assert_eq!(input.display(), "••••");
        input.clear();
        assert_eq!(input.value, "");
    }

    #[test]
    fn keyboard_list_menu_tabbar() {
        use crate::general::Key;
        let mut list = List {
            items: vec![
                ListItem::new("a"),
                ListItem {
                    disabled: true,
                    ..ListItem::new("b")
                },
                ListItem::new("c"),
            ],
            highlighted: None,
        };
        assert!(list.handle_key(Key::Down));
        assert_eq!(list.highlighted, Some(0));
        assert!(list.handle_key(Key::Down));
        assert_eq!(list.highlighted, Some(2));
        assert!(list.handle_key(Key::Enter));
        assert!(list.items[2].selected);
        assert!(list.handle_key(Key::Escape));
        assert_eq!(list.highlighted, None);

        let mut menu = Menu {
            items: vec![MenuItem::new("A"), MenuItem::new("B")],
            open: false,
            highlighted: 0,
        };
        assert!(!menu.handle_key(Key::Down));
        menu.show();
        assert!(menu.handle_key(Key::Down));
        assert_eq!(menu.highlighted, 1);
        assert!(menu.handle_key(Key::Escape));
        assert!(!menu.open);

        let mut bar = TabBar {
            tabs: vec![Tab::new("a.rs"), Tab::new("b.rs")],
            active: 0,
        };
        assert!(bar.handle_key(Key::Right));
        assert_eq!(bar.active, 1);
        assert!(bar.handle_key(Key::Home));
        assert_eq!(bar.active, 0);
    }

    #[test]
    fn virtual_window_tree_dan_tabel() {
        let mut root = TreeNode::new("root");
        root.expanded = true;
        for index in 0..1_000 {
            root.children
                .push(TreeNode::new(format!("berkas-{index}.rs")));
        }
        assert_eq!(root.visible_count(), 1_001);
        let rows = root.visible_window(500, 510);
        assert_eq!(rows.len(), 10);
        assert_eq!(rows[0].0, 500);
        assert_eq!(rows[0].3, "root/berkas-499.rs");
        assert_eq!(rows[9].3, "root/berkas-508.rs");

        let window = crate::extra::VirtualWindow::new(
            root.visible_count(),
            TreeNode::ROW_HEIGHT,
            280.0,
            14_000.0,
            2,
        );
        assert!(window.len() <= 14);
        assert_eq!(
            root.visible_window(window.start, window.end).len(),
            window.len()
        );
    }

    #[test]
    fn catalog_complete() {
        assert_eq!(CATALOG.len(), 76);
    }

    #[test]
    fn tree_view_virtual_and_scrollbar_nan_safe() {
        let theme = Theme::hutan_malam();
        let mut root = TreeNode::new("root");
        root.expanded = true;
        root.children.push(TreeNode::new("main.rs"));
        let window = crate::extra::VirtualWindow::all(root.visible_count(), TreeNode::ROW_HEIGHT);
        let mut override_style = StyleOverride {
            font_size: Some(15.0),
            ..Default::default()
        };
        override_style.colors.enabled.foreground = Some(Color::rgb(0x11, 0xEE, 0x44));
        let context = RenderStyleContext::from_override(&override_style, &theme, Some(12.0));
        with_render_context(context, || {
            let _ = root.view_virtual(&theme, window);
        });

        let bar = ScrollbarProgram {
            position: f32::NAN,
            viewport_ratio: f32::INFINITY,
            horizontal: false,
            track: iced::Color::BLACK,
            thumb: iced::Color::WHITE,
        };
        assert_eq!(bar.safe_position(), 0.0);
        assert_eq!(bar.safe_ratio(), 0.0);
        let bounds = iced::Rectangle::new(Point::ORIGIN, IcedSize::new(10.0, 100.0));
        assert_eq!(bar.value_at(bounds, Point::new(f32::NAN, 50.0)), 0.0);
        assert!((0.0..=1.0).contains(&bar.value_at(bounds, Point::new(0.0, 50.0))));
    }
}
