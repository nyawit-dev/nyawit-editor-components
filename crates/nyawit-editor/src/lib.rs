//! Facade komponen editor Nyawit.
//!
//! [`EditorState`] menggabungkan buffer, multi-kursor, undo/redo
//! transaksional, highlight dari [`LanguageRegistry`], cari/ganti,
//! folding, bracket matching, diagnostik LSP, dan tema menjadi satu
//! entitas yang digerakkan oleh [`Action`]. Widget iced native
//! [`CodeEditor`] menerjemahkan input menjadi action/event,
//! menerapkan action ke state, lalu menggambar ulang dari state.
//! Bahasa adalah data terdaftar; editor tidak bercabang per bahasa.
//! Crate ini adalah library komponen, bukan aplikasi.

#![warn(missing_docs)]

use std::ops::Range;
use std::path::Path;
use std::sync::Arc;

pub mod assist;
pub mod code_editor;
pub mod find;
pub mod lsp;
pub mod minimap;
pub mod structure;
pub mod wrap;

pub use assist::{
    signature_context_for_char, ApplyEditError, CodeActionMenu, EditorInlayHint,
    SignatureHelpPopup, DEFAULT_SIGNATURE_TRIGGER_CHARS,
};
use code_editor::is_word_char;

pub use code_editor::{
    apply_scroll_delta, ensure_visible_scroll, ensure_visible_scroll_row, max_scroll_line,
    word_range_at, CodeEditor, CodeEditorEvent, CompletionKey, EditorDiagnostic,
};

pub use find::{
    expand_replacement, expand_replacement_with_regex, find_all, find_all_with_regex,
    replace_all_with_regex, FindError, FindMatch, FindQuery, FindState,
};
pub use lsp::{
    read_message, write_message, ApplyEditHandler, CodeActionTriggerKind,
    CompletionKind as LspCompletionKind, DiagnosticSeverity, InlayHintKind, InlayHintLabelPart,
    LspChangeAnnotation, LspClient, LspCodeAction, LspCommand, LspCompletionItem, LspDiagnostic,
    LspDocumentChange, LspError, LspHover, LspInlayHint, LspLocation, LspParameterInformation,
    LspPosition, LspRange, LspSignatureHelp, LspSignatureHelpContext, LspSignatureInformation,
    LspTextEdit, LspTransport, LspWorkspaceEdit, MemoryTransport, ParameterLabel,
    SignatureHelpTriggerKind, StdioTransport,
};
pub use minimap::{MinimapCache, MinimapSegment, MinimapTexture};
pub use nyawit_editor_core::{Buffer, Edit, EditError, Position, Selection, SelectionSet};
pub use nyawit_editor_highlight::{
    builtin, BlockComment, BracketPair, CaptureName, HighlightSpan, Highlighter, IndentConfig,
    Injection, InjectionRule, Language, LanguageConfig, LanguageDefinition, LanguageId,
    LanguageRegistry, RegistryError, RuleEnd, SyntaxOverrides, TokenRule, TokenStyle,
};
pub use nyawit_editor_theme::{Color, Density, Theme, TokenKind};
pub use structure::{
    compute_fold_ranges, enclosing_bracket_pairs, indent_guides, matching_bracket, sticky_headers,
    sticky_scopes, FoldKind, FoldRange, FoldState, IndentGuide, StickyScope,
};
pub use wrap::{SoftWrap, VisualLine, VisualLineMap};

/// Perintah tingkat editor yang diterapkan ke [`EditorState`].
///
/// Action adalah kosakata bersama antara keymap, menu, command palette, dan
/// widget [`CodeEditor`]: semuanya menghasilkan action yang sama.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// Geser kursor satu karakter ke kiri.
    MoveLeft {
        /// Perluas selection alih-alih memindahkannya.
        extend: bool,
    },
    /// Geser kursor satu karakter ke kanan.
    MoveRight {
        /// Perluas selection alih-alih memindahkannya.
        extend: bool,
    },
    /// Geser kursor satu baris ke atas.
    MoveUp {
        /// Perluas selection alih-alih memindahkannya.
        extend: bool,
    },
    /// Geser kursor satu baris ke bawah.
    MoveDown {
        /// Perluas selection alih-alih memindahkannya.
        extend: bool,
    },
    /// Geser kursor satu kata ke kiri.
    MoveWordLeft {
        /// Perluas selection alih-alih memindahkannya.
        extend: bool,
    },
    /// Geser kursor satu kata ke kanan.
    MoveWordRight {
        /// Perluas selection alih-alih memindahkannya.
        extend: bool,
    },
    /// Pindah ke awal baris.
    MoveLineStart {
        /// Perluas selection alih-alih memindahkannya.
        extend: bool,
    },
    /// Pindah ke akhir baris.
    MoveLineEnd {
        /// Perluas selection alih-alih memindahkannya.
        extend: bool,
    },
    /// Pindah ke awal dokumen.
    MoveDocumentStart {
        /// Perluas selection alih-alih memindahkannya.
        extend: bool,
    },
    /// Pindah ke akhir dokumen.
    MoveDocumentEnd {
        /// Perluas selection alih-alih memindahkannya.
        extend: bool,
    },
    /// Sisipkan teks, menggantikan selection bila ada.
    Insert(String),
    /// Sisipkan satu karakter, menggantikan selection bila ada.
    InsertChar(char),
    /// Hapus selection, atau satu karakter sebelum kursor.
    DeleteBackward,
    /// Hapus selection, atau satu karakter sesudah kursor.
    DeleteForward,
    /// Batalkan edit terakhir.
    Undo,
    /// Ulangi edit yang terakhir dibatalkan.
    Redo,
    /// Pilih seluruh dokumen.
    SelectAll,
    /// Pilih kata di bawah kursor.
    SelectWord,
    /// Tambah kursor di baris di atas setiap kursor.
    AddCursorAbove,
    /// Tambah kursor di baris di bawah setiap kursor.
    AddCursorBelow,
    /// Tambah kursor pada kemunculan berikutnya kata/selection aktif.
    AddNextOccurrence,
    /// Hapus semua kursor selain primer.
    RemoveSecondaryCursors,
    /// Balik lipatan wilayah yang dimulai di baris ini.
    ToggleFold {
        /// Baris kepala wilayah lipat.
        line: usize,
    },
    /// Lipat semua wilayah.
    FoldAll,
    /// Buka semua lipatan.
    UnfoldAll,
    /// Pindah ke kecocokan pencarian berikutnya (melingkar).
    FindNext,
    /// Pindah ke kecocokan pencarian sebelumnya (melingkar).
    FindPrevious,
    /// Balik komentar baris pada baris kursor memakai konfigurasi
    /// bahasa aktif.
    ToggleLineComment,
    /// Geser kursor satu halaman ke atas (PageUp).
    MovePageUp {
        /// Perluas selection alih-alih memindahkannya.
        extend: bool,
        /// Baris visual per halaman; 0 memakai
        /// [`EditorState::page_rows`] (widget mengisinya dengan
        /// kapasitas viewport sebenarnya).
        rows: usize,
    },
    /// Geser kursor satu halaman ke bawah (PageDown).
    MovePageDown {
        /// Perluas selection alih-alih memindahkannya.
        extend: bool,
        /// Baris visual per halaman; 0 memakai
        /// [`EditorState::page_rows`].
        rows: usize,
    },
    /// Hapus kata sebelum kursor (atau selection bila ada).
    DeleteWordLeft,
    /// Hapus kata sesudah kursor (atau selection bila ada).
    DeleteWordRight,
    /// Hapus baris yang disentuh selection/kursor.
    DeleteLine,
    /// Hapus dari awal baris sampai kursor (atau selection).
    DeleteToLineStart,
    /// Hapus dari kursor sampai akhir baris (atau selection);
    /// di akhir baris menghapus newline sehingga baris berikut
    /// bergabung.
    DeleteToLineEnd,
    /// Duplikat baris yang disentuh selection/kursor ke bawah;
    /// selection berpindah ke salinannya.
    DuplicateLineOrSelection,
    /// Pindah baris yang disentuh selection/kursor satu baris ke
    /// atas, selection mengikuti barisnya.
    MoveLineUp,
    /// Pindah baris yang disentuh selection/kursor satu baris ke
    /// bawah, selection mengikuti barisnya.
    MoveLineDown,
    /// Gabung baris yang disentuh selection (atau baris kursor
    /// dengan baris berikutnya) menjadi satu baris.
    JoinLines,
    /// Sisip baris baru di bawah baris kursor, kursor pindah ke
    /// baris baru mengikuti indentasi baris asal.
    InsertLineBelow,
    /// Sisip baris baru di atas baris kursor, kursor pindah ke
    /// baris baru mengikuti indentasi baris asal.
    InsertLineAbove,
    /// Indentasi baris yang disentuh selection satu tingkat;
    /// tanpa selection menyisipkan satu unit indentasi di kursor
    /// (perilaku Tab).
    IndentSelection,
    /// Kurangi indentasi baris yang disentuh selection/kursor
    /// satu tingkat (perilaku Shift+Tab).
    OutdentSelection,
    /// Balik lipatan wilayah yang memuat baris kursor.
    ToggleFoldAtCursor,
    /// Lipat wilayah yang memuat baris kursor.
    FoldAtCursor,
    /// Buka lipatan wilayah yang memuat baris kursor.
    UnfoldAtCursor,
    /// Pindah kursor ke baris berbasis nol ini (dijepit ke
    /// dokumen), ke karakter bukan spasi pertamanya. Antarmuka
    /// masukan nomor baris adalah tanggung jawab aplikasi.
    GoToLine {
        /// Baris tujuan berbasis nol.
        line: usize,
    },
    /// Lompat ke bracket pasangan bracket di dekat kursor.
    JumpToMatchingBracket {
        /// Perluas selection sampai bracket pasangan.
        extend: bool,
    },
    /// Pilih isi bracket terdalam yang memuat selection;
    /// diulang memperluas ke bracket itu sendiri lalu ke
    /// bracket luar berikutnya.
    SelectInsideBrackets,
    /// Pilih baris yang disentuh selection/kursor utuh,
    /// termasuk newline-nya.
    SelectLine,
    /// Pecah selection multi-baris menjadi satu selection per
    /// baris (multi-kursor per baris).
    SplitSelectionIntoLines,
    /// Ganti selection dengan kursor di akhir tiap baris yang
    /// disentuhnya.
    AddCursorsAtLineEnds,
    /// Tambah kursor pada offset byte ini (mis. Alt+klik).
    AddCursorAt {
        /// Offset byte kursor baru.
        offset: usize,
    },
    /// Pilih semua kemunculan kata/selection aktif sekaligus.
    SelectAllOccurrences,
}

/// Pengaturan perilaku mengetik editor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EditorSettings {
    /// Tutup otomatis pasangan bracket dan kutip saat mengetik.
    pub auto_close_brackets: bool,
    /// Indentasi otomatis saat Enter mengikuti baris dan bracket.
    pub auto_indent: bool,
}

impl Default for EditorSettings {
    fn default() -> Self {
        Self {
            auto_close_brackets: true,
            auto_indent: true,
        }
    }
}

/// Hasil menerapkan satu [`Action`], untuk keputusan menggambar ulang.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct EditorEffect {
    /// Teks berubah.
    pub text_changed: bool,
    /// Selection atau posisi kursor berubah.
    pub selection_changed: bool,
}

impl EditorEffect {
    /// Apakah ada perubahan apa pun.
    pub const fn changed(&self) -> bool {
        self.text_changed || self.selection_changed
    }
}

/// Gaya akhir baris dokumen (LF atau CRLF).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum LineEnding {
    /// Baris baru Unix (`\n`).
    #[default]
    Lf,
    /// Baris baru Windows (`\r\n`).
    Crlf,
}

impl LineEnding {
    /// Representasi string akhir baris ini (`"\n"` atau `"\r\n"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Lf => "\n",
            Self::Crlf => "\r\n",
        }
    }

    /// Panjang byte akhir baris ini (1 untuk LF, 2 untuk CRLF).
    pub const fn len_bytes(self) -> usize {
        self.as_str().len()
    }

    /// Mendeteksi akhir baris dominan dari teks dokumen.
    /// Bila jumlah CRLF lebih besar dari LF, mengembalikan [`LineEnding::Crlf`];
    /// selain itu [`LineEnding::Lf`].
    pub fn detect(text: &str) -> Self {
        let mut crlf = 0_usize;
        let mut lf = 0_usize;
        let bytes = text.as_bytes();
        for (index, &byte) in bytes.iter().enumerate() {
            if byte == b'\n' {
                if index > 0 && bytes[index - 1] == b'\r' {
                    crlf += 1;
                } else {
                    lf += 1;
                }
            }
        }
        if crlf > lf {
            Self::Crlf
        } else {
            Self::Lf
        }
    }
}

/// State editor lengkap: buffer, selection, highlight, dan tema.
#[derive(Debug, Clone)]
pub struct EditorState {
    buffer: Buffer,
    selections: SelectionSet,
    registry: Arc<LanguageRegistry>,
    language_id: LanguageId,
    theme: Theme,
    highlights: Vec<HighlightSpan>,
    highlights_dirty: bool,
    goal_columns: Vec<Option<usize>>,
    find: FindState,
    folds: FoldState,
    folds_dirty: bool,
    diagnostics: Vec<LspDiagnostic>,
    settings: EditorSettings,
    soft_wrap: SoftWrap,
    editor_columns: Option<usize>,
    page_rows: usize,
    minimap_cache: MinimapCache,
    line_ending: LineEnding,
}

impl Default for EditorState {
    fn default() -> Self {
        Self::new()
    }
}

impl EditorState {
    /// Membuat editor kosong dengan tema Hutan Malam.
    pub fn new() -> Self {
        Self::with_text("", Language::PlainText)
    }

    /// Membuat editor berisi teks untuk bahasa tertentu.
    pub fn with_text(text: &str, language: Language) -> Self {
        Self::with_registry(
            text,
            Arc::new(LanguageRegistry::with_builtins()),
            language.id(),
        )
    }

    /// Membuat editor dari teks, registry bahasa, dan identitas
    /// bahasa aktif; jalur ini yang dipakai bahasa custom.
    pub fn with_registry(
        text: &str,
        registry: Arc<LanguageRegistry>,
        language_id: LanguageId,
    ) -> Self {
        Self {
            buffer: Buffer::from_text(text),
            selections: SelectionSet::default(),
            registry,
            language_id,
            theme: Theme::hutan_malam(),
            highlights: Vec::new(),
            highlights_dirty: true,
            goal_columns: vec![None],
            find: FindState::new(),
            folds: FoldState::new(),
            folds_dirty: true,
            diagnostics: Vec::new(),
            settings: EditorSettings::default(),
            soft_wrap: SoftWrap::None,
            editor_columns: None,
            page_rows: 12,
            minimap_cache: MinimapCache::new(),
            line_ending: LineEnding::detect(text),
        }
    }

    /// Membuat editor dari teks dan path berkas untuk deteksi bahasa.
    pub fn with_text_for_path(text: &str, path: &Path) -> Self {
        Self::with_text(text, Language::from_path(path))
    }

    /// Mengganti seluruh isi dokumen dan mengosongkan riwayat.
    pub fn set_text(&mut self, text: &str) {
        self.buffer = Buffer::from_text(text);
        self.selections = SelectionSet::default();
        self.goal_columns = vec![None];
        self.highlights_dirty = true;
        self.folds_dirty = true;
        self.find.clear();
        self.diagnostics.clear();
        self.minimap_cache.invalidate();
        self.line_ending = LineEnding::detect(text);
    }

    /// Gaya akhir baris dokumen saat ini (`\n` atau `\r\n`).
    pub const fn line_ending(&self) -> LineEnding {
        self.line_ending
    }

    /// Mengatur gaya akhir baris yang dipakai operasi baris dan Enter baru.
    pub fn set_line_ending(&mut self, line_ending: LineEnding) {
        self.line_ending = line_ending;
    }

    /// Seluruh teks dokumen.
    pub fn text(&self) -> String {
        self.buffer.text()
    }

    /// Buffer di balik editor.
    pub fn buffer(&self) -> &Buffer {
        &self.buffer
    }

    /// Selection primer saat ini.
    pub fn selection(&self) -> Selection {
        self.selections.primary()
    }

    /// Semua selection (kursor) saat ini, terurut menurut posisi.
    pub fn selections(&self) -> &[Selection] {
        self.selections.selections()
    }

    /// Kumpulan selection lengkap.
    pub fn selection_set(&self) -> &SelectionSet {
        &self.selections
    }

    /// Jumlah kursor saat ini.
    pub fn cursor_count(&self) -> usize {
        self.selections.len()
    }

    fn clamp_selection(&self, selection: Selection) -> Selection {
        // Jepit ke dokumen sekaligus ke batas karakter: offset di
        // tengah karakter multi-byte membuat slice teks panik saat
        // salin/hapus berikutnya.
        let len = self.buffer.len_bytes();
        let snap = |offset: usize| self.buffer.snap_char_boundary(offset.min(len));
        Selection::new(snap(selection.anchor), snap(selection.head))
    }

