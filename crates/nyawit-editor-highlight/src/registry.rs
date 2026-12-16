//! Registry bahasa: pendaftaran definisi, deteksi dari path, dan
//! highlight termasuk bahasa bersarang (injection).

use std::collections::BTreeMap;
use std::fmt;
use std::ops::Range;
use std::path::Path;
use std::sync::Arc;

use nyawit_editor_theme::{Color, Theme};

use crate::builtin;
use crate::capture::{CaptureName, SyntaxOverrides, TokenStyle};
use crate::definition::{InjectionRule, LanguageDefinition, LanguageId};
use crate::tokenizer;
use crate::{normalize_spans, HighlightSpan};

/// Kesalahan pendaftaran bahasa.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegistryError {
    /// Identitas bahasa sudah terdaftar; pakai
    /// [`LanguageRegistry::register_or_replace`] untuk menimpanya.
    DuplicateLanguage {
        /// Identitas yang bentrok.
        id: LanguageId,
    },
}

impl fmt::Display for RegistryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateLanguage { id } => {
                write!(f, "bahasa sudah terdaftar: {id}")
            }
        }
    }
}

impl std::error::Error for RegistryError {}

/// Satu wilayah bahasa bersarang yang ditemukan di dalam teks induk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Injection {
    /// Range seluruh wilayah termasuk penanda pagar atau tag.
    pub range: Range<usize>,
    /// Range isi yang di-highlight sebagai bahasa lain.
    pub content_range: Range<usize>,
    /// Bahasa isi, ter-resolve dari nama pada penanda.
    pub language: LanguageId,
}

/// Registry bahasa editor.
///
/// Bahasa bawaan dan bahasa custom pengguna didaftarkan lewat jalur
/// yang sama; editor hanya membaca definisi dari registry ini.
///
/// # Contoh bahasa custom
///
/// ```
/// use nyawit_editor_highlight::{
///     LanguageConfig, LanguageDefinition, LanguageRegistry, TokenRule,
/// };
///
/// let mut registry = LanguageRegistry::with_builtins();
/// let mut config = LanguageConfig::default();
/// config.keywords = vec!["tanam".to_owned(), "jaga".to_owned()];
/// config.line_comments = vec!["--".to_owned()];
/// registry
///     .register(
///         LanguageDefinition::new("sawit", "Sawit")
///             .with_extensions(["swt"])
///             .with_config(config)
///             .with_rule(TokenRule::words(["hutan"], "tag")),
///     )
///     .unwrap();
/// let spans = registry.highlight_for_path("tanam hutan -- komentar\n", Path::new("kebun.swt"));
/// assert!(spans.iter().any(|span| span.capture.as_str() == "keyword"));
/// assert!(spans.iter().any(|span| span.capture.as_str() == "comment"));
/// # use std::path::Path;
/// ```
#[derive(Clone, Default)]
pub struct LanguageRegistry {
    definitions: BTreeMap<LanguageId, Arc<LanguageDefinition>>,
    overrides: SyntaxOverrides,
}

impl fmt::Debug for LanguageRegistry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LanguageRegistry")
            .field("languages", &self.definitions.keys().collect::<Vec<_>>())
            .field("overrides", &self.overrides.len())
            .finish()
    }
}

impl LanguageRegistry {
    /// Registry kosong tanpa bahasa apa pun.
    pub fn new() -> Self {
        Self::default()
    }

    /// Registry berisi semua bahasa bawaan: Rust, JSON, Kotlin,
    /// TypeScript, JavaScript, Python, Markdown, YAML, TOML, dan
    /// teks polos.
    pub fn with_builtins() -> Self {
        let mut registry = Self::new();
        for definition in builtin::builtin_definitions() {
            let _ = registry.register(definition);
        }
        registry
    }

