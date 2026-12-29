//! Token tema untuk komponen editor Nyawit.
//!
//! Tema adalah data murni: warna permukaan editor dan warna sintaksis per
//! jenis token. Komponen iced native memetakannya ke warna iced;
//! crate tema ini sendiri tidak bergantung pada toolkit grafis.

#![warn(missing_docs)]

pub mod fonts;

pub use fonts::FontChoice;

use std::fmt;

/// Warna RGBA 8-bit per kanal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Color {
    /// Kanal merah.
    pub r: u8,
    /// Kanal hijau.
    pub g: u8,
    /// Kanal biru.
    pub b: u8,
    /// Kanal alfa; 255 berarti buram penuh.
    pub a: u8,
}

/// Kesalahan parsing warna heksadesimal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseColorError {
    /// Masukan yang gagal diurai.
    pub input: String,
}

impl fmt::Display for ParseColorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "warna heksadesimal tidak valid: {:?}", self.input)
    }
}

impl std::error::Error for ParseColorError {}

impl Color {
    /// Membuat warna buram dari kanal RGB.
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    /// Membuat warna dari kanal RGBA.
    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    /// Mengurai `#RRGGBB` atau `#RRGGBBAA`.
    pub fn from_hex(input: &str) -> Result<Self, ParseColorError> {
        let digits = input.strip_prefix('#').ok_or_else(|| ParseColorError {
            input: input.to_owned(),
        })?;
        // Periksa ASCII dulu: panjang byte 6/8 bisa saja berisi
        // karakter multibyte (mis. "#aéabc") yang memotong slice
        // kanal di tengah karakter dan panik.
        if (digits.len() != 6 && digits.len() != 8) || !digits.is_ascii() {
            return Err(ParseColorError {
                input: input.to_owned(),
            });
        }
        let channel = |start: usize| -> Result<u8, ParseColorError> {
            u8::from_str_radix(&digits[start..start + 2], 16).map_err(|_| ParseColorError {
                input: input.to_owned(),
            })
        };
        Ok(Self {
            r: channel(0)?,
            g: channel(2)?,
            b: channel(4)?,
            a: if digits.len() == 8 { channel(6)? } else { 255 },
        })
    }

    /// Salinan warna dengan alfa baru (0-255).
    pub const fn with_alpha(self, a: u8) -> Self {
        Self { a, ..self }
    }

    /// Campur warna ini ke arah `other` sebesar `amount` (0.0-1.0),
    /// memperhitungkan kanal alfa `other` dengan komposisi Porter-Duff
    /// *source-over*.
    pub fn blend(self, other: Self, amount: f32) -> Self {
        // NaN tidak dijepit clamp dan akan menjadi hitam; perlakukan
        // sebagai tidak dicampur sama sekali.
        let amount = if amount.is_finite() {
            amount.clamp(0.0, 1.0)
        } else {
            0.0
        };
        if amount == 0.0 || other.a == 0 {
            return self;
        }
        let sa = (f32::from(other.a) / 255.0) * amount;
        let ba = f32::from(self.a) / 255.0;
        let out_a = sa + ba * (1.0 - sa);
        if out_a <= 0.0 {
            return Self::rgba(0, 0, 0, 0);
        }
        let mix = |src: u8, dst: u8| -> u8 {
            ((f32::from(src) * sa + f32::from(dst) * ba * (1.0 - sa)) / out_a)
                .round()
                .clamp(0.0, 255.0) as u8
        };
        Self::rgba(
            mix(other.r, self.r),
            mix(other.g, self.g),
            mix(other.b, self.b),
            (out_a * 255.0).round().clamp(0.0, 255.0) as u8,
        )
    }

    /// Mengkomposit warna ini (sumber/atas) di atas `background`
    /// (tujuan/bawah) menggunakan rumus Porter-Duff *source-over*.
    pub fn over(self, background: Self) -> Self {
        background.blend(self, 1.0)
    }

    /// Bentuk heksadesimal `#RRGGBB`, atau `#RRGGBBAA` bila tembus pandang.
    pub fn to_hex(&self) -> String {
        if self.a == 255 {
            format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
        } else {
            format!("#{:02X}{:02X}{:02X}{:02X}", self.r, self.g, self.b, self.a)
        }
    }

