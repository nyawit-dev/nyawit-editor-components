//! Katalog komponen UI Nyawit, implementasi clean-room sendiri.
//!
//! Model komponen framework-agnostic: state, perilaku, dan token tampilan
//! tema Hutan. Adapter GPUI/terminal menerjemahkannya ke render native.
//!
//! Setiap komponen di sini hanya menyimpan state dan logika interaksi
//! (mis. navigasi menu, pengurutan tabel, inisial avatar); menggambarnya
//! adalah tugas adapter, sehingga katalog yang sama bisa dipakai di
//! terminal maupun jendela native.

#![allow(missing_docs)]

use nyawit_editor_theme::{Color, Theme};

pub mod collab;
pub mod editor_advanced;
pub mod general;
pub mod git_graph;
pub mod material3;
pub mod style;

pub use style::{
    ComponentColors, ComponentState, ComponentStyle, CornerRadius, Density, Padding, ResolvedStyle,
    Scale, StateColors, StyleExt, StyleOverride, Styled, TransformOrigin,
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

/// Ikon bernama (adapter memetakan nama ke aset ikonnya).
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

/// Avatar pengguna; adapter menggambar inisial bila tidak ada foto.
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
        let (background, foreground, shadow, border) = match self.variant {
            ButtonVariant::Filled => (theme.primary, theme.on_primary, false, None),
            ButtonVariant::Surface => (theme.surface_variant, theme.primary, true, None),
            ButtonVariant::Tonal => (
                theme.primary_container,
                theme.on_primary_container,
                false,
                None,
            ),
            ButtonVariant::Outlined => (
                theme.background.with_alpha(0),
                theme.primary,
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
            self.active = self.active.saturating_sub(1);
        }
        true
    }

    /// Tambahkan tab baru dan langsung aktifkan; mengembalikan indeksnya.
    pub fn add(&mut self, tab: Tab) -> usize {
        self.tabs.push(tab);
        self.active = self.tabs.len() - 1;
        self.active
    }

    /// Pindah ke tab berikutnya, berputar ke awal.
    pub fn activate_next(&mut self) -> usize {
        if !self.tabs.is_empty() {
            self.active = (self.active + 1) % self.tabs.len();
        }
        self.active
    }

    /// Pindah ke tab sebelumnya, berputar ke akhir.
    pub fn activate_previous(&mut self) -> usize {
        if !self.tabs.is_empty() {
            self.active = if self.active == 0 {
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

    fn step(&mut self, delta: isize) -> Option<usize> {
        let len = self.items.len();
        if len == 0 || self.items.iter().all(|item| item.disabled) {
            self.highlighted = None;
            return None;
        }
        let mut index = match self.highlighted {
            Some(current) => current as isize,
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

    /// Daftar simpul terlihat beserta kedalamannya (0 untuk simpul ini),
    /// sehingga adapter dapat mengetahui apakah tiap baris punya anak dan
    /// sedang terbuka.
    pub fn visible_entries(&self) -> Vec<(usize, &TreeNode)> {
        let mut entries = Vec::new();
        self.collect_entries(0, &mut entries);
        entries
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

/// Nama katalog untuk [`Menu`] yang dibuka dari tombol.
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
    fn catalog_complete() {
        assert_eq!(CATALOG.len(), 67);
    }
}
