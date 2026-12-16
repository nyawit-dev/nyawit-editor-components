//! Highlight sintaksis untuk komponen editor Nyawit.
//!
//! Highlighter mengeluarkan rentang byte beserta [`TokenKind`]; warna
//! diputuskan tema. Backend utama adalah tree-sitter di balik fitur
//! `tree-sitter` (grammar Rust dan JSON, keduanya MIT). Tanpa fitur itu,
//! tokenizer fallback buatan sendiri tetap memberi highlight dasar supaya
//! komponen bisa dipakai dan diuji tanpa membangun grammar C.

#![warn(missing_docs)]

use std::ops::Range;
use std::path::Path;

pub use nyawit_editor_theme::TokenKind;

/// Bahasa yang dikenali highlighter fase-1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Language {
    /// Rust.
    Rust,
    /// JSON.
    Json,
    /// Teks polos tanpa highlight.
    #[default]
    PlainText,
}

impl Language {
    /// Nama tampilan bahasa.
    pub const fn name(&self) -> &'static str {
        match self {
            Self::Rust => "Rust",
            Self::Json => "JSON",
            Self::PlainText => "Plain Text",
        }
    }

    /// Bahasa dari ekstensi berkas tanpa titik.
    pub fn from_extension(extension: &str) -> Self {
        match extension.to_ascii_lowercase().as_str() {
            "rs" => Self::Rust,
            "json" | "jsonc" => Self::Json,
            _ => Self::PlainText,
        }
    }

    /// Bahasa dari nama atau path berkas.
    pub fn from_path(path: &Path) -> Self {
        path.extension()
            .and_then(|extension| extension.to_str())
            .map_or(Self::PlainText, Self::from_extension)
    }

    /// Bahasa dari nama bebas seperti `"rust"` atau `"json"`.
    pub fn from_name(name: &str) -> Self {
        match name.to_ascii_lowercase().as_str() {
            "rust" | "rs" => Self::Rust,
            "json" => Self::Json,
            _ => Self::PlainText,
        }
    }
}

/// Satu rentang byte yang diberi jenis token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HighlightSpan {
    /// Range byte di dalam teks sumber.
    pub range: Range<usize>,
    /// Jenis token pada range tersebut.
    pub kind: TokenKind,
}

impl HighlightSpan {
    /// Membuat span highlight.
    pub fn new(range: Range<usize>, kind: TokenKind) -> Self {
        Self { range, kind }
    }
}

/// Mesin highlight untuk satu bahasa.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Highlighter {
    language: Language,
}

impl Highlighter {
    /// Membuat highlighter untuk bahasa tertentu.
    pub const fn new(language: Language) -> Self {
        Self { language }
    }

    /// Bahasa highlighter ini.
    pub const fn language(&self) -> Language {
        self.language
    }

    /// Mengganti bahasa.
    pub fn set_language(&mut self, language: Language) {
        self.language = language;
    }

    /// Meng-highlight teks.
    ///
    /// Span hasil terurut menaik, tidak tumpang tindih, dan berada di batas
    /// karakter. Dengan fitur `tree-sitter`, backend tree-sitter dipakai dan
    /// tokenizer fallback menjadi cadangan bila parsing gagal.
    pub fn highlight(&self, text: &str) -> Vec<HighlightSpan> {
        #[cfg(feature = "tree-sitter")]
        {
            if let Some(spans) = highlight_tree_sitter(text, self.language) {
                return spans;
            }
        }
        self.highlight_fallback(text)
    }

    /// Meng-highlight teks hanya dengan tokenizer fallback.
    pub fn highlight_fallback(&self, text: &str) -> Vec<HighlightSpan> {
        let mut spans = match self.language {
            Language::Rust => highlight_rust_fallback(text),
            Language::Json => highlight_json_fallback(text),
            Language::PlainText => Vec::new(),
        };
        normalize_spans(&mut spans, text.len());
        spans
    }
}

/// Meng-highlight teks untuk bahasa tertentu dalam satu panggilan.
pub fn highlight(text: &str, language: Language) -> Vec<HighlightSpan> {
    Highlighter::new(language).highlight(text)
}