    /// Luminansi relatif WCAG dalam rentang 0.0 sampai 1.0.
    pub fn relative_luminance(&self) -> f64 {
        fn linear(channel: u8) -> f64 {
            let value = f64::from(channel) / 255.0;
            if value <= 0.04045 {
                value / 12.92
            } else {
                ((value + 0.055) / 1.055).powf(2.4)
            }
        }
        0.2126 * linear(self.r) + 0.7152 * linear(self.g) + 0.0722 * linear(self.b)
    }

    /// Rasio kontras WCAG terhadap warna lain, dari 1.0 sampai 21.0.
    pub fn contrast_ratio(&self, other: &Self) -> f64 {
        let a = self.relative_luminance();
        let b = other.relative_luminance();
        let (lighter, darker) = if a >= b { (a, b) } else { (b, a) };
        (lighter + 0.05) / (darker + 0.05)
    }

    /// Rasio kontras WCAG antara `fg` dan lapisan warna ini (`self`,
    /// mis. `selection`) setelah `self` dikomposit alpha di atas `bg`
    /// dan `fg` dikomposit di atas hasil permukaan tersebut.
    pub fn contrast_ratio_over(&self, fg: Self, bg: Self) -> f32 {
        let surface = self.over(bg);
        let effective_fg = fg.over(surface);
        effective_fg.contrast_ratio(&surface) as f32
    }
}

/// Jenis token sintaksis yang dikenali highlighter dan tema.
///
/// Daftar ini adalah kosakata bersama antara crate highlight dan widget iced:
/// highlighter mengeluarkan jenis token, tema memutuskan warnanya.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum TokenKind {
    /// Teks biasa.
    Text,
    /// Kata kunci bahasa.
    Keyword,
    /// Literal string atau karakter.
    String,
    /// Literal angka.
    Number,
    /// Komentar.
    Comment,
    /// Nama fungsi atau pemanggilan fungsi.
    Function,
    /// Nama tipe.
    Type,
    /// Variabel atau identifier biasa.
    Variable,
    /// Properti atau kunci objek.
    Property,
    /// Tanda baca.
    Punctuation,
    /// Operator.
    Operator,
    /// Konstanta, boolean, dan nilai khusus.
    Constant,
    /// Atribut atau anotasi.
    Attribute,
    /// Tag markup.
    Tag,
    /// Kesalahan sintaksis.
    Error,
}

impl TokenKind {
    /// Semua jenis token.
    pub const ALL: [Self; 15] = [
        Self::Text,
        Self::Keyword,
        Self::String,
        Self::Number,
        Self::Comment,
        Self::Function,
        Self::Type,
        Self::Variable,
        Self::Property,
        Self::Punctuation,
        Self::Operator,
        Self::Constant,
        Self::Attribute,
        Self::Tag,
        Self::Error,
    ];

    /// Nama stabil jenis token, untuk serialisasi dan debugging.
    pub const fn name(&self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Keyword => "keyword",
            Self::String => "string",
            Self::Number => "number",
            Self::Comment => "comment",
            Self::Function => "function",
            Self::Type => "type",
            Self::Variable => "variable",
            Self::Property => "property",
            Self::Punctuation => "punctuation",
            Self::Operator => "operator",
            Self::Constant => "constant",
            Self::Attribute => "attribute",
            Self::Tag => "tag",
            Self::Error => "error",
        }
    }
}

/// Warna sintaksis untuk setiap jenis token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SyntaxTheme {
    /// Warna teks biasa.
    pub text: Color,
    /// Warna kata kunci.
    pub keyword: Color,
    /// Warna string.
    pub string: Color,
    /// Warna angka.
    pub number: Color,
    /// Warna komentar.
    pub comment: Color,
    /// Warna fungsi.
    pub function: Color,
    /// Warna tipe.
    pub r#type: Color,
    /// Warna variabel.
    pub variable: Color,
    /// Warna properti.
    pub property: Color,
    /// Warna tanda baca.
    pub punctuation: Color,
    /// Warna operator.
    pub operator: Color,
    /// Warna konstanta.
    pub constant: Color,
    /// Warna atribut.
    pub attribute: Color,
    /// Warna tag.
    pub tag: Color,
    /// Warna kesalahan.
    pub error: Color,
}

