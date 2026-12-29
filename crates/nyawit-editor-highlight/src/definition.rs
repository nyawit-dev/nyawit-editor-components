//! Definisi bahasa sebagai data: identitas, konfigurasi, aturan
//! tokenizer, grammar tree-sitter opsional, dan aturan injection.

use std::fmt;
#[cfg(feature = "tree-sitter")]
use std::sync::Arc;

use crate::capture::CaptureName;

/// Identitas stabil bahasa terdaftar, misalnya `rust` atau `kotlin`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LanguageId(String);

impl LanguageId {
    /// Membuat identitas dari nama bebas; dinormalkan ke huruf kecil
    /// dengan spasi dan garis bawah menjadi tanda hubung.
    pub fn new(id: impl Into<String>) -> Self {
        let raw = id.into();
        let normalized = raw.trim().to_ascii_lowercase().replace([' ', '_'], "-");
        Self(normalized)
    }

    /// Identitas sebagai string.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for LanguageId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<&str> for LanguageId {
    fn from(id: &str) -> Self {
        Self::new(id)
    }
}

impl From<String> for LanguageId {
    fn from(id: String) -> Self {
        Self::new(id)
    }
}

/// Konfigurasi indentasi bahasa.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IndentConfig {
    /// Lebar satu tingkat indentasi dalam kolom.
    pub size: usize,
    /// Apakah indentasi memakai tab.
    pub use_tabs: bool,
}

impl Default for IndentConfig {
    fn default() -> Self {
        Self {
            size: 4,
            use_tabs: false,
        }
    }
}

impl IndentConfig {
    /// Indentasi spasi selebar `size` kolom.
    pub const fn spaces(size: usize) -> Self {
        Self {
            size,
            use_tabs: false,
        }
    }

    /// Indentasi tab selebar `size` kolom.
    pub const fn tabs(size: usize) -> Self {
        Self {
            size,
            use_tabs: true,
        }
    }

    /// String satu tingkat indentasi.
    pub fn unit(&self) -> String {
        if self.use_tabs {
            "\t".to_owned()
        } else {
            " ".repeat(self.size.max(1))
        }
    }
}

/// Pasangan bracket yang dikenali editor untuk bahasa ini.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BracketPair {
    /// Karakter pembuka, misalnya `{`.
    pub open: char,
    /// Karakter penutup, misalnya `}`.
    pub close: char,
}

impl BracketPair {
    /// Membuat pasangan bracket.
    pub const fn new(open: char, close: char) -> Self {
        Self { open, close }
    }

    /// Pasangan bracket bawaan: kurung, kurawal, dan siku.
    pub const DEFAULTS: [Self; 3] = [
        Self::new('(', ')'),
        Self::new('{', '}'),
        Self::new('[', ']'),
    ];
}

/// Komentar blok: pembuka, penutup, dan apakah boleh bersarang.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockComment {
    /// Penanda pembuka, misalnya `/*`.
    pub start: String,
    /// Penanda penutup, misalnya `*/`.
    pub end: String,
    /// Apakah komentar blok boleh bersarang seperti di Rust dan Kotlin.
    pub nested: bool,
}

impl BlockComment {
    /// Membuat konfigurasi komentar blok.
    pub fn new(start: impl Into<String>, end: impl Into<String>, nested: bool) -> Self {
        Self {
            start: start.into(),
            end: end.into(),
            nested,
        }
    }
}