fn normalize_spans(spans: &mut Vec<HighlightSpan>, text_len: usize) {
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

const RUST_KEYWORDS: &[&str] = &[
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern",
    "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref",
    "return", "self", "static", "struct", "super", "trait", "type", "unsafe", "use", "where",
    "while",
];

fn is_ident_start(ch: char) -> bool {
    ch == '_' || ch.is_alphabetic()
}

fn is_ident_continue(ch: char) -> bool {
    ch == '_' || ch.is_alphanumeric()
}

fn scan_string(text: &str, start: usize) -> usize {
    let bytes = text.as_bytes();
    let mut index = start + 1;
    while index < bytes.len() {
        match bytes[index] {
            b'\\' => index += 2,
            b'"' => return index + 1,
            b'\n' => return index,
            _ => index += 1,
        }
    }
    bytes.len()
}

fn scan_raw_string(text: &str, start: usize) -> Option<usize> {
    let rest = &text[start..];
    let hashes = rest[1..].chars().take_while(|ch| *ch == '#').count();
    if !rest[1 + hashes..].starts_with('"') {
        return None;
    }
    let closing = format!("\"{}", "#".repeat(hashes));
    let body_start = start + 1 + hashes + 1;
    text[body_start..]
        .find(&closing)
        .map(|offset| body_start + offset + closing.len())
        .or(Some(text.len()))
}

fn highlight_rust_fallback(text: &str) -> Vec<HighlightSpan> {
    let mut spans = Vec::new();
    let bytes = text.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        let rest = &text[index..];
        let ch = rest.chars().next().unwrap_or('\0');
        if ch.is_whitespace() {
            index += ch.len_utf8();
        } else if rest.starts_with("//") {
            let end = rest.find('\n').map_or(text.len(), |offset| index + offset);
            spans.push(HighlightSpan::new(index..end, TokenKind::Comment));
            index = end;
        } else if rest.starts_with("/*") {
            let mut depth = 0_usize;
            let mut cursor = index;
            while cursor < bytes.len() {
                if text[cursor..].starts_with("/*") {
                    depth += 1;
                    cursor += 2;
                } else if text[cursor..].starts_with("*/") {
                    depth -= 1;
                    cursor += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    cursor += 1;
                }
            }
            spans.push(HighlightSpan::new(index..cursor, TokenKind::Comment));
            index = cursor;
        } else if rest.starts_with("#[") || rest.starts_with("#![") {
            let end = rest
                .find(']')
                .map_or(text.len(), |offset| index + offset + 1);
            spans.push(HighlightSpan::new(index..end, TokenKind::Attribute));
            index = end;
        } else if ch == '"' || rest.starts_with("b\"") {
            let quote = if ch == '"' { index } else { index + 1 };
            let end = scan_string(text, quote);
            spans.push(HighlightSpan::new(index..end, TokenKind::String));
            index = end;
        } else if ch == 'r' && (rest.starts_with("r\"") || rest.starts_with("r#")) {
            if let Some(end) = scan_raw_string(text, index) {
                spans.push(HighlightSpan::new(index..end, TokenKind::String));
                index = end;
            } else {
                index += 1;
            }
        } else if ch == '\'' {
            let mut chars = rest[1..].chars();
            match (chars.next(), chars.next()) {
                (Some('\\'), Some(_)) => {
                    let end = rest.find('\'').map_or(text.len(), |offset| {
                        if offset == 0 {
                            text.len()
                        } else {
                            index + offset + 1
                        }
                    });
                    let end = if end <= index + 2 {
                        (index + 4).min(text.len())
                    } else {
                        end
                    };
                    spans.push(HighlightSpan::new(index..end, TokenKind::String));
                    index = end;
                }
                (Some(inner), Some('\'')) if inner != '\'' => {
                    let end = index + 1 + inner.len_utf8() + 1;
                    spans.push(HighlightSpan::new(index..end, TokenKind::String));
                    index = end;
                }
                _ => {
                    let mut end = index + 1;
                    while end < bytes.len() {
                        let next = text[end..].chars().next().unwrap_or('\0');
                        if is_ident_continue(next) {
                            end += next.len_utf8();
                        } else {
                            break;
                        }
                    }
                    if end > index + 1 {
                        spans.push(HighlightSpan::new(index..end, TokenKind::Attribute));
                        index = end;
                    } else {
                        spans.push(HighlightSpan::new(index..index + 1, TokenKind::Punctuation));
                        index += 1;
                    }
                }
            }
        } else if ch.is_ascii_digit() {
            let mut end = index;
            while end < bytes.len() {
                let byte = bytes[end];
                if byte.is_ascii_alphanumeric()
                    || byte == b'_'
                    || (byte == b'.' && bytes.get(end + 1).is_some_and(u8::is_ascii_digit))
                {
                    end += 1;
                } else {
                    break;
                }
            }
            spans.push(HighlightSpan::new(index..end, TokenKind::Number));
            index = end;
        } else if is_ident_start(ch) {
            let mut end = index + ch.len_utf8();
            while end < bytes.len() {
                let next = text[end..].chars().next().unwrap_or('\0');
                if is_ident_continue(next) {
                    end += next.len_utf8();
                } else {
                    break;
                }
            }
            let word = &text[index..end];
            let after = text[end..].trim_start();
            let kind = if RUST_KEYWORDS.contains(&word) {
                TokenKind::Keyword
            } else if matches!(word, "true" | "false" | "None" | "Some" | "Ok" | "Err") {
                TokenKind::Constant
            } else if word == "Self" || word.chars().next().is_some_and(char::is_uppercase) {
                TokenKind::Type
            } else if after.starts_with('(') || after.starts_with('!') {
                TokenKind::Function
            } else {
                TokenKind::Variable
            };
            spans.push(HighlightSpan::new(index..end, kind));
            index = end;
        } else if "(){}[];,.".contains(ch) {
            spans.push(HighlightSpan::new(
                index..index + ch.len_utf8(),
                TokenKind::Punctuation,
            ));
            index += ch.len_utf8();
        } else if "+-*/%=<>!&|^~?:#".contains(ch) {
            let mut end = index + ch.len_utf8();
            while end < bytes.len() {
                let next = text[end..].chars().next().unwrap_or('\0');
                if "+-*/%=<>!&|^~".contains(next) && !text[end..].starts_with("//") {
                    end += next.len_utf8();
                } else {
                    break;
                }
            }
            spans.push(HighlightSpan::new(index..end, TokenKind::Operator));
            index = end;
        } else {
            spans.push(HighlightSpan::new(
                index..index + ch.len_utf8(),
                TokenKind::Text,
            ));
            index += ch.len_utf8();
        }
    }
    spans
}

