//! Komponen umum katalog Nyawit: indikator, pilihan, navigasi, dan pratinjau.
//!
//! Seperti modul katalog lainnya, berkas ini menyimpan state dan
//! perilaku bertema Hutan sekaligus menggambar dirinya sendiri secara
//! native di iced lewat metode `view(&self, theme)` di bagian bawah
//! berkas, tanpa lapisan adapter. Komponen di sini mengurus nilai,
//! fokus, navigasi keyboard, keadaan nonaktif, dan penjepitan
//! (clamping) nilai; interaksi view dilaporkan sebagai
//! [`crate::native::ComponentEvent`].

use crate::motion::{duration, indeterminate_canvas, IndeterminateKind};
use crate::native::{
    accent_bg, context_font_size, context_text_color, context_text_color_for, faint, hover,
    iced_color, icon_glyph, muted, muted_text, on_accent, raised, render_context, surface_style,
    themed_text, ComponentEvent,
};
use crate::style::ComponentState;
use crate::{Size, Tone};
use iced::font::{Style as FontStyle, Weight};
use iced::widget::{
    button, column, container, image as image_widget, progress_bar, radio, rich_text, row,
    slider as slider_widget, slider, span, text, vertical_slider, Space,
};
use iced::{Alignment, Background, Border, ContentFit, Element, Font, Length, Padding, Shadow};
use nyawit_editor_theme::{Color, Theme};

/// Tombol keyboard yang dipahami komponen interaktif di modul ini.
///
/// Aplikasi menerjemahkan peristiwa keyboard native ke nilai ini, lalu
/// memanggil `handle_key` pada komponen yang sedang fokus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
    PageUp,
    PageDown,
    Enter,
    Space,
    Escape,
    /// Tab: pindah fokus ke komponen berikutnya (lihat
    /// `crate::extra::FocusOrder`).
    Tab,
    /// Shift+Tab: pindah fokus ke komponen sebelumnya.
    BackTab,
}

/// Arah susunan komponen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Orientation {
    /// Berderet mendatar, kiri ke kanan.
    #[default]
    Horizontal,
    /// Berderet tegak, atas ke bawah.
    Vertical,
}

fn clamp_finite(value: f32, min: f32, max: f32) -> f32 {
    // Batas NaN (field publik bisa diisi apa saja) tidak boleh membuat
    // f32::clamp panik: perlakukan sebagai 0 dan urutkan batasnya.
    let min = if min.is_nan() { 0.0 } else { min };
    let max = if max.is_nan() { min } else { max };
    let (min, max) = if min <= max { (min, max) } else { (max, min) };
    if value.is_nan() {
        min
    } else {
        value.clamp(min, max)
    }
}

fn format_number(value: f32) -> String {
    if value.fract() == 0.0 && value.abs() < 1_000_000.0 {
        format!("{}", value as i64)
    } else {
        let text = format!("{value:.2}");
        text.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

/// Batang kemajuan (progress bar), tertentu atau tak tentu (indeterminate).
#[derive(Debug, Clone, PartialEq)]
pub struct ProgressBar {
    /// Fraksi kemajuan, selalu dijepit ke 0.0..=1.0.
    pub value: f32,
    pub tone: Tone,
    pub size: Size,
    pub label: Option<String>,
    pub show_percent: bool,
    /// Kemajuan tidak diketahui; view menggambar bar tak tentu statis.
    pub indeterminate: bool,
    pub disabled: bool,
}

impl Default for ProgressBar {
    fn default() -> Self {
        Self::new(0.0)
    }
}

impl ProgressBar {
    /// Batang kemajuan dengan fraksi awal `value` (0.0..=1.0, dijepit).
    pub fn new(value: f32) -> Self {
        Self {
            value: clamp_finite(value, 0.0, 1.0),
            tone: Tone::Accent,
            size: Size::default(),
            label: None,
            show_percent: false,
            indeterminate: false,
            disabled: false,
        }
    }

    /// Batang kemajuan tak tentu, untuk pekerjaan yang durasinya tak diketahui.
    pub fn indeterminate() -> Self {
        Self {
            indeterminate: true,
            ..Self::new(0.0)
        }
    }

    /// Tetapkan fraksi kemajuan; nilai di luar 0.0..=1.0 dijepit,
    /// `NaN` dianggap 0.0. Mengembalikan fraksi sesudahnya.
    pub fn set_value(&mut self, value: f32) -> f32 {
        self.value = clamp_finite(value, 0.0, 1.0);
        self.value
    }

    /// Tetapkan kemajuan dari persen 0..=100 (dijepit).
    pub fn set_percent(&mut self, percent: f32) -> f32 {
        self.set_value(percent / 100.0)
    }

    /// Majukan (atau mundurkan, bila negatif) sebesar `delta` fraksi.
    pub fn advance(&mut self, delta: f32) -> f32 {
        if self.disabled || delta.is_nan() {
            return self.value;
        }
        self.set_value(self.value + delta)
    }

    /// Fraksi kemajuan saat ini, 0.0..=1.0.
    pub fn fraction(&self) -> f32 {
        clamp_finite(self.value, 0.0, 1.0)
    }

    /// Persen kemajuan saat ini, 0.0..=100.0.
    pub fn percent(&self) -> f32 {
        self.fraction() * 100.0
    }

    /// Teks persen bulat, mis. `"42%"`.
    pub fn percent_text(&self) -> String {
        format!("{}%", self.percent().round() as i64)
    }

    /// Apakah kemajuan sudah penuh.
    pub fn is_complete(&self) -> bool {
        !self.indeterminate && self.fraction() >= 1.0
    }

    /// Lebar bagian terisi untuk jalur (track) sepanjang `track` piksel logis.
    /// Pada mode tak tentu mengembalikan 0.0 karena view menggambar segmen statis.
    pub fn filled_width(&self, track: f32) -> f32 {
        if self.indeterminate {
            0.0
        } else {
            track.max(0.0) * self.fraction()
        }
    }

    /// Kembalikan ke 0%.
    pub fn reset(&mut self) {
        self.value = 0.0;
    }

    /// Tandai selesai (100%) dan keluar dari mode tak tentu.
    pub fn complete(&mut self) {
        self.value = 1.0;
        self.indeterminate = false;
    }
}

/// Indikator berputar untuk pekerjaan yang sedang berjalan.
#[derive(Debug, Clone, PartialEq)]
pub struct Spinner {
    /// Sudut putaran saat ini dalam derajat, selalu 0.0..360.0.
    pub angle_degrees: f32,
    /// Kecepatan putaran dalam derajat per detik.
    pub speed_degrees_per_second: f32,
    pub size: Size,
    pub tone: Tone,
    pub running: bool,
    pub label: Option<String>,
}

impl Default for Spinner {
    fn default() -> Self {
        Self::new()
    }
}

impl Spinner {
    /// Spinner berjalan dengan kecepatan satu putaran per detik.
    pub fn new() -> Self {
        Self {
            angle_degrees: 0.0,
            speed_degrees_per_second: 360.0,
            size: Size::default(),
            tone: Tone::Accent,
            running: true,
            label: None,
        }
    }

    /// Mulai berputar.
    pub fn start(&mut self) {
        self.running = true;
    }

    /// Berhenti berputar; sudut terakhir dipertahankan.
    pub fn stop(&mut self) {
        self.running = false;
    }

    /// Balik keadaan berjalan; mengembalikan keadaan sesudahnya.
    pub fn toggle(&mut self) -> bool {
        self.running = !self.running;
        self.running
    }

    /// Majukan putaran sebesar `delta_seconds` detik (negatif diabaikan).
    /// Mengembalikan sudut sesudahnya, terbungkus ke 0.0..360.0.
    pub fn tick(&mut self, delta_seconds: f32) -> f32 {
        if self.running && delta_seconds.is_finite() && delta_seconds > 0.0 {
            self.angle_degrees = (self.angle_degrees
                + self.speed_degrees_per_second * delta_seconds)
                .rem_euclid(360.0);
        }
        self.angle_degrees
    }

    /// Posisi putaran sebagai fraksi 0.0..1.0 dari satu putaran penuh.
    pub fn fraction(&self) -> f32 {
        self.angle_degrees.rem_euclid(360.0) / 360.0
    }

    /// Kembalikan sudut ke 0 derajat.
    pub fn reset(&mut self) {
        self.angle_degrees = 0.0;
    }
}

/// Penggeser nilai (slider) dalam rentang `min`..=`max` dengan langkah `step`.
#[derive(Debug, Clone, PartialEq)]
pub struct Slider {
    pub value: f32,
    pub min: f32,
    pub max: f32,
    /// Jarak antar nilai yang sah; 0.0 berarti nilai bebas tanpa jepretan.
    pub step: f32,
    pub size: Size,
    pub tone: Tone,
    pub disabled: bool,
    pub label: Option<String>,
    pub show_value: bool,
}

impl Default for Slider {
    fn default() -> Self {
        Self::new(0.0, 0.0, 100.0)
    }
}

impl Slider {
    /// Slider bernilai `value` dalam rentang `min`..=`max`.
    ///
    /// Rentang terbalik ditukar, nilai dijepit ke rentang, dan langkah
    /// awal adalah seperseratus rentang (atau 1.0 untuk rentang kosong).
    pub fn new(value: f32, min: f32, max: f32) -> Self {
        let (min, max) = if min <= max { (min, max) } else { (max, min) };
        let range = max - min;
        let mut slider = Self {
            value: min,
            min,
            max,
            step: if range > 0.0 { range / 100.0 } else { 1.0 },
            size: Size::default(),
            tone: Tone::Accent,
            disabled: false,
            label: None,
            show_value: false,
        };
        slider.set_value(value);
        slider
    }

    /// Tetapkan langkah jepretan; nilai saat ini dijepret ulang.
    /// Langkah negatif atau `NaN` dianggap 0.0 (nilai bebas).
    pub fn with_step(mut self, step: f32) -> Self {
        self.step = if step.is_finite() && step > 0.0 {
            step
        } else {
            0.0
        };
        let value = self.value;
        self.set_value(value);
        self
    }

    fn snap(&self, value: f32) -> f32 {
        let clamped = clamp_finite(value, self.min, self.max);
        if self.step <= 0.0 || clamped == self.min || clamped == self.max {
            return clamped;
        }
        let steps = ((clamped - self.min) / self.step).round();
        clamp_finite(self.min + steps * self.step, self.min, self.max)
    }

    /// Tetapkan nilai: dijepit ke rentang dan dijepret ke langkah terdekat.
    /// Mengembalikan nilai sesudahnya. Slider nonaktif tidak berubah.
    pub fn set_value(&mut self, value: f32) -> f32 {
        if !self.disabled {
            self.value = self.snap(value);
        }
        self.value
    }

    /// Posisi nilai sebagai fraksi 0.0..=1.0 dari rentang.
    pub fn fraction(&self) -> f32 {
        let range = self.max - self.min;
        if range <= 0.0 {
            0.0
        } else {
            clamp_finite((self.value - self.min) / range, 0.0, 1.0)
        }
    }

    /// Tetapkan nilai dari fraksi 0.0..=1.0 (dijepit dan dijepret).
    pub fn set_fraction(&mut self, fraction: f32) -> f32 {
        let fraction = clamp_finite(fraction, 0.0, 1.0);
        self.set_value(self.min + fraction * (self.max - self.min))
    }

    /// Naikkan satu langkah; mengembalikan nilai sesudahnya.
    pub fn increment(&mut self) -> f32 {
        self.increment_by(1)
    }

    /// Turunkan satu langkah; mengembalikan nilai sesudahnya.
    pub fn decrement(&mut self) -> f32 {
        self.increment_by(-1)
    }

    /// Geser sebanyak `steps` langkah (boleh negatif), dijepit ke rentang.
    pub fn increment_by(&mut self, steps: i32) -> f32 {
        let unit = if self.step > 0.0 {
            self.step
        } else {
            (self.max - self.min) / 100.0
        };
        self.set_value(self.value + unit * steps as f32)
    }

    /// Lompat ke nilai minimum.
    pub fn to_min(&mut self) -> f32 {
        self.set_value(self.min)
    }

    /// Lompat ke nilai maksimum.
    pub fn to_max(&mut self) -> f32 {
        self.set_value(self.max)
    }

    /// Jarak ibu jari (thumb) dari awal jalur sepanjang `track` piksel logis.
    pub fn thumb_offset(&self, track: f32) -> f32 {
        track.max(0.0) * self.fraction()
    }

    /// Teks nilai ringkas, mis. `"42"` atau `"3.5"`.
    pub fn value_text(&self) -> String {
        format_number(self.value)
    }

    /// Tangani keyboard: panah menggeser satu langkah, PageUp/PageDown
    /// sepuluh langkah, Home/End ke ujung. `true` bila nilai berubah.
    pub fn handle_key(&mut self, key: Key) -> bool {
        if self.disabled {
            return false;
        }
        let before = self.value;
        match key {
            Key::Right | Key::Up => {
                self.increment();
            }
            Key::Left | Key::Down => {
                self.decrement();
            }
            Key::PageUp => {
                self.increment_by(10);
            }
            Key::PageDown => {
                self.increment_by(-10);
            }
            Key::Home => {
                self.to_min();
            }
            Key::End => {
                self.to_max();
            }
            Key::Enter | Key::Space | Key::Escape | Key::Tab | Key::BackTab => {}
        }
        self.value != before
    }
}

/// Satu pilihan dalam [`RadioGroup`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RadioButton {
    pub label: String,
    /// Nilai yang dilaporkan saat pilihan ini terpilih.
    pub value: String,
    pub disabled: bool,
}

impl RadioButton {
    /// Pilihan berlabel `label` yang nilainya sama dengan labelnya.
    pub fn new(label: impl Into<String>) -> Self {
        let label = label.into();
        Self {
            value: label.clone(),
            label,
            disabled: false,
        }
    }

    /// Pilihan dengan nilai terpisah dari label tampilannya.
    pub fn with_value(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            disabled: false,
        }
    }
}

/// Kelompok pilihan radio: tepat satu pilihan terpilih pada satu waktu.
///
/// Navigasi panah memindahkan fokus sekaligus memilih, mengikuti perilaku
/// radio standar; pilihan nonaktif selalu dilewati.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RadioGroup {
    pub options: Vec<RadioButton>,
    pub selected: Option<usize>,
    pub focused: Option<usize>,
    pub orientation: Orientation,
    pub size: Size,
    pub disabled: bool,
    pub label: Option<String>,
}

impl Default for RadioGroup {
    fn default() -> Self {
        Self::new(Vec::new())
    }
}

impl RadioGroup {
    /// Kelompok dari pilihan yang diberikan; pilihan aktif pertama
    /// langsung terpilih dan terfokus. Tanpa pilihan aktif, tidak ada
    /// yang terpilih.
    pub fn new(options: Vec<RadioButton>) -> Self {
        let first = options.iter().position(|option| !option.disabled);
        Self {
            options,
            selected: first,
            focused: first,
            orientation: Orientation::Vertical,
            size: Size::default(),
            disabled: false,
            label: None,
        }
    }

    /// Kelompok dari label-label sederhana.
    pub fn from_labels<I, S>(labels: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        Self::new(labels.into_iter().map(RadioButton::new).collect())
    }

    /// Pilihan yang sedang terpilih, bila ada.
    pub fn selected_option(&self) -> Option<&RadioButton> {
        self.selected.and_then(|index| self.options.get(index))
    }

    /// Nilai pilihan terpilih, bila ada.
    pub fn selected_value(&self) -> Option<&str> {
        self.selected_option().map(|option| option.value.as_str())
    }

    /// Apakah pilihan pada indeks `index` yang terpilih.
    pub fn is_selected(&self, index: usize) -> bool {
        self.selected == Some(index)
    }

