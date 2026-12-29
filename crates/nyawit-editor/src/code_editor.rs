//! Widget editor kode iced native, tanpa adapter.
//!
//! [`CodeEditor`] adalah widget iced sungguhan
//! (`iced::advanced::widget::Widget`): ia menggambar gutter nomor
//! baris, highlight sintaksis, kursor multi, selection, baris aktif,
//! penanda lipatan, titik diagnostik, dan bilah gulir langsung dari
//! [`EditorState`], lalu menerjemahkan keyboard/mouse menjadi
//! [`CodeEditorEvent`]. Aplikasi menerapkan event itu ke state-nya:
//!
//! ```ignore
//! match event {
//!     CodeEditorEvent::Action(action) => { state.apply(action); }
//!     CodeEditorEvent::SetSelection(selection) => state.set_selection(selection),
//!     CodeEditorEvent::Scroll(delta) => {
//!         scroll_line = apply_scroll_delta(
//!             scroll_line,
//!             delta,
//!             state.buffer().line_count(),
//!         );
//!     }
//! }
//! ```
//!
//! Tampilan dan perilaku mengikuti panel editor GPUI sebelum migrasi
//! (acuan `docs/previews/code-editor.png`): font monospace 13px,
//! tinggi baris `font * 1.55`, gutter selebar 66px berisi batang git,
//! titik diagnostik, nomor baris 11px, dan penanda lipatan `▾`/`▸`,
//! padding teks 10px, kursor 2px setinggi `font + 3`, chip `…` pada
//! baris terlipat, chip pesan diagnostik di ujung baris, salin/potong
//! baris penuh saat selection kosong, klik ganda pilih kata, klik
//! tiga kali pilih baris, Alt+klik tambah kursor, Shift+klik perluas
//! selection, drag per karakter/kata/baris, dan roda mouse 3 baris
//! per takik.
//!
//! Kontrol keyboard sepenuhnya dari [`Keymap`] yang bisa
//! dikustomisasi aplikasi lewat [`CodeEditor::with_keymap`]: ikat
//! ulang action apa pun, hapus ikatan, atau buat urutan tombol
//! (chord, mis. Ctrl+K Ctrl+0 melipat semua). Keymap bawaan
//! bergaya editor modern: gerak kata/baris/dokumen/halaman dengan
//! Shift untuk selection, smart-home, Tab/Shift+Tab
//! indent-outdent, hapus kata/baris/tepi baris, duplikat/pindah/
//! gabung/sisip baris, Ctrl+/ komentar, fold/unfold di kursor dan
//! semua, lompat/pilih isi bracket, Ctrl+D kemunculan berikutnya,
//! multi-kursor atas/bawah dan akhir baris, pisah selection per
//! baris. Ikatan Ctrl berlaku juga untuk Cmd/Meta. Yang tetap di
//! widget hanya salin/potong/tempel clipboard dan penerusan tombol
//! aplikasi; keduanya kalah bila aplikasi mengikat tombol itu
//! sendiri di keymap.
//!
//! `scroll_line` bersifat terkendali (controlled) seperti adapter
//! lama: widget menerbitkan [`CodeEditorEvent::Scroll`] dan aplikasi
//! menerapkannya (jepit dengan [`apply_scroll_delta`]). Tetapi
//! tampilan tidak lagi bergantung penuh pada aplikasi: widget
//! melacak baris visual pertama yang efektif di dalam dirinya,
//! sehingga roda mouse, seret bilah gulir, minimap, dan kepala
//! sticky tetap menggulir sampai baris visual terakhir walaupun
//! aplikasi mengabaikan event gulir atau menjepitnya per baris
//! buffer (yang tidak bisa menyatakan baris lanjutan soft-wrap).
//! Begitu kursor berpindah (Enter, tempel, Ctrl+End, PageDown,
//! klik) dan jatuh di luar viewport, widget menggeser tampilan
//! mengikuti kursor berdasarkan tinggi widget yang sebenarnya,
//! bukan perkiraan aplikasi. Aplikasi yang menerapkan event gulir
//! dan menjaga kursor terlihat dengan [`ensure_visible_scroll`]
//! (jumlah baris dari [`CodeEditor::visible_rows`] pada tinggi
//! editor sebenarnya) tetap menjadi sumber kebenaran: perubahan
//! `scroll_line`/`scroll_row` dari luar yang bukan hasil event
//! widget selalu menang atas pelacakan internal. Menggulir dengan
//! roda menjauhi kursor tidak dibatalkan selama kursor tidak
//! berpindah, dan roda yang sudah mentok di tepi dokumen tidak
//! ditangkap widget, sehingga halaman induk yang bisa digulir
//! tetap menerima gulirnya.
//!
//! Bantuan LSP digambar widget dari model yang dipasok aplikasi:
//! inlay hint ([`CodeEditor::inlay_hints`]) sebagai teks sisipan
//! non-buffer yang menggeser teks sesudahnya (kolom kursor, seleksi,
//! dan klik mouse memperhitungkannya; klik pada hint mendarat di
//! offset sisipannya, klik ganda pada hint memilih kata yang
//! dianotasinya), popup bantuan tanda tangan
//! ([`CodeEditor::signature_help`]) di atas baris jangkar dengan
//! parameter aktif disorot, dan menu code action
//! ([`CodeEditor::code_action_menu`]) di bawah baris jangkar.
//! Mengetik karakter pemicu (bawaan `(` dan `,`, bisa diganti lewat
//! [`CodeEditor::signature_trigger_chars`]) menerbitkan
//! [`CodeEditorEvent::SignatureHelpRequested`] sesudah sisipan;
//! kurung tutup, Backspace/Delete/Enter selagi popup tampil
//! menerbitkan [`CodeEditorEvent::SignatureHelpRetrigger`], Escape
//! menutupnya lewat [`CodeEditorEvent::SignatureHelpDismissed`].
//! Ctrl+. menerbitkan [`CodeEditorEvent::CodeActionRequested`], dan
//! selagi menu code action terbuka ↑/↓/Enter/Tab/Escape diteruskan
//! sebagai [`CodeEditorEvent::CodeActionKey`]. Popup yang terbuka
//! mengambil tombol navigasinya mendahului chord dan ikatan
//! keymap; sisipan/hapus dari ikatan keymap menerbitkan event
//! bantuan tanda tangan yang sama seperti mengetiknya. Aplikasi yang
//! berbicara ke server bahasa dan memperbarui model-model itu;
//! widget tidak pernah mengubah buffer untuk bantuan ini.
//!
//! Yang tidak bisa sama persis dengan panel lama, karena widget ini
//! hanya area kode (bukan panel showcase utuh): bilah tab, toolbar,
//! bilah cari/ganti, popup penyelesaian, masukan go-to-line, dan
//! bilah status adalah tanggung jawab aplikasi;
//! Ctrl+S/Ctrl+F/Ctrl+H/Ctrl+G/Ctrl+Space dan Ctrl+=/Ctrl+-
//! diteruskan tanpa ditangkap supaya aplikasi yang menanganinya
//! (action-nya tersedia: [`Action::GoToLine`],
//! [`Action::FindNext`], dan pencarian di [`EditorState`]). Minimap tersedia lewat
//! [`CodeEditor::show_minimap`] (bawaan mati). Kursor digambar
//! sebagai overlay, bukan menyisip di aliran teks seperti GPUI lama
//! (teks sesudah kursor tidak bergeser 2px), dan tidak berkedip,
//! sama seperti lama. Font kode memakai `Font::MONOSPACE` bawaan
//! iced (font bernama JetBrains Mono/Inter tidak terdaftar di semua
//! mesin sehingga fallback proporsional membuat teks renggang);
//! lebar karakter tetap `0.6 * font_size`, bukan shaping per glyph, jadi
//! karakter lebar ganda dihitung 2 sel dan emoji/karakter gabungan
//! bisa meleset satu sel. Keadaan terlipat disamakan dari
//! [`EditorState::folded_lines_snapshot`], jadi melipat lewat
//! action/menu aplikasi ikut terlihat widget.
//!
//! Soft-wrap ([`SoftWrap`], dari state atau
//! [`CodeEditor::soft_wrap`]) memutus baris panjang menjadi baris
//! visual: gambar, kursor, seleksi, preedit IME, klik, dan navigasi
//! atas/bawah semuanya mengikuti baris visual itu. Dengan wrap,
//! host sebaiknya mengendalikan gulir per baris visual lewat
//! [`CodeEditor::scroll_row`] dan [`ensure_visible_scroll_row`];
//! `scroll_line` lama tetap bekerja sebagai baris buffer pertama.
//! Minimap menggambar tekstur token highlight asli (cache per versi
//! buffer), dan [`CodeEditor::sticky_scroll`] menempelkan kepala
//! scope di atas viewport saat digulir.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;
use std::sync::{Arc, OnceLock};

use iced::advanced::clipboard::{self, Clipboard};
use iced::advanced::input_method::{self, InputMethod};
use iced::advanced::layout::{self, Layout};
use iced::advanced::mouse;
use iced::advanced::renderer::{self, Renderer as _};
use iced::advanced::text::{self, Renderer as _};
use iced::advanced::widget::operation::Focusable;
use iced::advanced::widget::tree::{self, Tree};
use iced::advanced::widget::{Id, Operation, Widget};
use iced::advanced::Shell;
use iced::font::{Family, Style as FontStyle, Weight};
use iced::keyboard::{key, Event as KeyboardEvent, Key, Modifiers as IcedModifiers};
use iced::time::Instant;
use iced::{
    alignment, Border, Color as IcedColor, Element, Event, Font, Length, Pixels, Point, Rectangle,
    Size,
};

use nyawit_editor_theme::fonts::{bundled_fonts_available, INTER_FAMILY, JETBRAINS_MONO_FAMILY};

use crate::wrap::{char_cells, is_zero_width, visual_column, VisualLineMap};
use crate::{
    compute_fold_ranges, indent_guides, matching_bracket, signature_context_for_char,
    sticky_headers, sticky_scopes, Action, BracketPair, ChordResolution, CodeActionMenu, Color,
    DiagnosticSeverity, EditorInlayHint, EditorState, FoldRange, HighlightSpan, InlayHintKind,
    KeyCode, KeyEvent, Keymap, LanguageRegistry, MinimapTexture, Modifiers, Selection,
    SignatureHelpPopup, SoftWrap, StickyScope, Theme, DEFAULT_SIGNATURE_TRIGGER_CHARS,
};

/// Peristiwa yang diterbitkan [`CodeEditor`] ke aplikasi.
#[derive(Debug, Clone, PartialEq)]
pub enum CodeEditorEvent {
    /// Terapkan action ini dengan [`EditorState::apply`].
    Action(Action),
    /// Atur selection primer dengan [`EditorState::set_selection`]
    /// (klik, drag, smart-home, dan persiapan indent/duplikat/hapus
    /// baris yang disusul [`CodeEditorEvent::Action`]).
    SetSelection(Selection),
    /// Gulir viewport sebesar delta baris ini (positif ke bawah),
    /// dijepit aplikasi ke `0..=baris_terakhir`.
    Scroll(f32),
    /// Tombol navigasi popup penyelesaian saat
    /// [`CodeEditor::completion_mode`] aktif; aplikasi yang
    /// menggerakkan popup-nya (editor tidak ikut bergerak/terisi).
    CompletionKey(CompletionKey),
    /// Karakter pemicu bantuan tanda tangan baru disisipkan
    /// (bawaan `(` atau `,`); aplikasi meminta
    /// `textDocument/signatureHelp` ke server lalu menampilkan
    /// [`SignatureHelpPopup`]-nya.
    SignatureHelpRequested {
        /// Karakter pemicu yang baru diketik.
        trigger: char,
    },
    /// Isi berubah selagi popup bantuan tanda tangan tampil
    /// (kurung tutup, Backspace/Delete, Enter); aplikasi meminta
    /// ulang bantuan dan menutup popup bila server membalas
    /// `null`.
    SignatureHelpRetrigger,
    /// Escape selagi popup bantuan tanda tangan tampil; aplikasi
    /// menutup popup-nya (fokus editor tidak dilepas).
    SignatureHelpDismissed,
    /// Ctrl+. ditekan; aplikasi meminta `textDocument/codeAction`
    /// untuk seleksi/kursor dan diagnostik yang bersinggungan,
    /// lalu membuka [`CodeActionMenu`]-nya.
    CodeActionRequested,
    /// Tombol navigasi menu code action selagi menu terbuka;
    /// aplikasi yang menggerakkan menu-nya (editor tidak ikut
    /// bergerak/terisi), sama seperti [`CompletionKey`].
    CodeActionKey(CompletionKey),
}

/// Tombol yang diteruskan ke popup penyelesaian aplikasi.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompletionKey {
    /// Panah atas: saran sebelumnya.
    Previous,
    /// Panah bawah: saran berikutnya.
    Next,
    /// Enter/Tab: terima saran terpilih.
    Accept,
    /// Escape: tutup popup tanpa menerima.
    Dismiss,
}

/// Diagnostik tampilan yang dipasok aplikasi ke widget (titik gutter
/// dan chip pesan di ujung baris), seperti daftar diagnostik panel
/// lama. Tanpa ini widget membaca diagnostik LSP dari state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditorDiagnostic {
    /// Baris berbasis nol.
    pub line: usize,
    /// Tingkat keparahan diagnostik.
    pub severity: DiagnosticSeverity,
    /// Pesan diagnostik yang ditampilkan pada chip.
    pub message: String,
}

fn default_keymap() -> Arc<Keymap> {
    static DEFAULT_KEYMAP: OnceLock<Arc<Keymap>> = OnceLock::new();
    Arc::clone(DEFAULT_KEYMAP.get_or_init(|| Arc::new(Keymap::default_keymap())))
}

/// Widget editor kode iced native di atas satu [`EditorState`].
///
/// Dibangun per frame seperti widget iced lain:
/// `CodeEditor::new(&state).scroll_line(scroll).height(Length::Fill)`,
/// lalu `.view()` atau langsung `.into()` menjadi [`Element`].
pub struct CodeEditor<'a> {
    state: &'a EditorState,
    keymap: Arc<Keymap>,
    scroll_line: usize,
    width: Length,
    height: Length,
    font_size: f32,
    autofocus: bool,
    id: Option<Id>,
    relative_numbers: bool,
    base_lines: Option<&'a [String]>,
    show_find_highlights: bool,
    show_scrollbar: bool,
    show_minimap: bool,
    completion_mode: bool,
    diagnostics: Option<&'a [EditorDiagnostic]>,
    soft_wrap: Option<SoftWrap>,
    scroll_row: Option<usize>,
    sticky_scroll: bool,
    sticky_max_headers: usize,
    inlay_hints: &'a [EditorInlayHint],
    signature_help: Option<&'a SignatureHelpPopup>,
    code_action_menu: Option<&'a CodeActionMenu>,
    signature_trigger_chars: &'a str,
}

impl<'a> CodeEditor<'a> {
    /// Membuat editor untuk `state` dengan keymap bawaan, font 13px
    /// (sama seperti panel lama), lebar dan tinggi `Length::Fill`.
    pub fn new(state: &'a EditorState) -> Self {
        Self {
            state,
            keymap: default_keymap(),
            scroll_line: 0,
            width: Length::Fill,
            height: Length::Fill,
            font_size: 13.0,
            autofocus: false,
            id: None,
            relative_numbers: false,
            base_lines: None,
            show_find_highlights: true,
            show_scrollbar: true,
            show_minimap: false,
            completion_mode: false,
            diagnostics: None,
            soft_wrap: None,
            scroll_row: None,
            sticky_scroll: false,
            sticky_max_headers: 4,
            inlay_hints: &[],
            signature_help: None,
            code_action_menu: None,
            signature_trigger_chars: DEFAULT_SIGNATURE_TRIGGER_CHARS,
        }
    }

    /// Memakai keymap khusus menggantikan keymap bawaan.
    pub fn with_keymap(mut self, keymap: Keymap) -> Self {
        self.keymap = Arc::new(keymap);
        self
    }

    /// Baris dokumen pertama yang ditampilkan (terkendali aplikasi).
    pub fn scroll_line(mut self, scroll_line: usize) -> Self {
        self.scroll_line = scroll_line;
        self
    }

    /// Lebar widget.
    pub fn width(mut self, width: impl Into<Length>) -> Self {
        self.width = width.into();
        self
    }

    /// Tinggi widget.
    pub fn height(mut self, height: impl Into<Length>) -> Self {
        self.height = height.into();
        self
    }

    /// Ukuran font kode; dijepit ke 8..=36 untuk zoom dan aksesibilitas.
    pub fn font_size(mut self, font_size: f32) -> Self {
        self.font_size = if font_size.is_finite() {
            font_size.clamp(8.0, 36.0)
        } else {
            13.0
        };
        self
    }

    /// Fokus keyboard sejak pertama tampil, seperti showcase lama
    /// yang membuka panel editor dalam keadaan fokus.
    pub fn autofocus(mut self, autofocus: bool) -> Self {
        self.autofocus = autofocus;
        self
    }

    /// Identitas widget untuk operasi fokus iced
    /// (`iced::advanced::widget::operate`).
    pub fn id(mut self, id: impl Into<Id>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Nomor baris relatif terhadap baris kursor (tombol Rel lama).
    pub fn relative_numbers(mut self, relative: bool) -> Self {
        self.relative_numbers = relative;
        self
    }

    /// Baris dasar pembanding batang git di gutter: baris yang
    /// berubah berwarna peringatan, baris baru berwarna aksen,
    /// persis `editor_base_lines` panel lama. Tanpa ini batang git
    /// tidak digambar.
    pub fn with_base_lines(mut self, base_lines: &'a [String]) -> Self {
        self.base_lines = Some(base_lines);
        self
    }

    /// Tampilkan highlight kecocokan pencarian dari
    /// [`EditorState::find_state`]; panel lama hanya menampilkannya
    /// saat bilah cari terbuka, jadi aplikasi bisa mematikannya
    /// saat bilah cari tertutup.
    pub fn show_find_highlights(mut self, show: bool) -> Self {
        self.show_find_highlights = show;
        self
    }

    /// Tampilkan bilah gulir 6px di tepi kanan seperti panel lama.
    pub fn show_scrollbar(mut self, show: bool) -> Self {
        self.show_scrollbar = show;
        self
    }

    /// Tampilkan minimap 64px di tepi kanan seperti panel lama
    /// (klik batang minimap menggulir ke baris itu).
    pub fn show_minimap(mut self, show: bool) -> Self {
        self.show_minimap = show;
        self
    }

    /// Mode popup penyelesaian: saat aktif, ↑/↓/Enter/Tab/Escape
    /// diteruskan sebagai [`CodeEditorEvent::CompletionKey`] dan
    /// tidak menggerakkan kursor/menyisipkan baris baru, persis
    /// intersepsi popup pada panel lama.
    pub fn completion_mode(mut self, active: bool) -> Self {
        self.completion_mode = active;
        self
    }

    /// Diagnostik tampilan dari aplikasi (titik gutter + chip pesan),
    /// menggantikan diagnostik LSP state bila diberikan.
    pub fn diagnostics(mut self, diagnostics: &'a [EditorDiagnostic]) -> Self {
        self.diagnostics = Some(diagnostics);
        self
    }

    /// Inlay hint tampilan dari aplikasi, digambar sebagai teks
    /// sisipan non-buffer pada offset byte masing-masing (teks
    /// sesudahnya bergeser; hint tidak masuk buffer/selection).
    /// Urutan bebas; widget mengurutkannya per baris. Lebar hint
    /// ikut menentukan pemutusan soft-wrap dan kolom kursor/klik,
    /// jadi hint dan wrap konsisten satu sama lain; host yang
    /// menggulir per baris visual ([`CodeEditor::scroll_row`])
    /// sebaiknya membangun petanya dengan
    /// [`VisualLineMap::build_with_inlays`] agar jumlah baris
    /// visualnya sama dengan yang digambar widget.
    pub fn inlay_hints(mut self, inlay_hints: &'a [EditorInlayHint]) -> Self {
        self.inlay_hints = inlay_hints;
        self
    }

    /// Popup bantuan tanda tangan aplikasi; digambar di atas baris
    /// jangkarnya selagi terbuka, dan Escape/kurung tutup
    /// diteruskan sebagai event pemicu ulang/penutup.
    pub fn signature_help(mut self, signature_help: &'a SignatureHelpPopup) -> Self {
        self.signature_help = Some(signature_help);
        self
    }

    /// Menu code action aplikasi; digambar di bawah baris
    /// jangkarnya selagi terbuka, dan tombol navigasinya
    /// diteruskan sebagai [`CodeEditorEvent::CodeActionKey`].
    pub fn code_action_menu(mut self, code_action_menu: &'a CodeActionMenu) -> Self {
        self.code_action_menu = Some(code_action_menu);
        self
    }

    /// Karakter pemicu bantuan tanda tangan, biasanya dari
    /// `signatureHelpProvider.triggerCharacters` server; bawaan
    /// `"(,"`.
    pub fn signature_trigger_chars(mut self, trigger_chars: &'a str) -> Self {
        self.signature_trigger_chars = trigger_chars;
        self
    }

    fn signature_popup_open(&self) -> bool {
        self.signature_help.is_some_and(SignatureHelpPopup::is_open)
    }

    fn code_action_menu_open(&self) -> bool {
        self.code_action_menu.is_some_and(CodeActionMenu::is_open)
    }

    /// Jumlah baris yang muat pada tinggi dan ukuran font tertentu,
    /// untuk [`ensure_visible_scroll`] di sisi aplikasi.
    pub fn visible_rows(height: f32, font_size: f32) -> usize {
        let font_size = if font_size.is_finite() {
            font_size.clamp(8.0, 36.0)
        } else {
            13.0
        };
        let height = if height.is_finite() { height } else { 0.0 };
        let line_height = (font_size * 1.55).round();
        (((height - 16.0) / line_height).floor() as usize).max(1)
    }

    /// Mode soft-wrap widget, menimpa mode dari state. Tanpa ini
    /// widget mengikuti [`EditorState::soft_wrap`].
    pub fn soft_wrap(mut self, soft_wrap: SoftWrap) -> Self {
        self.soft_wrap = Some(soft_wrap);
        self
    }

    /// Baris visual pertama yang ditampilkan (terkendali aplikasi).
    /// Inilah satuan gulir yang tepat saat soft-wrap aktif:
    /// [`CodeEditorEvent::Scroll`] lalu berdelta baris visual, dan
    /// host menjaga kursor terlihat dengan
    /// [`ensure_visible_scroll_row`]. Tanpa ini gulir memakai
    /// `scroll_line` (baris buffer) seperti sebelumnya.
    pub fn scroll_row(mut self, scroll_row: usize) -> Self {
        self.scroll_row = Some(scroll_row);
        self
    }

    /// Tempelkan kepala scope/fungsi di atas viewport saat digulir
    /// (sticky scroll). Bawaan mati; klik kepala menempel menggulir
    /// kembali ke baris kepalanya.
    pub fn sticky_scroll(mut self, sticky: bool) -> Self {
        self.sticky_scroll = sticky;
        self
    }

    /// Jumlah kepala scope menempel terbanyak (yang terdalam
    /// dipertahankan). Bawaan 4.
    pub fn sticky_max_headers(mut self, max_headers: usize) -> Self {
        self.sticky_max_headers = max_headers;
        self
    }

    /// Label aksesibel editor: bahasa, posisi kursor, jumlah
    /// kursor, dan jumlah diagnostik. Crate ini tidak bergantung
    /// pada katalog komponen, jadi labelnya teks siap baca;
    /// aplikasi yang memakai `nyawit-components` bisa membungkusnya
    /// menjadi `Semantics` sendiri.
    pub fn accessibility_label(&self) -> String {
        let position = self.state.cursor_position();
        let cursors = self.state.selections().len();
        let diagnostics = self.diagnostics.map_or(0, |items| items.len());
        format!(
            "CodeEditor {}, baris {} kolom {}, {} kursor, {} diagnostik, {} baris",
            self.state.language_id().as_str(),
            position.line + 1,
            position.column + 1,
            cursors,
            diagnostics,
            self.state.buffer().line_count(),
        )
    }

    /// Mengubah widget menjadi [`Element`] iced.
    pub fn view(self) -> Element<'a, CodeEditorEvent> {
        Element::new(self)
    }

    fn tab_size(&self) -> usize {
        self.state
            .language_config()
            .map_or(4, |config| config.indent.size.max(1))
    }

    fn metrics(&self) -> Metrics {
        let density = self.state.theme().density;
        let font_size = density.sp(self.font_size);
        let line_height = (font_size * 1.55).round();
        let line_count = self.state.buffer().line_count();
        let gutter_width = gutter_width_for_lines(line_count, density);
        let digits = line_count.to_string().len().max(2) as f32;
        let number_font = density.sp(11.0);
        let number_width = digits * number_font * 0.6;
        let git_width = density.dp(3.0);
        let dot_diameter = density.dp(6.0);
        let fold_width = density.dp(12.0);
        let inner = gutter_width - density.dp(5.0);
        let gap = ((inner - (git_width + dot_diameter + number_width + fold_width)) / 3.0)
            .max(density.dp(2.0));
        let dot_center_x = git_width + gap + dot_diameter / 2.0;
        let number_right_x = git_width + gap + dot_diameter + gap + number_width;
        let fold_x = number_right_x + gap;
        Metrics {
            font_size,
            line_height,
            char_width: font_size * 0.6,
            gutter_width,
            text_x: gutter_width + density.dp(10.0),
            pad_top: density.dp(8.0),
            number_font,
            small_font: density.sp(10.5),
            git_width,
            dot_diameter,
            dot_center_x,
            number_right_x,
            fold_x,
            fold_width,
            scrollbar_width: if self.show_scrollbar {
                density.dp(6.0)
            } else {
                0.0
            },
            minimap_width: if self.show_minimap {
                density.dp(64.0)
            } else {
                0.0
            },
            dp: density.density,
        }
    }

    fn cache_valid(&self, cache: &Cache) -> bool {
        let buffer = self.state.buffer();
        cache.version == buffer.version()
            && cache.text_len == buffer.len_bytes()
            && cache.line_count == buffer.line_count()
            && cache.tab_size == self.tab_size()
            && cache.language == self.state.language_id().as_str()
            && cache.theme == *self.state.theme()
            && Arc::ptr_eq(&cache.registry, self.state.registry())
    }

    fn build_cache(&self) -> Cache {
        let buffer = self.state.buffer();
        let text = self.state.text();
        let highlights = self
            .state
            .registry()
            .highlight(&text, self.state.language_id());
        let (pairs, tab_size) = match self.state.language_config() {
            Some(config) => (config.brackets.clone(), config.indent.size.max(1)),
            None => (BracketPair::DEFAULTS.to_vec(), 4),
        };
        let folds = compute_fold_ranges(&text, &pairs, tab_size, &highlights);
        // Tekstur minimap hanya dibangun ketika minimap aktif.
        let minimap = if self.show_minimap {
            Some(build_minimap_texture(self.state, &text, &highlights))
        } else {
            None
        };
        let mut line_starts = vec![0_usize];
        for (index, byte) in text.bytes().enumerate() {
            if byte == b'\n' {
                line_starts.push(index + 1);
            }
        }
        Cache {
            version: buffer.version(),
            text_len: buffer.len_bytes(),
            line_count: buffer.line_count(),
            tab_size,
            language: self.state.language_id().as_str().to_owned(),
            theme: self.state.theme().clone(),
            registry: Arc::clone(self.state.registry()),
            text,
            highlights,
            folds,
            line_starts,
            minimap,
        }
    }

