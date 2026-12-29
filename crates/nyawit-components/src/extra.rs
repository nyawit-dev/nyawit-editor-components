//! Komponen tambahan katalog Nyawit, aksesibilitas, navigasi keyboard,
//! dan virtualisasi daftar — implementasi clean-room sendiri di atas
//! iced native, tema Hutan, tanpa adapter.
//!
//! Isi modul ini:
//!
//! - Delapan komponen baru: [`Select`] (dropdown terpadu, alias
//!   [`DropDown`]), [`NumberInput`], [`ColorPicker`], [`RangeSlider`],
//!   [`SplitButton`], [`ButtonGroup`], [`FabMenu`], dan [`SideSheet`].
//!   Polanya sama dengan katalog lama: state + logika di struct,
//!   `view(&self, theme) -> Element<'_, ComponentEvent>`, komponen
//!   nonaktif tidak memasang handler.
//! - Aksesibilitas: [`Semantics`] + trait [`Accessible`] memberi label
//!   aksesibel, peran, nilai, dan keadaan (terbuka/terpilih/nonaktif)
//!   per komponen. iced 0.14 tidak menyediakan API semantics/screen
//!   reader, jadi label ini adalah data yang bisa dibaca aplikasi
//!   (mis. untuk status bar atau jembatan aksesibilitas sendiri);
//!   fokus keyboard dikelola aplikasi lewat [`FocusOrder`] dan cincin
//!   fokus yang terlihat digambar [`focus_ring`].
//! - Virtualisasi: [`VirtualWindow`] menghitung jendela baris yang
//!   terlihat dari offset gulir + tinggi baris, dipakai
//!   `List::view_virtual`, `TreeNode::view_virtual`, dan
//!   `DataTable::view_virtual` agar data ribuan baris hanya menggambar
//!   baris yang terlihat (plus overscan).

use iced::widget::{button, column, container, row, scrollable, slider, text, text_input, Space};
use iced::{Alignment, Background, Border, Element, Length, Shadow};
use nyawit_editor_theme::{Color, Theme};

use crate::general::{Key, Orientation, RadioGroup, SegmentedControl, Slider};
use crate::native::{
    accent_bg, context_font_size, context_text_color, context_text_color_for, faint, hover,
    iced_color, icon_glyph, muted, on_accent, raised, render_context, themed_text, ComponentEvent,
};
use crate::style::ComponentState;
use crate::{Button, Checkbox, DataTable, IconButton, List, Menu, TabBar, TextField, Toggle, Tone};

// ---------------------------------------------------------------------------
// Aksesibilitas
// ---------------------------------------------------------------------------

/// Peran aksesibel komponen, kosakata sendiri yang meniru peran umum
/// antarmuka (tombol, kotak daftar, penggeser, dialog, ...).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccessibleRole {
    Button,
    ToggleButton,
    Checkbox,
    Switch,
    TextField,
    SpinButton,
    Slider,
    ListBox,
    ListItem,
    Menu,
    MenuItem,
    TabList,
    Tab,
    Table,
    Dialog,
    Group,
    ColorWell,
    /// Teks statis yang dibacakan apa adanya.
    Text,
    /// Gambar dengan teks alternatif.
    Image,
    /// Indikator kemajuan tertentu/tak tentu.
    ProgressBar,
    /// Garis pemisah dekoratif/struktural.
    Separator,
    /// Pemberitahuan penting (banner, snackbar, callout galat).
    Alert,
    /// Keadaan ringkas yang berubah (status bar, lencana, diagnostik).
    Status,
    /// Pohon berkas/scope yang bisa dibuka-tutup.
    Tree,
    /// Batang gulir.
    ScrollBar,
    /// Navigasi utama (bar/rail/laci/breadcrumb).
    Navigation,
    /// Bilah alat berisi aksi.
    Toolbar,
    /// Kotak pencarian.
    Search,
    /// Dokumen/artikel yang dibaca (markdown, pesan agen).
    Article,
}

/// Keterangan aksesibel satu komponen: label yang dibacakan, peran,
/// nilai saat ini, dan keadaan terbukanya/terpilihnya/nonaktifnya.
///
/// Karena iced 0.14 belum punya API semantics, struct ini adalah
/// kontrak datanya: aplikasi bisa menampilkannya, mengujinya, atau
/// meneruskannya ke jembatan aksesibilitas platform bila ada.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Semantics {
    pub role: AccessibleRole,
    pub label: String,
    pub value: Option<String>,
    pub expanded: Option<bool>,
    pub selected: Option<bool>,
    pub disabled: bool,
    pub hint: Option<String>,
}

impl Semantics {
    pub fn new(role: AccessibleRole, label: impl Into<String>) -> Self {
        Self {
            role,
            label: label.into(),
            value: None,
            expanded: None,
            selected: None,
            disabled: false,
            hint: None,
        }
    }

    pub fn with_value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }

    pub fn with_expanded(mut self, expanded: bool) -> Self {
        self.expanded = Some(expanded);
        self
    }

    pub fn with_selected(mut self, selected: bool) -> Self {
        self.selected = Some(selected);
        self
    }

    pub fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn with_hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    /// Satu kalimat yang siap dibacakan/ditampilkan, mis.
    /// `"Tema, Hutan Malam, terbuka"`.
    pub fn spoken_text(&self) -> String {
        let mut parts = vec![self.label.clone()];
        if let Some(value) = &self.value {
            if !value.is_empty() {
                parts.push(value.clone());
            }
        }
        if let Some(expanded) = self.expanded {
            parts.push(if expanded { "terbuka" } else { "tertutup" }.to_string());
        }
        if let Some(selected) = self.selected {
            parts.push(
                if selected {
                    "terpilih"
                } else {
                    "tidak terpilih"
                }
                .to_string(),
            );
        }
        if self.disabled {
            parts.push("nonaktif".to_string());
        }
        if let Some(hint) = &self.hint {
            parts.push(hint.clone());
        }
        parts.join(", ")
    }
}

/// Komponen yang bisa menjelaskan dirinya untuk aksesibilitas.
pub trait Accessible {
    /// Keterangan aksesibel komponen ini saat ini.
    fn semantics(&self) -> Semantics;

    /// Label aksesibel ringkas (kalimat siap baca).
    fn accessible_label(&self) -> String {
        self.semantics().spoken_text()
    }
}

/// Urutan Tab logis: daftar identitas komponen sesuai urutan tampilnya.
///
/// Aplikasi mendaftarkan komponen interaktif dalam urutan layout,
/// lalu meneruskan Tab/Shift+Tab ke [`FocusOrder::handle_key`] dan
/// menandai komponen yang sedang fokus (field `focused` komponen baru,
/// atau `view_focused` komponen lama) agar cincin fokus terlihat.
/// Komponen nonaktif sebaiknya tidak didaftarkan.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FocusOrder {
    pub ids: Vec<String>,
    pub current: Option<usize>,
}

impl FocusOrder {
    pub fn new(ids: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            ids: ids.into_iter().map(Into::into).collect(),
            current: None,
        }
    }

    /// Identitas komponen yang sedang fokus, bila ada.
    pub fn focused_id(&self) -> Option<&str> {
        self.current
            .and_then(|index| self.ids.get(index))
            .map(String::as_str)
    }

    /// Apakah `id` yang sedang fokus.
    pub fn is_focused(&self, id: &str) -> bool {
        self.focused_id() == Some(id)
    }

    /// Fokus ke komponen `id`; `false` bila tidak terdaftar.
    pub fn focus(&mut self, id: &str) -> bool {
        match self.ids.iter().position(|entry| entry == id) {
            Some(index) => {
                self.current = Some(index);
                true
            }
            None => false,
        }
    }

    /// Tab: fokus berikutnya, berputar ke awal. Mengembalikan id baru.
    pub fn focus_next(&mut self) -> Option<&str> {
        if self.ids.is_empty() {
            self.current = None;
            return None;
        }
        self.current = Some(match self.current {
            // Indeks bisa basi bila ids menyusut lewat field publik.
            Some(index) if index < self.ids.len() => (index + 1) % self.ids.len(),
            _ => 0,
        });
        self.focused_id()
    }

    /// Shift+Tab: fokus sebelumnya, berputar ke akhir.
    pub fn focus_previous(&mut self) -> Option<&str> {
        if self.ids.is_empty() {
            self.current = None;
            return None;
        }
        self.current = Some(match self.current {
            Some(index) if index > 0 && index < self.ids.len() => index - 1,
            _ => self.ids.len() - 1,
        });
        self.focused_id()
    }

    /// Lepaskan fokus (mis. sesudah Escape menutup overlay).
    pub fn clear(&mut self) {
        self.current = None;
    }

    /// Tangani Tab/BackTab; `true` bila fokus berpindah.
    pub fn handle_key(&mut self, key: Key) -> bool {
        match key {
            Key::Tab => self.focus_next().is_some(),
            Key::BackTab => self.focus_previous().is_some(),
            _ => false,
        }
    }
}

/// Bungkus isi dengan cincin fokus yang terlihat saat `focused`:
/// bingkai aksen 2px dengan padding 2px. Saat tidak fokus, isi
/// dikembalikan apa adanya tanpa tambahan padding/border agar tidak
/// menambah ukuran +8px saat unfocused.
pub fn focus_ring<'a>(
    content: impl Into<Element<'a, ComponentEvent>>,
    theme: &Theme,
    focused: bool,
) -> Element<'a, ComponentEvent> {
    if !focused {
        return content.into();
    }
    let accent = theme.accent;
    container(content)
        .padding(2.0)
        .style(move |_| container::Style {
            text_color: None,
            background: None,
            border: Border {
                color: iced_color(accent),
                width: 2.0,
                radius: 10.0.into(),
            },
            shadow: Shadow::default(),
            snap: false,
        })
        .into()
}

// ---------------------------------------------------------------------------
// Virtualisasi
// ---------------------------------------------------------------------------

/// Jendela baris yang terlihat untuk daftar virtual.
///
/// Dihitung dari jumlah baris, tinggi baris tetap, tinggi viewport,
/// dan offset gulir; `overscan` menambah baris cadangan di kedua sisi
/// agar gulir cepat tidak menampilkan ruang kosong. Hanya baris
/// `start..end` yang perlu digambar; ruang sisanya diwakili spacer
/// [`VirtualWindow::top_spacer`]/[`VirtualWindow::bottom_spacer`]
/// supaya tinggi total dan posisi scrollbar tetap benar.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VirtualWindow {
    pub start: usize,
    pub end: usize,
    pub total: usize,
    pub row_height: f32,
    pub viewport_height: f32,
    pub scroll_offset: f32,
    pub overscan: usize,
}

impl VirtualWindow {
    /// Hitung jendela terlihat. Nilai tak masuk akal (NaN, negatif,
    /// tinggi baris nol) dijepit ke nilai aman, offset dijepit agar
    /// jendela tidak melewati akhir data.
    pub fn new(
        total: usize,
        row_height: f32,
        viewport_height: f32,
        scroll_offset: f32,
        overscan: usize,
    ) -> Self {
        let row_height = if row_height.is_finite() && row_height > 0.0 {
            row_height
        } else {
            1.0
        };
        let viewport_height = if viewport_height.is_finite() && viewport_height > 0.0 {
            viewport_height
        } else {
            row_height
        };
        let row_height_f64 = row_height as f64;
        let viewport_height_f64 = viewport_height as f64;
        let total_height_f64 = (total as f64) * row_height_f64;
        let max_offset_f64 = (total_height_f64 - viewport_height_f64).max(0.0);
        let scroll_offset_f64 = if scroll_offset.is_finite() {
            (scroll_offset as f64).clamp(0.0, max_offset_f64)
        } else {
            0.0
        };
        let scroll_offset = (scroll_offset_f64.min(f32::MAX as f64)) as f32;
        let first_visible = if row_height_f64 > 0.0 {
            (scroll_offset_f64 / row_height_f64).floor() as usize
        } else {
            0
        };
        let last_visible = if row_height_f64 > 0.0 {
            ((scroll_offset_f64 + viewport_height_f64) / row_height_f64).ceil() as usize
        } else {
            0
        };
        let start = first_visible.saturating_sub(overscan).min(total);
        let end = last_visible.saturating_add(overscan).min(total).max(start);
        Self {
            start,
            end,
            total,
            row_height,
            viewport_height,
            scroll_offset,
            overscan,
        }
    }

    /// Jendela untuk seluruh data (tanpa virtualisasi).
    pub fn all(total: usize, row_height: f32) -> Self {
        // Samakan sanitasi tinggi baris dengan `new`: row_height
        // tak hingga/NaN dulu membuat viewport ikut tak hingga lalu
        // jatuh ke satu baris saja.
        let row_height = if row_height.is_finite() && row_height > 0.0 {
            row_height
        } else {
            1.0
        };
        let viewport_height = ((total as f64) * (row_height as f64)).min(f32::MAX as f64) as f32;
        Self::new(total, row_height, viewport_height, 0.0, 0)
    }