    /// Pilih pilihan pada indeks `index` sekaligus memfokuskannya.
    /// `false` bila kelompok/pilihan nonaktif atau indeks di luar jangkauan.
    pub fn select(&mut self, index: usize) -> bool {
        if self.disabled {
            return false;
        }
        match self.options.get(index) {
            Some(option) if !option.disabled => {
                self.selected = Some(index);
                self.focused = Some(index);
                true
            }
            _ => false,
        }
    }

    /// Pilih pilihan pertama yang nilainya `value`.
    pub fn select_value(&mut self, value: &str) -> bool {
        match self
            .options
            .iter()
            .position(|option| option.value == value && !option.disabled)
        {
            Some(index) => self.select(index),
            None => false,
        }
    }

    fn step(&mut self, delta: isize) -> Option<usize> {
        let len = self.options.len();
        if self.disabled || len == 0 || self.options.iter().all(|option| option.disabled) {
            return None;
        }
        let mut index = match self.focused.or(self.selected) {
            Some(current) => (current % len) as isize,
            None if delta > 0 => -1,
            None => len as isize,
        };
        loop {
            index = (index + delta).rem_euclid(len as isize);
            if !self.options[index as usize].disabled {
                break;
            }
        }
        self.select(index as usize);
        self.selected
    }

    /// Pindah ke pilihan aktif berikutnya (berputar) dan memilihnya.
    pub fn select_next(&mut self) -> Option<usize> {
        self.step(1)
    }

    /// Pindah ke pilihan aktif sebelumnya (berputar) dan memilihnya.
    pub fn select_previous(&mut self) -> Option<usize> {
        self.step(-1)
    }

    /// Tangani keyboard sesuai arah susunan: panah memindah pilihan,
    /// Home/End ke pilihan aktif pertama/terakhir, Space/Enter memilih
    /// yang terfokus. `true` bila pilihan berubah atau terkonfirmasi.
    pub fn handle_key(&mut self, key: Key) -> bool {
        if self.disabled {
            return false;
        }
        let before = self.selected;
        match key {
            Key::Right | Key::Down => {
                self.select_next();
            }
            Key::Left | Key::Up => {
                self.select_previous();
            }
            Key::Home => {
                if let Some(first) = self.options.iter().position(|option| !option.disabled) {
                    self.select(first);
                }
            }
            Key::End => {
                if let Some(last) = self.options.iter().rposition(|option| !option.disabled) {
                    self.select(last);
                }
            }
            Key::Space | Key::Enter => {
                if let Some(focused) = self.focused {
                    return self.select(focused);
                }
                return false;
            }
            Key::PageUp | Key::PageDown | Key::Escape | Key::Tab | Key::BackTab => return false,
        }
        self.selected != before
    }
}

/// Satu segmen dalam [`SegmentedControl`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Segment {
    pub label: String,
    pub icon: Option<String>,
    pub disabled: bool,
}

impl Segment {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            icon: None,
            disabled: false,
        }
    }
}

/// Kontrol bersegmen: deretan pilihan ringkas, satu yang aktif.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SegmentedControl {
    pub segments: Vec<Segment>,
    pub selected: Option<usize>,
    pub size: Size,
    pub tone: Tone,
    pub disabled: bool,
}

impl Default for SegmentedControl {
    fn default() -> Self {
        Self::new(Vec::new())
    }
}

impl SegmentedControl {
    /// Kontrol dari segmen yang diberikan; segmen aktif pertama terpilih.
    pub fn new(segments: Vec<Segment>) -> Self {
        let first = segments.iter().position(|segment| !segment.disabled);
        Self {
            segments,
            selected: first,
            size: Size::default(),
            tone: Tone::default(),
            disabled: false,
        }
    }

    /// Kontrol dari label-label sederhana.
    pub fn from_labels<I, S>(labels: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        Self::new(labels.into_iter().map(Segment::new).collect())
    }

    /// Segmen yang sedang terpilih, bila ada.
    pub fn selected_segment(&self) -> Option<&Segment> {
        self.selected.and_then(|index| self.segments.get(index))
    }

    /// Apakah segmen pada indeks `index` yang terpilih.
    pub fn is_selected(&self, index: usize) -> bool {
        self.selected == Some(index)
    }

    /// Pilih segmen pada indeks `index`.
    /// `false` bila kontrol/segmen nonaktif atau indeks di luar jangkauan.
    pub fn select(&mut self, index: usize) -> bool {
        if self.disabled {
            return false;
        }
        match self.segments.get(index) {
            Some(segment) if !segment.disabled => {
                self.selected = Some(index);
                true
            }
            _ => false,
        }
    }

    fn step(&mut self, delta: isize) -> Option<usize> {
        let len = self.segments.len();
        if self.disabled || len == 0 || self.segments.iter().all(|segment| segment.disabled) {
            return None;
        }
        let mut index = match self.selected {
            Some(current) => (current % len) as isize,
            None if delta > 0 => -1,
            None => len as isize,
        };
        loop {
            index = (index + delta).rem_euclid(len as isize);
            if !self.segments[index as usize].disabled {
                break;
            }
        }
        self.select(index as usize);
        self.selected
    }

    /// Pindah ke segmen aktif berikutnya, berputar ke awal.
    pub fn select_next(&mut self) -> Option<usize> {
        self.step(1)
    }

    /// Pindah ke segmen aktif sebelumnya, berputar ke akhir.
    pub fn select_previous(&mut self) -> Option<usize> {
        self.step(-1)
    }

    /// Tangani keyboard: Left/Right berpindah segmen, Home/End ke ujung.
    /// `true` bila pilihan berubah.
    pub fn handle_key(&mut self, key: Key) -> bool {
        if self.disabled {
            return false;
        }
        let before = self.selected;
        match key {
            Key::Right | Key::Down => {
                self.select_next();
            }
            Key::Left | Key::Up => {
                self.select_previous();
            }
            Key::Home => {
                if let Some(first) = self.segments.iter().position(|segment| !segment.disabled) {
                    self.select(first);
                }
            }
            Key::End => {
                if let Some(last) = self.segments.iter().rposition(|segment| !segment.disabled) {
                    self.select(last);
                }
            }
            Key::PageUp
            | Key::PageDown
            | Key::Enter
            | Key::Space
            | Key::Escape
            | Key::Tab
            | Key::BackTab => {
                return false;
            }
        }
        self.selected != before
    }
}

/// Satu remah (crumb) dalam [`Breadcrumb`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BreadcrumbItem {
    pub label: String,
    /// Tujuan navigasi remah ini, bila ada.
    pub href: Option<String>,
    pub disabled: bool,
}

impl BreadcrumbItem {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            href: None,
            disabled: false,
        }
    }

    /// Remah yang menunjuk ke `href`.
    pub fn with_href(label: impl Into<String>, href: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            href: Some(href.into()),
            disabled: false,
        }
    }
}

/// Jejak navigasi bertingkat; remah terakhir adalah lokasi saat ini.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Breadcrumb {
    pub items: Vec<BreadcrumbItem>,
    pub separator: String,
    pub size: Size,
    pub focused: Option<usize>,
}

impl Default for Breadcrumb {
    fn default() -> Self {
        Self::new(Vec::new())
    }
}

impl Breadcrumb {
    /// Jejak dari remah yang diberikan, pemisah bawaan `"/"`.
    pub fn new(items: Vec<BreadcrumbItem>) -> Self {
        let focused = items.len().checked_sub(1);
        Self {
            items,
            separator: "/".to_string(),
            size: Size::default(),
            focused,
        }
    }

    /// Jejak dari label-label sederhana.
    pub fn from_labels<I, S>(labels: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        Self::new(labels.into_iter().map(BreadcrumbItem::new).collect())
    }

    /// Remah lokasi saat ini (yang terakhir), bila ada.
    pub fn current(&self) -> Option<&BreadcrumbItem> {
        self.items.last()
    }

    /// Semua remah sebelum lokasi saat ini.
    pub fn ancestors(&self) -> &[BreadcrumbItem] {
        self.items.split_last().map_or(&[], |(_, rest)| rest)
    }

    /// Tambahkan remah sebagai lokasi saat ini yang baru.
    pub fn push(&mut self, item: BreadcrumbItem) {
        self.items.push(item);
        self.focused = Some(self.items.len() - 1);
    }

    /// Navigasi ke remah leluhur pada indeks `index`: remah sesudahnya
    /// dibuang. `false` bila indeks di luar jangkauan, remahnya nonaktif,
    /// atau sudah merupakan lokasi saat ini.
    pub fn navigate_to(&mut self, index: usize) -> bool {
        if index + 1 >= self.items.len() {
            return false;
        }
        if self.items[index].disabled {
            return false;
        }
        self.items.truncate(index + 1);
        self.focused = Some(index);
        true
    }

    /// Indeks remah yang ditampilkan bila ruang hanya cukup untuk
    /// `max_visible` entri; `None` menandai elipsis. Remah pertama dan
    /// remah-remah terakhir selalu dipertahankan.
    pub fn visible_indices(&self, max_visible: usize) -> Vec<Option<usize>> {
        let len = self.items.len();
        if max_visible == 0 || len == 0 {
            return Vec::new();
        }
        if len <= max_visible {
            return (0..len).map(Some).collect();
        }
        if max_visible == 1 {
            return vec![Some(len - 1)];
        }
        if max_visible == 2 {
            return vec![Some(0), Some(len - 1)];
        }
        let tail = max_visible - 2;
        let mut visible = vec![Some(0), None];
        visible.extend((len - tail..len).map(Some));
        visible
    }

    /// Jalur lengkap sebagai teks, mis. `"Beranda / Proyek / Berkas"`.
    pub fn path_text(&self) -> String {
        self.items
            .iter()
            .map(|item| item.label.as_str())
            .collect::<Vec<_>>()
            .join(&format!(" {} ", self.separator))
    }

    fn focus_step(&mut self, delta: isize) -> Option<usize> {
        let len = self.items.len();
        if len == 0 || self.items.iter().all(|item| item.disabled) {
            self.focused = None;
            return None;
        }
        let mut index = match self.focused {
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
        self.focused = Some(index as usize);
        self.focused
    }

    /// Tangani keyboard: Left/Right memindah fokus antar remah aktif,
    /// Home/End ke ujung, Enter/Space menavigasi ke remah terfokus.
    /// `true` bila fokus berpindah atau navigasi terjadi.
    pub fn handle_key(&mut self, key: Key) -> bool {
        match key {
            Key::Right | Key::Down => self.focus_step(1).is_some(),
            Key::Left | Key::Up => self.focus_step(-1).is_some(),
            Key::Home => match self.items.iter().position(|item| !item.disabled) {
                Some(first) => {
                    self.focused = Some(first);
                    true
                }
                None => false,
            },
            Key::End => match self.items.iter().rposition(|item| !item.disabled) {
                Some(last) => {
                    self.focused = Some(last);
                    true
                }
                None => false,
            },
            Key::Enter | Key::Space => match self.focused {
                Some(index) => self.navigate_to(index),
                None => false,
            },
            Key::PageUp | Key::PageDown | Key::Escape | Key::Tab | Key::BackTab => false,
        }
    }
}

/// Satu entri deretan nomor halaman pada [`Pagination`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaginationItem {
    Page(usize),
    Ellipsis,
}

/// Navigasi halaman; nomor halaman berbasis 1.
///
/// Halaman 0 berarti tidak ada halaman sama sekali (`total_pages == 0`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pagination {
    pub page: usize,
    pub total_pages: usize,
    /// Jumlah item keseluruhan, bila diketahui (untuk [`Self::item_range`]).
    pub total_items: Option<usize>,
    pub page_size: usize,
    /// Nomor halaman tetangga yang ditampilkan di tiap sisi halaman aktif.
    pub sibling_count: usize,
    /// Nomor halaman yang selalu ditampilkan di tiap ujung.
    pub boundary_count: usize,
    pub size: Size,
    pub disabled: bool,
}

impl Default for Pagination {
    fn default() -> Self {
        Self::new(0)
    }
}

impl Pagination {
    /// Paginasi dengan `total_pages` halaman, mulai di halaman pertama.
    pub fn new(total_pages: usize) -> Self {
        Self {
            page: usize::from(total_pages > 0),
            total_pages,
            total_items: None,
            page_size: 20,
            sibling_count: 1,
            boundary_count: 1,
            size: Size::default(),
            disabled: false,
        }
    }

    /// Paginasi dari jumlah item dan ukuran halaman (minimal 1).
    pub fn from_items(total_items: usize, page_size: usize) -> Self {
        let page_size = page_size.max(1);
        let total_pages = total_items.div_ceil(page_size);
        Self {
            total_items: Some(total_items),
            page_size,
            ..Self::new(total_pages)
        }
    }

    /// Perbarui jumlah halaman; halaman aktif dijepit ke rentang baru.
    pub fn set_total_pages(&mut self, total_pages: usize) {
        self.total_pages = total_pages;
        self.page = if total_pages == 0 {
            0
        } else {
            self.page.clamp(1, total_pages)
        };
    }

    /// Pindah ke halaman `page` (dijepit ke 1..=`total_pages`).
    /// Mengembalikan halaman sesudahnya; nonaktif tidak berubah.
    pub fn set_page(&mut self, page: usize) -> usize {
        if !self.disabled && self.total_pages > 0 {
            self.page = page.clamp(1, self.total_pages);
        }
        self.page
    }

    /// Apakah masih ada halaman berikutnya.
    pub fn can_next(&self) -> bool {
        !self.disabled && self.page < self.total_pages
    }

    /// Apakah masih ada halaman sebelumnya.
    pub fn can_previous(&self) -> bool {
        !self.disabled && self.page > 1
    }

    /// Pindah ke halaman berikutnya; `false` bila sudah di akhir/nonaktif.
    pub fn next_page(&mut self) -> bool {
        if self.can_next() {
            self.page += 1;
            true
        } else {
            false
        }
    }

    /// Pindah ke halaman sebelumnya; `false` bila sudah di awal/nonaktif.
    pub fn previous_page(&mut self) -> bool {
        if self.can_previous() {
            self.page -= 1;
            true
        } else {
            false
        }
    }

    /// Pindah ke halaman pertama.
    pub fn first(&mut self) -> bool {
        let before = self.page;
        self.set_page(1);
        self.page != before
    }

    /// Pindah ke halaman terakhir.
    pub fn last(&mut self) -> bool {
        let before = self.page;
        self.set_page(self.total_pages);
        self.page != before
    }

    /// Rentang item halaman aktif berbasis 1, inklusif di kedua ujung,
    /// mis. `Some((21, 40))`. `None` bila jumlah item tak diketahui/kosong.
    pub fn item_range(&self) -> Option<(usize, usize)> {
        let total = self.total_items?;
        if total == 0 || self.page == 0 {
            return None;
        }
        let start = (self.page - 1) * self.page_size.max(1) + 1;
        let end = (start + self.page_size.max(1) - 1).min(total);
        Some((start, end))
    }