impl SyntaxTheme {
    /// Warna untuk satu jenis token.
    pub const fn color_for(&self, kind: TokenKind) -> Color {
        match kind {
            TokenKind::Text => self.text,
            TokenKind::Keyword => self.keyword,
            TokenKind::String => self.string,
            TokenKind::Number => self.number,
            TokenKind::Comment => self.comment,
            TokenKind::Function => self.function,
            TokenKind::Type => self.r#type,
            TokenKind::Variable => self.variable,
            TokenKind::Property => self.property,
            TokenKind::Punctuation => self.punctuation,
            TokenKind::Operator => self.operator,
            TokenKind::Constant => self.constant,
            TokenKind::Attribute => self.attribute,
            TokenKind::Tag => self.tag,
            TokenKind::Error => self.error,
        }
    }
}

/// Kepadatan layout seperti `Density` di Compose.
///
/// `density` mengubah satuan dp menjadi piksel logis untuk ukuran,
/// padding, dan radius (mengubah layout tetangga), sedangkan
/// `font_scale` hanya memperbesar teks di atas faktor density.
/// Ini berbeda dari scale visual (`Modifier.scale` di Compose) yang
/// hanya mengubah gambar akhir tanpa mengubah layout; scale visual
/// ada di `nyawit_components::style::Scale`.
///
/// # Peringatan
///
/// Field [`Self::density`] dan [`Self::font_scale`] tetap `pub` demi
/// kompatibilitas konstruksi literal struct. Hindari mengisinya langsung
/// dengan `NaN`, tak hingga, atau nilai di luar `0.25..=4.0`; gunakan
/// [`Self::new`], [`Self::with_density`], atau [`Self::with_font_scale`].
/// Method [`Self::effective_density`], [`Self::effective_font_scale`],
/// [`Self::dp`], dan [`Self::sp`] selalu menyaring nilai tidak valid.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Density {
    /// Faktor dp -> piksel logis; 1.0 adalah bawaan (rentang aman `0.25..=4.0`).
    /// Untuk membaca nilai tersanitasi, gunakan [`Self::effective_density`].
    pub density: f32,
    /// Faktor tambahan khusus ukuran font; 1.0 adalah bawaan (rentang aman `0.25..=4.0`).
    /// Untuk membaca nilai tersanitasi, gunakan [`Self::effective_font_scale`].
    pub font_scale: f32,
}

impl Density {
    /// Batas bawah faktor density dan font scale.
    pub const MIN_FACTOR: f32 = 0.25;
    /// Batas atas faktor density dan font scale.
    pub const MAX_FACTOR: f32 = 4.0;

    /// Density bawaan: 1 dp = 1 piksel logis, font tidak diskalakan.
    pub const DEFAULT: Self = Self {
        density: 1.0,
        font_scale: 1.0,
    };

    fn sanitize_factor(value: f32) -> f32 {
        // NaN tidak dijepit clamp; ganti 1.0 agar layout tidak runtuh.
        if value.is_finite() {
            value.clamp(Self::MIN_FACTOR, Self::MAX_FACTOR)
        } else {
            1.0
        }
    }

    /// Membuat density; nilai di luar `0.25..=4.0` dijepit agar layout
    /// tidak runtuh atau meledak karena masukan ekstrem. Nilai non-finit
    /// (`NaN`, `±inf`) jatuh ke `1.0`.
    pub fn new(density: f32, font_scale: f32) -> Self {
        Self {
            density: Self::sanitize_factor(density),
            font_scale: Self::sanitize_factor(font_scale),
        }
    }

    /// Faktor density yang telah disanitasi (`is_finite()` dan dijepit ke
    /// `0.25..=4.0`, fallback `1.0`).
    pub fn effective_density(self) -> f32 {
        Self::sanitize_factor(self.density)
    }

    /// Faktor font scale yang telah disanitasi (`is_finite()` dan dijepit ke
    /// `0.25..=4.0`, fallback `1.0`).
    pub fn effective_font_scale(self) -> f32 {
        Self::sanitize_factor(self.font_scale)
    }