    /// Rentang indeks baris yang digambar.
    pub fn range(&self) -> std::ops::Range<usize> {
        self.start..self.end
    }

    /// Jumlah baris yang digambar.
    pub fn len(&self) -> usize {
        self.end.saturating_sub(self.start)
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Apakah baris `index` ikut digambar.
    pub fn contains(&self, index: usize) -> bool {
        self.range().contains(&index)
    }

    /// Tinggi total seluruh data (untuk scrollbar).
    pub fn total_height(&self) -> f32 {
        ((self.total as f64) * (self.row_height as f64)).min(f32::MAX as f64) as f32
    }

    /// Tinggi ruang kosong sebelum baris pertama yang digambar.
    pub fn top_spacer(&self) -> f32 {
        ((self.start as f64) * (self.row_height as f64)).min(f32::MAX as f64) as f32
    }

    /// Tinggi ruang kosong sesudah baris terakhir yang digambar.
    pub fn bottom_spacer(&self) -> f32 {
        ((self.total.saturating_sub(self.end) as f64) * (self.row_height as f64))
            .min(f32::MAX as f64) as f32
    }

    /// Offset gulir baru agar baris `index` terlihat; offset saat ini
    /// dikembalikan apa adanya bila baris sudah terlihat.
    pub fn offset_to_reveal(&self, index: usize) -> f32 {
        if self.total == 0 {
            return 0.0;
        }
        let index = index.min(self.total - 1);
        let row_top = (index as f64) * (self.row_height as f64);
        let row_bottom = row_top + (self.row_height as f64);
        let total_height = (self.total as f64) * (self.row_height as f64);
        let viewport = self.viewport_height as f64;
        let max_offset = (total_height - viewport).max(0.0);
        let current = self.scroll_offset as f64;
        let target = if row_top < current {
            row_top.clamp(0.0, max_offset)
        } else if row_bottom > current + viewport {
            (row_bottom - viewport).clamp(0.0, max_offset)
        } else {
            current
        };
        target.min(f32::MAX as f64) as f32
    }
}

/// Spacer tegak setinggi `height` untuk jendela virtual.
pub(crate) fn spacer(height: f32) -> Element<'static, ComponentEvent> {
    Space::new()
        .width(Length::Fill)
        .height(height.max(0.0))
        .into()
}

// ---------------------------------------------------------------------------
// Pembantu gambar bersama komponen baru
// ---------------------------------------------------------------------------

fn flat_style(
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

fn bold<'a>(content: impl Into<String>, size: f32, color: Color) -> Element<'a, ComponentEvent> {
    text(content.into())
        .size(context_font_size(size))
        .color(iced_color(context_text_color(color)))
        .font(iced::Font {
            weight: iced::font::Weight::Semibold,
            ..iced::Font::default()
        })
        .into()
}

fn field_label<'a>(label: &str, theme: &Theme, disabled: bool) -> Element<'a, ComponentEvent> {
    bold(
        label.to_string(),
        12.5,
        if disabled {
            faint(theme)
        } else {
            theme.foreground
        },
    )
}

fn input_style(
    theme: &Theme,
    disabled: bool,
    error: bool,
) -> impl Fn(&iced::Theme, text_input::Status) -> text_input::Style {
    let theme = theme.clone();
    move |_, status| {
        let border_color = if error {
            theme.syntax.error
        } else if matches!(status, text_input::Status::Focused { .. }) {
            theme.accent
        } else {
            theme.border
        };
        text_input::Style {
            background: Background::Color(iced_color(theme.background)),
            border: Border {
                color: iced_color(border_color),
                width: if matches!(status, text_input::Status::Focused { .. }) {
                    2.0
                } else {
                    1.0
                },
                radius: 7.0.into(),
            },
            icon: iced_color(theme.line_number),
            placeholder: iced_color(theme.line_number),
            value: iced_color(if disabled {
                theme.line_number
            } else {
                theme.foreground
            }),
            selection: iced_color(theme.selection),
        }
    }
}

fn slider_style(
    theme: &Theme,
    tone: Color,
) -> impl Fn(&iced::Theme, slider::Status) -> slider::Style {
    let theme = theme.clone();
    move |_, _| slider::Style {
        rail: slider::Rail {
            backgrounds: (
                Background::Color(iced_color(tone)),
                Background::Color(iced_color(raised(&theme))),
            ),
            width: 6.0,
            border: Border {
                color: iced_color(raised(&theme)),
                width: 0.0,
                radius: 3.0.into(),
            },
        },
        handle: slider::Handle {
            shape: slider::HandleShape::Circle { radius: 9.0 },
            background: Background::Color(iced_color(theme.foreground)),
            border_width: 1.0,
            border_color: iced_color(tone),
        },
    }
}

/// Identitas event: label komponen, atau nama jenisnya bila kosong.
fn event_id(label: &str, fallback: &str) -> String {
    if label.trim().is_empty() {
        fallback.to_string()
    } else {
        label.to_string()
    }
}

fn clamp_f32(value: f32, min: f32, max: f32) -> f32 {
    // Batas NaN membuat f32::clamp panik; ganti batas NaN dengan
    // batas lawannya (atau 0 bila keduanya NaN).
    let min = if min.is_nan() {
        if max.is_nan() {
            0.0
        } else {
            max
        }
    } else {
        min
    };
    let max = if max.is_nan() { min } else { max };
    let (min, max) = if min <= max { (min, max) } else { (max, min) };
    if value.is_nan() {
        min
    } else {
        value.clamp(min, max)
    }
}

/// Pasangan batas f64 yang aman dijepit: NaN diganti batas lawannya
/// (atau 0), urutan terbalik ditukar. Tak hingga dipertahankan;
/// pemakai menjaga aritmetikanya sendiri.
fn sanitize_bounds_f64(min: f64, max: f64) -> (f64, f64) {
    let min = if min.is_nan() {
        if max.is_nan() {
            0.0
        } else {
            max
        }
    } else {
        min
    };
    let max = if max.is_nan() { min } else { max };
    if min <= max {
        (min, max)
    } else {
        (max, min)
    }
}

/// Pasangan batas f32 yang aman dijepit, seperti
/// [`sanitize_bounds_f64`].
fn sanitize_bounds_f32(min: f32, max: f32) -> (f32, f32) {
    let min = if min.is_nan() {
        if max.is_nan() {
            0.0
        } else {
            max
        }
    } else {
        min
    };
    let max = if max.is_nan() { min } else { max };
    if min <= max {
        (min, max)
    } else {
        (max, min)
    }
}

fn format_f32(value: f32) -> String {
    if value.fract() == 0.0 && value.abs() < 1_000_000.0 {
        format!("{}", value as i64)
    } else {
        let text = format!("{value:.2}");
        let text = text.trim_end_matches('0').trim_end_matches('.').to_string();
        // Nilai kecil (mis. 0.001) tidak boleh tampil sebagai "0".
        if text.parse::<f32>().is_ok_and(|parsed| parsed == value) {
            text
        } else {
            format!("{value}")
        }
    }
}

// ---------------------------------------------------------------------------
// Select / DropDown terpadu
// ---------------------------------------------------------------------------

/// Satu pilihan dalam [`Select`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectOption {
    pub label: String,
    /// Nilai yang dilaporkan aplikasi; bawaan sama dengan label.
    pub value: String,
    pub disabled: bool,
}

impl SelectOption {
    pub fn new(label: impl Into<String>) -> Self {
        let label = label.into();
        Self {
            value: label.clone(),
            label,
            disabled: false,
        }
    }

    pub fn with_value(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
            disabled: false,
        }
    }

    pub fn disabled(mut self) -> Self {
        self.disabled = true;
        self
    }
}

/// Pilihan tunggal dari daftar yang bisa dibuka-tutup (select/dropdown
/// terpadu): pemicu menampilkan pilihan saat ini, daftar pilihan
/// tampil di bawahnya saat terbuka. Berbeda dari `Dropdown` lama yang
/// hanya menu, komponen ini menyimpan pilihan terpilihnya sendiri.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Select {
    pub label: String,
    pub placeholder: String,
    pub options: Vec<SelectOption>,
    pub selected: Option<usize>,
    pub highlighted: Option<usize>,
    pub open: bool,
    pub disabled: bool,
    pub focused: bool,
}

/// Nama lain [`Select`] sebagai dropdown terpadu (pemicu + nilai
/// terpilih + daftar pilihan).
///
/// Berbeda dari [`crate::Dropdown`] (alias [`crate::Menu`]) di root
/// crate yang merupakan menu aksi sementara tanpa menyimpan pilihan
/// terpilih. Gunakan [`Select`]/[`DropDown`] untuk kontrol input
/// pilihan nilai, dan [`crate::Dropdown`]/[`crate::Menu`] untuk daftar
/// aksi dari tombol.
pub type DropDown = Select;

impl Select {
    pub fn new(label: impl Into<String>, options: Vec<SelectOption>) -> Self {
        Self {
            label: label.into(),
            placeholder: "Pilih…".to_string(),
            options,
            selected: None,
            highlighted: None,
            open: false,
            disabled: false,
            focused: false,
        }
    }

    /// Pilihan terpilih, bila ada.
    pub fn selected_option(&self) -> Option<&SelectOption> {
        self.selected.and_then(|index| self.options.get(index))
    }

    /// Teks pada pemicu: label pilihan, atau placeholder.
    pub fn display_text(&self) -> &str {
        self.selected_option()
            .map(|option| option.label.as_str())
            .unwrap_or(&self.placeholder)
    }

    fn first_enabled(&self) -> Option<usize> {
        self.options.iter().position(|option| !option.disabled)
    }

    fn last_enabled(&self) -> Option<usize> {
        self.options.iter().rposition(|option| !option.disabled)
    }

    /// Buka daftar, menyorot pilihan terpilih (atau pilihan aktif
    /// pertama). Nonaktif menolak membuka.
    pub fn open_menu(&mut self) -> bool {
        if self.disabled {
            return false;
        }
        self.open = true;
        self.highlighted = match self.selected {
            Some(index)
                if self
                    .options
                    .get(index)
                    .is_some_and(|option| !option.disabled) =>
            {
                Some(index)
            }
            _ => self.first_enabled(),
        };
        true
    }

    /// Tutup daftar tanpa mengubah pilihan.
    pub fn close_menu(&mut self) {
        self.open = false;
    }

    /// Buka bila tertutup, tutup bila terbuka; mengembalikan keadaan.
    pub fn toggle_open(&mut self) -> bool {
        if self.open {
            self.close_menu();
            false
        } else {
            self.open_menu()
        }
    }

    fn step(&mut self, delta: isize) -> Option<usize> {
        let len = self.options.len();
        if len == 0 || self.first_enabled().is_none() {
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
            if !self.options[index as usize].disabled {
                break;
            }
        }
        self.highlighted = Some(index as usize);
        self.highlighted
    }

    /// Sorot pilihan aktif berikutnya (melewati nonaktif, berputar).
    pub fn highlight_next(&mut self) -> Option<usize> {
        self.step(1)
    }

    /// Sorot pilihan aktif sebelumnya (melewati nonaktif, berputar).
    pub fn highlight_previous(&mut self) -> Option<usize> {
        self.step(-1)
    }

    /// Pilih indeks `index` dan tutup daftar. `false` bila di luar
    /// jangkauan, nonaktif, atau komponen nonaktif.
    pub fn select(&mut self, index: usize) -> bool {
        if self.disabled {
            return false;
        }
        match self.options.get(index) {
            Some(option) if !option.disabled => {
                self.selected = Some(index);
                self.highlighted = Some(index);
                self.open = false;
                true
            }
            _ => false,
        }
    }

    /// Pilih pilihan yang sedang disorot.
    pub fn select_highlighted(&mut self) -> Option<usize> {
        let index = self.highlighted?;
        self.select(index).then_some(index)
    }

    /// Tangani keyboard: Down/Up membuka lalu menggeser sorotan,
    /// Enter/Space membuka atau memilih sorotan, Escape menutup,
    /// Home/End ke ujung, PageUp/PageDown melompat lima pilihan.
    /// `true` bila tombol ditangani.
    pub fn handle_key(&mut self, key: Key) -> bool {
        if self.disabled {
            return false;
        }
        match key {
            Key::Down => {
                if self.open {
                    self.highlight_next();
                } else {
                    self.open_menu();
                }
                true
            }
            Key::Up => {
                if self.open {
                    self.highlight_previous();
                } else {
                    self.open_menu();
                    self.highlighted = self.last_enabled();
                }
                true
            }
            Key::Enter | Key::Space => {
                if self.open {
                    self.select_highlighted();
                } else {
                    self.open_menu();
                }
                true
            }
            Key::Escape => {
                let was_open = self.open;
                self.close_menu();
                was_open
            }
            Key::Home if self.open => {
                self.highlighted = self.first_enabled();
                true
            }
            Key::End if self.open => {
                self.highlighted = self.last_enabled();
                true
            }
            Key::PageDown if self.open => {
                for _ in 0..5 {
                    self.highlight_next();
                }
                true
            }
            Key::PageUp if self.open => {
                for _ in 0..5 {
                    self.highlight_previous();
                }
                true
            }
            _ => false,
        }
    }