    /// Deretan nomor halaman yang ditampilkan, dengan elipsis untuk
    /// lompatan yang disembunyikan.
    pub fn page_numbers(&self) -> Vec<PaginationItem> {
        if self.total_pages == 0 {
            return Vec::new();
        }
        let mut pages: Vec<usize> = Vec::new();
        let mut add = |page: usize| {
            if (1..=self.total_pages).contains(&page) && !pages.contains(&page) {
                pages.push(page);
            }
        };
        // boundary/sibling raksasa (field publik) dijepit ke jumlah
        // halaman agar loop tidak berjalan selamanya / overflow.
        let boundary = self.boundary_count.min(self.total_pages);
        for page in 1..=boundary {
            add(page);
        }
        for page in self.total_pages.saturating_sub(boundary).saturating_add(1)..=self.total_pages {
            add(page);
        }
        let start = self.page.saturating_sub(self.sibling_count).max(1);
        let end = self
            .page
            .saturating_add(self.sibling_count)
            .min(self.total_pages);
        for page in start..=end {
            add(page);
        }
        pages.sort_unstable();

        let mut items = Vec::new();
        let mut previous: Option<usize> = None;
        for page in pages {
            if let Some(previous) = previous {
                if page == previous + 2 {
                    items.push(PaginationItem::Page(previous + 1));
                } else if page > previous + 2 {
                    items.push(PaginationItem::Ellipsis);
                }
            }
            items.push(PaginationItem::Page(page));
            previous = Some(page);
        }
        items
    }

    /// Tangani keyboard: Left/Right berpindah satu halaman,
    /// PageUp/PageDown sepuluh halaman, Home/End ke ujung.
    /// `true` bila halaman berubah.
    pub fn handle_key(&mut self, key: Key) -> bool {
        if self.disabled {
            return false;
        }
        match key {
            Key::Right | Key::Down => self.next_page(),
            Key::Left | Key::Up => self.previous_page(),
            Key::PageDown => {
                let before = self.page;
                self.set_page(self.page.saturating_add(10));
                self.page != before
            }
            Key::PageUp => {
                let before = self.page;
                self.set_page(self.page.saturating_sub(10).max(1));
                self.page != before
            }
            Key::Home => self.first(),
            Key::End => self.last(),
            Key::Enter | Key::Space | Key::Escape | Key::Tab | Key::BackTab => false,
        }
    }
}

/// Satu panel dalam [`Accordion`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccordionItem {
    pub title: String,
    pub body: String,
    pub expanded: bool,
    pub disabled: bool,
}

impl AccordionItem {
    pub fn new(title: impl Into<String>, body: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            body: body.into(),
            expanded: false,
            disabled: false,
        }
    }
}

/// Tumpukan panel yang bisa dibuka-tutup.
///
/// Secara bawaan hanya satu panel terbuka pada satu waktu; tetapkan
/// `allow_multiple` untuk membiarkan beberapa panel terbuka bersamaan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Accordion {
    pub items: Vec<AccordionItem>,
    pub allow_multiple: bool,
    pub focused: Option<usize>,
    pub size: Size,
}

impl Default for Accordion {
    fn default() -> Self {
        Self::new(Vec::new())
    }
}

impl Accordion {
    /// Akordeon dari panel yang diberikan; fokus awal di panel aktif pertama.
    pub fn new(items: Vec<AccordionItem>) -> Self {
        let focused = items.iter().position(|item| !item.disabled);
        Self {
            items,
            allow_multiple: false,
            focused,
            size: Size::default(),
        }
    }

    /// Akordeon dari pasangan judul dan isi.
    pub fn from_pairs<I, T, B>(pairs: I) -> Self
    where
        I: IntoIterator<Item = (T, B)>,
        T: Into<String>,
        B: Into<String>,
    {
        Self::new(
            pairs
                .into_iter()
                .map(|(title, body)| AccordionItem::new(title, body))
                .collect(),
        )
    }

    /// Indeks semua panel yang sedang terbuka.
    pub fn expanded_indices(&self) -> Vec<usize> {
        self.items
            .iter()
            .enumerate()
            .filter(|(_, item)| item.expanded)
            .map(|(index, _)| index)
            .collect()
    }

    /// Buka panel pada indeks `index`. Pada mode satu-panel, panel lain
    /// ditutup. `false` bila panel nonaktif atau indeks di luar jangkauan.
    pub fn expand(&mut self, index: usize) -> bool {
        match self.items.get(index) {
            Some(item) if !item.disabled => {}
            _ => return false,
        }
        if !self.allow_multiple {
            for item in &mut self.items {
                item.expanded = false;
            }
        }
        self.items[index].expanded = true;
        self.focused = Some(index);
        true
    }

    /// Tutup panel pada indeks `index`.
    pub fn collapse(&mut self, index: usize) -> bool {
        match self.items.get_mut(index) {
            Some(item) if !item.disabled => {
                item.expanded = false;
                true
            }
            _ => false,
        }
    }

    /// Buka panel tertutup atau tutup panel terbuka pada indeks `index`;
    /// mengembalikan keadaan terbuka sesudahnya, `None` bila ditolak.
    pub fn toggle(&mut self, index: usize) -> Option<bool> {
        let item = self.items.get(index)?;
        if item.disabled {
            return None;
        }
        if item.expanded {
            self.collapse(index);
            Some(false)
        } else {
            self.expand(index);
            Some(true)
        }
    }

    /// Buka semua panel aktif. Pada mode satu-panel hanya panel aktif
    /// pertama yang dibuka.
    pub fn expand_all(&mut self) {
        if self.allow_multiple {
            for item in &mut self.items {
                if !item.disabled {
                    item.expanded = true;
                }
            }
        } else if let Some(first) = self.items.iter().position(|item| !item.disabled) {
            self.expand(first);
        }
    }

    /// Tutup semua panel.
    pub fn collapse_all(&mut self) {
        for item in &mut self.items {
            item.expanded = false;
        }
    }

    fn focus_step(&mut self, delta: isize) -> Option<usize> {
        let len = self.items.len();
        if len == 0 || self.items.iter().all(|item| item.disabled) {
            self.focused = None;
            return None;
        }
        let mut index = match self.focused {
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
        self.focused = Some(index as usize);
        self.focused
    }

    /// Pindah fokus ke panel aktif berikutnya, berputar ke awal.
    pub fn focus_next(&mut self) -> Option<usize> {
        self.focus_step(1)
    }

    /// Pindah fokus ke panel aktif sebelumnya, berputar ke akhir.
    pub fn focus_previous(&mut self) -> Option<usize> {
        self.focus_step(-1)
    }

    /// Tangani keyboard: Up/Down memindah fokus, Home/End ke ujung,
    /// Enter/Space membuka-tutup panel terfokus.
    /// `true` bila fokus berpindah atau panel berubah.
    pub fn handle_key(&mut self, key: Key) -> bool {
        match key {
            Key::Down | Key::Right => self.focus_next().is_some(),
            Key::Up | Key::Left => self.focus_previous().is_some(),
            Key::Home => match self.items.iter().position(|item| !item.disabled) {
                Some(first) => {
                    self.focused = Some(first);
                    true
                }
                None => false,
            },
            Key::End => match self.items.iter().rposition(|item| !item.disabled) {
                Some(last) => {
                    self.focused = Some(last);
                    true
                }
                None => false,
            },
            Key::Enter | Key::Space => match self.focused {
                Some(index) => self.toggle(index).is_some(),
                None => false,
            },
            Key::PageUp | Key::PageDown | Key::Escape | Key::Tab | Key::BackTab => false,
        }
    }
}

/// Pembagi dua panel yang bisa diseret (splitter).
///
/// `ratio` adalah fraksi ruang untuk panel pertama. Susunan
/// [`Orientation::Horizontal`] berarti panel berdampingan kiri-kanan
/// dengan pembagi tegak; [`Orientation::Vertical`] bertumpuk atas-bawah.
#[derive(Debug, Clone, PartialEq)]
pub struct Splitter {
    pub orientation: Orientation,
    /// Fraksi ruang panel pertama, dijepit ke `min_ratio`..=`max_ratio`.
    pub ratio: f32,
    pub min_ratio: f32,
    pub max_ratio: f32,
    /// Langkah geser keyboard, sebagai fraksi ruang.
    pub step: f32,
    pub disabled: bool,
    pub dragging: bool,
}

impl Default for Splitter {
    fn default() -> Self {
        Self::new(0.5)
    }
}

impl Splitter {
    /// Pembagi mendatar dengan fraksi panel pertama `ratio`,
    /// dibatasi 0.1..=0.9 agar kedua panel tetap terlihat.
    pub fn new(ratio: f32) -> Self {
        let mut splitter = Self {
            orientation: Orientation::Horizontal,
            ratio: 0.5,
            min_ratio: 0.1,
            max_ratio: 0.9,
            step: 0.05,
            disabled: false,
            dragging: false,
        };
        splitter.set_ratio(ratio);
        splitter
    }

    /// Pembagi tegak (panel bertumpuk atas-bawah).
    pub fn vertical(ratio: f32) -> Self {
        Self {
            orientation: Orientation::Vertical,
            ..Self::new(ratio)
        }
    }

    fn bounds(&self) -> (f32, f32) {
        let min = clamp_finite(self.min_ratio, 0.0, 1.0);
        let max = clamp_finite(self.max_ratio, 0.0, 1.0);
        if min <= max {
            (min, max)
        } else {
            (max, min)
        }
    }

    /// Tetapkan fraksi panel pertama, dijepit ke batas min/max.
    /// Mengembalikan rasio sesudahnya; nonaktif tidak berubah.
    pub fn set_ratio(&mut self, ratio: f32) -> f32 {
        if !self.disabled {
            let (min, max) = self.bounds();
            self.ratio = clamp_finite(ratio, min, max);
        }
        self.ratio
    }

    /// Tetapkan rasio dari posisi pembagi dalam ruang sepanjang `total`.
    pub fn set_position(&mut self, position: f32, total: f32) -> f32 {
        if total > 0.0 && position.is_finite() {
            self.set_ratio(position / total)
        } else {
            self.ratio
        }
    }

    /// Ukuran panel pertama dalam ruang sepanjang `total` piksel logis.
    pub fn first_size(&self, total: f32) -> f32 {
        // Rasio NaN (field publik) tidak boleh meracuni layout.
        let ratio = if self.ratio.is_finite() {
            self.ratio.clamp(0.0, 1.0)
        } else {
            0.5
        };
        total.max(0.0) * ratio
    }

    /// Ukuran panel kedua dalam ruang sepanjang `total` piksel logis.
    pub fn second_size(&self, total: f32) -> f32 {
        total.max(0.0) - self.first_size(total)
    }

    /// Posisi pembagi dari awal ruang sepanjang `total` piksel logis.
    pub fn divider_position(&self, total: f32) -> f32 {
        self.first_size(total)
    }

    /// Geser rasio sebesar `delta` fraksi (dijepit ke batas).
    pub fn nudge(&mut self, delta: f32) -> f32 {
        if delta.is_nan() {
            self.ratio
        } else {
            self.set_ratio(self.ratio + delta)
        }
    }

    /// Kembalikan rasio ke tengah (dijepit ke batas).
    pub fn reset(&mut self) -> f32 {
        self.set_ratio(0.5)
    }

    /// Ciutkan panel pertama sampai batas minimum.
    pub fn collapse_first(&mut self) -> f32 {
        let (min, _) = self.bounds();
        self.set_ratio(min)
    }

    /// Ciutkan panel kedua sampai batas maksimum panel pertama.
    pub fn collapse_second(&mut self) -> f32 {
        let (_, max) = self.bounds();
        self.set_ratio(max)
    }

    /// Mulai menyeret pembagi; `false` bila nonaktif.
    pub fn begin_drag(&mut self) -> bool {
        if self.disabled {
            return false;
        }
        self.dragging = true;
        true
    }

    /// Seret pembagi ke `position` dalam ruang sepanjang `total`.
    /// Diabaikan bila tidak sedang menyeret.
    pub fn drag_to(&mut self, position: f32, total: f32) -> f32 {
        if self.dragging {
            self.set_position(position, total)
        } else {
            self.ratio
        }
    }

    /// Selesai menyeret.
    pub fn end_drag(&mut self) {
        self.dragging = false;
    }

    /// Tangani keyboard: panah searah susunan menggeser satu langkah,
    /// Home/End menciutkan ke batas, Escape membatalkan seretan.
    /// `true` bila rasio atau keadaan seret berubah.
    pub fn handle_key(&mut self, key: Key) -> bool {
        if self.disabled {
            return false;
        }
        let before = self.ratio;
        let step = if self.step.is_finite() && self.step > 0.0 {
            self.step
        } else {
            0.05
        };
        match (self.orientation, key) {
            (Orientation::Horizontal, Key::Right) | (Orientation::Vertical, Key::Down) => {
                self.nudge(step);
            }
            (Orientation::Horizontal, Key::Left) | (Orientation::Vertical, Key::Up) => {
                self.nudge(-step);
            }
            (_, Key::Home) => {
                self.collapse_first();
            }
            (_, Key::End) => {
                self.collapse_second();
            }
            (_, Key::Escape) if self.dragging => {
                self.end_drag();
                return true;
            }
            _ => return false,
        }
        self.ratio != before
    }
}

/// Cara gambar mengisi kotaknya.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ImageFit {
    /// Seluruh gambar terlihat, mungkin ada ruang kosong.
    #[default]
    Contain,
    /// Kotak terisi penuh, gambar mungkin terpotong.
    Cover,
    /// Gambar diregangkan tepat seukuran kotak.
    Fill,
    /// Ukuran asli gambar, dibatasi kotak.
    Original,
}

/// Kapan gambar dimuat.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ImageLoading {
    #[default]
    Eager,
    Lazy,
}

/// Keadaan pemuatan gambar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ImageState {
    #[default]
    Loading,
    Loaded,
    Failed,
}

/// Gambar dengan teks alternatif dan ukuran asli opsional.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Image {
    pub src: String,
    pub alt: String,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub fit: ImageFit,
    pub loading: ImageLoading,
    pub state: ImageState,
}

impl Image {
    /// Gambar dari `src` dengan teks alternatif `alt`, ukuran belum diketahui.
    pub fn new(src: impl Into<String>, alt: impl Into<String>) -> Self {
        Self {
            src: src.into(),
            alt: alt.into(),
            width: None,
            height: None,
            fit: ImageFit::default(),
            loading: ImageLoading::default(),
            state: ImageState::default(),
        }
    }

    /// Gambar dengan ukuran asli yang sudah diketahui.
    pub fn with_dimensions(
        src: impl Into<String>,
        alt: impl Into<String>,
        width: u32,
        height: u32,
    ) -> Self {
        Self {
            width: Some(width),
            height: Some(height),
            ..Self::new(src, alt)
        }
    }

    /// Rasio lebar terhadap tinggi, bila ukuran asli diketahui dan sah.
    pub fn aspect_ratio(&self) -> Option<f32> {
        match (self.width, self.height) {
            (Some(width), Some(height)) if width > 0 && height > 0 => {
                Some(width as f32 / height as f32)
            }
            _ => None,
        }
    }

    /// Tandai gambar selesai dimuat, mencatat ukuran aslinya.
    pub fn mark_loaded(&mut self, width: u32, height: u32) {
        self.width = Some(width);
        self.height = Some(height);
        self.state = ImageState::Loaded;
    }

    /// Tandai gambar gagal dimuat.
    pub fn mark_failed(&mut self) {
        self.state = ImageState::Failed;
    }

    /// Apakah gambar sudah termuat.
    pub fn is_loaded(&self) -> bool {
        self.state == ImageState::Loaded
    }

    /// Teks pengganti saat gambar belum/gagal tampil:
    /// teks alternatif, atau sumbernya bila alternatif kosong.
    pub fn placeholder_text(&self) -> &str {
        if self.alt.is_empty() {
            &self.src
        } else {
            &self.alt
        }
    }