    /// Salinan dengan faktor density baru, font scale tetap (disanitasi).
    pub fn with_density(self, density: f32) -> Self {
        Self::new(density, self.font_scale)
    }

    /// Salinan dengan font scale baru, density tetap (disanitasi).
    pub fn with_font_scale(self, font_scale: f32) -> Self {
        Self::new(self.density, font_scale)
    }

    /// Mengubah nilai dp (ukuran/padding/radius) ke piksel logis.
    /// Bila `value` non-finit (`NaN`, `±inf`), mengembalikan `0.0`.
    pub fn dp(self, value: f32) -> f32 {
        if !value.is_finite() {
            return 0.0;
        }
        value * self.effective_density()
    }

    /// Mengubah nilai sp (ukuran font) ke piksel logis:
    /// font ikut density dan font scale, seperti Compose.
    /// Bila `value` non-finit (`NaN`, `±inf`), mengembalikan `0.0`.
    pub fn sp(self, value: f32) -> f32 {
        if !value.is_finite() {
            return 0.0;
        }
        value * self.effective_density() * self.effective_font_scale()
    }

    /// Apakah density ini sama dengan bawaan.
    pub fn is_default(self) -> bool {
        self == Self::DEFAULT
    }
}

impl Default for Density {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// Tema editor lengkap: permukaan, kursor, selection, gutter, dan sintaksis.
#[derive(Debug, Clone, PartialEq)]
pub struct Theme {
    /// Nama tema yang ditampilkan ke pengguna.
    pub name: String,
    /// Apakah tema ini tema gelap.
    pub is_dark: bool,
    /// Warna latar editor.
    pub background: Color,
    /// Warna teks utama.
    pub foreground: Color,
    /// Warna latar baris aktif.
    pub current_line: Color,
    /// Warna latar selection.
    pub selection: Color,
    /// Warna kursor.
    pub cursor: Color,
    /// Warna latar gutter nomor baris.
    pub gutter_background: Color,
    /// Warna nomor baris.
    pub line_number: Color,
    /// Warna nomor baris aktif.
    pub line_number_active: Color,
    /// Warna garis pemisah dan bingkai.
    pub border: Color,
    /// Warna aksen utama.
    pub accent: Color,
    /// Warna primer aksi (tombol filled), referensi desain #0375D2.
    pub primary: Color,
    /// Warna teks/ikon di atas `primary`.
    pub on_primary: Color,
    /// Permukaan terang sekunder (tombol surface), referensi #E8E8E8 di tema terang.
    pub surface_variant: Color,
    /// Latar tonal primer, referensi #CBDCE5.
    pub primary_container: Color,
    /// Teks/ikon di atas `primary_container`, referensi #21323B.
    pub on_primary_container: Color,
    /// Warna sintaksis.
    pub syntax: SyntaxTheme,
    /// Kepadatan layout global aplikasi (density + font scale).
    pub density: Density,
    /// Sumber font: terbundel (Inter + JetBrains Mono, bawaan) atau
    /// font sistem. Lihat [`fonts`].
    pub font_choice: FontChoice,
    /// Gerakan dikurangi: animasi non-esensial (ripple, transisi,
    /// putaran indikator tak tentu) dimatikan dan diganti tampilan
    /// statis, untuk pengguna yang sensitif terhadap gerakan.
    pub reduced_motion: bool,
}

impl Theme {
    /// Salinan tema dengan density layout global baru.
    pub fn with_density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }

    /// Salinan tema dengan faktor density baru (font scale tetap).
    pub fn with_density_factor(self, density: f32) -> Self {
        let current = self.density;
        self.with_density(current.with_density(density))
    }

    /// Salinan tema dengan font scale baru (density tetap).
    pub fn with_font_scale(self, font_scale: f32) -> Self {
        let current = self.density;
        self.with_density(current.with_font_scale(font_scale))
    }

    /// Salinan tema dengan pilihan sumber font baru.
    pub fn with_font_choice(mut self, font_choice: FontChoice) -> Self {
        self.font_choice = font_choice;
        self
    }

    /// Salinan tema yang kembali memakai font sistem, bukan font
    /// terbundel Inter/JetBrains Mono.
    pub fn with_system_fonts(self) -> Self {
        self.with_font_choice(FontChoice::System)
    }