    /// Gambar pemicu + daftar pilihan bila terbuka. Klik pemicu
    /// melaporkan `Toggled(label, terbuka_baru)`, klik pilihan
    /// `Selected(label, i)`. Sorotan keyboard dan pilihan terpilih
    /// dibedakan latarnya; cincin fokus tampil bila `focused`.
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        let id = event_id(&self.label, "Select");
        let fg = if self.disabled {
            faint(theme)
        } else {
            theme.foreground
        };
        let trigger = button(
            row(vec![
                themed_text(self.display_text().to_string(), 13.0, fg),
                Space::new().width(Length::Fill).into(),
                themed_text(
                    if self.open { "▴" } else { "▾" }.to_string(),
                    12.0,
                    muted(theme),
                ),
            ])
            .spacing(8)
            .align_y(Alignment::Center),
        )
        .padding([8.0, 11.0])
        .width(Length::Fill)
        .style(flat_style(
            theme,
            raised(theme),
            fg,
            7.0,
            Some(if self.open || self.focused {
                theme.accent
            } else {
                theme.border
            }),
        ))
        .on_press_maybe((!self.disabled).then(|| ComponentEvent::Toggled(id.clone(), !self.open)));

        let mut children: Vec<Element<'_, ComponentEvent>> = Vec::new();
        if !self.label.trim().is_empty() {
            children.push(field_label(&self.label, theme, self.disabled));
        }
        children.push(trigger.into());
        if self.open {
            const MAX_RENDERED_OPTIONS: usize = 200;
            let total_options = self.options.len();
            let (start, end) = if total_options > MAX_RENDERED_OPTIONS {
                let anchor = self.highlighted.or(self.selected).unwrap_or(0);
                let start = anchor
                    .saturating_sub(MAX_RENDERED_OPTIONS / 2)
                    .min(total_options - MAX_RENDERED_OPTIONS);
                (start, start + MAX_RENDERED_OPTIONS)
            } else {
                (0, total_options)
            };
            let mut options: Vec<Element<'_, ComponentEvent>> =
                Vec::with_capacity((end - start) + 2);
            if start > 0 {
                options.push(themed_text(
                    format!("… {start} opsi sebelumnya"),
                    11.5,
                    faint(theme),
                ));
            }
            for index in start..end {
                let option = &self.options[index];
                let highlighted = self.highlighted == Some(index);
                let selected = self.selected == Some(index);
                let bg = if highlighted {
                    accent_bg(theme)
                } else if selected {
                    hover(theme)
                } else {
                    raised(theme)
                };
                let option_fg = if option.disabled {
                    faint(theme)
                } else {
                    theme.foreground
                };
                let mark = if selected { "✓ " } else { "  " };
                options.push(
                    button(text(format!("{mark}{}", option.label)).size(context_font_size(12.5)))
                        .padding([6.0, 10.0])
                        .width(Length::Fill)
                        .style(flat_style(theme, bg, option_fg, 6.0, None))
                        .on_press_maybe(
                            (!option.disabled && !self.disabled)
                                .then(|| ComponentEvent::Selected(id.clone(), index)),
                        )
                        .into(),
                );
            }
            let remaining = total_options.saturating_sub(end);
            if remaining > 0 {
                options.push(themed_text(
                    format!("… dan {remaining} opsi lainnya"),
                    11.5,
                    faint(theme),
                ));
            }
            let list_content: Element<'_, ComponentEvent> = if total_options > 12 {
                scrollable(column(options).spacing(2).width(Length::Fill))
                    .height(Length::Fixed(280.0))
                    .width(Length::Fill)
                    .into()
            } else {
                column(options).spacing(2).width(Length::Fill).into()
            };
            let theme_panel = theme.clone();
            children.push(
                container(list_content)
                    .padding(5)
                    .width(Length::Fill)
                    .style(move |_| container::Style {
                        text_color: Some(iced_color(theme_panel.foreground)),
                        background: Some(Background::Color(iced_color(raised(&theme_panel)))),
                        border: Border {
                            color: iced_color(theme_panel.border),
                            width: 1.0,
                            radius: 9.0.into(),
                        },
                        shadow: Shadow::default(),
                        snap: false,
                    })
                    .into(),
            );
        }
        focus_ring(
            column(children).spacing(6).width(Length::Fill),
            theme,
            self.focused,
        )
    }
}

impl Accessible for Select {
    fn semantics(&self) -> Semantics {
        Semantics::new(AccessibleRole::ListBox, event_id(&self.label, "Select"))
            .with_value(self.display_text().to_string())
            .with_expanded(self.open)
            .with_disabled(self.disabled)
            .with_hint("panah untuk memilih, Enter untuk menetapkan, Escape untuk menutup")
    }
}

// ---------------------------------------------------------------------------
// NumberInput
// ---------------------------------------------------------------------------

/// Urai teks angka yang ditulis manusia, termasuk format Indonesia.
///
/// Mendukung `12`, `-3,5`, `1.250,75` (titik ribuan, koma desimal),
/// `1,250.75` (koma ribuan, titik desimal), `1.250.000` (ribuan),
/// dan notasi ilmiah `1e3`. Mengembalikan `None` untuk teks kosong,
/// huruf, `inf`/`nan`, atau pemisah yang tidak masuk akal.
pub fn parse_number(text: &str) -> Option<f64> {
    let cleaned = text.trim();
    if cleaned.is_empty() || cleaned.chars().any(char::is_whitespace) {
        // Spasi di tengah tidak digabung diam-diam: "1 2" bukan 12.
        return None;
    }
    let lower = cleaned.to_ascii_lowercase();
    if lower.contains("inf") || lower.contains("nan") {
        return None;
    }
    // Notasi ilmiah: mantissa divalidasi seperti angka biasa,
    // eksponen harus bilangan bulat bertanda opsional.
    if let Some(e_index) = lower.find('e') {
        let (mantissa, exponent) = cleaned.split_at(e_index);
        let exponent = &exponent[1..];
        let exponent_digits = exponent.strip_prefix(['-', '+']).unwrap_or(exponent);
        if exponent_digits.is_empty() || !exponent_digits.chars().all(|c| c.is_ascii_digit()) {
            return None;
        }
        let mantissa = parse_plain_number(mantissa)?;
        return format!("{mantissa}e{exponent}")
            .parse::<f64>()
            .ok()
            .filter(|v| v.is_finite());
    }
    parse_plain_number(cleaned)
}

/// Angka tanpa eksponen dengan pemisah ribuan/desimal Indonesia
/// atau Inggris. Grup ribuan harus benar-benar berkelompok tiga
/// digit: "1.250.000" sah, "1..2", "12,34,56", dan "1.2.3" tidak.
fn parse_plain_number(text: &str) -> Option<f64> {
    let sign_len = usize::from(text.starts_with(['-', '+']));
    let body = &text[sign_len..];
    if body.is_empty()
        || !body
            .chars()
            .all(|c| c.is_ascii_digit() || c == '.' || c == ',')
        || !body.chars().any(|c| c.is_ascii_digit())
        || body.contains("..")
        || body.contains(",,")
        || body.contains(".,")
        || body.contains(",.")
    {
        return None;
    }
    let dots = body.matches('.').count();
    let commas = body.matches(',').count();
    let normalized = if dots > 0 && commas > 0 {
        // Pemisah terakhir adalah pemisah desimal; yang lain harus
        // mengelompokkan bagian bulat per tiga digit.
        let (decimal, thousand) = if body.rfind(',') > body.rfind('.') {
            (',', '.')
        } else {
            ('.', ',')
        };
        let (integer, fraction) = body.rsplit_once(decimal)?;
        if fraction.is_empty()
            || !fraction.chars().all(|c| c.is_ascii_digit())
            || !valid_thousand_groups(integer, thousand)
        {
            return None;
        }
        format!("{}.{}", integer.replace(thousand, ""), fraction)
    } else if commas > 1 || dots > 1 {
        let thousand = if commas > 1 { ',' } else { '.' };
        if !valid_thousand_groups(body, thousand) {
            return None;
        }
        body.replace(thousand, "")
    } else if commas == 1 {
        body.replace(',', ".")
    } else {
        body.to_string()
    };
    let signed = format!("{}{}", &text[..sign_len], normalized);
    signed.parse::<f64>().ok().filter(|v| v.is_finite())
}

/// Apakah `integer` adalah grup ribuan sah dengan pemisah
/// `thousand`: grup pertama 1-3 digit, grup berikutnya tepat 3.
fn valid_thousand_groups(integer: &str, thousand: char) -> bool {
    let mut groups = integer.split(thousand);
    let Some(first) = groups.next() else {
        return false;
    };
    if first.is_empty() || first.len() > 3 || !first.chars().all(|c| c.is_ascii_digit()) {
        return false;
    }
    groups.all(|group| group.len() == 3 && group.chars().all(|c| c.is_ascii_digit()))
}

/// Kolom masukan angka dengan tombol naik/turun, rentang, dan langkah.
///
/// `text` adalah isi yang sedang diketik; [`NumberInput::commit_text`]
/// mengurainya (format Indonesia didukung, lihat [`parse_number`]),
/// menjepit ke rentang, dan menjepret ke langkah. Teks tak valid
/// mengisi `error` dan nilai lama dipertahankan.
#[derive(Debug, Clone, PartialEq)]
pub struct NumberInput {
    pub label: String,
    pub value: f64,
    pub text: String,
    pub min: f64,
    pub max: f64,
    pub step: f64,
    pub error: Option<String>,
    pub disabled: bool,
    pub focused: bool,
}

impl NumberInput {
    pub fn new(label: impl Into<String>, value: f64, min: f64, max: f64) -> Self {
        let (min, max) = sanitize_bounds_f64(min, max);
        let mut input = Self {
            label: label.into(),
            value: min,
            text: String::new(),
            min,
            max,
            step: 1.0,
            error: None,
            disabled: false,
            focused: false,
        };
        input.set_value(value);
        input
    }

    pub fn with_step(mut self, step: f64) -> Self {
        self.step = if step.is_finite() && step > 0.0 {
            step
        } else {
            1.0
        };
        let value = self.value;
        self.set_value(value);
        self
    }

    fn snap(&self, value: f64) -> f64 {
        // Field publik bisa diubah host sesudah konstruksi; batas
        // dan langkah dinormalkan lagi di sini agar tidak panik
        // (clamp dengan batas NaN) atau menghasilkan NaN.
        let (min, max) = sanitize_bounds_f64(self.min, self.max);
        let clamped = if value.is_nan() {
            min
        } else {
            value.clamp(min, max)
        };
        // Nilai tak hingga hanya lolos bila batasnya juga tak
        // hingga; teksnya tidak akan bisa diurai balik, jadi jepit
        // ke batas hingga terdekat (atau 0).
        let clamped = if clamped.is_finite() {
            clamped
        } else if clamped > 0.0 {
            if max.is_finite() {
                max
            } else {
                f64::MAX / 2.0
            }
        } else if min.is_finite() {
            min
        } else {
            f64::MIN / 2.0
        };
        if !self.step.is_finite() || self.step <= 0.0 || clamped == min || clamped == max {
            return clamped;
        }
        let steps = ((clamped - min) / self.step).round();
        if !steps.is_finite() {
            return clamped;
        }
        let snapped = min + steps * self.step;
        if snapped.is_finite() {
            snapped.clamp(min, max)
        } else {
            clamped
        }
    }

    /// Teks nilai ringkas, mis. `"42"` atau `"3.5"`.
    pub fn value_text(&self) -> String {
        format_number_f64(self.value)
    }

    /// Tetapkan nilai (dijepit + dijepret) dan sinkronkan teks.
    /// Nonaktif tidak berubah. Mengembalikan nilai sesudahnya.
    pub fn set_value(&mut self, value: f64) -> f64 {
        if !self.disabled {
            self.value = self.snap(value);
            self.text = self.value_text();
            self.error = None;
        }
        self.value
    }

    /// Tetapkan teks ketikan tanpa mengurai (untuk event TextChanged).
    pub fn set_text(&mut self, text: impl Into<String>) {
        if !self.disabled {
            self.text = text.into();
        }
    }

    /// Urai `text` menjadi nilai. Berhasil: nilai diperbarui, teks
    /// dinormalkan, `error` dibersihkan. Gagal: `error` terisi dan
    /// nilai lama dipertahankan.
    pub fn commit_text(&mut self) -> bool {
        if self.disabled {
            return false;
        }
        match parse_number(&self.text) {
            Some(parsed) => {
                self.set_value(parsed);
                true
            }
            None => {
                self.error = Some(format!("\"{}\" bukan angka yang valid", self.text.trim()));
                false
            }
        }
    }

    /// Batalkan ketikan: teks kembali ke nilai saat ini.
    pub fn revert_text(&mut self) {
        self.text = self.value_text();
        self.error = None;
    }