/// Konfigurasi leksikal bahasa yang menggerakkan tokenizer fallback.
///
/// Semua bahasa, bawaan maupun custom, melewati mesin tokenizer yang
/// sama; perbedaan bahasa hanyalah isi konfigurasi ini ditambah aturan
/// custom pada [`LanguageDefinition`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LanguageConfig {
    /// Kata kunci bahasa.
    pub keywords: Vec<String>,
    /// Kata kunci kontrol alur; di-highlight sebagai `keyword.control`.
    pub control_keywords: Vec<String>,
    /// Konstanta bawaan seperti `true`, `null`, atau `None`.
    pub constants: Vec<String>,
    /// Tipe bawaan seperti `String`, `int`, atau `bool`.
    pub builtin_types: Vec<String>,
    /// Awalan komentar baris, misalnya `//` atau `#`.
    pub line_comments: Vec<String>,
    /// Komentar blok bahasa.
    pub block_comments: Vec<BlockComment>,
    /// Karakter pembatas string satu baris.
    pub string_quotes: Vec<char>,
    /// Pembatas string template yang boleh multi-baris dan memuat
    /// interpolasi, misalnya backtick di JavaScript.
    pub template_quote: Option<char>,
    /// Apakah string tiga kutip (`"""` atau `'''`) dikenali.
    pub triple_quoted_strings: bool,
    /// Apakah string mentah ala Rust (`r#"..."#`) dikenali.
    pub raw_strings: bool,
    /// Apakah lifetime ala Rust (`'a`) dikenali sebagai atribut.
    pub lifetimes: bool,
    /// Awalan atribut yang menelan sampai penutup pasangannya,
    /// misalnya `#[` di Rust.
    pub attribute_prefixes: Vec<String>,
    /// Apakah dekorator `@nama` dikenali sebagai atribut.
    pub decorators: bool,
    /// Apakah judul Markdown (`# Judul`) dikenali sebagai `tag`.
    pub headings: bool,
    /// Apakah markup sebaris Markdown (kode, tebal, tautan) dikenali.
    pub markdown_inline: bool,
    /// Apakah interpolasi `${...}` di dalam string dikenali dan
    /// isinya di-tokenize sebagai kode.
    pub string_interpolation: bool,
    /// Apakah kunci sebelum `:` atau `=` dikenali sebagai properti,
    /// seperti di JSON, YAML, dan TOML.
    pub key_value_pairs: bool,
    /// Apakah kepala tabel `[tabel]` dikenali sebagai `tag`, seperti
    /// di TOML.
    pub table_headers: bool,
    /// Apakah tag markup `<nama ...>` dikenali.
    pub markup_tags: bool,
    /// Karakter operator bahasa.
    pub operators: String,
    /// Konfigurasi indentasi.
    pub indent: IndentConfig,
    /// Pasangan bracket bahasa.
    pub brackets: Vec<BracketPair>,
    /// Karakter kutip yang ditutup otomatis editor.
    pub auto_close_quotes: Vec<char>,
}

impl Default for LanguageConfig {
    fn default() -> Self {
        Self {
            keywords: Vec::new(),
            control_keywords: Vec::new(),
            constants: Vec::new(),
            builtin_types: Vec::new(),
            line_comments: Vec::new(),
            block_comments: Vec::new(),
            string_quotes: vec!['"'],
            template_quote: None,
            triple_quoted_strings: false,
            raw_strings: false,
            lifetimes: false,
            attribute_prefixes: Vec::new(),
            decorators: false,
            headings: false,
            markdown_inline: false,
            string_interpolation: false,
            key_value_pairs: false,
            table_headers: false,
            markup_tags: false,
            operators: "+-*/%=<>!&|^~?:".to_owned(),
            indent: IndentConfig::default(),
            brackets: BracketPair::DEFAULTS.to_vec(),
            auto_close_quotes: vec!['"', '\''],
        }
    }
}

impl LanguageConfig {
    /// Apakah kata ini kata kunci bahasa.
    pub fn is_keyword(&self, word: &str) -> bool {
        self.keywords.iter().any(|keyword| keyword == word)
    }

    /// Apakah kata ini kata kunci kontrol alur.
    pub fn is_control_keyword(&self, word: &str) -> bool {
        self.control_keywords.iter().any(|keyword| keyword == word)
    }

    /// Apakah kata ini konstanta bawaan.
    pub fn is_constant(&self, word: &str) -> bool {
        self.constants.iter().any(|constant| constant == word)
    }

    /// Apakah kata ini tipe bawaan.
    pub fn is_builtin_type(&self, word: &str) -> bool {
        self.builtin_types.iter().any(|name| name == word)
    }

    /// Karakter penutup untuk bracket pembuka, bila terdaftar.
    pub fn closing_bracket(&self, open: char) -> Option<char> {
        self.brackets
            .iter()
            .find(|pair| pair.open == open)
            .map(|pair| pair.close)
    }

    /// Karakter pembuka untuk bracket penutup, bila terdaftar.
    pub fn opening_bracket(&self, close: char) -> Option<char> {
        self.brackets
            .iter()
            .find(|pair| pair.close == close)
            .map(|pair| pair.open)
    }

    /// Awalan komentar baris pertama, untuk perintah toggle comment.
    pub fn line_comment(&self) -> Option<&str> {
        self.line_comments.first().map(String::as_str)
    }
}

/// Ujung rentang yang ditelan aturan awalan custom.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleEnd {
    /// Sampai akhir baris.
    LineEnd,
    /// Sampai spasi pertama.
    Whitespace,
    /// Sampai akhir kata (identifier) berikutnya.
    WordEnd,
}

