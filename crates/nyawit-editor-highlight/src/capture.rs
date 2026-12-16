//! Nama capture highlight standar dan pemetaannya ke token tema.

use std::collections::BTreeMap;
use std::fmt;

use nyawit_editor_theme::{Color, Theme, TokenKind};

/// Nama capture highlight standar ala query tree-sitter, misalnya
/// `keyword`, `keyword.control`, `function.call`, atau `tag.attribute`.
///
/// Capture ditulis tanpa awalan `@` di dalam model; awalan `@` diterima
/// saat parsing. Capture tak dikenal tetap disimpan apa adanya supaya
/// bahasa custom bisa memakai kosakatanya sendiri dan pengguna bisa
/// menimpanya lewat [`SyntaxOverrides`].
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CaptureName(String);

impl CaptureName {
    /// Capture kata kunci.
    pub const KEYWORD: &'static str = "keyword";
    /// Capture string.
    pub const STRING: &'static str = "string";
    /// Capture fungsi.
    pub const FUNCTION: &'static str = "function";
    /// Capture tipe.
    pub const TYPE: &'static str = "type";
    /// Capture komentar.
    pub const COMMENT: &'static str = "comment";
    /// Capture angka.
    pub const NUMBER: &'static str = "number";
    /// Capture operator.
    pub const OPERATOR: &'static str = "operator";
    /// Capture properti.
    pub const PROPERTY: &'static str = "property";
    /// Capture tag markup.
    pub const TAG: &'static str = "tag";
    /// Capture atribut.
    pub const ATTRIBUTE: &'static str = "attribute";
    /// Capture tanda baca.
    pub const PUNCTUATION: &'static str = "punctuation";
    /// Capture variabel.
    pub const VARIABLE: &'static str = "variable";
    /// Capture konstanta.
    pub const CONSTANT: &'static str = "constant";
    /// Capture teks biasa.
    pub const TEXT: &'static str = "text";
    /// Capture kesalahan.
    pub const ERROR: &'static str = "error";

    /// Semua capture standar tingkat atas.
    pub const STANDARD: [&'static str; 15] = [
        Self::KEYWORD,
        Self::STRING,
        Self::FUNCTION,
        Self::TYPE,
        Self::COMMENT,
        Self::NUMBER,
        Self::OPERATOR,
        Self::PROPERTY,
        Self::TAG,
        Self::ATTRIBUTE,
        Self::PUNCTUATION,
        Self::VARIABLE,
        Self::CONSTANT,
        Self::TEXT,
        Self::ERROR,
    ];

    /// Membuat capture dari nama bebas; awalan `@` dibuang dan nama
    /// dinormalkan ke huruf kecil.
    pub fn new(name: impl Into<String>) -> Self {
        let name = name.into();
        let trimmed = name.trim().trim_start_matches('@');
        Self(trimmed.to_ascii_lowercase())
    }

    /// Nama capture tanpa awalan `@`.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Nama capture dengan awalan `@`, seperti di query tree-sitter.
    pub fn with_at(&self) -> String {
        format!("@{}", self.0)
    }

    /// Capture induk: `keyword.control` berinduk `keyword`.
    pub fn parent(&self) -> Option<Self> {
        self.0
            .rsplit_once('.')
            .map(|(parent, _)| Self(parent.to_owned()))
    }

    /// Apakah capture ini sama dengan atau turunan dari `ancestor`.
    pub fn is_within(&self, ancestor: &str) -> bool {
        let ancestor = ancestor.trim().trim_start_matches('@');
        self.0 == ancestor
            || self
                .0
                .strip_prefix(ancestor)
                .is_some_and(|rest| rest.starts_with('.'))
    }

    /// Jenis token tema untuk capture ini.
    ///
    /// Pemetaan memakai segmen pertama nama capture, dengan alias umum
    /// query tree-sitter seperti `constructor`, `field`, dan `namespace`.
    pub fn token_kind(&self) -> TokenKind {
        if self.0.starts_with("markup.heading") {
            return TokenKind::Tag;
        }
        if self.0.starts_with("markup.raw") || self.0.starts_with("markup.link.url") {
            return TokenKind::String;
        }
        if self.0.starts_with("markup.link") {
            return TokenKind::Property;
        }
        let head = self.0.split('.').next().unwrap_or("");
        match head {
            "keyword" => TokenKind::Keyword,
            "string" | "character" => TokenKind::String,
            "function" | "method" | "constructor" => TokenKind::Function,
            "type" | "namespace" | "module" | "class" | "interface" | "enum" => TokenKind::Type,
            "comment" => TokenKind::Comment,
            "number" | "float" => TokenKind::Number,
            "operator" => TokenKind::Operator,
            "property" | "field" => TokenKind::Property,
            "tag" => TokenKind::Tag,
            "attribute" | "annotation" | "label" => TokenKind::Attribute,
            "punctuation" => TokenKind::Punctuation,
            "constant" | "boolean" => TokenKind::Constant,
            "error" => TokenKind::Error,
            "variable" | "parameter" => TokenKind::Variable,
            _ => TokenKind::Text,
        }
    }

    /// Capture standar untuk satu jenis token tema.
    pub fn from_token_kind(kind: TokenKind) -> Self {
        Self(kind.name().to_owned())
    }
}