    /// Naikkan satu langkah dari teks/nilai saat ini.
    pub fn increment(&mut self) -> f64 {
        let base = parse_number(&self.text).unwrap_or(self.value);
        self.set_value(base + self.step)
    }

    /// Turunkan satu langkah dari teks/nilai saat ini.
    pub fn decrement(&mut self) -> f64 {
        let base = parse_number(&self.text).unwrap_or(self.value);
        self.set_value(base - self.step)
    }

    /// Tangani keyboard: Up/Down satu langkah, PageUp/PageDown
    /// sepuluh langkah, Home/End ke ujung rentang, Enter menetapkan
    /// teks, Escape membatalkan ketikan.
    pub fn handle_key(&mut self, key: Key) -> bool {
        if self.disabled {
            return false;
        }
        match key {
            Key::Up => {
                self.increment();
                true
            }
            Key::Down => {
                self.decrement();
                true
            }
            Key::PageUp => {
                let base = parse_number(&self.text).unwrap_or(self.value);
                self.set_value(base + self.step * 10.0);
                true
            }
            Key::PageDown => {
                let base = parse_number(&self.text).unwrap_or(self.value);
                self.set_value(base - self.step * 10.0);
                true
            }
            Key::Home => {
                self.set_value(self.min);
                true
            }
            Key::End => {
                self.set_value(self.max);
                true
            }
            Key::Enter => self.commit_text(),
            Key::Escape => {
                self.revert_text();
                true
            }
            _ => false,
        }
    }

    /// Gambar label + kolom angka + tombol −/+. Ketikan melaporkan
    /// `TextChanged(label, teks)`, Enter `Submitted(label, teks)`,
    /// tombol langkah `ValueChanged(label, nilai_baru)`.
    ///
    /// Catatan presisi: `ComponentEvent::ValueChanged` membawa `f32`
    /// untuk kompatibilitas API; untuk angka besar yang memerlukan
    /// presisi penuh `f64`, gunakan [`NumberInput::increment`],
    /// [`NumberInput::decrement`], atau [`NumberInput::commit_text`].
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        let id = event_id(&self.label, "NumberInput");
        let disabled = self.disabled;
        let input = text_input("0", &self.text)
            .size(context_font_size(13.0))
            .padding([8.0, 11.0])
            .width(Length::Fill)
            .on_input_maybe((!disabled).then(|| {
                let id = id.clone();
                move |value: String| ComponentEvent::TextChanged(id.clone(), value)
            }))
            .on_submit_maybe(
                (!disabled).then(|| ComponentEvent::Submitted(id.clone(), self.text.clone())),
            )
            .style(input_style(theme, disabled, self.error.is_some()));
        let step_button = |glyph: &str, delta: f64| {
            // Sama seperti increment()/decrement(): dijepret ke
            // langkah, bukan hanya dijepit ke rentang.
            let next = self.snap(parse_number(&self.text).unwrap_or(self.value) + delta);
            let event_value = next as f32;
            button(text(glyph.to_string()).size(context_font_size(14.0)))
                .padding([8.0, 10.0])
                .style(flat_style(
                    theme,
                    raised(theme),
                    if disabled {
                        faint(theme)
                    } else {
                        theme.foreground
                    },
                    7.0,
                    Some(theme.border),
                ))
                .on_press_maybe(
                    (!disabled && event_value.is_finite())
                        .then(|| ComponentEvent::ValueChanged(id.clone(), event_value)),
                )
        };
        let mut children: Vec<Element<'_, ComponentEvent>> = Vec::new();
        if !self.label.trim().is_empty() {
            children.push(field_label(&self.label, theme, disabled));
        }
        children.push(
            row(vec![
                step_button("−", -self.step).into(),
                input.into(),
                step_button("+", self.step).into(),
            ])
            .spacing(6)
            .align_y(Alignment::Center)
            .into(),
        );
        if let Some(error) = &self.error {
            children.push(themed_text(error.clone(), 12.0, theme.syntax.error));
        }
        focus_ring(
            column(children).spacing(6).width(Length::Fill),
            theme,
            self.focused,
        )
    }
}

fn format_number_f64(value: f64) -> String {
    if value.fract() == 0.0 && value.abs() < 1_000_000_000.0 {
        format!("{}", value as i64)
    } else {
        let text = format!("{value:.4}");
        let text = text.trim_end_matches('0').trim_end_matches('.').to_string();
        // Nilai kecil (mis. 0.00004) tidak boleh tampil sebagai
        // "0" lalu berubah saat teksnya ditetapkan balik.
        if text.parse::<f64>().is_ok_and(|parsed| parsed == value) {
            text
        } else {
            format!("{value}")
        }
    }
}

impl Accessible for NumberInput {
    fn semantics(&self) -> Semantics {
        Semantics::new(
            AccessibleRole::SpinButton,
            event_id(&self.label, "NumberInput"),
        )
        .with_value(format!(
            "{} (rentang {} sampai {})",
            self.value_text(),
            format_number_f64(self.min),
            format_number_f64(self.max)
        ))
        .with_disabled(self.disabled)
        .with_hint("panah atas/bawah mengubah nilai, Enter menetapkan")
    }
}

// ---------------------------------------------------------------------------
// ColorPicker
// ---------------------------------------------------------------------------

/// Warna dalam ruang HSV: rona 0..360 derajat, jenuh 0..=1, cerah 0..=1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hsv {
    pub hue: f32,
    pub saturation: f32,
    pub value: f32,
}

/// Konversi RGB(A) ke HSV; alfa diabaikan.
pub fn rgb_to_hsv(color: Color) -> Hsv {
    let r = f32::from(color.r) / 255.0;
    let g = f32::from(color.g) / 255.0;
    let b = f32::from(color.b) / 255.0;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    let hue = if delta == 0.0 {
        0.0
    } else if max == r {
        60.0 * (((g - b) / delta) % 6.0)
    } else if max == g {
        60.0 * ((b - r) / delta + 2.0)
    } else {
        60.0 * ((r - g) / delta + 4.0)
    };
    Hsv {
        hue: hue.rem_euclid(360.0),
        saturation: if max == 0.0 { 0.0 } else { delta / max },
        value: max,
    }
}

/// Konversi HSV ke RGB dengan alfa `alpha`.
pub fn hsv_to_rgb(hsv: Hsv, alpha: u8) -> Color {
    // Rona NaN/tak hingga dulu diam-diam menjadi merah murni.
    let hue = if hsv.hue.is_finite() {
        hsv.hue.rem_euclid(360.0)
    } else {
        0.0
    };
    let saturation = clamp_f32(hsv.saturation, 0.0, 1.0);
    let value = clamp_f32(hsv.value, 0.0, 1.0);
    let chroma = value * saturation;
    let x = chroma * (1.0 - ((hue / 60.0) % 2.0 - 1.0).abs());
    let m = value - chroma;
    let (r, g, b) = if hue < 60.0 {
        (chroma, x, 0.0)
    } else if hue < 120.0 {
        (x, chroma, 0.0)
    } else if hue < 180.0 {
        (0.0, chroma, x)
    } else if hue < 240.0 {
        (0.0, x, chroma)
    } else if hue < 300.0 {
        (x, 0.0, chroma)
    } else {
        (chroma, 0.0, x)
    };
    let channel = |component: f32| ((component + m) * 255.0).round().clamp(0.0, 255.0) as u8;
    Color::rgba(channel(r), channel(g), channel(b), alpha)
}

/// Urai warna heksadesimal `#RGB`, `#RRGGBB`, atau `#RRGGBBAA`
/// (tanda `#` boleh ada boleh tidak).
pub fn parse_hex_color(text: &str) -> Option<Color> {
    let digits = text.trim().strip_prefix('#').unwrap_or(text.trim());
    let expanded;
    let digits = if digits.len() == 3 {
        expanded = digits.chars().flat_map(|c| [c, c]).collect::<String>();
        &expanded
    } else {
        digits
    };
    Color::from_hex(&format!("#{digits}")).ok()
}

/// Pemilih warna: contoh warna (swatch) + kolom heksadesimal, dan saat
/// terbuka palet warna siap pakai serta penggeser rona/jenuh/cerah.
#[derive(Debug, Clone, PartialEq)]
pub struct ColorPicker {
    pub label: String,
    pub color: Color,
    pub hex_text: String,
    pub swatches: Vec<Color>,
    pub open: bool,
    pub disabled: bool,
    pub focused: bool,
    pub error: Option<String>,
}

impl ColorPicker {
    /// Palet bawaan bernuansa hutan (hijau, tanah, langit, bunga).
    pub fn default_swatches() -> Vec<Color> {
        [
            (0x2E, 0x7D, 0x32),
            (0x66, 0xBB, 0x6A),
            (0xA5, 0xD6, 0xA7),
            (0x8D, 0x6E, 0x63),
            (0xD7, 0xCC, 0xC8),
            (0x29, 0xB6, 0xF6),
            (0x5C, 0x6B, 0xC0),
            (0xFF, 0xCA, 0x28),
            (0xEF, 0x6C, 0x00),
            (0xE5, 0x39, 0x35),
            (0xAB, 0x47, 0xBC),
            (0x26, 0x32, 0x38),
        ]
        .into_iter()
        .map(|(r, g, b)| Color::rgb(r, g, b))
        .collect()
    }

    pub fn new(label: impl Into<String>, color: Color) -> Self {
        Self {
            label: label.into(),
            hex_text: color.to_hex(),
            color,
            swatches: Self::default_swatches(),
            open: false,
            disabled: false,
            focused: false,
            error: None,
        }
    }

    /// Warna saat ini dalam HSV.
    pub fn hsv(&self) -> Hsv {
        rgb_to_hsv(self.color)
    }

    /// Tetapkan warna dan sinkronkan teks heksadesimal.
    pub fn set_color(&mut self, color: Color) {
        if !self.disabled {
            self.color = color;
            self.hex_text = color.to_hex();
            self.error = None;
        }
    }

    /// Tetapkan warna dari HSV (alfa dipertahankan).
    pub fn set_hsv(&mut self, hsv: Hsv) {
        let alpha = self.color.a;
        self.set_color(hsv_to_rgb(hsv, alpha));
    }

    /// Tetapkan teks heksadesimal tanpa mengurai.
    pub fn set_hex_text(&mut self, text: impl Into<String>) {
        if !self.disabled {
            self.hex_text = text.into();
        }
    }

    /// Urai `hex_text` menjadi warna; gagal mengisi `error` dan
    /// mempertahankan warna lama.
    pub fn commit_hex(&mut self) -> bool {
        if self.disabled {
            return false;
        }
        match parse_hex_color(&self.hex_text) {
            Some(color) => {
                self.set_color(color);
                true
            }
            None => {
                self.error = Some(format!(
                    "\"{}\" bukan warna heksadesimal yang valid",
                    self.hex_text.trim()
                ));
                false
            }
        }
    }

    /// Pilih warna palet pada indeks `index`.
    pub fn select_swatch(&mut self, index: usize) -> bool {
        if self.disabled {
            return false;
        }
        match self.swatches.get(index) {
            Some(color) => {
                let color = *color;
                self.set_color(color);
                true
            }
            None => false,
        }
    }

    pub fn toggle_open(&mut self) -> bool {
        if !self.disabled {
            self.open = !self.open;
        }
        self.open
    }

    /// Tangani keyboard: Enter/Space membuka/menutup, Escape
    /// menutup, Left/Right memutar rona 5 derajat, Up/Down mengubah
    /// kecerahan, PageUp/PageDown kejenuhan.
    pub fn handle_key(&mut self, key: Key) -> bool {
        if self.disabled {
            return false;
        }
        let mut hsv = self.hsv();
        match key {
            Key::Enter | Key::Space => {
                self.toggle_open();
                true
            }
            Key::Escape => {
                let was_open = self.open;
                self.open = false;
                was_open
            }
            Key::Left => {
                hsv.hue = (hsv.hue - 5.0).rem_euclid(360.0);
                self.set_hsv(hsv);
                true
            }
            Key::Right => {
                hsv.hue = (hsv.hue + 5.0).rem_euclid(360.0);
                self.set_hsv(hsv);
                true
            }
            Key::Up => {
                hsv.value = clamp_f32(hsv.value + 0.05, 0.0, 1.0);
                self.set_hsv(hsv);
                true
            }
            Key::Down => {
                hsv.value = clamp_f32(hsv.value - 0.05, 0.0, 1.0);
                self.set_hsv(hsv);
                true
            }
            Key::PageUp => {
                hsv.saturation = clamp_f32(hsv.saturation + 0.05, 0.0, 1.0);
                self.set_hsv(hsv);
                true
            }
            Key::PageDown => {
                hsv.saturation = clamp_f32(hsv.saturation - 0.05, 0.0, 1.0);
                self.set_hsv(hsv);
                true
            }
            _ => false,
        }
    }