    /// Salinan tema dengan pengaturan gerakan dikurangi baru.
    pub fn with_reduced_motion(mut self, reduced_motion: bool) -> Self {
        self.reduced_motion = reduced_motion;
        self
    }

    /// Warna sintaksis untuk satu jenis token.
    pub const fn color_for(&self, kind: TokenKind) -> Color {
        self.syntax.color_for(kind)
    }

    /// Tema gelap bawaan Nyawit: hijau hutan di atas malam yang dalam.
    pub fn hutan_malam() -> Self {
        Self {
            name: "Hutan Malam".to_owned(),
            is_dark: true,
            background: Color::rgb(0x0B, 0x14, 0x10),
            foreground: Color::rgb(0xD8, 0xE6, 0xD9),
            current_line: Color::rgb(0x13, 0x21, 0x18),
            selection: Color::rgba(0x24, 0x4A, 0x32, 0xB3),
            cursor: Color::rgb(0x8F, 0xE3, 0x9B),
            gutter_background: Color::rgb(0x09, 0x10, 0x0C),
            line_number: Color::rgb(0x6E, 0x87, 0x74),
            line_number_active: Color::rgb(0xB9, 0xD6, 0xBC),
            border: Color::rgb(0x1E, 0x33, 0x26),
            accent: Color::rgb(0x57, 0xC7, 0x6E),
            primary: Color::rgb(0x03, 0x75, 0xD2),
            on_primary: Color::rgb(0xFF, 0xFF, 0xFF),
            surface_variant: Color::rgb(0x22, 0x31, 0x28),
            primary_container: Color::rgb(0x2A, 0x3D, 0x47),
            on_primary_container: Color::rgb(0xCB, 0xDC, 0xE5),
            syntax: SyntaxTheme {
                text: Color::rgb(0xD8, 0xE6, 0xD9),
                keyword: Color::rgb(0x7F, 0xDB, 0x8A),
                string: Color::rgb(0xE8, 0xC8, 0x7A),
                number: Color::rgb(0xF2, 0x9E, 0x6B),
                comment: Color::rgb(0x8D, 0xAA, 0x95),
                function: Color::rgb(0x8F, 0xD6, 0xE8),
                r#type: Color::rgb(0xC3, 0xE8, 0x8F),
                variable: Color::rgb(0xD8, 0xE6, 0xD9),
                property: Color::rgb(0xA8, 0xD8, 0xB9),
                punctuation: Color::rgb(0x9A, 0xB3, 0x9E),
                operator: Color::rgb(0xE8, 0x9E, 0xB8),
                constant: Color::rgb(0xF2, 0x9E, 0x6B),
                attribute: Color::rgb(0xD8, 0xB4, 0xE8),
                tag: Color::rgb(0x7F, 0xDB, 0x8A),
                error: Color::rgb(0xFF, 0x7D, 0x7D),
            },
            density: Density::DEFAULT,
            font_choice: FontChoice::Bundled,
            reduced_motion: false,
        }
    }