    /// Ukuran tampil di dalam kotak `max_width` x `max_height` piksel
    /// logis menurut [`ImageFit`]. Tanpa ukuran asli, kotak dipakai penuh.
    pub fn display_size(&self, max_width: f32, max_height: f32) -> (f32, f32) {
        let max_width = max_width.max(0.0);
        let max_height = max_height.max(0.0);
        let (Some(width), Some(height)) = (self.width, self.height) else {
            return (max_width, max_height);
        };
        if width == 0 || height == 0 {
            return (max_width, max_height);
        }
        let (width, height) = (width as f32, height as f32);
        match self.fit {
            ImageFit::Fill => (max_width, max_height),
            ImageFit::Original => (width.min(max_width), height.min(max_height)),
            ImageFit::Contain => {
                let scale = (max_width / width).min(max_height / height);
                (width * scale, height * scale)
            }
            ImageFit::Cover => {
                let scale = (max_width / width).max(max_height / height);
                (width * scale, height * scale)
            }
        }
    }
}

/// Gambar kecil persegi yang bisa dipilih, mis. di galeri.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Thumbnail {
    pub image: Image,
    pub size: Size,
    pub selected: bool,
    pub disabled: bool,
}

impl Thumbnail {
    /// Thumbnail dari sumber dan teks alternatif gambar.
    pub fn new(src: impl Into<String>, alt: impl Into<String>) -> Self {
        Self::from_image(Image::new(src, alt))
    }

    /// Thumbnail membungkus gambar yang sudah ada; gambar dipaksa
    /// mengisi kotaknya ([`ImageFit::Cover`]).
    pub fn from_image(mut image: Image) -> Self {
        image.fit = ImageFit::Cover;
        Self {
            image,
            size: Size::default(),
            selected: false,
            disabled: false,
        }
    }

    /// Panjang sisi thumbnail dalam piksel logis menurut ukurannya.
    pub fn edge(&self) -> f32 {
        match self.size {
            Size::Small => 32.0,
            Size::Medium => 48.0,
            Size::Large => 64.0,
        }
    }

    /// Pilih thumbnail ini; `false` bila nonaktif.
    pub fn select(&mut self) -> bool {
        if self.disabled {
            return false;
        }
        self.selected = true;
        true
    }

    /// Balik keadaan terpilih; mengembalikan keadaan sesudahnya.
    /// Thumbnail nonaktif tidak berubah.
    pub fn toggle_selected(&mut self) -> bool {
        if !self.disabled {
            self.selected = !self.selected;
        }
        self.selected
    }

    /// Tangani keyboard: Enter/Space membalik pilihan.
    /// `true` bila pilihan berubah.
    pub fn handle_key(&mut self, key: Key) -> bool {
        if self.disabled || !matches!(key, Key::Enter | Key::Space) {
            return false;
        }
        let before = self.selected;
        self.toggle_selected();
        self.selected != before
    }
}

/// Sepotong teks sebaris (inline) dalam pratinjau Markdown, beserta gayanya.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MarkdownSpan {
    pub text: String,
    pub bold: bool,
    pub italic: bool,
    /// Teks kode sebaris (diapit backtick).
    pub code: bool,
    /// Tujuan tautan, atau sumber gambar bila `image` bernilai `true`.
    pub link: Option<String>,
    /// Span ini gambar; `text` adalah teks alternatifnya.
    pub image: bool,
}

impl MarkdownSpan {
    /// Span teks polos tanpa gaya.
    pub fn text(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            ..Self::default()
        }
    }

    /// Span tautan berteks `text` menuju `href`.
    pub fn link(text: impl Into<String>, href: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            link: Some(href.into()),
            ..Self::default()
        }
    }

    /// Apakah span ini tautan (bukan gambar).
    pub fn is_link(&self) -> bool {
        self.link.is_some() && !self.image
    }
}

/// Satu blok isi Markdown hasil penguraian sederhana.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MarkdownBlock {
    Heading {
        /// Tingkat judul, 1..=6.
        level: u8,
        spans: Vec<MarkdownSpan>,
    },
    Paragraph {
        spans: Vec<MarkdownSpan>,
    },
    CodeBlock {
        language: Option<String>,
        code: String,
    },
    List {
        ordered: bool,
        items: Vec<Vec<MarkdownSpan>>,
    },
    Quote {
        spans: Vec<MarkdownSpan>,
    },
    ThematicBreak,
}

fn spans_plain_text(spans: &[MarkdownSpan]) -> String {
    spans.iter().map(|span| span.text.as_str()).collect()
}

impl MarkdownBlock {
    /// Isi blok sebagai teks polos tanpa penanda Markdown.
    pub fn plain_text(&self) -> String {
        match self {
            MarkdownBlock::Heading { spans, .. }
            | MarkdownBlock::Paragraph { spans }
            | MarkdownBlock::Quote { spans } => spans_plain_text(spans),
            MarkdownBlock::CodeBlock { code, .. } => code.clone(),
            MarkdownBlock::List { ordered, items } => items
                .iter()
                .enumerate()
                .map(|(index, item)| {
                    if *ordered {
                        format!("{}. {}", index + 1, spans_plain_text(item))
                    } else {
                        format!("- {}", spans_plain_text(item))
                    }
                })
                .collect::<Vec<_>>()
                .join("\n"),
            MarkdownBlock::ThematicBreak => "---".to_string(),
        }
    }
}

fn push_span(spans: &mut Vec<MarkdownSpan>, span: MarkdownSpan) {
    if span.text.is_empty() && !span.image {
        return;
    }
    if let Some(last) = spans.last_mut() {
        if last.bold == span.bold
            && last.italic == span.italic
            && last.code == span.code
            && last.link == span.link
            && last.image == span.image
        {
            last.text.push_str(&span.text);
            return;
        }
    }
    spans.push(span);
}

fn styled_span(text: &str, bold: bool, italic: bool) -> MarkdownSpan {
    MarkdownSpan {
        text: text.to_string(),
        bold,
        italic,
        ..MarkdownSpan::default()
    }
}

fn parse_link_like(rest: &str, image: bool) -> Option<(String, String, usize)> {
    let open = if image { 2 } else { 1 };
    let inner = rest.get(open..)?;
    let close = inner.find("](")?;
    let text = &inner[..close];
    let after = &inner[close + 2..];
    let end = after.find(')')?;
    let href = after[..end].split_whitespace().next().unwrap_or_default();
    Some((
        text.to_string(),
        href.to_string(),
        open + close + 2 + end + 1,
    ))
}

fn parse_inline_inner(text: &str, bold: bool, italic: bool) -> Vec<MarkdownSpan> {
    parse_inline_depth(text, bold, italic, 0)
}

fn parse_inline_depth(text: &str, bold: bool, italic: bool, depth: usize) -> Vec<MarkdownSpan> {
    let mut spans = Vec::new();
    let mut rest = text;
    while !rest.is_empty() {
        if let Some(escaped) = rest.strip_prefix('\\') {
            if let Some(character) = escaped.chars().next() {
                if character.is_ascii_punctuation() {
                    push_span(
                        &mut spans,
                        styled_span(&character.to_string(), bold, italic),
                    );
                    rest = &escaped[character.len_utf8()..];
                    continue;
                }
            }
        }
        if rest.starts_with("![") {
            if let Some((alt, src, consumed)) = parse_link_like(rest, true) {
                push_span(
                    &mut spans,
                    MarkdownSpan {
                        text: alt,
                        bold,
                        italic,
                        link: Some(src),
                        image: true,
                        ..MarkdownSpan::default()
                    },
                );
                rest = &rest[consumed..];
                continue;
            }
        }
        if rest.starts_with('[') {
            if let Some((label, href, consumed)) = parse_link_like(rest, false) {
                push_span(
                    &mut spans,
                    MarkdownSpan {
                        text: label,
                        bold,
                        italic,
                        link: Some(href),
                        ..MarkdownSpan::default()
                    },
                );
                rest = &rest[consumed..];
                continue;
            }
        }
        if let Some(code_rest) = rest.strip_prefix('`') {
            if !code_rest.starts_with('`') {
                if let Some(end) = code_rest.find('`') {
                    push_span(
                        &mut spans,
                        MarkdownSpan {
                            text: code_rest[..end].to_string(),
                            code: true,
                            ..MarkdownSpan::default()
                        },
                    );
                    rest = &code_rest[end + 1..];
                    continue;
                }
            }
        }
        let mut handled = false;
        for marker in ["**", "__"] {
            if let Some(inner_start) = rest.strip_prefix(marker) {
                if let Some(end) = inner_start.find(marker) {
                    if end > 0 && depth < 32 {
                        for span in parse_inline_depth(&inner_start[..end], true, italic, depth + 1)
                        {
                            push_span(&mut spans, span);
                        }
                        rest = &inner_start[end + marker.len()..];
                        handled = true;
                    }
                }
                break;
            }
        }
        if handled {
            continue;
        }
        let first = rest.chars().next().unwrap_or_default();
        if first == '*' || first == '_' {
            let inner_start = &rest[first.len_utf8()..];
            let previous_is_word = spans
                .last()
                .and_then(|span| span.text.chars().last())
                .is_some_and(|character| character.is_alphanumeric());
            let intraword_underscore = first == '_'
                && previous_is_word
                && inner_start
                    .chars()
                    .next()
                    .is_some_and(|character| character.is_alphanumeric());
            if !intraword_underscore {
                if let Some(end) = inner_start.find(first) {
                    if end > 0 && depth < 32 {
                        for span in parse_inline_depth(&inner_start[..end], bold, true, depth + 1) {
                            push_span(&mut spans, span);
                        }
                        rest = &inner_start[end + first.len_utf8()..];
                        continue;
                    }
                }
            }
        }
        let chunk_end = rest[first.len_utf8()..]
            .find(['*', '_', '`', '[', '\\', '!'])
            .map_or(rest.len(), |index| index + first.len_utf8())
            .max(first.len_utf8());
        push_span(&mut spans, styled_span(&rest[..chunk_end], bold, italic));
        rest = &rest[chunk_end..];
    }
    spans
}

/// Uraikan teks sebaris Markdown menjadi span bergaya:
/// `**tebal**`, `*miring*`, `` `kode` ``, `[tautan](tujuan)`,
/// dan `![alternatif](sumber)`.
pub fn parse_markdown_inline(text: &str) -> Vec<MarkdownSpan> {
    parse_inline_inner(text, false, false)
}

fn heading_level(line: &str) -> Option<(u8, &str)> {
    let trimmed = line.trim_start();
    let hashes = trimmed
        .chars()
        .take_while(|character| *character == '#')
        .count();
    if hashes == 0 || hashes > 6 {
        return None;
    }
    let rest = &trimmed[hashes..];
    if !rest.is_empty() && !rest.starts_with(char::is_whitespace) {
        return None;
    }
    let mut text = rest.trim();
    if let Some(stripped) = text.strip_suffix('#') {
        let candidate = stripped.trim_end_matches('#').trim_end();
        if candidate.len() < stripped.len() {
            text = candidate;
        }
    }
    Some((hashes as u8, text))
}

fn is_thematic_break(line: &str) -> bool {
    let compact: String = line
        .chars()
        .filter(|character| !character.is_whitespace())
        .collect();
    compact.len() >= 3
        && matches!(compact.chars().next(), Some('-' | '*' | '_'))
        && compact
            .chars()
            .all(|character| compact.starts_with(character))
}

fn list_item(line: &str) -> Option<(bool, &str)> {
    let trimmed = line.trim_start();
    if let Some(rest) = trimmed
        .strip_prefix("- ")
        .or_else(|| trimmed.strip_prefix("* "))
        .or_else(|| trimmed.strip_prefix("+ "))
    {
        return Some((false, rest.trim()));
    }
    let digits = trimmed
        .chars()
        .take_while(|character| character.is_ascii_digit())
        .count();
    if digits > 0 {
        let rest = &trimmed[digits..];
        if let Some(item) = rest.strip_prefix(". ").or_else(|| rest.strip_prefix(") ")) {
            return Some((true, item.trim()));
        }
    }
    None
}

fn is_block_start(line: &str) -> bool {
    let trimmed = line.trim_start();
    trimmed.starts_with("```")
        || trimmed.starts_with('>')
        || heading_level(line).is_some()
        || is_thematic_break(line)
        || list_item(line).is_some()
}

/// Uraikan Markdown menjadi blok-blok sederhana: judul, paragraf,
/// blok kode berpagar, daftar, kutipan, dan garis pemisah.
///
/// Ini pengurai model untuk pratinjau, bukan implementasi CommonMark
/// penuh: tabel, HTML mentah, dan daftar bersarang diperlakukan
/// sebagai teks paragraf biasa.
pub fn parse_markdown(source: &str) -> Vec<MarkdownBlock> {
    let lines: Vec<&str> = source.lines().collect();
    let mut blocks = Vec::new();
    let mut index = 0;
    while index < lines.len() {
        let line = lines[index];
        let trimmed = line.trim();
        if trimmed.is_empty() {
            index += 1;
            continue;
        }
        if let Some(fence) = line.trim_start().strip_prefix("```") {
            let language = fence.split_whitespace().next().map(str::to_string);
            let mut code_lines = Vec::new();
            index += 1;
            while index < lines.len() && !lines[index].trim_start().starts_with("```") {
                code_lines.push(lines[index]);
                index += 1;
            }
            if index < lines.len() {
                index += 1;
            }
            blocks.push(MarkdownBlock::CodeBlock {
                language,
                code: code_lines.join("\n"),
            });
            continue;
        }
        if let Some((level, text)) = heading_level(line) {
            blocks.push(MarkdownBlock::Heading {
                level,
                spans: parse_markdown_inline(text),
            });
            index += 1;
            continue;
        }
        if is_thematic_break(line) {
            blocks.push(MarkdownBlock::ThematicBreak);
            index += 1;
            continue;
        }
        if line.trim_start().starts_with('>') {
            let mut parts = Vec::new();
            while index < lines.len() && lines[index].trim_start().starts_with('>') {
                let content = lines[index]
                    .trim_start()
                    .strip_prefix('>')
                    .unwrap_or_default();
                parts.push(content.strip_prefix(' ').unwrap_or(content).trim());
                index += 1;
            }
            blocks.push(MarkdownBlock::Quote {
                spans: parse_markdown_inline(&parts.join(" ")),
            });
            continue;
        }
        if let Some((ordered, _)) = list_item(line) {
            let mut items: Vec<String> = Vec::new();
            while index < lines.len() {
                match list_item(lines[index]) {
                    Some((item_ordered, text)) if item_ordered == ordered => {
                        items.push(text.to_string());
                        index += 1;
                    }
                    _ if lines[index].starts_with("  ")
                        && !lines[index].trim().is_empty()
                        && !items.is_empty() =>
                    {
                        let continuation = lines[index].trim();
                        if let Some(last) = items.last_mut() {
                            last.push(' ');
                            last.push_str(continuation);
                        }
                        index += 1;
                    }
                    _ => break,
                }
            }
            blocks.push(MarkdownBlock::List {
                ordered,
                items: items
                    .iter()
                    .map(|item| parse_markdown_inline(item))
                    .collect(),
            });
            continue;
        }
        let mut parts = vec![trimmed];
        index += 1;
        while index < lines.len()
            && !lines[index].trim().is_empty()
            && !is_block_start(lines[index])
        {
            parts.push(lines[index].trim());
            index += 1;
        }
        blocks.push(MarkdownBlock::Paragraph {
            spans: parse_markdown_inline(&parts.join(" ")),
        });
    }
    blocks
}

/// Pratinjau Markdown: sumber beserta blok hasil uraiannya.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MarkdownPreview {
    pub source: String,
    pub blocks: Vec<MarkdownBlock>,
    pub size: Size,
}

impl MarkdownPreview {
    /// Pratinjau dari sumber Markdown; blok langsung diuraikan.
    pub fn new(source: impl Into<String>) -> Self {
        let source = source.into();
        let blocks = parse_markdown(&source);
        Self {
            source,
            blocks,
            size: Size::default(),
        }
    }

    /// Ganti sumber dan uraikan ulang bloknya.
    pub fn set_source(&mut self, source: impl Into<String>) {
        self.source = source.into();
        self.blocks = parse_markdown(&self.source);
    }

