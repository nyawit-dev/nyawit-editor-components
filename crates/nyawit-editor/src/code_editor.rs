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
//! baris terlipat, chip pesan diagnostik di ujung baris, smart-home,
//! Tab/Shift+Tab indent-outdent, Ctrl+Shift+D duplikat baris,
//! Ctrl+Shift+K hapus baris, salin/potong baris penuh saat selection
//! kosong, klik ganda pilih kata, klik tiga kali pilih baris, drag
//! per karakter/kata/baris, dan roda mouse 3 baris per takik.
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
//! Yang tidak bisa sama persis dengan panel lama, karena widget ini
//! hanya area kode (bukan panel showcase utuh): bilah tab, toolbar,
//! bilah cari/ganti, popup penyelesaian, dan bilah status adalah
//! tanggung jawab aplikasi; Ctrl+S/Ctrl+F/Ctrl+H/Ctrl+Space dan
//! Ctrl+=/Ctrl+- diteruskan tanpa ditangkap supaya aplikasi yang
//! menanganinya. Minimap tersedia lewat
//! [`CodeEditor::show_minimap`] (bawaan mati). Kursor digambar
//! sebagai overlay, bukan menyisip di aliran teks seperti GPUI lama
//! (teks sesudah kursor tidak bergeser 2px), dan tidak berkedip,
//! sama seperti lama. Font kode memakai `Font::MONOSPACE` bawaan
//! iced (font bernama JetBrains Mono/Inter tidak terdaftar di semua
//! mesin sehingga fallback proporsional membuat teks renggang);
//! lebar karakter tetap `0.6 * font_size`, bukan shaping per glyph, jadi
//! karakter lebar ganda dihitung 2 sel dan emoji/karakter gabungan
//! bisa meleset satu sel. Keadaan terlipat dilacak internal dari
//! klik penanda lipatan karena [`EditorState::fold_state`] hanya
//! bisa diakses dengan `&mut`; melipat lewat jalur lain (menu,
//! `Action::FoldAll` dari aplikasi) tidak terlihat widget sampai
//! ada akses baca `&self` untuk keadaan lipatan.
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
use std::collections::BTreeSet;
use std::ops::Range;
use std::sync::Arc;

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
use iced::font::{Style as FontStyle, Weight};
use iced::keyboard::{key, Event as KeyboardEvent, Key, Modifiers as IcedModifiers};
use iced::time::Instant;
use iced::{
    alignment, Border, Color as IcedColor, Element, Event, Font, Length, Pixels, Point, Rectangle,
    Size,
};

use crate::wrap::{char_cells, is_zero_width, visual_column, VisualLineMap};
use crate::{
    compute_fold_ranges, sticky_headers, sticky_scopes, Action, BracketPair, Color,
    DiagnosticSeverity, EditorState, FoldRange, HighlightSpan, KeyCode, KeyEvent, Keymap,
    LanguageRegistry, MinimapTexture, Modifiers, Selection, SoftWrap, StickyScope, Theme,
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

/// Widget editor kode iced native di atas satu [`EditorState`].
///
/// Dibangun per frame seperti widget iced lain:
/// `CodeEditor::new(&state).scroll_line(scroll).height(Length::Fill)`,
/// lalu `.view()` atau langsung `.into()` menjadi [`Element`].
pub struct CodeEditor<'a> {
    state: &'a EditorState,
    keymap: Keymap,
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
}

impl<'a> CodeEditor<'a> {
    /// Membuat editor untuk `state` dengan keymap bawaan, font 13px
    /// (sama seperti panel lama), lebar dan tinggi `Length::Fill`.
    pub fn new(state: &'a EditorState) -> Self {
        Self {
            state,
            keymap: Keymap::default_keymap(),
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
        }
    }