    /// Gambar contoh warna + kolom heksadesimal (+ panel palet dan
    /// penggeser HSV bila terbuka). Klik contoh warna melaporkan
    /// `Toggled(label, terbuka_baru)`, klik palet
    /// `Selected(label, i)`, ketikan heksadesimal
    /// `TextChanged(label, teks)`, Enter `Submitted(label, teks)`,
    /// penggeser `ValueChanged("label:hue"|"label:saturation"|
    /// "label:value", nilai)`.
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        let id = event_id(&self.label, "ColorPicker");
        let disabled = self.disabled;
        let swatch = button(Space::new().width(28.0).height(28.0))
            .padding(0)
            .style(flat_style(
                theme,
                self.color,
                theme.foreground,
                7.0,
                Some(if self.focused || self.open {
                    theme.accent
                } else {
                    theme.border
                }),
            ))
            .on_press_maybe((!disabled).then(|| ComponentEvent::Toggled(id.clone(), !self.open)));
        let hex_input = text_input("#RRGGBB", &self.hex_text)
            .size(context_font_size(13.0))
            .padding([8.0, 11.0])
            .width(Length::Fill)
            .on_input_maybe((!disabled).then(|| {
                let id = id.clone();
                move |value: String| ComponentEvent::TextChanged(id.clone(), value)
            }))
            .on_submit_maybe(
                (!disabled).then(|| ComponentEvent::Submitted(id.clone(), self.hex_text.clone())),
            )
            .style(input_style(theme, disabled, self.error.is_some()));

        let mut children: Vec<Element<'_, ComponentEvent>> = Vec::new();
        if !self.label.trim().is_empty() {
            children.push(field_label(&self.label, theme, disabled));
        }
        children.push(
            row(vec![swatch.into(), hex_input.into()])
                .spacing(8)
                .align_y(Alignment::Center)
                .into(),
        );
        if let Some(error) = &self.error {
            children.push(themed_text(error.clone(), 12.0, theme.syntax.error));
        }
        if self.open {
            let mut palette: Vec<Element<'_, ComponentEvent>> = Vec::new();
            for (index, color) in self.swatches.iter().enumerate() {
                let border = if *color == self.color {
                    theme.accent
                } else {
                    theme.border
                };
                palette.push(
                    button(Space::new().width(24.0).height(24.0))
                        .padding(0)
                        .style(flat_style(
                            theme,
                            *color,
                            theme.foreground,
                            6.0,
                            Some(border),
                        ))
                        .on_press_maybe(
                            (!disabled).then(|| ComponentEvent::Selected(id.clone(), index)),
                        )
                        .into(),
                );
            }
            children.push(row(palette).spacing(6).into());
            let hsv = self.hsv();
            let channel = |name: &str,
                           range: std::ops::RangeInclusive<f32>,
                           value: f32,
                           step: f32| {
                let event_id = format!("{id}:{name}");
                let control: Element<'_, ComponentEvent> = if disabled {
                    // Saat nonaktif, jangan pasang slider aktif /
                    // callback `on_change` sama sekali.
                    let theme_bar = theme.clone();
                    let ratio = {
                        let span = *range.end() - *range.start();
                        if span > 0.0 && span.is_finite() && value.is_finite() {
                            clamp_f32((value - *range.start()) / span, 0.0, 1.0)
                        } else {
                            0.0
                        }
                    };
                    row(vec![
                        container(Space::new().width(Length::Fill).height(6.0))
                            .width(Length::Fill)
                            .height(6.0)
                            .style(move |_| container::Style {
                                text_color: None,
                                background: Some(Background::Color(iced_color(raised(&theme_bar)))),
                                border: Border {
                                    color: iced_color(theme_bar.border),
                                    width: 0.0,
                                    radius: 3.0.into(),
                                },
                                shadow: Shadow::default(),
                                snap: false,
                            })
                            .into(),
                        themed_text(format!("{:.0}%", ratio * 100.0), 11.0, faint(theme)),
                    ])
                    .spacing(8)
                    .align_y(Alignment::Center)
                    .width(Length::Fill)
                    .into()
                } else {
                    slider(range, value, move |new_value| {
                        ComponentEvent::ValueChanged(event_id.clone(), new_value)
                    })
                    .step(step)
                    .width(Length::Fill)
                    .style(slider_style(theme, theme.accent))
                    .into()
                };
                row(vec![
                    themed_text(
                        name.to_string(),
                        11.5,
                        if disabled { faint(theme) } else { muted(theme) },
                    ),
                    control,
                ])
                .spacing(8)
                .align_y(Alignment::Center)
                .into()
            };
            children.push(channel("hue", 0.0..=360.0, hsv.hue, 1.0));
            children.push(channel("saturation", 0.0..=1.0, hsv.saturation, 0.01));
            children.push(channel("value", 0.0..=1.0, hsv.value, 0.01));
        }
        focus_ring(
            column(children).spacing(6).width(Length::Fill),
            theme,
            self.focused,
        )
    }
}

impl Accessible for ColorPicker {
    fn semantics(&self) -> Semantics {
        Semantics::new(
            AccessibleRole::ColorWell,
            event_id(&self.label, "ColorPicker"),
        )
        .with_value(self.color.to_hex())
        .with_expanded(self.open)
        .with_disabled(self.disabled)
        .with_hint("panah kiri/kanan memutar rona, atas/bawah kecerahan")
    }
}

// ---------------------------------------------------------------------------
// RangeSlider
// ---------------------------------------------------------------------------

/// Ibu jari [`RangeSlider`] yang sedang fokus/digeser.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RangeThumb {
    #[default]
    Low,
    High,
}

/// Penggeser rentang dua ibu jari (nilai bawah dan atas dalam satu
/// rentang). Kedua nilai selalu terjaga `min <= low <= high <= max`.
#[derive(Debug, Clone, PartialEq)]
pub struct RangeSlider {
    pub label: String,
    pub low: f32,
    pub high: f32,
    pub min: f32,
    pub max: f32,
    pub step: f32,
    pub focused_thumb: RangeThumb,
    pub disabled: bool,
    pub focused: bool,
}

impl RangeSlider {
    pub fn new(label: impl Into<String>, low: f32, high: f32, min: f32, max: f32) -> Self {
        let (min, max) = sanitize_bounds_f32(min, max);
        // Batas tak hingga membuat langkah dan jepretan runtuh ke
        // -inf; jepit ke rentang hingga yang sangat lebar.
        let min = if min.is_finite() { min } else { f32::MIN / 2.0 };
        let max = if max.is_finite() { max } else { f32::MAX / 2.0 };
        let mut range = Self {
            label: label.into(),
            low: min,
            high: max,
            min,
            max,
            step: if max > min && (max - min).is_finite() {
                (max - min) / 100.0
            } else {
                1.0
            },
            focused_thumb: RangeThumb::Low,
            disabled: false,
            focused: false,
        };
        range.set_low(low);
        range.set_high(high);
        range
    }

    pub fn with_step(mut self, step: f32) -> Self {
        self.step = if step.is_finite() && step > 0.0 {
            step
        } else {
            0.0
        };
        let (low, high) = (self.low, self.high);
        self.set_low(low);
        self.set_high(high);
        self
    }

    fn snap(&self, value: f32) -> f32 {
        let (min, max) = sanitize_bounds_f32(self.min, self.max);
        let clamped = clamp_f32(value, min, max);
        let clamped = if clamped.is_finite() {
            clamped
        } else if clamped > 0.0 {
            f32::MAX / 2.0
        } else {
            f32::MIN / 2.0
        };
        if !self.step.is_finite() || self.step <= 0.0 || clamped == min || clamped == max {
            return clamped;
        }
        let steps = ((clamped - min) / self.step).round();
        if !steps.is_finite() {
            return clamped;
        }
        let snapped = min + steps * self.step;
        if snapped.is_finite() {
            clamp_f32(snapped, min, max)
        } else {
            clamped
        }
    }

    /// Tetapkan nilai bawah (tidak melewati nilai atas).
    pub fn set_low(&mut self, value: f32) -> f32 {
        if !self.disabled {
            self.low = self
                .snap(value)
                .min(clamp_f32(self.high, self.min, self.max));
        }
        self.low
    }

    /// Tetapkan nilai atas (tidak kurang dari nilai bawah).
    pub fn set_high(&mut self, value: f32) -> f32 {
        if !self.disabled {
            self.high = self
                .snap(value)
                .max(clamp_f32(self.low, self.min, self.max));
        }
        self.high
    }

    /// Lebar rentang terpilih.
    pub fn span(&self) -> f32 {
        self.high - self.low
    }

    /// Apakah `value` berada di dalam rentang terpilih.
    pub fn contains(&self, value: f32) -> bool {
        value >= self.low && value <= self.high
    }

    /// Pindah fokus ibu jari (Tab di dalam komponen).
    pub fn switch_thumb(&mut self) -> RangeThumb {
        self.focused_thumb = match self.focused_thumb {
            RangeThumb::Low => RangeThumb::High,
            RangeThumb::High => RangeThumb::Low,
        };
        self.focused_thumb
    }

    fn nudge(&mut self, steps: i32) {
        let unit = if self.step > 0.0 {
            self.step
        } else {
            (self.max - self.min) / 100.0
        };
        match self.focused_thumb {
            RangeThumb::Low => {
                let value = self.low + unit * steps as f32;
                self.set_low(value);
            }
            RangeThumb::High => {
                let value = self.high + unit * steps as f32;
                self.set_high(value);
            }
        }
    }

    /// Tangani keyboard: Tab berpindah ibu jari, panah menggeser ibu
    /// jari fokus satu langkah, PageUp/PageDown sepuluh langkah,
    /// Home/End ke ujung yang diizinkan ibu jari itu.
    pub fn handle_key(&mut self, key: Key) -> bool {
        if self.disabled {
            return false;
        }
        match key {
            Key::Tab | Key::BackTab => {
                self.switch_thumb();
                true
            }
            Key::Right | Key::Up => {
                self.nudge(1);
                true
            }
            Key::Left | Key::Down => {
                self.nudge(-1);
                true
            }
            Key::PageUp => {
                self.nudge(10);
                true
            }
            Key::PageDown => {
                self.nudge(-10);
                true
            }
            Key::Home => {
                match self.focused_thumb {
                    RangeThumb::Low => {
                        self.set_low(self.min);
                    }
                    RangeThumb::High => {
                        let low = self.low;
                        self.set_high(low);
                    }
                }
                true
            }
            Key::End => {
                match self.focused_thumb {
                    RangeThumb::Low => {
                        let high = self.high;
                        self.set_low(high);
                    }
                    RangeThumb::High => {
                        self.set_high(self.max);
                    }
                }
                true
            }
            _ => false,
        }
    }

    /// Gambar label + nilai, lalu dua penggeser berlabel Bawah/Atas.
    /// Menggeser melaporkan `ValueChanged("label:low", nilai)` atau
    /// `ValueChanged("label:high", nilai)`. Ibu jari fokus diberi
    /// cincin fokus bila komponen `focused`.
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        let id = event_id(&self.label, "RangeSlider");
        let tone = if self.disabled {
            faint(theme)
        } else {
            theme.accent
        };
        let header = row(vec![
            field_label(&id, theme, self.disabled),
            Space::new().width(Length::Fill).into(),
            themed_text(
                format!("{} – {}", format_f32(self.low), format_f32(self.high)),
                12.0,
                muted(theme),
            ),
        ])
        .spacing(8)
        .align_y(Alignment::Center);
        let thumb_row = |name: &str,
                         caption: &str,
                         range: std::ops::RangeInclusive<f32>,
                         value: f32,
                         thumb: RangeThumb| {
            let event_id = format!("{id}:{name}");
            let step = if self.step > 0.0 {
                self.step
            } else {
                ((self.max - self.min) / 1000.0).max(f32::EPSILON)
            };
            let control: Element<'_, ComponentEvent> =
                if self.disabled || range.end() <= range.start() {
                    themed_text(format_f32(value), 12.5, faint(theme))
                } else {
                    slider(range, value, move |new_value| {
                        ComponentEvent::ValueChanged(event_id.clone(), new_value)
                    })
                    .step(step)
                    .width(Length::Fill)
                    .style(slider_style(theme, tone))
                    .into()
                };
            let ringed = focus_ring(control, theme, self.focused && self.focused_thumb == thumb);
            row(vec![
                themed_text(caption.to_string(), 11.5, muted(theme)),
                ringed,
            ])
            .spacing(8)
            .align_y(Alignment::Center)
            .into()
        };
        focus_ring(
            column(vec![
                header.into(),
                thumb_row(
                    "low",
                    "Bawah",
                    self.min..=self.high.max(self.min),
                    self.low,
                    RangeThumb::Low,
                ),
                thumb_row(
                    "high",
                    "Atas",
                    self.low.min(self.max)..=self.max,
                    self.high,
                    RangeThumb::High,
                ),
            ])
            .spacing(6)
            .width(Length::Fill),
            theme,
            self.focused,
        )
    }
}