    /// Apakah pratinjau tidak berisi blok apa pun.
    pub fn is_empty(&self) -> bool {
        self.blocks.is_empty()
    }

    /// Seluruh isi sebagai teks polos, blok dipisah baris kosong.
    pub fn plain_text(&self) -> String {
        self.blocks
            .iter()
            .map(MarkdownBlock::plain_text)
            .collect::<Vec<_>>()
            .join("\n\n")
    }

    /// Daftar isi sederhana: tingkat dan teks setiap judul.
    pub fn headings(&self) -> Vec<(u8, String)> {
        self.blocks
            .iter()
            .filter_map(|block| match block {
                MarkdownBlock::Heading { level, spans } => Some((*level, spans_plain_text(spans))),
                _ => None,
            })
            .collect()
    }

    fn collect_spans(&self) -> Vec<&MarkdownSpan> {
        let mut collected = Vec::new();
        for block in &self.blocks {
            match block {
                MarkdownBlock::Heading { spans, .. }
                | MarkdownBlock::Paragraph { spans }
                | MarkdownBlock::Quote { spans } => collected.extend(spans.iter()),
                MarkdownBlock::List { items, .. } => {
                    for item in items {
                        collected.extend(item.iter());
                    }
                }
                MarkdownBlock::CodeBlock { .. } | MarkdownBlock::ThematicBreak => {}
            }
        }
        collected
    }

    /// Semua tautan sebagai pasangan teks dan tujuan.
    pub fn links(&self) -> Vec<(&str, &str)> {
        self.collect_spans()
            .into_iter()
            .filter(|span| span.is_link())
            .filter_map(|span| span.link.as_deref().map(|href| (span.text.as_str(), href)))
            .collect()
    }

    /// Semua gambar sebagai pasangan teks alternatif dan sumber.
    pub fn images(&self) -> Vec<(&str, &str)> {
        self.collect_spans()
            .into_iter()
            .filter(|span| span.image)
            .filter_map(|span| span.link.as_deref().map(|src| (span.text.as_str(), src)))
            .collect()
    }

    /// Jumlah kata dalam teks polos pratinjau.
    pub fn word_count(&self) -> usize {
        self.plain_text().split_whitespace().count()
    }
}

// ---------------------------------------------------------------------------
// View native iced
//
// Setiap komponen menggambar dirinya sendiri bertema Hutan dan melaporkan
// interaksi sebagai `ComponentEvent`. String identitas event adalah label
// komponen bila ada, selain itu nama jenis komponennya (mis. "pagination"),
// sehingga aplikasi bisa membedakan beberapa instance sejenis lewat label.
// ---------------------------------------------------------------------------

fn event_id(label: &Option<String>, fallback: &str) -> String {
    label
        .as_ref()
        .filter(|label| !label.is_empty())
        .cloned()
        .unwrap_or_else(|| fallback.to_string())
}

fn styled_text<'a>(
    content: impl Into<String>,
    size: f32,
    color: Color,
    bold: bool,
    italic: bool,
    monospace: bool,
    theme: &Theme,
) -> Element<'a, ComponentEvent> {
    let mut font = if monospace {
        crate::fonts::mono_font(theme)
    } else {
        Font::DEFAULT
    };
    if bold {
        font.weight = Weight::Bold;
    }
    if italic {
        font.style = FontStyle::Italic;
    }
    text(content.into())
        .size(context_font_size(size))
        .color(iced_color(context_text_color(color)))
        .font(font)
        .into()
}

fn padding_xy(x: f32, y: f32) -> Padding {
    Padding {
        top: y,
        right: x,
        bottom: y,
        left: x,
    }
}

/// Tombol teks polos tanpa latar (breadcrumb), tetap bertema.
fn text_button<'a>(
    content: impl Into<Element<'a, ComponentEvent>>,
    theme: &Theme,
    color: Color,
    message: Option<ComponentEvent>,
) -> Element<'a, ComponentEvent> {
    let theme = theme.clone();
    let context = render_context();
    let enabled = message.is_some();
    button(content)
        .padding(padding_xy(4.0, 2.0))
        .on_press_maybe(message)
        .style(move |_iced_theme, status| button::Style {
            background: match status {
                button::Status::Hovered | button::Status::Pressed if enabled => {
                    Some(Background::Color(iced_color(hover(&theme))))
                }
                _ => None,
            },
            text_color: iced_color(context_text_color_for(
                context,
                if enabled { color } else { theme.line_number },
                if enabled {
                    ComponentState::Enabled
                } else {
                    ComponentState::Disabled
                },
            )),
            border: Border {
                color: iced_color(theme.border),
                width: 0.0,
                radius: 4.0.into(),
            },
            shadow: Shadow::default(),
            snap: false,
        })
        .into()
}

fn progress_style(theme: &Theme, bar_color: Color, radius: f32) -> progress_bar::Style {
    progress_bar::Style {
        background: Background::Color(iced_color(raised(theme))),
        bar: Background::Color(iced_color(bar_color)),
        border: Border {
            color: iced_color(raised(theme)),
            width: 0.0,
            radius: radius.into(),
        },
    }
}

fn slider_style(theme: &Theme, tone_color: Color, thin: bool) -> slider::Style {
    slider::Style {
        rail: slider::Rail {
            backgrounds: (
                Background::Color(iced_color(tone_color)),
                Background::Color(iced_color(raised(theme))),
            ),
            width: if thin { 4.0 } else { 6.0 },
            border: Border {
                color: iced_color(raised(theme)),
                width: 0.0,
                radius: 3.0.into(),
            },
        },
        handle: slider::Handle {
            shape: if thin {
                slider::HandleShape::Rectangle {
                    width: 6,
                    border_radius: 3.0.into(),
                }
            } else {
                slider::HandleShape::Circle { radius: 9.0 }
            },
            background: Background::Color(iced_color(theme.foreground)),
            border_width: 1.0,
            border_color: iced_color(theme.accent),
        },
    }
}

impl ProgressBar {
    /// Gambar batang kemajuan lama: label tebal 12.5px + persen redup
    /// 12px berjarak 8 (bukan rata kanan), batang tinggi 9 (Medium)
    /// radius penuh, trek `raised`, isi warna nada. Tak tentu kini
    /// segmen meluncur yang meminta redraw sendiri (tanpa tick host)
    /// dengan teks "tak tentu"; nonaktif/reduced-motion tampil
    /// statis seperti lama.
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        let girth = match self.size {
            Size::Small => 6.0,
            Size::Medium => 9.0,
            Size::Large => 12.0,
        };
        let bar_color = if self.disabled {
            theme.line_number
        } else {
            self.tone.color(theme)
        };
        let fraction = if self.indeterminate {
            0.4
        } else {
            self.fraction()
        };
        let bar: Element<'_, ComponentEvent> = if self.indeterminate && !self.disabled {
            indeterminate_canvas(
                theme,
                IndeterminateKind::LinearBar,
                true,
                bar_color,
                raised(theme),
                0.0,
                duration::EXTRA_LONG_4,
                Length::Fill,
                Length::Fixed(girth),
            )
        } else {
            let theme_bar = theme.clone();
            progress_bar(0.0..=1.0, fraction)
                .length(Length::Fill)
                .girth(Length::Fixed(girth))
                .style(move |_iced_theme| progress_style(&theme_bar, bar_color, girth / 2.0))
                .into()
        };
        let mut content = column![].spacing(8).width(Length::Fill);
        if self.label.is_some() || self.show_percent {
            let mut header = row![].spacing(8).align_y(Alignment::Center);
            if let Some(label) = &self.label {
                header = header.push(styled_text(
                    label.clone(),
                    12.5,
                    if self.disabled {
                        theme.line_number
                    } else {
                        theme.foreground
                    },
                    true,
                    false,
                    false,
                    theme,
                ));
            }
            if self.show_percent {
                header = header.push(themed_text(
                    if self.indeterminate {
                        "tak tentu".to_string()
                    } else {
                        self.percent_text()
                    },
                    12.0,
                    muted(theme),
                ));
            }
            content = content.push(header);
        }
        content.push(bar).into()
    }
}

impl Spinner {
    /// Gambar indikator lama: 8 titik 7px berjarak 4, warna nada dengan
    /// jejak opacity menurun dari titik aktif; label (bila ada) redup
    /// 12.5px di kanan.
    ///
    /// Selama `running`, titik aktif bergerak sendiri berbasis waktu
    /// dan canvas meminta redraw berikutnya — host tidak perlu lagi
    /// memanggil [`Spinner::tick`] (API lama itu tetap ada untuk
    /// yang menggerakkan sudutnya sendiri; sudut terakhirnya menjadi
    /// sudut awal animasi). Berhenti atau reduced-motion tampil
    /// redup rata/statis dan tidak meminta redraw sama sekali.
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        let tone = self.tone.color(theme);
        let period =
            if self.speed_degrees_per_second.is_finite() && self.speed_degrees_per_second > 0.0 {
                std::time::Duration::from_secs_f32(
                    (360.0 / self.speed_degrees_per_second).clamp(0.1, 10.0),
                )
            } else {
                duration::EXTRA_LONG_4
            };
        let dots = indeterminate_canvas(
            theme,
            IndeterminateKind::SpinnerDots,
            self.running,
            tone,
            tone,
            self.angle_degrees,
            period,
            Length::Fixed(84.0),
            Length::Fixed(7.0),
        );
        let mut content = row![dots].spacing(8).align_y(Alignment::Center);
        if let Some(label) = &self.label {
            content = content.push(themed_text(label.clone(), 12.5, muted(theme)));
        }
        content.into()
    }
}

impl Slider {
    /// Gambar penggeser nilai bertema Hutan.
    ///
    /// Menggeser melaporkan [`ComponentEvent::ValueChanged`] dengan
    /// nilai yang sudah dijepit ke `min`..=`max` dan dijepret ke
    /// `step` (langkah 0 berarti nilai bebas). Slider nonaktif tampil
    /// sebagai batang statis redup yang tidak bisa digeser.
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        let font_size = self.size.font_size();
        let id = event_id(&self.label, "slider");
        let (min, max) = if self.min <= self.max {
            (self.min, self.max)
        } else {
            (self.max, self.min)
        };
        let value = clamp_finite(self.value, min, max);
        let tone_color = if self.disabled {
            theme.line_number
        } else {
            self.tone.color(theme)
        };

        let track: Element<'_, ComponentEvent> = if self.disabled || max <= min {
            let theme = theme.clone();
            progress_bar(min..=max.max(min + f32::EPSILON), value)
                .length(Length::Fill)
                .girth(Length::Fixed(6.0))
                .style(move |_iced_theme| progress_style(&theme, tone_color, 3.0))
                .into()
        } else {
            let step = if self.step > 0.0 && self.step.is_finite() {
                self.step
            } else {
                (max - min) / 1000.0
            };
            let theme = theme.clone();
            slider_widget(min..=max, value, move |new_value| {
                let clamped = clamp_finite(new_value, min, max);
                let snapped = if step > 0.0 && clamped != min && clamped != max {
                    clamp_finite(min + ((clamped - min) / step).round() * step, min, max)
                } else {
                    clamped
                };
                ComponentEvent::ValueChanged(id.clone(), snapped)
            })
            .step(step)
            .width(Length::Fill)
            .style(move |_iced_theme, _status| slider_style(&theme, tone_color, false))
            .into()
        };

        let _ = font_size;
        let mut content = column![].spacing(8).width(Length::Fill);
        if self.label.is_some() || self.show_value {
            let mut header = row![].spacing(8).align_y(Alignment::Center);
            if let Some(label) = &self.label {
                header = header.push(styled_text(
                    label.clone(),
                    12.5,
                    if self.disabled {
                        theme.line_number
                    } else {
                        theme.foreground
                    },
                    true,
                    false,
                    false,
                    theme,
                ));
            }
            if self.show_value {
                header = header.push(themed_text(self.value_text(), 12.0, muted(theme)));
            }
            content = content.push(header);
        }
        content.push(track).into()
    }
}

impl RadioGroup {
    /// Gambar kelompok radio bertema Hutan sesuai arah susunannya.
    ///
    /// Memilih pilihan melaporkan [`ComponentEvent::Selected`] dengan
    /// indeks pilihan. Pilihan nonaktif (atau seluruh kelompok
    /// nonaktif) tampil redup dan tidak bisa dipilih.
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        let font_size = self.size.font_size();
        let context = render_context();
        let id = event_id(&self.label, "radio-group");
        let options: Vec<Element<'_, ComponentEvent>> = self
            .options
            .iter()
            .enumerate()
            .map(|(index, option)| {
                if self.disabled || option.disabled {
                    row![
                        muted_text(
                            if self.is_selected(index) {
                                "●"
                            } else {
                                "○"
                            },
                            font_size + 2.0,
                            theme,
                        ),
                        muted_text(option.label.clone(), font_size, theme),
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center)
                    .into()
                } else {
                    let theme = theme.clone();
                    let id = id.clone();
                    let selected = self.is_selected(index);
                    radio(
                        option.label.clone(),
                        index,
                        self.selected,
                        move |selected| ComponentEvent::Selected(id, selected),
                    )
                    .size(18.0)
                    .spacing(9.0)
                    .text_size(context_font_size(13.0))
                    .style(move |_iced_theme, status| radio::Style {
                        background: Background::Color(iced_color(raised(&theme))),
                        dot_color: iced_color(theme.accent),
                        border_width: 1.0,
                        border_color: iced_color(
                            if selected || matches!(status, radio::Status::Hovered { .. }) {
                                theme.accent
                            } else {
                                theme.border
                            },
                        ),
                        text_color: Some(iced_color(context_text_color_for(
                            context,
                            theme.foreground,
                            if selected {
                                ComponentState::Selected
                            } else {
                                ComponentState::Enabled
                            },
                        ))),
                    })
                    .into()
                }
            })
            .collect();

        let options: Element<'_, ComponentEvent> = match self.orientation {
            Orientation::Horizontal => row(options).spacing(16).align_y(Alignment::Center).into(),
            Orientation::Vertical => column(options).spacing(8).into(),
        };

        match &self.label {
            Some(label) => column![
                styled_text(
                    label.clone(),
                    font_size,
                    theme.foreground,
                    true,
                    false,
                    false,
                    theme,
                ),
                options,
            ]
            .spacing(6)
            .into(),
            None => options,
        }
    }
}

impl SegmentedControl {
    /// Gambar kontrol bersegmen lama: wadah `raised` berbingkai radius
    /// 8 padding 3 jarak 3; segmen sama lebar padding-y 6 radius 6,
    /// terpilih aksen teks `on_accent` semibold 12.5px, lain panel
    /// teks redup. Klik melaporkan `Selected("segmented-control", i)`.
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        let segments: Vec<Element<'_, ComponentEvent>> = self
            .segments
            .iter()
            .enumerate()
            .map(|(index, segment)| {
                let selected = self.is_selected(index);
                let label = match &segment.icon {
                    Some(icon) => format!("{} {}", icon_glyph(icon), segment.label),
                    None => segment.label.clone(),
                };
                let message = (!self.disabled && !segment.disabled)
                    .then(|| ComponentEvent::Selected("segmented-control".to_string(), index));
                let fg = context_text_color(if message.is_none() {
                    theme.line_number
                } else if selected {
                    on_accent(theme)
                } else {
                    muted(theme)
                });
                let theme = theme.clone();
                button(text(label).size(context_font_size(12.5)).font(Font {
                    weight: if selected {
                        Weight::Semibold
                    } else {
                        Weight::Normal
                    },
                    ..crate::fonts::ui_font(&theme)
                }))
                .padding([6.0, 0.0])
                .width(Length::FillPortion(1))
                .on_press_maybe(message)
                .style(move |_iced_theme, status| {
                    let background = if selected {
                        theme.accent
                    } else {
                        match status {
                            button::Status::Hovered | button::Status::Pressed => hover(&theme),
                            _ => theme.current_line,
                        }
                    };
                    button::Style {
                        background: Some(Background::Color(iced_color(background))),
                        text_color: iced_color(fg),
                        border: Border {
                            color: iced_color(background),
                            width: 0.0,
                            radius: 6.0.into(),
                        },
                        shadow: Shadow::default(),
                        snap: false,
                    }
                })
                .into()
            })
            .collect();
        let theme = theme.clone();
        container(row(segments).spacing(3).align_y(Alignment::Center))
            .padding(3.0)
            .width(Length::Fill)
            .style(move |_iced_theme| container::Style {
                text_color: Some(iced_color(theme.foreground)),
                background: Some(Background::Color(iced_color(raised(&theme)))),
                border: Border {
                    color: iced_color(theme.border),
                    width: 1.0,
                    radius: 8.0.into(),
                },
                shadow: Shadow::default(),
                snap: false,
            })
            .into()
    }
}