    /// Mengatur selection primer dan menghapus kursor lain, dijepit
    /// ke dalam dokumen.
    pub fn set_selection(&mut self, selection: Selection) {
        let selection = self.clamp_selection(selection);
        self.selections = SelectionSet::single(selection);
        self.goal_columns = vec![None];
    }

    /// Mengganti semua selection sekaligus; yang tumpang tindih
    /// digabung dan selection pertama menjadi primer.
    pub fn set_selections(&mut self, selections: Vec<Selection>) {
        let clamped: Vec<Selection> = selections
            .into_iter()
            .map(|selection| self.clamp_selection(selection))
            .collect();
        self.selections = SelectionSet::from_selections(clamped);
        self.goal_columns = vec![None; self.selections.len()];
    }

    /// Menambah kursor kosong pada offset; kursor yang bertumpuk
    /// dengan kursor lain digabung.
    pub fn add_cursor(&mut self, offset: usize) {
        self.add_selection(Selection::cursor(offset));
    }

    /// Menambah satu selection sebagai kursor baru dan menjadikannya
    /// primer; yang tumpang tindih digabung.
    pub fn add_selection(&mut self, selection: Selection) {
        let selection = self.clamp_selection(selection);
        self.selections.add(selection);
        self.goal_columns = vec![None; self.selections.len()];
    }

    /// Menghapus kursor ke-`index`; kursor terakhir tidak bisa
    /// dihapus.
    pub fn remove_cursor(&mut self, index: usize) -> Option<Selection> {
        let removed = self.selections.remove(index)?;
        self.goal_columns = vec![None; self.selections.len()];
        Some(removed)
    }

    /// Menghapus semua kursor selain primer.
    pub fn clear_secondary_cursors(&mut self) {
        self.selections.collapse_to_primary();
        self.goal_columns = vec![None];
    }

    /// Teks yang dipilih selection primer.
    pub fn selected_text(&self) -> String {
        self.buffer
            .slice(self.selection().range())
            .unwrap_or_default()
    }

    /// Posisi baris/kolom kursor primer.
    pub fn cursor_position(&self) -> Position {
        self.buffer.byte_to_position(self.selection().head)
    }

    /// Registry bahasa editor ini.
    pub fn registry(&self) -> &Arc<LanguageRegistry> {
        &self.registry
    }

    /// Mengganti registry bahasa, misalnya sesudah mendaftarkan
    /// bahasa custom atau override capture.
    pub fn set_registry(&mut self, registry: Arc<LanguageRegistry>) {
        self.registry = registry;
        self.highlights_dirty = true;
        self.folds_dirty = true;
        self.minimap_cache.invalidate();
    }

    /// Identitas bahasa aktif di registry.
    pub fn language_id(&self) -> &LanguageId {
        &self.language_id
    }

    /// Definisi bahasa aktif, bila terdaftar.
    pub fn language_definition(&self) -> Option<&Arc<LanguageDefinition>> {
        self.registry.get(&self.language_id)
    }

    /// Konfigurasi leksikal bahasa aktif (komentar, bracket, indent).
    pub fn language_config(&self) -> Option<&LanguageConfig> {
        self.language_definition()
            .map(|definition| definition.config())
    }

    /// Bahasa bawaan dokumen; teks polos bila bahasa aktif custom.
    pub fn language(&self) -> Language {
        Language::from_id(&self.language_id).unwrap_or(Language::PlainText)
    }

    /// Mengganti bahasa dan menandai highlight kotor.
    pub fn set_language(&mut self, language: Language) {
        self.set_language_id(language.id());
    }

    /// Mengganti bahasa aktif menurut identitas registry, termasuk
    /// bahasa custom.
    pub fn set_language_id(&mut self, language_id: LanguageId) {
        self.language_id = language_id;
        self.highlights_dirty = true;
        self.folds_dirty = true;
        self.minimap_cache.invalidate();
    }

    /// Menetapkan override warna satu capture tanpa mengubah tema.
    pub fn set_capture_override(&mut self, capture: impl Into<CaptureName>, color: Color) {
        Arc::make_mut(&mut self.registry).set_capture_override(capture, color);
        self.minimap_cache.invalidate();
    }

    /// Menetapkan override gaya satu capture tanpa mengubah tema.
    pub fn set_capture_style(&mut self, capture: impl Into<CaptureName>, style: TokenStyle) {
        Arc::make_mut(&mut self.registry).set_capture_style(capture, style);
        self.minimap_cache.invalidate();
    }

    /// Warna akhir satu span: override capture, selain itu tema.
    pub fn span_color(&self, span: &HighlightSpan) -> Color {
        self.registry.resolve_color(span, &self.theme)
    }

    /// Gaya akhir satu span: override capture, selain itu tema.
    pub fn span_style(&self, span: &HighlightSpan) -> TokenStyle {
        self.registry.resolve_style(span, &self.theme)
    }

    /// Pengaturan perilaku mengetik.
    pub fn settings(&self) -> EditorSettings {
        self.settings
    }

    /// Mengganti pengaturan perilaku mengetik.
    pub fn set_settings(&mut self, settings: EditorSettings) {
        self.settings = settings;
    }

    /// Tema saat ini.
    pub fn theme(&self) -> &Theme {
        &self.theme
    }

    /// Mengganti tema.
    pub fn set_theme(&mut self, theme: Theme) {
        self.theme = theme;
        self.minimap_cache.invalidate();
    }

    /// Mode soft-wrap editor saat ini.
    pub fn soft_wrap(&self) -> SoftWrap {
        self.soft_wrap
    }

    /// Mengatur mode soft-wrap. Navigasi vertikal, Home/End, dan
    /// tambah kursor atas/bawah mengikuti baris visual sesudah ini;
    /// widget [`CodeEditor`] membaca mode yang sama dari state.
    pub fn set_soft_wrap(&mut self, soft_wrap: SoftWrap) {
        self.soft_wrap = soft_wrap;
        self.goal_columns = vec![None; self.selections.len()];
    }

    /// Lebar area teks editor dalam sel, untuk
    /// [`SoftWrap::EditorWidth`]. Host memperbaruinya saat ukuran
    /// editor berubah; widget menggambar selebar batas nyatanya,
    /// nilai ini yang dipakai navigasi di [`EditorState::apply`].
    pub fn editor_columns(&self) -> Option<usize> {
        self.editor_columns
    }

    /// Mengatur lebar area teks editor dalam sel.
    pub fn set_editor_columns(&mut self, columns: Option<usize>) {
        self.editor_columns = columns.map(|columns| columns.max(1));
    }

    /// Baris visual per halaman untuk PageUp/PageDown tanpa
    /// jumlah eksplisit. Bawaan 12; aplikasi/widget yang tahu
    /// tinggi viewport sebenarnya sebaiknya memperbaruinya agar
    /// satu halaman berarti satu layar.
    pub fn page_rows(&self) -> usize {
        self.page_rows
    }

    /// Mengatur baris visual per halaman (minimal 1).
    pub fn set_page_rows(&mut self, rows: usize) {
        self.page_rows = rows.max(1);
    }

    /// Baris kepala wilayah yang sedang dilipat menurut state,
    /// tanpa menyegarkan wilayah lipat. Widget memakainya untuk
    /// menyamakan tampilan lipatannya bila aplikasi melipat atau
    /// membuka lipatan lewat action.
    pub fn folded_lines_snapshot(&self) -> Vec<usize> {
        self.folds.folded_lines().collect()
    }

    /// Kolom putus soft-wrap yang berlaku sekarang, bila wrap aktif
    /// dan lebarnya diketahui.
    pub fn wrap_column(&self) -> Option<usize> {
        self.soft_wrap.wrap_column(self.editor_columns)
    }

    /// Peta baris visual dokumen saat ini, menghormati lipatan.
    pub fn visual_line_map(&mut self) -> VisualLineMap {
        self.refresh_folds();
        let text = self.buffer.text();
        let folds = &self.folds;
        VisualLineMap::build(&text, self.wrap_column(), |line| folds.is_hidden(line))
    }

    /// Kepala scope yang menempel (sticky scroll) untuk viewport
    /// yang dimulai di baris buffer `scroll_line`.
    pub fn sticky_headers(&mut self, scroll_line: usize, max_headers: usize) -> Vec<StickyScope> {
        self.refresh_folds();
        let text = self.buffer.text();
        let scopes = sticky_scopes(&text, self.folds.ranges());
        sticky_headers(&scopes, scroll_line, max_headers)
    }

    /// Jejak simbol (breadcrumb) di posisi kursor primer: label
    /// scope yang memuat baris kursor, terluar ke terdalam, untuk
    /// dirangkai host/chrome menjadi breadcrumb.
    pub fn symbol_breadcrumb(&mut self) -> Vec<String> {
        self.refresh_folds();
        let text = self.buffer.text();
        let line = self.cursor_position().line;
        let mut scopes: Vec<StickyScope> = sticky_scopes(&text, self.folds.ranges())
            .into_iter()
            .filter(|scope| scope.start_line <= line && line <= scope.end_line)
            .collect();
        scopes.sort_by_key(|scope| scope.depth);
        scopes.into_iter().map(|scope| scope.label).collect()
    }

    /// Tekstur minimap dokumen dari token highlight saat ini,
    /// dibangun sekali per versi buffer lalu disimpan di cache.
    pub fn minimap_texture(&mut self) -> &MinimapTexture {
        let version = self.buffer.version();
        let text_len = self.buffer.len_bytes();
        if !self.minimap_cache.is_valid(version, text_len) {
            let text = self.buffer.text();
            let highlights = self.highlights().to_vec();
            let foreground = self.theme.foreground;
            let registry = Arc::clone(&self.registry);
            let theme = self.theme.clone();
            let texture = MinimapTexture::build(&text, version, &highlights, foreground, |span| {
                registry.resolve_color(span, &theme)
            });
            self.minimap_cache
                .get_or_build(version, text_len, || texture);
        }
        self.minimap_cache
            .texture()
            .expect("tekstur minimap baru saja dibangun")
    }

    /// Span highlight saat ini, dihitung ulang bila teks atau bahasa berubah.
    pub fn highlights(&mut self) -> &[HighlightSpan] {
        if self.highlights_dirty {
            self.rehighlight();
        }
        &self.highlights
    }

    /// Menghitung ulang highlight sekarang juga.
    pub fn rehighlight(&mut self) {
        let text = self.buffer.text();
        self.highlights = self.registry.highlight(&text, &self.language_id);
        self.highlights_dirty = false;
    }

    /// State pencarian saat ini: semua kecocokan untuk highlight dan
    /// kecocokan aktif.
    pub fn find_state(&self) -> &FindState {
        &self.find
    }

    /// Mencari semua kecocokan kueri dan memilih kecocokan pertama
    /// pada atau sesudah kursor primer (melingkar). Mengembalikan
    /// jumlah kecocokan.
    pub fn search(&mut self, query: FindQuery) -> Result<usize, FindError> {
        let text = self.buffer.text();
        let from = self.selection().range().start;
        let count = self.find.search(&text, query, from)?;
        if let Some(found) = self.find.current_match().cloned() {
            self.set_selection(Selection::new(found.range.start, found.range.end));
        }
        Ok(count)
    }

    /// Mencari ulang semua kecocokan tanpa memindahkan selection,
    /// untuk menyegarkan highlight sesudah kueri atau teks berubah.
    pub fn refresh_search(&mut self, query: FindQuery) -> Result<usize, FindError> {
        let text = self.buffer.text();
        let from = self.selection().range().start;
        self.find.search(&text, query, from)
    }

    /// Pindah ke kecocokan berikutnya, melingkar; memilihnya.
    pub fn find_next(&mut self) -> Option<FindMatch> {
        let found = self.find.next_match().cloned()?;
        self.set_selection(Selection::new(found.range.start, found.range.end));
        Some(found)
    }

    /// Pindah ke kecocokan sebelumnya, melingkar; memilihnya.
    pub fn find_previous(&mut self) -> Option<FindMatch> {
        let found = self.find.previous_match().cloned()?;
        self.set_selection(Selection::new(found.range.start, found.range.end));
        Some(found)
    }

    /// Mengosongkan pencarian dan highlight kecocokannya.
    pub fn clear_find(&mut self) {
        self.find.clear();
    }

    /// Mengganti kecocokan aktif dengan teks pengganti (ekspansi
    /// `$1` pada mode regex) sebagai satu langkah undo, lalu memilih
    /// kecocokan berikutnya. `false` bila tidak ada kecocokan aktif.
    pub fn replace_current(&mut self, replacement: &str) -> Result<bool, FindError> {
        let (Some(query), Some(found)) = (
            self.find.query().cloned(),
            self.find.current_match().cloned(),
        ) else {
            return Ok(false);
        };
        let compiled = query.compile_regex()?;
        let text = self.buffer.text();
        let expanded = match &compiled {
            Some(regex) => expand_replacement_with_regex(&text, &query, regex, &found, replacement),
            None => replacement.to_owned(),
        };
        let after = Selection::cursor(found.range.start + expanded.len());
        self.commit_edits_without_find_refresh(
            vec![Edit::replace(found.range.clone(), expanded)],
            vec![after],
        );
        let next_text = self.buffer.text();
        self.find
            .search_with_regex(&next_text, query, compiled.as_ref(), after.head);
        if let Some(next) = self.find.current_match().cloned() {
            self.set_selection(Selection::new(next.range.start, next.range.end));
        }
        Ok(true)
    }

    /// Mengganti semua kecocokan sebagai satu langkah undo.
    /// Mengembalikan jumlah penggantian.
    pub fn replace_all(&mut self, replacement: &str) -> Result<usize, FindError> {
        let Some(query) = self.find.query().cloned() else {
            return Ok(0);
        };
        let Some(compiled) = query.compile_regex()? else {
            self.find.set_matches(Vec::new(), None);
            return Ok(0);
        };
        let text = self.buffer.text();
        let matches = find_all_with_regex(&text, &query, &compiled);
        if matches.is_empty() {
            self.find.set_matches(Vec::new(), None);
            return Ok(0);
        }
        let mut edits = Vec::with_capacity(matches.len());
        let mut shift: isize = 0;
        let mut last_after = 0_usize;
        for found in &matches {
            let expanded =
                expand_replacement_with_regex(&text, &query, &compiled, found, replacement);
            last_after = (found.range.start as isize + shift).max(0) as usize + expanded.len();
            shift += expanded.len() as isize - (found.range.end - found.range.start) as isize;
            edits.push(Edit::replace(found.range.clone(), expanded));
        }
        let count = edits.len();
        self.commit_edits_without_find_refresh(edits, vec![Selection::cursor(last_after)]);
        let next_text = self.buffer.text();
        self.find
            .search_with_regex(&next_text, query, Some(&compiled), 0);
        Ok(count)
    }

    fn refresh_folds(&mut self) {
        if !self.folds_dirty {
            return;
        }
        let highlights = self.highlights().to_vec();
        let text = self.buffer.text();
        let (pairs, tab_size) = match self.language_config() {
            Some(config) => (config.brackets.clone(), config.indent.size),
            None => (BracketPair::DEFAULTS.to_vec(), 4),
        };
        self.folds.refresh(&text, &pairs, tab_size, &highlights);
        self.folds_dirty = false;
    }

    /// Keadaan folding dokumen, diperbarui dari teks terbaru.
    pub fn fold_state(&mut self) -> &FoldState {
        self.refresh_folds();
        &self.folds
    }

    /// Membalik lipatan wilayah di baris ini.
    pub fn toggle_fold(&mut self, line: usize) -> Option<bool> {
        self.refresh_folds();
        self.folds.toggle(line)
    }

    /// Melipat semua wilayah.
    pub fn fold_all(&mut self) {
        self.refresh_folds();
        self.folds.fold_all();
    }

    /// Membuka semua lipatan.
    pub fn unfold_all(&mut self) {
        self.refresh_folds();
        self.folds.unfold_all();
    }

    /// Baris yang terlihat menurut lipatan saat ini.
    pub fn visible_lines(&mut self) -> Vec<usize> {
        let total = self.buffer.line_count();
        self.refresh_folds();
        self.folds.visible_lines(total)
    }

    /// Indent guides dokumen untuk digambar widget editor.
    pub fn indent_guides(&self) -> Vec<IndentGuide> {
        let text = self.buffer.text();
        let size = self
            .language_config()
            .map_or(4, |config| config.indent.size);
        indent_guides(&text, size, size, Some(self.cursor_position().line))
    }

    /// Pasangan bracket untuk bracket di dekat kursor primer.
    pub fn matching_bracket(&mut self) -> Option<(Range<usize>, Range<usize>)> {
        let highlights = self.highlights().to_vec();
        let text = self.buffer.text();
        let pairs = self.language_config().map_or_else(
            || BracketPair::DEFAULTS.to_vec(),
            |config| config.brackets.clone(),
        );
        matching_bracket(&text, self.selection().head, &pairs, &highlights)
    }

    /// Diagnostik LSP yang sedang ditampilkan editor.
    pub fn diagnostics(&self) -> &[LspDiagnostic] {
        &self.diagnostics
    }

    /// Mengganti diagnostik inline editor, misalnya dari
    /// `publishDiagnostics` klien LSP.
    pub fn set_diagnostics(&mut self, diagnostics: Vec<LspDiagnostic>) {
        self.diagnostics = diagnostics;
    }