impl Accessible for RangeSlider {
    fn semantics(&self) -> Semantics {
        Semantics::new(AccessibleRole::Slider, event_id(&self.label, "RangeSlider"))
            .with_value(format!(
                "{} sampai {}",
                format_f32(self.low),
                format_f32(self.high)
            ))
            .with_disabled(self.disabled)
            .with_hint("Tab berpindah ibu jari, panah menggeser")
    }
}

// ---------------------------------------------------------------------------
// SplitButton
// ---------------------------------------------------------------------------

/// Satu aksi tambahan dalam menu [`SplitButton`]/[`FabMenu`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuAction {
    pub label: String,
    pub icon: Option<String>,
    pub disabled: bool,
}

impl MenuAction {
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            icon: None,
            disabled: false,
        }
    }

    pub fn with_icon(icon: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            icon: Some(icon.into()),
            disabled: false,
        }
    }

    pub fn disabled(mut self) -> Self {
        self.disabled = true;
        self
    }
}

/// Tombol utama dengan tombol chevron di sampingnya yang membuka menu
/// aksi terkait (mis. "Simpan" + "Simpan sebagai…").
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SplitButton {
    pub label: String,
    pub actions: Vec<MenuAction>,
    pub open: bool,
    pub highlighted: Option<usize>,
    pub tone: Tone,
    pub disabled: bool,
    pub focused: bool,
}

impl SplitButton {
    pub fn new(label: impl Into<String>, actions: Vec<MenuAction>) -> Self {
        Self {
            label: label.into(),
            actions,
            open: false,
            highlighted: None,
            tone: Tone::Accent,
            disabled: false,
            focused: false,
        }
    }

    fn first_enabled(&self) -> Option<usize> {
        self.actions.iter().position(|action| !action.disabled)
    }

    pub fn open_menu(&mut self) -> bool {
        if self.disabled {
            return false;
        }
        self.open = true;
        self.highlighted = self.first_enabled();
        true
    }

    pub fn close_menu(&mut self) {
        self.open = false;
    }

    pub fn toggle_open(&mut self) -> bool {
        if self.open {
            self.close_menu();
            false
        } else {
            self.open_menu()
        }
    }

    fn step(&mut self, delta: isize) -> Option<usize> {
        let len = self.actions.len();
        if len == 0 || self.first_enabled().is_none() {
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
            if !self.actions[index as usize].disabled {
                break;
            }
        }
        self.highlighted = Some(index as usize);
        self.highlighted
    }

    pub fn highlight_next(&mut self) -> Option<usize> {
        self.step(1)
    }

    pub fn highlight_previous(&mut self) -> Option<usize> {
        self.step(-1)
    }

    /// Pilih aksi menu pada indeks `index` dan tutup menu.
    pub fn select_action(&mut self, index: usize) -> bool {
        if self.disabled {
            return false;
        }
        match self.actions.get(index) {
            Some(action) if !action.disabled => {
                self.highlighted = Some(index);
                self.open = false;
                true
            }
            _ => false,
        }
    }

    /// Tangani keyboard: Down membuka/menggeser sorotan, Up
    /// menggeser ke atas, Enter/Space memilih sorotan (atau membuka
    /// menu bila tertutup), Escape menutup, Home/End ke ujung.
    pub fn handle_key(&mut self, key: Key) -> bool {
        if self.disabled {
            return false;
        }
        match key {
            Key::Down => {
                if self.open {
                    self.highlight_next();
                } else {
                    self.open_menu();
                }
                true
            }
            Key::Up if self.open => {
                self.highlight_previous();
                true
            }
            Key::Enter | Key::Space => {
                if self.open {
                    if let Some(index) = self.highlighted {
                        self.select_action(index);
                    }
                } else {
                    self.open_menu();
                }
                true
            }
            Key::Escape => {
                let was_open = self.open;
                self.close_menu();
                was_open
            }
            Key::Home if self.open => {
                self.highlighted = self.first_enabled();
                true
            }
            Key::End if self.open => {
                self.highlighted = self.actions.iter().rposition(|action| !action.disabled);
                true
            }
            _ => false,
        }
    }

    /// Gambar tombol utama + chevron (+ menu bila terbuka). Klik
    /// utama `Pressed(label)`, klik chevron
    /// `Toggled(label, terbuka_baru)`, klik aksi `Selected(label, i)`.
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        let id = event_id(&self.label, "SplitButton");
        let bg = if self.disabled {
            theme.foreground.with_alpha(31)
        } else {
            self.tone.color(theme)
        };
        let fg = if self.disabled {
            theme.foreground.with_alpha(97)
        } else {
            on_accent(theme)
        };
        let main = button(bold(self.label.clone(), 13.0, fg))
            .padding([0.0, 16.0])
            .height(36.0)
            .style(flat_style(theme, bg, fg, 18.0, None))
            .on_press_maybe((!self.disabled).then(|| ComponentEvent::Pressed(id.clone())));
        let chevron = button(text(if self.open { "▴" } else { "▾" }).size(context_font_size(12.0)))
            .padding([0.0, 10.0])
            .height(36.0)
            .style(flat_style(theme, bg, fg, 18.0, None))
            .on_press_maybe(
                (!self.disabled).then(|| ComponentEvent::Toggled(id.clone(), !self.open)),
            );
        let mut children: Vec<Element<'_, ComponentEvent>> =
            vec![row(vec![main.into(), chevron.into()])
                .spacing(2)
                .align_y(Alignment::Center)
                .into()];
        if self.open {
            let mut items: Vec<Element<'_, ComponentEvent>> = Vec::new();
            for (index, action) in self.actions.iter().enumerate() {
                let item_bg = if self.highlighted == Some(index) {
                    accent_bg(theme)
                } else {
                    raised(theme)
                };
                let item_fg = if action.disabled {
                    faint(theme)
                } else {
                    theme.foreground
                };
                items.push(
                    button(text(action.label.clone()).size(context_font_size(12.5)))
                        .padding([6.0, 10.0])
                        .width(Length::Fill)
                        .style(flat_style(theme, item_bg, item_fg, 6.0, None))
                        .on_press_maybe(
                            (!action.disabled && !self.disabled)
                                .then(|| ComponentEvent::Selected(id.clone(), index)),
                        )
                        .into(),
                );
            }
            let theme_panel = theme.clone();
            children.push(
                container(column(items).spacing(2))
                    .padding(5)
                    .width(Length::Fill)
                    .style(move |_| container::Style {
                        text_color: Some(iced_color(theme_panel.foreground)),
                        background: Some(Background::Color(iced_color(raised(&theme_panel)))),
                        border: Border {
                            color: iced_color(theme_panel.border),
                            width: 1.0,
                            radius: 9.0.into(),
                        },
                        shadow: Shadow::default(),
                        snap: false,
                    })
                    .into(),
            );
        }
        focus_ring(column(children).spacing(6), theme, self.focused)
    }
}

impl Accessible for SplitButton {
    fn semantics(&self) -> Semantics {
        Semantics::new(AccessibleRole::Button, event_id(&self.label, "SplitButton"))
            .with_expanded(self.open)
            .with_disabled(self.disabled)
            .with_hint("panah bawah membuka aksi lain, Escape menutup")
    }
}

// ---------------------------------------------------------------------------
// ButtonGroup
// ---------------------------------------------------------------------------

/// Kelompok tombol menyatu dengan satu pilihan aktif (mis. rata
/// kiri/tengah/kanan). Fokus keyboard terpisah dari pilihan: panah
/// memindah fokus, Enter/Space menetapkan pilihan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ButtonGroup {
    pub label: String,
    pub options: Vec<MenuAction>,
    pub selected: Option<usize>,
    pub focused_index: Option<usize>,
    pub orientation: Orientation,
    pub disabled: bool,
    pub focused: bool,
}

impl ButtonGroup {
    pub fn new(label: impl Into<String>, options: Vec<MenuAction>) -> Self {
        let first = options.iter().position(|option| !option.disabled);
        Self {
            label: label.into(),
            options,
            selected: first,
            focused_index: first,
            orientation: Orientation::Horizontal,
            disabled: false,
            focused: false,
        }
    }

    fn step_focus(&mut self, delta: isize) -> Option<usize> {
        let len = self.options.len();
        if len == 0 || self.options.iter().all(|option| option.disabled) {
            self.focused_index = None;
            return None;
        }
        let mut index = match self.focused_index {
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
        self.focused_index = Some(index as usize);
        self.focused_index
    }

    pub fn focus_next(&mut self) -> Option<usize> {
        self.step_focus(1)
    }

    pub fn focus_previous(&mut self) -> Option<usize> {
        self.step_focus(-1)
    }

    /// Tetapkan pilihan pada indeks `index` (sekaligus memfokusnya).
    pub fn select(&mut self, index: usize) -> bool {
        if self.disabled {
            return false;
        }
        match self.options.get(index) {
            Some(option) if !option.disabled => {
                self.selected = Some(index);
                self.focused_index = Some(index);
                true
            }
            _ => false,
        }
    }

    /// Tangani keyboard sesuai arah susunan: panah memindah fokus,
    /// Home/End ke ujung, Enter/Space menetapkan pilihan fokus.
    pub fn handle_key(&mut self, key: Key) -> bool {
        if self.disabled {
            return false;
        }
        let (forward, backward) = match self.orientation {
            Orientation::Horizontal => (Key::Right, Key::Left),
            Orientation::Vertical => (Key::Down, Key::Up),
        };
        if key == forward {
            self.focus_next();
            true
        } else if key == backward {
            self.focus_previous();
            true
        } else {
            match key {
                Key::Home => {
                    self.focused_index = self.options.iter().position(|option| !option.disabled);
                    true
                }
                Key::End => {
                    self.focused_index = self.options.iter().rposition(|option| !option.disabled);
                    true
                }
                Key::Enter | Key::Space => match self.focused_index {
                    Some(index) => self.select(index),
                    None => false,
                },
                _ => false,
            }
        }
    }

    /// Gambar tombol-tombol menyatu; pilihan aktif terisi aksen,
    /// fokus keyboard berbingkai aksen. Klik melaporkan
    /// `Selected(label, i)`.
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        let id = event_id(&self.label, "ButtonGroup");
        let mut buttons: Vec<Element<'_, ComponentEvent>> = Vec::new();
        for (index, option) in self.options.iter().enumerate() {
            let selected = self.selected == Some(index);
            let focused_here = self.focused && self.focused_index == Some(index);
            let (bg, fg) = if option.disabled || self.disabled {
                (raised(theme), faint(theme))
            } else if selected {
                (theme.accent, on_accent(theme))
            } else {
                (raised(theme), theme.foreground)
            };
            let caption = match &option.icon {
                Some(icon) => format!("{} {}", icon_glyph(icon), option.label),
                None => option.label.clone(),
            };
            buttons.push(
                button(bold(caption, 12.5, fg))
                    .padding([0.0, 14.0])
                    .height(34.0)
                    .style(flat_style(
                        theme,
                        bg,
                        fg,
                        8.0,
                        Some(if focused_here {
                            theme.accent
                        } else {
                            theme.border
                        }),
                    ))
                    .on_press_maybe(
                        (!option.disabled && !self.disabled)
                            .then(|| ComponentEvent::Selected(id.clone(), index)),
                    )
                    .into(),
            );
        }
        let group: Element<'_, ComponentEvent> = match self.orientation {
            Orientation::Horizontal => row(buttons).spacing(2).align_y(Alignment::Center).into(),
            Orientation::Vertical => column(buttons).spacing(2).into(),
        };
        let mut children: Vec<Element<'_, ComponentEvent>> = Vec::new();
        if !self.label.trim().is_empty() {
            children.push(field_label(&self.label, theme, self.disabled));
        }
        children.push(group);
        focus_ring(column(children).spacing(6), theme, self.focused)
    }
}

impl Accessible for ButtonGroup {
    fn semantics(&self) -> Semantics {
        let value = self
            .selected
            .and_then(|index| self.options.get(index))
            .map(|option| option.label.clone())
            .unwrap_or_else(|| "belum dipilih".to_string());
        Semantics::new(AccessibleRole::Group, event_id(&self.label, "ButtonGroup"))
            .with_value(value)
            .with_disabled(self.disabled)
            .with_hint("panah memindah fokus, Enter memilih")
    }
}

// ---------------------------------------------------------------------------
// FabMenu
// ---------------------------------------------------------------------------

/// Tombol aksi melayang (FAB) yang membuka menu aksi kecil di
/// atasnya; ikon utama berubah menjadi "×" saat terbuka.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FabMenu {
    pub label: String,
    pub icon: String,
    pub actions: Vec<MenuAction>,
    pub open: bool,
    pub highlighted: Option<usize>,
    pub disabled: bool,
    pub focused: bool,
}

impl FabMenu {
    pub fn new(label: impl Into<String>, actions: Vec<MenuAction>) -> Self {
        Self {
            label: label.into(),
            icon: "add".to_string(),
            actions,
            open: false,
            highlighted: None,
            disabled: false,
            focused: false,
        }
    }