    fn document<'b>(&self, cache: Option<&'b Cache>) -> Document<'b> {
        if let Some(cache) = cache.filter(|cache| self.cache_valid(cache)) {
            return Document {
                text: Cow::Borrowed(&cache.text),
                highlights: Cow::Borrowed(cache.highlights.as_slice()),
                folds: Cow::Borrowed(cache.folds.as_slice()),
                line_starts: Cow::Borrowed(cache.line_starts.as_slice()),
                minimap: cache.minimap.as_ref().map(Cow::Borrowed),
            };
        }
        let built = self.build_cache();
        Document {
            text: Cow::Owned(built.text),
            highlights: Cow::Owned(built.highlights),
            folds: Cow::Owned(built.folds),
            line_starts: Cow::Owned(built.line_starts),
            minimap: built.minimap.map(Cow::Owned),
        }
    }

    fn refresh_cache(&self, internal: &mut Internal) {
        let valid = internal
            .cache
            .as_ref()
            .is_some_and(|cache| self.cache_valid(cache));
        if !valid {
            internal.cache = Some(self.build_cache());
            internal.visual_cache = None;
            internal.sticky_cache = None;
        } else if self.show_minimap {
            if let Some(cache) = internal.cache.as_mut() {
                if cache.minimap.is_none() {
                    cache.minimap = Some(build_minimap_texture(
                        self.state,
                        &cache.text,
                        &cache.highlights,
                    ));
                }
            }
        }
    }
}

impl<'a> From<CodeEditor<'a>> for Element<'a, CodeEditorEvent> {
    fn from(editor: CodeEditor<'a>) -> Self {
        editor.view()
    }
}

/// Menjaga baris kursor tetap terlihat, persis
/// `ensure_cursor_visible` adapter lama: mengembalikan
/// `scroll_line` baru untuk aplikasi terapkan sesudah action.
pub fn ensure_visible_scroll(scroll_line: usize, cursor_line: usize, visible_rows: usize) -> usize {
    let visible_rows = visible_rows.max(1);
    if cursor_line < scroll_line {
        cursor_line
    } else if cursor_line >= scroll_line.saturating_add(visible_rows) {
        cursor_line.saturating_add(1).saturating_sub(visible_rows)
    } else {
        scroll_line
    }
}

/// Pasangan [`ensure_visible_scroll`] untuk gulir per baris visual
/// ([`CodeEditor::scroll_row`]): menjaga baris visual kursor tetap
/// terlihat. Baris visual kursor didapat dari
/// [`VisualLineMap::row_for_offset`]; bila inlay hint tampil,
/// bangun peta dengan [`VisualLineMap::build_with_inlays`] (peta
/// [`EditorState::visual_line_map`] tidak mengenal hint widget)
/// agar baris visualnya sama dengan yang digambar.
pub fn ensure_visible_scroll_row(
    scroll_row: usize,
    cursor_row: usize,
    visible_rows: usize,
) -> usize {
    ensure_visible_scroll(scroll_row, cursor_row, visible_rows)
}

/// Nilai gulir terbesar untuk dokumen dengan `total_units` satuan
/// gulir (baris buffer untuk `scroll_line`, baris visual untuk
/// [`CodeEditor::scroll_row`]): baris terakhir boleh menjadi baris
/// pertama yang ditampilkan, jadi batasnya `total_units - 1`.
pub fn max_scroll_line(total_units: usize) -> usize {
    total_units.saturating_sub(1)
}

/// Menerapkan delta [`CodeEditorEvent::Scroll`] ke nilai gulir
/// aplikasi, dijepit ke `0..=max_scroll_line(total_units)` di kedua
/// ujung. Inilah penjepitan yang benar di sisi aplikasi: menjepit
/// hanya ke bawah (`.max(0.0)`) membiarkan nilai lari melewati
/// akhir dokumen, dan menjepit per baris buffer saat soft-wrap
/// aktif tidak bisa menyatakan baris lanjutan (widget tetap
/// menggulir tampilannya sendiri dalam kasus itu).
pub fn apply_scroll_delta(current: usize, delta: f32, total_units: usize) -> usize {
    if !delta.is_finite() {
        return current.min(max_scroll_line(total_units));
    }
    (current as f32 + delta)
        .clamp(0.0, max_scroll_line(total_units) as f32)
        .round() as usize
}

/// Jumlah baris yang digerakkan PageUp/PageDown pada viewport
/// berkapasitas `capacity_rows` baris penuh: satu halaman penuh
/// dikurangi satu baris tumpang tindih sebagai konteks, tidak
/// pernah nol.
fn page_rows(capacity_rows: usize) -> usize {
    capacity_rows.saturating_sub(1).max(1)
}

/// Baris visual tujuan gulir roda dari `start_row` sebesar
/// `whole_delta` baris (positif ke bawah), dijepit ke
/// `0..=baris_terakhir`. `None` bila sudah mentok di tepi itu:
/// pemanggil tidak boleh menangkap event rodanya, agar halaman
/// induk yang bisa digulir tetap bisa bergerak.
fn wheel_scroll_target(start_row: usize, whole_delta: isize, row_count: usize) -> Option<usize> {
    if whole_delta == 0 || row_count == 0 {
        return None;
    }
    let target = (start_row as isize + whole_delta).clamp(0, row_count as isize - 1) as usize;
    (target != start_row).then_some(target)
}

/// Kolom geser mendatar tujuan dari `h_offset` sebesar
/// `whole_delta` kolom (positif ke kanan), dijepit ke
/// `0..=max_column`. `None` bila sudah mentok, sama seperti
/// [`wheel_scroll_target`].
fn horizontal_scroll_target(
    h_offset: usize,
    whole_delta: isize,
    max_column: usize,
) -> Option<usize> {
    if whole_delta == 0 {
        return None;
    }
    let target = (h_offset as isize + whole_delta).clamp(0, max_column as isize) as usize;
    (target != h_offset).then_some(target)
}

/// Geometri thumb bilah gulir: `(offset_y, tinggi)` di dalam trek
/// setinggi `track_height`. Tinggi thumb sebanding kapasitas
/// viewport terhadap seluruh baris visual (tetap selama menggulir,
/// tidak menyusut saat baris terakhir mendekat), dan posisinya
/// sebanding `start_row / (total_rows - 1)`, persis kebalikan
/// pemetaan klik/seret [`scrollbar_target`], sehingga thumb
/// mencapai dasar trek tepat saat baris terakhir menjadi baris
/// pertama yang ditampilkan.
fn scrollbar_thumb(
    track_height: f32,
    capacity_rows: usize,
    total_rows: usize,
    start_row: usize,
    min_thumb_height: f32,
) -> (f32, f32) {
    if track_height <= 0.0 || total_rows == 0 {
        return (0.0, 0.0);
    }
    let ratio = (capacity_rows.max(1) as f32 / total_rows as f32).clamp(0.0, 1.0);
    let thumb_height = (track_height * ratio)
        .max(min_thumb_height)
        .min(track_height);
    let position = if total_rows <= 1 {
        0.0
    } else {
        (start_row.min(total_rows - 1) as f32 / (total_rows - 1) as f32).clamp(0.0, 1.0)
    };
    (
        position * (track_height - thumb_height).max(0.0),
        thumb_height,
    )
}

/// Nilai gulir yang dikendalikan aplikasi: `(scroll_row,
/// scroll_line)` persis seperti diberikan ke widget.
type HostScroll = (Option<usize>, usize);

/// Pelacak gulir internal widget di atas nilai terkendali
/// aplikasi.
///
/// `override_row` adalah baris visual pertama pilihan widget
/// sendiri (roda, bilah gulir, minimap, sticky, seret seleksi,
/// atau mengikuti kursor). Ia dipakai selama aplikasi belum
/// menyusulnya: bila aplikasi menerapkan [`CodeEditorEvent::Scroll`]
/// persis seperti yang diterbitkan widget (`predicted_host`),
/// tampilan sudah sama dan override boleh bertahan; bila aplikasi
/// mengubah nilai gulirnya ke nilai lain (lompat ke hasil cari,
/// membuka dokumen lain), perubahan luar itu menang dan override
/// dibuang. Tanpa pelacak ini, satu baris buffer yang terputus
/// soft-wrap menjadi seratus baris visual tidak pernah bisa
/// digulir turun lewat `scroll_line`, karena satuan aplikasi
/// menjepitnya ke jumlah baris buffer.
#[derive(Debug, Default)]
struct ScrollTracker {
    override_row: Option<usize>,
    last_host: Option<HostScroll>,
    predicted_host: Option<HostScroll>,
    last_cursor_head: Option<usize>,
    last_cursor_row: Option<usize>,
    last_capacity: Option<usize>,
}

impl ScrollTracker {
    /// Menyamakan pelacak dengan nilai gulir aplikasi pada layout
    /// ini. Perubahan luar yang bukan hasil event widget membuang
    /// override; nilai yang sama seperti sebelumnya berarti
    /// aplikasi mengabaikan atau menjepit event gulir widget,
    /// sehingga override tetap berlaku.
    fn sync_host(&mut self, host: HostScroll) {
        if let Some(last) = self.last_host {
            if host != last && Some(host) != self.predicted_host {
                self.override_row = None;
            }
        }
        self.last_host = Some(host);
        self.predicted_host = None;
    }

    /// Baris visual pertama yang efektif ditampilkan.
    fn effective_start(&self, host_row: usize, row_count: usize) -> usize {
        let last = row_count.saturating_sub(1);
        self.override_row
            .map_or(host_row.min(last), |row| row.min(last))
    }

    /// Mencatat gulir pilihan widget beserta nilai aplikasi yang
    /// diharapkan bila aplikasi menerapkan event-nya.
    fn set_override(&mut self, row: usize, predicted_host: HostScroll) {
        self.override_row = Some(row);
        self.predicted_host = Some(predicted_host);
    }

    /// Menggeser tampilan mengikuti kursor bila kursor berpindah
    /// (atau viewport menyusut) dan baris visual kursor jatuh di
    /// luar `capacity_rows` baris penuh yang terlihat. Baris
    /// visual kursor yang berubah tanpa kursor berpindah juga
    /// diikuti: inlay hint yang datang/pergi atau soft-wrap yang
    /// berubah lebarnya memutus ulang baris dan bisa mendorong
    /// kursor keluar viewport. Layout pertama hanya mencatat
    /// posisi, agar gulir awal pilihan aplikasi dihormati.
    /// Menggulir menjauhi kursor tidak dibatalkan: tanpa
    /// perpindahan kursor maupun baris visualnya, fungsi ini diam.
    fn reveal_cursor(
        &mut self,
        cursor_head: usize,
        cursor_row: Option<usize>,
        capacity_rows: usize,
        host_row: usize,
        row_count: usize,
    ) {
        let cursor_moved = self
            .last_cursor_head
            .is_some_and(|last| last != cursor_head);
        let cursor_row_moved = self
            .last_cursor_row
            .is_some_and(|last| Some(last) != cursor_row);
        let viewport_shrank = self.last_capacity.is_some_and(|last| capacity_rows < last);
        self.last_cursor_head = Some(cursor_head);
        if cursor_row.is_some() {
            self.last_cursor_row = cursor_row;
        }
        self.last_capacity = Some(capacity_rows);
        if !cursor_moved && !cursor_row_moved && !viewport_shrank {
            return;
        }
        let Some(cursor_row) = cursor_row else {
            return;
        };
        let capacity = capacity_rows.max(1);
        let start = self.effective_start(host_row, row_count);
        if cursor_row < start || cursor_row >= start + capacity {
            self.override_row = Some(ensure_visible_scroll(start, cursor_row, capacity));
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct Metrics {
    font_size: f32,
    line_height: f32,
    char_width: f32,
    gutter_width: f32,
    text_x: f32,
    pad_top: f32,
    number_font: f32,
    small_font: f32,
    git_width: f32,
    dot_diameter: f32,
    dot_center_x: f32,
    number_right_x: f32,
    fold_x: f32,
    fold_width: f32,
    scrollbar_width: f32,
    minimap_width: f32,
    dp: f32,
}

impl Metrics {
    fn dp(&self, value: f32) -> f32 {
        value * self.dp
    }

    fn rows_for_height(&self, height: f32) -> usize {
        (((height - self.pad_top * 2.0) / self.line_height).ceil() as usize).max(1)
    }

    /// Baris yang muat penuh (tidak terpotong tepi bawah) pada
    /// tinggi ini: kapasitas yang dipakai mengikuti kursor,
    /// PageUp/PageDown, dan rasio thumb bilah gulir. Baris
    /// sebagian di tepi bawah tetap digambar oleh
    /// [`Metrics::rows_for_height`], tetapi kursor tidak boleh
    /// berhenti di baris yang hanya terlihat separuh.
    fn full_rows_for_height(&self, height: f32) -> usize {
        if !height.is_finite() || self.line_height <= 0.0 {
            return 1;
        }
        (((height - self.pad_top) / self.line_height).floor() as usize).max(1)
    }

    fn code_right(&self, bounds: Rectangle) -> f32 {
        bounds.x + bounds.width - self.scrollbar_width - self.minimap_width
    }
}

struct Cache {
    version: u64,
    text_len: usize,
    line_count: usize,
    tab_size: usize,
    language: String,
    theme: Theme,
    registry: Arc<LanguageRegistry>,
    text: String,
    highlights: Vec<HighlightSpan>,
    folds: Vec<FoldRange>,
    line_starts: Vec<usize>,
    minimap: Option<MinimapTexture>,
}

struct Document<'a> {
    text: Cow<'a, str>,
    highlights: Cow<'a, [HighlightSpan]>,
    folds: Cow<'a, [FoldRange]>,
    line_starts: Cow<'a, [usize]>,
    minimap: Option<Cow<'a, MinimapTexture>>,
}

struct StickyCache {
    version: u64,
    text_len: usize,
    tab_size: usize,
    language: String,
    scopes: Vec<StickyScope>,
}

fn gutter_width_for_lines(line_count: usize, density: crate::Density) -> f32 {
    let digits = line_count.to_string().len().max(2) as f32;
    let number_font = density.sp(11.0);
    let number_width = digits * number_font * 0.6;
    let git_width = density.dp(3.0);
    let dot_diameter = density.dp(6.0);
    let fold_width = density.dp(12.0);
    let min_gap = density.dp(4.0);
    let min_gutter = density.dp(66.0);
    let required =
        git_width + dot_diameter + number_width + fold_width + min_gap * 3.0 + density.dp(5.0);
    min_gutter.max(required.ceil())
}

fn build_minimap_texture(
    state: &EditorState,
    text: &str,
    highlights: &[HighlightSpan],
) -> MinimapTexture {
    let theme = state.theme();
    let registry = state.registry();
    MinimapTexture::build(
        text,
        state.buffer().version(),
        highlights,
        theme.foreground,
        |span| registry.resolve_color(span, theme),
    )
}

fn normalize_line_endings(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\r', "\n")
}

impl Document<'_> {
    fn line_count(&self) -> usize {
        self.line_starts.len()
    }

    fn line_range(&self, line: usize) -> Range<usize> {
        let start = self
            .line_starts
            .get(line)
            .copied()
            .unwrap_or(self.text.len());
        let mut end = self
            .line_starts
            .get(line + 1)
            .map_or(self.text.len(), |next| next.saturating_sub(1));
        if end > start && self.text.as_bytes().get(end - 1) == Some(&b'\r') {
            end -= 1;
        }
        start..end.max(start)
    }

    fn line_text(&self, line: usize) -> &str {
        &self.text[self.line_range(line)]
    }

    fn line_of(&self, offset: usize) -> usize {
        match self.line_starts.binary_search(&offset) {
            Ok(line) => line,
            Err(next) => next.saturating_sub(1),
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum DragMode {
    Char {
        anchor: usize,
    },
    Word {
        anchor_start: usize,
        anchor_end: usize,
    },
    Line {
        anchor_start: usize,
        anchor_end: usize,
    },
}

struct Internal {
    focused: bool,
    window_focused: bool,
    dragging: Option<DragMode>,
    last_click: Option<(Instant, Point, u8)>,
    modifiers: IcedModifiers,
    folded: BTreeSet<usize>,
    h_offset: usize,
    preedit: Option<String>,
    cache: Option<Cache>,
    wheel_accum: f32,
    h_wheel_accum: f32,
    scrollbar_drag_offset: Option<f32>,
    goal_columns: Vec<Option<usize>>,
    visual_cache: Option<VisualCache>,
    sticky_cache: Option<StickyCache>,
    scroll: ScrollTracker,
    pending_chord: Vec<KeyEvent>,
    last_state_folded: Option<BTreeSet<usize>>,
    pending_fold_sync: bool,
}

/// Peta baris visual tersimpan beserta kunci keabsahannya: versi
/// buffer, panjang teks, kolom putus, himpunan lipatan, dan lebar
/// inlay hint (hint berubah tanpa teks berubah tetap membatalkan
/// peta, karena lebarnya menentukan pemutusan baris).
struct VisualCache {
    version: u64,
    text_len: usize,
    wrap_column: Option<usize>,
    folded: BTreeSet<usize>,
    inlays: Vec<(usize, usize)>,
    map: VisualLineMap,
}

impl Default for Internal {
    fn default() -> Self {
        Self {
            focused: false,
            window_focused: true,
            dragging: None,
            last_click: None,
            modifiers: IcedModifiers::empty(),
            folded: BTreeSet::new(),
            h_offset: 0,
            preedit: None,
            cache: None,
            wheel_accum: 0.0,
            h_wheel_accum: 0.0,
            scrollbar_drag_offset: None,
            goal_columns: Vec::new(),
            visual_cache: None,
            sticky_cache: None,
            scroll: ScrollTracker::default(),
            pending_chord: Vec::new(),
            last_state_folded: None,
            pending_fold_sync: false,
        }
    }
}

impl Focusable for Internal {
    fn is_focused(&self) -> bool {
        self.focused
    }

    fn focus(&mut self) {
        self.focused = true;
    }

    fn unfocus(&mut self) {
        self.focused = false;
        self.dragging = None;
        self.scrollbar_drag_offset = None;
        // Urutan chord yang menunggu tidak boleh hidup lagi saat
        // editor fokus kembali entah kapan.
        self.pending_chord.clear();
        self.last_click = None;
    }
}

fn iced_color(color: Color) -> IcedColor {
    IcedColor::from_rgba8(color.r, color.g, color.b, f32::from(color.a) / 255.0)
}

fn blend(a: Color, b: Color, amount: f32) -> Color {
    let mix = |x: u8, y: u8| (f32::from(x) + (f32::from(y) - f32::from(x)) * amount).round() as u8;
    Color::rgba(mix(a.r, b.r), mix(a.g, b.g), mix(a.b, b.b), a.a)
}

fn with_alpha(color: IcedColor, alpha: f32) -> IcedColor {
    IcedColor { a: alpha, ..color }
}

fn severity_color(severity: DiagnosticSeverity, theme: &crate::Theme) -> Color {
    match severity {
        DiagnosticSeverity::Error => theme.syntax.error,
        DiagnosticSeverity::Warning => theme.syntax.number,
        DiagnosticSeverity::Information => theme.accent,
        DiagnosticSeverity::Hint => theme.foreground,
    }
}

fn truncate_chars(text: &str, max_chars: usize) -> String {
    if max_chars == 0 {
        return String::new();
    }
    if text.chars().count() <= max_chars {
        return text.to_owned();
    }
    if max_chars == 1 {
        return "…".to_owned();
    }
    let mut truncated: String = text.chars().take(max_chars - 1).collect();
    while truncated.ends_with(char::is_whitespace) {
        truncated.pop();
    }
    truncated.push('…');
    truncated
}

/// Lebar sel gambar satu inlay hint.
fn hint_cells(hint: &EditorInlayHint) -> usize {
    visual_column(&hint.text, hint.text.len())
}

const fn severity_rank(severity: DiagnosticSeverity) -> u8 {
    match severity {
        DiagnosticSeverity::Error => 0,
        DiagnosticSeverity::Warning => 1,
        DiagnosticSeverity::Information => 2,
        DiagnosticSeverity::Hint => 3,
    }
}

/// Hint terurut menurut offset sisipan untuk pencarian biner
/// per baris saat menggambar.
fn sorted_inlay_hints(hints: &[EditorInlayHint]) -> Vec<&EditorInlayHint> {
    let mut sorted: Vec<&EditorInlayHint> = hints.iter().collect();
    if !sorted.is_sorted_by_key(|hint| hint.offset) {
        sorted.sort_by_key(|hint| hint.offset);
    }
    sorted
}

/// Inlay hint pada satu baris (termasuk tepat di ujung baris) dari
/// irisan hint yang sudah terurut menurut offset.
fn hints_on_sorted_line<'b>(
    sorted_hints: &[&'b EditorInlayHint],
    range: &Range<usize>,
    line_text: &str,
) -> Vec<&'b EditorInlayHint> {
    if sorted_hints.is_empty() {
        return Vec::new();
    }
    let start = sorted_hints.partition_point(|hint| hint.offset < range.start);
    let end = sorted_hints.partition_point(|hint| hint.offset <= range.end);
    sorted_hints[start..end.max(start)]
        .iter()
        .copied()
        .filter(|hint| line_text.is_char_boundary(hint.offset - range.start))
        .collect()
}

/// Inlay hint yang jatuh pada satu baris (termasuk tepat di ujung
/// baris), terurut menurut offset sisipannya.
#[cfg(test)]
fn hints_on_line<'b>(
    hints: &'b [EditorInlayHint],
    range: &Range<usize>,
    line_text: &str,
) -> Vec<&'b EditorInlayHint> {
    let mut line_hints: Vec<&EditorInlayHint> = hints
        .iter()
        .filter(|hint| {
            hint.offset >= range.start
                && hint.offset <= range.end
                && line_text.is_char_boundary(hint.offset - range.start)
        })
        .collect();
    line_hints.sort_by_key(|hint| hint.offset);
    line_hints
}

/// Kolom visual offset byte di dalam baris, termasuk lebar inlay
/// hint yang disisipkan pada atau sebelum offset itu: teks sesudah
/// hint bergeser sejauh lebar hint, dan kursor tepat di offset hint
/// duduk sesudah hint-nya.
fn visual_column_with_hints(
    line: &str,
    byte_in_line: usize,
    line_start: usize,
    hints: &[&EditorInlayHint],
) -> usize {
    let offset = line_start + byte_in_line;
    visual_column(line, byte_in_line)
        + hints
            .iter()
            .filter(|hint| hint.offset <= offset)
            .map(|hint| hint_cells(hint))
            .sum::<usize>()
}

/// Kolom visual offset byte eksklusif di dalam baris: hanya
/// menghitung inlay hint yang disisipkan SEBELUM offset itu, agar
/// highlight rentang `[start, end)` tidak menutupi chip inlay hint
/// non-buffer yang berada tepat di `end`.
fn visual_column_with_hints_before(
    line: &str,
    byte_in_line: usize,
    line_start: usize,
    hints: &[&EditorInlayHint],
) -> usize {
    let offset = line_start + byte_in_line;
    visual_column(line, byte_in_line)
        + hints
            .iter()
            .filter(|hint| hint.offset < offset)
            .map(|hint| hint_cells(hint))
            .sum::<usize>()
}

/// Mengembangkan tab mengikuti tab stop `(col / tab_size + 1) * tab_size`
/// untuk digambar; mengembalikan teks dan kolom visual akhir.
fn expand_tabs(text: &str, start_column: usize, tab_size: usize) -> (String, usize) {
    let tab_size = tab_size.max(1);
    let mut expanded = String::with_capacity(text.len());
    let mut column = start_column;
    for ch in text.chars() {
        match ch {
            '\t' => {
                let next_stop = (column / tab_size + 1) * tab_size;
                for _ in column..next_stop {
                    expanded.push(' ');
                }
                column = next_stop;
            }
            '\r' => {}
            ch => {
                expanded.push(ch);
                column += char_cells(ch);
            }
        }
    }
    (expanded, column)
}

/// Baris buffer yang disembunyikan lipatan internal widget.
fn is_hidden_line(doc: &Document<'_>, folded: &BTreeSet<usize>, line: usize) -> bool {
    doc.folds
        .iter()
        .filter(|range| folded.contains(&range.start_line))
        .any(|range| range.hides(line))
}

/// Kelas karakter untuk seleksi kata (klik ganda, SelectWord,
/// Ctrl+D): kata, spasi sebaris, bracket, kutip, atau tanda baca
/// lain. Rangkaian sekelas dipilih utuh, kecuali bracket yang
/// selalu satu karakter.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum WordClass {
    Word,
    Space,
    Bracket,
    Quote,
    Punct,
    Emoji,
}

/// Karakter dasar emoji/piktograf beserta penggabungnya (ZWJ,
/// pemilih variasi, pengubah warna kulit): satu rangkaian emoji
/// gabungan seperti keluarga ZWJ dipilih utuh saat klik ganda,
/// bukan terbelah di ZWJ-nya yang berkelas kata.
fn is_emoji_char(ch: char) -> bool {
    matches!(ch as u32,
        0x200D
        | 0xFE0F
        | 0x203C | 0x2049 | 0x3030 | 0x303D | 0x3297 | 0x3299
        | 0x2300..=0x23FF
        | 0x2600..=0x27BF
        | 0x1F000..=0x1FAFF)
}

/// Benar bila `ch` bagian dari kata: huruf/angka Unicode,
/// underscore, dan tanda gabung yang menempel pada karakter
/// dasarnya (mis. aksen gabungan pada "cafe\u{301}"), supaya
/// identifier Unicode tidak terbelah di tanda gabungnya.
pub(crate) fn is_word_char(ch: char) -> bool {
    ch == '_'
        || ch.is_alphanumeric()
        || (is_zero_width(ch) && !ch.is_control() && ch != '\u{200b}' && ch != '\u{feff}')
}

fn word_class_of(ch: char) -> WordClass {
    if is_emoji_char(ch) {
        WordClass::Emoji
    } else if is_word_char(ch) {
        WordClass::Word
    } else if ch == ' ' || ch == '\t' {
        WordClass::Space
    } else if matches!(ch, '(' | ')' | '[' | ']' | '{' | '}') {
        WordClass::Bracket
    } else if matches!(ch, '"' | '\'' | '`') {
        WordClass::Quote
    } else {
        WordClass::Punct
    }
}

fn snap_offset(text: &str, offset: usize) -> usize {
    let mut offset = offset.min(text.len());
    while offset > 0 && !text.is_char_boundary(offset) {
        offset -= 1;
    }
    offset
}

/// Memperluas rentang sekelas `class` yang memuat `offset`
/// (offset boleh di tengah rentang atau tepat di tepinya).
fn expand_class_run(text: &str, offset: usize, class: WordClass) -> (usize, usize) {
    if class == WordClass::Bracket {
        // Bracket selalu satu karakter: klik ganda pada "(" tidak
        // ikut memilih ")" atau ";" di sebelahnya.
        let after = text[offset..].chars().next();
        if after.is_some_and(|ch| word_class_of(ch) == WordClass::Bracket) {
            return (offset, offset + after.map_or(0, char::len_utf8));
        }
        let before = text[..offset].chars().next_back();
        if let Some(ch) = before.filter(|ch| word_class_of(*ch) == WordClass::Bracket) {
            return (offset - ch.len_utf8(), offset);
        }
        return (offset, offset);
    }
    let mut start = offset;
    while start > 0 {
        let prev = text[..start]
            .char_indices()
            .next_back()
            .map_or(0, |(index, _)| index);
        let ch = text[prev..start].chars().next().unwrap_or('\0');
        if word_class_of(ch) != class {
            break;
        }
        start = prev;
    }
    let mut end = offset;
    while end < text.len() {
        let ch = text[end..].chars().next().unwrap_or('\0');
        if word_class_of(ch) != class {
            break;
        }
        end += ch.len_utf8();
    }
    (start, end)
}