    /// Mendaftarkan definisi bahasa baru.
    ///
    /// Mengembalikan kesalahan bila identitasnya sudah terdaftar.
    pub fn register(
        &mut self,
        definition: LanguageDefinition,
    ) -> Result<LanguageId, RegistryError> {
        let id = definition.id().clone();
        if self.definitions.contains_key(&id) {
            return Err(RegistryError::DuplicateLanguage { id });
        }
        self.definitions.insert(id.clone(), Arc::new(definition));
        Ok(id)
    }

    /// Mendaftarkan definisi, menimpa definisi lama beridentitas sama.
    /// Mengembalikan definisi lama bila ada.
    pub fn register_or_replace(
        &mut self,
        definition: LanguageDefinition,
    ) -> Option<Arc<LanguageDefinition>> {
        let id = definition.id().clone();
        self.definitions.insert(id, Arc::new(definition))
    }

    /// Menghapus bahasa terdaftar; mengembalikan definisinya bila ada.
    pub fn unregister(&mut self, id: &LanguageId) -> Option<Arc<LanguageDefinition>> {
        self.definitions.remove(id)
    }

    /// Definisi bahasa menurut identitasnya.
    pub fn get(&self, id: &LanguageId) -> Option<&Arc<LanguageDefinition>> {
        self.definitions.get(id)
    }

    /// Semua definisi terdaftar, terurut menurut identitas.
    pub fn definitions(&self) -> impl Iterator<Item = &Arc<LanguageDefinition>> {
        self.definitions.values()
    }

    /// Identitas semua bahasa terdaftar.
    pub fn language_ids(&self) -> Vec<LanguageId> {
        self.definitions.keys().cloned().collect()
    }

    /// Jumlah bahasa terdaftar.
    pub fn len(&self) -> usize {
        self.definitions.len()
    }

    /// Apakah registry kosong.
    pub fn is_empty(&self) -> bool {
        self.definitions.is_empty()
    }

    /// Mencari bahasa menurut identitas, alias, atau nama tampilan,
    /// tanpa peka huruf besar/kecil.
    pub fn find_by_name(&self, name: &str) -> Option<&Arc<LanguageDefinition>> {
        let wanted = name.trim().to_ascii_lowercase();
        self.definitions.values().find(|definition| {
            definition.id().as_str() == wanted
                || definition.name().to_ascii_lowercase() == wanted
                || definition.aliases().iter().any(|alias| alias == &wanted)
                || definition.extensions().iter().any(|ext| ext == &wanted)
        })
    }

    /// Mencari bahasa menurut ekstensi berkas tanpa titik.
    pub fn find_by_extension(&self, extension: &str) -> Option<&Arc<LanguageDefinition>> {
        let wanted = extension
            .trim()
            .trim_start_matches('.')
            .to_ascii_lowercase();
        self.definitions
            .values()
            .find(|definition| definition.extensions().iter().any(|ext| ext == &wanted))
    }

    /// Mendeteksi bahasa dari path berkas: nama berkas persis lebih
    /// dulu, lalu ekstensi. `None` bila tidak ada yang cocok.
    pub fn detect_for_path(&self, path: &Path) -> Option<&Arc<LanguageDefinition>> {
        if let Some(file_name) = path.file_name().and_then(|name| name.to_str()) {
            if let Some(definition) = self.definitions.values().find(|definition| {
                definition
                    .file_names()
                    .iter()
                    .any(|name| name.eq_ignore_ascii_case(file_name))
            }) {
                return Some(definition);
            }
        }
        path.extension()
            .and_then(|extension| extension.to_str())
            .and_then(|extension| self.find_by_extension(extension))
    }

    /// Override sintaksis per capture milik registry ini.
    pub fn overrides(&self) -> &SyntaxOverrides {
        &self.overrides
    }

    /// Override sintaksis yang bisa diubah.
    pub fn overrides_mut(&mut self) -> &mut SyntaxOverrides {
        &mut self.overrides
    }

    /// Menetapkan override warna satu capture tanpa mengubah tema.
    pub fn set_capture_override(&mut self, capture: impl Into<CaptureName>, color: Color) {
        self.overrides.set(capture, color);
    }

