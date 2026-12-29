//! Fondasi native iced untuk seluruh katalog komponen Nyawit.
//!
//! Komponen di crate ini adalah komponen iced sungguhan: setiap komponen
//! punya metode `view(&self, theme)` yang mengembalikan
//! [`iced::Element`] langsung, tanpa lapisan adapter atau renderer
//! terpisah. Interaksi dilaporkan sebagai [`ComponentEvent`]; aplikasi
//! memetakannya ke pesan aplikasinya sendiri dengan `Element::map`.

use iced::widget::{container, text};
use iced::{Background, Border, Color as IcedColor, Element, Length, Shadow};
use nyawit_editor_theme::{Color, Theme};

use crate::style::{current_render_context, ComponentState, RenderStyleContext};

/// Peristiwa interaksi dari komponen katalog.
///
/// String pertama adalah identitas komponen (label/nama yang terlihat),
/// sehingga aplikasi bisa membedakan beberapa instance sejenis.
#[derive(Debug, Clone, PartialEq)]
pub enum ComponentEvent {
    /// Komponen ditekan/diklik.
    Pressed(String),
    /// Keadaan on/off berubah.
    Toggled(String, bool),
    /// Pilihan indeks berubah (tab, menu, list, radio, halaman, ...).
    Selected(String, usize),
    /// Teks masukan berubah.
    TextChanged(String, String),
    /// Teks masukan dikirim (Enter).
    Submitted(String, String),
    /// Nilai numerik berubah (slider, splitter, scrollbar, ...).
    ValueChanged(String, f32),
    /// Komponen ditutup/dibuang (chip, notifikasi, dialog, ...).
    Dismissed(String),
}

/// Mengubah warna tema Nyawit menjadi warna iced.
pub fn iced_color(color: Color) -> IcedColor {
    IcedColor::from_rgba8(color.r, color.g, color.b, f32::from(color.a) / 255.0)
}

/// Konteks gaya aktif saat view dibangun, untuk ditangkap closure
/// gaya yang baru dievaluasi saat menggambar.
pub(crate) fn render_context() -> Option<RenderStyleContext> {
    current_render_context()
}

/// Ukuran font setelah override konteks aktif diterapkan.
pub(crate) fn context_font_size(size: f32) -> f32 {
    current_render_context().map_or(size, |context| context.apply_to_font_size(size))
}

/// Warna teks setelah override konteks aktif diterapkan.
pub(crate) fn context_text_color(color: Color) -> Color {
    current_render_context().map_or(color, |context| context.apply_to_color(color))
}

/// Warna teks satu keadaan setelah override konteks diterapkan;
/// `context` ditangkap saat view dibangun karena closure gaya
/// dievaluasi belakangan, di luar masa konteks terpasang.
pub(crate) fn context_text_color_for(
    context: Option<RenderStyleContext>,
    color: Color,
    state: ComponentState,
) -> Color {
    context.map_or(color, |context| context.apply_to_color_for(color, state))
}

/// Gaya container permukaan bertema Hutan.
pub fn surface_style(theme: &Theme, radius: f32) -> container::Style {
    container::Style {
        text_color: Some(iced_color(context_text_color(theme.foreground))),
        background: Some(Background::Color(iced_color(theme.current_line))),
        border: Border {
            color: iced_color(theme.border),
            width: 1.0,
            radius: radius.into(),
        },
        shadow: Shadow::default(),
        snap: false,
    }
}

/// Gaya container latar editor bertema Hutan.
pub fn background_style(theme: &Theme, radius: f32) -> container::Style {
    container::Style {
        text_color: Some(iced_color(context_text_color(theme.foreground))),
        background: Some(Background::Color(iced_color(theme.background))),
        border: Border {
            color: iced_color(theme.border),
            width: 1.0,
            radius: radius.into(),
        },
        shadow: Shadow::default(),
        snap: false,
    }
}

/// Teks bertema dengan ukuran dan warna tertentu. Tanpa tema font
/// eksplisit, jadi mengikuti `default_font` aplikasi (yang host
/// atur ke Inter terbundel lewat `crate::fonts`); pakai
/// [`themed_text_in`] bila temanya tersedia. Bila ada konteks gaya
/// aktif ([`crate::Styled::view`]), override warna teks, ukuran
/// font, dan alpha dari konteks menimpa nilai di sini.
pub fn themed_text<'a>(
    content: impl Into<String>,
    size: f32,
    color: Color,
) -> Element<'a, ComponentEvent> {
    let (size, color) = current_render_context()
        .map_or((size, color), |context| context.apply_to_text(size, color));
    text(content.into())
        .size(size)
        .color(iced_color(color))
        .into()
}

/// Teks UI dengan font tema (Inter terbundel atau font sistem,
/// sesuai [`Theme::font_choice`]). Konteks gaya aktif
/// ([`crate::Styled::view`]) tetap menimpa ukuran dan warna,
/// sama seperti [`themed_text`].
pub fn themed_text_in<'a>(
    content: impl Into<String>,
    size: f32,
    color: Color,
    theme: &Theme,
) -> Element<'a, ComponentEvent> {
    let (size, color) = current_render_context()
        .map_or((size, color), |context| context.apply_to_text(size, color));
    text(content.into())
        .size(size)
        .color(iced_color(color))
        .font(crate::fonts::ui_font(theme))
        .into()
}