/// Token angka yang memuat `offset`, bila ada: "3.14", "1.2.3",
/// dan "1.5e-3" dipilih utuh dari klik di bagian mana pun
/// (termasuk titik, huruf eksponen, dan tanda eksponennya).
/// Identifier yang mengandung angka ("abc123", "123abc") bukan
/// token angka dan dikembalikan `None` agar dipilih sebagai kata.
fn numeric_token_at(text: &str, offset: usize, allow_end: bool) -> Option<(usize, usize)> {
    let bytes = text.as_bytes();
    if offset > text.len() {
        return None;
    }
    let in_window =
        |byte: u8| byte.is_ascii_digit() || matches!(byte, b'.' | b'_' | b'e' | b'E' | b'+' | b'-');
    let mut window_start = offset.min(text.len());
    while window_start > 0 && in_window(bytes[window_start - 1]) {
        window_start -= 1;
    }
    let mut window_end = offset.min(text.len());
    while window_end < text.len() && in_window(bytes[window_end]) {
        window_end += 1;
    }
    // Menempel pada identifier: ini kata, bukan angka lepas.
    if window_start > 0
        && text[..window_start]
            .chars()
            .next_back()
            .is_some_and(is_word_char)
    {
        return None;
    }
    if window_end < text.len() && text[window_end..].chars().next().is_some_and(is_word_char) {
        return None;
    }
    let is_digit = |index: usize| bytes.get(index).is_some_and(u8::is_ascii_digit);
    let mut index = window_start;
    while index < window_end {
        // Angka diawali titik desimal (".5") adalah token utuh,
        // termasuk saat titiknya yang diklik.
        let leading_dot = bytes.get(index) == Some(&b'.') && is_digit(index + 1);
        if !is_digit(index) && !leading_dot {
            index += 1;
            continue;
        }
        let token_start = index;
        if leading_dot {
            index += 1;
        }
        while is_digit(index) || bytes.get(index) == Some(&b'_') {
            index += 1;
        }
        // Bagian desimal berulang: "3.14", "1.2.3".
        while bytes.get(index) == Some(&b'.') && is_digit(index + 1) {
            index += 1;
            while is_digit(index) || bytes.get(index) == Some(&b'_') {
                index += 1;
            }
        }
        // Eksponen opsional: "1.5e-3", "2e10".
        if matches!(bytes.get(index), Some(b'e' | b'E')) {
            let mut probe = index + 1;
            if matches!(bytes.get(probe), Some(b'+' | b'-')) {
                probe += 1;
            }
            if is_digit(probe) {
                index = probe;
                while is_digit(index) || bytes.get(index) == Some(&b'_') {
                    index += 1;
                }
            }
        }
        if token_start <= offset && (offset < index || (allow_end && offset == index)) {
            return Some((token_start, index));
        }
    }
    None
}

/// Rentang kata persis di `offset` untuk SelectWord/Ctrl+D dan
/// perluasan seret per kata: kelas karakter yang disentuh
/// diperluas sejauh kelas yang sama, tidak melompat ke kata
/// tetangga. Kata di kedua sisi offset menang atas tanda baca
/// atau spasi, sehingga kursor tepat di akhir kata tetap memilih
/// kata itu. Angka desimal dipilih utuh (lihat
/// token angka utuh).
pub fn word_range_at(text: &str, offset: usize) -> (usize, usize) {
    let offset = snap_offset(text, offset);
    if let Some(token) = numeric_token_at(text, offset, true) {
        return token;
    }
    let before = text[..offset].chars().next_back();
    let after = text[offset..].chars().next();
    let class = match (before, after) {
        (_, Some(ch)) if word_class_of(ch) == WordClass::Word => WordClass::Word,
        (Some(ch), _) if word_class_of(ch) == WordClass::Word => WordClass::Word,
        (_, Some(ch)) if word_class_of(ch) == WordClass::Emoji => WordClass::Emoji,
        (Some(ch), _) if word_class_of(ch) == WordClass::Emoji => WordClass::Emoji,
        (_, Some(ch)) if ch != '\n' && ch != '\r' => word_class_of(ch),
        (Some(ch), _) if ch != '\n' && ch != '\r' => word_class_of(ch),
        _ => return (offset, offset),
    };
    expand_class_run(text, offset, class)
}

/// Rentang seleksi klik ganda pada glyph yang dimulai di
/// `glyph_offset`: kelas glyph yang benar-benar diklik yang
/// dipilih, bukan kata tetangganya. Klik ganda pada "+" di
/// "a+b" memilih "+", pada spasi memilih rangkaian spasi itu,
/// pada bracket memilih bracket itu saja, dan pada titik
/// desimal memilih angka utuhnya. `fallback_offset` (offset
/// kursor hasil pembulatan klik) dipakai bila glyph yang diklik
/// adalah newline atau di luar teks (klik area kosong sesudah
/// akhir baris).
fn word_range_clicked(text: &str, glyph_offset: usize, fallback_offset: usize) -> (usize, usize) {
    let glyph_offset = snap_offset(text, glyph_offset);
    let Some(ch) = text[glyph_offset..].chars().next() else {
        return word_range_at(text, fallback_offset);
    };
    if ch == '\n' || ch == '\r' {
        return word_range_at(text, fallback_offset);
    }
    if let Some(token) = numeric_token_at(text, glyph_offset, false) {
        return token;
    }
    let class = word_class_of(ch);
    expand_class_run(text, glyph_offset, class)
}

fn next_click_count(last: Option<(Instant, Point, u8)>, now: Instant, point: Point) -> u8 {
    match last {
        Some((last_time, last_point, count))
            if now.duration_since(last_time).as_millis() < 400
                && point.distance(last_point) < 5.0 =>
        {
            if count >= 3 {
                1
            } else {
                count + 1
            }
        }
        _ => 1,
    }
}

fn line_selection_bounds(doc: &Document<'_>, offset: usize) -> (usize, usize) {
    let line = doc.line_of(offset.min(doc.text.len()));
    let range = doc.line_range(line);
    let mut end = range.end;
    if end < doc.text.len() {
        let bytes = doc.text.as_bytes();
        if bytes.get(end) == Some(&b'\r') {
            end += 1;
        }
        if bytes.get(end) == Some(&b'\n') {
            end += 1;
        }
        end = end.min(doc.text.len());
    }
    (range.start, end)
}

/// Jumlah batang minimap yang digambar: proporsional terhadap tinggi
/// widget dan tidak melebihi jumlah baris terlihat dokumen.
fn minimap_capacity(total_lines: usize, height: f32, metrics: &Metrics) -> usize {
    let by_height = (((height - metrics.dp(6.0)) / metrics.dp(6.0)).floor() as usize).max(1);
    total_lines.min(by_height)
}

/// Baris buffer yang tidak disembunyikan lipatan.
fn visible_buffer_lines(doc: &Document<'_>, folded: &BTreeSet<usize>) -> Vec<usize> {
    let total = doc.line_count();
    (0..total)
        .filter(|line| !is_hidden_line(doc, folded, *line))
        .collect()
}

/// Baris tujuan klik/seret bilah gulir pada ordinat `y`, sebanding
/// dengan posisi thumb yang digambar.
#[cfg(test)]
fn scrollbar_target(bounds: Rectangle, total_lines: usize, y: f32) -> usize {
    if total_lines <= 1 || bounds.height <= 0.0 {
        return 0;
    }
    let fraction = ((y - bounds.y) / bounds.height).clamp(0.0, 1.0);
    (fraction * (total_lines - 1) as f32).round() as usize
}

/// Baris tujuan seret thumb bilah gulir dari posisi tepi atas thumb
/// `thumb_top_y` (menghormati offset pegangan kursor di dalam thumb).
fn scrollbar_target_with_thumb(
    bounds: Rectangle,
    thumb_height: f32,
    total_lines: usize,
    thumb_top_y: f32,
) -> usize {
    if total_lines <= 1 {
        return 0;
    }
    let travel = bounds.height - thumb_height;
    if travel <= 0.0 {
        return 0;
    }
    let fraction = ((thumb_top_y - bounds.y) / travel).clamp(0.0, 1.0);
    (fraction * (total_lines - 1) as f32).round() as usize
}

fn fill_rect(renderer: &mut iced::Renderer, bounds: Rectangle, color: IcedColor) {
    if bounds.width <= 0.0 || bounds.height <= 0.0 {
        return;
    }
    renderer.fill_quad(
        renderer::Quad {
            bounds,
            ..renderer::Quad::default()
        },
        color,
    );
}

fn fill_rounded(
    renderer: &mut iced::Renderer,
    bounds: Rectangle,
    color: IcedColor,
    radius: f32,
    border_color: IcedColor,
) {
    renderer.fill_quad(
        renderer::Quad {
            bounds,
            border: Border {
                color: border_color,
                width: 1.0,
                radius: radius.into(),
            },
            ..renderer::Quad::default()
        },
        color,
    );
}

#[allow(clippy::too_many_arguments)]
fn draw_text(
    renderer: &mut iced::Renderer,
    content: String,
    position: Point,
    width: f32,
    font_size: f32,
    line_height: f32,
    font: Font,
    color: IcedColor,
    align_x: text::Alignment,
    clip: Rectangle,
) {
    if content.is_empty() {
        return;
    }
    renderer.fill_text(
        text::Text {
            content,
            bounds: Size::new(width.max(0.0), line_height),
            size: Pixels(font_size),
            line_height: text::LineHeight::Absolute(Pixels(line_height)),
            font,
            align_x,
            align_y: alignment::Vertical::Center,
            shaping: text::Shaping::Advanced,
            wrapping: text::Wrapping::None,
        },
        position,
        color,
        clip,
    );
}

/// Potong teks segmen (tab sudah diekspansi) ke jendela kolom
/// terlihat `[first_column, end_column)`. Segmen baris sangat
/// panjang yang digambar utuh dari posisi jauh di kiri bocor
/// melintasi widget lain karena clip renderer teks tidak menahan
/// glif di luar clip; jadi yang digambar hanya potongan terlihat.
/// Mengembalikan teks potongan dan kolom tampil awalnya. Karakter
/// lebar yang terpotong di tepi diganti spasi selebar sisa
/// terlihatnya; tanda gabung tanpa karakter dasar terlihat dibuang.
fn clip_segment_to_columns(
    expanded: &str,
    start_column: usize,
    first_column: usize,
    end_column: usize,
) -> (String, usize) {
    let mut column = start_column;
    let mut out = String::new();
    let mut out_start = first_column.max(start_column);
    let mut base_visible = false;
    for ch in expanded.chars() {
        let cells = char_cells(ch);
        if cells == 0 {
            if base_visible && column <= end_column {
                out.push(ch);
            }
            continue;
        }
        let char_end = column + cells;
        if char_end <= first_column || column >= end_column {
            base_visible = false;
            column = char_end;
            continue;
        }
        if column < first_column || char_end > end_column {
            // Karakter lebar terpotong tepi jendela: spasi selebar
            // bagian yang terlihat supaya kolom sesudahnya tetap.
            let visible_start = column.max(first_column);
            let visible_end = char_end.min(end_column);
            if out.is_empty() {
                out_start = visible_start;
            }
            for _ in visible_start..visible_end {
                out.push(' ');
            }
            base_visible = false;
        } else {
            if out.is_empty() {
                out_start = column;
            }
            out.push(ch);
            base_visible = true;
        }
        column = char_end;
    }
    (out, out_start)
}

fn draw_squiggly_underline(
    renderer: &mut iced::Renderer,
    x_start: f32,
    x_end: f32,
    y_base: f32,
    color: IcedColor,
    dp: f32,
) {
    if x_end <= x_start {
        return;
    }
    let step = (3.0 * dp).max(2.0);
    let amp = (1.5 * dp).max(1.0);
    let thickness = (1.2 * dp).max(1.0);
    let mut x = x_start;
    let mut up = false;
    while x < x_end {
        let seg_w = step.min(x_end - x);
        let y = if up { y_base - amp } else { y_base };
        fill_rect(
            renderer,
            Rectangle::new(Point::new(x, y), Size::new(seg_w, thickness)),
            color,
        );
        x += seg_w;
        up = !up;
    }
}

fn mono_font(theme: &Theme, bold: bool, italic: bool) -> Font {
    let family = if theme.font_choice.is_bundled() && bundled_fonts_available() {
        Family::Name(JETBRAINS_MONO_FAMILY)
    } else {
        Font::MONOSPACE.family
    };
    Font {
        family,
        weight: if bold { Weight::Bold } else { Weight::Normal },
        style: if italic {
            FontStyle::Italic
        } else {
            FontStyle::Normal
        },
        ..Font::MONOSPACE
    }
}

fn ui_font(theme: &Theme) -> Font {
    if theme.font_choice.is_bundled() && bundled_fonts_available() {
        Font {
            family: Family::Name(INTER_FAMILY),
            ..Font::DEFAULT
        }
    } else {
        Font::DEFAULT
    }
}

/// Menggambar satu inlay hint pada posisi `x`, baris atas `y`:
/// petunjuk parameter sebagai chip berlatar, petunjuk tipe/lainnya
/// sebagai teks redup miring. Lebar gambar persis
/// [`hint_cells`] sel supaya kolom teks sesudahnya konsisten.
fn draw_inlay_hint(
    renderer: &mut iced::Renderer,
    hint: &EditorInlayHint,
    x: f32,
    y: f32,
    metrics: &Metrics,
    theme: &crate::Theme,
    clip: Rectangle,
) {
    let width = hint_cells(hint) as f32 * metrics.char_width;
    if width <= 0.0 || x + width < clip.x || x > clip.x + clip.width {
        return;
    }
    let is_parameter = hint.kind == Some(InlayHintKind::Parameter);
    if is_parameter {
        let chip_height = metrics.line_height - metrics.dp(4.0);
        // Chip dijepit ke area kode supaya tidak menimpa gutter
        // saat hint tergeser mendatar keluar jendela.
        let chip_x = x.max(clip.x);
        let chip_width = (x + width).min(clip.x + clip.width) - chip_x;
        if chip_width > 0.0 {
            fill_rounded(
                renderer,
                Rectangle::new(
                    Point::new(chip_x, y + metrics.dp(2.0)),
                    Size::new(chip_width, chip_height),
                ),
                iced_color(blend(theme.background, theme.accent, 0.16)),
                metrics.dp(4.0),
                iced_color(blend(theme.background, theme.accent, 0.16)),
            );
        }
    }
    draw_text(
        renderer,
        hint.text.clone(),
        Point::new(x, y + metrics.line_height / 2.0),
        width.max(metrics.char_width),
        metrics.font_size,
        metrics.line_height,
        mono_font(theme, false, !is_parameter),
        iced_color(if is_parameter {
            theme.foreground
        } else {
            theme.syntax.comment
        }),
        text::Alignment::Left,
        clip,
    );
}

/// Kotak popup di dekat jangkar: lebar `width` dijepit ke area kode,
/// diletakkan di atas baris jangkar bila `prefer_above` dan ruangnya
/// cukup, selain itu di bawahnya; selalu dijepit ke dalam widget.
fn popup_bounds(
    anchor: Point,
    width: f32,
    height: f32,
    prefer_above: bool,
    bounds: Rectangle,
    code_right: f32,
    metrics: &Metrics,
) -> Rectangle {
    let left = bounds.x + metrics.gutter_width;
    let available = (code_right - left).max(0.0);
    let width = width.min(available).max(0.0);
    let x = anchor.x.clamp(left, (code_right - width).max(left));
    let above_y = anchor.y - height;
    let below_y = anchor.y + metrics.line_height;
    let y = if prefer_above {
        if above_y >= bounds.y {
            above_y
        } else {
            below_y
        }
    } else if below_y + height <= bounds.y + bounds.height {
        below_y
    } else {
        above_y
    };
    let y = y.clamp(bounds.y, (bounds.y + bounds.height - height).max(bounds.y));
    Rectangle::new(Point::new(x, y), Size::new(width, height))
}

fn rects_intersect(a: Rectangle, b: Rectangle) -> bool {
    a.x < b.x + b.width && b.x < a.x + a.width && a.y < b.y + b.height && b.y < a.y + a.height
}

/// Menghitung kotak popup bantuan tanda tangan bila terbuka dan punya label.
fn signature_popup_rect(
    popup: &SignatureHelpPopup,
    anchor: Point,
    bounds: Rectangle,
    code_right: f32,
    metrics: &Metrics,
) -> Option<Rectangle> {
    let segments = popup.label_segments();
    if segments.is_empty() {
        return None;
    }
    let documentation = popup.documentation_lines(2);
    let counter = popup.counter_text();
    let label_cells: usize = segments
        .iter()
        .map(|(text, _)| visual_column(text, text.len()))
        .sum();
    let counter_cells = counter
        .as_ref()
        .map_or(0, |text| visual_column(text, text.len()) + 2);
    let doc_cells = documentation
        .iter()
        .map(|line| visual_column(line, line.len()))
        .max()
        .unwrap_or(0);
    let padding = metrics.dp(8.0);
    let width =
        (label_cells + counter_cells).max(doc_cells) as f32 * metrics.char_width + padding * 2.0;
    let height = metrics.line_height * (1 + documentation.len()) as f32 + metrics.dp(6.0);
    Some(popup_bounds(
        anchor, width, height, true, bounds, code_right, metrics,
    ))
}

/// Menghitung kotak menu code action bila terbuka dan punya item terlihat.
fn code_action_menu_rect(
    menu: &CodeActionMenu,
    anchor: Point,
    bounds: Rectangle,
    code_right: f32,
    metrics: &Metrics,
) -> Option<Rectangle> {
    let visible = menu.visible_range(8);
    if visible.is_empty() {
        return None;
    }
    let padding = metrics.dp(8.0);
    let title_cells = menu
        .items()
        .iter()
        .map(|action| {
            let mut cells = visual_column(&action.title, action.title.len()) + 2;
            if let Some(kind) = &action.kind {
                cells += visual_column(kind, kind.len()) + 2;
            }
            if let Some(reason) = &action.disabled_reason {
                cells += visual_column(reason, reason.len()) + 3;
            }
            cells
        })
        .max()
        .unwrap_or(0);
    let width = title_cells as f32 * metrics.char_width + padding * 2.0;
    let height = metrics.line_height * visible.len() as f32 + metrics.dp(6.0);
    Some(popup_bounds(
        anchor, width, height, false, bounds, code_right, metrics,
    ))
}

/// Menyelesaikan posisi kedua popup agar tidak saling bertumpuk
/// saat salah satunya terbalik di tepi viewport.
fn resolve_popup_rects(
    sig_rect: Option<Rectangle>,
    menu_rect: Option<Rectangle>,
    bounds: Rectangle,
    gap: f32,
) -> (Option<Rectangle>, Option<Rectangle>) {
    let (Some(mut sig), Some(mut menu)) = (sig_rect, menu_rect) else {
        return (sig_rect, menu_rect);
    };
    if rects_intersect(sig, menu) {
        let bottom = bounds.y + bounds.height;
        let menu_below = sig.y + sig.height + gap;
        let sig_above = menu.y - sig.height - gap;
        if menu_below + menu.height <= bottom {
            menu.y = menu_below;
        } else if sig_above >= bounds.y {
            sig.y = sig_above;
        } else if sig.y <= menu.y {
            menu.y = menu_below.clamp(bounds.y, (bottom - menu.height).max(bounds.y));
        } else {
            sig.y = sig_above.clamp(bounds.y, (bottom - sig.height).max(bounds.y));
        }
    }
    (Some(sig), Some(menu))
}

/// Menggambar popup bantuan tanda tangan di kotak `rect`.
fn draw_signature_popup(
    renderer: &mut iced::Renderer,
    popup: &SignatureHelpPopup,
    rect: Rectangle,
    metrics: &Metrics,
    theme: &crate::Theme,
) {
    let segments = popup.label_segments();
    if segments.is_empty() {
        return;
    }
    let documentation = popup.documentation_lines(2);
    let counter = popup.counter_text();
    let padding = metrics.dp(8.0);
    fill_rounded(
        renderer,
        rect,
        iced_color(theme.surface_variant),
        metrics.dp(6.0),
        iced_color(theme.border),
    );
    let inner = Rectangle {
        x: rect.x + padding,
        width: (rect.width - padding * 2.0).max(0.0),
        ..rect
    };
    let mut x = inner.x;
    for (segment, active) in &segments {
        let segment_width = visual_column(segment, segment.len()) as f32 * metrics.char_width;
        draw_text(
            renderer,
            segment.clone(),
            Point::new(x, rect.y + metrics.dp(3.0) + metrics.line_height / 2.0),
            segment_width.max(metrics.char_width),
            metrics.font_size,
            metrics.line_height,
            mono_font(theme, *active, false),
            iced_color(if *active {
                theme.accent
            } else {
                theme.foreground
            }),
            text::Alignment::Left,
            inner,
        );
        x += segment_width;
    }
    if let Some(counter) = counter {
        draw_text(
            renderer,
            counter,
            Point::new(
                inner.x + inner.width,
                rect.y + metrics.dp(3.0) + metrics.line_height / 2.0,
            ),
            inner.width,
            metrics.small_font,
            metrics.line_height,
            ui_font(theme),
            iced_color(theme.syntax.comment),
            text::Alignment::Right,
            inner,
        );
    }
    for (index, line) in documentation.iter().enumerate() {
        draw_text(
            renderer,
            line.clone(),
            Point::new(
                inner.x,
                rect.y
                    + metrics.dp(3.0)
                    + metrics.line_height * (index + 1) as f32
                    + metrics.line_height / 2.0,
            ),
            inner.width,
            metrics.small_font,
            metrics.line_height,
            ui_font(theme),
            iced_color(theme.syntax.comment),
            text::Alignment::Left,
            inner,
        );
    }
}

/// Menggambar menu code action di kotak `rect`.
fn draw_code_action_menu(
    renderer: &mut iced::Renderer,
    menu: &CodeActionMenu,
    rect: Rectangle,
    metrics: &Metrics,
    theme: &crate::Theme,
) {
    let visible = menu.visible_range(8);
    if visible.is_empty() {
        return;
    }
    let padding = metrics.dp(8.0);
    fill_rounded(
        renderer,
        rect,
        iced_color(theme.surface_variant),
        metrics.dp(6.0),
        iced_color(theme.border),
    );
    let selected = menu.selected_index();
    for (row, index) in visible.enumerate() {
        let action = &menu.items()[index];
        let y = rect.y + metrics.dp(3.0) + row as f32 * metrics.line_height;
        if selected == Some(index) {
            fill_rect(
                renderer,
                Rectangle::new(
                    Point::new(rect.x + metrics.dp(3.0), y),
                    Size::new((rect.width - metrics.dp(6.0)).max(0.0), metrics.line_height),
                ),
                iced_color(theme.primary_container),
            );
        }
        let mut title = if action.is_preferred {
            format!("★ {}", action.title)
        } else {
            action.title.clone()
        };
        if let Some(reason) = &action.disabled_reason {
            title.push_str(" — ");
            title.push_str(reason);
        }
        let inner = Rectangle {
            x: rect.x + padding,
            width: (rect.width - padding * 2.0).max(0.0),
            ..rect
        };
        draw_text(
            renderer,
            title,
            Point::new(inner.x, y + metrics.line_height / 2.0),
            inner.width,
            metrics.font_size,
            metrics.line_height,
            ui_font(theme),
            iced_color(if action.is_disabled() {
                theme.syntax.comment
            } else if selected == Some(index) {
                theme.on_primary_container
            } else {
                theme.foreground
            }),
            text::Alignment::Left,
            inner,
        );
        if let Some(kind) = &action.kind {
            draw_text(
                renderer,
                kind.clone(),
                Point::new(inner.x + inner.width, y + metrics.line_height / 2.0),
                inner.width,
                metrics.small_font,
                metrics.line_height,
                ui_font(theme),
                iced_color(theme.syntax.comment),
                text::Alignment::Right,
                inner,
            );
        }
    }
}