    /// Menetapkan override gaya satu capture tanpa mengubah tema.
    pub fn set_capture_style(&mut self, capture: impl Into<CaptureName>, style: TokenStyle) {
        self.overrides.set_style(capture, style);
    }

    /// Warna akhir satu span: override capture bila ada, selain itu
    /// warna tema Hutan untuk capture tersebut.
    pub fn resolve_color(&self, span: &HighlightSpan, theme: &Theme) -> Color {
        self.overrides.resolve_color(&span.capture, theme)
    }

    /// Gaya akhir satu span sesudah override dan tema diterapkan.
    pub fn resolve_style(&self, span: &HighlightSpan, theme: &Theme) -> TokenStyle {
        self.overrides.resolve(&span.capture, theme)
    }

    /// Meng-highlight teks sebagai bahasa beridentitas `id`.
    ///
    /// Bahasa tak dikenal menghasilkan span kosong. Grammar
    /// tree-sitter dipakai bila definisi membawanya dan fitur bahasa
    /// itu aktif; selain itu tokenizer fallback dari konfigurasi.
    /// Wilayah injection di-highlight rekursif sebagai bahasa isinya.
    pub fn highlight(&self, text: &str, id: &LanguageId) -> Vec<HighlightSpan> {
        match self.get(id) {
            Some(definition) => self.highlight_definition(text, definition, 0),
            None => Vec::new(),
        }
    }

    /// Meng-highlight teks hanya dengan tokenizer fallback, mengabaikan
    /// grammar tree-sitter. Injection tetap diterapkan.
    pub fn highlight_fallback(&self, text: &str, id: &LanguageId) -> Vec<HighlightSpan> {
        match self.get(id) {
            Some(definition) => self.highlight_definition_fallback(text, definition, 0),
            None => Vec::new(),
        }
    }

    /// Meng-highlight teks dengan bahasa hasil deteksi path; teks
    /// polos bila path tidak dikenali.
    pub fn highlight_for_path(&self, text: &str, path: &Path) -> Vec<HighlightSpan> {
        match self.detect_for_path(path) {
            Some(definition) => {
                let definition = Arc::clone(definition);
                self.highlight_definition(text, &definition, 0)
            }
            None => Vec::new(),
        }
    }

    /// Wilayah injection yang ditemukan pada teks bahasa `id`.
    pub fn injections(&self, text: &str, id: &LanguageId) -> Vec<Injection> {
        match self.get(id) {
            Some(definition) => self.find_injections(text, definition),
            None => Vec::new(),
        }
    }

    fn highlight_definition(
        &self,
        text: &str,
        definition: &Arc<LanguageDefinition>,
        depth: usize,
    ) -> Vec<HighlightSpan> {
        #[cfg(feature = "tree-sitter")]
        {
            if let Some(spans) = crate::tree_sitter_backend::highlight(text, definition) {
                return self.apply_injections(text, definition, spans, depth, false);
            }
        }
        self.highlight_definition_fallback(text, definition, depth)
    }

    fn highlight_definition_fallback(
        &self,
        text: &str,
        definition: &Arc<LanguageDefinition>,
        depth: usize,
    ) -> Vec<HighlightSpan> {
        if definition.id().as_str() == "plain-text" && definition.rules().is_empty() {
            return Vec::new();
        }
        let spans = tokenizer::tokenize(definition, text);
        self.apply_injections(text, definition, spans, depth, true)
    }

