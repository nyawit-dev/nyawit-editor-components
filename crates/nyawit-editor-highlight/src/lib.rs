//! Highlight sintaksis untuk komponen editor Nyawit.
//!
//! Bahasa adalah data terdaftar di [`LanguageRegistry`]: nama,
//! ekstensi berkas, konfigurasi komentar/bracket/indent, aturan
//! tokenizer, query highlights, dan grammar tree-sitter opsional yang
//! dimuat malas. Bahasa bawaan (Rust, JSON, Kotlin, TypeScript,
//! JavaScript, Python, Markdown, YAML, TOML, teks polos) melewati
//! jalur pendaftaran yang sama dengan bahasa custom pengguna; editor
//! tidak bercabang per bahasa.
//!
//! Span hasil membawa nama capture standar (`@keyword`, `@string`,
//! `@function.call`, dan seterusnya) yang dipetakan ke token tema
//! Hutan dan bisa ditimpa per capture lewat [`SyntaxOverrides`] tanpa
//! mengubah tema. Grammar tree-sitter tersedia per bahasa di balik
//! fitur Cargo (`tree-sitter-rust`, `tree-sitter-python`, dan
//! seterusnya; `tree-sitter` mengaktifkan Rust dan JSON seperti
//! sebelumnya, `tree-sitter-all` semuanya). Tanpa grammar, tokenizer
//! fallback generik dari konfigurasi bahasa tetap memberi highlight
//! lengkap, dan bahasa bersarang (pagar kode Markdown, blok
//! berpenanda seperti `<script>`) di-highlight rekursif.

#![warn(missing_docs)]

use std::ops::Range;
use std::path::Path;
use std::sync::{Arc, OnceLock};

pub mod builtin;
mod capture;
mod definition;
mod registry;
mod tokenizer;
#[cfg(feature = "tree-sitter")]
mod tree_sitter_backend;

pub use capture::{CaptureName, SyntaxOverrides, TokenStyle};
#[cfg(feature = "tree-sitter")]
pub use definition::GrammarFactory;
pub use definition::{
    BlockComment, BracketPair, IndentConfig, InjectionRule, LanguageConfig, LanguageDefinition,
    LanguageId, RuleEnd, TokenRule,
};
pub use nyawit_editor_theme::TokenKind;
pub use registry::{Injection, LanguageRegistry, RegistryError};

fn default_registry() -> &'static Arc<LanguageRegistry> {
    static DEFAULT_REGISTRY: OnceLock<Arc<LanguageRegistry>> = OnceLock::new();
    DEFAULT_REGISTRY.get_or_init(|| Arc::new(LanguageRegistry::with_builtins()))
}

/// Bahasa bawaan yang dikenali highlighter.
///
/// Enum ini hanya jalan pintas menuju definisi terdaftar di
/// [`LanguageRegistry`]; bahasa custom cukup memakai
/// [`LanguageId`] dan registry langsung.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Language {
    /// Rust.
    Rust,
    /// JSON.
    Json,
    /// Kotlin.
    Kotlin,
    /// TypeScript.
    TypeScript,
    /// JavaScript.
    JavaScript,
    /// Python.
    Python,
    /// Markdown.
    Markdown,
    /// YAML.
    Yaml,
    /// TOML.
    Toml,
    /// Teks polos tanpa highlight.
    #[default]
    PlainText,
}

impl Language {
    /// Semua bahasa bawaan.
    pub const ALL: [Self; 10] = [
        Self::Rust,
        Self::Json,
        Self::Kotlin,
        Self::TypeScript,
        Self::JavaScript,
        Self::Python,
        Self::Markdown,
        Self::Yaml,
        Self::Toml,
        Self::PlainText,
    ];

    /// Nama tampilan bahasa.
    pub const fn name(&self) -> &'static str {
        match self {
            Self::Rust => "Rust",
            Self::Json => "JSON",
            Self::Kotlin => "Kotlin",
            Self::TypeScript => "TypeScript",
            Self::JavaScript => "JavaScript",
            Self::Python => "Python",
            Self::Markdown => "Markdown",
            Self::Yaml => "YAML",
            Self::Toml => "TOML",
            Self::PlainText => "Plain Text",
        }
    }

    /// Identitas registry bahasa ini.
    pub fn id(&self) -> LanguageId {
        LanguageId::new(match self {
            Self::Rust => "rust",
            Self::Json => "json",
            Self::Kotlin => "kotlin",
            Self::TypeScript => "typescript",
            Self::JavaScript => "javascript",
            Self::Python => "python",
            Self::Markdown => "markdown",
            Self::Yaml => "yaml",
            Self::Toml => "toml",
            Self::PlainText => "plain-text",
        })
    }

    /// Bahasa bawaan dari identitas registry, bila dikenal.
    pub fn from_id(id: &LanguageId) -> Option<Self> {
        match id.as_str() {
            "rust" => Some(Self::Rust),
            "json" => Some(Self::Json),
            "kotlin" => Some(Self::Kotlin),
            "typescript" | "tsx" => Some(Self::TypeScript),
            "javascript" => Some(Self::JavaScript),
            "python" => Some(Self::Python),
            "markdown" => Some(Self::Markdown),
            "yaml" => Some(Self::Yaml),
            "toml" => Some(Self::Toml),
            "plain-text" => Some(Self::PlainText),
            _ => None,
        }
    }

    /// Definisi bahasa ini dari registry bawaan.
    pub fn definition(&self) -> LanguageDefinition {
        match self {
            Self::Rust => builtin::rust(),
            Self::Json => builtin::json(),
            Self::Kotlin => builtin::kotlin(),
            Self::TypeScript => builtin::typescript(),
            Self::JavaScript => builtin::javascript(),
            Self::Python => builtin::python(),
            Self::Markdown => builtin::markdown(),
            Self::Yaml => builtin::yaml(),
            Self::Toml => builtin::toml(),
            Self::PlainText => builtin::plain_text(),
        }
    }

    /// Bahasa dari ekstensi berkas tanpa titik.
    pub fn from_extension(extension: &str) -> Self {
        default_registry()
            .find_by_extension(extension)
            .and_then(|definition| Self::from_id(definition.id()))
            .unwrap_or(Self::PlainText)
    }

    /// Bahasa dari nama atau path berkas.
    pub fn from_path(path: &Path) -> Self {
        default_registry()
            .detect_for_path(path)
            .and_then(|definition| Self::from_id(definition.id()))
            .unwrap_or(Self::PlainText)
    }

    /// Bahasa dari nama bebas seperti `"rust"`, `"kt"`, atau `"md"`.
    pub fn from_name(name: &str) -> Self {
        default_registry()
            .find_by_name(name)
            .and_then(|definition| Self::from_id(definition.id()))
            .unwrap_or(Self::PlainText)
    }
}