    /// Tema terang pendamping Hutan Malam.
    pub fn hutan_siang() -> Self {
        Self {
            name: "Hutan Siang".to_owned(),
            is_dark: false,
            background: Color::rgb(0xF7, 0xFA, 0xF5),
            foreground: Color::rgb(0x1C, 0x2B, 0x20),
            current_line: Color::rgb(0xEA, 0xF2, 0xE6),
            selection: Color::rgba(0xA8, 0xD8, 0xB0, 0x99),
            cursor: Color::rgb(0x1E, 0x7A, 0x34),
            gutter_background: Color::rgb(0xEE, 0xF4, 0xEA),
            line_number: Color::rgb(0x5C, 0x6E, 0x60),
            line_number_active: Color::rgb(0x2E, 0x4A, 0x34),
            border: Color::rgb(0xD5, 0xE2, 0xD2),
            accent: Color::rgb(0x1E, 0x7A, 0x34),
            primary: Color::rgb(0x03, 0x75, 0xD2),
            on_primary: Color::rgb(0xFF, 0xFF, 0xFF),
            surface_variant: Color::rgb(0xE8, 0xE8, 0xE8),
            primary_container: Color::rgb(0xCB, 0xDC, 0xE5),
            on_primary_container: Color::rgb(0x21, 0x32, 0x3B),
            syntax: SyntaxTheme {
                text: Color::rgb(0x1C, 0x2B, 0x20),
                keyword: Color::rgb(0x0F, 0x6B, 0x2E),
                string: Color::rgb(0x7A, 0x4E, 0x00),
                number: Color::rgb(0x99, 0x3D, 0x00),
                comment: Color::rgb(0x4E, 0x62, 0x53),
                function: Color::rgb(0x0B, 0x5E, 0x8A),
                r#type: Color::rgb(0x3E, 0x6B, 0x0F),
                variable: Color::rgb(0x1C, 0x2B, 0x20),
                property: Color::rgb(0x0F, 0x6B, 0x4A),
                punctuation: Color::rgb(0x4A, 0x5C, 0x4E),
                operator: Color::rgb(0x9C, 0x2B, 0x5E),
                constant: Color::rgb(0x99, 0x3D, 0x00),
                attribute: Color::rgb(0x6B, 0x2B, 0x9C),
                tag: Color::rgb(0x0F, 0x6B, 0x2E),
                error: Color::rgb(0xB3, 0x00, 0x1B),
            },
            density: Density::DEFAULT,
            font_choice: FontChoice::Bundled,
            reduced_motion: false,
        }
    }

    /// Tema bawaan.
    pub fn default_theme() -> Self {
        Self::hutan_malam()
    }
}