    /// Mengubah offset byte dokumen menjadi posisi LSP (satuan
    /// UTF-16).
    pub fn byte_to_lsp_position(&self, offset: usize) -> LspPosition {
        // Offset di tengah karakter multibyte dijepit ke awal
        // karakternya; dulu slice gagal dan kolomnya menjadi 0.
        let offset = self.buffer.snap_char_boundary(offset);
        let position = self.buffer.byte_to_position(offset);
        let line_start = self
            .buffer
            .line_range(position.line)
            .map_or(0, |range| range.start);
        let line_text = self.buffer.line_text(position.line).unwrap_or_default();
        let rel_end = offset.saturating_sub(line_start).min(line_text.len());
        let mut safe_end = rel_end;
        while safe_end > 0 && !line_text.is_char_boundary(safe_end) {
            safe_end -= 1;
        }
        LspPosition::new(
            position.line as u32,
            line_text[..safe_end]
                .chars()
                .map(char::len_utf16)
                .sum::<usize>() as u32,
        )
    }

    /// Mengubah posisi LSP menjadi offset byte dokumen, dijepit ke
    /// dalam barisnya.
    pub fn lsp_position_to_byte(&self, position: LspPosition) -> usize {
        let line = (position.line as usize).min(self.buffer.line_count().saturating_sub(1));
        let Some(range) = self.buffer.line_range(line) else {
            return 0;
        };
        let Some(line_text) = self.buffer.line_text(line) else {
            return range.start;
        };
        let mut units = 0_usize;
        for (index, ch) in line_text.char_indices() {
            if units >= position.character as usize {
                return range.start + index;
            }
            units += ch.len_utf16();
        }
        range.end
    }

    /// Range byte satu diagnostik di dokumen ini.
    pub fn diagnostic_byte_range(&self, diagnostic: &LspDiagnostic) -> Range<usize> {
        self.lsp_position_to_byte(diagnostic.range.start)
            ..self.lsp_position_to_byte(diagnostic.range.end)
    }

    /// Apakah ada edit yang bisa di-undo.
    pub fn can_undo(&self) -> bool {
        self.buffer.can_undo()
    }

    /// Apakah ada edit yang bisa di-redo.
    pub fn can_redo(&self) -> bool {
        self.buffer.can_redo()
    }

    /// Menerapkan satu action dan melaporkan apa yang berubah.
    ///
    /// Gerakan dan edit berlaku untuk semua kursor sekaligus; edit
    /// multi-kursor adalah satu langkah undo.
    pub fn apply(&mut self, action: Action) -> EditorEffect {
        let selections_before = self.selections.clone();
        let version_before = self.buffer.version();
        let is_vertical = matches!(
            action,
            Action::MoveUp { .. }
                | Action::MoveDown { .. }
                | Action::MovePageUp { .. }
                | Action::MovePageDown { .. }
        );
        match action {
            Action::MoveLeft { extend } => self.move_horizontal(-1, extend),
            Action::MoveRight { extend } => self.move_horizontal(1, extend),
            Action::MoveUp { extend } => self.move_vertical_rows(-1, extend),
            Action::MoveDown { extend } => self.move_vertical_rows(1, extend),
            Action::MoveWordLeft { extend } => {
                let text = self.buffer.text();
                self.move_each(extend, |_, selection| {
                    Self::word_boundary_before_in(&text, selection.head)
                });
            }
            Action::MoveWordRight { extend } => {
                let text = self.buffer.text();
                self.move_each(extend, |_, selection| {
                    Self::word_boundary_after_in(&text, selection.head)
                });
            }
            Action::MoveLineStart { extend } => {
                // Smart-home: dengan soft-wrap, Home pertama
                // berhenti di awal baris visual; berikutnya ke
                // karakter bukan spasi pertama baris buffer; sekali
                // lagi ke kolom nol. Tanpa wrap dua langkah
                // terakhir yang berlaku.
                let map = self.wrap_column().map(|_| self.visual_line_map());
                let text = self.buffer.text();
                self.move_each(extend, |state, selection| {
                    if let Some(map) = &map {
                        if let Some(visual) = map
                            .row_for_offset(selection.head)
                            .and_then(|row| map.row(row))
                        {
                            if visual.is_continuation() && selection.head != visual.range.start {
                                return visual.range.start;
                            }
                        }
                    }
                    let line = state.buffer.byte_to_position(selection.head).line;
                    let Some(range) = state.buffer.line_range(line) else {
                        return selection.head;
                    };
                    let line_text = &text[range.clone()];
                    let indent = line_text.len() - line_text.trim_start().len();
                    if indent == line_text.len() {
                        return range.start;
                    }
                    let first_non_ws = range.start + indent;
                    if selection.head == first_non_ws {
                        range.start
                    } else {
                        first_non_ws
                    }
                });
            }
            Action::MoveLineEnd { extend } => {
                let map = self.wrap_column().map(|_| self.visual_line_map());
                self.move_each(extend, |state, selection| match &map {
                    Some(map) => map
                        .row_for_offset(selection.head)
                        .and_then(|row| map.row(row))
                        .map_or(selection.head, |row| row.range.end),
                    None => {
                        let line = state.buffer.byte_to_position(selection.head).line;
                        state.buffer.line_range(line).map_or(0, |range| range.end)
                    }
                });
            }
            Action::MoveDocumentStart { extend } => self.move_each(extend, |_, _| 0),
            Action::MoveDocumentEnd { extend } => {
                let target = self.buffer.len_bytes();
                self.move_each(extend, |_, _| target);
            }
            Action::Insert(text) => self.insert_text(&text),
            Action::InsertChar(ch) => {
                let mut buffer = [0_u8; 4];
                self.insert_text(ch.encode_utf8(&mut buffer));
            }
            Action::DeleteBackward => self.delete_backward(),
            Action::DeleteForward => self.delete_forward(),
            Action::Undo => {
                if let Some(transaction) = self.buffer.undo() {
                    self.restore_selections(
                        &transaction.selections_before,
                        transaction.selection_before,
                    );
                    self.mark_text_changed();
                }
            }
            Action::Redo => {
                if let Some(transaction) = self.buffer.redo() {
                    self.restore_selections(
                        &transaction.selections_after,
                        transaction.selection_after,
                    );
                    self.mark_text_changed();
                }
            }
            Action::SelectAll => {
                self.set_selection(Selection::new(0, self.buffer.len_bytes()));
            }
            Action::SelectWord => {
                let text = self.buffer.text();
                let primary_index = self.selections.primary_index();
                let selections: Vec<Selection> = self
                    .selections
                    .selections()
                    .iter()
                    .map(|selection| {
                        let (start, end) = word_range_at(&text, selection.head);
                        if start < end {
                            Selection::new(start, end)
                        } else {
                            *selection
                        }
                    })
                    .collect();
                self.set_selections_preserving_primary(selections, primary_index);
            }
            Action::AddCursorAbove => self.add_cursors_vertical(-1),
            Action::AddCursorBelow => self.add_cursors_vertical(1),
            Action::AddNextOccurrence => self.add_next_occurrence(),
            Action::RemoveSecondaryCursors => self.clear_secondary_cursors(),
            Action::ToggleFold { line } => {
                self.toggle_fold(line);
            }
            Action::FoldAll => self.fold_all(),
            Action::UnfoldAll => self.unfold_all(),
            Action::FindNext => {
                self.find_next();
            }
            Action::FindPrevious => {
                self.find_previous();
            }
            Action::ToggleLineComment => self.toggle_line_comment(),
            Action::MovePageUp { extend, rows } => {
                let rows = if rows == 0 { self.page_rows } else { rows };
                self.move_vertical_rows(-(rows as isize), extend);
            }
            Action::MovePageDown { extend, rows } => {
                let rows = if rows == 0 { self.page_rows } else { rows };
                self.move_vertical_rows(rows as isize, extend);
            }
            Action::DeleteWordLeft => self.delete_word(-1),
            Action::DeleteWordRight => self.delete_word(1),
            Action::DeleteLine => self.delete_line(),
            Action::DeleteToLineStart => self.delete_to_line_edge(false),
            Action::DeleteToLineEnd => self.delete_to_line_edge(true),
            Action::DuplicateLineOrSelection => self.duplicate_lines(),
            Action::MoveLineUp => self.move_lines(-1),
            Action::MoveLineDown => self.move_lines(1),
            Action::JoinLines => self.join_lines(),
            Action::InsertLineBelow => self.insert_line(true),
            Action::InsertLineAbove => self.insert_line(false),
            Action::IndentSelection => self.indent_selection(false),
            Action::OutdentSelection => self.indent_selection(true),
            Action::ToggleFoldAtCursor => self.fold_at_cursor(None),
            Action::FoldAtCursor => self.fold_at_cursor(Some(true)),
            Action::UnfoldAtCursor => self.fold_at_cursor(Some(false)),
            Action::GoToLine { line } => self.go_to_line(line),
            Action::JumpToMatchingBracket { extend } => {
                self.jump_to_matching_bracket(extend);
            }
            Action::SelectInsideBrackets => self.select_inside_brackets(),
            Action::SelectLine => self.select_line(),
            Action::SplitSelectionIntoLines => self.split_selection_into_lines(),
            Action::AddCursorsAtLineEnds => self.add_cursors_at_line_ends(),
            Action::AddCursorAt { offset } => self.add_cursor(offset),
            Action::SelectAllOccurrences => self.select_all_occurrences(),
        }
        if !is_vertical {
            self.goal_columns = vec![None; self.selections.len()];
        }
        EditorEffect {
            text_changed: self.buffer.version() != version_before,
            selection_changed: self.selections != selections_before,
        }
    }

    fn mark_text_changed(&mut self) {
        self.highlights_dirty = true;
        self.folds_dirty = true;
        self.minimap_cache.invalidate();
        self.refresh_find_after_edit();
    }

    fn refresh_find_after_edit(&mut self) {
        if let Some(query) = self.find.query().cloned() {
            let current = self.find.current_index();
            let text = self.buffer.text();
            if let Ok(matches) = find_all(&text, &query) {
                self.find.set_matches(matches, current);
            }
        }
    }

    fn restore_selections(&mut self, selections: &[Selection], primary: Option<Selection>) {
        if !selections.is_empty() {
            self.set_selections(selections.to_vec());
        } else if let Some(selection) = primary {
            self.set_selection(selection);
        }
    }

    fn set_selections_preserving_primary(
        &mut self,
        selections: Vec<Selection>,
        primary_index: usize,
    ) {
        if selections.is_empty() {
            self.set_selection(Selection::default());
            return;
        }
        let target_index = primary_index.min(selections.len() - 1);
        let mut tagged: Vec<(usize, Selection)> = selections
            .into_iter()
            .enumerate()
            .map(|(index, selection)| (index, self.clamp_selection(selection)))
            .collect();
        tagged.sort_by(|(_, a), (_, b)| {
            a.range()
                .start
                .cmp(&b.range().start)
                .then_with(|| a.range().end.cmp(&b.range().end))
        });
        let mut merged: Vec<Selection> = Vec::with_capacity(tagged.len());
        let mut new_primary = 0_usize;
        for (orig_index, selection) in tagged {
            let merged_index = if let Some(last) = merged.last_mut() {
                let last_range = last.range();
                let range = selection.range();
                if range.start <= last_range.end {
                    let start = last_range.start.min(range.start);
                    let end = last_range.end.max(range.end);
                    *last = if last.is_reversed() || selection.is_reversed() {
                        Selection::new(end, start)
                    } else {
                        Selection::new(start, end)
                    };
                    merged.len() - 1
                } else {
                    merged.push(selection);
                    merged.len() - 1
                }
            } else {
                merged.push(selection);
                0
            };
            if orig_index == target_index {
                new_primary = merged_index;
            }
        }
        self.selections = SelectionSet::from_selections(merged);
        self.selections.set_primary_index(new_primary);
        self.goal_columns = vec![None; self.selections.len()];
    }

    fn move_each(&mut self, extend: bool, target: impl Fn(&Self, Selection) -> usize) {
        let primary_index = self.selections.primary_index();
        let selections: Vec<Selection> = self
            .selections
            .selections()
            .iter()
            .map(|selection| {
                let target = target(self, *selection);
                if extend {
                    selection.extend_to(target)
                } else {
                    Selection::cursor(target)
                }
            })
            .collect();
        self.set_selections_preserving_primary(selections, primary_index);
    }

    fn move_horizontal(&mut self, direction: i32, extend: bool) {
        let primary_index = self.selections.primary_index();
        let selections: Vec<Selection> = self
            .selections
            .selections()
            .iter()
            .map(|selection| {
                if !extend && !selection.is_empty() {
                    return if direction < 0 {
                        selection.collapsed_to_start()
                    } else {
                        selection.collapsed_to_end()
                    };
                }
                let target = if direction < 0 {
                    self.buffer.prev_char_boundary(selection.head)
                } else {
                    self.buffer.next_char_boundary(selection.head)
                };
                if extend {
                    selection.extend_to(target)
                } else {
                    Selection::cursor(target)
                }
            })
            .collect();
        self.set_selections_preserving_primary(selections, primary_index);
    }

    fn move_vertical_rows(&mut self, direction: isize, extend: bool) {
        // Gerak vertikal selalu di atas peta baris visual: dengan
        // soft-wrap turun masuk ke baris lanjutan dulu, dan baris
        // yang disembunyikan lipatan selalu dilewati. Kolom tujuan
        // adalah kolom tampilan, bukan kolom byte.
        if self.goal_columns.len() != self.selections.len() {
            self.goal_columns = vec![None; self.selections.len()];
        }
        let primary_index = self.selections.primary_index();
        let map = self.visual_line_map();
        let text = self.buffer.text();
        let mut tagged: Vec<(usize, Selection, Option<usize>)> =
            Vec::with_capacity(self.selections.len());
        for (index, selection) in self.selections.selections().iter().enumerate() {
            let (target, goal) =
                map.move_vertical(&text, selection.head, direction, self.goal_columns[index]);
            let next = if extend {
                selection.extend_to(target)
            } else {
                Selection::cursor(target)
            };
            tagged.push((index, self.clamp_selection(next), Some(goal)));
        }
        tagged.sort_by(|(_, a, _), (_, b, _)| {
            a.range()
                .start
                .cmp(&b.range().start)
                .then_with(|| a.range().end.cmp(&b.range().end))
        });
        let target_index = primary_index.min(tagged.len().saturating_sub(1));
        let mut merged: Vec<Selection> = Vec::with_capacity(tagged.len());
        let mut merged_goals: Vec<Option<usize>> = Vec::with_capacity(tagged.len());
        let mut new_primary = 0_usize;
        for (orig_index, selection, goal) in tagged {
            let merged_index = if let Some(last) = merged.last_mut() {
                let last_range = last.range();
                let range = selection.range();
                if range.start <= last_range.end {
                    let start = last_range.start.min(range.start);
                    let end = last_range.end.max(range.end);
                    *last = if last.is_reversed() || selection.is_reversed() {
                        Selection::new(end, start)
                    } else {
                        Selection::new(start, end)
                    };
                    let idx = merged.len() - 1;
                    if orig_index == target_index {
                        merged_goals[idx] = goal;
                    }
                    idx
                } else {
                    merged.push(selection);
                    merged_goals.push(goal);
                    merged.len() - 1
                }
            } else {
                merged.push(selection);
                merged_goals.push(goal);
                0
            };
            if orig_index == target_index {
                new_primary = merged_index;
            }
        }
        self.selections = SelectionSet::from_selections(merged);
        self.selections.set_primary_index(new_primary);
        self.goal_columns = merged_goals;
    }

    fn add_cursors_vertical(&mut self, direction: i32) {
        let map = self.visual_line_map();
        let text = self.buffer.text();
        let mut selections = self.selections.selections().to_vec();
        for selection in self.selections.selections() {
            let Some(row) = map.row_for_offset(selection.head) else {
                continue;
            };
            let target_row = row as isize + direction as isize;
            if target_row < 0 || target_row >= map.row_count() as isize {
                continue;
            }
            let (target, _) = map.move_vertical(&text, selection.head, direction as isize, None);
            selections.push(Selection::cursor(target));
        }
        self.set_selections(selections);
    }

    fn add_next_occurrence(&mut self) {
        let primary = self.selection();
        let text = self.buffer.text();
        if primary.is_empty() {
            let (start, end) = word_range_at(&text, primary.head);
            if start < end {
                self.set_selection(Selection::new(start, end));
            }
            return;
        }
        let primary_range = primary.range();
        let needle = &text[primary_range.clone()];
        if needle.is_empty() {
            return;
        }
        let is_whole_word_at = |range: &Range<usize>| {
            let left_ok = text[..range.start]
                .chars()
                .next_back()
                .is_none_or(|ch| !is_word_char(ch));
            let right_ok = text[range.end..]
                .chars()
                .next()
                .is_none_or(|ch| !is_word_char(ch));
            left_ok && right_ok
        };
        let require_word_boundary =
            needle.chars().all(is_word_char) && is_whole_word_at(&primary_range);
        let already_selected = |candidate_range: &Range<usize>| {
            self.selections
                .selections()
                .iter()
                .any(|existing| existing.range() == *candidate_range)
        };
        let find_next = |from: usize, limit: usize| -> Option<Range<usize>> {
            let mut offset = from;
            while offset < limit {
                let rel = text[offset..limit].find(needle)?;
                let start = offset + rel;
                let end = start + needle.len();
                let range = start..end;
                if (!require_word_boundary || is_whole_word_at(&range)) && !already_selected(&range)
                {
                    return Some(range);
                }
                let step = text[start..].chars().next().map_or(1, char::len_utf8);
                offset = start + step;
            }
            None
        };
        if let Some(range) =
            find_next(primary_range.end, text.len()).or_else(|| find_next(0, primary_range.start))
        {
            self.add_selection(Selection::new(range.start, range.end));
        }
    }