/// Aturan tokenizer custom yang didaftarkan pengguna bersama bahasa.
///
/// Aturan diperiksa sebelum aturan generik pada posisi yang sama,
/// menurut urutan pendaftaran.
#[derive(Clone)]
pub enum TokenRule {
    /// Sekumpulan kata utuh yang diberi capture tertentu.
    Words {
        /// Kata-kata yang dicocokkan sebagai kata utuh.
        words: Vec<String>,
        /// Capture untuk kata yang cocok.
        capture: CaptureName,
    },
    /// Awalan tetap yang menelan teks sampai ujung tertentu.
    Prefix {
        /// Awalan yang dicocokkan persis.
        prefix: String,
        /// Seberapa jauh rentang ditelan.
        until: RuleEnd,
        /// Capture untuk rentang yang cocok.
        capture: CaptureName,
    },
    /// Rentang di antara dua penanda tetap, termasuk penandanya.
    Delimited {
        /// Penanda pembuka.
        start: String,
        /// Penanda penutup.
        end: String,
        /// Capture untuk rentang yang cocok.
        capture: CaptureName,
    },
    /// Pencocok bebas: menerima sisa teks pada posisi kini dan
    /// mengembalikan panjang byte yang cocok, atau `None`.
    Matcher {
        /// Fungsi pencocok.
        matcher: fn(&str) -> Option<usize>,
        /// Capture untuk rentang yang cocok.
        capture: CaptureName,
    },
}

impl fmt::Debug for TokenRule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Words { words, capture } => f
                .debug_struct("Words")
                .field("words", words)
                .field("capture", capture)
                .finish(),
            Self::Prefix {
                prefix,
                until,
                capture,
            } => f
                .debug_struct("Prefix")
                .field("prefix", prefix)
                .field("until", until)
                .field("capture", capture)
                .finish(),
            Self::Delimited {
                start,
                end,
                capture,
            } => f
                .debug_struct("Delimited")
                .field("start", start)
                .field("end", end)
                .field("capture", capture)
                .finish(),
            Self::Matcher { capture, .. } => f
                .debug_struct("Matcher")
                .field("capture", capture)
                .finish_non_exhaustive(),
        }
    }
}

impl TokenRule {
    /// Aturan kata utuh untuk sekumpulan kata.
    pub fn words(
        words: impl IntoIterator<Item = impl Into<String>>,
        capture: impl Into<CaptureName>,
    ) -> Self {
        Self::Words {
            words: words.into_iter().map(Into::into).collect(),
            capture: capture.into(),
        }
    }

    /// Aturan awalan yang menelan sampai akhir baris.
    pub fn line_prefix(prefix: impl Into<String>, capture: impl Into<CaptureName>) -> Self {
        Self::Prefix {
            prefix: prefix.into(),
            until: RuleEnd::LineEnd,
            capture: capture.into(),
        }
    }

    /// Aturan rentang berpenanda tetap.
    pub fn delimited(
        start: impl Into<String>,
        end: impl Into<String>,
        capture: impl Into<CaptureName>,
    ) -> Self {
        Self::Delimited {
            start: start.into(),
            end: end.into(),
            capture: capture.into(),
        }
    }

    /// Aturan pencocok bebas.
    pub fn matcher(matcher: fn(&str) -> Option<usize>, capture: impl Into<CaptureName>) -> Self {
        Self::Matcher {
            matcher,
            capture: capture.into(),
        }
    }

    /// Capture aturan ini.
    pub fn capture(&self) -> &CaptureName {
        match self {
            Self::Words { capture, .. }
            | Self::Prefix { capture, .. }
            | Self::Delimited { capture, .. }
            | Self::Matcher { capture, .. } => capture,
        }
    }
}

/// Aturan bahasa bersarang (injection) di dalam bahasa induk.
///
/// Contohnya pagar kode Markdown dan blok `<script>` HTML: isi di
/// antara penanda di-highlight memakai definisi bahasa lain yang
/// terdaftar di registry yang sama.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InjectionRule {
    /// Pagar kode Markdown: baris pembuka berisi tiga backtick atau
    /// lebih diikuti nama bahasa, ditutup pagar yang sama. Nama bahasa
    /// pada pagar menentukan bahasa isi; pagar tanpa nama dibiarkan
    /// sebagai teks kode biasa.
    MarkdownFence,
    /// Isi di antara dua penanda tetap selalu berbahasa tertentu,
    /// misalnya `<script>` dan `</script>` berisi JavaScript.
    Delimited {
        /// Penanda pembuka, tidak ikut di-highlight sebagai isi.
        start: String,
        /// Penanda penutup, tidak ikut di-highlight sebagai isi.
        end: String,
        /// Bahasa isi di antara penanda.
        language: LanguageId,
    },
}