impl CodeEditor<'_> {
    fn effective_soft_wrap(&self) -> SoftWrap {
        self.soft_wrap.unwrap_or_else(|| self.state.soft_wrap())
    }

    fn wrap_enabled(&self) -> bool {
        self.effective_soft_wrap().is_enabled()
    }

    /// Lebar area teks dalam sel pada lebar widget ini.
    fn editor_columns(&self, width: f32, metrics: &Metrics) -> usize {
        let text_width = width - metrics.text_x - metrics.scrollbar_width - metrics.minimap_width;
        ((text_width / metrics.char_width).floor() as usize).max(1)
    }

    fn wrap_column(&self, width: f32, metrics: &Metrics) -> Option<usize> {
        self.effective_soft_wrap()
            .wrap_column(Some(self.editor_columns(width, metrics)))
    }

    /// Lebar sel inlay hint saat ini sebagai pasangan
    /// `(offset byte, sel)` untuk peta baris visual.
    fn inlay_widths(&self) -> Vec<(usize, usize)> {
        self.inlay_hints
            .iter()
            .map(|hint| (hint.offset, hint_cells(hint)))
            .collect()
    }

    fn build_visual_map(
        &self,
        doc: &Document<'_>,
        folded: &BTreeSet<usize>,
        width: f32,
        metrics: &Metrics,
    ) -> VisualLineMap {
        VisualLineMap::build_with_inlays(
            &doc.text,
            self.wrap_column(width, metrics),
            |line| is_hidden_line(doc, folded, line),
            &self.inlay_widths(),
        )
    }

    /// Peta baris visual untuk lebar ini, dari cache internal bila
    /// kunci keabsahannya masih cocok.
    fn visual_map<'b>(
        &self,
        doc: &Document<'_>,
        internal: &'b Internal,
        bounds: Rectangle,
        metrics: &Metrics,
    ) -> Cow<'b, VisualLineMap> {
        let wrap_column = self.wrap_column(bounds.width, metrics);
        if let Some(cache) = &internal.visual_cache {
            if cache.version == self.state.buffer().version()
                && cache.text_len == doc.text.len()
                && cache.wrap_column == wrap_column
                && cache.folded == internal.folded
                && cache.inlays == self.inlay_widths()
            {
                return Cow::Borrowed(&cache.map);
            }
        }
        Cow::Owned(self.build_visual_map(doc, &internal.folded, bounds.width, metrics))
    }

    fn refresh_visual_cache(&self, internal: &mut Internal, width: f32, metrics: &Metrics) {
        let doc = self.document(internal.cache.as_ref());
        let wrap_column = self.wrap_column(width, metrics);
        let inlays = self.inlay_widths();
        let valid = internal.visual_cache.as_ref().is_some_and(|cache| {
            cache.version == self.state.buffer().version()
                && cache.text_len == doc.text.len()
                && cache.wrap_column == wrap_column
                && cache.folded == internal.folded
                && cache.inlays == inlays
        });
        if !valid {
            let map = self.build_visual_map(&doc, &internal.folded, width, metrics);
            internal.visual_cache = Some(VisualCache {
                version: self.state.buffer().version(),
                text_len: doc.text.len(),
                wrap_column,
                folded: internal.folded.clone(),
                inlays,
                map,
            });
        }
    }

    /// Nilai gulir terkendali aplikasi saat ini.
    fn host_scroll(&self) -> HostScroll {
        (self.scroll_row, self.scroll_line)
    }

    /// Indeks baris visual pertama menurut satuan gulir aplikasi
    /// saja (`scroll_row` bila diberikan, selain itu baris buffer
    /// `scroll_line`), tanpa pelacakan internal widget.
    fn host_start_row(&self, map: &VisualLineMap) -> usize {
        if let Some(scroll_row) = self.scroll_row {
            return scroll_row.min(map.row_count().saturating_sub(1));
        }
        let total_lines = map.rows().last().map_or(0, |row| row.buffer_line + 1);
        let mut line = self.scroll_line.min(total_lines.saturating_sub(1));
        loop {
            if let Some(row) = map.first_row_of_line(line) {
                return row;
            }
            if line == 0 {
                return 0;
            }
            line -= 1;
        }
    }

    /// Indeks baris visual pertama yang benar-benar ditampilkan:
    /// pilihan internal widget selama aplikasi belum menyusulnya,
    /// selain itu nilai aplikasi. Semua gambar, klik, roda, dan
    /// bilah gulir memakai baris ini agar konsisten.
    fn start_row(&self, map: &VisualLineMap, internal: &Internal) -> usize {
        internal
            .scroll
            .effective_start(self.host_start_row(map), map.row_count())
    }

    /// Indeks baris visual yang terlihat pada tinggi ini.
    fn visible_visual_rows(
        &self,
        map: &VisualLineMap,
        bounds: Rectangle,
        metrics: &Metrics,
        internal: &Internal,
    ) -> Vec<usize> {
        let start = self.start_row(map, internal);
        let max_rows = metrics.rows_for_height(bounds.height);
        (start..(start + max_rows).min(map.row_count())).collect()
    }

    /// Rencana menggulir tampilan ke baris visual `target_row`:
    /// delta [`CodeEditorEvent::Scroll`] dalam satuan aplikasi
    /// (relatif terhadap nilai aplikasi saat ini, agar aplikasi
    /// yang menerapkannya mendarat di satuan tujuan) dan nilai
    /// aplikasi yang diharapkan sesudahnya. Satuan aplikasi
    /// `scroll_line` tidak bisa menyatakan baris lanjutan
    /// soft-wrap; delta-nya berhenti di baris buffer pemiliknya
    /// dan pelacak internal yang membawa baris persisnya.
    fn scroll_publish_plan(&self, map: &VisualLineMap, target_row: usize) -> (f32, HostScroll) {
        let target_row = target_row.min(map.row_count().saturating_sub(1));
        if self.scroll_row.is_some() {
            let current = self.scroll_row.unwrap_or(0);
            (
                target_row as f32 - current as f32,
                (Some(target_row), self.scroll_line),
            )
        } else {
            let target_line = map
                .row(target_row)
                .map_or(self.scroll_line, |row| row.buffer_line);
            (
                target_line as f32 - self.scroll_line as f32,
                (None, target_line),
            )
        }
    }

    fn refresh_sticky_cache(&self, internal: &mut Internal) {
        if !self.sticky_scroll || self.sticky_max_headers == 0 {
            return;
        }
        let version = self.state.buffer().version();
        let tab_size = self.tab_size();
        let language = self.state.language_id().as_str();
        let doc = self.document(internal.cache.as_ref());
        let valid = internal.sticky_cache.as_ref().is_some_and(|cache| {
            cache.version == version
                && cache.text_len == doc.text.len()
                && cache.tab_size == tab_size
                && cache.language == language
        });
        if !valid {
            let scopes = sticky_scopes(&doc.text, &doc.folds);
            let text_len = doc.text.len();
            drop(doc);
            internal.sticky_cache = Some(StickyCache {
                version,
                text_len,
                tab_size,
                language: language.to_owned(),
                scopes,
            });
        }
    }

    /// Kepala scope menempel untuk viewport ini, bila sticky aktif.
    fn sticky_headers_for(
        &self,
        doc: &Document<'_>,
        map: &VisualLineMap,
        internal: &Internal,
    ) -> Vec<StickyScope> {
        if !self.sticky_scroll || self.sticky_max_headers == 0 {
            return Vec::new();
        }
        let first_line = map
            .row(self.start_row(map, internal))
            .map_or(0, |row| row.buffer_line);
        if let Some(cache) = internal.sticky_cache.as_ref().filter(|cache| {
            cache.version == self.state.buffer().version()
                && cache.text_len == doc.text.len()
                && cache.tab_size == self.tab_size()
                && cache.language == self.state.language_id().as_str()
        }) {
            return sticky_headers(&cache.scopes, first_line, self.sticky_max_headers);
        }
        let scopes = sticky_scopes(&doc.text, &doc.folds);
        sticky_headers(&scopes, first_line, self.sticky_max_headers)
    }

    /// Menghitung kotak popup aktif yang sudah diresolusi agar tidak bertumpuk.
    fn active_popup_rects(
        &self,
        doc: &Document<'_>,
        map: &VisualLineMap,
        rows: &[usize],
        bounds: Rectangle,
        metrics: &Metrics,
        internal: &Internal,
    ) -> (Option<Rectangle>, Option<Rectangle>) {
        let sig_open = self.signature_popup_open();
        let menu_open = self.code_action_menu_open();
        if !sig_open && !menu_open {
            return (None, None);
        }
        let code_right = metrics.code_right(bounds);
        let h_offset = if self.wrap_enabled() {
            0
        } else {
            internal.h_offset
        };
        let popup_anchor = |line: usize, column_byte: usize| -> Option<Point> {
            let range = doc.line_range(line);
            let offset = range.start + column_byte.min(range.end - range.start);
            let (row_index, column) = map.display_position(&doc.text, offset)?;
            if map.row(row_index).map(|visual| visual.buffer_line) != Some(line) {
                return None;
            }
            let row = rows.iter().position(|visible| *visible == row_index)?;
            Some(Point::new(
                bounds.x + metrics.text_x + (column as f32 - h_offset as f32) * metrics.char_width,
                bounds.y + metrics.pad_top + row as f32 * metrics.line_height,
            ))
        };
        let sig_rect = self
            .signature_help
            .filter(|popup| popup.is_open())
            .and_then(|popup| {
                let anchor = popup_anchor(popup.anchor_line, popup.anchor_column)?;
                signature_popup_rect(popup, anchor, bounds, code_right, metrics)
            });
        let menu_rect = self
            .code_action_menu
            .filter(|menu| menu.is_open())
            .and_then(|menu| {
                let anchor = popup_anchor(menu.anchor_line, menu.anchor_column)?;
                code_action_menu_rect(menu, anchor, bounds, code_right, metrics)
            });
        resolve_popup_rects(sig_rect, menu_rect, bounds, metrics.dp(2.0))
    }

    /// Baris buffer dan offset byte pada titik mouse, mengikuti
    /// baris visual (baris dijepit ke baris visual terlihat
    /// terakhir, kolom ke batas karakter terdekat).
    fn offset_at(
        &self,
        doc: &Document<'_>,
        internal: &Internal,
        bounds: Rectangle,
        point: Point,
    ) -> (usize, usize) {
        self.offset_at_impl(doc, internal, bounds, point, true)
    }

    /// Offset awal glyph yang benar-benar diklik (kolom sel
    /// dibulatkan ke bawah, bukan ke batas terdekat), untuk
    /// seleksi klik ganda: glyph di sel yang diklik itulah yang
    /// dipilih, juga saat teks panjang sedang tergulir atau
    /// terputus soft-wrap, karena pemetaan baris visualnya sama
    /// dengan yang digambar.
    fn glyph_offset_at(
        &self,
        doc: &Document<'_>,
        internal: &Internal,
        bounds: Rectangle,
        point: Point,
    ) -> usize {
        self.offset_at_impl(doc, internal, bounds, point, false).1
    }

    /// Offset sisipan inlay hint yang benar-benar diklik, bila
    /// titik mouse jatuh di lebar sel hint itu. Klik tunggal pada
    /// hint mendarat di offset sisipannya lewat [`Self::offset_at`];
    /// klik ganda perlu tahu ia mengklik hint, bukan glyph buffer
    /// sesudahnya, agar kata yang dipilih adalah kata yang
    /// dianotasi hint (identifier sebelum hint tipe, argumen
    /// sesudah hint parameter), bukan spasi/tanda baca tetangga.
    fn inlay_hint_offset_at(
        &self,
        doc: &Document<'_>,
        internal: &Internal,
        bounds: Rectangle,
        point: Point,
    ) -> Option<usize> {
        if self.inlay_hints.is_empty() {
            return None;
        }
        let metrics = self.metrics();
        let map = self.visual_map(doc, internal, bounds, &metrics);
        let rows = self.visible_visual_rows(&map, bounds, &metrics, internal);
        let rel_y = point.y - bounds.y - metrics.pad_top;
        if rel_y < 0.0 {
            return None;
        }
        let row = (rel_y / metrics.line_height).floor() as usize;
        let row_index = rows.get(row).copied()?;
        let rel_x = point.x - bounds.x - metrics.text_x;
        if rel_x < 0.0 {
            return None;
        }
        let visual = map.row(row_index)?;
        let line_range = doc.line_range(visual.buffer_line);
        let is_last_row = map
            .row(row_index + 1)
            .is_none_or(|next| next.buffer_line != visual.buffer_line);
        let h_offset = if self.wrap_enabled() {
            0
        } else {
            internal.h_offset
        };
        let target_column = (rel_x / metrics.char_width).floor().max(0.0) as usize + h_offset;
        // Kumpulkan hanya hint di baris visual ini lalu kelompokkan
        // lebar gabungan per offset dalam satu sapuan O(H log H).
        let mut row_hints: Vec<(usize, usize)> = self
            .inlay_hints
            .iter()
            .filter(|hint| {
                hint.offset <= doc.text.len()
                    && doc.text.is_char_boundary(hint.offset)
                    && ((hint.offset >= visual.range.start && hint.offset < visual.range.end)
                        || (is_last_row && hint.offset == line_range.end))
            })
            .map(|hint| (hint.offset, hint_cells(hint)))
            .collect();
        row_hints.sort_by_key(|(offset, _)| *offset);
        let mut index = 0;
        while index < row_hints.len() {
            let offset = row_hints[index].0;
            let mut cells = 0_usize;
            while index < row_hints.len() && row_hints[index].0 == offset {
                cells += row_hints[index].1;
                index += 1;
            }
            if cells == 0 {
                continue;
            }
            let Some((hint_row, column_after)) = map.display_position(&doc.text, offset) else {
                continue;
            };
            // Hint di baris tersembunyi lipatan tidak digambar;
            // row_for_offset menjepitnya ke baris terlihat, jadi
            // baris buffernya harus cocok dengan baris yang diklik.
            if hint_row == row_index
                && map.row(hint_row).map(|v| v.buffer_line) == Some(doc.line_of(offset))
                && target_column + cells >= column_after
                && target_column < column_after
            {
                return Some(offset);
            }
        }
        None
    }

    fn offset_at_impl(
        &self,
        doc: &Document<'_>,
        internal: &Internal,
        bounds: Rectangle,
        point: Point,
        round_to_boundary: bool,
    ) -> (usize, usize) {
        let metrics = self.metrics();
        let map = self.visual_map(doc, internal, bounds, &metrics);
        let rows = self.visible_visual_rows(&map, bounds, &metrics, internal);
        let rel_y = point.y - bounds.y - metrics.pad_top;
        let row = if rel_y <= 0.0 {
            0
        } else {
            (rel_y / metrics.line_height).floor() as usize
        };
        let row_index = rows
            .get(row.min(rows.len().saturating_sub(1)))
            .copied()
            .unwrap_or_else(|| self.start_row(&map, internal));
        let Some(visual) = map.row(row_index) else {
            return (0, 0);
        };
        let rel_x = point.x - bounds.x - metrics.text_x;
        if rel_x <= 0.0 {
            return (visual.buffer_line, visual.range.start);
        }
        let h_offset = if self.wrap_enabled() {
            0
        } else {
            internal.h_offset
        };
        let column = rel_x / metrics.char_width;
        let target_column = if round_to_boundary {
            (column + 0.5).floor().max(0.0) as usize + h_offset
        } else {
            column.floor().max(0.0) as usize + h_offset
        };
        let offset = map
            .offset_at(&doc.text, row_index, target_column)
            .unwrap_or(visual.range.start);
        (visual.buffer_line, offset)
    }

    /// Baris layar (0 = teratas terlihat) yang memuat offset, bila
    /// sedang terlihat.
    fn screen_row_of_offset(
        &self,
        map: &VisualLineMap,
        bounds: Rectangle,
        metrics: &Metrics,
        internal: &Internal,
        offset: usize,
    ) -> Option<usize> {
        let row = map.row_for_offset(offset)?;
        let start = self.start_row(map, internal);
        let max_rows = metrics.rows_for_height(bounds.height);
        if row >= start && row < start + max_rows {
            Some(row - start)
        } else {
            None
        }
    }
}