    fn apply_injections(
        &self,
        text: &str,
        definition: &Arc<LanguageDefinition>,
        spans: Vec<HighlightSpan>,
        depth: usize,
        fallback_only: bool,
    ) -> Vec<HighlightSpan> {
        if depth >= 4 || definition.injections().is_empty() {
            let mut spans = spans;
            normalize_spans(&mut spans, text.len());
            return spans;
        }
        let injections = self.find_injections(text, definition);
        if injections.is_empty() {
            let mut spans = spans;
            normalize_spans(&mut spans, text.len());
            return spans;
        }
        let mut merged: Vec<HighlightSpan> = spans
            .into_iter()
            .filter(|span| {
                !injections.iter().any(|injection| {
                    span.range.start < injection.content_range.end
                        && span.range.end > injection.content_range.start
                })
            })
            .collect();
        for injection in &injections {
            if injection.range.start < injection.content_range.start {
                merged.push(HighlightSpan::with_capture(
                    injection.range.start..injection.content_range.start,
                    CaptureName::new("punctuation.special"),
                ));
            }
            if injection.content_range.end < injection.range.end {
                merged.push(HighlightSpan::with_capture(
                    injection.content_range.end..injection.range.end,
                    CaptureName::new("punctuation.special"),
                ));
            }
            if let Some(inner) = self.get(&injection.language) {
                let inner = Arc::clone(inner);
                let content = &text[injection.content_range.clone()];
                let mut inner_spans = if fallback_only {
                    self.highlight_definition_fallback(content, &inner, depth + 1)
                } else {
                    self.highlight_definition(content, &inner, depth + 1)
                };
                for span in &mut inner_spans {
                    span.range.start += injection.content_range.start;
                    span.range.end += injection.content_range.start;
                }
                merged.extend(inner_spans);
            }
        }
        normalize_spans(&mut merged, text.len());
        merged
    }

    fn find_injections(&self, text: &str, definition: &Arc<LanguageDefinition>) -> Vec<Injection> {
        let mut injections = Vec::new();
        for rule in definition.injections() {
            match rule {
                InjectionRule::MarkdownFence => {
                    injections.extend(self.find_markdown_fences(text));
                }
                InjectionRule::Delimited {
                    start,
                    end,
                    language,
                } => {
                    let mut cursor = 0;
                    while let Some(open_offset) = text[cursor..].find(start.as_str()) {
                        let open = cursor + open_offset;
                        let content_start = open + start.len();
                        let Some(close_offset) = text[content_start..].find(end.as_str()) else {
                            break;
                        };
                        let content_end = content_start + close_offset;
                        let range_end = content_end + end.len();
                        injections.push(Injection {
                            range: open..range_end,
                            content_range: content_start..content_end,
                            language: language.clone(),
                        });
                        cursor = range_end;
                    }
                }
            }
        }
        injections.sort_by_key(|injection| injection.range.start);
        injections
    }

    fn find_markdown_fences(&self, text: &str) -> Vec<Injection> {
        let mut injections = Vec::new();
        let mut offset = 0;
        let mut open: Option<(usize, usize, String, usize)> = None;
        for line in text.split_inclusive('\n') {
            let line_start = offset;
            let line_end = offset + line.len();
            let trimmed = line.trim();
            let fence_len = trimmed
                .chars()
                .take_while(|ch| *ch == '`' || *ch == '~')
                .count();
            let fence_char = trimmed.chars().next().unwrap_or('\0');
            let is_fence =
                fence_len >= 3 && trimmed.chars().take(fence_len).all(|ch| ch == fence_char);
            if is_fence {
                match &open {
                    None => {
                        let info = trimmed[fence_len..].trim().to_owned();
                        open = Some((line_start, line_end, info, fence_len));
                    }
                    Some((range_start, content_start, info, open_len)) => {
                        if fence_len >= *open_len && trimmed[fence_len..].trim().is_empty() {
                            let language_name =
                                info.split_whitespace().next().unwrap_or("").to_owned();
                            if let Some(inner) = self.find_by_name(&language_name) {
                                injections.push(Injection {
                                    range: *range_start..line_end,
                                    content_range: *content_start..line_start,
                                    language: inner.id().clone(),
                                });
                            }
                            open = None;
                        }
                    }
                }
            }
            offset = line_end;
        }
        injections
    }
}