/// Satu rentang byte yang diberi capture highlight dan jenis token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HighlightSpan {
    /// Range byte di dalam teks sumber.
    pub range: Range<usize>,
    /// Jenis token tema pada range tersebut.
    pub kind: TokenKind,
    /// Nama capture standar span ini, misalnya `keyword.control`.
    pub capture: CaptureName,
}

impl HighlightSpan {
    /// Membuat span highlight dari jenis token; capture-nya mengikuti
    /// nama standar jenis token tersebut.
    pub fn new(range: Range<usize>, kind: TokenKind) -> Self {
        Self {
            range,
            kind,
            capture: CaptureName::from_token_kind(kind),
        }
    }

    /// Membuat span highlight dari nama capture; jenis tokennya
    /// diturunkan dari capture.
    pub fn with_capture(range: Range<usize>, capture: CaptureName) -> Self {
        Self {
            kind: capture.token_kind(),
            range,
            capture,
        }
    }
}

/// Mesin highlight untuk satu bahasa terdaftar.
///
/// Membungkus registry bersama dan identitas bahasa aktif; bahasa
/// custom cukup didaftarkan ke registry lalu dipilih lewat
/// [`Highlighter::with_registry`].
#[derive(Debug, Clone)]
pub struct Highlighter {
    registry: Arc<LanguageRegistry>,
    language_id: LanguageId,
}

impl Default for Highlighter {
    fn default() -> Self {
        Self::new(Language::PlainText)
    }
}

impl Highlighter {
    /// Membuat highlighter bahasa bawaan dengan registry bawaan yang di-cache.
    pub fn new(language: Language) -> Self {
        Self::with_registry(Arc::clone(default_registry()), language.id())
    }

    /// Membuat highlighter dari registry dan identitas bahasa apa pun,
    /// termasuk bahasa custom terdaftar.
    pub fn with_registry(registry: Arc<LanguageRegistry>, language_id: LanguageId) -> Self {
        Self {
            registry,
            language_id,
        }
    }

    /// Registry di balik highlighter ini.
    pub fn registry(&self) -> &Arc<LanguageRegistry> {
        &self.registry
    }

    /// Identitas bahasa aktif.
    pub fn language_id(&self) -> &LanguageId {
        &self.language_id
    }

    /// Definisi bahasa aktif, bila terdaftar.
    pub fn definition(&self) -> Option<&Arc<LanguageDefinition>> {
        self.registry.get(&self.language_id)
    }

    /// Bahasa bawaan aktif; teks polos bila bahasa aktif custom.
    pub fn language(&self) -> Language {
        Language::from_id(&self.language_id).unwrap_or(Language::PlainText)
    }

    /// Mengganti bahasa aktif ke bahasa bawaan.
    pub fn set_language(&mut self, language: Language) {
        self.language_id = language.id();
    }

    /// Mengganti bahasa aktif menurut identitas registry.
    pub fn set_language_id(&mut self, language_id: LanguageId) {
        self.language_id = language_id;
    }

    /// Mengganti registry, misalnya sesudah mendaftarkan bahasa
    /// custom atau override capture.
    pub fn set_registry(&mut self, registry: Arc<LanguageRegistry>) {
        self.registry = registry;
    }

    /// Meng-highlight teks.
    ///
    /// Span hasil terurut menaik, tidak tumpang tindih, dan berada di
    /// batas karakter. Grammar tree-sitter dipakai bila definisi
    /// bahasa membawanya; selain itu tokenizer fallback.
    pub fn highlight(&self, text: &str) -> Vec<HighlightSpan> {
        self.registry.highlight(text, &self.language_id)
    }

    /// Meng-highlight teks hanya dengan tokenizer fallback.
    pub fn highlight_fallback(&self, text: &str) -> Vec<HighlightSpan> {
        self.registry.highlight_fallback(text, &self.language_id)
    }
}

/// Meng-highlight teks untuk bahasa tertentu dalam satu panggilan.
pub fn highlight(text: &str, language: Language) -> Vec<HighlightSpan> {
    Highlighter::new(language).highlight(text)
}