impl Widget<CodeEditorEvent, iced::Theme, iced::Renderer> for CodeEditor<'_> {
    fn size(&self) -> Size<Length> {
        Size {
            width: self.width,
            height: self.height,
        }
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Internal>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Internal {
            focused: self.autofocus,
            ..Internal::default()
        })
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        _renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let internal = tree.state.downcast_mut::<Internal>();
        self.refresh_cache(internal);
        let metrics = self.metrics();
        // Ukuran widget sebenarnya, bukan batas ruang yang
        // tersedia: tinggi/lebar tetap yang lebih kecil dari ruang
        // induk harus menentukan kapasitas viewport dan kolom
        // putus soft-wrap, bukan ruang induknya.
        let node = layout::atomic(limits, self.width, self.height);
        let max = node.size();
        if max.width.is_finite() && max.height.is_finite() {
            // Lipatan awal diadopsi saat mount pertama; lipatan yang
            // diubah aplikasi juga diadopsi; dan klik optimistis
            // yang diabaikan host disinkronkan ulang pada layout ini.
            let state_folded: BTreeSet<usize> =
                self.state.folded_lines_snapshot().into_iter().collect();
            let first_mount = internal.last_state_folded.is_none();
            let host_changed = internal.last_state_folded.as_ref() != Some(&state_folded);
            if first_mount || host_changed || internal.pending_fold_sync {
                if internal.folded != state_folded {
                    internal.folded = state_folded.clone();
                    internal.visual_cache = None;
                }
                internal.last_state_folded = Some(state_folded);
                internal.pending_fold_sync = false;
            }
            self.refresh_visual_cache(internal, max.width, &metrics);
            self.refresh_sticky_cache(internal);
            {
                // Samakan pelacak gulir dengan nilai aplikasi, lalu
                // ikuti kursor bila ia berpindah keluar viewport
                // (Enter/tempel/Ctrl+End di akhir teks panjang
                // membuat tampilan turun mengikuti, berapa pun
                // perkiraan tinggi di sisi aplikasi).
                let doc = self.document(internal.cache.as_ref());
                let bounds = Rectangle::new(Point::ORIGIN, max);
                let map = self.visual_map(&doc, internal, bounds, &metrics);
                let host_row = self.host_start_row(&map);
                let cursor_head = self.state.selection().head.min(doc.text.len());
                let cursor_row = map.row_for_offset(cursor_head);
                let capacity = metrics.full_rows_for_height(max.height);
                let row_count = map.row_count();
                internal.scroll.sync_host(self.host_scroll());
                internal.scroll.reveal_cursor(
                    cursor_head,
                    cursor_row,
                    capacity,
                    host_row,
                    row_count,
                );
            }
            if self.wrap_enabled() {
                // Baris terputus selalu mulai di tepi kiri; tidak
                // ada geser mendatar saat soft-wrap aktif.
                internal.h_offset = 0;
            } else {
                let doc = self.document(internal.cache.as_ref());
                let bounds = Rectangle::new(Point::ORIGIN, max);
                let map = self.visual_map(&doc, internal, bounds, &metrics);
                let rows = self.visible_visual_rows(&map, bounds, &metrics, internal);
                let cursor = self.state.selection().head.min(doc.text.len());
                // Geser mendatar tidak boleh melewati ujung tampilan
                // baris terpanjang yang terlihat, termasuk lebar
                // inlay hint-nya (layar kosong tanpa jalan pulang
                // selain Shift+roda balik).
                let max_column = rows
                    .iter()
                    .filter_map(|row| map.row(*row))
                    .map(|visual| visual.display_width())
                    .max()
                    .unwrap_or(0);
                let cursor_column = map
                    .display_position(&doc.text, cursor)
                    .filter(|(cursor_row, _)| rows.contains(cursor_row))
                    .map(|(_, column)| column);
                drop(map);
                internal.h_offset = internal.h_offset.min(max_column);
                if let Some(column) = cursor_column {
                    let columns_visible = self.editor_columns(max.width, &metrics);
                    if column < internal.h_offset {
                        internal.h_offset = column;
                    } else if column >= internal.h_offset + columns_visible {
                        internal.h_offset = column + 1 - columns_visible;
                    }
                }
            }
        }
        node
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        _renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        let internal = tree.state.downcast_mut::<Internal>();
        self.refresh_cache(internal);
        operation.focusable(self.id.as_ref(), layout.bounds(), internal);
        if let Some(cache) = &internal.cache {
            operation.text(self.id.as_ref(), layout.bounds(), &cache.text);
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        _theme: &iced::Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let internal = tree.state.downcast_ref::<Internal>();
        let metrics = self.metrics();
        let theme = self.state.theme();
        let doc = self.document(internal.cache.as_ref());
        let total_lines = doc.line_count();
        let map = self.visual_map(&doc, internal, bounds, &metrics);
        let rows = self.visible_visual_rows(&map, bounds, &metrics, internal);
        let h_offset = if self.wrap_enabled() {
            0
        } else {
            internal.h_offset
        };
        let selections = self.state.selections();
        let cursor_rows: Vec<usize> = selections
            .iter()
            .filter_map(|selection| map.row_for_offset(selection.head.min(doc.text.len())))
            .collect();
        let primary_line = doc.line_of(self.state.selection().head.min(doc.text.len()));
        let find_state = self.state.find_state();
        let find_matches: &[crate::FindMatch] = if self.show_find_highlights {
            find_state.matches()
        } else {
            &[]
        };
        let current_match = if self.show_find_highlights {
            find_state.current_match().map(|found| found.range.clone())
        } else {
            None
        };
        let code_right = metrics.code_right(bounds);
        let text_clip = Rectangle {
            x: bounds.x + metrics.text_x,
            y: bounds.y,
            width: (code_right - bounds.x - metrics.text_x).max(0.0),
            height: bounds.height,
        };
        let tab_size = self.tab_size();
        let sorted_hints = sorted_inlay_hints(self.inlay_hints);
        let (min_vis_line, max_vis_line) = match (
            rows.first().and_then(|r| map.row(*r)),
            rows.last().and_then(|r| map.row(*r)),
        ) {
            (Some(first), Some(last)) => (first.buffer_line, last.buffer_line),
            _ => (0, 0),
        };
        let find_sorted = find_matches
            .windows(2)
            .all(|pair| pair[0].range.start <= pair[1].range.start);

        // Kelompokkan diagnostik hanya untuk baris terlihat agar tidak
        // memindai seluruh daftar pada tiap baris, sekaligus memilih
        // severity tertinggi dan menghitung jumlahnya per baris.
        struct LineDiagnostics<'a> {
            severity: DiagnosticSeverity,
            message: &'a str,
            count: usize,
            squiggles: Vec<(DiagnosticSeverity, Range<usize>)>,
        }
        let mut diag_by_line: BTreeMap<usize, LineDiagnostics<'_>> = BTreeMap::new();
        if !rows.is_empty() {
            match self.diagnostics {
                Some(list) => {
                    for diag in list {
                        if diag.line < min_vis_line || diag.line > max_vis_line {
                            continue;
                        }
                        let range = doc.line_range(diag.line);
                        let trimmed_start = doc.text[range.clone()]
                            .find(|ch: char| ch != ' ' && ch != '\t')
                            .map(|idx| range.start + idx);
                        let trimmed_end = doc.text[range.clone()]
                            .rfind(|ch: char| ch != ' ' && ch != '\t')
                            .map(|idx| {
                                let offset = range.start + idx;
                                let ch_len =
                                    doc.text[offset..].chars().next().map_or(0, char::len_utf8);
                                offset + ch_len
                            });
                        let entry =
                            diag_by_line
                                .entry(diag.line)
                                .or_insert_with(|| LineDiagnostics {
                                    severity: diag.severity,
                                    message: diag.message.as_str(),
                                    count: 0,
                                    squiggles: Vec::new(),
                                });
                        if severity_rank(diag.severity) < severity_rank(entry.severity) {
                            entry.severity = diag.severity;
                            entry.message = diag.message.as_str();
                        }
                        entry.count += 1;
                        if let (Some(s), Some(e)) = (trimmed_start, trimmed_end) {
                            if s < e {
                                entry.squiggles.push((diag.severity, s..e));
                            }
                        }
                    }
                }
                None => {
                    for diag in self.state.diagnostics() {
                        let start_line = diag.range.start.line as usize;
                        let end_line = diag.range.end.line as usize;
                        if end_line < min_vis_line || start_line > max_vis_line {
                            continue;
                        }
                        let raw_range = self.state.diagnostic_byte_range(diag);
                        let mut s = snap_offset(&doc.text, raw_range.start.min(doc.text.len()));
                        let mut e = snap_offset(&doc.text, raw_range.end.min(doc.text.len()));
                        if e <= s {
                            let line_range =
                                doc.line_range(start_line.min(total_lines.saturating_sub(1)));
                            s = s.clamp(line_range.start, line_range.end);
                            e = doc.text[s..]
                                .chars()
                                .next()
                                .map_or(s, |ch| (s + ch.len_utf8()).min(line_range.end));
                            if e <= s && line_range.start < line_range.end {
                                s = line_range.start;
                                e = line_range.end;
                            }
                        }
                        for line in start_line.max(min_vis_line)..=end_line.min(max_vis_line) {
                            let entry =
                                diag_by_line.entry(line).or_insert_with(|| LineDiagnostics {
                                    severity: diag.severity,
                                    message: diag.message.as_str(),
                                    count: 0,
                                    squiggles: Vec::new(),
                                });
                            if severity_rank(diag.severity) < severity_rank(entry.severity) {
                                entry.severity = diag.severity;
                                entry.message = diag.message.as_str();
                            }
                            entry.count += 1;
                            if s < e {
                                entry.squiggles.push((diag.severity, s..e));
                            }
                        }
                    }
                }
            }
        }

        // Indent guides hanya untuk rentang baris terlihat (plus margin kecil
        // agar baris kosong tetap mewarisi panduan blok di dekatnya).
        let mut guides_by_line: BTreeMap<usize, Vec<crate::IndentGuide>> = BTreeMap::new();
        if !rows.is_empty() && total_lines > 0 {
            let ctx_start = min_vis_line.saturating_sub(16);
            let ctx_end = (max_vis_line + 16).min(total_lines - 1);
            let slice_start = doc.line_range(ctx_start).start;
            let slice_end = doc.line_range(ctx_end).end;
            if slice_start <= slice_end && slice_end <= doc.text.len() {
                let active_rel = (primary_line >= ctx_start && primary_line <= ctx_end)
                    .then_some(primary_line - ctx_start);
                for guide in indent_guides(
                    &doc.text[slice_start..slice_end],
                    tab_size,
                    tab_size,
                    active_rel,
                ) {
                    let abs_line = ctx_start + guide.line;
                    if abs_line >= min_vis_line && abs_line <= max_vis_line {
                        guides_by_line.entry(abs_line).or_default().push(guide);
                    }
                }
            }
        }

        // Bracket matching untuk kursor primer (fast-path: hanya
        // pindai bila karakter tepat di/sebelum kursor adalah bracket).
        let bracket_pairs = self
            .state
            .language_config()
            .map_or(BracketPair::DEFAULTS.as_slice(), |config| {
                config.brackets.as_slice()
            });
        let primary_head = self.state.selection().head.min(doc.text.len());
        let near_bracket = [primary_head, primary_head.saturating_sub(1)]
            .into_iter()
            .any(|offset| {
                offset < doc.text.len()
                    && doc.text.is_char_boundary(offset)
                    && doc.text[offset..].chars().next().is_some_and(|ch| {
                        bracket_pairs
                            .iter()
                            .any(|pair| pair.open == ch || pair.close == ch)
                    })
            });
        let matched_brackets = if near_bracket {
            matching_bracket(&doc.text, primary_head, bracket_pairs, &doc.highlights)
        } else {
            None
        };

        renderer.with_layer(bounds, |renderer| {
            fill_rect(renderer, bounds, iced_color(theme.background));
            fill_rect(
                renderer,
                Rectangle {
                    width: metrics.gutter_width,
                    ..bounds
                },
                iced_color(theme.gutter_background),
            );

            for (row, &row_index) in rows.iter().enumerate() {
                let Some(visual) = map.row(row_index) else {
                    continue;
                };
                let line = visual.buffer_line;
                let seg_range = visual.range.clone();
                let is_first_row = !visual.is_continuation();
                let is_last_row = map
                    .row(row_index + 1)
                    .is_none_or(|next| next.buffer_line != line);
                let y = bounds.y + metrics.pad_top + row as f32 * metrics.line_height;
                let range = doc.line_range(line);
                let line_text = doc.line_text(line);
                let line_hints = hints_on_sorted_line(&sorted_hints, &range, line_text);
                // Hint milik baris visual ini: yang jatuh di dalam
                // rentangnya, plus hint di ujung baris buffer pada
                // baris visual terakhirnya. Hint tepat di titik
                // putus milik baris lanjutan berikutnya, sama
                // seperti kursor di titik putus.
                let row_hints: Vec<&EditorInlayHint> = line_hints
                    .iter()
                    .copied()
                    .filter(|hint| {
                        (hint.offset >= seg_range.start && hint.offset < seg_range.end)
                            || (hint.offset == seg_range.end && is_last_row)
                    })
                    .collect();
                let is_cursor_line = cursor_rows.contains(&row_index);
                if is_cursor_line {
                    fill_rect(
                        renderer,
                        Rectangle::new(
                            Point::new(bounds.x + metrics.gutter_width, y),
                            Size::new(
                                (code_right - bounds.x - metrics.gutter_width).max(0.0),
                                metrics.line_height,
                            ),
                        ),
                        iced_color(theme.current_line),
                    );
                }

                // Garis panduan indentasi halus pada baris visual pertama.
                if is_first_row {
                    if let Some(guides) = guides_by_line.get(&line) {
                        for guide in guides {
                            if guide.column < h_offset {
                                continue;
                            }
                            let gx = bounds.x
                                + metrics.text_x
                                + (guide.column as f32 - h_offset as f32) * metrics.char_width;
                            if gx >= text_clip.x && gx < code_right {
                                let guide_color = if guide.active {
                                    with_alpha(iced_color(theme.accent), 0.45)
                                } else {
                                    with_alpha(iced_color(theme.border), 0.45)
                                };
                                fill_rect(
                                    renderer,
                                    Rectangle::new(
                                        Point::new(gx, y),
                                        Size::new(1.0, metrics.line_height),
                                    ),
                                    guide_color,
                                );
                            }
                        }
                    }
                }

                let range_rect = |renderer: &mut iced::Renderer,
                                  start: usize,
                                  end: usize,
                                  color: IcedColor,
                                  extend_eol: bool| {
                    let start_column = (visual.hanging_columns
                        + visual_column_with_hints(
                            line_text,
                            start - range.start,
                            range.start,
                            &row_hints,
                        ))
                    .saturating_sub(visual.start_column);
                    let mut end_column = (visual.hanging_columns
                        + visual_column_with_hints_before(
                            line_text,
                            end - range.start,
                            range.start,
                            &row_hints,
                        ))
                    .saturating_sub(visual.start_column)
                    .max(start_column);
                    if extend_eol {
                        end_column += 1;
                    }
                    let x = bounds.x
                        + metrics.text_x
                        + (start_column as f32 - h_offset as f32) * metrics.char_width;
                    let width = (end_column - start_column) as f32 * metrics.char_width;
                    let clipped_x = x.max(text_clip.x);
                    let clipped_width = (x + width).min(code_right) - clipped_x;
                    if clipped_width > 0.0 {
                        fill_rect(
                            renderer,
                            Rectangle::new(
                                Point::new(clipped_x, y),
                                Size::new(clipped_width, metrics.line_height),
                            ),
                            color,
                        );
                    }
                };

                let matches_slice = if find_sorted {
                    let match_start =
                        find_matches.partition_point(|found| found.range.end <= seg_range.start);
                    let match_end =
                        find_matches.partition_point(|found| found.range.start < seg_range.end);
                    &find_matches[match_start..match_end.max(match_start)]
                } else {
                    find_matches
                };
                for found in matches_slice {
                    if found.range.start < seg_range.end && seg_range.start < found.range.end {
                        let is_current = current_match
                            .as_ref()
                            .is_some_and(|current| *current == found.range);
                        let color = if is_current {
                            iced_color(theme.accent)
                        } else {
                            iced_color(blend(theme.background, theme.accent, 0.28))
                        };
                        range_rect(
                            renderer,
                            found.range.start.max(seg_range.start),
                            found.range.end.min(seg_range.end),
                            color,
                            false,
                        );
                    }
                }
                for selection in selections {
                    let selected = selection.range();
                    if !selected.is_empty()
                        && selected.start < seg_range.end
                        && seg_range.start < selected.end
                    {
                        range_rect(
                            renderer,
                            selected.start.max(seg_range.start),
                            selected.end.min(seg_range.end),
                            iced_color(theme.selection),
                            // Seleksi yang berlanjut ke baris berikutnya
                            // menandai newline hanya di baris visual
                            // terakhir baris buffer ini.
                            selected.end > range.end && is_last_row,
                        );
                    }
                }

                // Highlight pasangan bracket aktif.
                if let Some((open, close)) = &matched_brackets {
                    for bracket in [open, close] {
                        if bracket.start < seg_range.end && seg_range.start < bracket.end {
                            let b_start = bracket.start.max(seg_range.start);
                            let b_end = bracket.end.min(seg_range.end);
                            let start_column = (visual.hanging_columns
                                + visual_column_with_hints(
                                    line_text,
                                    b_start - range.start,
                                    range.start,
                                    &row_hints,
                                ))
                            .saturating_sub(visual.start_column);
                            let end_column = (visual.hanging_columns
                                + visual_column_with_hints_before(
                                    line_text,
                                    b_end - range.start,
                                    range.start,
                                    &row_hints,
                                ))
                            .saturating_sub(visual.start_column)
                            .max(start_column);
                            let x = bounds.x
                                + metrics.text_x
                                + (start_column as f32 - h_offset as f32) * metrics.char_width;
                            let width = (end_column - start_column) as f32 * metrics.char_width;
                            let clipped_x = x.max(text_clip.x);
                            let clipped_width = (x + width).min(code_right) - clipped_x;
                            if clipped_width > 0.0 {
                                fill_rounded(
                                    renderer,
                                    Rectangle::new(
                                        Point::new(clipped_x, y + metrics.dp(1.0)),
                                        Size::new(
                                            clipped_width,
                                            metrics.line_height - metrics.dp(2.0),
                                        ),
                                    ),
                                    with_alpha(iced_color(theme.accent), 0.16),
                                    metrics.dp(2.0),
                                    with_alpha(iced_color(theme.accent), 0.55),
                                );
                            }
                        }
                    }
                }

                let line_diag = diag_by_line.get(&line);
                let diagnostic: Option<(DiagnosticSeverity, &str, usize)> =
                    line_diag.map(|diag| (diag.severity, diag.message, diag.count));
                // Gutter (batang git, titik diagnostik, nomor,
                // penanda lipatan) hanya di baris visual pertama;
                // baris lanjutan gutter-nya kosong.
                if is_first_row {
                    let git_color = match self.base_lines {
                        None => theme.gutter_background,
                        Some(base) => match base.get(line) {
                            None => theme.accent,
                            Some(base_line) if base_line != line_text => theme.syntax.number,
                            Some(_) => theme.gutter_background,
                        },
                    };
                    fill_rect(
                        renderer,
                        Rectangle::new(
                            Point::new(bounds.x, y),
                            Size::new(metrics.git_width, metrics.line_height),
                        ),
                        iced_color(git_color),
                    );
                    if let Some((severity, _, _)) = diagnostic {
                        let diameter = metrics.dot_diameter;
                        fill_rounded(
                            renderer,
                            Rectangle::new(
                                Point::new(
                                    bounds.x + metrics.dot_center_x - diameter / 2.0,
                                    y + (metrics.line_height - diameter) / 2.0,
                                ),
                                Size::new(diameter, diameter),
                            ),
                            iced_color(severity_color(severity, theme)),
                            diameter / 2.0,
                            iced_color(severity_color(severity, theme)),
                        );
                    }
                    let number_text = if self.relative_numbers && line != primary_line {
                        line.abs_diff(primary_line).to_string()
                    } else {
                        (line + 1).to_string()
                    };
                    draw_text(
                        renderer,
                        number_text,
                        Point::new(
                            bounds.x + metrics.number_right_x,
                            y + metrics.line_height / 2.0,
                        ),
                        metrics.number_right_x,
                        metrics.number_font,
                        metrics.line_height,
                        ui_font(theme),
                        iced_color(if is_cursor_line {
                            theme.line_number_active
                        } else {
                            theme.line_number
                        }),
                        text::Alignment::Right,
                        bounds,
                    );
                    let foldable = doc.folds.iter().any(|fold| fold.start_line == line);
                    if foldable {
                        draw_text(
                            renderer,
                            if internal.folded.contains(&line) {
                                "▸".to_owned()
                            } else {
                                "▾".to_owned()
                            },
                            Point::new(
                                bounds.x + metrics.fold_x + metrics.fold_width / 2.0,
                                y + metrics.line_height / 2.0,
                            ),
                            metrics.fold_width,
                            metrics.small_font,
                            metrics.line_height,
                            ui_font(theme),
                            iced_color(theme.syntax.comment),
                            text::Alignment::Center,
                            bounds,
                        );
                    }
                }

                let span_start = doc
                    .highlights
                    .partition_point(|span| span.range.end <= seg_range.start);
                let span_end = doc
                    .highlights
                    .partition_point(|span| span.range.start < seg_range.end);
                let line_spans = &doc.highlights[span_start..span_end.max(span_start)];
                let mut points = vec![seg_range.start, seg_range.end];
                for hint in &row_hints {
                    points.push(hint.offset);
                }
                for span in line_spans {
                    points.push(span.range.start.clamp(seg_range.start, seg_range.end));
                    points.push(span.range.end.clamp(seg_range.start, seg_range.end));
                }
                if let Some(current) = &current_match {
                    if current.start < seg_range.end && seg_range.start < current.end {
                        points.push(current.start.clamp(seg_range.start, seg_range.end));
                        points.push(current.end.clamp(seg_range.start, seg_range.end));
                    }
                }
                points.sort_unstable();
                points.dedup();
                // Span highlight yang membelah karakter multi-byte
                // tidak boleh membuat slice teks panik.
                points.retain(|point| doc.text.is_char_boundary(*point));
                let mut column = visual.start_column;
                let mut span_cursor = 0_usize;
                for window in points.windows(2) {
                    let (start, end) = (window[0], window[1]);
                    if start >= end {
                        continue;
                    }
                    // Inlay hint pada offset ini digambar sebelum
                    // teks buffer di offset yang sama dan menggeser
                    // kolom teks sesudahnya.
                    for hint in row_hints.iter().filter(|hint| hint.offset == start) {
                        let hint_display = visual.hanging_columns + column - visual.start_column;
                        let hint_x = bounds.x
                            + metrics.text_x
                            + (hint_display as f32 - h_offset as f32) * metrics.char_width;
                        draw_inlay_hint(renderer, hint, hint_x, y, &metrics, theme, text_clip);
                        column += hint_cells(hint);
                    }
                    let segment = &doc.text[start..end];
                    let (expanded, next_column) = expand_tabs(segment, column, tab_size);
                    while span_cursor < line_spans.len()
                        && line_spans[span_cursor].range.end <= start
                    {
                        span_cursor += 1;
                    }
                    let span = line_spans[span_cursor..]
                        .iter()
                        .take_while(|span| span.range.start <= start)
                        .find(|span| start < span.range.end);
                    let (mut color, bold, italic, underline) = match span {
                        Some(span) => {
                            let style = self.state.span_style(span);
                            (
                                iced_color(self.state.span_color(span)),
                                style.bold,
                                style.italic,
                                style.underline,
                            )
                        }
                        None => (iced_color(theme.foreground), false, false, false),
                    };
                    let in_selection = selections.iter().any(|selection| {
                        let selected = selection.range();
                        !selected.is_empty() && selected.start < end && start < selected.end
                    });
                    let in_current_match = current_match
                        .as_ref()
                        .is_some_and(|current| current.start < end && start < current.end);
                    if in_current_match && !in_selection {
                        color = iced_color(if theme.is_dark {
                            theme.background
                        } else {
                            Color::rgb(0xFF, 0xFF, 0xFF)
                        });
                    }
                    let display_column = visual.hanging_columns + column - visual.start_column;
                    let x = bounds.x
                        + metrics.text_x
                        + (display_column as f32 - h_offset as f32) * metrics.char_width;
                    let width = (next_column - column) as f32 * metrics.char_width;
                    if x + width >= text_clip.x && x <= code_right {
                        // Hanya potongan kolom terlihat yang digambar;
                        // segmen utuh dari jauh di kiri bocor keluar
                        // widget (clip teks renderer tidak menahannya).
                        let visible_columns = ((code_right - text_clip.x)
                            / metrics.char_width.max(1.0))
                        .ceil() as usize
                            + 1;
                        let (clipped, clipped_start) = clip_segment_to_columns(
                            &expanded,
                            display_column,
                            h_offset,
                            h_offset + visible_columns,
                        );
                        let clipped_x = bounds.x
                            + metrics.text_x
                            + (clipped_start as f32 - h_offset as f32) * metrics.char_width;
                        let clipped_width = (clipped.chars().map(char_cells).sum::<usize>() as f32
                            * metrics.char_width)
                            .max(metrics.char_width);
                        draw_text(
                            renderer,
                            clipped,
                            Point::new(clipped_x, y + metrics.line_height / 2.0),
                            clipped_width,
                            metrics.font_size,
                            metrics.line_height,
                            mono_font(theme, bold, italic),
                            color,
                            text::Alignment::Left,
                            text_clip,
                        );
                        if underline {
                            let underline_x = x.max(text_clip.x);
                            fill_rect(
                                renderer,
                                Rectangle::new(
                                    Point::new(underline_x, y + metrics.line_height - 3.0),
                                    Size::new((x + width).min(code_right) - underline_x, 1.0),
                                ),
                                color,
                            );
                        }
                    }
                    column = next_column;
                }
                // Hint tepat di ujung baris buffer tidak punya
                // segmen teks sesudahnya; gambar di sini (hanya di
                // baris visual terakhir baris itu) sebelum chip
                // lipatan/diagnostik dihitung dari ujung tampilan.
                for hint in row_hints.iter().filter(|hint| hint.offset == seg_range.end) {
                    let hint_display = visual.hanging_columns + column - visual.start_column;
                    let hint_x = bounds.x
                        + metrics.text_x
                        + (hint_display as f32 - h_offset as f32) * metrics.char_width;
                    draw_inlay_hint(renderer, hint, hint_x, y, &metrics, theme, text_clip);
                    column += hint_cells(hint);
                }

                // Garis gelombang (squiggly underline) untuk setiap diagnostik di baris ini.
                if let Some(diag_info) = line_diag {
                    let wave_y = y + metrics.line_height - metrics.dp(2.5);
                    for (severity, sq_range) in &diag_info.squiggles {
                        if sq_range.start < seg_range.end && seg_range.start < sq_range.end {
                            let s = sq_range.start.max(seg_range.start);
                            let e = sq_range.end.min(seg_range.end);
                            let start_column = (visual.hanging_columns
                                + visual_column_with_hints(
                                    line_text,
                                    s - range.start,
                                    range.start,
                                    &row_hints,
                                ))
                            .saturating_sub(visual.start_column);
                            let end_column = (visual.hanging_columns
                                + visual_column_with_hints_before(
                                    line_text,
                                    e - range.start,
                                    range.start,
                                    &row_hints,
                                ))
                            .saturating_sub(visual.start_column)
                            .max(start_column + 1);
                            let sx = (bounds.x
                                + metrics.text_x
                                + (start_column as f32 - h_offset as f32) * metrics.char_width)
                                .max(text_clip.x);
                            let ex = (bounds.x
                                + metrics.text_x
                                + (end_column as f32 - h_offset as f32) * metrics.char_width)
                                .min(code_right);
                            if ex > sx {
                                draw_squiggly_underline(
                                    renderer,
                                    sx,
                                    ex,
                                    wave_y,
                                    iced_color(severity_color(*severity, theme)),
                                    metrics.dp,
                                );
                            }
                        }
                    }
                }

                let end_display = visual.hanging_columns + column - visual.start_column;
                let line_end_x = bounds.x
                    + metrics.text_x
                    + (end_display as f32 - h_offset as f32) * metrics.char_width;
                let mut chip_x = line_end_x;
                let raised = blend(theme.current_line, theme.foreground, 0.07);
                if is_last_row
                    && internal.folded.contains(&line)
                    && chip_x >= text_clip.x
                    && chip_x < code_right
                {
                    chip_x += metrics.dp(6.0);
                    let chip_width = metrics.dp(10.0) + metrics.small_font * 0.6;
                    let chip_height = metrics.dp(16.0);
                    let chip = Rectangle::new(
                        Point::new(chip_x, y + (metrics.line_height - chip_height) / 2.0),
                        Size::new(chip_width, chip_height),
                    );
                    fill_rounded(
                        renderer,
                        chip,
                        iced_color(raised),
                        metrics.dp(4.0),
                        iced_color(theme.border),
                    );
                    draw_text(
                        renderer,
                        "…".to_owned(),
                        Point::new(chip_x + chip_width / 2.0, y + metrics.line_height / 2.0),
                        chip_width,
                        metrics.small_font,
                        metrics.line_height,
                        ui_font(theme),
                        iced_color(theme.syntax.comment),
                        text::Alignment::Center,
                        text_clip,
                    );
                    chip_x += chip_width;
                }
                if let Some((severity, diag_message, diag_count)) = diagnostic
                    .filter(|_| is_last_row && chip_x >= text_clip.x && chip_x < code_right)
                {
                    let mut message = truncate_chars(diag_message, 28);
                    if diag_count > 1 {
                        message.push_str(&format!(" (+{})", diag_count - 1));
                    }
                    let chip_width = metrics.dp(12.0)
                        + message.chars().count() as f32 * metrics.small_font * 0.55;
                    let chip_height = metrics.dp(16.0);
                    chip_x += metrics.dp(10.0);
                    let chip = Rectangle::new(
                        Point::new(chip_x, y + (metrics.line_height - chip_height) / 2.0),
                        Size::new(chip_width, chip_height),
                    );
                    let sev = severity_color(severity, theme);
                    fill_rounded(
                        renderer,
                        chip,
                        iced_color(raised),
                        metrics.dp(4.0),
                        iced_color(theme.border),
                    );
                    fill_rect(
                        renderer,
                        Rectangle::new(chip.position(), Size::new(metrics.dp(2.0), chip_height)),
                        iced_color(sev),
                    );
                    draw_text(
                        renderer,
                        message,
                        Point::new(chip_x + metrics.dp(6.0), y + metrics.line_height / 2.0),
                        chip_width - metrics.dp(6.0),
                        metrics.small_font,
                        metrics.line_height,
                        ui_font(theme),
                        iced_color(sev),
                        text::Alignment::Left,
                        text_clip,
                    );
                }
            }

            for selection in selections {
                let head = selection.head.min(doc.text.len());
                let Some(row) = self.screen_row_of_offset(&map, bounds, &metrics, internal, head)
                else {
                    continue;
                };
                let Some((_, column)) = map.display_position(&doc.text, head) else {
                    continue;
                };
                let x = bounds.x
                    + metrics.text_x
                    + (column as f32 - h_offset as f32) * metrics.char_width;
                if x < text_clip.x || x > code_right {
                    continue;
                }
                let cursor_height = metrics.font_size + metrics.dp(3.0);
                let y = bounds.y
                    + metrics.pad_top
                    + row as f32 * metrics.line_height
                    + (metrics.line_height - cursor_height) / 2.0;
                fill_rect(
                    renderer,
                    Rectangle::new(Point::new(x, y), Size::new(metrics.dp(2.0), cursor_height)),
                    iced_color(theme.cursor),
                );
                if selection.head == self.state.selection().head {
                    if let Some(preedit) = &internal.preedit {
                        if !preedit.is_empty() {
                            // Preedit mengikuti baris visual kursor
                            // dan dipotong di tepi area kode.
                            let width = (visual_column(preedit, preedit.len()) as f32
                                * metrics.char_width)
                                .min((code_right - x).max(0.0));
                            fill_rect(
                                renderer,
                                Rectangle::new(Point::new(x, y), Size::new(width, cursor_height)),
                                iced_color(theme.current_line),
                            );
                            draw_text(
                                renderer,
                                preedit.clone(),
                                Point::new(x, y + cursor_height / 2.0),
                                width,
                                metrics.font_size,
                                metrics.line_height,
                                mono_font(theme, false, false),
                                iced_color(theme.foreground),
                                text::Alignment::Left,
                                text_clip,
                            );
                            fill_rect(
                                renderer,
                                Rectangle::new(
                                    Point::new(x, y + cursor_height - 1.0),
                                    Size::new(width, 1.0),
                                ),
                                iced_color(theme.accent),
                            );
                        }
                    }
                }
            }

            // Kepala scope menempel di atas viewport, menutupi
            // baris-baris teratas yang sudah tergulir keluar.
            let sticky = self.sticky_headers_for(&doc, &map, internal);
            for (index, header) in sticky.iter().enumerate() {
                let y = bounds.y + metrics.pad_top + index as f32 * metrics.line_height;
                fill_rect(
                    renderer,
                    Rectangle::new(
                        Point::new(bounds.x, y),
                        Size::new((code_right - bounds.x).max(0.0), metrics.line_height),
                    ),
                    iced_color(theme.current_line),
                );
                fill_rect(
                    renderer,
                    Rectangle::new(
                        Point::new(bounds.x, y + metrics.line_height - 1.0),
                        Size::new((code_right - bounds.x).max(0.0), 1.0),
                    ),
                    iced_color(theme.border),
                );
                draw_text(
                    renderer,
                    (header.start_line + 1).to_string(),
                    Point::new(
                        bounds.x + metrics.number_right_x,
                        y + metrics.line_height / 2.0,
                    ),
                    metrics.number_right_x,
                    metrics.number_font,
                    metrics.line_height,
                    ui_font(theme),
                    iced_color(theme.line_number),
                    text::Alignment::Right,
                    bounds,
                );
                draw_text(
                    renderer,
                    header.label.clone(),
                    Point::new(
                        bounds.x + metrics.text_x + header.depth as f32 * metrics.char_width * 2.0,
                        y + metrics.line_height / 2.0,
                    ),
                    (code_right - bounds.x - metrics.text_x).max(0.0),
                    metrics.font_size,
                    metrics.line_height,
                    mono_font(theme, false, false),
                    iced_color(theme.foreground),
                    text::Alignment::Left,
                    text_clip,
                );
            }

            if metrics.scrollbar_width > 0.0 {
                let track_x = code_right + metrics.dp(1.0);
                let track_height = bounds.height;
                // Thumb mencerminkan baris visual yang efektif
                // ditampilkan (termasuk baris lanjutan soft-wrap),
                // bukan satuan aplikasi, dan ukurannya tetap
                // sebanding kapasitas viewport selama menggulir.
                let (thumb_offset, thumb_height) = scrollbar_thumb(
                    track_height,
                    metrics.full_rows_for_height(bounds.height),
                    map.row_count(),
                    self.start_row(&map, internal),
                    metrics.dp(28.0),
                );
                let thumb_y = bounds.y + thumb_offset;
                fill_rounded(
                    renderer,
                    Rectangle::new(
                        Point::new(track_x, thumb_y),
                        Size::new(metrics.dp(4.0), thumb_height),
                    ),
                    iced_color(theme.border),
                    metrics.dp(999.0),
                    iced_color(theme.border),
                );
            }

            if metrics.minimap_width > 0.0 {
                let minimap_x = bounds.x + bounds.width - metrics.minimap_width;
                fill_rect(
                    renderer,
                    Rectangle::new(
                        Point::new(minimap_x, bounds.y),
                        Size::new(metrics.minimap_width, bounds.height),
                    ),
                    iced_color(theme.gutter_background),
                );
                fill_rect(
                    renderer,
                    Rectangle::new(
                        Point::new(minimap_x, bounds.y),
                        Size::new(1.0, bounds.height),
                    ),
                    iced_color(theme.border),
                );
                // Tekstur asli: segmen berwarna per token highlight,
                // diskalakan proporsional ke seluruh dokumen terlihat
                // (menghormati baris terlipat). Baris minimap yang
                // mewakili banyak baris dokumen menggambar contoh
                // baris-barisnya bertumpuk (paling banyak 8 per baris).
                let vis_lines = if internal.folded.is_empty() {
                    None
                } else {
                    Some(visible_buffer_lines(&doc, &internal.folded))
                };
                let effective_total = vis_lines.as_ref().map_or(total_lines, Vec::len).max(1);
                let capacity = minimap_capacity(effective_total, bounds.height, &metrics).max(1);
                let first_visible_line = map
                    .row(self.start_row(&map, internal))
                    .map_or(0, |row| row.buffer_line);
                let last_visible_line = rows
                    .last()
                    .and_then(|row| map.row(*row))
                    .map_or(first_visible_line, |row| row.buffer_line);
                let owned_minimap: Option<MinimapTexture>;
                let texture: &MinimapTexture = match doc.minimap.as_deref() {
                    Some(cached) => cached,
                    None => {
                        owned_minimap = Some(build_minimap_texture(
                            self.state,
                            &doc.text,
                            &doc.highlights,
                        ));
                        owned_minimap.as_ref().unwrap()
                    }
                };
                let inner_width = (metrics.minimap_width - metrics.dp(12.0)).max(1.0);
                let scale = inner_width / texture.max_column().max(40) as f32;
                let mut drawn_segments = 0_usize;
                for row in 0..capacity {
                    let vis_start = row * effective_total / capacity;
                    let vis_end = ((row + 1) * effective_total / capacity)
                        .max(vis_start + 1)
                        .min(effective_total);
                    let line_of_vis = |idx: usize| -> usize {
                        vis_lines
                            .as_ref()
                            .and_then(|lines| lines.get(idx).copied())
                            .unwrap_or(idx)
                    };
                    let band_first = line_of_vis(vis_start);
                    let band_last = line_of_vis(vis_end.saturating_sub(1));
                    let bar_y = bounds.y + metrics.dp(6.0) + row as f32 * metrics.dp(6.0);
                    if bar_y > bounds.y + bounds.height {
                        break;
                    }
                    if band_first <= last_visible_line && first_visible_line <= band_last {
                        fill_rect(
                            renderer,
                            Rectangle::new(
                                Point::new(minimap_x + 1.0, bar_y - metrics.dp(1.5)),
                                Size::new(metrics.minimap_width - 1.0, metrics.dp(6.0)),
                            ),
                            with_alpha(iced_color(theme.accent), 0.10),
                        );
                    }
                    let represented = vis_end.saturating_sub(vis_start).max(1);
                    let stride = represented.div_ceil(8).max(1);
                    let mut vis_idx = vis_start;
                    while vis_idx < vis_end && drawn_segments < 6000 {
                        let line = line_of_vis(vis_idx);
                        let alpha = if line == primary_line {
                            0.95
                        } else if line >= first_visible_line && line <= last_visible_line {
                            0.85
                        } else {
                            0.55
                        };
                        for segment in texture.line_segments(line) {
                            let x =
                                minimap_x + metrics.dp(6.0) + segment.start_column as f32 * scale;
                            let width = ((segment.end_column - segment.start_column) as f32
                                * scale)
                                .max(metrics.dp(1.0));
                            if x >= minimap_x + metrics.minimap_width - metrics.dp(2.0) {
                                continue;
                            }
                            fill_rect(
                                renderer,
                                Rectangle::new(
                                    Point::new(x, bar_y),
                                    Size::new(
                                        width.min(
                                            minimap_x + metrics.minimap_width - metrics.dp(2.0) - x,
                                        ),
                                        metrics.dp(3.0),
                                    ),
                                ),
                                with_alpha(iced_color(segment.color), alpha),
                            );
                            drawn_segments += 1;
                        }
                        vis_idx += stride;
                    }
                }
            }

            // Popup bantuan di atas segalanya kecuali border widget.
            // Kedua popup diresolusi bersama agar tidak bertumpuk
            // ketika salah satunya terbalik di tepi viewport.
            let (sig_rect, menu_rect) =
                self.active_popup_rects(&doc, &map, &rows, bounds, &metrics, internal);
            if let (Some(popup), Some(rect)) = (
                self.signature_help.filter(|popup| popup.is_open()),
                sig_rect,
            ) {
                draw_signature_popup(renderer, popup, rect, &metrics, theme);
            }
            if let (Some(menu), Some(rect)) = (
                self.code_action_menu.filter(|menu| menu.is_open()),
                menu_rect,
            ) {
                draw_code_action_menu(renderer, menu, rect, &metrics, theme);
            }

            renderer.fill_quad(
                renderer::Quad {
                    bounds,
                    border: Border {
                        color: iced_color(if internal.focused {
                            theme.accent
                        } else {
                            theme.border
                        }),
                        width: 1.0,
                        radius: 0.0.into(),
                    },
                    ..renderer::Quad::default()
                },
                IcedColor::TRANSPARENT,
            );
        });
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, CodeEditorEvent>,
        _viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let internal = tree.state.downcast_mut::<Internal>();
        match event {
            Event::Window(iced::window::Event::Focused) => {
                internal.window_focused = true;
            }
            Event::Window(iced::window::Event::Unfocused) => {
                internal.window_focused = false;
                internal.pending_chord.clear();
                internal.dragging = None;
                internal.scrollbar_drag_offset = None;
            }
            Event::Window(iced::window::Event::RedrawRequested(_)) => {
                if internal.focused && internal.window_focused {
                    let metrics = self.metrics();
                    let doc = self.document(internal.cache.as_ref());
                    let head = self.state.selection().head.min(doc.text.len());
                    let map = self.visual_map(&doc, internal, bounds, &metrics);
                    let h_offset = if self.wrap_enabled() {
                        0
                    } else {
                        internal.h_offset
                    };
                    let cursor_rect = match (
                        self.screen_row_of_offset(&map, bounds, &metrics, internal, head),
                        map.display_position(&doc.text, head),
                    ) {
                        (Some(row), Some((_, column))) => Rectangle::new(
                            Point::new(
                                bounds.x
                                    + metrics.text_x
                                    + (column as f32 - h_offset as f32) * metrics.char_width,
                                bounds.y + metrics.pad_top + row as f32 * metrics.line_height,
                            ),
                            Size::new(metrics.char_width, metrics.line_height),
                        ),
                        _ => bounds,
                    };
                    shell.request_input_method(&InputMethod::Enabled {
                        cursor: cursor_rect,
                        purpose: input_method::Purpose::Normal,
                        preedit: internal
                            .preedit
                            .as_ref()
                            .map(|content| input_method::Preedit {
                                content: content.clone(),
                                selection: None,
                                text_size: Some(Pixels(metrics.font_size)),
                            }),
                    });
                }
            }
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                let Some(point) = cursor.position() else {
                    return;
                };
                if !bounds.contains(point) {
                    internal.focused = false;
                    internal.dragging = None;
                    return;
                }
                let metrics = self.metrics();
                // Hit-test popup aktif lebih dulu supaya klik pada popup
                // tidak tembus ke teks di bawahnya.
                if self.signature_popup_open() || self.code_action_menu_open() {
                    let doc = self.document(internal.cache.as_ref());
                    let map = self.visual_map(&doc, internal, bounds, &metrics);
                    let rows = self.visible_visual_rows(&map, bounds, &metrics, internal);
                    let (sig_rect, menu_rect) =
                        self.active_popup_rects(&doc, &map, &rows, bounds, &metrics, internal);
                    if let (Some(menu), Some(rect)) = (
                        self.code_action_menu.filter(|menu| menu.is_open()),
                        menu_rect.filter(|rect| rect.contains(point)),
                    ) {
                        let visible = menu.visible_range(8);
                        let rel_y = point.y - rect.y - metrics.dp(3.0);
                        if rel_y >= 0.0 {
                            let row = (rel_y / metrics.line_height).floor() as usize;
                            let clicked_index = visible.start + row;
                            if clicked_index < visible.end
                                && !menu.items()[clicked_index].is_disabled()
                            {
                                let current = menu.selected_index().unwrap_or(0);
                                if clicked_index != current {
                                    let items = menu.items();
                                    let count = items.len();
                                    let enabled_steps = |dir: isize| -> Option<usize> {
                                        let mut idx = current.min(count - 1);
                                        let mut steps = 0_usize;
                                        for _ in 0..count {
                                            idx = (idx as isize + dir).rem_euclid(count as isize)
                                                as usize;
                                            if !items[idx].is_disabled() {
                                                steps += 1;
                                                if idx == clicked_index {
                                                    return Some(steps);
                                                }
                                            }
                                        }
                                        None
                                    };
                                    let fwd = enabled_steps(1);
                                    let bwd = enabled_steps(-1);
                                    match (fwd, bwd) {
                                        (Some(f), Some(b)) if b < f => {
                                            for _ in 0..b {
                                                shell.publish(CodeEditorEvent::CodeActionKey(
                                                    CompletionKey::Previous,
                                                ));
                                            }
                                        }
                                        (Some(f), _) => {
                                            for _ in 0..f {
                                                shell.publish(CodeEditorEvent::CodeActionKey(
                                                    CompletionKey::Next,
                                                ));
                                            }
                                        }
                                        (None, Some(b)) => {
                                            for _ in 0..b {
                                                shell.publish(CodeEditorEvent::CodeActionKey(
                                                    CompletionKey::Previous,
                                                ));
                                            }
                                        }
                                        (None, None) => {}
                                    }
                                }
                                shell
                                    .publish(CodeEditorEvent::CodeActionKey(CompletionKey::Accept));
                            }
                        }
                        internal.focused = true;
                        shell.capture_event();
                        shell.request_redraw();
                        return;
                    }
                    if sig_rect.is_some_and(|rect| rect.contains(point)) {
                        internal.focused = true;
                        shell.capture_event();
                        shell.request_redraw();
                        return;
                    }
                }
                let rel_x = point.x - bounds.x;
                if metrics.minimap_width > 0.0 && rel_x >= bounds.width - metrics.minimap_width {
                    internal.focused = true;
                    let doc = self.document(internal.cache.as_ref());
                    let vis_lines = if internal.folded.is_empty() {
                        None
                    } else {
                        Some(visible_buffer_lines(&doc, &internal.folded))
                    };
                    let total = vis_lines
                        .as_ref()
                        .map_or_else(|| doc.line_count(), Vec::len)
                        .max(1);
                    let capacity = minimap_capacity(total, bounds.height, &metrics).max(1);
                    let row = (((point.y - bounds.y - metrics.dp(6.0)) / metrics.dp(6.0))
                        .floor()
                        .max(0.0) as usize)
                        .min(capacity - 1);
                    // Balikkan skala gambar minimap ke baris dokumen
                    // terlihat; klik di bawah batang terakhir tidak
                    // melompat melewati akhir dokumen.
                    let vis_index = (row * total / capacity).min(total - 1);
                    let index = vis_lines
                        .as_ref()
                        .and_then(|lines| lines.get(vis_index).copied())
                        .unwrap_or(vis_index);
                    let target = index
                        .saturating_sub(5)
                        .min(doc.line_count().saturating_sub(1));
                    let map = self.visual_map(&doc, internal, bounds, &metrics);
                    let target_row = map
                        .first_row_of_line(target)
                        .unwrap_or_else(|| self.start_row(&map, internal));
                    let plan = self.scroll_publish_plan(&map, target_row);
                    drop(map);
                    drop(doc);
                    apply_scroll_plan(internal, target_row, plan, shell);
                    shell.capture_event();
                    shell.request_redraw();
                    return;
                }
                if metrics.scrollbar_width > 0.0
                    && rel_x >= bounds.width - metrics.minimap_width - metrics.scrollbar_width
                {
                    // Simpan offset pegangan bila klik jatuh di dalam thumb
                    // agar thumb tidak melompat ke tengah kursor.
                    internal.focused = true;
                    let doc = self.document(internal.cache.as_ref());
                    let map = self.visual_map(&doc, internal, bounds, &metrics);
                    let total_rows = map.row_count();
                    let capacity = metrics.full_rows_for_height(bounds.height);
                    let start_row = self.start_row(&map, internal);
                    let (thumb_offset, thumb_height) = scrollbar_thumb(
                        bounds.height,
                        capacity,
                        total_rows,
                        start_row,
                        metrics.dp(28.0),
                    );
                    let thumb_top = bounds.y + thumb_offset;
                    if point.y >= thumb_top && point.y <= thumb_top + thumb_height {
                        let grab_offset = point.y - thumb_top;
                        drop(map);
                        drop(doc);
                        internal.scrollbar_drag_offset = Some(grab_offset);
                    } else {
                        let grab_offset = thumb_height / 2.0;
                        let target_row = scrollbar_target_with_thumb(
                            bounds,
                            thumb_height,
                            total_rows,
                            point.y - grab_offset,
                        );
                        let plan = self.scroll_publish_plan(&map, target_row);
                        drop(map);
                        drop(doc);
                        internal.scrollbar_drag_offset = Some(grab_offset);
                        apply_scroll_plan(internal, target_row, plan, shell);
                    }
                    shell.capture_event();
                    shell.request_redraw();
                    return;
                }
                let doc = self.document(internal.cache.as_ref());
                // Klik kepala scope menempel menggulir kembali ke
                // baris kepalanya, bukan memilih teks di bawahnya.
                {
                    let map = self.visual_map(&doc, internal, bounds, &metrics);
                    let sticky = self.sticky_headers_for(&doc, &map, internal);
                    let rel_y = point.y - bounds.y - metrics.pad_top;
                    if rel_y >= 0.0 {
                        let index = (rel_y / metrics.line_height).floor() as usize;
                        if let Some(header) = sticky.get(index) {
                            let target_row = map
                                .first_row_of_line(header.start_line)
                                .unwrap_or_else(|| self.start_row(&map, internal));
                            let plan = self.scroll_publish_plan(&map, target_row);
                            drop(map);
                            drop(doc);
                            internal.focused = true;
                            internal.goal_columns.clear();
                            apply_scroll_plan(internal, target_row, plan, shell);
                            shell.capture_event();
                            shell.request_redraw();
                            return;
                        }
                    }
                }
                let (line, offset) = self.offset_at(&doc, internal, bounds, point);
                let glyph_offset = self.glyph_offset_at(&doc, internal, bounds, point);
                let fold_range = doc
                    .folds
                    .iter()
                    .find(|fold| fold.start_line == line)
                    .cloned();
                // Klik ganda di atas inlay hint memilih kata yang
                // dianotasi hint itu (kata sesudah offset sisipan
                // menang, selain itu kata sebelumnya); klik ganda
                // pada glyph buffer memilih glyph yang diklik,
                // dengan kolom yang sudah memperhitungkan lebar
                // hint lewat peta baris visual yang sama.
                let word_bounds = match self.inlay_hint_offset_at(&doc, internal, bounds, point) {
                    Some(hint_offset) => word_range_at(&doc.text, hint_offset),
                    None => word_range_clicked(&doc.text, glyph_offset, offset),
                };
                let line_bounds = line_selection_bounds(&doc, offset);
                // Klik di area kosong bawah baris terakhir tidak
                // boleh melipat baris terakhir yang dijepit offset_at.
                let map = self.visual_map(&doc, internal, bounds, &metrics);
                let drawn = self.visible_visual_rows(&map, bounds, &metrics, internal);
                let drawn_rows = drawn.len();
                let rel_y = point.y - bounds.y - metrics.pad_top;
                let clicked_row = if rel_y >= 0.0 {
                    (rel_y / metrics.line_height).floor() as usize
                } else {
                    usize::MAX
                };
                let on_first_visual_row = drawn
                    .get(clicked_row)
                    .and_then(|row| map.row(*row))
                    .is_some_and(|visual| !visual.is_continuation());
                let on_drawn_row = rel_y >= 0.0 && rel_y < drawn_rows as f32 * metrics.line_height;
                let fold_line_end = doc.line_range(line).end;
                let cursor_line = doc.line_of(self.state.selection().head.min(doc.text.len()));
                drop(doc);
                if fold_range.is_some()
                    && on_drawn_row
                    && on_first_visual_row
                    && rel_x >= metrics.fold_x
                    && rel_x < metrics.fold_x + metrics.fold_width
                {
                    let folding = !internal.folded.remove(&line);
                    if folding {
                        internal.folded.insert(line);
                        // Kursor di dalam wilayah yang dilipat pindah
                        // ke akhir baris kepala agar tidak hilang.
                        if let Some(range) = &fold_range {
                            if cursor_line > line && cursor_line <= range.end_line {
                                shell.publish(CodeEditorEvent::SetSelection(Selection::cursor(
                                    fold_line_end,
                                )));
                            }
                        }
                    }
                    // Tandai sinkronisasi ulang agar lipatan optimistis
                    // tidak desync permanen bila host mengabaikan ToggleFold.
                    internal.pending_fold_sync = true;
                    shell.publish(CodeEditorEvent::Action(Action::ToggleFold { line }));
                    shell.capture_event();
                    shell.request_redraw();
                    return;
                }
                internal.focused = true;
                internal.goal_columns.clear();
                if internal.modifiers.alt() {
                    // Alt+klik menambah kursor di titik klik
                    // tanpa membuang kursor yang sudah ada.
                    shell.publish(CodeEditorEvent::Action(Action::AddCursorAt { offset }));
                    internal.last_click = None;
                    shell.capture_event();
                    shell.request_redraw();
                    return;
                }
                let now = Instant::now();
                let click_count = next_click_count(internal.last_click, now, point);
                internal.last_click = Some((now, point, click_count));
                match click_count {
                    3 => {
                        let (start, end) = line_bounds;
                        shell.publish(CodeEditorEvent::SetSelection(Selection::new(start, end)));
                        internal.dragging = Some(DragMode::Line {
                            anchor_start: start,
                            anchor_end: end,
                        });
                    }
                    2 => {
                        let (start, end) = word_bounds;
                        shell.publish(CodeEditorEvent::SetSelection(Selection::new(start, end)));
                        internal.dragging = Some(DragMode::Word {
                            anchor_start: start,
                            anchor_end: end,
                        });
                    }
                    _ => {
                        if internal.modifiers.shift() {
                            let anchor = self.state.selection().anchor;
                            shell.publish(CodeEditorEvent::SetSelection(Selection::new(
                                anchor, offset,
                            )));
                            internal.dragging = Some(DragMode::Char { anchor });
                        } else {
                            shell.publish(CodeEditorEvent::SetSelection(Selection::cursor(offset)));
                            internal.dragging = Some(DragMode::Char { anchor: offset });
                        }
                    }
                }
                shell.capture_event();
                shell.request_redraw();
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                let was_dragging = internal.dragging.take().is_some();
                let was_scrollbar = internal.scrollbar_drag_offset.take().is_some();
                if was_dragging || was_scrollbar {
                    shell.capture_event();
                }
            }
            Event::Mouse(mouse::Event::CursorMoved { position }) => {
                if let Some(grab_offset) = internal.scrollbar_drag_offset {
                    let metrics = self.metrics();
                    let doc = self.document(internal.cache.as_ref());
                    let map = self.visual_map(&doc, internal, bounds, &metrics);
                    let total_rows = map.row_count();
                    let capacity = metrics.full_rows_for_height(bounds.height);
                    let start_row = self.start_row(&map, internal);
                    let (_, thumb_height) = scrollbar_thumb(
                        bounds.height,
                        capacity,
                        total_rows,
                        start_row,
                        metrics.dp(28.0),
                    );
                    let target_row = scrollbar_target_with_thumb(
                        bounds,
                        thumb_height,
                        total_rows,
                        position.y - grab_offset,
                    );
                    let plan = self.scroll_publish_plan(&map, target_row);
                    drop(map);
                    drop(doc);
                    apply_scroll_plan(internal, target_row, plan, shell);
                    shell.capture_event();
                    shell.request_redraw();
                    return;
                }
                let Some(mode) = internal.dragging else {
                    return;
                };
                // Seret yang berpindah jauh membatalkan rangkaian
                // klik: klik tunggal berikutnya adalah kursor
                // biasa, bukan klik ketiga dari rangkaian lama.
                if let Some((_, click_point, _)) = internal.last_click {
                    if position.distance(click_point) >= 5.0 {
                        internal.last_click = None;
                    }
                }
                let metrics = self.metrics();
                // Menyeret seleksi melewati tepi atas/bawah
                // menggulir tampilan satu baris visual per gerakan,
                // lewat pelacak internal agar tetap bergerak juga
                // di dalam baris lanjutan soft-wrap.
                let drag_delta = if position.y < bounds.y + metrics.pad_top {
                    -1_isize
                } else if position.y > bounds.y + bounds.height - metrics.pad_top {
                    1
                } else {
                    0
                };
                if drag_delta != 0 {
                    let doc = self.document(internal.cache.as_ref());
                    let map = self.visual_map(&doc, internal, bounds, &metrics);
                    let start = self.start_row(&map, internal);
                    if let Some(target_row) =
                        wheel_scroll_target(start, drag_delta, map.row_count())
                    {
                        let plan = self.scroll_publish_plan(&map, target_row);
                        drop(map);
                        drop(doc);
                        apply_scroll_plan(internal, target_row, plan, shell);
                    }
                }
                let doc = self.document(internal.cache.as_ref());
                let (_, offset) = self.offset_at(&doc, internal, bounds, *position);
                let next = match mode {
                    DragMode::Char { anchor } => Selection::new(anchor, offset),
                    DragMode::Word {
                        anchor_start,
                        anchor_end,
                    } => {
                        let (word_start, word_end) = word_range_at(&doc.text, offset);
                        if offset >= anchor_start {
                            Selection::new(anchor_start, word_end.max(anchor_end))
                        } else {
                            Selection::new(anchor_end, word_start.min(anchor_start))
                        }
                    }
                    DragMode::Line {
                        anchor_start,
                        anchor_end,
                    } => {
                        let (line_start, line_end) = line_selection_bounds(&doc, offset);
                        if offset >= anchor_start {
                            Selection::new(anchor_start, line_end.max(anchor_end))
                        } else {
                            Selection::new(anchor_end, line_start.min(anchor_start))
                        }
                    }
                };
                if next != self.state.selection() {
                    shell.publish(CodeEditorEvent::SetSelection(next));
                }
                shell.capture_event();
                shell.request_redraw();
            }
            Event::Mouse(mouse::Event::WheelScrolled { delta }) => {
                if !cursor.is_over(bounds) {
                    return;
                }
                // Delta iced positif berarti isi bergerak ke
                // kanan/bawah (viewport ke kiri/atas), jadi jumlah
                // gulir turun/kanan adalah negasinya. Akumulasi
                // pecahan: roda trackpad mengirim delta kecil yang
                // hilang bila langsung dibulatkan.
                let (scroll_right, scroll_down) = match delta {
                    mouse::ScrollDelta::Lines { x, y } => (-*x * 3.0, -*y * 3.0),
                    mouse::ScrollDelta::Pixels { x, y } => (-*x / 20.0, -*y / 20.0),
                };
                if scroll_right == 0.0 && scroll_down == 0.0 {
                    return;
                }
                let shift = internal.modifiers.shift();
                // Shift+roda menggulir mendatar; macOS menukar
                // sumbu roda saat Shift, jadi di sana sumbu x yang
                // membawa gerakan vertikal roda (sama seperti
                // widget scrollable iced).
                let (vertical_raw, horizontal_raw) = if shift {
                    let raw = if cfg!(target_os = "macos") && scroll_right != 0.0 {
                        scroll_right
                    } else if scroll_down != 0.0 {
                        scroll_down
                    } else {
                        scroll_right
                    };
                    (0.0, raw)
                } else {
                    (scroll_down, scroll_right)
                };
                // Batas gulir saat ini, untuk memutuskan apakah
                // roda ini menggerakkan editor atau diteruskan ke
                // halaman induk yang bisa digulir.
                let metrics = self.metrics();
                let (start_row, row_count, max_column) = {
                    let doc = self.document(internal.cache.as_ref());
                    let map = self.visual_map(&doc, internal, bounds, &metrics);
                    let start_row = self.start_row(&map, internal);
                    let rows = self.visible_visual_rows(&map, bounds, &metrics, internal);
                    // Batas geser mendatar memakai lebar tampilan
                    // termasuk inlay hint, sama seperti penjepitan
                    // h_offset di layout: end_column buffer saja
                    // membuat ujung baris ber-hint tidak terjangkau
                    // roda mendatar.
                    let max_column = rows
                        .iter()
                        .filter_map(|row| map.row(*row))
                        .map(|visual| visual.display_width())
                        .max()
                        .unwrap_or(0);
                    (start_row, map.row_count(), max_column)
                };
                let mut moved = false;
                if vertical_raw != 0.0 {
                    internal.wheel_accum += vertical_raw;
                    let whole = internal.wheel_accum.trunc();
                    if whole != 0.0 {
                        internal.wheel_accum -= whole;
                        if let Some(target_row) =
                            wheel_scroll_target(start_row, whole as isize, row_count)
                        {
                            let doc = self.document(internal.cache.as_ref());
                            let map = self.visual_map(&doc, internal, bounds, &metrics);
                            let plan = self.scroll_publish_plan(&map, target_row);
                            drop(map);
                            drop(doc);
                            apply_scroll_plan(internal, target_row, plan, shell);
                            moved = true;
                        }
                    }
                }
                // Roda mendatar (trackpad/tilt wheel) dan
                // Shift+roda menggeser baris panjang tanpa wrap;
                // dengan soft-wrap tidak ada geser mendatar.
                if horizontal_raw != 0.0 && !self.wrap_enabled() {
                    internal.h_wheel_accum += horizontal_raw * 4.0;
                    let whole = internal.h_wheel_accum.trunc();
                    if whole != 0.0 {
                        internal.h_wheel_accum -= whole;
                        if let Some(target) =
                            horizontal_scroll_target(internal.h_offset, whole as isize, max_column)
                        {
                            internal.h_offset = target;
                            moved = true;
                        }
                    }
                }
                // Hanya tangkap roda yang benar-benar menggerakkan
                // editor, atau pecahan trackpad yang sedang
                // terakumulasi ke arah yang masih bisa bergerak:
                // di tepi dokumen gulir diteruskan ke halaman
                // induk, bukan ditelan editor.
                let can_move_vertical = (vertical_raw > 0.0 && start_row + 1 < row_count)
                    || (vertical_raw < 0.0 && start_row > 0);
                let can_move_horizontal = !self.wrap_enabled()
                    && ((horizontal_raw > 0.0 && internal.h_offset < max_column)
                        || (horizontal_raw < 0.0 && internal.h_offset > 0));
                if moved || can_move_vertical || can_move_horizontal {
                    shell.capture_event();
                    shell.request_redraw();
                }
            }
            Event::Keyboard(KeyboardEvent::ModifiersChanged(modifiers)) => {
                internal.modifiers = *modifiers;
            }
            Event::Keyboard(KeyboardEvent::KeyPressed {
                key,
                modified_key,
                physical_key,
                modifiers,
                text,
                ..
            }) => {
                internal.modifiers = *modifiers;
                if internal.focused {
                    self.handle_key(
                        internal,
                        bounds,
                        key,
                        modified_key,
                        *physical_key,
                        *modifiers,
                        text.as_deref(),
                        clipboard,
                        shell,
                    );
                }
            }
            Event::InputMethod(input_method::Event::Preedit(content, _)) => {
                if internal.focused {
                    internal.preedit = if content.is_empty() {
                        None
                    } else {
                        Some(content.clone())
                    };
                    shell.request_redraw();
                }
            }
            Event::InputMethod(input_method::Event::Commit(content))
                if internal.focused && !content.is_empty() =>
            {
                internal.preedit = None;
                let normalized = normalize_line_endings(content);
                shell.publish(CodeEditorEvent::Action(Action::Insert(normalized.clone())));
                self.publish_signature_trigger(shell, &normalized);
                shell.capture_event();
                shell.request_redraw();
            }
            _ => {}
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        let bounds = layout.bounds();
        let Some(point) = cursor.position_over(bounds) else {
            return mouse::Interaction::None;
        };
        let internal = tree.state.downcast_ref::<Internal>();
        let metrics = self.metrics();
        if self.signature_popup_open() || self.code_action_menu_open() {
            let doc = self.document(internal.cache.as_ref());
            let map = self.visual_map(&doc, internal, bounds, &metrics);
            let rows = self.visible_visual_rows(&map, bounds, &metrics, internal);
            let (sig_rect, menu_rect) =
                self.active_popup_rects(&doc, &map, &rows, bounds, &metrics, internal);
            if menu_rect.is_some_and(|rect| rect.contains(point)) {
                return mouse::Interaction::Pointer;
            }
            if sig_rect.is_some_and(|rect| rect.contains(point)) {
                return mouse::Interaction::Idle;
            }
        }
        let rel_x = point.x - bounds.x;
        let code_right = metrics.code_right(bounds);
        if rel_x >= bounds.width - metrics.minimap_width - metrics.scrollbar_width
            && (metrics.minimap_width > 0.0 || metrics.scrollbar_width > 0.0)
        {
            return mouse::Interaction::Pointer;
        }
        if self.sticky_scroll && self.sticky_max_headers > 0 && point.x < code_right {
            let doc = self.document(internal.cache.as_ref());
            let map = self.visual_map(&doc, internal, bounds, &metrics);
            let sticky = self.sticky_headers_for(&doc, &map, internal);
            let rel_y = point.y - bounds.y - metrics.pad_top;
            if rel_y >= 0.0 && (rel_y / metrics.line_height).floor() < sticky.len() as f32 {
                return mouse::Interaction::Pointer;
            }
        }
        if rel_x >= metrics.fold_x && rel_x < metrics.fold_x + metrics.fold_width {
            let doc = self.document(internal.cache.as_ref());
            let (line, _) = self.offset_at(&doc, internal, bounds, point);
            let map = self.visual_map(&doc, internal, bounds, &metrics);
            let drawn_rows = self
                .visible_visual_rows(&map, bounds, &metrics, internal)
                .len();
            let rel_y = point.y - bounds.y - metrics.pad_top;
            if rel_y >= 0.0
                && rel_y < drawn_rows as f32 * metrics.line_height
                && doc.folds.iter().any(|fold| fold.start_line == line)
            {
                return mouse::Interaction::Pointer;
            }
        }
        mouse::Interaction::Text
    }
}