impl Breadcrumb {
    /// Gambar jejak lama: item padding 4x2 radius 4 12px, terakhir
    /// foreground semibold, lain biru fungsi; pemisah pudar; semua
    /// item bisa diklik melaporkan `Selected("breadcrumb", i)`.
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        let last = self.items.len().checked_sub(1);
        let mut content = row![].spacing(4).align_y(Alignment::Center);
        for (index, item) in self.items.iter().enumerate() {
            if index > 0 {
                content = content.push(themed_text(self.separator.clone(), 12.0, faint(theme)));
            }
            let is_last = Some(index) == last;
            let color = if item.disabled {
                theme.line_number
            } else if is_last {
                theme.foreground
            } else {
                theme.syntax.function
            };
            let message =
                (!item.disabled).then(|| ComponentEvent::Selected("breadcrumb".to_string(), index));
            content = content.push(text_button(
                styled_text(
                    item.label.clone(),
                    12.0,
                    color,
                    is_last,
                    false,
                    false,
                    theme,
                ),
                theme,
                color,
                message,
            ));
        }
        content.into()
    }
}

impl Pagination {
    /// Gambar navigasi halaman lama: tombol kecil ‹/›, halaman 28x28
    /// radius 7 (aktif aksen teks `on_accent` semibold 12px, lain
    /// `raised` teks redup berbingkai), elipsis pudar. Klik melaporkan
    /// `Selected("pagination", halaman)`.
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        let small_button = |label: &str, page: Option<usize>| -> Element<'_, ComponentEvent> {
            let theme = theme.clone();
            let context = render_context();
            let enabled = page.is_some();
            button(
                text(label.to_owned())
                    .size(context_font_size(11.5))
                    .font(Font {
                        weight: Weight::Semibold,
                        ..crate::fonts::ui_font(&theme)
                    }),
            )
            .padding([0.0, 8.0])
            .height(24.0)
            .on_press_maybe(
                page.map(|page| ComponentEvent::Selected("pagination".to_string(), page)),
            )
            .style(move |_iced_theme, status| button::Style {
                background: Some(Background::Color(iced_color(match status {
                    button::Status::Hovered | button::Status::Pressed if enabled => hover(&theme),
                    _ => raised(&theme),
                }))),
                text_color: iced_color(context_text_color_for(
                    context,
                    if enabled {
                        theme.foreground
                    } else {
                        theme.line_number
                    },
                    ComponentState::Enabled,
                )),
                border: Border {
                    color: iced_color(theme.border),
                    width: 1.0,
                    radius: 5.0.into(),
                },
                shadow: Shadow::default(),
                snap: false,
            })
            .into()
        };
        let mut content = row![].spacing(8).align_y(Alignment::Center);
        content = content.push(small_button(
            "‹",
            self.can_previous().then(|| self.page - 1),
        ));
        for item in self.page_numbers() {
            match item {
                PaginationItem::Page(page) => {
                    let selected = page == self.page;
                    let theme = theme.clone();
                    let fg = context_text_color(if selected {
                        on_accent(&theme)
                    } else {
                        muted(&theme)
                    });
                    content = content.push(
                        button(
                            text(page.to_string())
                                .size(context_font_size(12.0))
                                .font(Font {
                                    weight: if selected {
                                        Weight::Semibold
                                    } else {
                                        Weight::Normal
                                    },
                                    ..crate::fonts::ui_font(&theme)
                                }),
                        )
                        .padding(0)
                        .width(28.0)
                        .height(28.0)
                        .on_press_maybe(
                            (!self.disabled)
                                .then(|| ComponentEvent::Selected("pagination".to_string(), page)),
                        )
                        .style(move |_iced_theme, status| {
                            let background = if selected {
                                theme.accent
                            } else {
                                match status {
                                    button::Status::Hovered | button::Status::Pressed => {
                                        hover(&theme)
                                    }
                                    _ => raised(&theme),
                                }
                            };
                            button::Style {
                                background: Some(Background::Color(iced_color(background))),
                                text_color: iced_color(fg),
                                border: Border {
                                    color: iced_color(if selected {
                                        theme.accent
                                    } else {
                                        theme.border
                                    }),
                                    width: 1.0,
                                    radius: 7.0.into(),
                                },
                                shadow: Shadow::default(),
                                snap: false,
                            }
                        }),
                    );
                }
                PaginationItem::Ellipsis => {
                    content = content.push(themed_text("…", 12.0, faint(theme)));
                }
            }
        }
        content = content.push(small_button("›", self.can_next().then(|| self.page + 1)));
        content.into()
    }
}

impl Accordion {
    /// Gambar akordeon lama: kepala padding 12x8 radius 7 `raised`
    /// berbingkai, judul semibold 12.5px, chevron ▴/▾ redup 12px di
    /// kanan; isi padding 12x6 12px redup; jarak antar item 8.
    /// Klik kepala melaporkan `Selected(judul, i)`.
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        let items: Vec<Element<'_, ComponentEvent>> = self
            .items
            .iter()
            .enumerate()
            .map(|(index, item)| {
                let message =
                    (!item.disabled).then(|| ComponentEvent::Selected(item.title.clone(), index));
                let theme_header = theme.clone();
                let context = render_context();
                let header = button(
                    row![
                        text(item.title.clone())
                            .size(context_font_size(12.5))
                            .font(Font {
                                weight: Weight::Semibold,
                                ..crate::fonts::ui_font(theme)
                            })
                            .color(iced_color(context_text_color(if item.disabled {
                                theme.line_number
                            } else {
                                theme.foreground
                            }))),
                        Space::new().width(Length::Fill),
                        themed_text(if item.expanded { "▴" } else { "▾" }, 12.0, muted(theme),),
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center)
                    .width(Length::Fill),
                )
                .padding([8.0, 12.0])
                .width(Length::Fill)
                .on_press_maybe(message)
                .style(move |_iced_theme, status| button::Style {
                    background: Some(Background::Color(iced_color(match status {
                        button::Status::Hovered | button::Status::Pressed => hover(&theme_header),
                        _ => raised(&theme_header),
                    }))),
                    text_color: iced_color(context_text_color_for(
                        context,
                        theme_header.foreground,
                        ComponentState::Enabled,
                    )),
                    border: Border {
                        color: iced_color(theme_header.border),
                        width: 1.0,
                        radius: 7.0.into(),
                    },
                    shadow: Shadow::default(),
                    snap: false,
                });
                if item.expanded {
                    column![
                        header,
                        container(themed_text(item.body.clone(), 12.0, muted(theme)))
                            .padding([6.0, 12.0])
                            .width(Length::Fill),
                    ]
                    .spacing(8)
                    .width(Length::Fill)
                    .into()
                } else {
                    header.into()
                }
            })
            .collect();
        column(items).spacing(8).width(Length::Fill).into()
    }
}

impl Splitter {
    /// Gambar pembagi dua panel (mendatar maupun tegak) yang
    /// mencerminkan `self.ratio` nyata beserta tombol −/reset/+ dan
    /// slider interaktif. Tombol reset melaporkan
    /// `Pressed("splitter:reset")`; perubahan rasio melaporkan
    /// `ValueChanged("splitter", rasio)`.
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        let (min, max) = self.bounds();
        let ratio = clamp_finite(self.ratio, min, max);
        let step = if self.step.is_finite() && self.step > 0.0 {
            self.step
        } else {
            0.05
        };
        let first_portion = ((ratio * 1000.0).round() as u16).max(1);
        let second_portion = (((1.0 - ratio) * 1000.0).round() as u16).max(1);
        let percent_label = format!("{}%", (ratio * 100.0).round() as i32);
        let dec_ratio = clamp_finite(ratio - step, min, max);
        let inc_ratio = clamp_finite(ratio + step, min, max);
        let step_btn = |glyph: &str, event: ComponentEvent| {
            let theme_btn = theme.clone();
            button(themed_text(glyph.to_string(), 11.5, theme.foreground))
                .padding([2.0, 7.0])
                .on_press_maybe((!self.disabled).then_some(event))
                .style(move |_iced_theme, status| button::Style {
                    background: Some(Background::Color(iced_color(match status {
                        button::Status::Hovered | button::Status::Pressed => hover(&theme_btn),
                        _ => raised(&theme_btn),
                    }))),
                    text_color: iced_color(theme_btn.foreground),
                    border: Border {
                        color: iced_color(theme_btn.border),
                        width: 1.0,
                        radius: 5.0.into(),
                    },
                    shadow: Shadow::default(),
                    snap: false,
                })
        };
        let controls = row![
            step_btn(
                "−",
                ComponentEvent::ValueChanged("splitter".to_string(), dec_ratio)
            ),
            step_btn("↺", ComponentEvent::Pressed("splitter:reset".to_string())),
            step_btn(
                "+",
                ComponentEvent::ValueChanged("splitter".to_string(), inc_ratio)
            ),
        ]
        .spacing(6)
        .align_y(Alignment::Center);

        if self.orientation == Orientation::Horizontal {
            let theme_left = theme.clone();
            let theme_right = theme.clone();
            let theme_handle = theme.clone();
            let panel = row![
                container(themed_text(percent_label, 11.5, theme.foreground))
                    .width(Length::FillPortion(first_portion))
                    .height(Length::Fill)
                    .center_x(Length::Fill)
                    .center_y(Length::Fill)
                    .style(move |_iced_theme| container::Style {
                        text_color: Some(iced_color(theme_left.foreground)),
                        background: Some(Background::Color(iced_color(accent_bg(&theme_left)))),
                        border: Border::default(),
                        shadow: Shadow::default(),
                        snap: false,
                    }),
                button(themed_text("⋮", 12.0, muted(theme)))
                    .padding(0)
                    .width(12.0)
                    .height(Length::Fill)
                    .on_press_maybe(
                        (!self.disabled)
                            .then(|| ComponentEvent::Pressed("splitter:reset".to_string())),
                    )
                    .style(move |_iced_theme, status| button::Style {
                        background: Some(Background::Color(iced_color(match status {
                            button::Status::Hovered | button::Status::Pressed => {
                                hover(&theme_handle)
                            }
                            _ => theme_handle.current_line,
                        }))),
                        text_color: iced_color(muted(&theme_handle)),
                        border: Border::default(),
                        shadow: Shadow::default(),
                        snap: false,
                    }),
                container(themed_text("Panel kanan", 11.5, muted(theme)))
                    .width(Length::FillPortion(second_portion))
                    .height(Length::Fill)
                    .center_x(Length::Fill)
                    .center_y(Length::Fill)
                    .style(move |_iced_theme| container::Style {
                        text_color: Some(iced_color(theme_right.foreground)),
                        background: Some(Background::Color(iced_color(raised(&theme_right)))),
                        border: Border::default(),
                        shadow: Shadow::default(),
                        snap: false,
                    }),
            ]
            .height(64.0);
            let theme_box = theme.clone();
            let frame =
                container(panel)
                    .width(Length::Fill)
                    .height(64.0)
                    .style(move |_iced_theme| container::Style {
                        text_color: Some(iced_color(theme_box.foreground)),
                        background: Some(Background::Color(iced_color(theme_box.current_line))),
                        border: Border {
                            color: iced_color(theme_box.border),
                            width: 1.0,
                            radius: 8.0.into(),
                        },
                        shadow: Shadow::default(),
                        snap: false,
                    });
            let slider_row: Element<'_, ComponentEvent> = if self.disabled {
                controls.into()
            } else {
                let theme_slider = theme.clone();
                row![
                    slider(min..=max, ratio, move |value| {
                        ComponentEvent::ValueChanged(
                            "splitter".to_string(),
                            clamp_finite(value, min, max),
                        )
                    })
                    .step(step)
                    .width(Length::Fill)
                    .style(move |_iced_theme, _status| slider_style(
                        &theme_slider,
                        theme_slider.accent,
                        true
                    )),
                    controls,
                ]
                .spacing(8)
                .align_y(Alignment::Center)
                .into()
            };
            return column![frame, slider_row]
                .spacing(6)
                .width(Length::Fill)
                .into();
        }

        let theme_top = theme.clone();
        let theme_bottom = theme.clone();
        let theme_handle = theme.clone();
        let vertical_panels = column![
            container(themed_text(percent_label, 11.5, theme.foreground))
                .width(Length::Fill)
                .height(Length::FillPortion(first_portion))
                .center_x(Length::Fill)
                .center_y(Length::Fill)
                .style(move |_iced_theme| container::Style {
                    text_color: Some(iced_color(theme_top.foreground)),
                    background: Some(Background::Color(iced_color(accent_bg(&theme_top)))),
                    border: Border::default(),
                    shadow: Shadow::default(),
                    snap: false,
                }),
            button(themed_text("⋯", 12.0, muted(theme)))
                .padding(0)
                .width(Length::Fill)
                .height(12.0)
                .on_press_maybe(
                    (!self.disabled).then(|| ComponentEvent::Pressed("splitter:reset".to_string())),
                )
                .style(move |_iced_theme, status| button::Style {
                    background: Some(Background::Color(iced_color(match status {
                        button::Status::Hovered | button::Status::Pressed => hover(&theme_handle),
                        _ => theme_handle.current_line,
                    }))),
                    text_color: iced_color(muted(&theme_handle)),
                    border: Border::default(),
                    shadow: Shadow::default(),
                    snap: false,
                }),
            container(themed_text("Panel bawah", 11.5, muted(theme)))
                .width(Length::Fill)
                .height(Length::FillPortion(second_portion))
                .center_x(Length::Fill)
                .center_y(Length::Fill)
                .style(move |_iced_theme| container::Style {
                    text_color: Some(iced_color(theme_bottom.foreground)),
                    background: Some(Background::Color(iced_color(raised(&theme_bottom)))),
                    border: Border::default(),
                    shadow: Shadow::default(),
                    snap: false,
                }),
        ]
        .width(Length::Fill)
        .height(120.0);
        let theme_box = theme.clone();
        let frame = container(vertical_panels)
            .width(Length::Fill)
            .height(120.0)
            .style(move |_iced_theme| container::Style {
                text_color: Some(iced_color(theme_box.foreground)),
                background: Some(Background::Color(iced_color(theme_box.current_line))),
                border: Border {
                    color: iced_color(theme_box.border),
                    width: 1.0,
                    radius: 8.0.into(),
                },
                shadow: Shadow::default(),
                snap: false,
            });
        let slider_el: Element<'_, ComponentEvent> = if self.disabled {
            Space::new().width(0.0).height(0.0).into()
        } else {
            let theme_slider = theme.clone();
            vertical_slider(min..=max, min + max - ratio, move |value| {
                ComponentEvent::ValueChanged(
                    "splitter".to_string(),
                    clamp_finite(min + max - value, min, max),
                )
            })
            .step(step)
            .width(18.0)
            // Tinggi tetap: Fill di dalam kolom yang bisa digulir membuat
            // slider tegak meledak setinggi seluruh isi.
            .height(120.0)
            .style(move |_iced_theme, _status| {
                slider_style(&theme_slider, theme_slider.accent, true)
            })
            .into()
        };
        column![
            row![frame, slider_el].spacing(8).align_y(Alignment::Center),
            controls,
        ]
        .spacing(6)
        .width(Length::Fill)
        .into()
    }
}