    /// Memakai keymap khusus menggantikan keymap bawaan.
    pub fn with_keymap(mut self, keymap: Keymap) -> Self {
        self.keymap = keymap;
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

    /// Ukuran font kode; dijepit ke 11..=18 seperti zoom panel lama.
    pub fn font_size(mut self, font_size: f32) -> Self {
        self.font_size = if font_size.is_finite() {
            font_size.clamp(11.0, 18.0)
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

    /// Jumlah baris yang muat pada tinggi dan ukuran font tertentu,
    /// untuk [`ensure_visible_scroll`] di sisi aplikasi.
    pub fn visible_rows(height: f32, font_size: f32) -> usize {
        let font_size = if font_size.is_finite() {
            font_size.clamp(11.0, 18.0)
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

    /// Mengubah widget menjadi [`Element`] iced.
    pub fn view(self) -> Element<'a, CodeEditorEvent> {
        Element::new(self)
    }

    fn metrics(&self) -> Metrics {
        let density = self.state.theme().density;
        let font_size = density.sp(self.font_size);
        let line_height = (font_size * 1.55).round();
        let gutter_width = density.dp(66.0);
        let digits = self.state.buffer().line_count().to_string().len().max(2) as f32;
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
        cache.language == self.state.language_id().as_str()
            && cache.theme == *self.state.theme()
            && Arc::ptr_eq(&cache.registry, self.state.registry())
            && cache.text.len() == self.state.buffer().len_bytes()
            && chunks_equal(&cache.text, self.state)
    }

    fn build_cache(&self) -> Cache {
        let text = self.state.text();
        let highlights = self
            .state
            .registry()
            .highlight(&text, self.state.language_id());
        let (pairs, tab_size) = match self.state.language_config() {
            Some(config) => (config.brackets.clone(), config.indent.size),
            None => (BracketPair::DEFAULTS.to_vec(), 4),
        };
        let folds = compute_fold_ranges(&text, &pairs, tab_size, &highlights);
        // Tekstur minimap dibangun bersama cache teks/highlight ini,
        // jadi ia hanya dibangun ulang saat versi buffer (isi teks)
        // atau bahasa berubah, bukan per frame.
        let theme = self.state.theme().clone();
        let registry = Arc::clone(self.state.registry());
        let minimap = MinimapTexture::build(
            &text,
            self.state.buffer().version(),
            &highlights,
            theme.foreground,
            |span| registry.resolve_color(span, &theme),
        );
        let mut line_starts = vec![0_usize];
        for (index, byte) in text.bytes().enumerate() {
            if byte == b'\n' {
                line_starts.push(index + 1);
            }
        }
        Cache {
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
                minimap: Cow::Borrowed(&cache.minimap),
            };
        }
        let built = self.build_cache();
        Document {
            text: Cow::Owned(built.text),
            highlights: Cow::Owned(built.highlights),
            folds: Cow::Owned(built.folds),
            line_starts: Cow::Owned(built.line_starts),
            minimap: Cow::Owned(built.minimap),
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
    } else if cursor_line >= scroll_line + visible_rows {
        cursor_line + 1 - visible_rows
    } else {
        scroll_line
    }
}

/// Pasangan [`ensure_visible_scroll`] untuk gulir per baris visual
/// ([`CodeEditor::scroll_row`]): menjaga baris visual kursor tetap
/// terlihat. Baris visual kursor didapat dari
/// [`VisualLineMap::row_for_offset`] pada
/// [`EditorState::visual_line_map`].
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
    /// luar `capacity_rows` baris penuh yang terlihat. Layout
    /// pertama hanya mencatat posisi, agar gulir awal pilihan
    /// aplikasi dihormati. Menggulir menjauhi kursor tidak
    /// dibatalkan: tanpa perpindahan kursor, fungsi ini diam.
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
        let viewport_shrank = self.last_capacity.is_some_and(|last| capacity_rows < last);
        self.last_cursor_head = Some(cursor_head);
        self.last_capacity = Some(capacity_rows);
        if !cursor_moved && !viewport_shrank {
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
    language: String,
    theme: Theme,
    registry: Arc<LanguageRegistry>,
    text: String,
    highlights: Vec<HighlightSpan>,
    folds: Vec<FoldRange>,
    line_starts: Vec<usize>,
    minimap: MinimapTexture,
}

struct Document<'a> {
    text: Cow<'a, str>,
    highlights: Cow<'a, [HighlightSpan]>,
    folds: Cow<'a, [FoldRange]>,
    line_starts: Cow<'a, [usize]>,
    minimap: Cow<'a, MinimapTexture>,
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
    scrollbar_dragging: bool,
    goal_column: Option<usize>,
    visual_cache: Option<VisualCache>,
    scroll: ScrollTracker,
}

/// Peta baris visual tersimpan beserta kunci keabsahannya: versi
/// buffer, panjang teks, kolom putus, dan himpunan lipatan.
struct VisualCache {
    version: u64,
    text_len: usize,
    wrap_column: Option<usize>,
    folded: BTreeSet<usize>,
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
            scrollbar_dragging: false,
            goal_column: None,
            visual_cache: None,
            scroll: ScrollTracker::default(),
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
        self.scrollbar_dragging = false;
    }
}

fn chunks_equal(cached: &str, state: &EditorState) -> bool {
    let mut rest = cached;
    for chunk in state.buffer().rope().chunks() {
        match rest.strip_prefix(chunk) {
            Some(next) => rest = next,
            None => return false,
        }
    }
    rest.is_empty()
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

/// Mengembangkan tab menjadi 4 spasi untuk digambar; mengembalikan
/// teks dan kolom visual akhir.
fn expand_tabs(text: &str, start_column: usize) -> (String, usize) {
    let mut expanded = String::with_capacity(text.len());
    let mut column = start_column;
    for ch in text.chars() {
        match ch {
            '\t' => {
                expanded.push_str("    ");
                column += 4;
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
    if is_word_char(ch) {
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
        if !is_digit(index) {
            index += 1;
            continue;
        }
        let token_start = index;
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
    let end = if range.end < doc.text.len() {
        (range.end + 1).min(doc.text.len())
    } else {
        range.end
    };
    (range.start, end)
}

/// Jumlah batang minimap yang digambar: maks 60, muat tinggi widget,
/// dan tidak melebihi jumlah baris dokumen.
fn minimap_capacity(total_lines: usize, height: f32, metrics: &Metrics) -> usize {
    let by_height = (((height - metrics.dp(6.0)) / metrics.dp(6.0)).floor() as usize).max(1);
    total_lines.min(60).min(by_height)
}

/// Baris tujuan klik/seret bilah gulir pada ordinat `y`, sebanding
/// dengan posisi thumb yang digambar.
fn scrollbar_target(bounds: Rectangle, total_lines: usize, y: f32) -> usize {
    if total_lines <= 1 || bounds.height <= 0.0 {
        return 0;
    }
    let fraction = ((y - bounds.y) / bounds.height).clamp(0.0, 1.0);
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

fn mono_font(bold: bool, italic: bool) -> Font {
    Font {
        weight: if bold { Weight::Bold } else { Weight::Normal },
        style: if italic {
            FontStyle::Italic
        } else {
            FontStyle::Normal
        },
        ..Font::MONOSPACE
    }
}

fn ui_font() -> Font {
    Font::DEFAULT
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

    fn build_visual_map(
        &self,
        doc: &Document<'_>,
        folded: &BTreeSet<usize>,
        width: f32,
        metrics: &Metrics,
    ) -> VisualLineMap {
        VisualLineMap::build(&doc.text, self.wrap_column(width, metrics), |line| {
            is_hidden_line(doc, folded, line)
        })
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
            {
                return Cow::Borrowed(&cache.map);
            }
        }
        Cow::Owned(self.build_visual_map(doc, &internal.folded, bounds.width, metrics))
    }

    fn refresh_visual_cache(&self, internal: &mut Internal, width: f32, metrics: &Metrics) {
        let doc = self.document(internal.cache.as_ref());
        let wrap_column = self.wrap_column(width, metrics);
        let valid = internal.visual_cache.as_ref().is_some_and(|cache| {
            cache.version == self.state.buffer().version()
                && cache.text_len == doc.text.len()
                && cache.wrap_column == wrap_column
                && cache.folded == internal.folded
        });
        if !valid {
            let map = self.build_visual_map(&doc, &internal.folded, width, metrics);
            internal.visual_cache = Some(VisualCache {
                version: self.state.buffer().version(),
                text_len: doc.text.len(),
                wrap_column,
                folded: internal.folded.clone(),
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
        let scopes = sticky_scopes(&doc.text, &doc.folds);
        sticky_headers(&scopes, first_line, self.sticky_max_headers)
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
            self.refresh_visual_cache(internal, max.width, &metrics);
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
                let cursor = self.state.selection().head;
                let line = doc.line_of(cursor.min(doc.text.len()));
                // Geser mendatar tidak boleh melewati ujung baris
                // terpanjang yang terlihat (layar kosong tanpa jalan
                // pulang selain Shift+roda balik).
                let max_column = rows
                    .iter()
                    .filter_map(|row| map.row(*row))
                    .map(|visual| visual.end_column)
                    .max()
                    .unwrap_or(0);
                let cursor_column = rows
                    .iter()
                    .any(|row| {
                        map.row(*row)
                            .is_some_and(|visual| visual.buffer_line == line)
                    })
                    .then(|| {
                        let range = doc.line_range(line);
                        visual_column(doc.line_text(line), cursor.min(range.end) - range.start)
                    });
                drop(map);
                drop(doc);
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

                let range_rect = |renderer: &mut iced::Renderer,
                                  start: usize,
                                  end: usize,
                                  color: IcedColor,
                                  extend_eol: bool| {
                    let start_column = visual.display_column(line_text, range.start, start);
                    let mut end_column = visual.display_column(line_text, range.start, end);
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

                for found in find_matches {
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

                let diagnostic: Option<(DiagnosticSeverity, &str)> = match self.diagnostics {
                    Some(list) => list
                        .iter()
                        .find(|diag| diag.line == line)
                        .map(|diag| (diag.severity, diag.message.as_str())),
                    None => self
                        .state
                        .diagnostics()
                        .iter()
                        .find(|diag| diag.range.start.line as usize == line)
                        .map(|diag| (diag.severity, diag.message.as_str())),
                };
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
                    if let Some((severity, _)) = diagnostic {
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
                        ui_font(),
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
                            ui_font(),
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
                for window in points.windows(2) {
                    let (start, end) = (window[0], window[1]);
                    if start >= end {
                        continue;
                    }
                    let segment = &doc.text[start..end];
                    let (expanded, next_column) = expand_tabs(segment, column);
                    let span = line_spans
                        .iter()
                        .find(|span| span.range.start <= start && start < span.range.end);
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
                        draw_text(
                            renderer,
                            expanded,
                            Point::new(x, y + metrics.line_height / 2.0),
                            width.max(metrics.char_width),
                            metrics.font_size,
                            metrics.line_height,
                            mono_font(bold, italic),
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
                        ui_font(),
                        iced_color(theme.syntax.comment),
                        text::Alignment::Center,
                        text_clip,
                    );
                    chip_x += chip_width;
                }
                if let Some((severity, diag_message)) = diagnostic
                    .filter(|_| is_last_row && chip_x >= text_clip.x && chip_x < code_right)
                {
                    let message = truncate_chars(diag_message, 28);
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
                        ui_font(),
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
                                mono_font(false, false),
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
                    ui_font(),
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
                    mono_font(false, false),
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
                // diskalakan ke seluruh dokumen dalam maks 60 baris
                // minimap. Baris minimap yang mewakili banyak baris
                // dokumen menggambar contoh baris-barisnya bertumpuk
                // (paling banyak 8 per baris minimap).
                let capacity = minimap_capacity(total_lines, bounds.height, &metrics).max(1);
                let first_visible_line = map
                    .row(self.start_row(&map, internal))
                    .map_or(0, |row| row.buffer_line);
                let last_visible_line = rows
                    .last()
                    .and_then(|row| map.row(*row))
                    .map_or(first_visible_line, |row| row.buffer_line);
                let texture = &doc.minimap;
                let inner_width = (metrics.minimap_width - metrics.dp(12.0)).max(1.0);
                let scale = inner_width / texture.max_column().max(40) as f32;
                let mut drawn_segments = 0_usize;
                for row in 0..capacity {
                    let line_start = row * total_lines / capacity;
                    let line_end = ((row + 1) * total_lines / capacity)
                        .max(line_start + 1)
                        .min(total_lines.max(1));
                    let bar_y = bounds.y + metrics.dp(6.0) + row as f32 * metrics.dp(6.0);
                    if bar_y > bounds.y + bounds.height {
                        break;
                    }
                    if line_start <= last_visible_line && first_visible_line < line_end {
                        fill_rect(
                            renderer,
                            Rectangle::new(
                                Point::new(minimap_x + 1.0, bar_y - metrics.dp(1.5)),
                                Size::new(metrics.minimap_width - 1.0, metrics.dp(6.0)),
                            ),
                            with_alpha(iced_color(theme.accent), 0.10),
                        );
                    }
                    let represented = line_end.saturating_sub(line_start).max(1);
                    let stride = represented.div_ceil(8).max(1);
                    let mut line = line_start;
                    while line < line_end && drawn_segments < 6000 {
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
                        line += stride;
                    }
                }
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
                internal.dragging = None;
                internal.scrollbar_dragging = false;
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
                let rel_x = point.x - bounds.x;
                if metrics.minimap_width > 0.0 && rel_x >= bounds.width - metrics.minimap_width {
                    internal.focused = true;
                    let doc = self.document(internal.cache.as_ref());
                    let total = doc.line_count();
                    let capacity = minimap_capacity(total, bounds.height, &metrics).max(1);
                    let row = (((point.y - bounds.y - metrics.dp(6.0)) / metrics.dp(6.0))
                        .floor()
                        .max(0.0) as usize)
                        .min(capacity - 1);
                    // Balikkan skala gambar minimap ke baris dokumen;
                    // klik di bawah batang terakhir tidak melompat
                    // melewati akhir dokumen.
                    let index = row * total / capacity;
                    let target = index.saturating_sub(5).min(total.saturating_sub(1));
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
                    // Klik/seret bilah gulir melompat sebanding posisi
                    // klik, bukan tombol mati.
                    internal.focused = true;
                    internal.scrollbar_dragging = true;
                    let doc = self.document(internal.cache.as_ref());
                    let map = self.visual_map(&doc, internal, bounds, &metrics);
                    // Satuan bilah gulir adalah baris visual,
                    // sama seperti thumb yang digambar: seret ke
                    // dasar mencapai baris visual terakhir juga
                    // saat satu baris buffer terputus soft-wrap.
                    let target_row = scrollbar_target(bounds, map.row_count(), point.y);
                    let plan = self.scroll_publish_plan(&map, target_row);
                    drop(map);
                    drop(doc);
                    apply_scroll_plan(internal, target_row, plan, shell);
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
                            internal.goal_column = None;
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
                let word_bounds = word_range_clicked(&doc.text, glyph_offset, offset);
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
                    shell.publish(CodeEditorEvent::Action(Action::ToggleFold { line }));
                    shell.capture_event();
                    shell.request_redraw();
                    return;
                }
                internal.focused = true;
                internal.goal_column = None;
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
                        if internal.modifiers.shift() && !self.wrap_enabled() {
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
                let was_scrollbar = std::mem::take(&mut internal.scrollbar_dragging);
                if was_dragging || was_scrollbar {
                    shell.capture_event();
                }
            }
            Event::Mouse(mouse::Event::CursorMoved { position }) => {
                if internal.scrollbar_dragging {
                    let metrics = self.metrics();
                    let doc = self.document(internal.cache.as_ref());
                    let map = self.visual_map(&doc, internal, bounds, &metrics);
                    let target_row = scrollbar_target(bounds, map.row_count(), position.y);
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
                    let max_column = rows
                        .iter()
                        .filter_map(|row| map.row(*row))
                        .map(|visual| visual.end_column)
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
                shell.publish(CodeEditorEvent::Action(Action::Insert(
                    content.replace("\r\n", "\n"),
                )));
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
        let rel_x = point.x - bounds.x;
        if rel_x >= bounds.width - metrics.minimap_width - metrics.scrollbar_width
            && (metrics.minimap_width > 0.0 || metrics.scrollbar_width > 0.0)
        {
            return mouse::Interaction::Pointer;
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
        Key::Character(text) => {
            // Pintasan perintah memakai huruf Latin tombol fisik agar
            // Ctrl+Z/Y/A tetap bekerja pada tata letak non-Latin.
            if command {
                if let Some(ch) = latin {
                    return Some(KeyEvent::new(
                        KeyCode::Char(ch),
                        Modifiers {
                            ctrl: true,
                            shift: modifiers.shift(),
                            alt: modifiers.alt(),
                            meta: false,
                        },
                    ));
                }
            }
            let mut chars = text.chars();
            let ch = chars.next()?;
            if chars.next().is_some() {
                return None;
            }
            KeyCode::Char(if command { ch.to_ascii_lowercase() } else { ch })
        }
        _ => return None,
    };
    Some(KeyEvent::new(
        code,
        Modifiers {
            ctrl: command,
            shift: modifiers.shift(),
            alt: modifiers.alt(),
            meta: false,
        },
    ))
}

impl CodeEditor<'_> {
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
        let shift = modifiers.shift();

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
                shell.publish(CodeEditorEvent::CompletionKey(completion_key));
                shell.capture_event();
                shell.request_redraw();
                return;
            }
        }

        // Dengan soft-wrap, navigasi vertikal mengikuti baris
        // visual selebar widget ini (termasuk EditorWidth, yang
        // lebarnya hanya widget yang tahu). Satu kursor digerakkan
        // langsung; multi-kursor diteruskan sebagai Action agar
        // EditorState menggerakkan semuanya sekaligus menurut
        // konfigurasi wrap-nya.
        // PageUp/PageDown bergerak satu halaman viewport
        // sebenarnya (kapasitas baris penuh widget ini), bukan
        // jumlah baris tetap yang tidak berhubungan dengan
        // tinggi editor.
        let page = page_rows(self.metrics().full_rows_for_height(bounds.height)) as isize;
        let vertical_delta = match key.as_ref() {
            Key::Named(key::Named::ArrowUp) => Some(-1_isize),
            Key::Named(key::Named::ArrowDown) => Some(1),
            Key::Named(key::Named::PageUp) => Some(-page),
            Key::Named(key::Named::PageDown) => Some(page),
            _ => None,
        };
        if vertical_delta.is_none() {
            internal.goal_column = None;
        }
        if self.wrap_enabled() && !command && !modifiers.alt() {
            if let Some(delta) = vertical_delta {
                if self.state.cursor_count() == 1 {
                    let metrics = self.metrics();
                    let doc = self.document(internal.cache.as_ref());
                    let map = self.visual_map(&doc, internal, bounds, &metrics);
                    let selection = self.state.selection();
                    let (target, goal) =
                        map.move_vertical(&doc.text, selection.head, delta, internal.goal_column);
                    internal.goal_column = Some(goal);
                    let next = if shift {
                        selection.extend_to(target)
                    } else {
                        Selection::cursor(target)
                    };
                    shell.publish(CodeEditorEvent::SetSelection(next));
                    shell.capture_event();
                    shell.request_redraw();
                    return;
                }
            }
            if matches!(key.as_ref(), Key::Named(key::Named::End)) && self.state.cursor_count() == 1
            {
                let metrics = self.metrics();
                let doc = self.document(internal.cache.as_ref());
                let map = self.visual_map(&doc, internal, bounds, &metrics);
                let selection = self.state.selection();
                if let Some(visual) = map
                    .row_for_offset(selection.head)
                    .and_then(|row| map.row(row))
                {
                    let next = if shift {
                        selection.extend_to(visual.range.end)
                    } else {
                        Selection::cursor(visual.range.end)
                    };
                    shell.publish(CodeEditorEvent::SetSelection(next));
                    shell.capture_event();
                    shell.request_redraw();
                    return;
                }
            }
        }

        if command && modifiers.alt() {
            let latin = key.to_latin(physical_key).map(|ch| ch.to_ascii_lowercase());
            if let Some(action) =
                to_key_event(key, modifiers, latin).and_then(|event| self.keymap.resolve(event))
            {
                publish_action(shell, action);
            } else if let Some(text) =
                text.filter(|text| !text.is_empty() && text.chars().all(|ch| !ch.is_control()))
            {
                // AltGr pada banyak tata letak = Ctrl+Alt dan
                // menghasilkan karakter tercetak (mis. @); jangan
                // telan karakter itu.
                publish_action(shell, Action::Insert(text.to_owned()));
            }
            return;
        }

        if command {
            let latin = key.to_latin(physical_key).map(|ch| ch.to_ascii_lowercase());
            match latin {
                Some('c') => {
                    self.copy_editor(internal, false, clipboard, shell);
                    return;
                }
                Some('x') => {
                    self.copy_editor(internal, true, clipboard, shell);
                    return;
                }
                Some('v') => {
                    if let Some(contents) = clipboard.read(clipboard::Kind::Standard) {
                        let normalized = contents.replace("\r\n", "\n");
                        if !normalized.is_empty() {
                            shell.publish(CodeEditorEvent::Action(Action::Insert(normalized)));
                        }
                    }
                    shell.capture_event();
                    shell.request_redraw();
                    return;
                }
                Some('d') if shift => {
                    self.duplicate_current_line(internal, shell);
                    return;
                }
                Some('k') if shift => {
                    self.delete_current_line(internal, shell);
                    return;
                }
                Some('s' | 'f' | 'h') => return,
                _ => {}
            }
            if matches!(key.as_ref(), Key::Named(key::Named::Space)) {
                return;
            }
            if let Some(action) =
                to_key_event(key, modifiers, latin).and_then(|event| self.keymap.resolve(event))
            {
                publish_action(shell, action);
            } else if matches!(key.as_ref(), Key::Named(key::Named::Home | key::Named::End)) {
                publish_action(
                    shell,
                    if matches!(key.as_ref(), Key::Named(key::Named::Home)) {
                        Action::MoveDocumentStart { extend: shift }
                    } else {
                        Action::MoveDocumentEnd { extend: shift }
                    },
                );
            }
            return;
        }

        match key.as_ref() {
            Key::Named(key::Named::PageUp) => {
                for _ in 0..page {
                    shell.publish(CodeEditorEvent::Action(Action::MoveUp { extend: shift }));
                }
                shell.capture_event();
                shell.request_redraw();
                return;
            }
            Key::Named(key::Named::PageDown) => {
                for _ in 0..page {
                    shell.publish(CodeEditorEvent::Action(Action::MoveDown { extend: shift }));
                }
                shell.capture_event();
                shell.request_redraw();
                return;
            }
            Key::Named(key::Named::Home) => {
                self.smart_home(internal, bounds, shift, shell);
                return;
            }
            Key::Named(key::Named::Tab) => {
                self.indent_or_outdent(internal, shift, shell);
                return;
            }
            Key::Named(key::Named::Escape) => {
                if self.state.cursor_count() > 1 {
                    publish_action(shell, Action::RemoveSecondaryCursors);
                } else {
                    // Lepas fokus, tetapi jangan tangkap: aplikasi
                    // tetap menerima Escape untuk menutup
                    // modal/pencarian/popup-nya.
                    internal.focused = false;
                    internal.preedit = None;
                    shell.request_redraw();
                }
                return;
            }
            Key::Named(
                key::Named::ArrowLeft
                | key::Named::ArrowRight
                | key::Named::ArrowUp
                | key::Named::ArrowDown
                | key::Named::End
                | key::Named::Backspace
                | key::Named::Delete
                | key::Named::Enter,
            ) => {
                let extendable = matches!(
                    key.as_ref(),
                    Key::Named(
                        key::Named::ArrowLeft
                            | key::Named::ArrowRight
                            | key::Named::ArrowUp
                            | key::Named::ArrowDown
                            | key::Named::End
                    )
                );
                let plain_modifiers = if shift && extendable {
                    IcedModifiers::SHIFT
                } else {
                    IcedModifiers::empty()
                };
                if let Some(action) = to_key_event(key, modifiers, None)
                    .and_then(|event| self.keymap.resolve(event))
                    .or_else(|| {
                        to_key_event(key, plain_modifiers, None)
                            .and_then(|event| self.keymap.resolve(event))
                    })
                {
                    publish_action(shell, action);
                }
                return;
            }
            _ => {}
        }

        if let Some(text) =
            text.filter(|text| !text.is_empty() && text.chars().all(|ch| !ch.is_control()))
        {
            let mut chars = text.chars();
            match (chars.next(), chars.next()) {
                (Some(ch), None) => publish_action(shell, Action::InsertChar(ch)),
                _ => publish_action(shell, Action::Insert(text.to_owned())),
            }
            return;
        }
        if let Some(action) =
            to_key_event(key, modifiers, None).and_then(|event| self.keymap.resolve(event))
        {
            publish_action(shell, action);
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
        let selection = self.state.selection();
        if selection.is_empty() {
            let line = doc.line_of(selection.head.min(doc.text.len()));
            let text = format!("{}\n", doc.line_text(line));
            clipboard.write(clipboard::Kind::Standard, text);
            if cut {
                self.delete_current_line(internal, shell);
                return;
            }
        } else {
            let range = selection.range();
            let mut start = range.start.min(doc.text.len());
            while start > 0 && !doc.text.is_char_boundary(start) {
                start -= 1;
            }
            let mut end = range.end.min(doc.text.len());
            while end < doc.text.len() && !doc.text.is_char_boundary(end) {
                end += 1;
            }
            let text = doc.text[start..end].to_owned();
            clipboard.write(clipboard::Kind::Standard, text);
            if cut {
                publish_action(shell, Action::DeleteBackward);
                return;
            }
        }
        shell.capture_event();
        shell.request_redraw();
    }

    fn smart_home(
        &self,
        internal: &Internal,
        bounds: Rectangle,
        extend: bool,
        shell: &mut Shell<'_, CodeEditorEvent>,
    ) {
        let doc = self.document(internal.cache.as_ref());
        let selection = self.state.selection();
        // Dengan soft-wrap, Home pertama berhenti di awal baris
        // visual; Home berikutnya memakai smart-home baris buffer.
        if self.wrap_enabled() {
            let metrics = self.metrics();
            let map = self.visual_map(&doc, internal, bounds, &metrics);
            if let Some(visual) = map
                .row_for_offset(selection.head)
                .and_then(|row| map.row(row))
            {
                if visual.is_continuation() && selection.head != visual.range.start {
                    let next = if extend {
                        selection.extend_to(visual.range.start)
                    } else {
                        Selection::cursor(visual.range.start)
                    };
                    shell.publish(CodeEditorEvent::SetSelection(next));
                    shell.capture_event();
                    shell.request_redraw();
                    return;
                }
            }
        }
        let line = doc.line_of(selection.head.min(doc.text.len()));
        let range = doc.line_range(line);
        let line_text = doc.line_text(line);
        let indent_bytes = line_text.len() - line_text.trim_start().len();
        let first_non_ws = range.start + indent_bytes;
        let target = if selection.head == first_non_ws || indent_bytes == line_text.len() {
            range.start
        } else {
            first_non_ws
        };
        let next = if extend {
            selection.extend_to(target)
        } else {
            Selection::cursor(target)
        };
        shell.publish(CodeEditorEvent::SetSelection(next));
        shell.capture_event();
        shell.request_redraw();
    }

    fn indent_or_outdent(
        &self,
        internal: &Internal,
        outdent: bool,
        shell: &mut Shell<'_, CodeEditorEvent>,
    ) {
        let selection = self.state.selection();
        if !outdent && selection.is_empty() {
            publish_action(shell, Action::Insert("    ".to_owned()));
            return;
        }
        let doc = self.document(internal.cache.as_ref());
        let range = selection.range();
        let start_line = doc.line_of(range.start.min(doc.text.len()));
        let mut end_line = doc.line_of(range.end.min(doc.text.len()));
        if range.end > range.start
            && end_line > start_line
            && range.end == doc.line_range(end_line).start
        {
            end_line -= 1;
        }
        let mut updated = Vec::new();
        let mut deltas: Vec<(usize, isize)> = Vec::new();
        for line in start_line..=end_line {
            let text = doc.line_text(line);
            let line_start = doc.line_range(line).start;
            if outdent {
                // Satu tab sama dengan satu tingkat indentasi.
                let remove = if text.starts_with('\t') {
                    1
                } else {
                    text.chars().take(4).take_while(|&ch| ch == ' ').count()
                };
                deltas.push((line_start, -(remove as isize)));
                updated.push(text[remove..].to_owned());
            } else {
                deltas.push((line_start, 4));
                updated.push(format!("    {text}"));
            }
        }
        let start = doc.line_range(start_line).start;
        let end = doc.line_range(end_line).end;
        shell.publish(CodeEditorEvent::SetSelection(Selection::new(start, end)));
        publish_action(shell, Action::Insert(updated.join("\n")));
        // Petakan pilihan lama ke teks baru agar indent/outdent tidak
        // membuang pilihan dan kolom kursor pengguna.
        let map_offset = |offset: usize| {
            let mut shift_before = 0isize;
            for (line_start, delta) in &deltas {
                if offset <= *line_start {
                    break;
                }
                let next_start = deltas
                    .iter()
                    .find(|(start, _)| start > line_start)
                    .map(|(start, _)| *start);
                if next_start.is_none_or(|next| offset < next) {
                    // Di baris ini: geser penuh, tetapi jangan
                    // melewati awal baris baru saat outdent.
                    let mapped = (offset as isize + shift_before + delta)
                        .max(*line_start as isize + shift_before);
                    return mapped.max(0) as usize;
                }
                shift_before += delta;
            }
            (offset as isize + shift_before).max(0) as usize
        };
        shell.publish(CodeEditorEvent::SetSelection(Selection::new(
            map_offset(selection.anchor),
            map_offset(selection.head),
        )));
    }

    fn duplicate_current_line(&self, internal: &Internal, shell: &mut Shell<'_, CodeEditorEvent>) {
        let doc = self.document(internal.cache.as_ref());
        let line = doc.line_of(self.state.selection().head.min(doc.text.len()));
        let range = doc.line_range(line);
        let text = doc.line_text(line).to_owned();
        shell.publish(CodeEditorEvent::SetSelection(Selection::cursor(range.end)));
        publish_action(shell, Action::Insert(format!("\n{text}")));
    }

    fn delete_current_line(&self, internal: &Internal, shell: &mut Shell<'_, CodeEditorEvent>) {
        let doc = self.document(internal.cache.as_ref());
        let line = doc.line_of(self.state.selection().head.min(doc.text.len()));
        let range = doc.line_range(line);
        let len = doc.text.len();
        let delete_range = if line + 1 < doc.line_count() {
            range.start..(range.end + 1).min(len)
        } else if line > 0 {
            range.start.saturating_sub(1)..range.end
        } else {
            range
        };
        shell.publish(CodeEditorEvent::SetSelection(Selection::new(
            delete_range.start,
            delete_range.end,
        )));
        publish_action(shell, Action::DeleteBackward);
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
}