fn highlight_json_fallback(text: &str) -> Vec<HighlightSpan> {
    let mut spans = Vec::new();
    let bytes = text.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        let rest = &text[index..];
        let ch = rest.chars().next().unwrap_or('\0');
        if ch.is_whitespace() {
            index += ch.len_utf8();
        } else if ch == '"' {
            let end = scan_string(text, index);
            let kind = if text[end..].trim_start().starts_with(':') {
                TokenKind::Property
            } else {
                TokenKind::String
            };
            spans.push(HighlightSpan::new(index..end, kind));
            index = end;
        } else if ch.is_ascii_digit()
            || (ch == '-' && bytes.get(index + 1).is_some_and(u8::is_ascii_digit))
        {
            let mut end = index + 1;
            while end < bytes.len()
                && (bytes[end].is_ascii_digit()
                    || matches!(bytes[end], b'.' | b'e' | b'E' | b'+' | b'-'))
            {
                end += 1;
            }
            spans.push(HighlightSpan::new(index..end, TokenKind::Number));
            index = end;
        } else if is_ident_start(ch) {
            let mut end = index + ch.len_utf8();
            while end < bytes.len() {
                let next = text[end..].chars().next().unwrap_or('\0');
                if is_ident_continue(next) {
                    end += next.len_utf8();
                } else {
                    break;
                }
            }
            let kind = if matches!(&text[index..end], "true" | "false" | "null") {
                TokenKind::Constant
            } else {
                TokenKind::Error
            };
            spans.push(HighlightSpan::new(index..end, kind));
            index = end;
        } else if "{}[]:,".contains(ch) {
            spans.push(HighlightSpan::new(
                index..index + ch.len_utf8(),
                TokenKind::Punctuation,
            ));
            index += ch.len_utf8();
        } else {
            spans.push(HighlightSpan::new(
                index..index + ch.len_utf8(),
                TokenKind::Error,
            ));
            index += ch.len_utf8();
        }
    }
    spans
}