impl InjectionRule {
    /// Aturan injection berpenanda tetap untuk satu bahasa isi.
    pub fn delimited(
        start: impl Into<String>,
        end: impl Into<String>,
        language: impl Into<LanguageId>,
    ) -> Self {
        Self::Delimited {
            start: start.into(),
            end: end.into(),
            language: language.into(),
        }
    }
}

/// Pabrik grammar tree-sitter yang dimuat malas: fungsi ini baru
/// dipanggil saat bahasa pertama kali di-highlight, bukan saat
/// didaftarkan.
#[cfg(feature = "tree-sitter")]
pub type GrammarFactory = Arc<dyn Fn() -> tree_sitter::Language + Send + Sync>;

/// Definisi satu bahasa terdaftar.
///
/// Bahasa adalah data: identitas, nama tampilan, ekstensi berkas,
/// konfigurasi leksikal, aturan tokenizer custom, query highlights
/// tree-sitter, grammar opsional, dan aturan injection. Editor tidak
/// bercabang per bahasa; ia membaca definisi ini dari registry.
pub struct LanguageDefinition {
    id: LanguageId,
    name: String,
    extensions: Vec<String>,
    file_names: Vec<String>,
    aliases: Vec<String>,
    config: LanguageConfig,
    rules: Vec<TokenRule>,
    injections: Vec<InjectionRule>,
    highlights_query: Option<String>,
    #[cfg(feature = "tree-sitter")]
    grammar: Option<GrammarFactory>,
    #[cfg(feature = "tree-sitter")]
    grammar_cache: std::sync::OnceLock<Option<tree_sitter::Language>>,
    #[cfg(feature = "tree-sitter")]
    query_cache: std::sync::OnceLock<Option<tree_sitter::Query>>,
}

impl fmt::Debug for LanguageDefinition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LanguageDefinition")
            .field("id", &self.id)
            .field("name", &self.name)
            .field("extensions", &self.extensions)
            .field("has_grammar", &self.has_grammar())
            .finish_non_exhaustive()
    }
}