impl fmt::Display for CaptureName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "@{}", self.0)
    }
}

impl From<&str> for CaptureName {
    fn from(name: &str) -> Self {
        Self::new(name)
    }
}

impl From<String> for CaptureName {
    fn from(name: String) -> Self {
        Self::new(name)
    }
}

impl From<TokenKind> for CaptureName {
    fn from(kind: TokenKind) -> Self {
        Self::from_token_kind(kind)
    }
}

/// Gaya teks untuk satu capture: warna opsional plus penekanan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TokenStyle {
    /// Warna teks; `None` berarti memakai warna tema.
    pub color: Option<Color>,
    /// Teks tebal.
    pub bold: bool,
    /// Teks miring.
    pub italic: bool,
    /// Teks bergaris bawah.
    pub underline: bool,
}

impl TokenStyle {
    /// Gaya hanya warna.
    pub const fn colored(color: Color) -> Self {
        Self {
            color: Some(color),
            bold: false,
            italic: false,
            underline: false,
        }
    }

    /// Salinan gaya dengan teks tebal.
    pub const fn bold(mut self) -> Self {
        self.bold = true;
        self
    }

    /// Salinan gaya dengan teks miring.
    pub const fn italic(mut self) -> Self {
        self.italic = true;
        self
    }

    /// Salinan gaya dengan garis bawah.
    pub const fn underline(mut self) -> Self {
        self.underline = true;
        self
    }
}

/// Override sintaksis per capture oleh pengguna, tanpa mengubah tema.
///
/// Override dicari dari nama paling spesifik ke induknya, jadi override
/// `keyword` berlaku juga untuk `keyword.control` kecuali capture
/// spesifik itu punya override sendiri.
///
/// # Contoh
///
/// ```
/// use nyawit_editor_highlight::{CaptureName, SyntaxOverrides};
/// use nyawit_editor_theme::{Color, Theme};
///
/// let theme = Theme::hutan_malam();
/// let mut overrides = SyntaxOverrides::new();
/// overrides.set("keyword", Color::rgb(255, 0, 128));
/// let capture = CaptureName::new("@keyword.control");
/// assert_eq!(
///     overrides.resolve(&capture, &theme).color,
///     Some(Color::rgb(255, 0, 128))
/// );
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SyntaxOverrides {
    styles: BTreeMap<CaptureName, TokenStyle>,
}

impl SyntaxOverrides {
    /// Override kosong: semua warna berasal dari tema.
    pub fn new() -> Self {
        Self::default()
    }

    /// Menetapkan warna override untuk satu capture.
    pub fn set(&mut self, capture: impl Into<CaptureName>, color: Color) {
        self.set_style(capture, TokenStyle::colored(color));
    }

    /// Menetapkan gaya override lengkap untuk satu capture.
    pub fn set_style(&mut self, capture: impl Into<CaptureName>, style: TokenStyle) {
        self.styles.insert(capture.into(), style);
    }

    /// Builder: menetapkan warna override lalu mengembalikan diri.
    pub fn with(mut self, capture: impl Into<CaptureName>, color: Color) -> Self {
        self.set(capture, color);
        self
    }

    /// Builder: menetapkan gaya override lalu mengembalikan diri.
    pub fn with_style(mut self, capture: impl Into<CaptureName>, style: TokenStyle) -> Self {
        self.set_style(capture, style);
        self
    }

    /// Menghapus override satu capture; mengembalikan gaya lama bila ada.
    pub fn remove(&mut self, capture: impl Into<CaptureName>) -> Option<TokenStyle> {
        self.styles.remove(&capture.into())
    }

    /// Apakah tidak ada override sama sekali.
    pub fn is_empty(&self) -> bool {
        self.styles.is_empty()
    }

    /// Jumlah override terdaftar.
    pub fn len(&self) -> usize {
        self.styles.len()
    }

    /// Semua pasangan capture dan gaya override.
    pub fn iter(&self) -> impl Iterator<Item = (&CaptureName, &TokenStyle)> {
        self.styles.iter()
    }

    /// Gaya override yang berlaku untuk capture, mengikuti rantai induk.
    pub fn style_for(&self, capture: &CaptureName) -> Option<TokenStyle> {
        let mut current = Some(capture.clone());
        while let Some(name) = current {
            if let Some(style) = self.styles.get(&name) {
                return Some(*style);
            }
            current = name.parent();
        }
        None
    }

    /// Gaya akhir capture: override bila ada, selain itu warna tema Hutan
    /// untuk jenis token capture tersebut.
    pub fn resolve(&self, capture: &CaptureName, theme: &Theme) -> TokenStyle {
        match self.style_for(capture) {
            Some(style) => TokenStyle {
                color: style
                    .color
                    .or_else(|| Some(theme.color_for(capture.token_kind()))),
                ..style
            },
            None => TokenStyle::colored(theme.color_for(capture.token_kind())),
        }
    }

    /// Warna akhir capture sesudah override dan tema diterapkan.
    pub fn resolve_color(&self, capture: &CaptureName, theme: &Theme) -> Color {
        self.resolve(capture, theme)
            .color
            .unwrap_or_else(|| theme.color_for(capture.token_kind()))
    }
}