/// Meng-highlight teks dengan backend tree-sitter.
///
/// Mengembalikan `None` untuk teks polos, bahasa tanpa grammar, atau
/// bila parsing gagal, supaya pemakai bisa jatuh ke tokenizer
/// fallback.
#[cfg(feature = "tree-sitter")]
pub fn highlight_tree_sitter(text: &str, language: Language) -> Option<Vec<HighlightSpan>> {
    let definition = language.definition();
    if !definition.has_grammar() {
        return None;
    }
    tree_sitter_backend::highlight(text, &definition)
}

fn span_priority(span: &HighlightSpan) -> u8 {
    let name = span.capture.as_str();
    let head = name.split('.').next().unwrap_or(name);
    let base: u8 = match head {
        "text" => 0,
        "variable" => 1,
        "punctuation" | "operator" => 2,
        "string" | "character" => 3,
        "comment" | "attribute" | "tag" => 5,
        _ => 4,
    };
    if name.contains('.') {
        base.saturating_add(1)
    } else {
        base
    }
}

fn span_cmp(a: &HighlightSpan, b: &HighlightSpan) -> std::cmp::Ordering {
    a.range
        .start
        .cmp(&b.range.start)
        .then_with(|| span_priority(b).cmp(&span_priority(a)))
        .then_with(|| b.range.end.cmp(&a.range.end))
}

fn push_deferred(deferred: &mut Vec<HighlightSpan>, span: HighlightSpan) {
    if span.range.start >= span.range.end {
        return;
    }
    let pos = deferred
        .iter()
        .position(|existing| span_cmp(&span, existing).is_gt())
        .unwrap_or(deferred.len());
    deferred.insert(pos, span);
}

pub(crate) fn normalize_spans(spans: &mut Vec<HighlightSpan>, text_len: usize) {
    spans.retain(|span| span.range.start < span.range.end && span.range.end <= text_len);
    spans.sort_by(span_cmp);
    let mut source = std::mem::take(spans);
    source.reverse();
    let mut kept: Vec<HighlightSpan> = Vec::with_capacity(source.len());
    let mut deferred: Vec<HighlightSpan> = Vec::new();
    while !source.is_empty() || !deferred.is_empty() {
        let take_deferred = match (source.last(), deferred.last()) {
            (Some(s), Some(d)) => span_cmp(d, s).is_lt(),
            (None, Some(_)) => true,
            _ => false,
        };
        let mut span = if take_deferred {
            deferred.pop().unwrap()
        } else {
            source.pop().unwrap()
        };
        if let Some(mut outer) = kept.pop_if(|last| {
            span.range.start < last.range.end && span_priority(&span) > span_priority(last)
        }) {
            if outer.range.end > span.range.end {
                let mut suffix = outer.clone();
                suffix.range.start = span.range.end;
                push_deferred(&mut deferred, suffix);
            }
            if span.range.start > outer.range.start {
                outer.range.end = span.range.start;
                kept.push(outer);
            }
        } else if let Some(last) = kept.last() {
            if span.range.start < last.range.end {
                if span.range.end > last.range.end {
                    let mut tail = span;
                    tail.range.start = last.range.end;
                    push_deferred(&mut deferred, tail);
                }
                span = HighlightSpan::with_capture(0..0, CaptureName::from_static("text"));
            }
        }
        if span.range.start < span.range.end {
            kept.push(span);
        }
    }
    *spans = kept;
}

#[cfg(test)]
mod tests {
    use super::*;
    use nyawit_editor_theme::{Color, Theme};