/// Jalur berkas lokal dari `src` gambar, bila memang berkas lokal yang
/// ada. Hasil pemeriksaan `is_file()` di-cache secara ringan (dibatasi
/// 1024 entri) agar `view()` tidak melakukan I/O sinkron setiap frame.
fn local_image_path(src: &str) -> Option<std::path::PathBuf> {
    use std::collections::HashMap;
    use std::sync::{OnceLock, RwLock};

    static CACHE: OnceLock<RwLock<HashMap<std::path::PathBuf, bool>>> = OnceLock::new();

    let path = src.strip_prefix("file://").unwrap_or(src);
    if path.contains("://") || path.is_empty() {
        return None;
    }
    let path_buf = std::path::PathBuf::from(path);
    let cache = CACHE.get_or_init(|| RwLock::new(HashMap::new()));
    if let Ok(read) = cache.read() {
        if let Some(&exists) = read.get(&path_buf) {
            return exists.then_some(path_buf);
        }
    }
    let exists = path_buf.is_file();
    if let Ok(mut write) = cache.write() {
        if write.len() >= 1024 {
            write.clear();
        }
        write.insert(path_buf.clone(), exists);
    }
    exists.then_some(path_buf)
}

fn content_fit(fit: ImageFit) -> ContentFit {
    match fit {
        ImageFit::Contain => ContentFit::Contain,
        ImageFit::Cover => ContentFit::Cover,
        ImageFit::Fill => ContentFit::Fill,
        ImageFit::Original => ContentFit::None,
    }
}

/// Kotak pengganti bertema untuk gambar yang belum/gagal tampil atau
/// bukan berkas lokal: inisial teks alternatif di tengah kartu.
fn image_placeholder<'a>(
    image: &Image,
    theme: &Theme,
    width: Length,
    height: Length,
    compact: bool,
) -> Element<'a, ComponentEvent> {
    let placeholder = image.placeholder_text().to_string();
    let initial = placeholder
        .chars()
        .next()
        .map(|character| character.to_uppercase().to_string())
        .unwrap_or_else(|| "?".to_string());
    let glyph = if image.state == ImageState::Failed {
        icon_glyph("warning")
    } else {
        icon_glyph("file")
    };
    let mut content = column![
        muted_text(glyph, if compact { 14.0 } else { 20.0 }, theme),
        styled_text(
            initial,
            if compact { 16.0 } else { 28.0 },
            theme.accent,
            true,
            false,
            false,
            theme,
        ),
    ]
    .spacing(4)
    .align_x(Alignment::Center);
    if !compact {
        content = content.push(muted_text(placeholder.clone(), 13.0, theme));
        if placeholder != image.src && !image.src.is_empty() {
            content = content.push(muted_text(image.src.clone(), 11.0, theme));
        }
    }
    let theme = theme.clone();
    let context = render_context();
    container(content)
        .width(width)
        .height(height)
        .center_x(width)
        .center_y(height)
        .style(move |_iced_theme| {
            let mut style = surface_style(&theme, 8.0);
            if let Some(context) = context {
                style.text_color = Some(iced_color(context.apply_to_color(theme.foreground)));
            }
            style
        })
        .into()
}

impl Image {
    /// Gambar gambar bertema Hutan.
    ///
    /// Bila `src` adalah berkas lokal yang ada (dan keadaan bukan
    /// gagal), gambar ditampilkan dengan widget `image` iced menurut
    /// ukuran dan [`ImageFit`]-nya; selain itu tampil kotak pengganti
    /// bertema berisi inisial dan teks alternatif.
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        let width = self
            .width
            .map(|width| Length::Fixed(width as f32))
            .unwrap_or(Length::Fill);
        let height = self
            .height
            .map(|height| Length::Fixed(height as f32))
            .unwrap_or(Length::Fixed(180.0));
        if self.state != ImageState::Failed {
            if let Some(path) = local_image_path(&self.src) {
                return image_widget(image_widget::Handle::from_path(path))
                    .width(width)
                    .height(height)
                    .content_fit(content_fit(self.fit))
                    .into();
            }
        }
        image_placeholder(self, theme, width, height, false)
    }
}

impl Thumbnail {
    /// Gambar thumbnail lama: kotak selebar kartu tinggi 84 aksen
    /// lembut radius 8 berbingkai (aksen bila terpilih) berisi "☀"
    /// peringatan dan "▲ ▲" aksen; di bawahnya keterangan pudar
    /// 11.5px dan pil "✓ Dipilih"/teks "Klik pilih". Klik melaporkan
    /// `Pressed(alt)`. Berkas lokal sungguhan tetap ditampilkan.
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        let message = (!self.disabled)
            .then(|| ComponentEvent::Pressed(self.image.placeholder_text().to_string()));
        let theme_box = theme.clone();
        let selected = self.selected;
        let inner: Element<'_, ComponentEvent> = if self.image.state != ImageState::Failed {
            match local_image_path(&self.image.src) {
                Some(path) => image_widget(image_widget::Handle::from_path(path))
                    .width(Length::Fill)
                    .height(Length::Fixed(84.0))
                    .content_fit(ContentFit::Cover)
                    .into(),
                None => column![
                    themed_text("☀", 20.0, theme.syntax.number),
                    themed_text("▲ ▲", 22.0, theme.accent),
                ]
                .spacing(8)
                .into(),
            }
        } else {
            column![
                themed_text("☀", 20.0, theme.syntax.number),
                themed_text("▲ ▲", 22.0, theme.accent),
            ]
            .spacing(8)
            .into()
        };
        let caption = match (self.image.width, self.image.height) {
            (Some(width), Some(height)) => format!("{} · {width}×{height}", self.image.src),
            _ => self.image.src.clone(),
        };
        let status: Element<'_, ComponentEvent> = if selected {
            let theme_pill = theme.clone();
            container(
                text("✓ Dipilih")
                    .size(context_font_size(11.0))
                    .font(Font {
                        weight: Weight::Semibold,
                        ..crate::fonts::ui_font(theme)
                    })
                    .color(iced_color(context_text_color(theme.accent))),
            )
            .padding([2.0, 8.0])
            .style(move |_iced_theme| container::Style {
                text_color: Some(iced_color(theme_pill.accent)),
                background: Some(Background::Color(iced_color(accent_bg(&theme_pill)))),
                border: Border {
                    color: iced_color(theme_pill.accent),
                    width: 1.0,
                    radius: 999.0.into(),
                },
                shadow: Shadow::default(),
                snap: false,
            })
            .into()
        } else {
            themed_text("Klik pilih", 11.0, muted(theme))
        };
        column![
            button(inner)
                .padding(0)
                .width(Length::Fill)
                .height(84.0)
                .on_press_maybe(message)
                .style(move |_iced_theme, _status| button::Style {
                    background: Some(Background::Color(iced_color(accent_bg(&theme_box)))),
                    text_color: iced_color(theme_box.foreground),
                    border: Border {
                        color: iced_color(if selected {
                            theme_box.accent
                        } else {
                            theme_box.border
                        }),
                        width: 1.0,
                        radius: 8.0.into(),
                    },
                    shadow: Shadow::default(),
                    snap: false,
                }),
            row![themed_text(caption, 11.5, faint(theme)), status]
                .spacing(8)
                .align_y(Alignment::Center),
        ]
        .spacing(8)
        .width(Length::Fill)
        .into()
    }
}

/// Span Markdown menjadi span teks kaya iced: tebal/miring/kode/tautan
/// dipertahankan, gambar sebaris tampil sebagai teks alternatifnya.
fn markdown_spans(
    spans: &[MarkdownSpan],
    theme: &Theme,
    base_color: Color,
    force_bold: bool,
) -> Vec<iced::widget::text::Span<'static, String>> {
    spans
        .iter()
        .map(|md_span| {
            let mut font = if md_span.code {
                crate::fonts::mono_font(theme)
            } else {
                Font::DEFAULT
            };
            if md_span.bold || force_bold {
                font.weight = Weight::Bold;
            }
            if md_span.italic {
                font.style = FontStyle::Italic;
            }
            let color = if md_span.image {
                theme.line_number
            } else if md_span.is_link() {
                theme.syntax.function
            } else if md_span.code {
                theme.accent
            } else if md_span.bold && !force_bold {
                theme.foreground
            } else {
                base_color
            };
            let text = if md_span.image {
                format!("[{}]", md_span.text)
            } else {
                md_span.text.clone()
            };
            span(text)
                .font(font)
                .color(iced_color(context_text_color(color)))
                .underline(md_span.is_link())
                .link_maybe(if md_span.is_link() {
                    md_span.link.clone()
                } else {
                    None
                })
        })
        .collect()
}

fn markdown_rich_text<'a>(
    spans: &[MarkdownSpan],
    theme: &Theme,
    size: f32,
    base_color: Color,
    force_bold: bool,
) -> Element<'a, ComponentEvent> {
    rich_text(markdown_spans(spans, theme, base_color, force_bold))
        .size(context_font_size(size))
        .width(Length::Fill)
        .on_link_click(ComponentEvent::Pressed)
        .into()
}

impl MarkdownPreview {
    /// Gambar pratinjau Markdown bertema Hutan dari blok hasil uraian
    /// model yang sudah ada (tanpa pengurai eksternal): judul besar
    /// tebal, paragraf teks kaya, blok kode monospace dalam kartu,
    /// daftar berbutir/bernomor, kutipan berbingkai kiri, dan garis
    /// pemisah. Mengklik tautan melaporkan [`ComponentEvent::Pressed`]
    /// dengan tujuan tautannya.
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        let base = 12.5;
        if self.blocks.is_empty() {
            return muted_text("Pratinjau kosong", base, theme);
        }
        let blocks: Vec<Element<'_, ComponentEvent>> = self
            .blocks
            .iter()
            .map(|block| match block {
                MarkdownBlock::Heading { level, spans } => {
                    let size = match level {
                        1 => 16.0,
                        2 => 14.0,
                        _ => 13.0,
                    };
                    markdown_rich_text(spans, theme, size, theme.foreground, true)
                }
                MarkdownBlock::Paragraph { spans } => {
                    markdown_rich_text(spans, theme, base, muted(theme), false)
                }
                MarkdownBlock::CodeBlock { language: _, code } => {
                    let theme_code = theme.clone();
                    container(styled_text(
                        code.clone(),
                        11.5,
                        theme.accent,
                        false,
                        false,
                        true,
                        theme,
                    ))
                    .padding([7.0, 10.0])
                    .width(Length::Fill)
                    .style(move |_iced_theme| container::Style {
                        text_color: Some(iced_color(theme_code.accent)),
                        background: Some(Background::Color(iced_color(theme_code.background))),
                        border: Border {
                            color: iced_color(theme_code.border),
                            width: 1.0,
                            radius: 6.0.into(),
                        },
                        shadow: Shadow::default(),
                        snap: false,
                    })
                    .into()
                }
                MarkdownBlock::List { ordered, items } => {
                    let rows: Vec<Element<'_, ComponentEvent>> = items
                        .iter()
                        .enumerate()
                        .map(|(index, item)| {
                            row![
                                themed_text(
                                    if *ordered {
                                        format!("{}.", index + 1)
                                    } else {
                                        "•".to_string()
                                    },
                                    12.0,
                                    theme.accent,
                                ),
                                markdown_rich_text(item, theme, 12.0, muted(theme), false),
                            ]
                            .spacing(6)
                            .width(Length::Fill)
                            .into()
                        })
                        .collect();
                    column(rows).spacing(4).width(Length::Fill).into()
                }
                MarkdownBlock::Quote { spans } => {
                    let theme = theme.clone();
                    container(
                        row![
                            container(Space::new().width(2.0).height(Length::Fill)).style({
                                let theme_bar = theme.clone();
                                move |_iced_theme| container::Style {
                                    text_color: None,
                                    background: Some(Background::Color(iced_color(
                                        theme_bar.accent,
                                    ))),
                                    border: Border::default(),
                                    shadow: Shadow::default(),
                                    snap: false,
                                }
                            },),
                            markdown_rich_text(spans, &theme, 12.0, muted(&theme), false),
                        ]
                        .spacing(8),
                    )
                    .width(Length::Fill)
                    .into()
                }
                MarkdownBlock::ThematicBreak => {
                    let theme = theme.clone();
                    container(Space::new().width(Length::Fill).height(Length::Fixed(1.0)))
                        .width(Length::Fill)
                        .style(move |_iced_theme| container::Style {
                            text_color: Some(iced_color(theme.foreground)),
                            background: Some(Background::Color(iced_color(theme.border))),
                            border: Border {
                                color: iced_color(theme.border),
                                width: 0.0,
                                radius: 0.0.into(),
                            },
                            shadow: Shadow::default(),
                            snap: false,
                        })
                        .into()
                }
            })
            .collect();
        column(blocks).spacing(8).width(Length::Fill).into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approx(actual: f32, expected: f32) {
        assert!(
            (actual - expected).abs() < 0.001,
            "expected {expected}, got {actual}"
        );
    }

    #[test]
    fn progress_bar_clamps_and_completes() {
        let mut bar = ProgressBar::new(1.5);
        approx(bar.fraction(), 1.0);
        assert!(bar.is_complete());
        bar.set_percent(42.0);
        assert_eq!(bar.percent_text(), "42%");
        approx(bar.filled_width(200.0), 84.0);
        approx(bar.advance(0.08), 0.5);
        approx(bar.set_value(f32::NAN), 0.0);
        bar.complete();
        assert!(bar.is_complete());
        bar.reset();
        approx(bar.fraction(), 0.0);
    }

    #[test]
    fn progress_bar_indeterminate_and_disabled() {
        let mut bar = ProgressBar::indeterminate();
        assert!(!bar.is_complete());
        approx(bar.filled_width(200.0), 0.0);
        bar.complete();
        assert!(!bar.indeterminate);
        bar.disabled = true;
        approx(bar.advance(-0.5), 1.0);
    }

    #[test]
    fn spinner_ticks_and_wraps() {
        let mut spinner = Spinner::new();
        approx(spinner.tick(0.25), 90.0);
        approx(spinner.fraction(), 0.25);
        approx(spinner.tick(1.0), 90.0);
        spinner.stop();
        approx(spinner.tick(1.0), 90.0);
        assert!(spinner.toggle());
        approx(spinner.tick(-1.0), 90.0);
        spinner.reset();
        approx(spinner.angle_degrees, 0.0);
    }

    #[test]
    fn slider_snaps_clamps_and_reaches_ends() {
        let mut slider = Slider::new(0.0, 0.0, 10.0).with_step(3.0);
        approx(slider.set_value(4.4), 3.0);
        approx(slider.set_value(4.6), 6.0);
        approx(slider.to_max(), 10.0);
        approx(slider.fraction(), 1.0);
        approx(slider.to_min(), 0.0);
        approx(slider.set_value(-5.0), 0.0);
        approx(slider.set_fraction(0.5), 6.0);
        assert_eq!(slider.value_text(), "6");
    }