/// Menerapkan rencana gulir ke baris visual `target_row`:
/// mencatatnya di pelacak internal (tampilan bergerak seketika,
/// juga bila aplikasi mengabaikan atau menjepit event-nya) dan
/// menerbitkan [`CodeEditorEvent::Scroll`] bila satuan aplikasi
/// ikut berpindah.
fn apply_scroll_plan(
    internal: &mut Internal,
    target_row: usize,
    plan: (f32, HostScroll),
    shell: &mut Shell<'_, CodeEditorEvent>,
) {
    let (delta, predicted_host) = plan;
    internal.scroll.set_override(target_row, predicted_host);
    if delta != 0.0 {
        shell.publish(CodeEditorEvent::Scroll(delta));
    }
}

fn publish_action(shell: &mut Shell<'_, CodeEditorEvent>, action: Action) {
    shell.publish(CodeEditorEvent::Action(action));
    shell.capture_event();
    shell.request_redraw();
}

fn to_key_event(key: &Key, modifiers: IcedModifiers, latin: Option<char>) -> Option<KeyEvent> {
    let command = modifiers.control() || modifiers.logo();
    let code = match key.as_ref() {
        Key::Named(key::Named::ArrowLeft) => KeyCode::Left,
        Key::Named(key::Named::ArrowRight) => KeyCode::Right,
        Key::Named(key::Named::ArrowUp) => KeyCode::Up,
        Key::Named(key::Named::ArrowDown) => KeyCode::Down,
        Key::Named(key::Named::Home) => KeyCode::Home,
        Key::Named(key::Named::End) => KeyCode::End,
        Key::Named(key::Named::PageUp) => KeyCode::PageUp,
        Key::Named(key::Named::PageDown) => KeyCode::PageDown,
        Key::Named(key::Named::Backspace) => KeyCode::Backspace,
        Key::Named(key::Named::Delete) => KeyCode::Delete,
        Key::Named(key::Named::Enter) => KeyCode::Enter,
        Key::Named(key::Named::Tab) => KeyCode::Tab,
        Key::Named(key::Named::Escape) => KeyCode::Escape,
        Key::Named(key::Named::Space) => KeyCode::Char(' '),
        Key::Named(key::Named::F1) => KeyCode::Function(1),
        Key::Named(key::Named::F2) => KeyCode::Function(2),
        Key::Named(key::Named::F3) => KeyCode::Function(3),
        Key::Named(key::Named::F4) => KeyCode::Function(4),
        Key::Named(key::Named::F5) => KeyCode::Function(5),
        Key::Named(key::Named::F6) => KeyCode::Function(6),
        Key::Named(key::Named::F7) => KeyCode::Function(7),
        Key::Named(key::Named::F8) => KeyCode::Function(8),
        Key::Named(key::Named::F9) => KeyCode::Function(9),
        Key::Named(key::Named::F10) => KeyCode::Function(10),
        Key::Named(key::Named::F11) => KeyCode::Function(11),
        Key::Named(key::Named::F12) => KeyCode::Function(12),
        Key::Character(text) => {
            // Pintasan perintah/Alt memakai huruf Latin tombol
            // fisik agar Ctrl+Z/Y/A dan Alt+huruf tetap bekerja
            // pada tata letak non-Latin.
            if command || modifiers.alt() {
                if let Some(ch) = latin {
                    KeyCode::Char(ch)
                } else {
                    let mut chars = text.chars();
                    let ch = chars.next()?;
                    if chars.next().is_some() {
                        return None;
                    }
                    KeyCode::Char(ch.to_ascii_lowercase())
                }
            } else {
                let mut chars = text.chars();
                let ch = chars.next()?;
                if chars.next().is_some() {
                    return None;
                }
                KeyCode::Char(ch)
            }
        }
        _ => return None,
    };
    Some(KeyEvent::new(
        code,
        Modifiers {
            ctrl: modifiers.control(),
            shift: modifiers.shift(),
            alt: modifiers.alt(),
            meta: modifiers.logo(),
        },
    ))
}