/// Teks mono dengan font tema (JetBrains Mono terbundel atau
/// monospace sistem, sesuai [`Theme::font_choice`]). Konteks gaya
/// aktif ([`crate::Styled::view`]) tetap menimpa ukuran dan warna,
/// sama seperti [`themed_text`].
pub fn mono_text<'a>(
    content: impl Into<String>,
    size: f32,
    color: Color,
    theme: &Theme,
) -> Element<'a, ComponentEvent> {
    let (size, color) = current_render_context()
        .map_or((size, color), |context| context.apply_to_text(size, color));
    text(content.into())
        .size(size)
        .color(iced_color(color))
        .font(crate::fonts::mono_font(theme))
        .into()
}

/// Teks redup (muted) bertema: warna komentar sintaksis, sama seperti
/// `pal.muted` render GPUI lama (bukan `line_number` yang lebih pudar).
pub fn muted_text<'a>(
    content: impl Into<String>,
    size: f32,
    theme: &Theme,
) -> Element<'a, ComponentEvent> {
    themed_text_in(content, size, theme.syntax.comment, theme)
}

/// Permukaan terangkat lama (`pal.raised`): panel dicampur foreground 7%.
pub fn raised(theme: &Theme) -> Color {
    theme.current_line.blend(theme.foreground, 0.07)
}

/// Permukaan sorot lama (`pal.hover`): panel dicampur foreground 14%.
pub fn hover(theme: &Theme) -> Color {
    theme.current_line.blend(theme.foreground, 0.14)
}

/// Latar aksen lembut lama (`pal.accent_bg`): latar dicampur aksen 28%.
pub fn accent_bg(theme: &Theme) -> Color {
    theme.background.blend(theme.accent, 0.28)
}

/// Latar nada lembut: latar dicampur warna nada 28% (chip/banner/callout).
pub fn tone_bg(theme: &Theme, tone: Color) -> Color {
    theme.background.blend(tone, 0.28)
}

/// Warna teks di atas aksen lama (`pal.on_accent`).
pub fn on_accent(theme: &Theme) -> Color {
    if theme.is_dark {
        theme.background
    } else {
        Color::rgb(0xFF, 0xFF, 0xFF)
    }
}

/// Warna redup lama (`pal.muted`).
pub fn muted(theme: &Theme) -> Color {
    theme.syntax.comment
}

/// Warna paling pudar lama (`pal.faint`).
pub fn faint(theme: &Theme) -> Color {
    theme.line_number
}

/// Membungkus isi dalam kartu permukaan bertema.
pub fn card<'a>(
    content: impl Into<Element<'a, ComponentEvent>>,
    theme: &Theme,
    radius: f32,
    padding: f32,
) -> Element<'a, ComponentEvent> {
    let theme = theme.clone();
    let context = current_render_context();
    container(content)
        .padding(padding)
        .width(Length::Fill)
        .style(move |_| {
            let mut style = surface_style(&theme, radius);
            if let Some(context) = context {
                style.text_color = Some(iced_color(context.apply_to_color(theme.foreground)));
            }
            style
        })
        .into()
}

/// Simbol teks untuk nama ikon katalog (tanpa aset font ikon eksternal).
pub fn icon_glyph(name: &str) -> String {
    match name {
        "search" => "⌕",
        "warning" | "alert" => "⚠",
        "error" => "✕",
        "check" | "done" => "✓",
        "close" | "x" => "✕",
        "add" | "plus" => "+",
        "remove" | "minus" => "−",
        "upload" => "⇪",
        "download" => "⤓",
        "folder" => "▸",
        "file" => "▤",
        "git" | "branch" | "git-branch" => "⎇",
        "settings" | "gear" => "⚙",
        "home" => "⌂",
        "star" => "★",
        "heart" => "♥",
        "send" => "➤",
        "edit" | "pencil" => "✎",
        "delete" | "trash" => "🗑",
        "info" => "ℹ",
        "chevron-down" | "expand" => "▾",
        "chevron-right" => "▸",
        "chevron-left" => "◂",
        "chevron-up" => "▴",
        "more" | "ellipsis" => "…",
        "menu" => "☰",
        "refresh" => "↻",
        "play" => "▶",
        "pause" => "⏸",
        "calendar" => "▦",
        "clock" => "◷",
        "person" => "◉",
        "code" => "</>",
        "sparkles" => "✦",
        "wrench" | "tool" => "⚒",
        "loader" | "spinner" => "◌",
        "ban" => "⊘",
        "paperclip" | "attach" => "📎",
        "bot" => "🤖",
        "user" => "◉",
        // Glif yang sudah berupa simbol (mis. "＋", "✎", "⌂") diteruskan
        // apa adanya seperti render lama; nama tak dikenal juga tampil
        // sebagai teksnya, bukan kotak pengganti.
        other => other,
    }
    .to_string()
}