    /// Rentang baris (awal..=akhir, inklusif) yang disentuh tiap
    /// selection, digabung bila tumpang tindih atau bersebelahan.
    /// Selection yang berakhir tepat di awal baris tidak menyentuh
    /// baris itu.
    fn selected_line_spans(&self) -> Vec<(usize, usize)> {
        let mut spans: Vec<(usize, usize)> = Vec::new();
        for selection in self.selections.selections() {
            let range = selection.range();
            let start = self.buffer.byte_to_position(range.start).line;
            let mut end = self.buffer.byte_to_position(range.end).line;
            if range.end > range.start
                && end > start
                && self
                    .buffer
                    .line_range(end)
                    .is_some_and(|line_range| range.end == line_range.start)
            {
                end -= 1;
            }
            match spans.last_mut() {
                Some(last) if start <= last.1 + 1 => {
                    last.1 = last.1.max(end);
                }
                _ => spans.push((start, end)),
            }
        }
        spans
    }

    fn delete_word(&mut self, direction: i32) {
        let text = self.buffer.text();
        let ranges: Vec<Range<usize>> = self
            .selections
            .selections()
            .iter()
            .filter_map(|selection| {
                if !selection.is_empty() {
                    return Some(selection.range());
                }
                let head = selection.head;
                if direction < 0 {
                    let start = Self::word_boundary_before_in(&text, head);
                    (start < head).then_some(start..head)
                } else {
                    let end = Self::word_boundary_after_in(&text, head);
                    (head < end).then_some(head..end)
                }
            })
            .collect();
        self.delete_ranges(ranges);
    }

    fn delete_line(&mut self) {
        let total = self.buffer.line_count();
        let ranges: Vec<Range<usize>> = self
            .selected_line_spans()
            .into_iter()
            .filter_map(|(start_line, end_line)| {
                let start = self.buffer.line_range(start_line)?.start;
                if end_line + 1 < total {
                    // Ikut line ending sesudahnya (\n atau \r\n).
                    let end = self.buffer.line_range_with_ending(end_line)?.end;
                    Some(start..end)
                } else if start_line > 0 {
                    // Baris terakhir: ikut line ending sebelumnya agar
                    // tidak menyisakan baris kosong atau sisa '\r'.
                    let prev_end = self.buffer.line_range(start_line - 1)?.end;
                    let end = self.buffer.line_range(end_line)?.end;
                    Some(prev_end..end)
                } else {
                    let end = self.buffer.line_range(end_line)?.end;
                    Some(start..end)
                }
            })
            .collect();
        self.delete_ranges(ranges);
    }

    fn delete_to_line_edge(&mut self, to_end: bool) {
        let total = self.buffer.line_count();
        let ranges: Vec<Range<usize>> = self
            .selections
            .selections()
            .iter()
            .filter_map(|selection| {
                if !selection.is_empty() {
                    return Some(selection.range());
                }
                let head = selection.head;
                let line = self.buffer.byte_to_position(head).line;
                let range = self.buffer.line_range(line)?;
                if to_end {
                    if head < range.end {
                        Some(head..range.end)
                    } else if line + 1 < total {
                        // Di akhir baris: hapus line ending (\n atau \r\n),
                        // baris berikut bergabung tanpa menyisakan '\r'.
                        let full_end = self.buffer.line_range_with_ending(line)?.end;
                        Some(head..full_end)
                    } else {
                        None
                    }
                } else {
                    (range.start < head).then_some(range.start..head)
                }
            })
            .collect();
        self.delete_ranges(ranges);
    }

    fn duplicate_lines(&mut self) {
        let text = self.buffer.text();
        let eol = self.line_ending.as_str();
        let spans = self.selected_line_spans();
        let mut edits = Vec::new();
        // (awal rentang byte, akhir rentang byte, panjang salinan)
        let mut copies: Vec<(usize, usize, usize)> = Vec::new();
        for (start_line, end_line) in spans {
            let (Some(first), Some(last)) = (
                self.buffer.line_range(start_line),
                self.buffer.line_range(end_line),
            ) else {
                continue;
            };
            let inserted = format!("{eol}{}", &text[first.start..last.end]);
            copies.push((first.start, last.end, inserted.len()));
            edits.push(Edit::insert(last.end, inserted));
        }
        if edits.is_empty() {
            return;
        }
        // Selection berpindah ke salinan barisnya; salinan dari
        // rentang sebelumnya menggeser offset berikutnya.
        let after: Vec<Selection> = self
            .selections
            .selections()
            .iter()
            .map(|selection| {
                let map = |offset: usize| {
                    let mut shift: isize = 0;
                    for (start, end, inserted_len) in &copies {
                        if offset > *end {
                            shift += *inserted_len as isize;
                        } else if offset >= *start {
                            return (offset as isize + shift + *inserted_len as isize).max(0)
                                as usize;
                        }
                    }
                    (offset as isize + shift).max(0) as usize
                };
                Selection::new(map(selection.anchor), map(selection.head))
            })
            .collect();
        self.commit_edits(edits, after);
    }

    fn move_lines(&mut self, direction: i32) {
        let text = self.buffer.text();
        let eol = self.line_ending.as_str();
        let eol_len = self.line_ending.len_bytes();
        let total = self.buffer.line_count();
        let spans = self.selected_line_spans();
        let mut edits = Vec::new();
        // (awal byte wilayah tukar, akhir byte, geser offset di
        // dalam rentang pindah, awal rentang pindah, akhir rentang
        // pindah, geser offset baris tetangga)
        let mut swaps: Vec<(usize, usize, isize, usize, usize, isize)> = Vec::new();
        for (start_line, end_line) in spans {
            let (first_line, last_line) = if direction < 0 {
                if start_line == 0 {
                    continue;
                }
                (start_line - 1, end_line)
            } else {
                if end_line + 1 >= total {
                    continue;
                }
                (start_line, end_line + 1)
            };
            let (Some(first), Some(last)) = (
                self.buffer.line_range(first_line),
                self.buffer.line_range(last_line),
            ) else {
                continue;
            };
            let mut lines: Vec<&str> = (first_line..=last_line)
                .filter_map(|line| self.buffer.line_range(line).map(|range| &text[range]))
                .collect();
            if lines.len() != last_line - first_line + 1 {
                continue;
            }
            if direction < 0 {
                lines.rotate_left(1);
            } else {
                lines.rotate_right(1);
            }
            let span_start = self
                .buffer
                .line_range(start_line)
                .map_or(first.start, |range| range.start);
            let span_end = self
                .buffer
                .line_range(end_line)
                .map_or(last.end, |range| range.end);
            let neighbour_len = if direction < 0 {
                (span_start - first.start) as isize
            } else {
                (last.end - span_end) as isize
            };
            swaps.push((
                first.start,
                last.end,
                if direction < 0 {
                    -neighbour_len
                } else {
                    neighbour_len
                },
                span_start,
                span_end,
                if direction < 0 {
                    (span_end - span_start + eol_len) as isize
                } else {
                    -((span_end - span_start + eol_len) as isize)
                },
            ));
            edits.push(Edit::replace(first.start..last.end, lines.join(eol)));
        }
        if edits.is_empty() {
            return;
        }
        let after: Vec<Selection> = self
            .selections
            .selections()
            .iter()
            .map(|selection| {
                let map = |offset: usize| {
                    let mut shift: isize = 0;
                    for (
                        region_start,
                        region_end,
                        span_shift,
                        span_start,
                        span_end,
                        neighbour_shift,
                    ) in &swaps
                    {
                        if offset > *region_end {
                            // Wilayah tukar tidak mengubah panjang
                            // total, offset sesudahnya tetap.
                            continue;
                        }
                        if offset >= *span_start && offset <= *span_end {
                            shift += span_shift;
                        } else if offset >= *region_start && offset <= *region_end {
                            shift += neighbour_shift;
                        }
                        break;
                    }
                    (offset as isize + shift).max(0) as usize
                };
                Selection::new(map(selection.anchor), map(selection.head))
            })
            .collect();
        self.commit_edits(edits, after);
    }

    fn join_lines(&mut self) {
        let text = self.buffer.text();
        let total = self.buffer.line_count();
        let mut edits = Vec::new();
        for (start_line, end_line) in self.selected_line_spans() {
            let last = if end_line > start_line {
                end_line
            } else {
                (end_line + 1).min(total.saturating_sub(1))
            };
            for line in start_line..last {
                let (Some(current), Some(next)) = (
                    self.buffer.line_range(line),
                    self.buffer.line_range(line + 1),
                ) else {
                    continue;
                };
                let current_text = &text[current.clone()];
                let next_text = &text[next.clone()];
                let next_content = next.start + (next_text.len() - next_text.trim_start().len());
                let replacement = if current_text.trim().is_empty() || next_text.trim().is_empty() {
                    ""
                } else {
                    " "
                };
                // Spasi ekor baris asal ikut dibuang agar hasil
                // gabungan tepat satu spasi pemisah.
                let current_trimmed_end = current.start + current_text.trim_end().len();
                edits.push(Edit::replace(
                    current_trimmed_end..next_content,
                    replacement,
                ));
            }
        }
        if edits.is_empty() {
            return;
        }
        let after = self.map_selections_through_edits(&edits);
        self.commit_edits(edits, after);
    }

    fn insert_line(&mut self, below: bool) {
        let text = self.buffer.text();
        let eol = self.line_ending.as_str();
        let mut lines: Vec<usize> = self
            .selections
            .selections()
            .iter()
            .map(|selection| self.buffer.byte_to_position(selection.head).line)
            .collect();
        lines.sort_unstable();
        lines.dedup();
        let mut edits = Vec::new();
        let mut cursors = Vec::new();
        let mut shift: isize = 0;
        for line in lines {
            let Some(range) = self.buffer.line_range(line) else {
                continue;
            };
            let line_text = &text[range.clone()];
            let indent = &line_text[..line_text.len() - line_text.trim_start().len()];
            if below {
                let inserted = format!("{eol}{indent}");
                cursors.push((range.end as isize + shift) as usize + inserted.len());
                shift += inserted.len() as isize;
                edits.push(Edit::insert(range.end, inserted));
            } else {
                let inserted = format!("{indent}{eol}");
                cursors.push((range.start as isize + shift) as usize + indent.len());
                shift += inserted.len() as isize;
                edits.push(Edit::insert(range.start, inserted));
            }
        }
        if edits.is_empty() {
            return;
        }
        let after: Vec<Selection> = cursors.into_iter().map(Selection::cursor).collect();
        self.commit_edits(edits, after);
    }

    fn indent_selection(&mut self, outdent: bool) {
        let unit = self
            .language_config()
            .map_or_else(|| "    ".to_owned(), |config| config.indent.unit());
        if !outdent && self.selections.selections().iter().all(Selection::is_empty) {
            // Tab tanpa selection menyisipkan unit indentasi.
            self.insert_text(&unit);
            return;
        }
        let text = self.buffer.text();
        let size = self
            .language_config()
            .map_or(4, |config| config.indent.size.max(1));
        let mut edits = Vec::new();
        for (start_line, end_line) in self.selected_line_spans() {
            for line in start_line..=end_line {
                let Some(range) = self.buffer.line_range(line) else {
                    continue;
                };
                if outdent {
                    let line_text = &text[range.clone()];
                    let remove = if line_text.starts_with('\t') {
                        1
                    } else {
                        line_text
                            .chars()
                            .take(size)
                            .take_while(|ch| *ch == ' ')
                            .count()
                    };
                    if remove > 0 {
                        edits.push(Edit::delete(range.start..range.start + remove));
                    }
                } else if !text[range.clone()].trim().is_empty() {
                    edits.push(Edit::insert(range.start, unit.clone()));
                }
            }
        }
        if edits.is_empty() {
            return;
        }
        let after = self.map_selections_through_edits(&edits);
        self.commit_edits(edits, after);
    }

    fn fold_at_cursor(&mut self, fold: Option<bool>) {
        self.refresh_folds();
        let line = self.cursor_position().line;
        // Wilayah yang dimulai di baris kursor, atau wilayah
        // terdalam yang memuatnya.
        let target = self
            .folds
            .ranges()
            .iter()
            .filter(|range| range.start_line <= line && line <= range.end_line)
            .max_by_key(|range| range.start_line)
            .map(|range| range.start_line);
        let Some(target) = target else {
            return;
        };
        match fold {
            Some(true) => {
                self.folds.fold(target);
            }
            Some(false) => {
                self.folds.unfold(target);
            }
            None => {
                self.folds.toggle(target);
            }
        }
    }

    fn go_to_line(&mut self, line: usize) {
        let line = line.min(self.buffer.line_count().saturating_sub(1));
        let Some(range) = self.buffer.line_range(line) else {
            return;
        };
        let line_text = self.buffer.line_text(line).unwrap_or_default();
        let indent = line_text.len() - line_text.trim_start().len();
        let target = if indent == line_text.len() {
            range.start
        } else {
            range.start + indent
        };
        self.set_selection(Selection::cursor(target));
    }

    fn bracket_pairs(&self) -> Vec<BracketPair> {
        self.language_config().map_or_else(
            || BracketPair::DEFAULTS.to_vec(),
            |config| config.brackets.clone(),
        )
    }

    fn jump_to_matching_bracket(&mut self, extend: bool) {
        let highlights = self.highlights().to_vec();
        let text = self.buffer.text();
        let pairs = self.bracket_pairs();
        self.move_each(extend, |_, selection| {
            match matching_bracket(&text, selection.head, &pairs, &highlights) {
                Some((open, close)) => {
                    if selection.head <= open.end {
                        close.start
                    } else {
                        open.start
                    }
                }
                None => selection.head,
            }
        });
    }

    fn select_inside_brackets(&mut self) {
        let highlights = self.highlights().to_vec();
        let text = self.buffer.text();
        let pairs = self.bracket_pairs();
        let selections: Vec<Selection> = self
            .selections
            .selections()
            .iter()
            .map(|selection| {
                let range = selection.range();
                let enclosing =
                    crate::structure::enclosing_bracket_pairs(&text, &range, &pairs, &highlights);
                for (open, close) in enclosing {
                    let inside = open.end..close.start;
                    let including = open.start..close.end;
                    if range == inside {
                        return Selection::new(including.start, including.end);
                    }
                    if range != including {
                        return Selection::new(inside.start, inside.end);
                    }
                    // Selection sudah mencakup pasangan ini persis:
                    // lanjut ke pasangan luar berikutnya.
                }
                *selection
            })
            .collect();
        self.set_selections(selections);
    }

    fn select_line(&mut self) {
        let selections: Vec<Selection> = self
            .selected_line_spans()
            .into_iter()
            .filter_map(|(start_line, end_line)| {
                let start = self.buffer.line_range(start_line)?.start;
                let end = self.buffer.line_range_with_ending(end_line)?.end;
                Some(Selection::new(start, end))
            })
            .collect();
        if !selections.is_empty() {
            self.set_selections(selections);
        }
    }

    fn split_selection_into_lines(&mut self) {
        let mut selections = Vec::new();
        for selection in self.selections.selections() {
            let range = selection.range();
            if range.is_empty() {
                selections.push(*selection);
                continue;
            }
            let start_line = self.buffer.byte_to_position(range.start).line;
            let mut end_line = self.buffer.byte_to_position(range.end).line;
            if end_line > start_line
                && self
                    .buffer
                    .line_range(end_line)
                    .is_some_and(|line_range| range.end == line_range.start)
            {
                end_line -= 1;
            }
            for line in start_line..=end_line {
                let Some(line_range) = self.buffer.line_range(line) else {
                    continue;
                };
                let start = range.start.max(line_range.start);
                let end = range.end.min(line_range.end);
                if start <= end {
                    selections.push(Selection::new(start, end));
                }
            }
        }
        if !selections.is_empty() {
            self.set_selections(selections);
        }
    }

    fn add_cursors_at_line_ends(&mut self) {
        let mut selections = Vec::new();
        for (start_line, end_line) in self.selected_line_spans() {
            for line in start_line..=end_line {
                if let Some(range) = self.buffer.line_range(line) {
                    selections.push(Selection::cursor(range.end));
                }
            }
        }
        if !selections.is_empty() {
            self.set_selections(selections);
        }
    }