    pub fn toggle_open(&mut self) -> bool {
        if self.disabled {
            return false;
        }
        self.open = !self.open;
        if self.open {
            self.highlighted = self.actions.iter().position(|action| !action.disabled);
        }
        self.open
    }

    pub fn close(&mut self) {
        self.open = false;
    }

    fn step(&mut self, delta: isize) -> Option<usize> {
        let len = self.actions.len();
        if len == 0 || self.actions.iter().all(|action| action.disabled) {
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
            if !self.actions[index as usize].disabled {
                break;
            }
        }
        self.highlighted = Some(index as usize);
        self.highlighted
    }

    /// Pilih aksi pada indeks `index` dan tutup menu.
    pub fn select_action(&mut self, index: usize) -> bool {
        if self.disabled {
            return false;
        }
        match self.actions.get(index) {
            Some(action) if !action.disabled => {
                self.highlighted = Some(index);
                self.open = false;
                true
            }
            _ => false,
        }
    }

    /// Tangani keyboard: Enter/Space membuka/menutup atau memilih
    /// sorotan, Up/Down menggeser sorotan, Escape menutup.
    pub fn handle_key(&mut self, key: Key) -> bool {
        if self.disabled {
            return false;
        }
        match key {
            Key::Enter | Key::Space => {
                if self.open {
                    if let Some(index) = self.highlighted {
                        self.select_action(index);
                    }
                } else {
                    self.toggle_open();
                }
                true
            }
            Key::Up if self.open => {
                self.step(-1);
                true
            }
            Key::Down if self.open => {
                self.step(1);
                true
            }
            Key::Escape => {
                let was_open = self.open;
                self.close();
                was_open
            }
            _ => false,
        }
    }

    /// Gambar aksi-aksi (bila terbuka) di atas tombol utama bulat.
    /// Klik utama `Toggled(label, terbuka_baru)`, klik aksi
    /// `Selected(label, i)`.
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        let id = event_id(&self.label, "FabMenu");
        let mut children: Vec<Element<'_, ComponentEvent>> = Vec::new();
        if self.open {
            for (index, action) in self.actions.iter().enumerate() {
                let bg = if self.highlighted == Some(index) {
                    accent_bg(theme)
                } else {
                    raised(theme)
                };
                let fg = if action.disabled {
                    faint(theme)
                } else {
                    theme.foreground
                };
                let caption = match &action.icon {
                    Some(icon) => format!("{} {}", icon_glyph(icon), action.label),
                    None => action.label.clone(),
                };
                children.push(
                    button(bold(caption, 12.5, fg))
                        .padding([0.0, 14.0])
                        .height(36.0)
                        .style(flat_style(theme, bg, fg, 18.0, Some(theme.border)))
                        .on_press_maybe(
                            (!action.disabled && !self.disabled)
                                .then(|| ComponentEvent::Selected(id.clone(), index)),
                        )
                        .into(),
                );
            }
        }
        let glyph = if self.open {
            "×".to_string()
        } else {
            icon_glyph(&self.icon)
        };
        let main_bg = if self.disabled {
            theme.foreground.with_alpha(31)
        } else {
            theme.accent
        };
        let main_fg = if self.disabled {
            theme.foreground.with_alpha(97)
        } else {
            on_accent(theme)
        };
        children.push(
            button(bold(glyph, 20.0, main_fg))
                .padding(0)
                .width(52.0)
                .height(52.0)
                .style(flat_style(theme, main_bg, main_fg, 16.0, None))
                .on_press_maybe(
                    (!self.disabled).then(|| ComponentEvent::Toggled(id.clone(), !self.open)),
                )
                .into(),
        );
        focus_ring(column(children).spacing(8), theme, self.focused)
    }
}

impl Accessible for FabMenu {
    fn semantics(&self) -> Semantics {
        Semantics::new(AccessibleRole::Menu, event_id(&self.label, "FabMenu"))
            .with_expanded(self.open)
            .with_disabled(self.disabled)
            .with_hint("Enter membuka aksi, panah memilih, Escape menutup")
    }
}

// ---------------------------------------------------------------------------
// SideSheet
// ---------------------------------------------------------------------------

/// Sisi tempat [`SideSheet`] menempel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SheetSide {
    Left,
    #[default]
    Right,
}

/// Panel samping yang meluncur dari tepi jendela (detail, filter,
/// pengaturan). Aplikasi menempatkannya di tepi layout/overlay;
/// komponen ini menggambar panelnya dan melaporkan penutupan.
#[derive(Debug, Clone, PartialEq)]
pub struct SideSheet {
    pub title: String,
    pub body: String,
    pub open: bool,
    pub side: SheetSide,
    pub width: f32,
    pub dismissible: bool,
    pub focused: bool,
}

impl SideSheet {
    pub fn new(title: impl Into<String>, body: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            body: body.into(),
            open: true,
            side: SheetSide::Right,
            width: 320.0,
            dismissible: true,
            focused: false,
        }
    }

    pub fn show(&mut self) {
        self.open = true;
    }

    /// Tutup panel; panel yang tidak `dismissible` menolak.
    pub fn dismiss(&mut self) -> bool {
        if self.dismissible {
            self.open = false;
            true
        } else {
            false
        }
    }

    /// Tangani keyboard: Escape menutup panel yang bisa ditutup.
    pub fn handle_key(&mut self, key: Key) -> bool {
        match key {
            Key::Escape if self.open => self.dismiss(),
            _ => false,
        }
    }

    /// Gambar panel selebar `width` dengan judul, tombol "×" (bila
    /// bisa ditutup), dan isi. Tertutup tidak menggambar apa pun.
    /// Klik "×" melaporkan `Dismissed(title)`.
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        if !self.open {
            return Space::new().into();
        }
        let mut header: Vec<Element<'_, ComponentEvent>> =
            vec![bold(self.title.clone(), 15.0, theme.foreground)];
        header.push(Space::new().width(Length::Fill).into());
        if self.dismissible {
            header.push(
                button(text("×").size(context_font_size(15.0)))
                    .padding([0.0, 6.0])
                    .style(flat_style(
                        theme,
                        theme.background.with_alpha(0),
                        muted(theme),
                        6.0,
                        None,
                    ))
                    .on_press(ComponentEvent::Dismissed(self.title.clone()))
                    .into(),
            );
        }
        let theme_panel = theme.clone();
        let panel = container(
            column(vec![
                row(header).spacing(8).align_y(Alignment::Center).into(),
                themed_text(self.body.clone(), 12.5, muted(theme)),
            ])
            .spacing(12),
        )
        .padding(16)
        .width(clamp_f32(self.width, 200.0, 640.0))
        .style(move |_| container::Style {
            text_color: Some(iced_color(theme_panel.foreground)),
            background: Some(Background::Color(iced_color(raised(&theme_panel)))),
            border: Border {
                color: iced_color(theme_panel.border),
                width: 1.0,
                radius: 12.0.into(),
            },
            shadow: Shadow {
                color: iced::Color::from_rgba8(0, 0, 0, 0.30),
                offset: iced::Vector::new(0.0, 6.0),
                blur_radius: 18.0,
            },
            snap: false,
        });
        let aligned = container(focus_ring(panel, theme, self.focused))
            .width(Length::Fill)
            .align_x(match self.side {
                SheetSide::Left => iced::alignment::Horizontal::Left,
                SheetSide::Right => iced::alignment::Horizontal::Right,
            });
        aligned.into()
    }
}

impl Accessible for SideSheet {
    fn semantics(&self) -> Semantics {
        let mut semantics =
            Semantics::new(AccessibleRole::Dialog, event_id(&self.title, "SideSheet"))
                .with_value(if self.open { "terbuka" } else { "tertutup" }.to_string())
                .with_expanded(self.open);
        if self.dismissible {
            semantics = semantics.with_hint("Escape menutup panel");
        }
        semantics
    }
}

// ---------------------------------------------------------------------------
// Aksesibilitas + cincin fokus komponen interaktif utama katalog lama
// ---------------------------------------------------------------------------

impl Accessible for Button {
    fn semantics(&self) -> Semantics {
        Semantics::new(AccessibleRole::Button, self.label.clone())
            .with_disabled(!self.is_enabled())
            .with_hint(if self.loading {
                "sedang memuat"
            } else {
                "Enter untuk menekan"
            })
    }
}

impl Accessible for IconButton {
    fn semantics(&self) -> Semantics {
        Semantics::new(
            AccessibleRole::Button,
            self.tooltip.clone().unwrap_or_else(|| self.icon.clone()),
        )
        .with_disabled(self.disabled)
    }
}

impl Accessible for Toggle {
    fn semantics(&self) -> Semantics {
        Semantics::new(AccessibleRole::Switch, "Toggle")
            .with_value(if self.on { "hidup" } else { "mati" }.to_string())
            .with_selected(self.on)
            .with_disabled(self.disabled)
    }
}

impl Accessible for Checkbox {
    fn semantics(&self) -> Semantics {
        let value = if self.indeterminate {
            "sebagian"
        } else if self.checked {
            "tercentang"
        } else {
            "tidak tercentang"
        };
        Semantics::new(
            AccessibleRole::Checkbox,
            self.label.clone().unwrap_or_else(|| "Checkbox".to_string()),
        )
        .with_value(value.to_string())
        .with_selected(self.checked)
        .with_disabled(self.disabled)
    }
}

impl Accessible for TextField {
    fn semantics(&self) -> Semantics {
        let label = if self.placeholder.is_empty() {
            "TextField".to_string()
        } else {
            self.placeholder.clone()
        };
        let value = if self.secret {
            format!("{} karakter tersembunyi", self.value.chars().count())
        } else {
            self.value.clone()
        };
        let mut semantics = Semantics::new(AccessibleRole::TextField, label)
            .with_value(value)
            .with_disabled(self.disabled);
        if let Some(error) = &self.error {
            semantics = semantics.with_hint(format!("galat: {error}"));
        }
        semantics
    }
}

impl Accessible for List {
    fn semantics(&self) -> Semantics {
        let value = self
            .highlighted
            .and_then(|index| self.items.get(index))
            .map(|item| item.label.clone())
            .unwrap_or_else(|| format!("{} baris", self.items.len()));
        Semantics::new(AccessibleRole::ListBox, "List")
            .with_value(value)
            .with_hint("panah atas/bawah berpindah, Enter memilih")
    }
}

impl Accessible for Menu {
    fn semantics(&self) -> Semantics {
        let value = self
            .highlighted_item()
            .map(|item| item.label.clone())
            .unwrap_or_default();
        Semantics::new(AccessibleRole::Menu, "Menu")
            .with_value(value)
            .with_expanded(self.open)
            .with_hint("panah memilih, Escape menutup")
    }
}

impl Accessible for TabBar {
    fn semantics(&self) -> Semantics {
        let value = self
            .active_tab()
            .map(|tab| tab.title.clone())
            .unwrap_or_else(|| "tidak ada tab".to_string());
        Semantics::new(AccessibleRole::TabList, "TabBar")
            .with_value(value)
            .with_hint("panah kiri/kanan berpindah tab")
    }
}

impl Accessible for DataTable {
    fn semantics(&self) -> Semantics {
        Semantics::new(AccessibleRole::Table, "DataTable").with_value(format!(
            "{} kolom, {} baris",
            self.headers.len(),
            self.rows.len()
        ))
    }
}

impl Accessible for Slider {
    fn semantics(&self) -> Semantics {
        Semantics::new(
            AccessibleRole::Slider,
            self.label.clone().unwrap_or_else(|| "Slider".to_string()),
        )
        .with_value(self.value_text())
        .with_disabled(self.disabled)
        .with_hint("panah menggeser nilai")
    }
}

impl Accessible for RadioGroup {
    fn semantics(&self) -> Semantics {
        let value = self
            .selected
            .and_then(|index| self.options.get(index))
            .map(|option| option.label.clone())
            .unwrap_or_else(|| "belum dipilih".to_string());
        Semantics::new(
            AccessibleRole::Group,
            self.label
                .clone()
                .unwrap_or_else(|| "RadioGroup".to_string()),
        )
        .with_value(value)
        .with_disabled(self.disabled)
        .with_hint("panah berpindah pilihan")
    }
}

impl Accessible for SegmentedControl {
    fn semantics(&self) -> Semantics {
        let value = self
            .selected
            .and_then(|index| self.segments.get(index))
            .map(|segment| segment.label.clone())
            .unwrap_or_else(|| "belum dipilih".to_string());
        Semantics::new(AccessibleRole::Group, "SegmentedControl")
            .with_value(value)
            .with_disabled(self.disabled)
            .with_hint("panah kiri/kanan berpindah segmen")
    }
}