    #[test]
    fn slider_keyboard_and_disabled() {
        let mut slider = Slider::new(50.0, 0.0, 100.0).with_step(5.0);
        assert!(slider.handle_key(Key::Right));
        approx(slider.value, 55.0);
        assert!(slider.handle_key(Key::PageDown));
        approx(slider.value, 5.0);
        assert!(slider.handle_key(Key::End));
        approx(slider.value, 100.0);
        assert!(!slider.handle_key(Key::Right));
        assert!(slider.handle_key(Key::Home));
        approx(slider.thumb_offset(80.0), 0.0);
        slider.disabled = true;
        assert!(!slider.handle_key(Key::Right));
        approx(slider.set_value(10.0), 0.0);
    }

    #[test]
    fn slider_reversed_range_is_normalized() {
        let slider = Slider::new(5.0, 10.0, 0.0);
        approx(slider.min, 0.0);
        approx(slider.max, 10.0);
        approx(slider.value, 5.0);
    }

    #[test]
    fn radio_group_selects_and_skips_disabled() {
        let mut group = RadioGroup::new(vec![
            RadioButton::with_value("a", "Alpha"),
            RadioButton {
                disabled: true,
                ..RadioButton::new("Beta")
            },
            RadioButton::with_value("c", "Gamma"),
        ]);
        assert_eq!(group.selected_value(), Some("a"));
        assert_eq!(group.select_next(), Some(2));
        assert_eq!(group.selected_value(), Some("c"));
        assert_eq!(group.select_next(), Some(0));
        assert!(!group.select(1));
        assert!(group.select_value("c"));
        assert!(!group.select_value("tidak-ada"));
    }

    #[test]
    fn radio_group_keyboard_and_disabled() {
        let mut group = RadioGroup::from_labels(["Satu", "Dua", "Tiga"]);
        assert!(group.handle_key(Key::Down));
        assert_eq!(group.selected, Some(1));
        assert!(group.handle_key(Key::End));
        assert_eq!(group.selected, Some(2));
        assert!(group.handle_key(Key::Home));
        assert_eq!(group.selected, Some(0));
        assert!(group.handle_key(Key::Space));
        group.disabled = true;
        assert!(!group.handle_key(Key::Down));
        assert_eq!(group.selected, Some(0));
        assert!(RadioGroup::default().selected.is_none());
    }

    #[test]
    fn segmented_control_wraps_and_skips_disabled() {
        let mut control = SegmentedControl::new(vec![
            Segment::new("Hari"),
            Segment {
                disabled: true,
                ..Segment::new("Minggu")
            },
            Segment::new("Bulan"),
        ]);
        assert!(control.is_selected(0));
        assert_eq!(control.select_next(), Some(2));
        assert_eq!(control.selected_segment().unwrap().label, "Bulan");
        assert!(control.handle_key(Key::Right));
        assert_eq!(control.selected, Some(0));
        assert!(!control.select(1));
        control.disabled = true;
        assert!(!control.handle_key(Key::Right));
        assert_eq!(control.selected, Some(0));
    }

    #[test]
    fn breadcrumb_navigates_and_truncates() {
        let mut crumb = Breadcrumb::from_labels(["Beranda", "Proyek", "Berkas"]);
        assert_eq!(crumb.current().unwrap().label, "Berkas");
        assert_eq!(crumb.ancestors().len(), 2);
        assert_eq!(crumb.path_text(), "Beranda / Proyek / Berkas");
        assert!(!crumb.navigate_to(2));
        assert!(crumb.navigate_to(0));
        assert_eq!(crumb.items.len(), 1);
        crumb.push(BreadcrumbItem::with_href("Baru", "/baru"));
        assert_eq!(crumb.current().unwrap().href.as_deref(), Some("/baru"));
    }

    #[test]
    fn breadcrumb_visible_indices_collapse_middle() {
        let crumb = Breadcrumb::from_labels(["A", "B", "C", "D", "E"]);
        assert_eq!(
            crumb.visible_indices(5),
            vec![Some(0), Some(1), Some(2), Some(3), Some(4)]
        );
        assert_eq!(
            crumb.visible_indices(4),
            vec![Some(0), None, Some(3), Some(4)]
        );
        assert_eq!(crumb.visible_indices(2), vec![Some(0), Some(4)]);
        assert_eq!(crumb.visible_indices(1), vec![Some(4)]);
        assert!(crumb.visible_indices(0).is_empty());
    }

    #[test]
    fn breadcrumb_keyboard_focus_and_activate() {
        let mut crumb = Breadcrumb::from_labels(["A", "B", "C"]);
        assert!(crumb.handle_key(Key::Home));
        assert_eq!(crumb.focused, Some(0));
        assert!(crumb.handle_key(Key::Right));
        assert_eq!(crumb.focused, Some(1));
        assert!(crumb.handle_key(Key::Enter));
        assert_eq!(crumb.items.len(), 2);
        assert_eq!(crumb.current().unwrap().label, "B");
    }

    #[test]
    fn pagination_moves_and_clamps() {
        let mut pages = Pagination::new(5);
        assert_eq!(pages.page, 1);
        assert!(!pages.can_previous());
        assert!(pages.next_page());
        assert_eq!(pages.set_page(99), 5);
        assert!(!pages.next_page());
        assert!(pages.handle_key(Key::PageUp));
        assert_eq!(pages.page, 1);
        assert!(pages.handle_key(Key::End));
        assert_eq!(pages.page, 5);
        pages.disabled = true;
        assert!(!pages.previous_page());
        assert_eq!(pages.page, 5);
    }

    #[test]
    fn pagination_from_items_and_range() {
        let mut pages = Pagination::from_items(95, 20);
        assert_eq!(pages.total_pages, 5);
        assert_eq!(pages.item_range(), Some((1, 20)));
        pages.set_page(5);
        assert_eq!(pages.item_range(), Some((81, 95)));
        let empty = Pagination::from_items(0, 20);
        assert_eq!(empty.page, 0);
        assert_eq!(empty.item_range(), None);
        assert!(empty.page_numbers().is_empty());
    }

    #[test]
    fn pagination_page_numbers_use_ellipsis() {
        let mut pages = Pagination::new(20);
        pages.set_page(10);
        assert_eq!(
            pages.page_numbers(),
            vec![
                PaginationItem::Page(1),
                PaginationItem::Ellipsis,
                PaginationItem::Page(9),
                PaginationItem::Page(10),
                PaginationItem::Page(11),
                PaginationItem::Ellipsis,
                PaginationItem::Page(20),
            ]
        );
        pages.set_page(3);
        assert_eq!(
            pages.page_numbers(),
            vec![
                PaginationItem::Page(1),
                PaginationItem::Page(2),
                PaginationItem::Page(3),
                PaginationItem::Page(4),
                PaginationItem::Ellipsis,
                PaginationItem::Page(20),
            ]
        );
        let small = Pagination::new(3);
        assert_eq!(small.page_numbers().len(), 3);
    }

    #[test]
    fn accordion_single_open_by_default() {
        let mut accordion = Accordion::from_pairs([("A", "isi a"), ("B", "isi b")]);
        assert_eq!(accordion.toggle(0), Some(true));
        assert_eq!(accordion.toggle(1), Some(true));
        assert_eq!(accordion.expanded_indices(), vec![1]);
        assert_eq!(accordion.toggle(1), Some(false));
        assert!(accordion.expanded_indices().is_empty());
        accordion.expand_all();
        assert_eq!(accordion.expanded_indices(), vec![0]);
        accordion.collapse_all();
        assert!(accordion.expanded_indices().is_empty());
    }

    #[test]
    fn accordion_multiple_and_disabled() {
        let mut accordion = Accordion::new(vec![
            AccordionItem::new("A", "a"),
            AccordionItem {
                disabled: true,
                ..AccordionItem::new("B", "b")
            },
            AccordionItem::new("C", "c"),
        ]);
        accordion.allow_multiple = true;
        accordion.expand_all();
        assert_eq!(accordion.expanded_indices(), vec![0, 2]);
        assert_eq!(accordion.toggle(1), None);
        assert!(!accordion.expand(9));
    }

    #[test]
    fn accordion_keyboard_focus_and_toggle() {
        let mut accordion = Accordion::from_pairs([("A", "a"), ("B", "b"), ("C", "c")]);
        assert_eq!(accordion.focused, Some(0));
        assert!(accordion.handle_key(Key::Down));
        assert_eq!(accordion.focused, Some(1));
        assert!(accordion.handle_key(Key::Enter));
        assert_eq!(accordion.expanded_indices(), vec![1]);
        assert!(accordion.handle_key(Key::End));
        assert_eq!(accordion.focused, Some(2));
        assert!(accordion.handle_key(Key::Down));
        assert_eq!(accordion.focused, Some(0));
    }

    #[test]
    fn splitter_clamps_ratio_and_sizes() {
        let mut splitter = Splitter::new(0.25);
        approx(splitter.first_size(400.0), 100.0);
        approx(splitter.second_size(400.0), 300.0);
        approx(splitter.set_ratio(2.0), 0.9);
        approx(splitter.set_ratio(-1.0), 0.1);
        approx(splitter.set_position(200.0, 400.0), 0.5);
        approx(splitter.divider_position(400.0), 200.0);
        approx(splitter.collapse_first(), 0.1);
        approx(splitter.reset(), 0.5);
    }

    #[test]
    fn splitter_drag_and_keyboard() {
        let mut splitter = Splitter::default();
        approx(splitter.drag_to(300.0, 400.0), 0.5);
        assert!(splitter.begin_drag());
        approx(splitter.drag_to(300.0, 400.0), 0.75);
        assert!(splitter.handle_key(Key::Escape));
        assert!(!splitter.dragging);
        assert!(splitter.handle_key(Key::Right));
        approx(splitter.ratio, 0.8);
        assert!(!splitter.handle_key(Key::Down));
        splitter.disabled = true;
        assert!(!splitter.begin_drag());
        assert!(!splitter.handle_key(Key::Left));
        approx(splitter.set_ratio(0.2), 0.8);
    }

    #[test]
    fn splitter_vertical_uses_up_down() {
        let mut splitter = Splitter::vertical(0.5);
        assert!(splitter.handle_key(Key::Down));
        approx(splitter.ratio, 0.55);
        assert!(splitter.handle_key(Key::Up));
        approx(splitter.ratio, 0.5);
        assert!(!splitter.handle_key(Key::Right));
        assert!(splitter.handle_key(Key::End));
        approx(splitter.ratio, 0.9);
    }

    #[test]
    fn image_fit_and_state() {
        let mut image = Image::with_dimensions("hutan.png", "Hutan sawit", 400, 200);
        approx(image.aspect_ratio().unwrap(), 2.0);
        let (width, height) = image.display_size(100.0, 100.0);
        approx(width, 100.0);
        approx(height, 50.0);
        image.fit = ImageFit::Cover;
        let (width, height) = image.display_size(100.0, 100.0);
        approx(width, 200.0);
        approx(height, 100.0);
        image.fit = ImageFit::Fill;
        assert_eq!(image.display_size(80.0, 60.0), (80.0, 60.0));
        assert!(!image.is_loaded());
        image.mark_loaded(400, 200);
        assert!(image.is_loaded());
        image.mark_failed();
        assert_eq!(image.placeholder_text(), "Hutan sawit");
        assert_eq!(Image::new("x.png", "").placeholder_text(), "x.png");
    }

    #[test]
    fn thumbnail_selects_and_toggles() {
        let mut thumb = Thumbnail::new("a.png", "A");
        assert_eq!(thumb.image.fit, ImageFit::Cover);
        approx(thumb.edge(), 48.0);
        thumb.size = Size::Large;
        approx(thumb.edge(), 64.0);
        assert!(thumb.handle_key(Key::Space));
        assert!(thumb.selected);
        assert!(!thumb.toggle_selected());
        assert!(thumb.select());
        thumb.disabled = true;
        assert!(!thumb.handle_key(Key::Enter));
        assert!(thumb.selected);
    }

    #[test]
    fn markdown_blocks_parse() {
        let preview = MarkdownPreview::new(
            "# Judul\n\nParagraf pertama\nmasih paragraf.\n\n## Sub\n\n- satu\n- dua\n\n1. pertama\n2. kedua\n\n> kutipan **tebal**\n\n---\n",
        );
        assert_eq!(preview.blocks.len(), 7);
        assert_eq!(
            preview.headings(),
            vec![(1, "Judul".to_string()), (2, "Sub".to_string())]
        );
        assert_eq!(
            preview.blocks[1].plain_text(),
            "Paragraf pertama masih paragraf."
        );
        assert_eq!(preview.blocks[3].plain_text(), "- satu\n- dua");
        assert_eq!(preview.blocks[4].plain_text(), "1. pertama\n2. kedua");
        assert_eq!(preview.blocks[5].plain_text(), "kutipan tebal");
        assert_eq!(preview.blocks[6], MarkdownBlock::ThematicBreak);
    }

    #[test]
    fn markdown_code_block_keeps_raw_text() {
        let preview =
            MarkdownPreview::new("```rust\nfn main() { **bukan tebal** }\n```\n\nsesudah");
        match &preview.blocks[0] {
            MarkdownBlock::CodeBlock { language, code } => {
                assert_eq!(language.as_deref(), Some("rust"));
                assert_eq!(code, "fn main() { **bukan tebal** }");
            }
            other => panic!("expected code block, got {other:?}"),
        }
        let unclosed = MarkdownPreview::new("```\ntanpa penutup");
        assert_eq!(unclosed.blocks[0].plain_text(), "tanpa penutup");
    }

    #[test]
    fn markdown_inline_spans() {
        let spans =
            parse_markdown_inline("halo **tebal** dan *miring* `kode` [tautan](https://x.dev)");
        assert_eq!(spans.len(), 8);
        assert_eq!(spans[0].text, "halo ");
        assert!(spans[1].bold);
        assert_eq!(spans[1].text, "tebal");
        assert!(spans[3].italic);
        assert!(spans[5].code);
        assert!(spans[7].is_link());
        assert_eq!(spans[7].link.as_deref(), Some("https://x.dev"));
    }

    #[test]
    fn markdown_nested_and_image_spans() {
        let preview = MarkdownPreview::new("**tebal *miring* lagi** ![pohon](pohon.png)");
        let spans = match &preview.blocks[0] {
            MarkdownBlock::Paragraph { spans } => spans,
            other => panic!("expected paragraph, got {other:?}"),
        };
        assert!(spans[0].bold && !spans[0].italic);
        assert!(spans[1].bold && spans[1].italic);
        assert_eq!(preview.images(), vec![("pohon", "pohon.png")]);
        assert!(preview.links().is_empty());
    }

    #[test]
    fn markdown_edge_cases() {
        assert!(MarkdownPreview::new("").is_empty());
        assert!(MarkdownPreview::new("\n\n").is_empty());
        let not_heading = MarkdownPreview::new("####### bukan judul");
        assert!(matches!(
            not_heading.blocks[0],
            MarkdownBlock::Paragraph { .. }
        ));
        let snake = parse_markdown_inline("nama_variabel_panjang");
        assert_eq!(snake.len(), 1);
        assert!(!snake[0].italic);
        let escaped = parse_markdown_inline(r"\*bukan miring\*");
        assert_eq!(spans_plain_text(&escaped), "*bukan miring*");
        let unicode = parse_markdown_inline("héllo **dunia**");
        assert_eq!(spans_plain_text(&unicode), "héllo dunia");
    }

    #[test]
    fn markdown_preview_updates_and_counts() {
        let mut preview = MarkdownPreview::new("# A\n\nsatu dua [tiga](https://x.dev)");
        assert_eq!(preview.links(), vec![("tiga", "https://x.dev")]);
        assert_eq!(preview.word_count(), 4);
        preview.set_source("hanya ini");
        assert_eq!(preview.plain_text(), "hanya ini");
        assert!(preview.headings().is_empty());
    }
}
