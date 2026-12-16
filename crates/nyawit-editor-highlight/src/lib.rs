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
use std::sync::Arc;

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
        Self::ALL.into_iter().find(|language| &language.id() == id)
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
        let registry = LanguageRegistry::with_builtins();
        registry
            .find_by_extension(extension)
            .and_then(|definition| Self::from_id(definition.id()))
            .unwrap_or(Self::PlainText)
    }

    /// Bahasa dari nama atau path berkas.
    pub fn from_path(path: &Path) -> Self {
        let registry = LanguageRegistry::with_builtins();
        registry
            .detect_for_path(path)
            .and_then(|definition| Self::from_id(definition.id()))
            .unwrap_or(Self::PlainText)
    }

    /// Bahasa dari nama bebas seperti `"rust"`, `"kt"`, atau `"md"`.
    pub fn from_name(name: &str) -> Self {
        let registry = LanguageRegistry::with_builtins();
        registry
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
    /// Membuat highlighter bahasa bawaan dengan registry bawaan.
    pub fn new(language: Language) -> Self {
        Self::with_registry(Arc::new(LanguageRegistry::with_builtins()), language.id())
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

pub(crate) fn normalize_spans(spans: &mut Vec<HighlightSpan>, text_len: usize) {
    spans.retain(|span| span.range.start < span.range.end && span.range.end <= text_len);
    spans.sort_by(|a, b| {
        a.range
            .start
            .cmp(&b.range.start)
            .then_with(|| b.range.end.cmp(&a.range.end))
    });
    let mut kept: Vec<HighlightSpan> = Vec::with_capacity(spans.len());
    for span in spans.drain(..) {
        if kept
            .last()
            .is_some_and(|last: &HighlightSpan| span.range.start < last.range.end)
        {
            continue;
        }
        kept.push(span);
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
    }
}