    fn kinds_for<'a>(text: &'a str, spans: &[HighlightSpan], kind: TokenKind) -> Vec<&'a str> {
        spans
            .iter()
            .filter(|span| span.kind == kind)
            .map(|span| &text[span.range.clone()])
            .collect()
    }

    fn captures_for<'a>(text: &'a str, spans: &[HighlightSpan], capture: &str) -> Vec<&'a str> {
        spans
            .iter()
            .filter(|span| span.capture.as_str() == capture)
            .map(|span| &text[span.range.clone()])
            .collect()
    }

    #[test]
    fn language_detection() {
        assert_eq!(Language::from_extension("rs"), Language::Rust);
        assert_eq!(Language::from_extension("JSON"), Language::Json);
        assert_eq!(Language::from_extension("kt"), Language::Kotlin);
        assert_eq!(Language::from_extension("tsx"), Language::TypeScript);
        assert_eq!(Language::from_extension("mjs"), Language::JavaScript);
        assert_eq!(Language::from_extension("py"), Language::Python);
        assert_eq!(Language::from_extension("md"), Language::Markdown);
        assert_eq!(Language::from_extension("yml"), Language::Yaml);
        assert_eq!(Language::from_extension("toml"), Language::Toml);
        assert_eq!(
            Language::from_path(Path::new("src/main.rs")),
            Language::Rust
        );
        assert_eq!(Language::from_path(Path::new("Cargo.toml")), Language::Toml);
        assert_eq!(
            Language::from_path(Path::new("README")),
            Language::PlainText
        );
        assert_eq!(Language::from_name("rust"), Language::Rust);
        assert_eq!(Language::from_name("kt"), Language::Kotlin);
    }

    #[test]
    fn rust_fallback_finds_core_tokens() {
        let text = "fn main() { let x = 42; println!(\"halo\"); } // komentar\n";
        let spans = Highlighter::new(Language::Rust).highlight_fallback(text);
        assert!(kinds_for(text, &spans, TokenKind::Keyword).contains(&"fn"));
        assert!(kinds_for(text, &spans, TokenKind::Keyword).contains(&"let"));
        assert!(kinds_for(text, &spans, TokenKind::Function).contains(&"main"));
        assert!(kinds_for(text, &spans, TokenKind::Function).contains(&"println"));
        assert_eq!(kinds_for(text, &spans, TokenKind::Number), vec!["42"]);
        assert_eq!(kinds_for(text, &spans, TokenKind::String), vec!["\"halo\""]);
        assert_eq!(
            kinds_for(text, &spans, TokenKind::Comment),
            vec!["// komentar"]
        );
    }

    #[test]
    fn rust_fallback_types_attributes_and_lifetimes() {
        let text = "#[derive(Debug)]\nstruct Pohon<'a> { nama: &'a str }\n";
        let spans = Highlighter::new(Language::Rust).highlight_fallback(text);
        assert!(kinds_for(text, &spans, TokenKind::Attribute)
            .iter()
            .any(|token| token.starts_with("#[")));
        assert!(kinds_for(text, &spans, TokenKind::Type).contains(&"Pohon"));
        assert!(kinds_for(text, &spans, TokenKind::Attribute).contains(&"'a"));
    }

    #[test]
    fn json_fallback_distinguishes_keys() {
        let text = "{\"nama\": \"sawit\", \"jumlah\": 3, \"aktif\": true, \"x\": null}";
        let spans = Highlighter::new(Language::Json).highlight_fallback(text);
        assert_eq!(
            kinds_for(text, &spans, TokenKind::Property),
            vec!["\"nama\"", "\"jumlah\"", "\"aktif\"", "\"x\""]
        );
        assert_eq!(
            kinds_for(text, &spans, TokenKind::String),
            vec!["\"sawit\""]
        );
        assert_eq!(kinds_for(text, &spans, TokenKind::Number), vec!["3"]);
        assert_eq!(
            kinds_for(text, &spans, TokenKind::Constant),
            vec!["true", "null"]
        );
    }

    #[test]
    fn kotlin_fallback_tokens() {
        let text = "data class Pohon(val nama: String, val umur: Int = 3)\nfun tanam() { println(\"halo ${Pohon::class}\") } // ok\n";
        let spans = Highlighter::new(Language::Kotlin).highlight_fallback(text);
        assert!(captures_for(text, &spans, "keyword").contains(&"fun"));
        assert!(kinds_for(text, &spans, TokenKind::Type).contains(&"String"));
        assert!(kinds_for(text, &spans, TokenKind::Number).contains(&"3"));
        assert!(kinds_for(text, &spans, TokenKind::Comment).contains(&"// ok"));
    }

    #[test]
    fn typescript_and_javascript_fallback_tokens() {
        let ts = "interface Pohon { nama: string }\nconst tanam = (n: number): string => `pohon ${n}`;\n";
        let spans = Highlighter::new(Language::TypeScript).highlight_fallback(ts);
        assert!(captures_for(ts, &spans, "keyword").contains(&"interface"));
        assert!(kinds_for(ts, &spans, TokenKind::Type).contains(&"string"));
        assert!(kinds_for(ts, &spans, TokenKind::String)
            .iter()
            .any(|token| token.contains("pohon")));
        let js = "const x = 1; // satu\nfunction f() { return `x=${x}`; }\n";
        let spans = Highlighter::new(Language::JavaScript).highlight_fallback(js);
        assert!(captures_for(js, &spans, "keyword.control").contains(&"return"));
        assert!(kinds_for(js, &spans, TokenKind::Function).contains(&"f"));
    }

    #[test]
    fn python_fallback_tokens() {
        let text = "@dataclass\nclass Pohon:\n    def tanam(self, n: int = 3) -> str:  # tanam\n        return f\"{n} pohon\"\n";
        let spans = Highlighter::new(Language::Python).highlight_fallback(text);
        assert!(captures_for(text, &spans, "keyword").contains(&"class"));
        assert!(captures_for(text, &spans, "keyword.control").contains(&"return"));
        assert!(kinds_for(text, &spans, TokenKind::Attribute).contains(&"@dataclass"));
        assert!(kinds_for(text, &spans, TokenKind::Comment).contains(&"# tanam"));
        assert!(kinds_for(text, &spans, TokenKind::Type).contains(&"int"));
    }

    #[test]
    fn yaml_and_toml_fallback_tokens() {
        let yaml = "nama: sawit\njumlah: 3\naktif: true # ya\n";
        let spans = Highlighter::new(Language::Yaml).highlight_fallback(yaml);
        assert!(kinds_for(yaml, &spans, TokenKind::Property).contains(&"nama"));
        assert!(kinds_for(yaml, &spans, TokenKind::Number).contains(&"3"));
        assert!(kinds_for(yaml, &spans, TokenKind::Constant).contains(&"true"));
        let toml = "[paket]\nnama = \"nyawit\" # nama\nversi = 2\n";
        let spans = Highlighter::new(Language::Toml).highlight_fallback(toml);
        assert!(kinds_for(toml, &spans, TokenKind::Tag).contains(&"[paket]"));
        assert!(kinds_for(toml, &spans, TokenKind::Property).contains(&"nama"));
        assert!(kinds_for(toml, &spans, TokenKind::String).contains(&"\"nyawit\""));
    }

    #[test]
    fn markdown_fence_injection_highlights_inner_language() {
        let text =
            "# Judul\n\n```rust\nfn main() { let x = 42; }\n```\n\nteks **tebal** dan `kode`\n";
        let registry = LanguageRegistry::with_builtins();
        let spans = registry.highlight(text, &Language::Markdown.id());
        assert!(captures_for(text, &spans, "markup.heading")
            .iter()
            .any(|token| token.contains("Judul")));
        assert!(captures_for(text, &spans, "keyword").contains(&"fn"));
        assert!(kinds_for(text, &spans, TokenKind::Number).contains(&"42"));
        assert!(captures_for(text, &spans, "markup.bold").contains(&"**tebal**"));
        let injections = registry.injections(text, &Language::Markdown.id());
        assert_eq!(injections.len(), 1);
        assert_eq!(injections[0].language.as_str(), "rust");
        assert!(text[injections[0].content_range.clone()].contains("fn main"));
    }

    #[test]
    fn delimited_injection_for_script_blocks() {
        let mut registry = LanguageRegistry::with_builtins();
        let config = LanguageConfig {
            markup_tags: true,
            string_quotes: vec!['"'],
            ..LanguageConfig::default()
        };
        registry
            .register(
                LanguageDefinition::new("html", "HTML")
                    .with_extensions(["html"])
                    .with_config(config)
                    .with_injection(InjectionRule::delimited(
                        "<script>",
                        "</script>",
                        "javascript",
                    )),
            )
            .unwrap();
        let text = "<p>halo</p><script>const x = 1;</script>\n";
        let spans = registry.highlight(text, &LanguageId::new("html"));
        assert!(kinds_for(text, &spans, TokenKind::Tag).contains(&"p"));
        assert!(captures_for(text, &spans, "keyword").contains(&"const"));
        assert!(kinds_for(text, &spans, TokenKind::Number).contains(&"1"));
    }

    #[test]
    fn custom_language_registration_highlights() {
        let mut registry = LanguageRegistry::with_builtins();
        let config = LanguageConfig {
            keywords: vec!["tanam".to_owned(), "jaga".to_owned()],
            line_comments: vec!["--".to_owned()],
            ..LanguageConfig::default()
        };
        let id = registry
            .register(
                LanguageDefinition::new("sawit", "Sawit")
                    .with_extensions(["swt"])
                    .with_config(config)
                    .with_rule(TokenRule::words(["hutan"], "tag")),
            )
            .unwrap();
        assert_eq!(
            registry
                .detect_for_path(Path::new("kebun.swt"))
                .map(|definition| definition.id().clone()),
            Some(id.clone())
        );
        let text = "tanam hutan -- komentar\n";
        let spans = registry.highlight(text, &id);
        assert!(captures_for(text, &spans, "keyword").contains(&"tanam"));
        assert!(captures_for(text, &spans, "tag").contains(&"hutan"));
        assert!(captures_for(text, &spans, "comment").contains(&"-- komentar"));
        assert!(matches!(
            registry.register(LanguageDefinition::new("sawit", "Sawit Lagi")),
            Err(RegistryError::DuplicateLanguage { .. })
        ));
    }

    #[test]
    fn capture_override_changes_color_without_theme_change() {
        let theme = Theme::hutan_malam();
        let mut registry = LanguageRegistry::with_builtins();
        let text = "fn main() { if true { return; } }\n";
        let spans = registry.highlight(text, &Language::Rust.id());
        let keyword = spans
            .iter()
            .find(|span| &text[span.range.clone()] == "fn")
            .unwrap()
            .clone();
        let control = spans
            .iter()
            .find(|span| &text[span.range.clone()] == "if")
            .unwrap()
            .clone();
        assert_eq!(
            registry.resolve_color(&keyword, &theme),
            theme.syntax.keyword
        );
        registry.set_capture_override("keyword", Color::rgb(255, 0, 128));
        assert_eq!(
            registry.resolve_color(&keyword, &theme),
            Color::rgb(255, 0, 128)
        );
        assert_eq!(
            registry.resolve_color(&control, &theme),
            Color::rgb(255, 0, 128),
            "override keyword berlaku untuk keyword.control"
        );
        registry.set_capture_override("@keyword.control", Color::rgb(0, 128, 255));
        assert_eq!(
            registry.resolve_color(&control, &theme),
            Color::rgb(0, 128, 255)
        );
        assert_eq!(theme.syntax.keyword, Theme::hutan_malam().syntax.keyword);
    }

    #[test]
    fn plain_text_has_no_spans() {
        assert!(highlight("halo dunia", Language::PlainText).is_empty());
    }

    #[test]
    fn spans_are_sorted_non_overlapping_and_on_boundaries() {
        let text = "fn f() { let s = \"🌴\"; /* blok /* bersarang */ selesai */ }\n";
        for language in Language::ALL {
            let spans = Highlighter::new(language).highlight(text);
            let mut previous_end = 0;
            for span in &spans {
                assert!(span.range.start >= previous_end, "{language:?} {span:?}");
                assert!(text.is_char_boundary(span.range.start));
                assert!(text.is_char_boundary(span.range.end));
                previous_end = span.range.end;
            }
        }
    }

    #[cfg(feature = "tree-sitter")]
    #[test]
    fn tree_sitter_rust_backend() {
        let text = "fn main() { let x = 42; }\n";
        let spans = highlight_tree_sitter(text, Language::Rust).expect("parse rust");
        assert!(kinds_for(text, &spans, TokenKind::Keyword).contains(&"fn"));
        assert!(kinds_for(text, &spans, TokenKind::Number).contains(&"42"));
    }

    #[cfg(feature = "tree-sitter")]
    #[test]
    fn tree_sitter_json_backend() {
        let text = "{\"nama\": \"sawit\", \"jumlah\": 3}";
        let spans = highlight_tree_sitter(text, Language::Json).expect("parse json");
        assert_eq!(
            kinds_for(text, &spans, TokenKind::Property),
            vec!["\"nama\"", "\"jumlah\""]
        );
        assert_eq!(
            kinds_for(text, &spans, TokenKind::String),
            vec!["\"sawit\""]
        );
    }

    #[cfg(feature = "tree-sitter-all")]
    #[test]
    fn tree_sitter_optional_grammars() {
        let registry = LanguageRegistry::with_builtins();
        for (language, text, keyword) in [
            (Language::Python, "def f():\n    return 1\n", "def"),
            (Language::JavaScript, "const x = 1;\n", "const"),
            (Language::TypeScript, "const x: number = 1;\n", "const"),
        ] {
            let spans = registry.highlight(text, &language.id());
            assert!(
                kinds_for(text, &spans, TokenKind::Keyword).contains(&keyword),
                "{language:?}: {spans:?}"
            );
        }
        let yaml = "nama: sawit\njumlah: 3\n";
        let spans = registry.highlight(yaml, &Language::Yaml.id());
        assert!(!spans.is_empty(), "yaml tree-sitter kosong");
        let toml = "nama = \"nyawit\"\n";
        let spans = registry.highlight(toml, &Language::Toml.id());
        assert!(!spans.is_empty(), "toml tree-sitter kosong");
        let tsx_def = registry
            .detect_for_path(Path::new("App.tsx"))
            .expect("tsx terdaftar");
        assert_eq!(tsx_def.id().as_str(), "tsx");
        let tsx_code = "const view = <div className=\"a\">{42}</div>;\n";
        let tsx_spans = registry.highlight(tsx_code, tsx_def.id());
        assert!(kinds_for(tsx_code, &tsx_spans, TokenKind::Keyword).contains(&"const"));
        assert!(kinds_for(tsx_code, &tsx_spans, TokenKind::Number).contains(&"42"));
    }

    #[test]
    fn p0_unclosed_utf8_interpolation_does_not_panic() {
        for (language, text) in [
            (Language::TypeScript, "`${a🌴"),
            (Language::JavaScript, "`${🌴"),
            (Language::TypeScript, "`${"),
            (Language::Kotlin, "\"${a🌴"),
            (Language::Kotlin, "\"halo ${x} dunia"),
        ] {
            let spans = Highlighter::new(language).highlight_fallback(text);
            let mut prev_end = 0;
            for span in &spans {
                assert!(span.range.start >= prev_end, "{language:?} {span:?}");
                assert!(text.is_char_boundary(span.range.start));
                assert!(text.is_char_boundary(span.range.end));
                prev_end = span.range.end;
            }
        }
    }

    #[test]
    fn p0_empty_and_non_bracket_attribute_prefixes_do_not_underflow() {
        let config = LanguageConfig {
            attribute_prefixes: vec![String::new(), "#".to_owned(), "#[".to_owned()],
            ..LanguageConfig::default()
        };
        let def = LanguageDefinition::new("attr-test", "AttrTest").with_config(config);
        let text = "#tag #[foo] bar\n";
        let spans = tokenizer::tokenize(&def, text);
        assert!(kinds_for(text, &spans, TokenKind::Attribute).contains(&"#"));
        assert!(kinds_for(text, &spans, TokenKind::Attribute).contains(&"#[foo]"));
    }

    #[test]
    fn p0_custom_language_empty_delimiters_do_not_loop() {
        let mut registry = LanguageRegistry::new();
        let config = LanguageConfig {
            line_comments: vec![String::new(), "--".to_owned()],
            block_comments: vec![
                BlockComment::new("", "*/", false),
                BlockComment::new("/*", "", false),
                BlockComment::new("/*", "*/", true),
            ],
            attribute_prefixes: vec![String::new()],
            ..LanguageConfig::default()
        };
        let id = registry
            .register(
                LanguageDefinition::new("custom-empty", "CustomEmpty")
                    .with_config(config)
                    .with_rule(TokenRule::line_prefix("", "comment"))
                    .with_rule(TokenRule::delimited("", ">>", "string"))
                    .with_rule(TokenRule::delimited("<<", "", "string"))
                    .with_injection(InjectionRule::delimited("", "", "rust"))
                    .with_injection(InjectionRule::delimited("<x>", "", "rust")),
            )
            .unwrap();
        let def = registry.get(&id).unwrap();
        assert_eq!(def.config().line_comments, vec!["--"]);
        assert_eq!(def.config().block_comments.len(), 1);
        assert!(def.config().attribute_prefixes.is_empty());
        assert!(def.rules().is_empty());
        assert!(def.injections().is_empty());
        let spans = registry.highlight("halo /* ok */ -- komen\n", &id);
        assert!(
            kinds_for("halo /* ok */ -- komen\n", &spans, TokenKind::Comment).contains(&"/* ok */")
        );

        // Direct tokenizer invocation with unsanitized empty delimiters must also terminate.
        let raw_def = LanguageDefinition::new("raw-empty", "RawEmpty")
            .with_config(LanguageConfig {
                line_comments: vec![String::new()],
                block_comments: vec![BlockComment::new("", "", false)],
                attribute_prefixes: vec![String::new()],
                ..LanguageConfig::default()
            })
            .with_rule(TokenRule::line_prefix("", "comment"))
            .with_rule(TokenRule::delimited("", "", "string"));
        let _ = tokenizer::tokenize(&raw_def, "abc + - def\n");
    }

    #[test]
    fn p1_default_registry_is_cached_and_reused() {
        let a = Highlighter::new(Language::Rust);
        let b = Highlighter::new(Language::Json);
        assert!(Arc::ptr_eq(a.registry(), b.registry()));
        assert_eq!(
            Language::from_id(&LanguageId::new("tsx")),
            Some(Language::TypeScript)
        );
        assert_eq!(Language::from_id(&LanguageId::new("nonexistent")), None);
    }

    #[test]
    fn p1_normalize_spans_respects_priority_and_preserves_tails() {
        let mut spans = vec![
            HighlightSpan::with_capture(0..10, CaptureName::new("text")),
            HighlightSpan::with_capture(2..5, CaptureName::new("keyword")),
        ];
        normalize_spans(&mut spans, 10);
        assert_eq!(
            spans
                .iter()
                .map(|s| (s.range.clone(), s.capture.as_str()))
                .collect::<Vec<_>>(),
            vec![(0..2, "text"), (2..5, "keyword"), (5..10, "text")]
        );

        let mut same_range = vec![
            HighlightSpan::with_capture(0..6, CaptureName::new("keyword")),
            HighlightSpan::with_capture(0..6, CaptureName::new("keyword.control")),
        ];
        normalize_spans(&mut same_range, 10);
        assert_eq!(same_range.len(), 1);
        assert_eq!(same_range[0].capture.as_str(), "keyword.control");

        let mut attr = vec![
            HighlightSpan::with_capture(0..16, CaptureName::new("attribute")),
            HighlightSpan::with_capture(2..8, CaptureName::new("variable")),
        ];
        normalize_spans(&mut attr, 16);
        assert_eq!(attr.len(), 1);
        assert_eq!(attr[0].capture.as_str(), "attribute");

        let mut esc = vec![
            HighlightSpan::with_capture(0..10, CaptureName::new("string")),
            HighlightSpan::with_capture(2..4, CaptureName::new("string.escape")),
        ];
        normalize_spans(&mut esc, 10);
        assert_eq!(
            esc.iter()
                .map(|s| (s.range.clone(), s.capture.as_str()))
                .collect::<Vec<_>>(),
            vec![(0..2, "string"), (2..4, "string.escape"), (4..10, "string")]
        );

        let mut partial = vec![
            HighlightSpan::with_capture(0..5, CaptureName::new("keyword")),
            HighlightSpan::with_capture(3..8, CaptureName::new("variable")),
        ];
        normalize_spans(&mut partial, 10);
        assert_eq!(
            partial
                .iter()
                .map(|s| (s.range.clone(), s.capture.as_str()))
                .collect::<Vec<_>>(),
            vec![(0..5, "keyword"), (5..8, "variable")]
        );
    }

    #[test]
    fn p1_markdown_fences_follow_commonmark_rules() {
        let registry = LanguageRegistry::with_builtins();
        // `~~~` must not close ```` ``` ````.
        let mismatched = "```rust\nlet a = 1;\n~~~\nlet b = 2;\n```\n";
        let injections = registry.injections(mismatched, &Language::Markdown.id());
        assert_eq!(injections.len(), 1);
        let content = &mismatched[injections[0].content_range.clone()];
        assert!(content.contains("let a = 1;"));
        assert!(content.contains("let b = 2;"));

        // Unclosed fence extends to EOF.
        let unclosed = "```rust\nfn main() {}\n";
        let injections = registry.injections(unclosed, &Language::Markdown.id());
        assert_eq!(injections.len(), 1);
        assert_eq!(
            &unclosed[injections[0].content_range.clone()],
            "fn main() {}\n"
        );

        // 4-space indented fence is not a fence.
        let indented = "    ```rust\n    fn main() {}\n    ```\n";
        assert!(registry
            .injections(indented, &Language::Markdown.id())
            .is_empty());

        // Unknown language fence is safely ignored.
        let unknown = "```bahasatidakada\nhello\n```\n";
        assert!(registry
            .injections(unknown, &Language::Markdown.id())
            .is_empty());
        let _ = registry.highlight(unknown, &Language::Markdown.id());

        // Backtick in backtick fence info string is not a fence.
        let bad_info = "```rust`bad\nfn main() {}\n```\n";
        assert!(registry
            .injections(bad_info, &Language::Markdown.id())
            .is_empty());
    }

    #[test]
    fn p1_grammar_and_tokenizer_accuracy() {
        // JSONC comments in fallback tokenizer.
        let jsonc = "// header\n{ /* block */ \"a\": 1 }\n";
        let json_spans = Highlighter::new(Language::Json).highlight_fallback(jsonc);
        assert_eq!(
            kinds_for(jsonc, &json_spans, TokenKind::Comment),
            vec!["// header", "/* block */"]
        );

        // Kotlin null is constant and control keywords classified properly.
        let kt = "val x = null\nwhen (x) { else -> try { do { } catch (e: Exception) { throw e } finally {} } }\n";
        let kt_spans = Highlighter::new(Language::Kotlin).highlight_fallback(kt);
        assert_eq!(kinds_for(kt, &kt_spans, TokenKind::Constant), vec!["null"]);
        assert!(!kinds_for(kt, &kt_spans, TokenKind::Keyword).contains(&"null"));
        for kw in ["when", "try", "do", "catch", "throw", "finally"] {
            assert!(
                captures_for(kt, &kt_spans, "keyword.control").contains(&kw),
                "missing control keyword: {kw}"
            );
        }

        // YAML `~` is Constant, not Operator.
        let yaml = "kosong: ~\n";
        let yaml_spans = Highlighter::new(Language::Yaml).highlight_fallback(yaml);
        assert_eq!(kinds_for(yaml, &yaml_spans, TokenKind::Constant), vec!["~"]);

        // CaptureName::is_within case-insensitive and markup.bold/italic mapping.
        assert!(CaptureName::new("keyword.control").is_within("@KEYWORD"));
        assert!(CaptureName::new("keyword.control").is_within("Keyword.Control"));
        assert!(!CaptureName::new("keywording").is_within("keyword"));
        assert_eq!(
            CaptureName::new("markup.bold").token_kind(),
            TokenKind::Constant
        );
        assert_eq!(
            CaptureName::new("markup.italic").token_kind(),
            TokenKind::Attribute
        );

        // SyntaxOverrides inherits unset fields from parent.
        let mut overrides = SyntaxOverrides::new();
        overrides.set_style(
            "keyword",
            TokenStyle::colored(Color::rgb(10, 20, 30)).bold(),
        );
        overrides.set_style("keyword.control", TokenStyle::default().italic());
        let resolved = overrides
            .style_for(&CaptureName::new("keyword.control"))
            .unwrap();
        assert_eq!(resolved.color, Some(Color::rgb(10, 20, 30)));
        assert!(resolved.bold);
        assert!(resolved.italic);

        // LanguageDefinition builders extend instead of overwriting.
        let def = LanguageDefinition::new("ext-test", "ExtTest")
            .with_extensions(["a"])
            .with_extensions(["b", ".C"])
            .with_file_names(["Foo"])
            .with_file_names(["Bar"])
            .with_aliases(["one"])
            .with_aliases(["TWO"]);
        assert_eq!(def.extensions(), &["a", "b", "c"]);
        assert_eq!(def.file_names(), &["Foo", "Bar"]);
        assert_eq!(def.aliases(), &["one", "two"]);

        // Rust byte/c strings and SCREAMING_SNAKE_CASE.
        let rs = "const MAX_SIZE: usize = 1; let a = b\"hi\"; let c = c\"z\"; let d = cr#\"r\"#; let e = b'x'; struct Pohon<T>(T);\n";
        let rs_spans = Highlighter::new(Language::Rust).highlight_fallback(rs);
        let rs_strings = kinds_for(rs, &rs_spans, TokenKind::String);
        for lit in ["b\"hi\"", "c\"z\"", "cr#\"r\"#", "b'x'"] {
            assert!(
                rs_strings.contains(&lit),
                "missing rust string {lit}: {rs_strings:?}"
            );
        }
        assert!(kinds_for(rs, &rs_spans, TokenKind::Constant).contains(&"MAX_SIZE"));
        assert!(!kinds_for(rs, &rs_spans, TokenKind::Type).contains(&"MAX_SIZE"));
        assert!(kinds_for(rs, &rs_spans, TokenKind::Type).contains(&"Pohon"));
        assert!(kinds_for(rs, &rs_spans, TokenKind::Type).contains(&"T"));

        // Python prefixed strings.
        let py = "a = f'hi'\nb = r'raw'\nc = rb\"bytes\"\nd = fr\"\"\"multi\"\"\"\n";
        let py_spans = Highlighter::new(Language::Python).highlight_fallback(py);
        let py_strings = kinds_for(py, &py_spans, TokenKind::String);
        for lit in ["f'hi'", "r'raw'", "rb\"bytes\"", "fr\"\"\"multi\"\"\""] {
            assert!(
                py_strings.contains(&lit),
                "missing py string {lit}: {py_strings:?}"
            );
        }

        // Case-insensitive find_by_name and empty handling.
        let registry = LanguageRegistry::with_builtins();
        assert_eq!(
            registry.find_by_name("RUST").map(|d| d.id().as_str()),
            Some("rust")
        );
        assert_eq!(
            registry.find_by_name("TypeScript").map(|d| d.id().as_str()),
            Some("typescript")
        );
        assert_eq!(
            registry.find_by_name("TSX").map(|d| d.id().as_str()),
            Some("tsx")
        );
        assert!(registry.find_by_name("   ").is_none());

        // Indentation-tracked headings and table headers.
        let md = "  # Heading\ntext # NotHeading\n";
        let md_spans = Highlighter::new(Language::Markdown).highlight_fallback(md);
        assert_eq!(
            captures_for(md, &md_spans, "markup.heading"),
            vec!["# Heading"]
        );
        let toml = "# c\n[tbl]\na = [1, 2]\n";
        let toml_spans = Highlighter::new(Language::Toml).highlight_fallback(toml);
        assert_eq!(kinds_for(toml, &toml_spans, TokenKind::Tag), vec!["[tbl]"]);
    }
}