impl CodeEditor<'_> {
    /// Menerbitkan action dari keymap, mengisi jumlah baris
    /// halaman dari kapasitas viewport sebenarnya dan menangani
    /// gerak vertikal soft-wrap satu kursor selebar widget ini
    /// (lebar EditorWidth hanya widget yang tahu). `true` bila
    /// action sudah ditangani di sini.
    fn publish_keymap_action(
        &self,
        internal: &mut Internal,
        bounds: Rectangle,
        action: Action,
        shell: &mut Shell<'_, CodeEditorEvent>,
    ) -> bool {
        let page = page_rows(self.metrics().full_rows_for_height(bounds.height));
        let action = match action {
            Action::MovePageUp { extend, rows: 0 } => Action::MovePageUp { extend, rows: page },
            Action::MovePageDown { extend, rows: 0 } => Action::MovePageDown { extend, rows: page },
            other => other,
        };
        // Escape dengan satu kursor melepaskan fokus tanpa
        // ditangkap, agar aplikasi tetap menerima Escape untuk
        // menutup modal/pencarian/popup-nya.
        if action == Action::RemoveSecondaryCursors && self.state.cursor_count() <= 1 {
            internal.focused = false;
            internal.preedit = None;
            internal.pending_chord.clear();
            shell.request_redraw();
            return true;
        }
        let vertical = match &action {
            Action::MoveUp { extend } => Some((-1_isize, *extend)),
            Action::MoveDown { extend } => Some((1, *extend)),
            Action::MovePageUp { extend, rows } => Some((-(*rows as isize), *extend)),
            Action::MovePageDown { extend, rows } => Some((*rows as isize, *extend)),
            _ => None,
        };
        if vertical.is_none() {
            internal.goal_columns.clear();
        }
        if self.wrap_enabled() {
            let selections = self.state.selections();
            let single = selections.len() == 1;
            if let Some((delta, extend)) = vertical {
                if single {
                    let metrics = self.metrics();
                    let doc = self.document(internal.cache.as_ref());
                    let map = self.visual_map(&doc, internal, bounds, &metrics);
                    let selection = selections[0];
                    let prev_goal = internal.goal_columns.first().copied().flatten();
                    let (target, goal) =
                        map.move_vertical(&doc.text, selection.head, delta, prev_goal);
                    internal.goal_columns = vec![Some(goal)];
                    let next = if extend {
                        selection.extend_to(target)
                    } else {
                        Selection::cursor(target)
                    };
                    shell.publish(CodeEditorEvent::SetSelection(next));
                    shell.capture_event();
                    shell.request_redraw();
                    return true;
                } else if !extend {
                    // Multi-kursor di bawah soft-wrap: pindahkan setiap kursor
                    // secara visual lalu kirim sebagai SetSelection + AddCursorAt
                    // (CodeEditorEvent::SetSelection hanya menyimpan satu selection,
                    // sehingga cabang extend tetap jatuh ke EditorState agar anchor
                    // seleksi sekunder tidak hilang).
                    let metrics = self.metrics();
                    let doc = self.document(internal.cache.as_ref());
                    let map = self.visual_map(&doc, internal, bounds, &metrics);
                    let mut next_goals = Vec::with_capacity(selections.len());
                    let mut next_offsets = Vec::with_capacity(selections.len());
                    for (index, selection) in selections.iter().enumerate() {
                        let prev_goal = internal.goal_columns.get(index).copied().flatten();
                        let (target, goal) =
                            map.move_vertical(&doc.text, selection.head, delta, prev_goal);
                        next_goals.push(Some(goal));
                        next_offsets.push(target);
                    }
                    internal.goal_columns = next_goals;
                    if let Some((first, rest)) = next_offsets.split_first() {
                        shell.publish(CodeEditorEvent::SetSelection(Selection::cursor(*first)));
                        for offset in rest {
                            shell.publish(CodeEditorEvent::Action(Action::AddCursorAt {
                                offset: *offset,
                            }));
                        }
                        shell.capture_event();
                        shell.request_redraw();
                        return true;
                    }
                }
            }
            // Home/End mengikuti baris visual widget ini; untuk satu kursor,
            // Home di baris non-lanjutan jatuh ke smart-home baris buffer.
            if let Action::MoveLineStart { extend } | Action::MoveLineEnd { extend } = action {
                let to_start = matches!(action, Action::MoveLineStart { .. });
                if single {
                    let metrics = self.metrics();
                    let doc = self.document(internal.cache.as_ref());
                    let map = self.visual_map(&doc, internal, bounds, &metrics);
                    let selection = selections[0];
                    if let Some(visual) = map
                        .row_for_offset(selection.head)
                        .and_then(|row| map.row(row))
                    {
                        let target = if to_start {
                            if visual.is_continuation() && selection.head != visual.range.start {
                                Some(visual.range.start)
                            } else {
                                None
                            }
                        } else {
                            Some(visual.range.end)
                        };
                        if let Some(target) = target {
                            let next = if extend {
                                selection.extend_to(target)
                            } else {
                                Selection::cursor(target)
                            };
                            shell.publish(CodeEditorEvent::SetSelection(next));
                            shell.capture_event();
                            shell.request_redraw();
                            return true;
                        }
                    }
                } else if !extend {
                    let metrics = self.metrics();
                    let doc = self.document(internal.cache.as_ref());
                    let map = self.visual_map(&doc, internal, bounds, &metrics);
                    let mut next_offsets = Vec::with_capacity(selections.len());
                    for selection in selections {
                        let target = map
                            .row_for_offset(selection.head)
                            .and_then(|row| map.row(row))
                            .map(|visual| {
                                if to_start {
                                    if visual.is_continuation()
                                        && selection.head != visual.range.start
                                    {
                                        visual.range.start
                                    } else {
                                        let line_range = doc.line_range(visual.buffer_line);
                                        let line_text = &doc.text[line_range.clone()];
                                        let indent_end = line_range.start
                                            + line_text
                                                .char_indices()
                                                .find(|(_, ch)| *ch != ' ' && *ch != '\t')
                                                .map_or(line_text.len(), |(idx, _)| idx);
                                        if selection.head != indent_end {
                                            indent_end
                                        } else {
                                            line_range.start
                                        }
                                    }
                                } else {
                                    visual.range.end
                                }
                            })
                            .unwrap_or(selection.head);
                        next_offsets.push(target);
                    }
                    if let Some((first, rest)) = next_offsets.split_first() {
                        shell.publish(CodeEditorEvent::SetSelection(Selection::cursor(*first)));
                        for offset in rest {
                            shell.publish(CodeEditorEvent::Action(Action::AddCursorAt {
                                offset: *offset,
                            }));
                        }
                        shell.capture_event();
                        shell.request_redraw();
                        return true;
                    }
                }
            }
        }
        // Event bantuan tanda tangan mengikuti action-nya, bukan
        // tombol fisiknya: sisipan karakter pemicu dari ikatan
        // keymap/chord aplikasi membuka atau memajukan popup sama
        // seperti mengetiknya, dan hapus/Enter (action
        // DeleteBackward/DeleteForward/Insert("\n") pada keymap
        // bawaan) selagi popup tampil memicu ulang. Tanpa ini
        // keymap-first mematahkan popup yang dulu ditangani cabang
        // tombol terkunci.
        let signature_insert = match &action {
            Action::InsertChar(ch) => Some(ch.to_string()),
            Action::Insert(text) if text != "\n" => Some(text.clone()),
            _ => None,
        };
        let signature_retrigger = self.signature_popup_open()
            && (matches!(action, Action::DeleteBackward | Action::DeleteForward)
                || matches!(&action, Action::Insert(text) if text == "\n"));
        publish_action(shell, action);
        if let Some(inserted) = signature_insert {
            self.publish_signature_trigger(shell, &inserted);
        } else if signature_retrigger {
            shell.publish(CodeEditorEvent::SignatureHelpRetrigger);
        }
        true
    }

    #[allow(clippy::too_many_arguments)]
    fn handle_key(
        &self,
        internal: &mut Internal,
        bounds: Rectangle,
        key: &Key,
        _modified_key: &Key,
        physical_key: key::Physical,
        modifiers: IcedModifiers,
        text: Option<&str>,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, CodeEditorEvent>,
    ) {
        let command = modifiers.control() || modifiers.logo();

        // Urutan prioritas tombol: popup yang sedang terbuka
        // (penyelesaian, menu code action, bantuan tanda tangan)
        // mengambil tombol navigasinya lebih dulu, baru urutan
        // chord dan ikatan keymap aplikasi, lalu tombol aplikasi
        // yang diteruskan, dan terakhir teks tercetak. Dengan
        // begitu keymap-first tidak mematahkan event popup LSP,
        // dan popup tidak menelan ikatan aplikasi di luar tombol
        // navigasinya. Tombol yang dimakan popup membatalkan
        // urutan chord yang sedang menunggu.
        //
        // Popup penyelesaian aplikasi mengambil alih tombol navigasi;
        // tanpa ini ↑/↓ menggerakkan kursor dan Enter menyisipkan
        // baris baru di belakang popup.
        if self.completion_mode && !command {
            let completion_key = match key.as_ref() {
                Key::Named(key::Named::ArrowUp) => Some(CompletionKey::Previous),
                Key::Named(key::Named::ArrowDown) => Some(CompletionKey::Next),
                Key::Named(key::Named::Enter | key::Named::Tab) => Some(CompletionKey::Accept),
                Key::Named(key::Named::Escape) => Some(CompletionKey::Dismiss),
                _ => None,
            };
            if let Some(completion_key) = completion_key {
                internal.pending_chord.clear();
                shell.publish(CodeEditorEvent::CompletionKey(completion_key));
                shell.capture_event();
                shell.request_redraw();
                return;
            }
        }

        // Menu code action yang terbuka mengambil alih tombol
        // navigasi yang sama, mendahului popup bantuan tanda tangan.
        if self.code_action_menu_open() && !command {
            let menu_key = match key.as_ref() {
                Key::Named(key::Named::ArrowUp) => Some(CompletionKey::Previous),
                Key::Named(key::Named::ArrowDown) => Some(CompletionKey::Next),
                Key::Named(key::Named::Enter | key::Named::Tab) => Some(CompletionKey::Accept),
                Key::Named(key::Named::Escape) => Some(CompletionKey::Dismiss),
                _ => None,
            };
            if let Some(menu_key) = menu_key {
                internal.pending_chord.clear();
                shell.publish(CodeEditorEvent::CodeActionKey(menu_key));
                shell.capture_event();
                shell.request_redraw();
                return;
            }
        }

        // Escape menutup popup bantuan tanda tangan tanpa melepas
        // fokus editor, sekaligus membatalkan urutan chord yang
        // menunggu (satu Escape memenuhi keduanya).
        if self.signature_popup_open()
            && !command
            && matches!(key.as_ref(), Key::Named(key::Named::Escape))
        {
            internal.pending_chord.clear();
            shell.publish(CodeEditorEvent::SignatureHelpDismissed);
            shell.capture_event();
            shell.request_redraw();
            return;
        }

        let latin = key.to_latin(physical_key).map(|ch| ch.to_ascii_lowercase());
        let key_event = to_key_event(key, modifiers, latin);

        // Urutan tombol (chord) dari keymap aplikasi, misalnya
        // Ctrl+K Ctrl+0. Escape membatalkan urutan yang menunggu.
        if let Some(event) = key_event {
            if !internal.pending_chord.is_empty()
                && matches!(key.as_ref(), Key::Named(key::Named::Escape))
            {
                internal.pending_chord.clear();
                shell.capture_event();
                shell.request_redraw();
                return;
            }
            match self.keymap.resolve_chord(&internal.pending_chord, event) {
                ChordResolution::Action(action) => {
                    internal.pending_chord.clear();
                    self.publish_keymap_action(internal, bounds, action, shell);
                    return;
                }
                ChordResolution::Pending => {
                    internal.pending_chord.push(event);
                    shell.capture_event();
                    shell.request_redraw();
                    return;
                }
                ChordResolution::None => {
                    // Urutan gagal: urutan menunggu yang sendirinya
                    // lengkap (awalan urutan lebih panjang yang
                    // gagal) atau tombol pertama berikatan tunggal
                    // tetap dijalankan, lalu tombol ini diproses
                    // normal di bawah.
                    let pending = std::mem::take(&mut internal.pending_chord);
                    let fallback = self
                        .keymap
                        .binding_for_chord(&pending)
                        .cloned()
                        .or_else(|| {
                            (pending.len() == 1)
                                .then(|| self.keymap.binding_for(pending[0]).cloned())
                                .flatten()
                        });
                    if let Some(action) = fallback {
                        self.publish_keymap_action(internal, bounds, action, shell);
                    }
                }
            }
        }

        // Tombol milik aplikasi (cari/ganti/simpan/go-to-line/
        // penyelesaian/zoom dan Ctrl+. menu code action)
        // diteruskan tanpa ditangkap, kecuali aplikasi mengikatnya
        // sendiri di keymap editor: ikatan aplikasi selalu menang
        // atas bawaan widget. Keymap bawaan tidak mengikat Ctrl+.,
        // jadi menu code action tetap terbuka seperti sebelumnya.
        if command && !modifiers.alt() {
            let bound = key_event
                .and_then(|event| self.keymap.binding_for(event))
                .is_some();
            if !bound {
                match latin {
                    Some('c') if !modifiers.shift() => {
                        self.copy_editor(internal, false, clipboard, shell);
                        return;
                    }
                    Some('x') if !modifiers.shift() => {
                        self.copy_editor(internal, true, clipboard, shell);
                        return;
                    }
                    Some('v') if !modifiers.shift() => {
                        if let Some(contents) = clipboard.read(clipboard::Kind::Standard) {
                            let normalized = normalize_line_endings(&contents);
                            if !normalized.is_empty() {
                                shell.publish(CodeEditorEvent::Action(Action::Insert(normalized)));
                                if self.signature_popup_open() {
                                    shell.publish(CodeEditorEvent::SignatureHelpRetrigger);
                                }
                            }
                        }
                        shell.capture_event();
                        shell.request_redraw();
                        return;
                    }
                    Some('s' | 'f' | 'h' | 'g' | '=' | '+' | '-') => return,
                    // Ctrl+. membuka menu code action aplikasi.
                    Some('.') => {
                        shell.publish(CodeEditorEvent::CodeActionRequested);
                        shell.capture_event();
                        shell.request_redraw();
                        return;
                    }
                    _ => {}
                }
                if matches!(key.as_ref(), Key::Character(text) if text == ".") {
                    shell.publish(CodeEditorEvent::CodeActionRequested);
                    shell.capture_event();
                    shell.request_redraw();
                    return;
                }
                if matches!(key.as_ref(), Key::Named(key::Named::Space)) {
                    return;
                }
            }
        }

        // Keymap adalah sumber kebenaran binding: tombol bernama,
        // ber-modifier, dan karakter terikat dijalankan dari sana,
        // bukan dari cabang terkunci di widget.
        if let Some(event) = key_event {
            if let Some(action) = self.keymap.binding_for(event).cloned() {
                self.publish_keymap_action(internal, bounds, action, shell);
                return;
            }
        }

        if let Some(text) =
            text.filter(|text| !text.is_empty() && text.chars().all(|ch| !ch.is_control()))
        {
            // AltGr pada banyak tata letak = Ctrl+Alt dan
            // menghasilkan karakter tercetak (mis. @); jangan
            // telan karakter itu. Teks tercetak biasa juga masuk
            // lewat sini agar komposisi/dead-key utuh.
            if !command || modifiers.alt() {
                let mut chars = text.chars();
                match (chars.next(), chars.next()) {
                    (Some(ch), None) => publish_action(shell, Action::InsertChar(ch)),
                    _ => publish_action(shell, Action::Insert(text.to_owned())),
                }
                // Karakter pemicu membuka/memajukan bantuan tanda
                // tangan, kurung tutup selagi popup tampil memicu
                // ulang: diterbitkan sesudah sisipannya.
                self.publish_signature_trigger(shell, text);
                return;
            }
        }
        if let Some(action) = key_event.and_then(|event| self.keymap.resolve(event)) {
            self.publish_keymap_action(internal, bounds, action, shell);
        }
    }

    /// Menerbitkan event bantuan tanda tangan untuk teks yang baru
    /// disisipkan, berdasarkan karakter terakhirnya: karakter
    /// pemicu membuka/memajukan bantuan, kurung tutup selagi popup
    /// tampil memicu ulang.
    fn publish_signature_trigger(&self, shell: &mut Shell<'_, CodeEditorEvent>, inserted: &str) {
        let Some(character) = inserted.chars().next_back() else {
            return;
        };
        let Some(context) = signature_context_for_char(
            character,
            self.signature_trigger_chars,
            self.signature_popup_open(),
        ) else {
            return;
        };
        if context.trigger_character.is_some() {
            shell.publish(CodeEditorEvent::SignatureHelpRequested { trigger: character });
        } else {
            shell.publish(CodeEditorEvent::SignatureHelpRetrigger);
        }
    }

    /// Menyusun teks salinan/potongan untuk seluruh selection aktif.
    /// Mengembalikan `(teks, mode_hapus_baris)`: bila semua selection
    /// kosong, menyalin baris unik terurut; bila ada selection tak
    /// kosong, menggabungkan irisan tiap selection dengan `"\n"`.
    fn copy_payload(&self, doc: &Document<'_>) -> (String, bool) {
        let selections = self.state.selections();
        if selections.iter().all(Selection::is_empty) {
            let mut lines = BTreeSet::new();
            for selection in selections {
                lines.insert(doc.line_of(selection.head.min(doc.text.len())));
            }
            let mut text = String::new();
            for line in lines {
                text.push_str(doc.line_text(line));
                text.push('\n');
            }
            (text, true)
        } else {
            let mut ranges: Vec<Range<usize>> = selections
                .iter()
                .filter(|selection| !selection.is_empty())
                .map(|selection| {
                    let range = selection.range();
                    let start = snap_offset(&doc.text, range.start);
                    let mut end = range.end.min(doc.text.len());
                    while end < doc.text.len() && !doc.text.is_char_boundary(end) {
                        end += 1;
                    }
                    start..end.max(start)
                })
                .collect();
            ranges.sort_by_key(|range| (range.start, range.end));
            let text = ranges
                .into_iter()
                .map(|range| &doc.text[range])
                .collect::<Vec<_>>()
                .join("\n");
            (text, false)
        }
    }

    fn copy_editor(
        &self,
        internal: &Internal,
        cut: bool,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, CodeEditorEvent>,
    ) {
        let doc = self.document(internal.cache.as_ref());
        let (text, line_mode) = self.copy_payload(&doc);
        clipboard.write(clipboard::Kind::Standard, text);
        if cut {
            publish_action(
                shell,
                if line_mode {
                    Action::DeleteLine
                } else {
                    Action::DeleteBackward
                },
            );
            return;
        }
        shell.capture_event();
        shell.request_redraw();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wrap::byte_at_visual;
    use crate::{Action, EditorState, Language};

    #[test]
    fn sel_karakter_lebar_dan_biasa() {
        assert_eq!(char_cells('a'), 1);
        assert_eq!(char_cells('\t'), 4);
        assert_eq!(char_cells('あ'), 2);
        assert_eq!(char_cells('🦀'), 2);
    }

    #[test]
    fn tanda_gabung_tidak_memakan_sel() {
        // e + combining acute digambar sebagai satu glif satu sel.
        assert_eq!(visual_column("e\u{301}x", "e\u{301}x".len()), 2);
        // Pemilih variasi dan ZWJ tidak menambah kolom.
        assert_eq!(visual_column("✈\u{FE0F}", "✈\u{FE0F}".len()), 1);
        assert_eq!(char_cells('\u{200D}'), 0);
        assert_eq!(char_cells('\r'), 0);
    }

    #[test]
    fn kolom_visual_dan_byte_saling_konsisten() {
        let line = "aあe\u{301}b";
        assert_eq!(visual_column(line, line.len()), 5);
        assert_eq!(byte_at_visual(line, 0), 0);
        assert_eq!(byte_at_visual(line, 5), line.len());
    }

    #[test]
    fn inlay_hint_menggeser_kolom_dan_klik() {
        // Baris "tanam(75);" mulai offset 10, hint parameter
        // "jumlah: " (8 sel) disisipkan sebelum "75" (offset 16).
        let line = "tanam(75);";
        let range = 10..20;
        let hints = vec![EditorInlayHint::new(16, "jumlah: ")];
        let line_hints = hints_on_line(&hints, &range, line);
        assert_eq!(line_hints.len(), 1);
        // Sebelum hint kolom tidak berubah; di offset hint kursor
        // duduk sesudah hint; ujung baris bergeser 8 sel.
        assert_eq!(visual_column_with_hints(line, 6, 10, &line_hints), 14);
        assert_eq!(visual_column_with_hints(line, 5, 10, &line_hints), 5);
        assert_eq!(
            visual_column_with_hints(line, line.len(), 10, &line_hints),
            line.len() + 8
        );
        // Klik di atas teks hint mendarat di offset sisipannya,
        // klik sesudah hint memetakan ke byte buffer yang benar
        // (lewat peta baris visual yang sama dengan gambar/klik
        // widget, di sini tanpa wrap).
        let text = format!("0123456789{line}");
        let map = VisualLineMap::build_with_inlays(&text, None, |_| false, &[(16, 8)]);
        assert_eq!(map.offset_at(&text, 0, 6), Some(6));
        assert_eq!(map.offset_at(&text, 0, 16), Some(16));
        assert_eq!(map.offset_at(&text, 0, 20), Some(16));
        assert_eq!(map.offset_at(&text, 0, 24), Some(16));
        assert_eq!(map.offset_at(&text, 0, 25), Some(17));
        assert_eq!(map.offset_at(&text, 0, text.len() + 8), Some(text.len()));
        // Hint di luar baris dan bukan batas karakter diabaikan.
        let stray = vec![
            EditorInlayHint::new(99, "jauh"),
            EditorInlayHint::new(11, "di dalam tanam"),
        ];
        assert_eq!(hints_on_line(&stray, &range, line).len(), 1);
        let unicode_line = "let \u{1f980} = 1;";
        let mid_char = vec![EditorInlayHint::new(5, ": u32")];
        assert!(hints_on_line(&mid_char, &(0..unicode_line.len()), unicode_line).is_empty());
    }

    #[test]
    fn batas_scroll_maksimum_teks_panjang() {
        // 5000 baris: roda turun terus mencapai baris terakhir
        // sebagai baris pertama, tidak pernah melewatinya, dan
        // roda naik kembali ke nol.
        assert_eq!(max_scroll_line(5000), 4999);
        assert_eq!(max_scroll_line(1), 0);
        assert_eq!(max_scroll_line(0), 0);
        let mut scroll = 0usize;
        for _ in 0..3000 {
            scroll = apply_scroll_delta(scroll, 3.0, 5000);
        }
        assert_eq!(scroll, 4999);
        assert_eq!(apply_scroll_delta(scroll, 300.0, 5000), 4999);
        for _ in 0..3000 {
            scroll = apply_scroll_delta(scroll, -3.0, 5000);
        }
        assert_eq!(scroll, 0);
        // Tujuan roda mentok di tepi: None berarti event tidak
        // ditangkap dan halaman induk boleh menggulir.
        assert_eq!(wheel_scroll_target(4999, 3, 5000), None);
        assert_eq!(wheel_scroll_target(0, -3, 5000), None);
        assert_eq!(wheel_scroll_target(4998, 3, 5000), Some(4999));
        assert_eq!(wheel_scroll_target(2, -3, 5000), Some(0));
    }

    #[test]
    fn ensure_visible_ke_baris_terakhir() {
        // Kursor di baris terakhir 5000 baris selalu masuk
        // viewport, dari posisi gulir mana pun.
        for scroll in [0, 100, 4969, 4999] {
            let next = ensure_visible_scroll(scroll, 4999, 31);
            assert!(
                next <= 4999 && 4999 < next + 31,
                "scroll {scroll} -> {next}"
            );
        }
        assert_eq!(ensure_visible_scroll(0, 4999, 31), 4969);
        assert_eq!(ensure_visible_scroll_row(0, 99, 31), 69);
    }

    #[test]
    fn enter_dan_tempel_di_akhir_menggeser_tampilan_mengikuti() {
        // Simulasi layout widget: kapasitas viewport kecil
        // (jendela minimum), aplikasi tidak menjaga kursor sama
        // sekali (scroll_line tetap 0). Pelacak internal harus
        // tetap membuat tampilan turun mengikuti Enter/tempel.
        let capacity = 20;
        let mut state = EditorState::with_text(&"baris\n".repeat(4999), Language::PlainText);
        assert_eq!(state.buffer().line_count(), 5000);
        let mut tracker = ScrollTracker::default();
        tracker.sync_host((None, 0));
        tracker.reveal_cursor(0, Some(0), capacity, 0, 5000);
        assert_eq!(tracker.effective_start(0, 5000), 0);

        // Ctrl+End: kursor melompat ke baris terakhir.
        state.apply(Action::MoveDocumentEnd { extend: false });
        let head = state.selection().head;
        let row = state.cursor_position().line;
        tracker.reveal_cursor(head, Some(row), capacity, 0, 5000);
        let start = tracker.effective_start(0, 5000);
        assert_eq!(start, 4999 + 1 - capacity);
        assert!(row >= start && row < start + capacity);

        // Enter di akhir menambah baris; tampilan turun satu lagi.
        state.apply(Action::Insert("\n".to_owned()));
        assert_eq!(state.buffer().line_count(), 5001);
        let head = state.selection().head;
        let row = state.cursor_position().line;
        tracker.reveal_cursor(head, Some(row), capacity, 0, 5001);
        let start = tracker.effective_start(0, 5001);
        assert_eq!(row, 5000);
        assert!(row >= start && row < start + capacity);

        // Tempel teks panjang di akhir juga diikuti.
        state.apply(Action::Insert("tempel\n".repeat(500)));
        let total = state.buffer().line_count();
        let head = state.selection().head;
        let row = state.cursor_position().line;
        tracker.reveal_cursor(head, Some(row), capacity, 0, total);
        let start = tracker.effective_start(0, total);
        assert!(
            row >= start && row < start + capacity,
            "baris {row} dari {start}"
        );
    }

    #[test]
    fn gulir_roda_menjauhi_kursor_tidak_dibatalkan() {
        // Kursor tidak berpindah: roda ke tengah dokumen bertahan
        // melewati layout berikutnya, tidak disnap balik ke kursor.
        let mut tracker = ScrollTracker::default();
        tracker.sync_host((None, 0));
        tracker.reveal_cursor(0, Some(0), 20, 0, 5000);
        tracker.set_override(2500, (None, 2500));
        tracker.sync_host((None, 2500));
        tracker.reveal_cursor(0, Some(0), 20, 2500, 5000);
        assert_eq!(tracker.effective_start(2500, 5000), 2500);
        // Tetapi mengetik (kursor berpindah) di luar viewport
        // membawa tampilan kembali ke kursor.
        tracker.reveal_cursor(5, Some(0), 20, 2500, 5000);
        assert_eq!(tracker.effective_start(2500, 5000), 0);
    }

    #[test]
    fn pelacak_menang_atas_host_yang_mengabaikan_dan_kalah_dari_lompatan_luar() {
        let mut tracker = ScrollTracker::default();
        tracker.sync_host((None, 0));
        // Widget menggulir ke baris visual 99, aplikasi menjepit
        // delta-nya ke baris buffer 0 (tidak berubah): override
        // tetap berlaku.
        tracker.set_override(99, (None, 0));
        tracker.sync_host((None, 0));
        assert_eq!(tracker.effective_start(0, 100), 99);
        // Aplikasi melompat sendiri (hasil cari): nilai luar itu
        // menang dan override dibuang.
        tracker.sync_host((None, 40));
        assert_eq!(tracker.effective_start(40, 5000), 40);
    }

    #[test]
    fn baris_sangat_panjang_dengan_soft_wrap_bisa_turun_sampai_akhir() {
        // Satu baris buffer 5000 karakter terputus menjadi 100
        // baris visual. Jalur lama (scroll_line dijepit ke
        // line_count-1 = 0) tidak pernah bisa turun; pelacak
        // baris visual bisa, sampai baris visual terakhir.
        let text = "x".repeat(5000);
        let map = VisualLineMap::build(&text, Some(50), |_| false);
        assert_eq!(map.row_count(), 100);
        let mut start = 0usize;
        for _ in 0..100 {
            if let Some(target) = wheel_scroll_target(start, 3, map.row_count()) {
                start = target;
            }
        }
        assert_eq!(start, 99);
        // Kursor di akhir baris: baris visual 99, ensure per baris
        // visual menggeser tampilan ke sana.
        let cursor_row = map.row_for_offset(text.len()).unwrap();
        assert_eq!(cursor_row, 99);
        assert_eq!(ensure_visible_scroll_row(0, cursor_row, 20), 80);
        // Bilah gulir memakai satuan yang sama: seret ke dasar
        // mencapai baris visual terakhir.
        let bounds = Rectangle::new(Point::ORIGIN, Size::new(520.0, 600.0));
        assert_eq!(scrollbar_target(bounds, map.row_count(), 600.0), 99);
        assert_eq!(scrollbar_target(bounds, map.row_count(), 0.0), 0);
    }

    #[test]
    fn baris_sangat_panjang_tanpa_wrap_gulir_mendatar() {
        // Tanpa wrap satu baris adalah satu baris visual; yang
        // bergerak adalah geser mendatar, dijepit ke kolom akhir
        // baris dan mentok di kedua tepi.
        let text = "y".repeat(5000);
        let map = VisualLineMap::build(&text, None, |_| false);
        assert_eq!(map.row_count(), 1);
        let max_column = map.row(0).unwrap().end_column;
        assert_eq!(max_column, 5000);
        assert_eq!(horizontal_scroll_target(0, 12, max_column), Some(12));
        assert_eq!(horizontal_scroll_target(4995, 12, max_column), Some(5000));
        assert_eq!(horizontal_scroll_target(5000, 12, max_column), None);
        assert_eq!(horizontal_scroll_target(0, -12, max_column), None);
        assert_eq!(horizontal_scroll_target(12, -12, max_column), Some(0));
    }

    #[test]
    fn segmen_dipotong_ke_kolom_terlihat_saat_geser_mendatar() {
        // Regresi bocor visual: segmen baris panjang yang tergeser
        // jauh ke kiri tidak boleh digambar utuh; hanya potongan
        // jendela kolom terlihat yang keluar.
        let text = "0123456789".repeat(30);
        let (clipped, start) = clip_segment_to_columns(&text, 0, 250, 290);
        assert_eq!(start, 250);
        assert_eq!(clipped, "0123456789".repeat(4));
        // Di tepi kanan potongan berhenti di akhir jendela.
        let (clipped, start) = clip_segment_to_columns(&text, 0, 0, 12);
        assert_eq!(start, 0);
        assert_eq!(clipped, "012345678901");
        // Karakter lebar terpotong tepi menjadi spasi selebar sisa
        // terlihatnya, kolom sesudahnya tidak bergeser.
        let (clipped, start) = clip_segment_to_columns("aあb", 0, 2, 4);
        assert_eq!(start, 2);
        assert_eq!(clipped, " b");
        // Tanda gabung yang karakter dasarnya terpotong dibuang,
        // yang dasarnya terlihat dipertahankan.
        let (clipped, _) = clip_segment_to_columns("e\u{301}x", 0, 1, 2);
        assert_eq!(clipped, "x");
        let (clipped, _) = clip_segment_to_columns("e\u{301}x", 0, 0, 1);
        assert_eq!(clipped, "e\u{301}");
    }

    #[test]
    fn thumb_bilah_gulir_mencerminkan_posisi_dan_ukuran_tetap() {
        // Ukuran thumb sebanding kapasitas/total dan tidak
        // menyusut saat mendekati dasar; posisinya mencapai dasar
        // trek tepat di baris terakhir, kebalikan scrollbar_target.
        let (offset_top, height_top) = scrollbar_thumb(600.0, 31, 100, 0, 28.0);
        let (offset_bottom, height_bottom) = scrollbar_thumb(600.0, 31, 100, 99, 28.0);
        assert_eq!(height_top, height_bottom);
        assert!((height_top - 186.0).abs() < 0.01);
        assert_eq!(offset_top, 0.0);
        assert!((offset_bottom + height_bottom - 600.0).abs() < 0.01);
        let (offset_mid, _) = scrollbar_thumb(600.0, 31, 100, 50, 28.0);
        assert!(offset_mid > offset_top && offset_mid < offset_bottom);
        // Dokumen yang muat seluruhnya: thumb memenuhi trek.
        let (offset, height) = scrollbar_thumb(600.0, 31, 10, 0, 28.0);
        assert_eq!((offset, height), (0.0, 600.0));
    }

    #[test]
    fn page_rows_satu_halaman_viewport() {
        assert_eq!(page_rows(37), 36);
        assert_eq!(page_rows(20), 19);
        assert_eq!(page_rows(1), 1);
        assert_eq!(page_rows(0), 1);
    }

    #[test]
    fn batas_kata_identifier_dan_unicode() {
        let text = "let nyawit_editor2 = cafe\u{301} + \u{65e5}\u{672c}\u{8a9e}2;";
        // Identifier huruf/angka/underscore utuh dari tengah,
        // awal, dan akhir kata.
        let start = text.find("nyawit").unwrap();
        for offset in [start, start + 3, start + "nyawit_editor2".len()] {
            let (s, e) = word_range_at(text, offset);
            assert_eq!(&text[s..e], "nyawit_editor2", "offset {offset}");
        }
        // Tanda gabung tidak membelah kata.
        let cafe = text.find("cafe").unwrap();
        let (s, e) = word_range_clicked(text, cafe + 2, cafe + 2);
        assert_eq!(&text[s..e], "cafe\u{301}");
        // Identifier Unicode (CJK + angka) utuh.
        let cjk = text.find('\u{65e5}').unwrap();
        let (s, e) = word_range_clicked(text, cjk, cjk);
        assert_eq!(&text[s..e], "\u{65e5}\u{672c}\u{8a9e}2");
        // Awal dan akhir dokumen/baris.
        let (s, e) = word_range_at("kata", 0);
        assert_eq!(&"kata"[s..e], "kata");
        let (s, e) = word_range_at("kata", 4);
        assert_eq!(&"kata"[s..e], "kata");
        let text = "satu\ndua";
        let (s, e) = word_range_at(text, 5);
        assert_eq!(&text[s..e], "dua");
    }

    #[test]
    fn batas_kata_angka_desimal() {
        let text = "harga 3.14 dan 1.2.3 serta 1.5e-3 selesai.";
        for (needle, expected) in [
            ("3", "3.14"),
            (".14", "3.14"),
            ("14", "3.14"),
            ("1.2.3", "1.2.3"),
            ("1.5e-3", "1.5e-3"),
            ("-3", "1.5e-3"),
        ] {
            let at = text.find(needle).unwrap();
            let (s, e) = word_range_clicked(text, at, at);
            assert_eq!(&text[s..e], expected, "klik {needle}");
        }
        // Titik akhir kalimat bukan bagian kata sebelumnya.
        let selesai = text.find("selesai").unwrap();
        let (s, e) = word_range_clicked(text, selesai + 2, selesai + 2);
        assert_eq!(&text[s..e], "selesai");
        let dot = text.rfind('.').unwrap();
        let (s, e) = word_range_clicked(text, dot, dot);
        assert_eq!(&text[s..e], ".");
    }

    #[test]
    fn batas_kata_emoji_zwj_dan_angka_titik_awal() {
        // Rangkaian emoji ZWJ dipilih utuh, tidak terbelah di ZWJ.
        let text = "a 👨\u{200d}👩\u{200d}👧 b";
        let at = text.find('👨').unwrap();
        let (s, e) = word_range_clicked(text, at, at);
        assert_eq!(&text[s..e], "👨\u{200d}👩\u{200d}👧");
        let (s, e) = word_range_at(text, e);
        assert_eq!(&text[s..e], "👨\u{200d}👩\u{200d}👧");
        // Pengubah warna kulit menempel pada emoji dasarnya.
        let text = "👍🏽 ok";
        let (s, e) = word_range_clicked(text, 0, 0);
        assert_eq!(&text[s..e], "👍🏽");
        // Titik awal angka desimal bagian tokennya.
        let text = "x = .5;";
        let dot = text.find('.').unwrap();
        let (s, e) = word_range_clicked(text, dot, dot);
        assert_eq!(&text[s..e], ".5");
    }

    #[test]
    fn batas_kata_tanda_baca_dan_spasi() {
        let text = "a+b -> c::d();  e";
        // Tanda baca yang diklik yang dipilih, bukan kata tetangga.
        let plus = text.find('+').unwrap();
        let (s, e) = word_range_clicked(text, plus, plus);
        assert_eq!(&text[s..e], "+");
        // Rangkaian tanda baca sejenis utuh.
        let arrow = text.find("->").unwrap();
        let (s, e) = word_range_clicked(text, arrow, arrow);
        assert_eq!(&text[s..e], "->");
        let colon = text.find("::").unwrap();
        let (s, e) = word_range_clicked(text, colon + 1, colon + 1);
        assert_eq!(&text[s..e], "::");
        // Bracket satu karakter, tidak ikut memilih tetangganya.
        let paren = text.find('(').unwrap();
        let (s, e) = word_range_clicked(text, paren, paren);
        assert_eq!(&text[s..e], "(");
        let semi = text.find(';').unwrap();
        let (s, e) = word_range_clicked(text, semi, semi);
        assert_eq!(&text[s..e], ";");
        // Spasi memilih rangkaian spasi itu saja secara konsisten.
        let spaces = text.find("  ").unwrap();
        let (s, e) = word_range_clicked(text, spaces, spaces);
        assert_eq!(&text[s..e], "  ");
        // Kutip kosong dipilih berpasangan.
        let text = "let s = \"\";";
        let quote = text.find("\"\"").unwrap();
        let (s, e) = word_range_clicked(text, quote, quote);
        assert_eq!(&text[s..e], "\"\"");
    }

    #[test]
    fn hitungan_klik_ganda_triple_dan_tunggal_lagi() {
        use std::time::Duration;
        let t0 = Instant::now();
        let point = Point::new(100.0, 50.0);
        assert_eq!(next_click_count(None, t0, point), 1);
        let last = Some((t0, point, 1));
        assert_eq!(
            next_click_count(last, t0 + Duration::from_millis(200), point),
            2
        );
        let last = Some((t0, point, 2));
        assert_eq!(
            next_click_count(last, t0 + Duration::from_millis(200), point),
            3
        );
        // Klik keempat mulai lagi dari kursor biasa.
        let last = Some((t0, point, 3));
        assert_eq!(
            next_click_count(last, t0 + Duration::from_millis(200), point),
            1
        );
        // Sesudah jeda atau berpindah tempat: klik tunggal.
        let last = Some((t0, point, 2));
        assert_eq!(
            next_click_count(last, t0 + Duration::from_millis(500), point),
            1
        );
        assert_eq!(
            next_click_count(
                last,
                t0 + Duration::from_millis(100),
                Point::new(200.0, 50.0)
            ),
            1
        );
    }

    #[test]
    fn seleksi_klik_ganda_bisa_disalin_dan_diganti_ketik() {
        let mut state = EditorState::with_text("halo dunia sawit", Language::PlainText);
        let text = state.text();
        let at = text.find("dunia").unwrap() + 2;
        let (start, end) = word_range_clicked(&text, at, at);
        state.set_selection(Selection::new(start, end));
        // Inilah teks yang disalin Ctrl+C untuk seleksi tak kosong.
        assert_eq!(state.selected_text(), "dunia");
        // Mengetik mengganti kata terseleksi utuh.
        state.apply(Action::InsertChar('x'));
        assert_eq!(state.text(), "halo x sawit");
    }

    #[test]
    fn klik_triple_memilih_baris_utuh() {
        let state = EditorState::with_text("satu\ndua tiga\nempat", Language::PlainText);
        let editor = CodeEditor::new(&state);
        let doc = editor.document(None);
        let offset = doc.text.find("tiga").unwrap();
        let (start, end) = line_selection_bounds(&doc, offset);
        assert_eq!(&doc.text[start..end], "dua tiga\n");
    }

    #[test]
    fn klik_ganda_pada_teks_panjang_tergulir() {
        // 5000 baris tergulir ke baris 4000: klik ganda pada kata
        // di baris layar kelima memilih kata di baris 4005.
        let text: String = (0..5000).map(|i| format!("baris{i} kata{i}\n")).collect();
        let state = EditorState::with_text(&text, Language::PlainText);
        let editor = CodeEditor::new(&state).scroll_line(4000);
        let internal = Internal::default();
        let doc = editor.document(None);
        let bounds = Rectangle::new(Point::ORIGIN, Size::new(520.0, 600.0));
        let metrics = editor.metrics();
        // "baris4005 kata4005": kata mulai kolom 10.
        let point = Point::new(
            metrics.text_x + 10.5 * metrics.char_width,
            metrics.pad_top + 5.0 * metrics.line_height + metrics.line_height / 2.0,
        );
        let glyph = editor.glyph_offset_at(&doc, &internal, bounds, point);
        let (start, end) = word_range_clicked(&doc.text, glyph, glyph);
        assert_eq!(&doc.text[start..end], "kata4005");
    }

    #[test]
    fn klik_ganda_dengan_soft_wrap() {
        // Kata di tengah satu baris sangat panjang yang terputus
        // soft-wrap: pemetaan glyph mengikuti baris visual yang
        // digambar, kata utuh terpilih.
        let text = format!("{} kata {} kata2", "x".repeat(300), "y".repeat(300));
        let state = EditorState::with_text(&text, Language::PlainText);
        let map = VisualLineMap::build(&text, Some(50), |_| false);
        let kata = text.find("kata").unwrap();
        let (row, column) = map.display_position(&text, kata).unwrap();
        assert!(row > 0, "kata harus di baris lanjutan, baris {row}");
        let editor = CodeEditor::new(&state)
            .soft_wrap(SoftWrap::PreferredLineLength(50))
            .scroll_row(row);
        let internal = Internal::default();
        let doc = editor.document(None);
        let bounds = Rectangle::new(Point::ORIGIN, Size::new(520.0, 600.0));
        let metrics = editor.metrics();
        let point = Point::new(
            metrics.text_x + (column as f32 + 0.5) * metrics.char_width,
            metrics.pad_top + metrics.line_height / 2.0,
        );
        let glyph = editor.glyph_offset_at(&doc, &internal, bounds, point);
        let (start, end) = word_range_clicked(&doc.text, glyph, glyph);
        assert_eq!(&doc.text[start..end], "kata");
    }

    /// Menekan satu tombol lewat `handle_key` sungguhan dan
    /// mengumpulkan event yang diterbitkan widget.
    fn tekan(
        editor: &CodeEditor<'_>,
        internal: &mut Internal,
        key: Key,
        modifiers: IcedModifiers,
        text: Option<&str>,
    ) -> Vec<CodeEditorEvent> {
        let bounds = Rectangle::new(Point::ORIGIN, Size::new(520.0, 600.0));
        let mut messages = Vec::new();
        let mut shell = Shell::new(&mut messages);
        let mut clipboard = clipboard::Null;
        editor.handle_key(
            internal,
            bounds,
            &key,
            &key,
            key::Physical::Unidentified(key::NativeCode::Unidentified),
            modifiers,
            text,
            &mut clipboard,
            &mut shell,
        );
        messages
    }

    fn popup_signature_terbuka() -> SignatureHelpPopup {
        let mut popup = SignatureHelpPopup::new();
        popup.show(
            crate::LspSignatureHelp {
                signatures: vec![crate::LspSignatureInformation {
                    label: "fn tanam(jumlah: u32)".to_owned(),
                    documentation: None,
                    parameters: Vec::new(),
                    active_parameter: None,
                }],
                active_signature: None,
                active_parameter: None,
            },
            0,
            0,
        );
        popup
    }

    #[test]
    fn keymap_tidak_mematahkan_popup_lsp_dan_chord() {
        let state = EditorState::with_text("tanam(75);", Language::PlainText);
        let popup = popup_signature_terbuka();
        let mut menu = CodeActionMenu::new();
        menu.open_with(
            vec![crate::LspCodeAction {
                title: "Perbaiki".to_owned(),
                ..crate::LspCodeAction::default()
            }],
            0,
            0,
        );
        let editor = CodeEditor::new(&state)
            .signature_help(&popup)
            .code_action_menu(&menu);
        let mut internal = Internal::default();
        let plain = IcedModifiers::empty();
        let ctrl = IcedModifiers::CTRL;

        // Menu code action terbuka: panah/Enter/Escape milik menu,
        // bukan ikatan keymap (MoveDown/Insert/RemoveSecondary).
        assert_eq!(
            tekan(
                &editor,
                &mut internal,
                Key::Named(key::Named::ArrowDown),
                plain,
                None
            ),
            vec![CodeEditorEvent::CodeActionKey(CompletionKey::Next)]
        );
        assert_eq!(
            tekan(
                &editor,
                &mut internal,
                Key::Named(key::Named::Enter),
                plain,
                None
            ),
            vec![CodeEditorEvent::CodeActionKey(CompletionKey::Accept)]
        );

        // Backspace bukan tombol navigasi menu: jatuh ke keymap,
        // dan karena popup signature tampil, retrigger menyusul
        // sesudah action hapusnya.
        assert_eq!(
            tekan(
                &editor,
                &mut internal,
                Key::Named(key::Named::Backspace),
                plain,
                None
            ),
            vec![
                CodeEditorEvent::Action(Action::DeleteBackward),
                CodeEditorEvent::SignatureHelpRetrigger,
            ]
        );

        // Escape menutup signature (menu di sini masih terbuka di
        // model tes, jadi Escape pertama milik menu; tanpa menu
        // ia menutup signature tanpa melepas fokus).
        let editor_tanpa_menu = CodeEditor::new(&state).signature_help(&popup);
        assert_eq!(
            tekan(
                &editor_tanpa_menu,
                &mut internal,
                Key::Named(key::Named::Escape),
                plain,
                None
            ),
            vec![CodeEditorEvent::SignatureHelpDismissed]
        );

        // Mengetik pemicu menerbitkan sisipan lalu permintaan
        // signature; Ctrl+. membuka menu code action; chord
        // Ctrl+K Ctrl+0 tetap melipat semua.
        assert_eq!(
            tekan(
                &editor_tanpa_menu,
                &mut internal,
                Key::Character("(".into()),
                IcedModifiers::SHIFT,
                Some("(")
            ),
            vec![
                CodeEditorEvent::Action(Action::InsertChar('(')),
                CodeEditorEvent::SignatureHelpRequested { trigger: '(' },
            ]
        );
        assert_eq!(
            tekan(
                &editor_tanpa_menu,
                &mut internal,
                Key::Character(".".into()),
                ctrl,
                None
            ),
            vec![CodeEditorEvent::CodeActionRequested]
        );
        assert!(tekan(
            &editor_tanpa_menu,
            &mut internal,
            Key::Character("k".into()),
            ctrl,
            None
        )
        .is_empty());
        assert_eq!(
            tekan(
                &editor_tanpa_menu,
                &mut internal,
                Key::Character("0".into()),
                ctrl,
                None
            ),
            vec![CodeEditorEvent::Action(Action::FoldAll)]
        );

        // PageDown satu halaman viewport: kapasitas 600px pada
        // font bawaan dikurangi satu baris tumpang tindih, bukan
        // angka tetap 12 lama.
        let page = tekan(
            &editor_tanpa_menu,
            &mut internal,
            Key::Named(key::Named::PageDown),
            plain,
            None,
        );
        let capacity = editor_tanpa_menu.metrics().full_rows_for_height(600.0);
        assert_eq!(
            page,
            vec![CodeEditorEvent::Action(Action::MovePageDown {
                extend: false,
                rows: page_rows(capacity),
            })]
        );
        assert!(capacity > 13, "kapasitas viewport {capacity}");
    }

    #[test]
    fn klik_ganda_dengan_inlay_hint() {
        // "let jumlah = tanam(75);": hint tipe ": u32" (5 sel)
        // sesudah "jumlah", hint parameter "nilai: " (7 sel)
        // sebelum "75". Kolom tampilan: hint tipe 10..15, "(" di
        // 23, hint parameter 24..31, "75" di 31..33.
        let text = "let jumlah = tanam(75);";
        let state = EditorState::with_text(text, Language::PlainText);
        let jumlah = text.find("jumlah").unwrap();
        let angka = text.find("75").unwrap();
        let hints = vec![
            EditorInlayHint::new(jumlah + "jumlah".len(), ": u32"),
            EditorInlayHint::new(angka, "nilai: "),
        ];
        let editor = CodeEditor::new(&state).inlay_hints(&hints);
        let internal = Internal::default();
        let doc = editor.document(None);
        let bounds = Rectangle::new(Point::ORIGIN, Size::new(520.0, 600.0));
        let metrics = editor.metrics();
        let point_at = |column: f32| {
            Point::new(
                metrics.text_x + column * metrics.char_width,
                metrics.pad_top + metrics.line_height / 2.0,
            )
        };

        // Klik ganda di atas hint tipe memilih identifier yang
        // dianotasinya, bukan spasi sesudahnya.
        let hint_offset = editor
            .inlay_hint_offset_at(&doc, &internal, bounds, point_at(12.5))
            .expect("klik di hint tipe");
        let (start, end) = word_range_at(&doc.text, hint_offset);
        assert_eq!(&doc.text[start..end], "jumlah");

        // Klik ganda di atas hint parameter memilih argumennya.
        let hint_offset = editor
            .inlay_hint_offset_at(&doc, &internal, bounds, point_at(27.5))
            .expect("klik di hint parameter");
        let (start, end) = word_range_at(&doc.text, hint_offset);
        assert_eq!(&doc.text[start..end], "75");

        // Klik ganda pada glyph sesudah kedua hint tetap memetakan
        // ke byte buffer yang benar (tidak bergeser selebar hint).
        assert!(editor
            .inlay_hint_offset_at(&doc, &internal, bounds, point_at(32.5))
            .is_none());
        let glyph = editor.glyph_offset_at(&doc, &internal, bounds, point_at(32.5));
        let (start, end) = word_range_clicked(&doc.text, glyph, glyph);
        assert_eq!(&doc.text[start..end], "75");
        let glyph = editor.glyph_offset_at(&doc, &internal, bounds, point_at(5.5));
        let (start, end) = word_range_clicked(&doc.text, glyph, glyph);
        assert_eq!(&doc.text[start..end], "jumlah");
    }

    #[test]
    fn pelacak_mengikuti_kursor_yang_terdorong_reflow_hint() {
        // Kursor tidak berpindah, tetapi baris visualnya terdorong
        // keluar viewport (inlay hint datang / wrap berubah):
        // tampilan mengikuti. Tanpa reflow, roda menjauhi kursor
        // tetap tidak dibatalkan.
        let mut tracker = ScrollTracker::default();
        tracker.sync_host((None, 0));
        tracker.reveal_cursor(100, Some(10), 20, 0, 500);
        assert_eq!(tracker.effective_start(0, 500), 0);
        tracker.set_override(200, (None, 200));
        tracker.sync_host((None, 200));
        tracker.reveal_cursor(100, Some(10), 20, 200, 500);
        assert_eq!(tracker.effective_start(200, 500), 200);
        // Reflow: kursor yang sama kini di baris visual 260.
        tracker.reveal_cursor(100, Some(260), 20, 200, 560);
        let start = tracker.effective_start(200, 560);
        assert!(start <= 260 && 260 < start + 20, "start {start}");
    }

    struct MockClipboard {
        read: Option<String>,
        written: Vec<String>,
    }

    impl MockClipboard {
        fn new(read: Option<&str>) -> Self {
            Self {
                read: read.map(str::to_owned),
                written: Vec::new(),
            }
        }
    }

    impl Clipboard for MockClipboard {
        fn read(&self, _kind: clipboard::Kind) -> Option<String> {
            self.read.clone()
        }

        fn write(&mut self, _kind: clipboard::Kind, contents: String) {
            self.written.push(contents);
        }
    }

    #[test]
    fn multi_cursor_cut_copies_all_selections() {
        let mut state = EditorState::with_text("satu dua\ntiga empat", Language::PlainText);
        state.set_selections(vec![Selection::new(0, 4), Selection::new(14, 19)]);
        let editor = CodeEditor::new(&state);
        let internal = Internal::default();
        let mut clipboard = MockClipboard::new(None);
        let mut messages = Vec::new();
        let mut shell = Shell::new(&mut messages);
        editor.copy_editor(&internal, true, &mut clipboard, &mut shell);
        assert_eq!(clipboard.written, vec!["satu\nempat"]);
        assert_eq!(
            messages,
            vec![CodeEditorEvent::Action(Action::DeleteBackward)]
        );

        // Multi-kursor kosong: salin semua baris unik terurut sebelum DeleteLine.
        state.set_selections(vec![Selection::cursor(15), Selection::cursor(2)]);
        let editor = CodeEditor::new(&state);
        let mut clipboard = MockClipboard::new(None);
        let mut messages = Vec::new();
        let mut shell = Shell::new(&mut messages);
        editor.copy_editor(&internal, true, &mut clipboard, &mut shell);
        assert_eq!(clipboard.written, vec!["satu dua\ntiga empat\n"]);
        assert_eq!(messages, vec![CodeEditorEvent::Action(Action::DeleteLine)]);
    }

    #[test]
    fn ctrl_shift_cxv_tidak_tertangkap_sebagai_copy_cut_paste() {
        let mut state = EditorState::with_text("halo dunia", Language::PlainText);
        state.set_selection(Selection::new(0, 4));
        let editor = CodeEditor::new(&state);
        let mut internal = Internal::default();
        let bounds = Rectangle::new(Point::ORIGIN, Size::new(520.0, 600.0));
        let ctrl_shift = IcedModifiers::CTRL | IcedModifiers::SHIFT;

        for ch in ["c", "x", "v"] {
            let mut clipboard = MockClipboard::new(Some("tempel"));
            let mut messages = Vec::new();
            let mut shell = Shell::new(&mut messages);
            editor.handle_key(
                &mut internal,
                bounds,
                &Key::Character(ch.into()),
                &Key::Character(ch.into()),
                key::Physical::Unidentified(key::NativeCode::Unidentified),
                ctrl_shift,
                None,
                &mut clipboard,
                &mut shell,
            );
            assert!(
                clipboard.written.is_empty(),
                "Ctrl+Shift+{ch} tidak boleh menulis clipboard"
            );
            assert!(
                messages.is_empty(),
                "Ctrl+Shift+{ch} tidak boleh memicu copy/cut/paste biasa: {messages:?}"
            );
        }

        // Ctrl+V normal tetap menormalisasi \r\n dan \r serta memicu
        // retrigger saat popup signature sedang terbuka.
        let popup = popup_signature_terbuka();
        let editor_sig = CodeEditor::new(&state).signature_help(&popup);
        let mut clipboard = MockClipboard::new(Some("a\r\nb\rc"));
        let mut messages = Vec::new();
        let mut shell = Shell::new(&mut messages);
        editor_sig.handle_key(
            &mut internal,
            bounds,
            &Key::Character("v".into()),
            &Key::Character("v".into()),
            key::Physical::Unidentified(key::NativeCode::Unidentified),
            IcedModifiers::CTRL,
            None,
            &mut clipboard,
            &mut shell,
        );
        assert_eq!(
            messages,
            vec![
                CodeEditorEvent::Action(Action::Insert("a\nb\nc".to_owned())),
                CodeEditorEvent::SignatureHelpRetrigger,
            ]
        );
    }

    #[test]
    fn normalisasi_cr_dan_seleksi_baris_crlf() {
        assert_eq!(normalize_line_endings("a\r\nb\rc\nd"), "a\nb\nc\nd");
        let state = EditorState::with_text("satu\r\ndua\r\ntiga", Language::PlainText);
        let editor = CodeEditor::new(&state);
        let doc = editor.document(None);
        let offset = doc.text.find("dua").unwrap();
        let (start, end) = line_selection_bounds(&doc, offset);
        assert_eq!(&doc.text[start..end], "dua\r\n");
    }

    #[test]
    fn inlay_hint_boundary_eksklusif() {
        let line = "let x = 1;";
        let hints = vec![EditorInlayHint::new(5, ": i32")];
        let line_hints = hints_on_line(&hints, &(0..line.len()), line);
        // Start inklusif di offset hint jatuh sesudah hint (5 + 5 = 10),
        // tetapi end eksklusif tepat di offset hint berhenti di 5
        // sehingga highlight [4, 5) tidak menutupi chip ": i32".
        assert_eq!(visual_column_with_hints(line, 4, 0, &line_hints), 4);
        assert_eq!(visual_column_with_hints_before(line, 5, 0, &line_hints), 5);
        assert_eq!(visual_column_with_hints(line, 5, 0, &line_hints), 10);
    }

    #[test]
    fn expand_tabs_mengikuti_tab_stop_dinamis() {
        assert_eq!(expand_tabs("a\tb", 0, 4), ("a   b".to_owned(), 5));
        assert_eq!(expand_tabs("ab\tc", 0, 4), ("ab  c".to_owned(), 5));
        assert_eq!(expand_tabs("\tb", 0, 2), ("  b".to_owned(), 3));
        assert_eq!(expand_tabs("a\tb", 0, 2), ("a b".to_owned(), 3));
        assert_eq!(expand_tabs("x\ty", 1, 4), ("x  y".to_owned(), 5));
    }

    #[test]
    fn gutter_width_dinamis_untuk_lima_digit() {
        let density = crate::Density::DEFAULT;
        assert_eq!(gutter_width_for_lines(10, density), 66.0);
        assert_eq!(gutter_width_for_lines(9_999, density), 66.0);
        assert!(gutter_width_for_lines(10_000, density) > 66.0);
        assert!(gutter_width_for_lines(100_000, density) > gutter_width_for_lines(10_000, density));
    }

    #[test]
    fn cache_valid_melalui_versi_buffer() {
        let mut state = EditorState::with_text("abc", Language::PlainText);
        let editor = CodeEditor::new(&state);
        let cache = editor.build_cache();
        assert!(editor.cache_valid(&cache));
        assert!(cache.minimap.is_none());

        // Ganti karakter dengan panjang & jumlah baris sama:
        // versi buffer bertambah sehingga cache langsung tidak valid.
        state.set_selection(Selection::new(0, 1));
        state.apply(Action::InsertChar('z'));
        assert_eq!(state.buffer().len_bytes(), 3);
        let editor_after = CodeEditor::new(&state);
        assert!(!editor_after.cache_valid(&cache));
    }

    #[test]
    fn popup_signature_dan_code_action_tidak_bertumpuk() {
        let bounds = Rectangle::new(Point::ORIGIN, Size::new(400.0, 300.0));
        let sig = Some(Rectangle::new(
            Point::new(80.0, 40.0),
            Size::new(200.0, 40.0),
        ));
        let menu = Some(Rectangle::new(
            Point::new(80.0, 40.0),
            Size::new(200.0, 80.0),
        ));
        let (resolved_sig, resolved_menu) = resolve_popup_rects(sig, menu, bounds, 2.0);
        let a = resolved_sig.unwrap();
        let b = resolved_menu.unwrap();
        assert!(!rects_intersect(a, b), "popup bertumpuk: {a:?} vs {b:?}");
    }
}