impl LanguageDefinition {
    /// Memulai definisi bahasa baru dengan identitas dan nama tampilan.
    pub fn new(id: impl Into<LanguageId>, name: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            extensions: Vec::new(),
            file_names: Vec::new(),
            aliases: Vec::new(),
            config: LanguageConfig::default(),
            rules: Vec::new(),
            injections: Vec::new(),
            highlights_query: None,
            #[cfg(feature = "tree-sitter")]
            grammar: None,
            #[cfg(feature = "tree-sitter")]
            grammar_cache: std::sync::OnceLock::new(),
            #[cfg(feature = "tree-sitter")]
            query_cache: std::sync::OnceLock::new(),
        }
    }

    /// Identitas bahasa.
    pub fn id(&self) -> &LanguageId {
        &self.id
    }

    /// Nama tampilan bahasa.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Ekstensi berkas tanpa titik, huruf kecil.
    pub fn extensions(&self) -> &[String] {
        &self.extensions
    }

    /// Nama berkas persis yang dikenali, misalnya `Cargo.toml`.
    pub fn file_names(&self) -> &[String] {
        &self.file_names
    }

    /// Alias nama bahasa, misalnya `rs` untuk Rust atau `md` untuk
    /// Markdown; dipakai pagar kode dan pencarian nama.
    pub fn aliases(&self) -> &[String] {
        &self.aliases
    }

    /// Konfigurasi leksikal bahasa.
    pub fn config(&self) -> &LanguageConfig {
        &self.config
    }

    /// Aturan tokenizer custom bahasa.
    pub fn rules(&self) -> &[TokenRule] {
        &self.rules
    }

    /// Aturan injection bahasa bersarang.
    pub fn injections(&self) -> &[InjectionRule] {
        &self.injections
    }

    /// Query highlights tree-sitter bahasa, bila ada.
    pub fn highlights_query(&self) -> Option<&str> {
        self.highlights_query.as_deref()
    }

    /// Apakah definisi ini membawa grammar tree-sitter.
    pub fn has_grammar(&self) -> bool {
        #[cfg(feature = "tree-sitter")]
        {
            self.grammar.is_some()
        }
        #[cfg(not(feature = "tree-sitter"))]
        {
            false
        }
    }

    /// Menambah ekstensi berkas yang dikenali (tanpa titik).
    pub fn with_extensions(
        mut self,
        extensions: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.extensions.extend(
            extensions
                .into_iter()
                .map(|extension| {
                    extension
                        .into()
                        .trim()
                        .trim_start_matches('.')
                        .to_ascii_lowercase()
                })
                .filter(|extension| !extension.is_empty()),
        );
        self
    }

    /// Menambah nama berkas persis yang dikenali.
    pub fn with_file_names(
        mut self,
        file_names: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.file_names.extend(
            file_names
                .into_iter()
                .map(Into::into)
                .filter(|name| !name.is_empty()),
        );
        self
    }

    /// Menambah alias nama bahasa.
    pub fn with_aliases(mut self, aliases: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.aliases.extend(
            aliases
                .into_iter()
                .map(|alias| alias.into().trim().to_ascii_lowercase())
                .filter(|alias| !alias.is_empty()),
        );
        self
    }

    /// Mengganti konfigurasi leksikal bahasa.
    pub fn with_config(mut self, config: LanguageConfig) -> Self {
        self.config = config;
        self
    }

    /// Mengubah konfigurasi leksikal lewat closure builder.
    pub fn configure(mut self, edit: impl FnOnce(&mut LanguageConfig)) -> Self {
        edit(&mut self.config);
        self
    }

    /// Menambah satu aturan tokenizer custom.
    pub fn with_rule(mut self, rule: TokenRule) -> Self {
        self.rules.push(rule);
        self
    }

    /// Menambah aturan tokenizer custom.
    pub fn with_rules(mut self, rules: impl IntoIterator<Item = TokenRule>) -> Self {
        self.rules.extend(rules);
        self
    }

    /// Menambah satu aturan injection bahasa bersarang.
    pub fn with_injection(mut self, rule: InjectionRule) -> Self {
        self.injections.push(rule);
        self
    }

    /// Menetapkan query highlights tree-sitter bahasa.
    ///
    /// Nama capture pada query dipetakan ke token tema Hutan dan bisa
    /// ditimpa pengguna per capture.
    pub fn with_highlights_query(mut self, query: impl Into<String>) -> Self {
        self.highlights_query = Some(query.into());
        self
    }

    /// Menetapkan grammar tree-sitter bahasa sebagai pabrik malas.
    ///
    /// Pabrik baru dipanggil pada highlight pertama; mendaftarkan
    /// bahasa tidak memuat grammar apa pun.
    #[cfg(feature = "tree-sitter")]
    pub fn with_grammar(
        mut self,
        factory: impl Fn() -> tree_sitter::Language + Send + Sync + 'static,
    ) -> Self {
        self.grammar = Some(Arc::new(factory));
        self
    }

    /// Menghapus delimiter kosong dari konfigurasi, aturan, dan injection
    /// agar tidak memicu panic/underflow atau loop tak terbatas.
    pub(crate) fn sanitize_delimiters(&mut self) {
        self.config
            .line_comments
            .retain(|prefix| !prefix.is_empty());
        self.config
            .block_comments
            .retain(|block| !block.start.is_empty() && !block.end.is_empty());
        self.config
            .attribute_prefixes
            .retain(|prefix| !prefix.is_empty());
        self.rules.retain(|rule| match rule {
            TokenRule::Prefix { prefix, .. } => !prefix.is_empty(),
            TokenRule::Delimited { start, end, .. } => !start.is_empty() && !end.is_empty(),
            TokenRule::Words { .. } | TokenRule::Matcher { .. } => true,
        });
        self.injections.retain(|rule| match rule {
            InjectionRule::Delimited { start, end, .. } => !start.is_empty() && !end.is_empty(),
            InjectionRule::MarkdownFence => true,
        });
    }

    /// Grammar tree-sitter bahasa, dimuat pada panggilan pertama.
    #[cfg(feature = "tree-sitter")]
    pub(crate) fn grammar(&self) -> Option<tree_sitter::Language> {
        self.grammar_cache
            .get_or_init(|| self.grammar.as_ref().map(|factory| factory()))
            .clone()
    }

    /// Query highlights terkompilasi, dimuat pada panggilan pertama.
    /// `None` bila bahasa tanpa grammar, tanpa query, atau query tidak
    /// cocok dengan grammar; pemakai jatuh ke pemetaan simpul generik.
    #[cfg(feature = "tree-sitter")]
    pub(crate) fn compiled_query(&self) -> Option<&tree_sitter::Query> {
        self.query_cache
            .get_or_init(|| {
                let grammar = self.grammar()?;
                let source = self.highlights_query.as_ref()?;
                tree_sitter::Query::new(&grammar, source).ok()
            })
            .as_ref()
    }
}