/// Meng-highlight teks dengan backend tree-sitter.
///
/// Mengembalikan `None` untuk teks polos atau bila parsing gagal, supaya
/// pemakai bisa jatuh ke tokenizer fallback.
#[cfg(feature = "tree-sitter")]
pub fn highlight_tree_sitter(text: &str, language: Language) -> Option<Vec<HighlightSpan>> {
    let grammar: tree_sitter::Language = match language {
        Language::Rust => tree_sitter_rust::LANGUAGE.into(),
        Language::Json => tree_sitter_json::LANGUAGE.into(),
        Language::PlainText => return None,
    };
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&grammar).ok()?;
    let tree = parser.parse(text, None)?;
    let mut spans = Vec::new();
    let mut stack = vec![tree.root_node()];
    while let Some(node) = stack.pop() {
        if let Some(kind) = tree_sitter_token_kind(node, language) {
            spans.push(HighlightSpan::new(node.byte_range(), kind));
            continue;
        }
        let mut cursor = node.walk();
        let children: Vec<tree_sitter::Node<'_>> = node.children(&mut cursor).collect();
        stack.extend(children.into_iter().rev());
    }
    normalize_spans(&mut spans, text.len());
    Some(spans)
}

#[cfg(feature = "tree-sitter")]
fn tree_sitter_token_kind(node: tree_sitter::Node<'_>, language: Language) -> Option<TokenKind> {
    if node.is_error() || node.is_missing() {
        return Some(TokenKind::Error);
    }
    let kind = match node.kind() {
        "line_comment" | "block_comment" => TokenKind::Comment,
        "string_literal" | "raw_string_literal" | "char_literal" => TokenKind::String,
        "integer_literal" | "float_literal" | "number" => TokenKind::Number,
        "boolean_literal" | "true" | "false" | "null" => TokenKind::Constant,
        "type_identifier" | "primitive_type" => TokenKind::Type,
        "field_identifier" | "property_identifier" => TokenKind::Property,
        "attribute_item" | "inner_attribute_item" | "lifetime" => TokenKind::Attribute,
        "string" if language == Language::Json => {
            let is_key = node.parent().is_some_and(|parent| {
                parent.kind() == "pair"
                    && parent
                        .child_by_field_name("key")
                        .is_some_and(|key| key.id() == node.id())
            });
            if is_key {
                TokenKind::Property
            } else {
                TokenKind::String
            }
        }
        "identifier" => {
            let parent_kind = node.parent().map_or("", |parent| parent.kind());
            if parent_kind.contains("function")
                || parent_kind == "call_expression"
                || parent_kind == "macro_invocation"
            {
                TokenKind::Function
            } else {
                TokenKind::Variable
            }
        }
        other if RUST_KEYWORDS.contains(&other) => TokenKind::Keyword,
        other
            if node.child_count() == 0
                && !other.is_empty()
                && other.chars().all(|ch| !ch.is_alphanumeric() && ch != '_') =>
        {
            if "(){}[];,.".contains(other) {
                TokenKind::Punctuation
            } else {
                TokenKind::Operator
            }
        }
        _ => return None,
    };
    Some(kind)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds_for<'a>(text: &'a str, spans: &[HighlightSpan], kind: TokenKind) -> Vec<&'a str> {
        spans
            .iter()
            .filter(|span| span.kind == kind)
            .map(|span| &text[span.range.clone()])
            .collect()
    }

    #[test]
    fn language_detection() {
        assert_eq!(Language::from_extension("rs"), Language::Rust);
        assert_eq!(Language::from_extension("JSON"), Language::Json);
        assert_eq!(
            Language::from_path(Path::new("src/main.rs")),
            Language::Rust
        );
        assert_eq!(
            Language::from_path(Path::new("README")),
            Language::PlainText
        );
        assert_eq!(Language::from_name("rust"), Language::Rust);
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
    fn plain_text_has_no_spans() {
        assert!(highlight("halo dunia", Language::PlainText).is_empty());
    }

    #[test]
    fn spans_are_sorted_non_overlapping_and_on_boundaries() {
        let text = "fn f() { let s = \"🌴\"; /* blok /* bersarang */ selesai */ }\n";
        for language in [Language::Rust, Language::Json] {
            let spans = Highlighter::new(language).highlight(text);
            let mut previous_end = 0;
            for span in &spans {
                assert!(span.range.start >= previous_end, "{span:?}");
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
}