impl Default for Theme {
    fn default() -> Self {
        Self::default_theme()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_round_trip() {
        let color = Color::from_hex("#57C76E").unwrap();
        assert_eq!(color, Color::rgb(0x57, 0xC7, 0x6E));
        assert_eq!(color.to_hex(), "#57C76E");
        let translucent = Color::from_hex("#2E5C3EB3").unwrap();
        assert_eq!(translucent.a, 0xB3);
        assert_eq!(translucent.to_hex(), "#2E5C3EB3");
    }

    #[test]
    fn hex_rejects_garbage() {
        assert!(Color::from_hex("57C76E").is_err());
        assert!(Color::from_hex("#12345").is_err());
        assert!(Color::from_hex("#ZZZZZZ").is_err());
        // Panjang byte pas 6 tetapi multibyte: dulu panik memotong
        // slice di tengah karakter.
        assert!(Color::from_hex("#aéabc").is_err());
        assert!(Color::from_hex("#éééé").is_err());
        // Blend NaN/tak hingga tidak mengubah warna jadi hitam.
        let putih = Color::rgb(255, 255, 255);
        assert_eq!(putih.blend(Color::rgb(0, 0, 0), f32::NAN), putih);
        assert_eq!(putih.blend(Color::rgb(0, 0, 0), f32::INFINITY), putih);
    }

    #[test]
    fn hutan_malam_is_dark_and_readable() {
        let theme = Theme::hutan_malam();
        assert!(theme.is_dark);
        assert_eq!(theme.name, "Hutan Malam");
        assert!(theme.foreground.contrast_ratio(&theme.background) > 7.0);
        assert!(theme.background.relative_luminance() < 0.05);
    }

    #[test]
    fn hutan_siang_is_light_and_readable() {
        let theme = Theme::hutan_siang();
        assert!(!theme.is_dark);
        assert!(theme.foreground.contrast_ratio(&theme.background) > 7.0);
        assert!(theme.background.relative_luminance() > 0.8);
    }

    #[test]
    fn every_token_kind_has_a_color_in_both_themes() {
        for theme in [Theme::hutan_malam(), Theme::hutan_siang()] {
            for kind in TokenKind::ALL {
                assert_ne!(theme.color_for(kind).a, 0, "{} transparan", kind.name());
            }
        }
    }

    #[test]
    fn token_names_are_stable_and_unique() {
        let mut names: Vec<&str> = TokenKind::ALL.iter().map(TokenKind::name).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), TokenKind::ALL.len());
        assert_eq!(TokenKind::Keyword.name(), "keyword");
    }

    #[test]
    fn primary_tokens_match_button_reference() {
        for theme in [Theme::hutan_malam(), Theme::hutan_siang()] {
            assert_eq!(theme.primary.to_hex(), "#0375D2");
            assert_eq!(theme.on_primary.to_hex(), "#FFFFFF");
            assert!(theme.on_primary.contrast_ratio(&theme.primary) > 4.5);
        }
        assert_eq!(Theme::hutan_siang().surface_variant.to_hex(), "#E8E8E8");
    }

    #[test]
    fn density_dp_sp_dan_jepitan() {
        let density = Density::new(2.0, 1.5);
        assert_eq!(density.dp(40.0), 80.0);
        assert_eq!(density.sp(14.0), 42.0);
        assert_eq!(Density::new(100.0, 0.0), Density::new(4.0, 0.25));
        assert!(Density::default().is_default());
        let theme = Theme::hutan_malam()
            .with_density_factor(1.3)
            .with_font_scale(1.2);
        assert_eq!(theme.density, Density::new(1.3, 1.2));
        assert_eq!(Theme::hutan_siang().density, Density::DEFAULT);
    }

    #[test]
    fn font_terbundel_bawaan_dan_bisa_kembali_ke_sistem() {
        for theme in [Theme::hutan_malam(), Theme::hutan_siang()] {
            assert_eq!(theme.font_choice, FontChoice::Bundled);
            assert!(!theme.reduced_motion);
        }
        let sistem = Theme::hutan_malam().with_system_fonts();
        assert_eq!(sistem.font_choice, FontChoice::System);
        let tenang = Theme::hutan_siang().with_reduced_motion(true);
        assert!(tenang.reduced_motion);
        assert_eq!(tenang.font_choice, FontChoice::Bundled);
    }

    #[test]
    fn contrast_ratio_bounds() {
        let black = Color::rgb(0, 0, 0);
        let white = Color::rgb(255, 255, 255);
        assert!((black.contrast_ratio(&white) - 21.0).abs() < 0.01);
        assert!((black.contrast_ratio(&black) - 1.0).abs() < 0.001);
    }

    #[test]
    fn blend_menghormati_alpha_dan_komposisi_over() {
        let bg = Color::rgb(0x0B, 0x14, 0x10);
        let overlay = Color::rgba(0x2E, 0x5C, 0x3E, 0xB3);
        let composited = bg.blend(overlay, 1.0);
        assert_eq!(composited, Color::rgb(0x24, 0x47, 0x30));
        assert_eq!(overlay.over(bg), composited);

        // Alpha 0 tidak mengubah tujuan.
        assert_eq!(bg.blend(Color::rgba(0xFF, 0x00, 0x00, 0x00), 1.0), bg);

        // Sumber buram di atas tujuan transparan menghasilkan warna sumber
        // dengan alfa yang terakumulasi, bukan tetap 0.
        let transparent = Color::rgba(0, 0, 0, 0);
        let half = transparent.blend(Color::rgb(200, 100, 50), 0.5);
        assert_eq!(half, Color::rgba(200, 100, 50, 128));

        // Amount negatif / non-finit tidak merusak warna.
        let putih = Color::rgb(255, 255, 255);
        assert_eq!(putih.blend(Color::rgb(0, 0, 0), -1.0), putih);
        assert_eq!(putih.blend(Color::rgb(0, 0, 0), f32::NEG_INFINITY), putih);

        // contrast_ratio_over menyusun alpha sebelum menghitung kontras.
        let expected = Color::rgb(0xFF, 0xFF, 0xFF).contrast_ratio(&composited) as f32;
        let actual = overlay.contrast_ratio_over(Color::rgb(0xFF, 0xFF, 0xFF), bg);
        assert!((actual - expected).abs() < 1e-4);
    }

    #[test]
    fn seluruh_token_sintaksis_dan_ui_memenuhi_wcag_aa() {
        for theme in [Theme::hutan_malam(), Theme::hutan_siang()] {
            let sel_over_bg = theme.selection.over(theme.background);
            let sel_over_cl = theme.selection.over(theme.current_line);
            for kind in TokenKind::ALL {
                let fg = theme.color_for(kind);
                let ratio_bg = fg.contrast_ratio(&theme.background);
                let ratio_cl = fg.contrast_ratio(&theme.current_line);
                let ratio_sel_bg = theme.selection.contrast_ratio_over(fg, theme.background);
                let ratio_sel_cl = theme.selection.contrast_ratio_over(fg, theme.current_line);
                assert!(
                    ratio_bg >= 4.5,
                    "{} token {} ({}) di atas background ({}) kontras {:.2} < 4.5",
                    theme.name,
                    kind.name(),
                    fg.to_hex(),
                    theme.background.to_hex(),
                    ratio_bg
                );
                assert!(
                    ratio_cl >= 4.5,
                    "{} token {} ({}) di atas current_line ({}) kontras {:.2} < 4.5",
                    theme.name,
                    kind.name(),
                    fg.to_hex(),
                    theme.current_line.to_hex(),
                    ratio_cl
                );
                assert!(
                    ratio_sel_bg >= 4.5,
                    "{} token {} ({}) di atas selection/background ({}) kontras {:.2} < 4.5",
                    theme.name,
                    kind.name(),
                    fg.to_hex(),
                    sel_over_bg.to_hex(),
                    ratio_sel_bg
                );
                assert!(
                    ratio_sel_cl >= 4.5,
                    "{} token {} ({}) di atas selection/current_line ({}) kontras {:.2} < 4.5",
                    theme.name,
                    kind.name(),
                    fg.to_hex(),
                    sel_over_cl.to_hex(),
                    ratio_sel_cl
                );
            }

            let ln_ratio = theme.line_number.contrast_ratio(&theme.gutter_background);
            assert!(
                ln_ratio >= 4.5,
                "{} line_number/gutter_background kontras {:.2} < 4.5",
                theme.name,
                ln_ratio
            );
            let lna_ratio = theme
                .line_number_active
                .contrast_ratio(&theme.gutter_background);
            assert!(
                lna_ratio >= 4.5,
                "{} line_number_active/gutter_background kontras {:.2} < 4.5",
                theme.name,
                lna_ratio
            );
            let primary_ratio = theme.on_primary.contrast_ratio(&theme.primary);
            assert!(
                primary_ratio >= 4.5,
                "{} on_primary/primary kontras {:.2} < 4.5",
                theme.name,
                primary_ratio
            );
            let pc_ratio = theme
                .on_primary_container
                .contrast_ratio(&theme.primary_container);
            assert!(
                pc_ratio >= 4.5,
                "{} on_primary_container/primary_container kontras {:.2} < 4.5",
                theme.name,
                pc_ratio
            );
        }
    }

    #[test]
    fn density_sanitasi_nan_inf_dan_negatif() {
        assert_eq!(Density::new(f32::NAN, f32::INFINITY), Density::DEFAULT);
        assert_eq!(
            Density::new(f32::NEG_INFINITY, -3.0),
            Density::new(1.0, Density::MIN_FACTOR)
        );
        assert_eq!(
            Density::new(-10.0, 99.0),
            Density::new(Density::MIN_FACTOR, Density::MAX_FACTOR)
        );

        let d = Density::new(2.0, 1.5);
        assert_eq!(d.dp(f32::NAN), 0.0);
        assert_eq!(d.dp(f32::INFINITY), 0.0);
        assert_eq!(d.dp(f32::NEG_INFINITY), 0.0);
        assert_eq!(d.sp(f32::NAN), 0.0);
        assert_eq!(d.sp(f32::INFINITY), 0.0);
        assert_eq!(d.sp(f32::NEG_INFINITY), 0.0);

        // Nilai negatif valid tetap dikalikan faktor tersanitasi.
        assert_eq!(d.dp(-4.0), -8.0);
        assert_eq!(d.sp(-4.0), -12.0);

        // Konstruksi literal struct dengan field tidak valid tetap aman.
        let raw = Density {
            density: f32::NAN,
            font_scale: -5.0,
        };
        assert_eq!(raw.effective_density(), 1.0);
        assert_eq!(raw.effective_font_scale(), Density::MIN_FACTOR);
        assert_eq!(raw.dp(10.0), 10.0);
        assert_eq!(raw.sp(12.0), 3.0);
        assert_eq!(
            raw.with_density(2.0),
            Density::new(2.0, Density::MIN_FACTOR)
        );
        assert_eq!(raw.with_font_scale(f32::INFINITY), Density::new(1.0, 1.0));
    }
}