    fn select_all_occurrences(&mut self) {
        let primary = self.selection();
        let text = self.buffer.text();
        let (needle, whole_word) = if primary.is_empty() {
            let (start, end) = word_range_at(&text, primary.head);
            if start >= end {
                return;
            }
            (&text[start..end], true)
        } else {
            (&text[primary.range()], false)
        };
        if needle.is_empty() {
            return;
        }
        let mut selections = Vec::new();
        let mut from = 0_usize;
        while let Some(found) = text[from..].find(needle) {
            let start = from + found;
            let end = start + needle.len();
            let boundary_ok = !whole_word
                || (text[..start]
                    .chars()
                    .next_back()
                    .is_none_or(|ch| !is_word_char(ch))
                    && text[end..]
                        .chars()
                        .next()
                        .is_none_or(|ch| !is_word_char(ch)));
            if boundary_ok {
                selections.push(Selection::new(start, end));
            }
            from = end.max(start + 1);
        }
        if !selections.is_empty() {
            self.set_selections(selections);
        }
    }

    fn toggle_line_comment(&mut self) {
        let Some(prefix) = self
            .language_config()
            .and_then(|config| config.line_comment().map(str::to_owned))
        else {
            return;
        };
        let mut lines: Vec<usize> = Vec::new();
        for (start, end) in self.selected_line_spans() {
            lines.extend(start..=end);
        }
        let text = self.buffer.text();
        let line_infos: Vec<(Range<usize>, usize, bool, bool)> = lines
            .into_iter()
            .filter_map(|line| {
                let range = self.buffer.line_range(line)?;
                let line_text = &text[range.clone()];
                let trimmed = line_text.trim_start();
                let is_empty = trimmed.is_empty();
                let is_commented = trimmed.starts_with(&prefix);
                let indent_len = line_text.len() - trimmed.len();
                Some((range, indent_len, is_empty, is_commented))
            })
            .collect();
        let has_non_empty = line_infos.iter().any(|(_, _, is_empty, _)| !is_empty);
        if !has_non_empty {
            return;
        }
        // Block-aware: bila semua baris non-kosong sudah berkomentar, uncomment semua;
        // selain itu, beri komentar pada semua baris non-kosong.
        let all_commented = line_infos
            .iter()
            .filter(|(_, _, is_empty, _)| !is_empty)
            .all(|(_, _, _, is_commented)| *is_commented);
        let mut edits = Vec::new();
        for (range, indent_len, is_empty, is_commented) in line_infos {
            if is_empty {
                continue;
            }
            let content_start = range.start + indent_len;
            if all_commented {
                if is_commented {
                    let mut delete_end = content_start + prefix.len();
                    if text[delete_end..].starts_with(' ') {
                        delete_end += 1;
                    }
                    edits.push(Edit::delete(content_start..delete_end));
                }
            } else {
                edits.push(Edit::insert(content_start, format!("{prefix} ")));
            }
        }
        if edits.is_empty() {
            return;
        }
        let after = self.map_selections_through_edits(&edits);
        self.commit_edits(edits, after);
    }

    fn map_selections_through_edits(&self, edits: &[Edit]) -> Vec<Selection> {
        self.selections
            .selections()
            .iter()
            .map(|selection| {
                let map = |offset: usize| {
                    let mut shift: isize = 0;
                    for edit in edits {
                        if edit.range.end <= offset {
                            shift += edit.inserted.len() as isize
                                - (edit.range.end - edit.range.start) as isize;
                        } else if edit.range.start < offset {
                            return (edit.range.start as isize + shift).max(0) as usize
                                + edit.inserted.len();
                        }
                    }
                    (offset as isize + shift).max(0) as usize
                };
                Selection::new(map(selection.anchor), map(selection.head))
            })
            .collect()
    }

    fn commit_edits(&mut self, edits: Vec<Edit>, after: Vec<Selection>) {
        self.commit_edits_inner(edits, after, true);
    }

    fn commit_edits_without_find_refresh(&mut self, edits: Vec<Edit>, after: Vec<Selection>) {
        self.commit_edits_inner(edits, after, false);
    }

    fn commit_edits_inner(&mut self, edits: Vec<Edit>, after: Vec<Selection>, refresh_find: bool) {
        if edits
            .iter()
            .all(|edit| edit.range.is_empty() && edit.inserted.is_empty())
        {
            self.set_selections(after);
            return;
        }
        let before: Vec<Selection> = self.selections.selections().to_vec();
        if self
            .buffer
            .apply_transaction_with_selections(edits, before, after.clone())
            .is_ok()
        {
            self.set_selections(after);
            if refresh_find {
                self.mark_text_changed();
            } else {
                self.highlights_dirty = true;
                self.folds_dirty = true;
                self.minimap_cache.invalidate();
            }
        }
    }

    fn insert_text(&mut self, text: &str) {
        if text.is_empty() && self.selections.selections().iter().all(Selection::is_empty) {
            return;
        }
        let config = self.language_config().cloned();
        let document = self.buffer.text();
        let mut edits = Vec::new();
        let mut after = Vec::new();
        let mut shift: isize = 0;
        for selection in self.selections.selections() {
            let range = selection.range();
            let plan = self.insert_plan(text, *selection, &document, config.as_ref());
            let cursor = (range.start as isize + shift).max(0) as usize + plan.cursor_offset;
            shift += plan.inserted.len() as isize - (range.end - range.start) as isize;
            edits.push(Edit::replace(range, plan.inserted));
            after.push(Selection::cursor(cursor));
        }
        self.commit_edits(edits, after);
    }

    fn insert_plan(
        &self,
        text: &str,
        selection: Selection,
        document: &str,
        config: Option<&LanguageConfig>,
    ) -> InsertPlan {
        let range = selection.range();
        let plain = InsertPlan {
            inserted: text.to_owned(),
            cursor_offset: text.len(),
        };
        if text == "\t" {
            if let Some(config) = config {
                let unit = config.indent.unit();
                return InsertPlan {
                    cursor_offset: unit.len(),
                    inserted: unit,
                };
            }
            return plain;
        }
        if text == "\n" {
            if self.settings.auto_indent {
                return self.newline_plan(selection, document, config);
            }
            let eol = self.line_ending.as_str();
            return InsertPlan {
                inserted: eol.to_owned(),
                cursor_offset: eol.len(),
            };
        }
        let mut chars = text.chars();
        let (Some(ch), None) = (chars.next(), chars.next()) else {
            return plain;
        };
        if !self.settings.auto_close_brackets {
            return plain;
        }
        let Some(config) = config else {
            return plain;
        };
        let selected = &document[range.clone()];
        let next_is_ident = document[range.start..]
            .chars()
            .next()
            .is_some_and(|next| next.is_alphanumeric() || next == '_');
        if let Some(close) = config.closing_bracket(ch) {
            if selection.is_empty() {
                if next_is_ident {
                    return plain;
                }
                return InsertPlan {
                    inserted: format!("{ch}{close}"),
                    cursor_offset: ch.len_utf8(),
                };
            }
            return InsertPlan {
                inserted: format!("{ch}{selected}{close}"),
                cursor_offset: ch.len_utf8() + selected.len(),
            };
        }
        let is_closing =
            config.opening_bracket(ch).is_some() || config.auto_close_quotes.contains(&ch);
        if selection.is_empty() && is_closing && document[range.start..].starts_with(ch) {
            return InsertPlan {
                inserted: String::new(),
                cursor_offset: ch.len_utf8(),
            };
        }
        if config.auto_close_quotes.contains(&ch) {
            if selection.is_empty() {
                let before_ok = document[..range.start]
                    .chars()
                    .next_back()
                    .is_none_or(|previous| !previous.is_alphanumeric() && previous != '_');
                if before_ok && !next_is_ident {
                    return InsertPlan {
                        inserted: format!("{ch}{ch}"),
                        cursor_offset: ch.len_utf8(),
                    };
                }
                return plain;
            }
            return InsertPlan {
                inserted: format!("{ch}{selected}{ch}"),
                cursor_offset: ch.len_utf8() + selected.len(),
            };
        }
        plain
    }

    fn newline_plan(
        &self,
        selection: Selection,
        document: &str,
        config: Option<&LanguageConfig>,
    ) -> InsertPlan {
        let range = selection.range();
        let eol = self.line_ending.as_str();
        if !selection.is_empty() {
            return InsertPlan {
                inserted: eol.to_owned(),
                cursor_offset: eol.len(),
            };
        }
        let indent = structure::line_indent_str(document, range.start);
        let line_start = document[..range.start]
            .rfind('\n')
            .map_or(0, |index| index + 1);
        let before = document[line_start..range.start].trim_end();
        let unit = config.map_or_else(|| "    ".to_owned(), |config| config.indent.unit());
        let last_char = before.chars().next_back();
        let next_char = document[range.start..].chars().next();
        let is_python = self.language_id.as_str() == "python";
        let bracket_pair_match = match (last_char, next_char, config) {
            (Some(open), Some(close), Some(cfg)) => cfg.closing_bracket(open) == Some(close),
            (Some(open), Some(close), None) => {
                matches!((open, close), ('{', '}') | ('[', ']') | ('(', ')'))
            }
            _ => false,
        };
        let opens_block = last_char.is_some_and(|ch| {
            config.map_or(matches!(ch, '{' | '[' | '('), |cfg| {
                cfg.closing_bracket(ch).is_some()
            })
        }) || (is_python && last_char == Some(':'));
        if bracket_pair_match {
            let inserted = format!("{eol}{indent}{unit}{eol}{indent}");
            return InsertPlan {
                cursor_offset: eol.len() + indent.len() + unit.len(),
                inserted,
            };
        }
        let extra = if opens_block { unit.as_str() } else { "" };
        let inserted = format!("{eol}{indent}{extra}");
        InsertPlan {
            cursor_offset: inserted.len(),
            inserted,
        }
    }

    fn delete_ranges(&mut self, ranges: Vec<Range<usize>>) {
        let mut merged: Vec<Range<usize>> = Vec::new();
        for range in ranges.into_iter().filter(|range| !range.is_empty()) {
            match merged.last_mut() {
                Some(last) if range.start <= last.end => {
                    last.end = last.end.max(range.end);
                }
                _ => merged.push(range),
            }
        }
        if merged.is_empty() {
            return;
        }
        let edits: Vec<Edit> = merged.iter().cloned().map(Edit::delete).collect();
        let after: Vec<Selection> = self
            .selections
            .selections()
            .iter()
            .map(|selection| {
                let mut shift: isize = 0;
                let mut cursor = selection.range().start;
                for range in &merged {
                    if range.end <= selection.range().start {
                        shift -= (range.end - range.start) as isize;
                    } else if range.start <= selection.range().start {
                        cursor = range.start;
                        break;
                    }
                }
                Selection::cursor((cursor as isize + shift).max(0) as usize)
            })
            .collect();
        self.commit_edits(edits, after);
    }

    fn delete_backward(&mut self) {
        let document = self.buffer.text();
        let config = self.language_config().cloned();
        let ranges: Vec<Range<usize>> = self
            .selections
            .selections()
            .iter()
            .filter_map(|selection| {
                if !selection.is_empty() {
                    return Some(selection.range());
                }
                let head = selection.head;
                if head == 0 {
                    return None;
                }
                if self.settings.auto_close_brackets {
                    if let Some(config) = &config {
                        let before = document[..head].chars().next_back();
                        let after = document[head..].chars().next();
                        if let (Some(open), Some(close)) = (before, after) {
                            let pair = if config.closing_bracket(open) == Some(close) {
                                true
                            } else if config.auto_close_quotes.contains(&open) && open == close {
                                let line_start =
                                    document[..head].rfind('\n').map_or(0, |index| index + 1);
                                let line_end = document[head..]
                                    .find('\n')
                                    .map_or(document.len(), |index| head + index);
                                let right_not_same = document[head + close.len_utf8()..]
                                    .chars()
                                    .next()
                                    .is_none_or(|next| next != open);
                                right_not_same
                                    && count_unescaped_quotes(&document[line_start..line_end], open)
                                        .is_multiple_of(2)
                            } else {
                                false
                            };
                            if pair {
                                return Some(head - open.len_utf8()..head + close.len_utf8());
                            }
                        }
                    }
                }
                Some(self.buffer.prev_char_boundary(head)..head)
            })
            .collect();
        self.delete_ranges(ranges);
    }

    fn delete_forward(&mut self) {
        let ranges: Vec<Range<usize>> = self
            .selections
            .selections()
            .iter()
            .filter_map(|selection| {
                if !selection.is_empty() {
                    return Some(selection.range());
                }
                let head = selection.head;
                if head >= self.buffer.len_bytes() {
                    return None;
                }
                Some(head..self.buffer.next_char_boundary(head))
            })
            .collect();
        self.delete_ranges(ranges);
    }

    fn word_boundary_before_in(text: &str, offset: usize) -> usize {
        let mut index = offset.min(text.len());
        while index > 0 && !text.is_char_boundary(index) {
            index -= 1;
        }
        let mut seen_word = false;
        while index > 0 {
            let Some((prev, ch)) = text[..index].char_indices().next_back() else {
                break;
            };
            if is_word_char(ch) {
                seen_word = true;
                index = prev;
            } else if seen_word {
                break;
            } else {
                index = prev;
            }
        }
        index
    }

    fn word_boundary_after_in(text: &str, offset: usize) -> usize {
        let mut index = offset.min(text.len());
        while index > 0 && !text.is_char_boundary(index) {
            index -= 1;
        }
        let mut seen_word = false;
        while index < text.len() {
            let Some(ch) = text[index..].chars().next() else {
                break;
            };
            if is_word_char(ch) {
                seen_word = true;
                index += ch.len_utf8();
            } else if seen_word {
                break;
            } else {
                index += ch.len_utf8();
            }
        }
        index
    }
}

fn count_unescaped_quotes(line: &str, quote: char) -> usize {
    let mut count = 0_usize;
    let mut escaped = false;
    for ch in line.chars() {
        if escaped {
            escaped = false;
            continue;
        }
        if ch == '\\' {
            escaped = true;
        } else if ch == quote {
            count += 1;
        }
    }
    count
}

struct InsertPlan {
    inserted: String,
    cursor_offset: usize,
}

/// Tombol logis yang dikenali keymap, bebas dari toolkit UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum KeyCode {
    /// Karakter yang dapat dicetak.
    Char(char),
    /// Panah kiri.
    Left,
    /// Panah kanan.
    Right,
    /// Panah atas.
    Up,
    /// Panah bawah.
    Down,
    /// Home.
    Home,
    /// End.
    End,
    /// Page up.
    PageUp,
    /// Page down.
    PageDown,
    /// Backspace.
    Backspace,
    /// Delete.
    Delete,
    /// Enter.
    Enter,
    /// Tab.
    Tab,
    /// Escape.
    Escape,
    /// Tombol fungsi F1..F12 (nomornya).
    Function(u8),
}

/// Modifier keyboard yang menyertai satu tombol.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Modifiers {
    /// Ctrl ditekan.
    pub ctrl: bool,
    /// Shift ditekan.
    pub shift: bool,
    /// Alt ditekan.
    pub alt: bool,
    /// Meta atau Command ditekan.
    pub meta: bool,
}

impl Modifiers {
    /// Tanpa modifier.
    pub const NONE: Self = Self {
        ctrl: false,
        shift: false,
        alt: false,
        meta: false,
    };
    /// Hanya Shift.
    pub const SHIFT: Self = Self {
        ctrl: false,
        shift: true,
        alt: false,
        meta: false,
    };
    /// Hanya Ctrl.
    pub const CTRL: Self = Self {
        ctrl: true,
        shift: false,
        alt: false,
        meta: false,
    };
    /// Ctrl dan Shift.
    pub const CTRL_SHIFT: Self = Self {
        ctrl: true,
        shift: true,
        alt: false,
        meta: false,
    };
    /// Hanya Alt.
    pub const ALT: Self = Self {
        ctrl: false,
        shift: false,
        alt: true,
        meta: false,
    };
    /// Ctrl dan Alt.
    pub const CTRL_ALT: Self = Self {
        ctrl: true,
        shift: false,
        alt: true,
        meta: false,
    };
    /// Alt dan Shift.
    pub const ALT_SHIFT: Self = Self {
        ctrl: false,
        shift: true,
        alt: true,
        meta: false,
    };
    /// Ctrl, Alt, dan Shift.
    pub const CTRL_ALT_SHIFT: Self = Self {
        ctrl: true,
        shift: true,
        alt: true,
        meta: false,
    };
    /// Hanya Meta/Command.
    pub const META: Self = Self {
        ctrl: false,
        shift: false,
        alt: false,
        meta: true,
    };
    /// Meta/Command dan Shift.
    pub const META_SHIFT: Self = Self {
        ctrl: false,
        shift: true,
        alt: false,
        meta: true,
    };
}

/// Satu peristiwa tombol logis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct KeyEvent {
    /// Tombol yang ditekan.
    pub code: KeyCode,
    /// Modifier yang menyertainya.
    pub modifiers: Modifiers,
}

impl KeyEvent {
    /// Membuat peristiwa tombol.
    pub const fn new(code: KeyCode, modifiers: Modifiers) -> Self {
        Self { code, modifiers }
    }

    /// Peristiwa tombol tanpa modifier.
    pub const fn plain(code: KeyCode) -> Self {
        Self::new(code, Modifiers::NONE)
    }
}