/// Gambar komponen lama dengan cincin fokus yang terlihat bila
/// `focused`; pasangan [`FocusOrder`] untuk komponen yang belum
/// punya field `focused` sendiri.
pub fn view_focused<'a>(
    content: impl Into<Element<'a, ComponentEvent>>,
    theme: &Theme,
    focused: bool,
) -> Element<'a, ComponentEvent> {
    focus_ring(content, theme, focused)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jendela_virtualisasi_tengah_dan_ujung() {
        // 10.000 baris, baris 28px, viewport 280px (10 baris).
        let window = VirtualWindow::new(10_000, 28.0, 280.0, 28_000.0, 2);
        assert_eq!(window.start, 998);
        assert_eq!(window.end, 1_012);
        assert_eq!(window.len(), 14);
        assert!(window.contains(1_000));
        assert!(!window.contains(500));
        assert_eq!(window.top_spacer(), 998.0 * 28.0);
        assert_eq!(window.bottom_spacer(), (10_000 - 1_012) as f32 * 28.0);
        assert_eq!(
            window.top_spacer() + window.len() as f32 * 28.0 + window.bottom_spacer(),
            window.total_height()
        );

        // Offset melewati akhir dijepit ke jendela terakhir.
        let tail = VirtualWindow::new(100, 10.0, 100.0, 999_999.0, 0);
        assert_eq!(tail.range(), 90..100);
        // Data kosong dan nilai rusak tidak panik.
        assert!(VirtualWindow::new(0, 28.0, 280.0, 0.0, 2).is_empty());
        assert_eq!(VirtualWindow::new(5, f32::NAN, -1.0, f32::NAN, 0).len(), 1);
    }

    #[test]
    fn jendela_virtualisasi_reveal() {
        let window = VirtualWindow::new(1_000, 20.0, 200.0, 0.0, 0);
        assert_eq!(window.offset_to_reveal(5), 0.0);
        assert_eq!(window.offset_to_reveal(50), 50.0 * 20.0 - 180.0);
        let scrolled = VirtualWindow::new(1_000, 20.0, 200.0, 2_000.0, 0);
        assert_eq!(scrolled.offset_to_reveal(10), 200.0);
    }

    #[test]
    fn navigasi_keyboard_select() {
        let mut select = Select::new(
            "Tema",
            vec![
                SelectOption::new("Hutan Malam"),
                SelectOption::new("Nonaktif").disabled(),
                SelectOption::new("Hutan Siang"),
            ],
        );
        assert!(select.handle_key(Key::Down));
        assert!(select.open);
        assert_eq!(select.highlighted, Some(0));
        assert!(select.handle_key(Key::Down));
        assert_eq!(select.highlighted, Some(2));
        assert!(select.handle_key(Key::Down));
        assert_eq!(select.highlighted, Some(0));
        assert!(select.handle_key(Key::Escape));
        assert!(!select.open);
        assert_eq!(select.selected, None);

        assert!(select.handle_key(Key::Enter));
        assert!(select.handle_key(Key::End));
        assert!(select.handle_key(Key::Enter));
        assert_eq!(select.selected, Some(2));
        assert!(!select.open);
        assert_eq!(select.display_text(), "Hutan Siang");
        assert_eq!(select.accessible_label(), "Tema, Hutan Siang, tertutup, panah untuk memilih, Enter untuk menetapkan, Escape untuk menutup");
    }

    #[test]
    fn parsing_number_input() {
        assert_eq!(parse_number("42"), Some(42.0));
        assert_eq!(parse_number("-3,5"), Some(-3.5));
        assert_eq!(parse_number("1.250,75"), Some(1250.75));
        assert_eq!(parse_number("1,250.75"), Some(1250.75));
        assert_eq!(parse_number("1.250.000"), Some(1_250_000.0));
        assert_eq!(parse_number(" 12 "), Some(12.0));
        assert_eq!(parse_number("1e3"), Some(1000.0));
        assert_eq!(parse_number(""), None);
        assert_eq!(parse_number("abc"), None);
        assert_eq!(parse_number("inf"), None);
        assert_eq!(parse_number("-"), None);
        // Pemisah berulang/grup ribuan rusak tidak digabung diam-diam.
        assert_eq!(parse_number("1..2"), None);
        assert_eq!(parse_number("1,,2"), None);
        assert_eq!(parse_number("1 2"), None);
        assert_eq!(parse_number("12,34,56"), None);
        assert_eq!(parse_number("1.2.3"), None);
        assert_eq!(parse_number("1,250,000"), Some(1_250_000.0));
        assert_eq!(parse_number("1,5e3"), Some(1500.0));
        assert_eq!(parse_number("1..2e3"), None);

        let mut input = NumberInput::new("Jumlah", 10.0, 0.0, 100.0).with_step(5.0);
        input.set_text("1.250,75");
        assert!(input.commit_text());
        assert_eq!(input.value, 100.0);
        input.set_text("bukan angka");
        assert!(!input.commit_text());
        assert!(input.error.is_some());
        assert_eq!(input.value, 100.0);
        assert!(input.handle_key(Key::Escape));
        assert_eq!(input.text, "100");
        assert!(input.handle_key(Key::Down));
        assert_eq!(input.value, 95.0);
    }

    #[test]
    fn number_input_batas_rusak_tidak_panik() {
        // Batas NaN dulu panik di f64::clamp.
        let input = NumberInput::new("X", 1.0, f64::NAN, 10.0);
        assert!(input.value.is_finite());
        let input = NumberInput::new("X", 1.0, f64::NAN, f64::NAN);
        assert_eq!(input.value, 0.0);
        // Rentang tak hingga: nilai tetap hingga dan teksnya bisa
        // diurai balik.
        let mut input = NumberInput::new("X", 5.0, f64::NEG_INFINITY, f64::INFINITY);
        assert_eq!(input.value, 5.0);
        input.set_value(f64::INFINITY);
        assert!(input.value.is_finite());
        assert_eq!(parse_number(&input.text), Some(input.value));
        // Nilai sangat kecil tidak tampil sebagai "0".
        let mut input = NumberInput::new("X", 0.0, 0.0, 1.0).with_step(0.00001);
        input.set_value(0.00004);
        assert_eq!(input.text, "0.00004");
        assert!(input.commit_text());
        assert_eq!(input.value, 0.00004);
    }

    #[test]
    fn konversi_warna_color_picker() {
        let merah = Color::rgb(255, 0, 0);
        let hsv = rgb_to_hsv(merah);
        assert_eq!(hsv.hue, 0.0);
        assert_eq!(hsv.saturation, 1.0);
        assert_eq!(hsv.value, 1.0);
        assert_eq!(hsv_to_rgb(hsv, 255), merah);

        let hijau = Color::rgb(0x2E, 0x7D, 0x32);
        let pulang = hsv_to_rgb(rgb_to_hsv(hijau), 255);
        assert!((i32::from(pulang.r) - i32::from(hijau.r)).abs() <= 1);
        assert!((i32::from(pulang.g) - i32::from(hijau.g)).abs() <= 1);
        assert!((i32::from(pulang.b) - i32::from(hijau.b)).abs() <= 1);

        assert_eq!(parse_hex_color("#2E7D32"), Some(hijau));
        assert_eq!(parse_hex_color("2e7d32"), Some(hijau));
        assert_eq!(parse_hex_color("#F00"), Some(merah));
        assert_eq!(parse_hex_color("#XYZ"), None);
        // Multibyte sepanjang 6 byte dulu panik di Color::from_hex.
        assert_eq!(parse_hex_color("#aéabc"), None);
        // Rona rusak tidak menjadi merah murni diam-diam.
        let rusak = hsv_to_rgb(
            Hsv {
                hue: f32::NAN,
                saturation: 0.0,
                value: 0.5,
            },
            255,
        );
        assert_eq!(rusak.r, rusak.g);
        assert_eq!(rusak.g, rusak.b);

        let mut picker = ColorPicker::new("Aksen", hijau);
        picker.set_hex_text("#FF0000");
        assert!(picker.commit_hex());
        assert_eq!(picker.color, merah);
        picker.set_hex_text("bukan warna");
        assert!(!picker.commit_hex());
        assert_eq!(picker.color, merah);
        assert!(picker.handle_key(Key::Escape) == picker.open);
    }

    #[test]
    fn range_slider_dan_urutan_tab() {
        let mut range = RangeSlider::new("Harga", 20.0, 80.0, 0.0, 100.0).with_step(5.0);
        assert!(range.handle_key(Key::Right));
        assert_eq!(range.low, 25.0);
        assert!(range.handle_key(Key::Tab));
        assert_eq!(range.focused_thumb, RangeThumb::High);
        assert!(range.handle_key(Key::Left));
        assert_eq!(range.high, 75.0);
        range.set_low(999.0);
        assert_eq!(range.low, range.high);

        let mut order = FocusOrder::new(["Select", "NumberInput", "ColorPicker"]);
        assert_eq!(order.focus_next(), Some("Select"));
        assert!(order.handle_key(Key::Tab));
        assert_eq!(order.focused_id(), Some("NumberInput"));
        assert!(order.handle_key(Key::BackTab));
        assert_eq!(order.focused_id(), Some("Select"));
        assert!(order.is_focused("Select"));
    }

    #[test]
    fn range_slider_dan_virtual_window_batas_rusak() {
        // Batas NaN dulu panik; batas tak hingga meruntuhkan nilai.
        let range = RangeSlider::new("X", 1.0, 2.0, f32::NAN, 10.0);
        assert!(range.low.is_finite() && range.high.is_finite());
        assert!(range.low <= range.high);
        let range = RangeSlider::new("X", 0.0, 1.0, f32::NEG_INFINITY, f32::INFINITY);
        assert!(range.low.is_finite() && range.high.is_finite());
        assert!(range.low <= range.high);
        // Jendela "semua" dengan tinggi baris rusak tetap semua.
        assert_eq!(VirtualWindow::all(100, f32::INFINITY).range(), 0..100);
        assert_eq!(VirtualWindow::all(100, f32::NAN).range(), 0..100);
        assert_eq!(VirtualWindow::all(100, 0.0).range(), 0..100);
        // Fokus basi di luar daftar pulih ke ujung yang benar.
        let mut order = FocusOrder::new(["a", "b"]);
        order.current = Some(99);
        assert_eq!(order.focus_previous(), Some("b"));
        order.current = Some(99);
        assert_eq!(order.focus_next(), Some("a"));
    }

    #[test]
    fn menu_baru_keyboard_dan_escape() {
        let mut split = SplitButton::new(
            "Simpan",
            vec![
                MenuAction::new("Simpan sebagai…"),
                MenuAction::new("Ekspor"),
            ],
        );
        assert!(split.handle_key(Key::Down));
        assert!(split.open);
        assert!(split.handle_key(Key::Down));
        assert_eq!(split.highlighted, Some(1));
        assert!(split.handle_key(Key::Escape));
        assert!(!split.open);

        let mut group = ButtonGroup::new(
            "Rata",
            vec![
                MenuAction::new("Kiri"),
                MenuAction::new("Tengah"),
                MenuAction::new("Kanan"),
            ],
        );
        assert!(group.handle_key(Key::Right));
        assert_eq!(group.focused_index, Some(1));
        assert_eq!(group.selected, Some(0));
        assert!(group.handle_key(Key::Enter));
        assert_eq!(group.selected, Some(1));

        let mut fab = FabMenu::new("Buat baru", vec![MenuAction::new("Berkas")]);
        assert!(fab.handle_key(Key::Enter));
        assert!(fab.open);
        assert!(fab.handle_key(Key::Escape));
        assert!(!fab.open);

        let mut sheet = SideSheet::new("Detail", "Isi panel");
        assert!(sheet.handle_key(Key::Escape));
        assert!(!sheet.open);
    }

    #[test]
    fn color_picker_disabled_view_and_semantics() {
        let theme = Theme::hutan_malam();
        let mut picker = ColorPicker::new("Warna", Color::rgb(0x2E, 0x7D, 0x32));
        picker.open = true;
        picker.disabled = true;
        let _ = picker.view(&theme);
        assert!(picker.semantics().disabled);
        assert!(!picker.handle_key(Key::Right));
        let before = picker.color;
        picker.set_hsv(Hsv {
            hue: 10.0,
            saturation: 0.5,
            value: 0.5,
        });
        assert_eq!(picker.color, before);
    }

    #[test]
    fn side_sheet_nan_width_side_and_semantics() {
        let theme = Theme::hutan_malam();
        let mut sheet = SideSheet::new("Info", "Isi");
        sheet.width = f32::NAN;
        sheet.side = SheetSide::Left;
        sheet.dismissible = false;
        let _ = sheet.view(&theme);
        assert!(!sheet.semantics().disabled);
        assert!(!sheet.dismiss());
        sheet.side = SheetSide::Right;
        sheet.width = f32::INFINITY;
        let _ = sheet.view(&theme);
    }

    #[test]
    fn virtual_window_overflow_safe() {
        let window = VirtualWindow::new(usize::MAX, 20.0, 200.0, f32::INFINITY, 2);
        assert!(window.scroll_offset.is_finite());
        assert!(window.total_height().is_finite());
        assert!(window.top_spacer().is_finite());
        assert!(window.bottom_spacer().is_finite());
        let big = VirtualWindow::new(100_000_000, 32.0, 320.0, 1_000_000.0, 1);
        assert!(big.scroll_offset.is_finite());
        assert!(big.start < big.end);
    }
}