/// Satu ikatan tombol ke action.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyBinding {
    /// Tombol yang memicu.
    pub key: KeyEvent,
    /// Action yang dijalankan.
    pub action: Action,
}

/// Satu ikatan urutan tombol (chord/sequence) ke action, misalnya
/// Ctrl+K lalu Ctrl+0 untuk melipat semua wilayah. Urutan
/// ditekan berurutan, bukan bersamaan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChordBinding {
    /// Urutan tombol yang memicu, minimal dua.
    pub keys: Vec<KeyEvent>,
    /// Action yang dijalankan.
    pub action: Action,
}

/// Hasil mencocokkan satu tombol terhadap ikatan urutan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChordResolution {
    /// Urutan lengkap: jalankan action ini.
    Action(Action),
    /// Tombol ini awal/lanjutan urutan yang mungkin lengkap:
    /// tunggu tombol berikutnya, jangan jalankan apa pun dulu.
    Pending,
    /// Bukan bagian urutan mana pun.
    None,
}

/// Peta tombol ke action, sepenuhnya bisa dikustomisasi aplikasi:
/// ikat ulang action apa pun ke tombol lain ([`Keymap::bind`]),
/// hapus ikatan ([`Keymap::unbind`]), atau buat urutan tombol
/// ([`Keymap::bind_chord`]). Widget tidak mengunci binding di
/// dalamnya; tombol yang tidak terikat di sini diteruskan ke
/// aplikasi (mis. Ctrl+F/Ctrl+S/Ctrl+G untuk cari/simpan/go-to-line
/// milik aplikasi) kecuali salin/potong/tempel clipboard yang
/// memang hanya widget yang bisa melakukannya.
///
/// Ikatan Ctrl juga berlaku untuk Meta/Command bila tidak ada
/// ikatan Meta eksplisit untuk tombol itu (modifier sekunder ala
/// editor modern: Cmd di macOS, Ctrl di Windows/Linux), sehingga
/// satu keymap bekerja di semua platform.
///
/// Karakter yang dapat dicetak tanpa Ctrl, Alt, atau Meta selalu menjadi
/// [`Action::InsertChar`] walaupun tidak ada ikatan eksplisitnya.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Keymap {
    bindings: Vec<KeyBinding>,
    chords: Vec<ChordBinding>,
}

impl Default for Keymap {
    fn default() -> Self {
        Self::default_keymap()
    }
}

impl Keymap {
    /// Keymap kosong: tidak ada binding sama sekali selain
    /// karakter tercetak menjadi [`Action::InsertChar`].
    pub fn empty() -> Self {
        Self {
            bindings: Vec::new(),
            chords: Vec::new(),
        }
    }

    /// Keymap bawaan bergaya editor modern (kelaziman Zed/VS Code
    /// dari dokumentasi publiknya): gerak kata/baris/dokumen/
    /// halaman dengan Shift untuk seleksi, hapus kata/baris,
    /// duplikat/pindah/gabung/sisip baris, komentar, indent,
    /// fold, bracket, dan multi-kursor. Semua bisa diikat ulang
    /// atau dihapus aplikasi.
    pub fn default_keymap() -> Self {
        let mut keymap = Self::empty();
        let plain = [
            (KeyCode::Left, Action::MoveLeft { extend: false }),
            (KeyCode::Right, Action::MoveRight { extend: false }),
            (KeyCode::Up, Action::MoveUp { extend: false }),
            (KeyCode::Down, Action::MoveDown { extend: false }),
            (KeyCode::Home, Action::MoveLineStart { extend: false }),
            (KeyCode::End, Action::MoveLineEnd { extend: false }),
            (
                KeyCode::PageUp,
                Action::MovePageUp {
                    extend: false,
                    rows: 0,
                },
            ),
            (
                KeyCode::PageDown,
                Action::MovePageDown {
                    extend: false,
                    rows: 0,
                },
            ),
            (KeyCode::Backspace, Action::DeleteBackward),
            (KeyCode::Delete, Action::DeleteForward),
            (KeyCode::Enter, Action::Insert("\n".to_owned())),
            (KeyCode::Tab, Action::IndentSelection),
            (KeyCode::Escape, Action::RemoveSecondaryCursors),
            (KeyCode::Function(3), Action::FindNext),
        ];
        for (code, action) in plain {
            keymap.bind(KeyEvent::plain(code), action);
        }
        let shifted = [
            (KeyCode::Left, Action::MoveLeft { extend: true }),
            (KeyCode::Right, Action::MoveRight { extend: true }),
            (KeyCode::Up, Action::MoveUp { extend: true }),
            (KeyCode::Down, Action::MoveDown { extend: true }),
            (KeyCode::Home, Action::MoveLineStart { extend: true }),
            (KeyCode::End, Action::MoveLineEnd { extend: true }),
            (
                KeyCode::PageUp,
                Action::MovePageUp {
                    extend: true,
                    rows: 0,
                },
            ),
            (
                KeyCode::PageDown,
                Action::MovePageDown {
                    extend: true,
                    rows: 0,
                },
            ),
            (KeyCode::Tab, Action::OutdentSelection),
            (KeyCode::Backspace, Action::DeleteBackward),
            (KeyCode::Function(3), Action::FindPrevious),
        ];
        for (code, action) in shifted {
            keymap.bind(KeyEvent::new(code, Modifiers::SHIFT), action);
        }
        let controlled = [
            (KeyCode::Char('a'), Action::SelectAll),
            (KeyCode::Char('z'), Action::Undo),
            (KeyCode::Char('y'), Action::Redo),
            (KeyCode::Char('d'), Action::AddNextOccurrence),
            (KeyCode::Char('/'), Action::ToggleLineComment),
            (KeyCode::Char(']'), Action::IndentSelection),
            (KeyCode::Char('['), Action::OutdentSelection),
            (KeyCode::Char('l'), Action::SelectLine),
            (KeyCode::Left, Action::MoveWordLeft { extend: false }),
            (KeyCode::Right, Action::MoveWordRight { extend: false }),
            (KeyCode::Home, Action::MoveDocumentStart { extend: false }),
            (KeyCode::End, Action::MoveDocumentEnd { extend: false }),
            (KeyCode::Backspace, Action::DeleteWordLeft),
            (KeyCode::Delete, Action::DeleteWordRight),
            (KeyCode::Enter, Action::InsertLineBelow),
        ];
        for (code, action) in controlled {
            keymap.bind(KeyEvent::new(code, Modifiers::CTRL), action);
        }
        let ctrl_shifted = [
            (KeyCode::Char('z'), Action::Redo),
            (KeyCode::Left, Action::MoveWordLeft { extend: true }),
            (KeyCode::Right, Action::MoveWordRight { extend: true }),
            (KeyCode::Home, Action::MoveDocumentStart { extend: true }),
            (KeyCode::End, Action::MoveDocumentEnd { extend: true }),
            (KeyCode::Char('d'), Action::DuplicateLineOrSelection),
            (KeyCode::Char('k'), Action::DeleteLine),
            (KeyCode::Char('j'), Action::JoinLines),
            (KeyCode::Char('l'), Action::SelectAllOccurrences),
            (KeyCode::Char('['), Action::FoldAtCursor),
            (KeyCode::Char(']'), Action::UnfoldAtCursor),
            (
                KeyCode::Char('\\'),
                Action::JumpToMatchingBracket { extend: false },
            ),
            (KeyCode::Enter, Action::InsertLineAbove),
        ];
        for (code, action) in ctrl_shifted {
            keymap.bind(KeyEvent::new(code, Modifiers::CTRL_SHIFT), action);
        }
        let alted = [
            (KeyCode::Up, Action::MoveLineUp),
            (KeyCode::Down, Action::MoveLineDown),
            (KeyCode::Left, Action::MoveWordLeft { extend: false }),
            (KeyCode::Right, Action::MoveWordRight { extend: false }),
            (KeyCode::Backspace, Action::DeleteWordLeft),
            (KeyCode::Delete, Action::DeleteWordRight),
        ];
        for (code, action) in alted {
            keymap.bind(KeyEvent::new(code, Modifiers::ALT), action);
        }
        let alt_shifted = [
            (KeyCode::Up, Action::DuplicateLineOrSelection),
            (KeyCode::Down, Action::DuplicateLineOrSelection),
            (KeyCode::Left, Action::MoveWordLeft { extend: true }),
            (KeyCode::Right, Action::SelectInsideBrackets),
            (KeyCode::Char('i'), Action::AddCursorsAtLineEnds),
        ];
        for (code, action) in alt_shifted {
            keymap.bind(KeyEvent::new(code, Modifiers::ALT_SHIFT), action);
        }
        keymap.bind(
            KeyEvent::new(KeyCode::Up, Modifiers::CTRL_ALT),
            Action::AddCursorAbove,
        );
        keymap.bind(
            KeyEvent::new(KeyCode::Down, Modifiers::CTRL_ALT),
            Action::AddCursorBelow,
        );
        // Hapus sampai tepi baris gaya Cmd+Backspace/Delete;
        // ikatan Meta eksplisit menang atas padanan Ctrl-nya.
        keymap.bind(
            KeyEvent::new(KeyCode::Backspace, Modifiers::META),
            Action::DeleteToLineStart,
        );
        keymap.bind(
            KeyEvent::new(KeyCode::Delete, Modifiers::META),
            Action::DeleteToLineEnd,
        );
        // Urutan lipat semua/buka semua.
        keymap.bind_chord(
            vec![
                KeyEvent::new(KeyCode::Char('k'), Modifiers::CTRL),
                KeyEvent::new(KeyCode::Char('0'), Modifiers::CTRL),
            ],
            Action::FoldAll,
        );
        keymap.bind_chord(
            vec![
                KeyEvent::new(KeyCode::Char('k'), Modifiers::CTRL),
                KeyEvent::new(KeyCode::Char('j'), Modifiers::CTRL),
            ],
            Action::UnfoldAll,
        );
        keymap
    }

    /// Semua ikatan tombol tunggal.
    pub fn bindings(&self) -> &[KeyBinding] {
        &self.bindings
    }

    /// Semua ikatan urutan tombol.
    pub fn chords(&self) -> &[ChordBinding] {
        &self.chords
    }

    /// Mengikat tombol ke action, menggantikan ikatan lama untuk tombol itu.
    pub fn bind(&mut self, key: KeyEvent, action: Action) {
        if let Some(binding) = self.bindings.iter_mut().find(|binding| binding.key == key) {
            binding.action = action;
        } else {
            self.bindings.push(KeyBinding { key, action });
        }
    }

    /// Menghapus ikatan tombol ini; `true` bila ada yang terhapus.
    /// Tombol yang tidak terikat diteruskan widget ke aplikasi.
    pub fn unbind(&mut self, key: KeyEvent) -> bool {
        let before = self.bindings.len();
        self.bindings.retain(|binding| binding.key != key);
        self.bindings.len() != before
    }

    /// Mengikat urutan tombol ke action, menggantikan urutan lama
    /// yang sama. Urutan kurang dari dua tombol diabaikan.
    pub fn bind_chord(&mut self, keys: Vec<KeyEvent>, action: Action) {
        if keys.len() < 2 {
            return;
        }
        if let Some(binding) = self.chords.iter_mut().find(|binding| binding.keys == keys) {
            binding.action = action;
        } else {
            self.chords.push(ChordBinding { keys, action });
        }
    }

    /// Menghapus ikatan urutan tombol ini; `true` bila ada.
    pub fn unbind_chord(&mut self, keys: &[KeyEvent]) -> bool {
        let before = self.chords.len();
        self.chords.retain(|binding| binding.keys != keys);
        self.chords.len() != before
    }

    /// Padanan Ctrl dari peristiwa Meta, untuk modifier sekunder.
    fn secondary_equivalent(key: KeyEvent) -> Option<KeyEvent> {
        if key.modifiers.meta && !key.modifiers.ctrl {
            Some(KeyEvent::new(
                key.code,
                Modifiers {
                    ctrl: true,
                    meta: false,
                    ..key.modifiers
                },
            ))
        } else {
            None
        }
    }

    /// Action yang terikat eksplisit pada tombol ini, bila ada
    /// (termasuk padanan Ctrl untuk Meta). Berbeda dari
    /// [`Keymap::resolve`], karakter tercetak tanpa ikatan
    /// mengembalikan `None` di sini.
    pub fn binding_for(&self, key: KeyEvent) -> Option<&Action> {
        if let Some(binding) = self.bindings.iter().find(|binding| binding.key == key) {
            return Some(&binding.action);
        }
        let equivalent = Self::secondary_equivalent(key)?;
        self.bindings
            .iter()
            .find(|binding| binding.key == equivalent)
            .map(|binding| &binding.action)
    }

    /// Mencari action untuk satu peristiwa tombol.
    pub fn resolve(&self, key: KeyEvent) -> Option<Action> {
        if let Some(action) = self.binding_for(key) {
            return Some(action.clone());
        }
        if let KeyCode::Char(ch) = key.code {
            if !key.modifiers.ctrl && !key.modifiers.alt && !key.modifiers.meta {
                return Some(Action::InsertChar(ch));
            }
        }
        None
    }

    fn normalize_event(event: KeyEvent) -> KeyEvent {
        Self::secondary_equivalent(event).unwrap_or(event)
    }

    fn chord_prefix_matches(binding: &[KeyEvent], pending: &[KeyEvent], key: KeyEvent) -> bool {
        let needed = pending.len() + 1;
        if binding.len() < needed {
            return false;
        }
        let exact = pending
            .iter()
            .zip(binding.iter())
            .all(|(input, bound)| input == bound)
            && key == binding[pending.len()];
        if exact {
            return true;
        }
        pending
            .iter()
            .zip(binding.iter())
            .all(|(input, bound)| Self::normalize_event(*input) == *bound)
            && Self::normalize_event(key) == binding[pending.len()]
    }

    /// Action urutan tombol lengkap `keys`, bila terikat persis
    /// (termasuk padanan Ctrl untuk Meta).
    pub fn binding_for_chord(&self, keys: &[KeyEvent]) -> Option<&Action> {
        if let Some(binding) = self.chords.iter().find(|binding| binding.keys == keys) {
            return Some(&binding.action);
        }
        self.chords
            .iter()
            .find(|binding| {
                binding.keys.len() == keys.len()
                    && keys
                        .iter()
                        .zip(binding.keys.iter())
                        .all(|(input, bound)| Self::normalize_event(*input) == *bound)
            })
            .map(|binding| &binding.action)
    }

    /// Mencocokkan `key` sebagai lanjutan urutan `pending`
    /// (tombol urutan yang sudah ditekan sebelumnya, kosong bila
    /// belum ada). Ikatan Meta dicocokkan juga lewat padanan
    /// Ctrl-nya, sama seperti ikatan tunggal.
    pub fn resolve_chord(&self, pending: &[KeyEvent], key: KeyEvent) -> ChordResolution {
        let needed = pending.len() + 1;
        let mut exact_match: Option<&Action> = None;
        for binding in &self.chords {
            if !Self::chord_prefix_matches(&binding.keys, pending, key) {
                continue;
            }
            if binding.keys.len() > needed {
                // Urutan yang lengkap tetapi juga awalan urutan yang lebih
                // panjang harus menunggu tombol berikutnya.
                return ChordResolution::Pending;
            }
            if exact_match.is_none() {
                exact_match = Some(&binding.action);
            }
        }
        match exact_match {
            Some(action) => ChordResolution::Action(action.clone()),
            None => ChordResolution::None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn editor(text: &str) -> EditorState {
        EditorState::with_text(text, Language::Rust)
    }

    #[test]
    fn insert_and_delete_at_cursor() {
        let mut state = editor("halo");
        state.apply(Action::MoveDocumentEnd { extend: false });
        let effect = state.apply(Action::Insert(" dunia".to_owned()));
        assert!(effect.text_changed);
        assert_eq!(state.text(), "halo dunia");
        state.apply(Action::DeleteBackward);
        assert_eq!(state.text(), "halo duni");
        state.apply(Action::MoveDocumentStart { extend: false });
        state.apply(Action::DeleteForward);
        assert_eq!(state.text(), "alo duni");
    }

    #[test]
    fn insert_replaces_selection_and_undo_restores_it() {
        let mut state = editor("sawit emas");
        state.set_selection(Selection::new(0, 5));
        state.apply(Action::Insert("hutan".to_owned()));
        assert_eq!(state.text(), "hutan emas");
        assert_eq!(state.selection(), Selection::cursor(5));
        state.apply(Action::Undo);
        assert_eq!(state.text(), "sawit emas");
        assert_eq!(state.selection(), Selection::new(0, 5));
        state.apply(Action::Redo);
        assert_eq!(state.text(), "hutan emas");
    }

    #[test]
    fn movement_collapses_selection() {
        let mut state = editor("abcdef");
        state.set_selection(Selection::new(1, 4));
        state.apply(Action::MoveLeft { extend: false });
        assert_eq!(state.selection(), Selection::cursor(1));
        state.set_selection(Selection::new(1, 4));
        state.apply(Action::MoveRight { extend: false });
        assert_eq!(state.selection(), Selection::cursor(4));
    }

    #[test]
    fn shift_movement_extends_selection() {
        let mut state = editor("abcdef");
        state.set_selection(Selection::cursor(2));
        state.apply(Action::MoveRight { extend: true });
        state.apply(Action::MoveRight { extend: true });
        assert_eq!(state.selection(), Selection::new(2, 4));
        assert_eq!(state.selected_text(), "cd");
    }

    #[test]
    fn vertical_movement_keeps_goal_column() {
        let mut state = editor("baris panjang\nx\nbaris panjang lagi");
        state.set_selection(Selection::cursor(10));
        state.apply(Action::MoveDown { extend: false });
        assert_eq!(state.cursor_position(), Position::new(1, 1));
        state.apply(Action::MoveDown { extend: false });
        assert_eq!(state.cursor_position(), Position::new(2, 10));
        state.apply(Action::MoveUp { extend: false });
        state.apply(Action::MoveUp { extend: false });
        assert_eq!(state.cursor_position(), Position::new(0, 10));
    }

    #[test]
    fn unicode_movement_steps_over_characters() {
        let mut state = editor("a🌴b");
        state.apply(Action::MoveRight { extend: false });
        state.apply(Action::MoveRight { extend: false });
        assert_eq!(state.selection(), Selection::cursor(5));
        state.apply(Action::DeleteBackward);
        assert_eq!(state.text(), "ab");
    }

    #[test]
    fn select_all_and_select_word() {
        let mut state = editor("hutan sawit");
        state.apply(Action::SelectAll);
        assert_eq!(state.selected_text(), "hutan sawit");
        state.set_selection(Selection::cursor(8));
        state.apply(Action::SelectWord);
        assert_eq!(state.selected_text(), "sawit");
    }

    #[test]
    fn word_movement() {
        let mut state = editor("hutan sawit emas");
        state.apply(Action::MoveWordRight { extend: false });
        assert_eq!(state.selection().head, 5);
        state.apply(Action::MoveWordRight { extend: false });
        assert_eq!(state.selection().head, 11);
        state.apply(Action::MoveWordLeft { extend: false });
        assert_eq!(state.selection().head, 6);
    }

    #[test]
    fn highlights_refresh_after_edit() {
        let mut state = editor("fn main() {}");
        assert!(state
            .highlights()
            .iter()
            .any(|span| span.kind == TokenKind::Keyword));
        state.apply(Action::SelectAll);
        state.apply(Action::Insert("let x = 1;".to_owned()));
        let text = state.text();
        assert!(state
            .highlights()
            .iter()
            .any(|span| span.kind == TokenKind::Number && &text[span.range.clone()] == "1"));
    }

    #[test]
    fn theme_switching() {
        let mut state = editor("fn main() {}");
        assert_eq!(state.theme().name, "Hutan Malam");
        state.set_theme(Theme::hutan_siang());
        assert!(!state.theme().is_dark);
    }

    #[test]
    fn keymap_resolves_defaults_and_typing() {
        let keymap = Keymap::default_keymap();
        assert_eq!(
            keymap.resolve(KeyEvent::plain(KeyCode::Left)),
            Some(Action::MoveLeft { extend: false })
        );
        assert_eq!(
            keymap.resolve(KeyEvent::new(KeyCode::Right, Modifiers::SHIFT)),
            Some(Action::MoveRight { extend: true })
        );
        assert_eq!(
            keymap.resolve(KeyEvent::new(KeyCode::Char('z'), Modifiers::CTRL)),
            Some(Action::Undo)
        );
        assert_eq!(
            keymap.resolve(KeyEvent::new(KeyCode::Char('z'), Modifiers::CTRL_SHIFT)),
            Some(Action::Redo)
        );
        assert_eq!(
            keymap.resolve(KeyEvent::plain(KeyCode::Char('x'))),
            Some(Action::InsertChar('x'))
        );
        assert_eq!(
            keymap.resolve(KeyEvent::new(KeyCode::Char('x'), Modifiers::CTRL)),
            None
        );
    }

    #[test]
    fn keymap_bind_replaces_existing() {
        let mut keymap = Keymap::default_keymap();
        let key = KeyEvent::plain(KeyCode::Tab);
        keymap.bind(key, Action::Insert("  ".to_owned()));
        assert_eq!(keymap.resolve(key), Some(Action::Insert("  ".to_owned())));
    }

    #[test]
    fn noop_actions_report_no_change() {
        let mut state = editor("a");
        assert!(!state.apply(Action::MoveLeft { extend: false }).changed());
        assert!(!state.apply(Action::DeleteBackward).changed());
        assert!(!state.apply(Action::Undo).changed());
    }

    #[test]
    fn multi_cursor_insert_delete_and_undo() {
        let mut state = editor("pohon sawit hutan");
        state.set_selection(Selection::cursor(5));
        state.add_cursor(11);
        state.add_cursor(17);
        assert_eq!(state.cursor_count(), 3);
        state.apply(Action::InsertChar('!'));
        assert_eq!(state.text(), "pohon! sawit! hutan!");
        assert_eq!(state.cursor_count(), 3);
        state.apply(Action::DeleteBackward);
        assert_eq!(state.text(), "pohon sawit hutan");
        state.apply(Action::Undo);
        assert_eq!(state.text(), "pohon! sawit! hutan!");
        assert_eq!(state.cursor_count(), 3);
        state.apply(Action::Undo);
        assert_eq!(state.text(), "pohon sawit hutan");
        assert_eq!(state.cursor_count(), 3);
        state.apply(Action::Redo);
        assert_eq!(state.text(), "pohon! sawit! hutan!");
    }

    #[test]
    fn multi_cursor_selection_replace_merges_overlap() {
        let mut state = editor("satu dua tiga");
        state.set_selections(vec![
            Selection::new(0, 4),
            Selection::new(5, 8),
            Selection::new(6, 9),
        ]);
        assert_eq!(state.cursor_count(), 2);
        state.apply(Action::Insert("x".to_owned()));
        assert_eq!(state.text(), "x xtiga");
        state.apply(Action::Undo);
        assert_eq!(state.text(), "satu dua tiga");
    }

    #[test]
    fn add_cursor_below_and_next_occurrence() {
        let mut state = editor("pohon\npohon\npohon\n");
        state.set_selection(Selection::cursor(2));
        state.apply(Action::AddCursorBelow);
        assert_eq!(state.cursor_count(), 2);
        state.apply(Action::RemoveSecondaryCursors);
        assert_eq!(state.cursor_count(), 1);
        state.apply(Action::SelectWord);
        state.apply(Action::AddNextOccurrence);
        assert_eq!(state.cursor_count(), 2);
        state.apply(Action::AddNextOccurrence);
        assert_eq!(state.cursor_count(), 3);
        state.apply(Action::Insert("hutan".to_owned()));
        assert_eq!(state.text(), "hutan\nhutan\nhutan\n");
    }

    #[test]
    fn find_replace_regex_in_editor() {
        let mut state = editor("pohon 12 dan sawit 3 dan pohon 7");
        let count = state.search(FindQuery::regex(r"(\w+) (\d+)")).unwrap();
        assert_eq!(count, 3);
        assert_eq!(state.find_state().match_ranges().len(), 3);
        assert!(state.replace_current("$2-$1").unwrap());
        assert_eq!(state.text(), "12-pohon dan sawit 3 dan pohon 7");
        let replaced = state.replace_all("$1!").unwrap();
        assert_eq!(replaced, 2);
        assert_eq!(state.text(), "12-pohon dan sawit! dan pohon!");
        state.apply(Action::Undo);
        assert_eq!(state.text(), "12-pohon dan sawit 3 dan pohon 7");
    }

    #[test]
    fn find_navigation_wraps_and_selects() {
        let mut state = editor("a b a b a");
        state.search(FindQuery::literal("a")).unwrap();
        assert_eq!(state.selected_text(), "a");
        state.apply(Action::FindNext);
        assert_eq!(state.selection().range(), 4..5);
        state.apply(Action::FindNext);
        state.apply(Action::FindNext);
        assert_eq!(state.selection().range(), 0..1);
        state.apply(Action::FindPrevious);
        assert_eq!(state.selection().range(), 8..9);
    }

    #[test]
    fn folding_and_bracket_matching_in_editor() {
        let mut state = editor("fn main() {\n    tanam();\n}\n");
        assert!(state.fold_state().range_at(0).is_some());
        assert_eq!(state.toggle_fold(0), Some(true));
        assert_eq!(state.visible_lines(), vec![0, 2, 3]);
        assert_eq!(state.toggle_fold(0), Some(false));
        state.set_selection(Selection::cursor(10));
        let (open, close) = state.matching_bracket().expect("pasangan kurawal");
        assert_eq!(open, 10..11);
        assert_eq!(close.start, 25);
        assert!(!state.indent_guides().is_empty());
    }

    #[test]
    fn auto_close_skip_and_pair_delete() {
        let mut state = editor("");
        state.apply(Action::InsertChar('('));
        assert_eq!(state.text(), "()");
        assert_eq!(state.selection(), Selection::cursor(1));
        state.apply(Action::InsertChar('x'));
        assert_eq!(state.text(), "(x)");
        state.apply(Action::InsertChar(')'));
        assert_eq!(state.text(), "(x)");
        assert_eq!(state.selection(), Selection::cursor(3));
        state.set_selection(Selection::cursor(2));
        state.apply(Action::DeleteBackward);
        assert_eq!(state.text(), "()");
        state.apply(Action::DeleteBackward);
        assert_eq!(state.text(), "");
    }

    #[test]
    fn auto_indent_on_enter() {
        let mut state = editor("fn main() {");
        state.apply(Action::MoveDocumentEnd { extend: false });
        state.apply(Action::Insert("\n".to_owned()));
        assert_eq!(state.text(), "fn main() {\n    ");
        let mut state = editor("fn main() {}");
        state.set_selection(Selection::cursor(11));
        state.apply(Action::Insert("\n".to_owned()));
        assert_eq!(state.text(), "fn main() {\n    \n}");
        assert_eq!(state.cursor_position(), Position::new(1, 4));
        let mut python = EditorState::with_text("def f():", Language::Python);
        python.apply(Action::MoveDocumentEnd { extend: false });
        python.apply(Action::Insert("\n".to_owned()));
        assert_eq!(python.text(), "def f():\n    ");
    }

    #[test]
    fn toggle_line_comment_uses_language_config() {
        let mut state = editor("let x = 1;\nlet y = 2;\n");
        state.apply(Action::ToggleLineComment);
        assert_eq!(state.text(), "// let x = 1;\nlet y = 2;\n");
        state.apply(Action::ToggleLineComment);
        assert_eq!(state.text(), "let x = 1;\nlet y = 2;\n");
        let mut python = EditorState::with_text("x = 1\n", Language::Python);
        python.apply(Action::ToggleLineComment);
        assert_eq!(python.text(), "# x = 1\n");
    }

    #[test]
    fn custom_language_through_editor_registry() {
        let mut registry = LanguageRegistry::with_builtins();
        let config = LanguageConfig {
            keywords: vec!["tanam".to_owned()],
            line_comments: vec!["--".to_owned()],
            ..LanguageConfig::default()
        };
        registry
            .register(
                LanguageDefinition::new("sawit", "Sawit")
                    .with_extensions(["swt"])
                    .with_config(config),
            )
            .unwrap();
        let mut state = EditorState::with_registry(
            "tanam pohon -- jaga\n",
            Arc::new(registry),
            LanguageId::new("sawit"),
        );
        assert!(state
            .highlights()
            .iter()
            .any(|span| span.capture.as_str() == "keyword"));
        state.set_capture_override("keyword", Color::rgb(1, 2, 3));
        let keyword = state
            .highlights()
            .iter()
            .find(|span| span.capture.as_str() == "keyword")
            .unwrap()
            .clone();
        assert_eq!(state.span_color(&keyword), Color::rgb(1, 2, 3));
    }

    #[test]
    fn diagnostics_convert_between_byte_and_lsp() {
        let mut state = editor("let 🌴 = 1;\n");
        let position = state.byte_to_lsp_position(8);
        assert_eq!(position, LspPosition::new(0, 6));
        assert_eq!(state.lsp_position_to_byte(position), 8);
        state.set_diagnostics(vec![LspDiagnostic {
            range: LspRange::new(LspPosition::new(0, 4), LspPosition::new(0, 6)),
            severity: DiagnosticSeverity::Warning,
            message: "pohon".to_owned(),
            source: None,
            code: None,
            data: None,
        }]);
        assert_eq!(state.diagnostics().len(), 1);
        assert_eq!(
            state.diagnostic_byte_range(&state.diagnostics()[0].clone()),
            4..8
        );
    }
    #[test]
    fn soft_wrap_navigasi_dan_home_end_mengikuti_baris_visual() {
        let mut state = editor("0123456789ABCDEF\nbaris kedua");
        state.set_soft_wrap(SoftWrap::PreferredLineLength(8));
        state.set_selection(Selection::cursor(6));
        state.apply(Action::MoveDown { extend: false });
        // Turun ke baris lanjutan baris yang sama, bukan baris kedua.
        assert_eq!(state.selection().head, 14);
        state.apply(Action::MoveLineStart { extend: false });
        assert_eq!(state.selection().head, 8);
        state.apply(Action::MoveLineEnd { extend: false });
        assert_eq!(state.selection().head, 16);
        state.apply(Action::MoveDown { extend: false });
        assert_eq!(state.cursor_position().line, 1);
        // EditorWidth memakai lebar yang dipasok host.
        state.set_soft_wrap(SoftWrap::EditorWidth);
        assert_eq!(state.wrap_column(), None);
        state.set_editor_columns(Some(8));
        assert_eq!(state.wrap_column(), Some(8));
        assert_eq!(state.visual_line_map().row_count(), 4);
    }

    #[test]
    fn sticky_dan_breadcrumb_dari_state() {
        let mut state = editor("impl Mesin {\n    fn jalan(&self) {\n        mulai();\n    }\n}");
        state.set_selection(Selection::cursor(30));
        assert_eq!(
            state.symbol_breadcrumb(),
            vec!["impl Mesin {", "fn jalan(&self) {"]
        );
        let headers = state.sticky_headers(2, 4);
        assert_eq!(headers.len(), 2);
        assert_eq!(headers[1].label, "fn jalan(&self) {");
    }

    #[test]
    fn tekstur_minimap_state_berubah_mengikuti_versi() {
        let mut state = editor("fn main() {}\nlet x = 1;");
        let first = state.minimap_texture().clone();
        assert_eq!(first.line_count(), 2);
        assert!(!first.line_segments(0).is_empty());
        state.apply(Action::InsertChar('x'));
        let second = state.minimap_texture().clone();
        assert_ne!(first.buffer_version(), second.buffer_version());
    }
    #[test]
    fn gerak_halaman_dan_smart_home() {
        let text: String = (0..100).map(|i| format!("baris{i}\n")).collect();
        let mut state = editor(&text);
        state.set_page_rows(10);
        state.apply(Action::MovePageDown {
            extend: false,
            rows: 0,
        });
        assert_eq!(state.cursor_position().line, 10);
        state.apply(Action::MovePageDown {
            extend: true,
            rows: 5,
        });
        assert_eq!(state.cursor_position().line, 15);
        assert!(!state.selection().is_empty());
        state.apply(Action::MovePageUp {
            extend: false,
            rows: 0,
        });
        assert_eq!(state.cursor_position().line, 5);

        // Smart-home: indent -> kolom nol -> indent lagi.
        let mut state = editor("    kata\nlain");
        state.set_selection(Selection::cursor(6));
        state.apply(Action::MoveLineStart { extend: false });
        assert_eq!(state.selection().head, 4);
        state.apply(Action::MoveLineStart { extend: false });
        assert_eq!(state.selection().head, 0);
        state.apply(Action::MoveLineStart { extend: false });
        assert_eq!(state.selection().head, 4);
    }

    #[test]
    fn hapus_kata_baris_dan_tepi_baris() {
        let mut state = editor("halo dunia sawit");
        state.apply(Action::MoveDocumentEnd { extend: false });
        state.apply(Action::DeleteWordLeft);
        assert_eq!(state.text(), "halo dunia ");
        state.apply(Action::DeleteWordLeft);
        assert_eq!(state.text(), "halo ");

        let mut state = editor("halo dunia");
        state.apply(Action::DeleteWordRight);
        assert_eq!(state.text(), " dunia");

        let mut state = editor("satu\ndua\ntiga");
        state.set_selection(Selection::cursor(6));
        state.apply(Action::DeleteLine);
        assert_eq!(state.text(), "satu\ntiga");
        // Baris terakhir ikut newline sebelumnya.
        state.apply(Action::MoveDocumentEnd { extend: false });
        state.apply(Action::DeleteLine);
        assert_eq!(state.text(), "satu");

        let mut state = editor("    kata lain");
        state.set_selection(Selection::cursor(8));
        state.apply(Action::DeleteToLineStart);
        assert_eq!(state.text(), " lain");
        state.set_selection(Selection::cursor(1));
        state.apply(Action::DeleteToLineEnd);
        assert_eq!(state.text(), " ");

        // Di akhir baris, hapus ke akhir bergabung dengan baris berikut.
        let mut state = editor("satu\ndua");
        state.set_selection(Selection::cursor(4));
        state.apply(Action::DeleteToLineEnd);
        assert_eq!(state.text(), "satudua");
    }

    #[test]
    fn duplikat_pindah_gabung_dan_sisip_baris() {
        let mut state = editor("satu\ndua\ntiga");
        state.set_selection(Selection::cursor(5));
        state.apply(Action::DuplicateLineOrSelection);
        assert_eq!(state.text(), "satu\ndua\ndua\ntiga");
        assert_eq!(state.cursor_position().line, 2);

        // Duplikat seleksi multi-baris.
        let mut state = editor("satu\ndua\ntiga");
        state.set_selection(Selection::new(1, 6));
        state.apply(Action::DuplicateLineOrSelection);
        assert_eq!(state.text(), "satu\ndua\nsatu\ndua\ntiga");

        let mut state = editor("satu\ndua\ntiga");
        state.set_selection(Selection::cursor(5));
        state.apply(Action::MoveLineUp);
        assert_eq!(state.text(), "dua\nsatu\ntiga");
        assert_eq!(state.cursor_position().line, 0);
        state.apply(Action::MoveLineUp);
        assert_eq!(state.text(), "dua\nsatu\ntiga");
        state.apply(Action::MoveLineDown);
        state.apply(Action::MoveLineDown);
        assert_eq!(state.text(), "satu\ntiga\ndua");
        assert_eq!(state.cursor_position().line, 2);

        let mut state = editor("satu   \n    dua\ntiga");
        state.set_selection(Selection::cursor(1));
        state.apply(Action::JoinLines);
        assert_eq!(state.text(), "satu dua\ntiga");

        let mut state = editor("    kata\nlain");
        state.set_selection(Selection::cursor(6));
        state.apply(Action::InsertLineBelow);
        assert_eq!(state.text(), "    kata\n    \nlain");
        assert_eq!(state.cursor_position(), Position::new(1, 4));
        state.apply(Action::InsertLineAbove);
        assert_eq!(state.text(), "    kata\n    \n    \nlain");
        assert_eq!(state.cursor_position().line, 1);
    }

    #[test]
    fn indent_outdent_seleksi_dan_tab() {
        // Tab tanpa selection menyisipkan unit indentasi bahasa.
        let mut state = editor("kata");
        state.set_selection(Selection::cursor(0));
        state.apply(Action::IndentSelection);
        assert_eq!(state.text(), "    kata");

        let mut state = editor("satu\ndua\ntiga");
        state.set_selection(Selection::new(0, 8));
        state.apply(Action::IndentSelection);
        assert_eq!(state.text(), "    satu\n    dua\ntiga");
        state.apply(Action::OutdentSelection);
        assert_eq!(state.text(), "satu\ndua\ntiga");

        // Outdent satu baris berindentasi tab dan spasi sebagian.
        let mut state = editor("\tkata\n  lain");
        state.set_selection(Selection::cursor(2));
        state.apply(Action::OutdentSelection);
        assert_eq!(state.text(), "kata\n  lain");
        state.set_selection(Selection::cursor(6));
        state.apply(Action::OutdentSelection);
        assert_eq!(state.text(), "kata\nlain");
    }

    #[test]
    fn fold_di_kursor_dan_go_to_line() {
        let mut state = editor("fn a() {\n    isi();\n}\nfn b() {}");
        state.set_selection(Selection::cursor(12));
        state.apply(Action::FoldAtCursor);
        assert_eq!(state.folded_lines_snapshot(), vec![0]);
        state.apply(Action::UnfoldAtCursor);
        assert!(state.folded_lines_snapshot().is_empty());
        state.apply(Action::ToggleFoldAtCursor);
        assert_eq!(state.folded_lines_snapshot(), vec![0]);
        state.apply(Action::ToggleFoldAtCursor);
        assert!(state.folded_lines_snapshot().is_empty());

        let mut state = editor("satu\n    dua\ntiga");
        state.apply(Action::GoToLine { line: 1 });
        assert_eq!(state.cursor_position(), Position::new(1, 4));
        state.apply(Action::GoToLine { line: 999 });
        assert_eq!(state.cursor_position().line, 2);
    }

    #[test]
    fn bracket_lompat_dan_pilih_isi() {
        let mut state = editor("fn a(x: (i32, i32)) { jalan(x); }");
        let open = state.text().find("(i32").unwrap();
        state.set_selection(Selection::cursor(open));
        state.apply(Action::JumpToMatchingBracket { extend: false });
        let close = state.text().find("))").unwrap();
        assert_eq!(state.selection().head, close);

        // Pilih isi terdalam, lalu bracketnya, lalu isi luar.
        let mut state = editor("a(b(c)d)e");
        state.set_selection(Selection::cursor(4));
        state.apply(Action::SelectInsideBrackets);
        assert_eq!(state.selected_text(), "c");
        state.apply(Action::SelectInsideBrackets);
        assert_eq!(state.selected_text(), "(c)");
        state.apply(Action::SelectInsideBrackets);
        assert_eq!(state.selected_text(), "b(c)d");
        state.apply(Action::SelectInsideBrackets);
        assert_eq!(state.selected_text(), "(b(c)d)");
    }

    #[test]
    fn multi_kursor_baris_dan_semua_kemunculan() {
        let mut state = editor("satu\ndua\ntiga\nempat");
        state.set_selection(Selection::new(1, 12));
        state.apply(Action::SplitSelectionIntoLines);
        assert_eq!(state.cursor_count(), 3);
        assert_eq!(state.selected_text(), "atu");

        let mut state = editor("satu\ndua\ntiga");
        state.set_selection(Selection::new(0, 9));
        state.apply(Action::AddCursorsAtLineEnds);
        assert_eq!(state.cursor_count(), 2);
        state.apply(Action::InsertChar('!'));
        assert_eq!(state.text(), "satu!\ndua!\ntiga");

        let mut state = editor("sawit dan sawitku dan sawit");
        state.set_selection(Selection::cursor(2));
        state.apply(Action::SelectAllOccurrences);
        assert_eq!(state.cursor_count(), 2);
        assert_eq!(state.selected_text(), "sawit");

        let mut state = editor("satu\ndua");
        state.apply(Action::AddCursorAt { offset: 6 });
        assert_eq!(state.cursor_count(), 2);

        let mut state = editor("satu\ndua\ntiga");
        state.set_selection(Selection::cursor(6));
        state.apply(Action::SelectLine);
        assert_eq!(state.selected_text(), "dua\n");
    }

    #[test]
    fn keymap_bisa_diikat_ulang_dihapus_dan_berurutan() {
        let mut keymap = Keymap::default_keymap();
        // Binding bawaan kontrol baru.
        assert_eq!(
            keymap.resolve(KeyEvent::new(KeyCode::Char('d'), Modifiers::CTRL_SHIFT)),
            Some(Action::DuplicateLineOrSelection)
        );
        assert_eq!(
            keymap.resolve(KeyEvent::new(KeyCode::Up, Modifiers::ALT)),
            Some(Action::MoveLineUp)
        );
        assert_eq!(
            keymap.resolve(KeyEvent::plain(KeyCode::PageDown)),
            Some(Action::MovePageDown {
                extend: false,
                rows: 0
            })
        );
        // Meta memakai padanan Ctrl (modifier sekunder).
        assert_eq!(
            keymap.resolve(KeyEvent::new(KeyCode::Char('z'), Modifiers::META)),
            Some(Action::Undo)
        );
        // Ikatan Meta eksplisit menang atas padanan Ctrl.
        assert_eq!(
            keymap.resolve(KeyEvent::new(KeyCode::Backspace, Modifiers::META)),
            Some(Action::DeleteToLineStart)
        );
        // Ikat ulang dan hapus.
        let key = KeyEvent::new(KeyCode::Char('d'), Modifiers::CTRL);
        keymap.bind(key, Action::SelectLine);
        assert_eq!(keymap.resolve(key), Some(Action::SelectLine));
        assert!(keymap.unbind(key));
        assert_eq!(keymap.resolve(key), None);
        assert!(!keymap.unbind(key));
        // Urutan Ctrl+K Ctrl+0 melipat semua; Ctrl+K saja menunggu.
        let chord = [
            KeyEvent::new(KeyCode::Char('k'), Modifiers::CTRL),
            KeyEvent::new(KeyCode::Char('0'), Modifiers::CTRL),
        ];
        assert_eq!(
            keymap.resolve_chord(&[], chord[0]),
            ChordResolution::Pending
        );
        assert_eq!(
            keymap.resolve_chord(&chord[..1], chord[1]),
            ChordResolution::Action(Action::FoldAll)
        );
        assert_eq!(
            keymap.resolve_chord(&chord[..1], KeyEvent::plain(KeyCode::Char('x'))),
            ChordResolution::None
        );
        assert!(keymap.unbind_chord(&chord));
        assert_eq!(
            keymap.resolve_chord(&[], chord[0]),
            ChordResolution::Pending
        );
        // Urutan yang juga awalan urutan lebih panjang menunggu;
        // yang panjang tetap terjangkau dan yang pendek tersedia
        // sebagai fallback bila urutan panjang gagal.
        let mut ambigu = Keymap::empty();
        let a = KeyEvent::new(KeyCode::Char('k'), Modifiers::CTRL);
        let b = KeyEvent::new(KeyCode::Char('0'), Modifiers::CTRL);
        let c = KeyEvent::new(KeyCode::Char('j'), Modifiers::CTRL);
        ambigu.bind_chord(vec![a, b], Action::FoldAll);
        ambigu.bind_chord(vec![a, b, c], Action::UnfoldAll);
        assert_eq!(ambigu.resolve_chord(&[a], b), ChordResolution::Pending);
        assert_eq!(
            ambigu.resolve_chord(&[a, b], c),
            ChordResolution::Action(Action::UnfoldAll)
        );
        assert_eq!(ambigu.binding_for_chord(&[a, b]), Some(&Action::FoldAll));
        // Posisi LSP dari offset tengah emoji dijepit ke awalnya.
        let state = editor("a🌴b");
        assert_eq!(state.byte_to_lsp_position(3), LspPosition::new(0, 1));
        assert_eq!(state.byte_to_lsp_position(5), LspPosition::new(0, 3));
        // Keymap kosong tidak mengikat apa pun selain karakter.
        let empty = Keymap::empty();
        assert_eq!(empty.resolve(KeyEvent::plain(KeyCode::Left)), None);
        assert_eq!(
            empty.resolve(KeyEvent::plain(KeyCode::Char('a'))),
            Some(Action::InsertChar('a'))
        );
    }

    #[test]
    fn crlf_aksi_baris_dan_enter_tidak_merusak_eol() {
        let mut state = editor("satu\r\ndua\r\ntiga");
        assert_eq!(state.line_ending(), LineEnding::Crlf);

        // SelectLine mencakup "\r\n".
        state.set_selection(Selection::cursor(7));
        state.apply(Action::SelectLine);
        assert_eq!(state.selected_text(), "dua\r\n");

        // DeleteLine menghapus "\r\n" tanpa sisa '\r'.
        state.apply(Action::DeleteLine);
        assert_eq!(state.text(), "satu\r\ntiga");

        // DeleteLine pada baris terakhir ikut menghapus "\r\n" sebelumnya.
        state.set_selection(Selection::cursor(8));
        state.apply(Action::DeleteLine);
        assert_eq!(state.text(), "satu");

        // DeleteToLineEnd di ujung baris menghapus seluruh "\r\n".
        let mut state = editor("satu\r\ndua");
        state.set_selection(Selection::cursor(4));
        state.apply(Action::DeleteToLineEnd);
        assert_eq!(state.text(), "satudua");

        // DuplicateLineOrSelection memakai "\r\n".
        let mut state = editor("satu\r\ndua");
        state.set_selection(Selection::cursor(1));
        state.apply(Action::DuplicateLineOrSelection);
        assert_eq!(state.text(), "satu\r\nsatu\r\ndua");

        // MoveLineUp/Down memakai "\r\n".
        let mut state = editor("satu\r\ndua\r\ntiga");
        state.set_selection(Selection::cursor(7));
        state.apply(Action::MoveLineUp);
        assert_eq!(state.text(), "dua\r\nsatu\r\ntiga");
        state.apply(Action::MoveLineDown);
        assert_eq!(state.text(), "satu\r\ndua\r\ntiga");

        // InsertLineBelow / Above memakai "\r\n".
        let mut state = editor("    a\r\nb");
        state.set_selection(Selection::cursor(5));
        state.apply(Action::InsertLineBelow);
        assert_eq!(state.text(), "    a\r\n    \r\nb");
        state.apply(Action::InsertLineAbove);
        assert_eq!(state.text(), "    a\r\n    \r\n    \r\nb");

        // Enter (newline_plan) memakai "\r\n".
        let mut state = editor("fn f() {\r\n}");
        state.set_selection(Selection::cursor(8));
        state.apply(Action::Insert("\n".to_owned()));
        assert_eq!(state.text(), "fn f() {\r\n    \r\n}");
    }

    #[test]
    fn multi_cursor_primary_index_dipertahankan() {
        let mut state = editor("aa bb\ncc dd\nee ff");
        // Dua kursor pada baris berbeda; jadikan yang kedua sebagai primer.
        state.set_selection(Selection::cursor(1));
        state.add_cursor(10);
        assert_eq!(state.selection_set().primary_index(), 1);
        assert_eq!(state.selection().head, 10);

        // Gerak horizontal & word mempertahankan primary_index.
        state.apply(Action::MoveLeft { extend: false });
        assert_eq!(state.selection_set().primary_index(), 1);
        assert_eq!(state.selection().head, 9);
        state.apply(Action::MoveWordLeft { extend: false });
        assert_eq!(state.selection_set().primary_index(), 1);
        assert_eq!(state.selection().head, 6);

        // Gerak vertikal mempertahankan primary_index.
        state.apply(Action::MoveDown { extend: false });
        assert_eq!(state.selection_set().primary_index(), 1);
        assert_eq!(state.selection().head, 12);
    }

    #[test]
    fn add_next_occurrence_reversed_dan_batas_kata() {
        // Selection reversed tidak ditambahkan sebagai duplikat.
        let mut state = editor("foo bar foo");
        state.set_selection(Selection::new(3, 0));
        state.apply(Action::AddNextOccurrence);
        assert_eq!(state.cursor_count(), 2);
        // Panggilan berikutnya melingkar dan TIDAK menduplikasi 0..3.
        state.apply(Action::AddNextOccurrence);
        assert_eq!(state.cursor_count(), 2);

        // Bila selection adalah kata utuh, lewati substring di dalam kata lebih panjang.
        let mut state = editor("foo foobar foo");
        state.set_selection(Selection::new(0, 3));
        state.apply(Action::AddNextOccurrence);
        assert_eq!(state.cursor_count(), 2);
        assert_eq!(state.selections()[1].range(), 11..14);
    }

    #[test]
    fn toggle_line_comment_block_aware() {
        // Campuran berkomentar & belum -> comment semua baris non-kosong.
        let mut state = editor("// a\nb\n\nc");
        state.set_selection(Selection::new(0, state.buffer().len_bytes()));
        state.apply(Action::ToggleLineComment);
        assert_eq!(state.text(), "// // a\n// b\n\n// c");

        // Semua non-kosong berkomentar -> uncomment semua baris non-kosong.
        state.set_selection(Selection::new(0, state.buffer().len_bytes()));
        state.apply(Action::ToggleLineComment);
        assert_eq!(state.text(), "// a\nb\n\nc");
    }

    #[test]
    fn auto_close_dan_newline_plan_ketat() {
        // Tidak auto-close tepat sebelum identifier.
        let mut state = editor("foo");
        state.set_selection(Selection::cursor(0));
        state.apply(Action::InsertChar('('));
        assert_eq!(state.text(), "(foo");
        let mut state = editor("foo");
        state.set_selection(Selection::cursor(0));
        state.apply(Action::InsertChar('"'));
        assert_eq!(state.text(), "\"foo");

        // Tidak hapus kedua kutip bila ada kutip ekstra/tidak seimbang.
        let mut state = editor("\"\"\"");
        state.set_selection(Selection::cursor(1));
        state.apply(Action::DeleteBackward);
        assert_eq!(state.text(), "\"\"");

        // Pasangan bracket tidak cocok `(}` tidak dipecah jadi 3 baris.
        let mut state = editor("(}");
        state.set_selection(Selection::cursor(1));
        state.apply(Action::Insert("\n".to_owned()));
        assert_eq!(state.text(), "(\n    }");

        // YAML (komentar `#`, bukan Python) tidak auto-indent sesudah `:`.
        let mut yaml = EditorState::with_text("kunci:", Language::Yaml);
        yaml.set_selection(Selection::cursor(6));
        yaml.apply(Action::Insert("\n".to_owned()));
        assert_eq!(yaml.text(), "kunci:\n");
    }

    #[test]
    fn minimap_cache_diinvalidasi_oleh_capture_override_dan_style() {
        let mut state = editor("fn main() {}");
        let _ = state.minimap_texture();
        state.set_capture_override("keyword", Color::rgb(10, 20, 30));
        assert!(state.minimap_cache.texture().is_none());
        let _ = state.minimap_texture();
        state.set_capture_style("keyword", TokenStyle::default());
        assert!(state.minimap_cache.texture().is_none());
    }
}
