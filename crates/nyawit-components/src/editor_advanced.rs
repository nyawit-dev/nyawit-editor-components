//! Model komponen editor lanjutan Nyawit, implementasi clean-room sendiri.
//!
//! Berisi state dan logika murni untuk gutter, minimap, diagnostik inline,
//! popup penyelesaian (completion), popup hover, dan bilah cari-ganti
//! (find/replace), sekaligus tampilan iced native-nya: tiap komponen
//! menggambar dirinya lewat `view(&self, theme)` dan melaporkan interaksi
//! sebagai [`ComponentEvent`] tanpa lapisan adapter.
//!
//! Semua nomor baris dan kolom di modul ini berbasis nol (0-based),
//! kecuali label nomor baris gutter yang memang untuk ditampilkan ke
//! pengguna sehingga berbasis satu.

use std::sync::{Arc, Weak};

use crate::general::{Breadcrumb, Key};
use crate::native::{
    accent_bg, context_font_size, context_text_color, context_text_color_for, faint, hover,
    iced_color, muted, muted_text, raised, render_context, themed_text, ComponentEvent,
};
use crate::style::ComponentState;
use crate::{TabBar, Tone};
use iced::widget::canvas::{self, Canvas, Geometry, Stroke};
use iced::widget::{button, column, container, row, space, text, text_input};
use iced::{alignment, Background, Border, Element, Length, Point, Shadow, Size};
use nyawit_editor_theme::{Color, Theme};

/// Tingkat keparahan diagnostik, dari paling ringan ke paling berat.
///
/// Urutan deklarasi varian sengaja menaik agar perbandingan `Ord`
/// langsung mencerminkan keparahan: `Hint < Info < Warning < Error`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Severity {
    Hint,
    Info,
    Warning,
    Error,
}

impl Severity {
    /// Label Bahasa Indonesia untuk ditampilkan ke pengguna.
    pub const fn label(self) -> &'static str {
        match self {
            Severity::Hint => "Petunjuk",
            Severity::Info => "Info",
            Severity::Warning => "Peringatan",
            Severity::Error => "Galat",
        }
    }

    /// Nada semantik katalog untuk mewarnai penanda tingkat ini.
    pub const fn tone(self) -> Tone {
        match self {
            Severity::Hint => Tone::Neutral,
            Severity::Info => Tone::Accent,
            Severity::Warning => Tone::Warning,
            Severity::Error => Tone::Danger,
        }
    }

    /// Tingkat terberat di antara dua tingkat.
    pub fn worst(self, other: Severity) -> Severity {
        self.max(other)
    }
}

/// Penanda lipatan (fold) pada satu baris gutter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FoldMarker {
    /// Blok terbuka; baris-baris di dalamnya terlihat.
    Expanded,
    /// Blok terlipat; baris-baris di dalamnya tersembunyi.
    Collapsed,
}

impl FoldMarker {
    /// Keadaan sebaliknya, untuk aksi klik/ketuk pada penanda.
    pub const fn toggled(self) -> FoldMarker {
        match self {
            FoldMarker::Expanded => FoldMarker::Collapsed,
            FoldMarker::Collapsed => FoldMarker::Expanded,
        }
    }

    /// Simbol teks penanda yang digambar gutter.
    pub const fn symbol(self) -> &'static str {
        match self {
            FoldMarker::Expanded => "▾",
            FoldMarker::Collapsed => "▸",
        }
    }
}

/// Penanda perubahan Git pada satu baris gutter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GitMarker {
    Added,
    Modified,
    /// Baris terhapus tepat di atas baris ini.
    Deleted,
}

impl GitMarker {
    /// Simbol teks penanda yang digambar gutter.
    pub const fn symbol(self) -> &'static str {
        match self {
            GitMarker::Added => "+",
            GitMarker::Modified => "~",
            GitMarker::Deleted => "-",
        }
    }

    /// Nada semantik katalog untuk mewarnai penanda ini.
    pub const fn tone(self) -> Tone {
        match self {
            GitMarker::Added => Tone::Success,
            GitMarker::Modified => Tone::Warning,
            GitMarker::Deleted => Tone::Danger,
        }
    }
}

/// Penanda-penanda pada satu baris gutter.
///
/// Satu entri hanya dibuat untuk baris yang punya penanda; baris tanpa
/// penanda apa pun tidak disimpan (lihat [`Gutter`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GutterLine {
    /// Nomor baris berbasis nol.
    pub line: usize,
    pub fold: Option<FoldMarker>,
    /// Tingkat diagnostik terberat pada baris ini, untuk titik penanda.
    pub diagnostic: Option<Severity>,
    pub git: Option<GitMarker>,
}

impl GutterLine {
    /// Entri kosong untuk baris `line`.
    pub const fn new(line: usize) -> Self {
        Self {
            line,
            fold: None,
            diagnostic: None,
            git: None,
        }
    }

    /// Nomor baris untuk ditampilkan, berbasis satu.
    pub const fn display_number(&self) -> usize {
        self.line + 1
    }

    /// Benar bila baris ini tidak punya penanda apa pun.
    pub const fn is_empty(&self) -> bool {
        self.fold.is_none() && self.diagnostic.is_none() && self.git.is_none()
    }
}

/// Gutter editor: nomor baris, penanda lipatan, titik diagnostik, dan
/// penanda Git.
///
/// Urutan kolom dari kiri ke kanan yang diasumsikan perhitungan lebar:
/// Git (1 karakter), diagnostik (1), nomor baris (selebar digit terbesar),
/// lalu lipatan (1). Jarak antar-kolom diatur tampilan lewat
/// padding pada [`Gutter::width_px`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Gutter {
    pub total_lines: usize,
    /// Baris kursor saat ini, berbasis nol.
    pub current_line: Option<usize>,
    pub show_line_numbers: bool,
    /// Nomor baris relatif terhadap baris kursor; baris kursor sendiri
    /// tetap menampilkan nomor absolutnya.
    pub relative_line_numbers: bool,
    markers: Vec<GutterLine>,
}

impl Default for Gutter {
    fn default() -> Self {
        Self::new(0)
    }
}

impl Gutter {
    /// Gutter untuk dokumen dengan `total_lines` baris.
    pub fn new(total_lines: usize) -> Self {
        Self {
            total_lines,
            current_line: None,
            show_line_numbers: true,
            relative_line_numbers: false,
            markers: Vec::new(),
        }
    }

    /// Ubah jumlah baris dokumen.
    ///
    /// Penanda di luar rentang baru dibuang dan baris kursor dijepit
    /// (clamp) ke baris terakhir, atau dikosongkan bila dokumen kosong.
    pub fn set_total_lines(&mut self, total_lines: usize) {
        self.total_lines = total_lines;
        self.markers.retain(|marker| marker.line < total_lines);
        self.current_line = match (self.current_line, total_lines) {
            (Some(line), total) if total > 0 => Some(line.min(total - 1)),
            _ => None,
        };
    }

    /// Tetapkan baris kursor; baris di luar dokumen diabaikan.
    pub fn set_current_line(&mut self, line: Option<usize>) {
        self.current_line = line.filter(|line| *line < self.total_lines);
    }

    /// Jumlah digit nomor baris terbesar, minimal satu.
    pub fn digits(&self) -> usize {
        let mut value = self.total_lines.max(1);
        let mut digits = 0;
        while value > 0 {
            digits += 1;
            value /= 10;
        }
        digits
    }

    /// Lebar gutter dalam karakter, termasuk kolom penanda.
    pub fn width_chars(&self) -> usize {
        let numbers = if self.show_line_numbers {
            self.digits()
        } else {
            0
        };
        numbers + 3
    }

    /// Lebar gutter dalam piksel logis untuk lebar karakter dan padding
    /// horizontal (di kedua sisi) yang diberikan pemanggil.
    pub fn width_px(&self, char_width: f32, padding_x: f32) -> f32 {
        self.width_chars() as f32 * char_width.max(0.0) + 2.0 * padding_x.max(0.0)
    }

    /// Label nomor baris untuk `line`, tanpa padding.
    ///
    /// Mengembalikan `None` bila nomor baris disembunyikan atau baris di
    /// luar dokumen. Pada mode relatif, baris selain baris kursor
    /// menampilkan jaraknya dari kursor.
    pub fn line_number_label(&self, line: usize) -> Option<String> {
        if !self.show_line_numbers || line >= self.total_lines {
            return None;
        }
        if self.relative_line_numbers {
            if let Some(current) = self.current_line {
                if line != current {
                    return Some(line.abs_diff(current).to_string());
                }
            }
        }
        Some((line + 1).to_string())
    }

    /// Label nomor baris rata kanan selebar [`Gutter::digits`].
    pub fn padded_line_number_label(&self, line: usize) -> Option<String> {
        let label = self.line_number_label(line)?;
        Some(format!("{:>width$}", label, width = self.digits()))
    }

    /// Entri penanda untuk `line`, bila ada.
    pub fn marker_for(&self, line: usize) -> Option<&GutterLine> {
        self.markers
            .binary_search_by_key(&line, |marker| marker.line)
            .ok()
            .map(|index| &self.markers[index])
    }

    /// Semua entri penanda, terurut menaik menurut baris.
    pub fn markers(&self) -> &[GutterLine] {
        &self.markers
    }

    /// Penanda lipatan pada `line`, bila baris itu bisa dilipat.
    pub fn fold_marker(&self, line: usize) -> Option<FoldMarker> {
        self.marker_for(line).and_then(|marker| marker.fold)
    }

    /// Tingkat diagnostik terberat pada `line`, untuk titik penanda.
    pub fn diagnostic(&self, line: usize) -> Option<Severity> {
        self.marker_for(line).and_then(|marker| marker.diagnostic)
    }

    /// Penanda Git pada `line`, bila ada.
    pub fn git_marker(&self, line: usize) -> Option<GitMarker> {
        self.marker_for(line).and_then(|marker| marker.git)
    }

    /// Tetapkan atau hapus penanda lipatan pada `line`.
    ///
    /// Baris di luar dokumen diabaikan.
    pub fn set_fold(&mut self, line: usize, fold: Option<FoldMarker>) {
        if line < self.total_lines {
            self.entry_mut(line).fold = fold;
            self.prune_entry(line);
        }
    }

    /// Balik keadaan lipatan pada `line` dan kembalikan keadaan barunya.
    ///
    /// Mengembalikan `None` bila baris itu tidak bisa dilipat.
    pub fn toggle_fold(&mut self, line: usize) -> Option<FoldMarker> {
        let toggled = self.fold_marker(line)?.toggled();
        self.set_fold(line, Some(toggled));
        Some(toggled)
    }

    /// Tetapkan atau hapus titik diagnostik pada `line` secara persis.
    pub fn set_diagnostic(&mut self, line: usize, diagnostic: Option<Severity>) {
        if line < self.total_lines {
            self.entry_mut(line).diagnostic = diagnostic;
            self.prune_entry(line);
        }
    }

    /// Catat diagnostik pada `line`, mempertahankan tingkat terberat.
    ///
    /// Cocok saat banyak diagnostik menumpuk di baris yang sama: titik
    /// penanda selalu menunjukkan yang paling parah.
    pub fn raise_diagnostic(&mut self, line: usize, severity: Severity) {
        if line < self.total_lines {
            let entry = self.entry_mut(line);
            entry.diagnostic = Some(match entry.diagnostic {
                Some(existing) => existing.worst(severity),
                None => severity,
            });
        }
    }

    /// Tetapkan atau hapus penanda Git pada `line`.
    pub fn set_git(&mut self, line: usize, git: Option<GitMarker>) {
        if line < self.total_lines {
            self.entry_mut(line).git = git;
            self.prune_entry(line);
        }
    }

    /// Hapus semua penanda.
    pub fn clear_markers(&mut self) {
        self.markers.clear();
    }

    /// Jumlah blok yang sedang terlipat.
    pub fn collapsed_count(&self) -> usize {
        self.markers
            .iter()
            .filter(|marker| marker.fold == Some(FoldMarker::Collapsed))
            .count()
    }

    /// Jumlah baris berpenanda Git menurut jenisnya: (ditambah, diubah,
    /// terhapus).
    pub fn git_counts(&self) -> (usize, usize, usize) {
        let mut counts = (0, 0, 0);
        for marker in &self.markers {
            match marker.git {
                Some(GitMarker::Added) => counts.0 += 1,
                Some(GitMarker::Modified) => counts.1 += 1,
                Some(GitMarker::Deleted) => counts.2 += 1,
                None => {}
            }
        }
        counts
    }

    fn entry_mut(&mut self, line: usize) -> &mut GutterLine {
        match self
            .markers
            .binary_search_by_key(&line, |marker| marker.line)
        {
            Ok(index) => &mut self.markers[index],
            Err(index) => {
                self.markers.insert(index, GutterLine::new(line));
                &mut self.markers[index]
            }
        }
    }

    fn prune_entry(&mut self, line: usize) {
        if let Ok(index) = self
            .markers
            .binary_search_by_key(&line, |marker| marker.line)
        {
            if self.markers[index].is_empty() {
                self.markers.remove(index);
            }
        }
    }
}

/// Persegi viewport pada minimap, dalam satuan baris minimap dan baris
/// dokumen. Ujung (`end_*`) bersifat eksklusif.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MinimapViewport {
    pub start_row: usize,
    pub end_row: usize,
    pub start_line: usize,
    pub end_line: usize,
}

impl MinimapViewport {
    /// Tinggi persegi dalam baris minimap, minimal satu bila ada isi.
    pub const fn height_rows(&self) -> usize {
        self.end_row.saturating_sub(self.start_row)
    }
}

/// Satu token berwarna untuk tekstur minimap, dalam sel kolom
/// visual baris dokumennya.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MinimapToken {
    /// Baris dokumen token ini, berbasis nol.
    pub line: usize,
    /// Kolom visual awal, inklusif.
    pub start_column: usize,
    /// Kolom visual akhir, eksklusif.
    pub end_column: usize,
    /// Warna token menurut highlight/tema host.
    pub color: Color,
}

/// Tekstur minimap asli satu versi dokumen: segmen token berwarna
/// per baris, bukan batang hiasan. Host membangunnya dari token
/// highlight editornya (mis. `nyawit_editor::MinimapTexture`) lalu
/// menyerahkannya ke [`Minimap::with_texture`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MinimapTexture {
    buffer_version: u64,
    total_lines: usize,
    max_column: usize,
    lines: Vec<Vec<MinimapToken>>,
}

impl MinimapTexture {
    /// Membangun tekstur dari token-token dokumen `total_lines`
    /// baris pada versi buffer `buffer_version`. Token di luar
    /// dokumen dibuang; segmen sebaris diurutkan menurut kolom.
    pub fn build(
        total_lines: usize,
        buffer_version: u64,
        tokens: impl IntoIterator<Item = MinimapToken>,
    ) -> Self {
        let mut lines: Vec<Vec<MinimapToken>> = vec![Vec::new(); total_lines];
        let mut max_column = 0;
        for token in tokens {
            if token.line >= total_lines || token.end_column <= token.start_column {
                continue;
            }
            max_column = max_column.max(token.end_column);
            lines[token.line].push(token);
        }
        for line in &mut lines {
            line.sort_by_key(|token| (token.start_column, token.end_column));
        }
        Self {
            buffer_version,
            total_lines,
            max_column,
            lines,
        }
    }

    /// Versi buffer tekstur ini dibangun.
    pub const fn buffer_version(&self) -> u64 {
        self.buffer_version
    }

    /// Jumlah baris dokumen dalam tekstur.
    pub const fn total_lines(&self) -> usize {
        self.total_lines
    }

    /// Kolom visual terlebar, untuk skala mendatar.
    pub const fn max_column(&self) -> usize {
        self.max_column
    }

    /// Token satu baris dokumen; kosong untuk baris kosong/di luar
    /// dokumen.
    pub fn line_tokens(&self, line: usize) -> &[MinimapToken] {
        self.lines.get(line).map_or(&[], Vec::as_slice)
    }

    /// Apakah tekstur ini masih cocok untuk versi dan jumlah baris
    /// tersebut.
    pub const fn is_current(&self, buffer_version: u64, total_lines: usize) -> bool {
        self.buffer_version == buffer_version && self.total_lines == total_lines
    }
}

/// Cache tekstur minimap per versi buffer: tekstur hanya dibangun
/// ulang bila versi buffer atau jumlah baris berubah.
#[derive(Debug, Clone, Default)]
pub struct MinimapTextureCache {
    texture: Option<Arc<MinimapTexture>>,
}

impl MinimapTextureCache {
    /// Cache kosong.
    pub fn new() -> Self {
        Self::default()
    }

    /// Tekstur tersimpan, bila ada.
    pub fn texture(&self) -> Option<&Arc<MinimapTexture>> {
        self.texture.as_ref()
    }

    /// Apakah cache memuat tekstur untuk versi dan jumlah baris ini.
    pub fn is_valid(&self, buffer_version: u64, total_lines: usize) -> bool {
        self.texture
            .as_ref()
            .is_some_and(|texture| texture.is_current(buffer_version, total_lines))
    }

    /// Mengambil tekstur untuk versi ini, membangunnya lewat
    /// `build` hanya bila cache basi.
    pub fn get_or_build(
        &mut self,
        buffer_version: u64,
        total_lines: usize,
        build: impl FnOnce() -> MinimapTexture,
    ) -> Arc<MinimapTexture> {
        if let Some(texture) = self
            .texture
            .as_ref()
            .filter(|texture| texture.is_current(buffer_version, total_lines))
        {
            return Arc::clone(texture);
        }
        let texture = Arc::new(build());
        self.texture = Some(Arc::clone(&texture));
        texture
    }

    /// Membuang tekstur tersimpan, mis. sesudah tema berganti.
    pub fn invalidate(&mut self) {
        self.texture = None;
    }
}

/// Batas baris gambar minimap agar `height_rows` raksasa tidak membuat
/// canvas setinggi puluhan ribu piksel di dalam kolom gulir.
const MINIMAP_MAX_ROWS: usize = 200;

/// Hitung `(a * b) / denom` memakai `u128` agar tidak overflow pada
/// dokumen atau `height_rows` berukuran sangat besar.
fn mul_div_usize(a: usize, b: usize, denom: usize) -> usize {
    if denom == 0 {
        return 0;
    }
    ((a as u128).saturating_mul(b as u128) / denom as u128) as usize
}

/// Minimap: peta kecil seluruh dokumen yang diskalakan ke baris-baris
/// ringkas, lengkap dengan persegi viewport dan pemetaan klik ke baris.
///
/// Isi peta adalah tekstur token asli dari
/// [`Minimap::with_texture`]; tanpa tekstur hanya persegi viewport
/// yang digambar, bukan batang karangan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Minimap {
    pub total_lines: usize,
    /// Jumlah baris minimap yang tersedia untuk menggambar.
    pub height_rows: usize,
    /// Baris dokumen pertama yang terlihat di editor.
    pub viewport_start: usize,
    /// Jumlah baris dokumen yang terlihat di editor.
    pub viewport_lines: usize,
    texture: Option<Arc<MinimapTexture>>,
}

impl Minimap {
    /// Minimap untuk dokumen `total_lines` baris pada area setinggi
    /// `height_rows` baris minimap.
    pub fn new(total_lines: usize, height_rows: usize) -> Self {
        Self {
            total_lines,
            height_rows,
            viewport_start: 0,
            viewport_lines: 1,
            texture: None,
        }
    }

    /// Memasang tekstur token asli yang digambar minimap ini.
    pub fn with_texture(mut self, texture: Arc<MinimapTexture>) -> Self {
        self.texture = Some(texture);
        self
    }

    /// Mengganti tekstur token minimap, mis. dari
    /// [`MinimapTextureCache`] sesudah versi buffer berubah.
    pub fn set_texture(&mut self, texture: Option<Arc<MinimapTexture>>) {
        self.texture = texture;
    }

    /// Tekstur token yang sedang dipasang, bila ada.
    pub fn texture(&self) -> Option<&Arc<MinimapTexture>> {
        self.texture.as_ref()
    }

    /// Baris minimap yang benar-benar terpakai.
    ///
    /// Dokumen pendek tidak diregangkan: satu baris dokumen menjadi satu
    /// baris minimap.
    pub fn rows(&self) -> usize {
        self.total_lines.min(self.height_rows)
    }

    /// Baris minimap efektif yang dipakai `view()`, `viewport_rect()`,
    /// dan hit-test klik (`<= MINIMAP_MAX_ROWS`).
    pub fn effective_rows(&self) -> usize {
        self.rows().min(MINIMAP_MAX_ROWS)
    }

    /// Skala pemampatan: berapa baris dokumen diwakili satu baris minimap.
    pub fn lines_per_row(&self) -> f32 {
        if self.rows() == 0 {
            0.0
        } else {
            self.total_lines as f32 / self.rows() as f32
        }
    }

    fn row_for_line_in(&self, line: usize, rows: usize) -> Option<usize> {
        if rows == 0 || line >= self.total_lines {
            return None;
        }
        if self.total_lines <= rows {
            return Some(line);
        }
        Some(mul_div_usize(line, rows, self.total_lines).min(rows - 1))
    }

    /// Baris minimap yang mewakili baris dokumen `line`.
    pub fn row_for_line(&self, line: usize) -> Option<usize> {
        self.row_for_line_in(line, self.rows())
    }

    /// Rentang baris dokumen (awal inklusif, akhir eksklusif) yang
    /// diwakili baris minimap `row`.
    pub fn line_range_for_row(&self, row: usize) -> Option<(usize, usize)> {
        let rows = self.rows();
        if row >= rows {
            return None;
        }
        if self.total_lines <= self.height_rows {
            return Some((row, row.saturating_add(1)));
        }
        let start = mul_div_usize(row, self.total_lines, rows);
        let end = mul_div_usize(row.saturating_add(1), self.total_lines, rows)
            .max(start.saturating_add(1))
            .min(self.total_lines);
        Some((start, end))
    }

    /// Baris dokumen tujuan klik pada baris minimap `row`.
    ///
    /// Klik di luar area dijepit ke baris minimap terdekat.
    pub fn line_for_row(&self, row: usize) -> Option<usize> {
        let rows = self.rows();
        if rows == 0 {
            return None;
        }
        let row = row.min(rows - 1);
        self.line_range_for_row(row).map(|(start, _)| start)
    }

    /// Baris dokumen tujuan klik pada posisi vertikal `y_px` dengan
    /// tinggi tiap baris minimap `row_height_px`.
    pub fn line_for_y(&self, y_px: f32, row_height_px: f32) -> Option<usize> {
        if row_height_px <= 0.0 {
            return None;
        }
        let row = (y_px.max(0.0) / row_height_px).floor();
        self.line_for_row(row as usize)
    }

    /// Tetapkan viewport editor, dijepit ke dalam dokumen.
    pub fn set_viewport(&mut self, start_line: usize, visible_lines: usize) {
        self.viewport_lines = visible_lines.max(1);
        self.viewport_start = if self.total_lines == 0 {
            0
        } else {
            start_line.min(self.total_lines - 1)
        };
    }

    /// Baris dokumen terakhir yang terlihat (eksklusif).
    pub fn viewport_end(&self) -> usize {
        self.viewport_start
            .saturating_add(self.viewport_lines.max(1))
            .min(self.total_lines)
    }

    /// Benar bila `line` sedang terlihat di editor.
    pub fn is_line_in_viewport(&self, line: usize) -> bool {
        line >= self.viewport_start && line < self.viewport_end()
    }

    /// Persegi viewport dalam satuan baris minimap efektif
    /// (`<= MINIMAP_MAX_ROWS`) dan baris dokumen.
    ///
    /// Mengembalikan `None` untuk dokumen kosong atau area minimap
    /// setinggi nol.
    pub fn viewport_rect(&self) -> Option<MinimapViewport> {
        let rows = self.effective_rows();
        if rows == 0 {
            return None;
        }
        let start_line = self.viewport_start.min(self.total_lines - 1);
        let end_line = self.viewport_end().max(start_line.saturating_add(1));
        let start_row = self.row_for_line_in(start_line, rows)?;
        let end_row = (self.row_for_line_in(end_line - 1, rows)? + 1).min(rows);
        Some(MinimapViewport {
            start_row,
            end_row: end_row.max(start_row + 1).min(rows),
            start_line,
            end_line,
        })
    }

    /// Posisi viewport sebagai pecahan dokumen: (awal, akhir), masing-
    /// masing dalam rentang 0.0..=1.0, untuk pemanggil berbasis piksel.
    pub fn viewport_fraction(&self) -> (f32, f32) {
        if self.total_lines == 0 {
            return (0.0, 0.0);
        }
        let total = self.total_lines as f32;
        (
            self.viewport_start.min(self.total_lines) as f32 / total,
            self.viewport_end() as f32 / total,
        )
    }

    /// Pusatkan viewport pada `line` dan kembalikan awal viewport baru.
    pub fn center_on_line(&mut self, line: usize) -> usize {
        if self.total_lines == 0 {
            self.viewport_start = 0;
            return 0;
        }
        let line = line.min(self.total_lines - 1);
        let half = self.viewport_lines.max(1) / 2;
        let max_start = self.total_lines.saturating_sub(self.viewport_lines.max(1));
        self.viewport_start = line.saturating_sub(half).min(max_start);
        self.viewport_start
    }

    /// Tangani klik pada baris minimap `row`: pusatkan viewport pada
    /// baris dokumen tujuan dan kembalikan baris tujuan itu.
    pub fn click_row(&mut self, row: usize) -> Option<usize> {
        let line = self.line_for_row(row)?;
        self.center_on_line(line);
        Some(line)
    }
}

/// Potong `text` menjadi paling banyak `max_chars` karakter.
///
/// Pemotongan aman terhadap Unicode (menghitung karakter, bukan byte)
/// dan menandai hasil potongan dengan elipsis `…` yang ikut terhitung
/// dalam batas. `max_chars` nol menghasilkan string kosong; satu
/// menghasilkan elipsis saja.
pub fn truncate_chars(text: &str, max_chars: usize) -> String {
    if max_chars == 0 {
        return String::new();
    }
    if text.chars().count() <= max_chars {
        return text.to_string();
    }
    if max_chars == 1 {
        return "…".to_string();
    }
    let mut truncated: String = text.chars().take(max_chars - 1).collect();
    while truncated.ends_with(char::is_whitespace) {
        truncated.pop();
    }
    truncated.push('…');
    truncated
}

/// Satu diagnostik (galat/peringatan/dll.) pada posisi tertentu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    /// Baris berbasis nol.
    pub line: usize,
    /// Kolom berbasis nol, bila diketahui.
    pub column: Option<usize>,
    pub severity: Severity,
    pub message: String,
    /// Sumber diagnostik, mis. nama pemeriksa/linter.
    pub source: Option<String>,
}

impl Diagnostic {
    /// Diagnostik pada `line` dengan tingkat dan pesan yang diberikan.
    pub fn new(line: usize, severity: Severity, message: impl Into<String>) -> Self {
        Self {
            line,
            column: None,
            severity,
            message: message.into(),
            source: None,
        }
    }

    /// Tetapkan kolom diagnostik.
    pub fn with_column(mut self, column: usize) -> Self {
        self.column = Some(column);
        self
    }

    /// Tetapkan sumber diagnostik.
    pub fn with_source(mut self, source: impl Into<String>) -> Self {
        self.source = Some(source.into());
        self
    }

    /// Pesan yang dipotong menjadi paling banyak `max_chars` karakter.
    pub fn truncated_message(&self, max_chars: usize) -> String {
        truncate_chars(&self.message, max_chars)
    }

    /// Teks tampilan satu baris: `Tingkat: pesan (sumber)`, dipotong
    /// menjadi paling banyak `max_chars` karakter.
    pub fn display_text(&self, max_chars: usize) -> String {
        let mut text = format!("{}: {}", self.severity.label(), self.message);
        if let Some(source) = &self.source {
            text.push_str(&format!(" ({source})"));
        }
        truncate_chars(&text, max_chars)
    }
}

/// Ringkasan jumlah diagnostik per tingkat keparahan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DiagnosticSummary {
    pub errors: usize,
    pub warnings: usize,
    pub infos: usize,
    pub hints: usize,
}

impl DiagnosticSummary {
    /// Jumlah seluruh diagnostik.
    pub const fn total(&self) -> usize {
        self.errors + self.warnings + self.infos + self.hints
    }

    /// Benar bila ada minimal satu galat.
    pub const fn has_errors(&self) -> bool {
        self.errors > 0
    }
}

/// Kumpulan diagnostik inline untuk satu dokumen.
///
/// Entri selalu terurut menurut baris menaik, lalu tingkat terberat
/// lebih dulu, lalu kolom menaik, sehingga diagnostik pertama pada satu
/// baris adalah yang paling penting ditampilkan.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct InlineDiagnostics {
    items: Vec<Diagnostic>,
}

impl InlineDiagnostics {
    /// Kumpulan kosong.
    pub fn new() -> Self {
        Self::default()
    }

    /// Tambahkan satu diagnostik, menjaga urutan terurut.
    pub fn add(&mut self, diagnostic: Diagnostic) {
        self.items.push(diagnostic);
        self.sort_items();
    }

    /// Tambahkan banyak diagnostik sekaligus.
    pub fn add_all(&mut self, diagnostics: impl IntoIterator<Item = Diagnostic>) {
        self.items.extend(diagnostics);
        self.sort_items();
    }

    /// Ganti seluruh isi dengan diagnostik baru.
    pub fn replace_all(&mut self, diagnostics: impl IntoIterator<Item = Diagnostic>) {
        self.items = diagnostics.into_iter().collect();
        self.sort_items();
    }

    /// Kosongkan kumpulan.
    pub fn clear(&mut self) {
        self.items.clear();
    }

    /// Buang diagnostik pada baris di luar dokumen `total_lines` baris.
    pub fn prune(&mut self, total_lines: usize) {
        self.items.retain(|item| item.line < total_lines);
    }

    /// Buang semua diagnostik pada `line`; kembalikan jumlah terbuang.
    pub fn remove_for_line(&mut self, line: usize) -> usize {
        let before = self.items.len();
        self.items.retain(|item| item.line != line);
        before - self.items.len()
    }

    /// Seluruh diagnostik, terurut.
    pub fn items(&self) -> &[Diagnostic] {
        &self.items
    }

    /// Jumlah seluruh diagnostik.
    pub fn count(&self) -> usize {
        self.items.len()
    }

    /// Benar bila tidak ada diagnostik.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// Diagnostik pada `line`, tingkat terberat lebih dulu.
    pub fn for_line(&self, line: usize) -> Vec<&Diagnostic> {
        self.items.iter().filter(|item| item.line == line).collect()
    }

    /// Tingkat terberat pada `line`, untuk titik gutter dan pewarnaan.
    pub fn severity_for_line(&self, line: usize) -> Option<Severity> {
        self.items
            .iter()
            .filter(|item| item.line == line)
            .map(|item| item.severity)
            .max()
    }

    /// Tingkat terberat di seluruh dokumen.
    pub fn worst_severity(&self) -> Option<Severity> {
        self.items.iter().map(|item| item.severity).max()
    }

    /// Jumlah diagnostik bertingkat `severity`.
    pub fn count_by_severity(&self, severity: Severity) -> usize {
        self.items
            .iter()
            .filter(|item| item.severity == severity)
            .count()
    }

    /// Ringkasan jumlah per tingkat.
    pub fn summary(&self) -> DiagnosticSummary {
        let mut summary = DiagnosticSummary::default();
        for item in &self.items {
            match item.severity {
                Severity::Error => summary.errors += 1,
                Severity::Warning => summary.warnings += 1,
                Severity::Info => summary.infos += 1,
                Severity::Hint => summary.hints += 1,
            }
        }
        summary
    }

    /// Baris-baris yang punya diagnostik, terurut dan tanpa duplikat.
    pub fn affected_lines(&self) -> Vec<usize> {
        let mut lines: Vec<usize> = self.items.iter().map(|item| item.line).collect();
        lines.dedup();
        lines
    }

    /// Teks inline untuk `line`: diagnostik terberatnya, dipotong
    /// menjadi paling banyak `max_chars` karakter.
    pub fn display_for_line(&self, line: usize, max_chars: usize) -> Option<String> {
        self.for_line(line)
            .first()
            .map(|diagnostic| diagnostic.display_text(max_chars))
    }

    fn sort_items(&mut self) {
        self.items.sort_by(|a, b| {
            a.line
                .cmp(&b.line)
                .then_with(|| b.severity.cmp(&a.severity))
                .then_with(|| a.column.cmp(&b.column))
        });
    }
}

/// Jenis butir penyelesaian (completion), untuk ikon dan pengelompokan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CompletionKind {
    Function,
    Method,
    Variable,
    Field,
    Keyword,
    Snippet,
    Module,
    Type,
    Text,
}

impl CompletionKind {
    /// Label Bahasa Indonesia untuk ditampilkan ke pengguna.
    pub const fn label(self) -> &'static str {
        match self {
            CompletionKind::Function => "Fungsi",
            CompletionKind::Method => "Metode",
            CompletionKind::Variable => "Variabel",
            CompletionKind::Field => "Bidang",
            CompletionKind::Keyword => "Kata kunci",
            CompletionKind::Snippet => "Cuplikan",
            CompletionKind::Module => "Modul",
            CompletionKind::Type => "Tipe",
            CompletionKind::Text => "Teks",
        }
    }
}

/// Satu butir pada popup penyelesaian.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompletionItem {
    pub label: String,
    pub kind: CompletionKind,
    /// Keterangan singkat, mis. tanda tangan fungsi atau tipe.
    pub detail: Option<String>,
    /// Teks yang disisipkan saat butir diterima; bawaan sama dengan label.
    pub insert_text: String,
    /// Teks yang dicocokkan dengan kueri filter; bawaan sama dengan label.
    pub filter_text: Option<String>,
    /// Butir usang; tampilan menandainya redup, tetap bisa dipilih.
    pub deprecated: bool,
}

impl CompletionItem {
    /// Butir berlabel `label` dengan jenis `kind`.
    pub fn new(label: impl Into<String>, kind: CompletionKind) -> Self {
        let label = label.into();
        Self {
            insert_text: label.clone(),
            label,
            kind,
            detail: None,
            filter_text: None,
            deprecated: false,
        }
    }

    /// Tetapkan keterangan singkat butir.
    pub fn with_detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    /// Tetapkan teks sisipan yang berbeda dari label.
    pub fn with_insert_text(mut self, insert_text: impl Into<String>) -> Self {
        self.insert_text = insert_text.into();
        self
    }

    /// Tetapkan teks filter yang berbeda dari label.
    pub fn with_filter_text(mut self, filter_text: impl Into<String>) -> Self {
        self.filter_text = Some(filter_text.into());
        self
    }

    /// Tandai butir sebagai usang.
    pub fn deprecated(mut self) -> Self {
        self.deprecated = true;
        self
    }

    fn haystack(&self) -> &str {
        self.filter_text.as_deref().unwrap_or(&self.label)
    }
}

/// Popup penyelesaian: daftar butir, filter kueri, dan pilihan aktif.
///
/// Filter bersifat tidak peka huruf besar/kecil; butir yang teks
/// filternya diawali kueri diurutkan sebelum butir yang hanya
/// mengandung kueri di tengah, urutan asli dipertahankan di dalam tiap
/// kelompok. Indeks pilihan selalu mengacu ke daftar hasil filter.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CompletionPopup {
    pub items: Vec<CompletionItem>,
    pub query: String,
    pub open: bool,
    selected: usize,
}

impl CompletionPopup {
    /// Popup tertutup berisi `items`.
    pub fn new(items: Vec<CompletionItem>) -> Self {
        Self {
            items,
            query: String::new(),
            open: false,
            selected: 0,
        }
    }

    /// Buka popup dengan kueri awal; pilihan kembali ke butir pertama.
    pub fn open_with(&mut self, query: impl Into<String>) {
        self.query = query.into();
        self.selected = 0;
        self.open = true;
    }

    /// Tutup popup tanpa menerima butir apa pun.
    pub fn close(&mut self) {
        self.open = false;
    }

    /// Benar bila popup sedang terbuka.
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Ganti daftar butir; pilihan dijepit ke hasil filter yang baru.
    pub fn set_items(&mut self, items: Vec<CompletionItem>) {
        self.items = items;
        self.clamp_selected();
    }

    /// Ubah kueri filter; pilihan kembali ke butir pertama yang cocok.
    pub fn set_query(&mut self, query: impl Into<String>) {
        self.query = query.into();
        self.selected = 0;
    }

    /// Indeks butir yang lolos filter, terurut menurut peringkat cocok.
    pub fn filtered_indices(&self) -> Vec<usize> {
        let query = self.query.to_lowercase();
        if query.is_empty() {
            return (0..self.items.len()).collect();
        }
        let mut ranked: Vec<(usize, usize)> = self
            .items
            .iter()
            .enumerate()
            .filter_map(|(index, item)| {
                let haystack = item.haystack().to_lowercase();
                if haystack.starts_with(&query) {
                    Some((0, index))
                } else if haystack.contains(&query) {
                    Some((1, index))
                } else {
                    None
                }
            })
            .collect();
        ranked.sort_by_key(|(rank, _)| *rank);
        ranked.into_iter().map(|(_, index)| index).collect()
    }

    /// Butir yang lolos filter, terurut menurut peringkat cocok.
    pub fn filtered_items(&self) -> Vec<&CompletionItem> {
        self.filtered_indices()
            .into_iter()
            .map(|index| &self.items[index])
            .collect()
    }

    /// Jumlah butir yang lolos filter.
    pub fn visible_count(&self) -> usize {
        self.filtered_indices().len()
    }

    /// Benar bila tidak ada butir yang lolos filter.
    pub fn is_empty(&self) -> bool {
        self.visible_count() == 0
    }

    /// Posisi pilihan aktif di dalam daftar hasil filter.
    pub fn selected_index(&self) -> Option<usize> {
        let count = self.visible_count();
        if count == 0 {
            None
        } else {
            Some(self.selected.min(count - 1))
        }
    }

    /// Butir yang sedang dipilih, bila ada.
    pub fn selected_item(&self) -> Option<&CompletionItem> {
        let position = self.selected_index()?;
        let index = self.filtered_indices()[position];
        Some(&self.items[index])
    }

    /// Pindah ke butir berikutnya, melingkar ke awal setelah butir
    /// terakhir. Mengembalikan posisi pilihan baru.
    pub fn select_next(&mut self) -> Option<usize> {
        let count = self.visible_count();
        if count == 0 {
            return None;
        }
        self.selected = (self.selected.min(count - 1) + 1) % count;
        Some(self.selected)
    }

    /// Pindah ke butir sebelumnya, melingkar ke akhir sebelum butir
    /// pertama. Mengembalikan posisi pilihan baru.
    pub fn select_previous(&mut self) -> Option<usize> {
        let count = self.visible_count();
        if count == 0 {
            return None;
        }
        let current = self.selected.min(count - 1);
        self.selected = if current == 0 { count - 1 } else { current - 1 };
        Some(self.selected)
    }

    /// Pilih posisi tertentu di daftar hasil filter, mis. dari klik.
    ///
    /// Mengembalikan `false` bila posisi di luar daftar.
    pub fn select_index(&mut self, position: usize) -> bool {
        if position < self.visible_count() {
            self.selected = position;
            true
        } else {
            false
        }
    }

    /// Terima butir terpilih: popup ditutup dan butirnya dikembalikan
    /// untuk disisipkan aplikasi ke dokumen.
    pub fn accept(&mut self) -> Option<CompletionItem> {
        let item = self.selected_item().cloned()?;
        self.open = false;
        Some(item)
    }

    /// Terima butir terpilih dan kembalikan teks sisipannya saja.
    pub fn accept_insert_text(&mut self) -> Option<String> {
        self.accept().map(|item| item.insert_text)
    }

    fn clamp_selected(&mut self) {
        let count = self.visible_count();
        self.selected = if count == 0 {
            0
        } else {
            self.selected.min(count - 1)
        };
    }
}

/// Sisi penempatan popup terhadap jangkarnya.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PopupPlacement {
    Above,
    Below,
}

/// Hasil perhitungan penempatan popup dalam piksel logis.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PopupPosition {
    pub placement: PopupPlacement,
    /// Posisi vertikal tepi atas popup.
    pub y_px: f32,
}

/// Popup hover: isi keterangan untuk simbol di bawah kursor/penunjuk,
/// beserta perhitungan penempatan yang membalik sisi bila ruang di
/// bawah jangkar tidak cukup.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct HoverPopup {
    pub title: Option<String>,
    pub body: String,
    pub open: bool,
    /// Baris jangkar berbasis nol.
    pub anchor_line: usize,
    /// Kolom jangkar berbasis nol.
    pub anchor_column: usize,
}

impl HoverPopup {
    /// Popup tertutup berisi `body`.
    pub fn new(body: impl Into<String>) -> Self {
        Self {
            title: None,
            body: body.into(),
            open: false,
            anchor_line: 0,
            anchor_column: 0,
        }
    }

    /// Tetapkan judul popup.
    pub fn with_title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Tampilkan popup berjangkar pada baris dan kolom yang diberikan.
    pub fn show(&mut self, line: usize, column: usize) {
        self.anchor_line = line;
        self.anchor_column = column;
        self.open = true;
    }

    /// Sembunyikan popup.
    pub fn hide(&mut self) {
        self.open = false;
    }

    /// Benar bila popup sedang tampil.
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Benar bila popup tidak punya isi untuk ditampilkan.
    pub fn is_empty(&self) -> bool {
        self.title.as_deref().is_none_or(str::is_empty) && self.body.trim().is_empty()
    }

    /// Baris-baris isi popup.
    pub fn lines(&self) -> Vec<&str> {
        self.body.lines().collect()
    }

    /// Baris isi untuk ditampilkan: paling banyak `max_lines` baris,
    /// tiap baris dipotong menjadi paling banyak `max_chars` karakter.
    pub fn display_lines(&self, max_lines: usize, max_chars: usize) -> Vec<String> {
        self.body
            .lines()
            .take(max_lines)
            .map(|line| truncate_chars(line, max_chars))
            .collect()
    }

    /// Tentukan sisi penempatan berdasarkan ruang baris yang tersedia.
    ///
    /// Popup diutamakan di bawah jangkar; dibalik ke atas hanya bila
    /// ruang di bawah tidak cukup sedangkan di atas cukup. Bila kedua
    /// sisi tidak cukup, dipilih sisi beruang lebih besar (seri berarti
    /// di bawah).
    pub fn placement_for_lines(
        &self,
        first_visible_line: usize,
        visible_lines: usize,
        popup_lines: usize,
    ) -> PopupPlacement {
        let anchor_row = self.anchor_line.saturating_sub(first_visible_line);
        let space_below = visible_lines.saturating_sub(anchor_row + 1);
        let space_above = anchor_row;
        if popup_lines <= space_below || space_above <= space_below {
            PopupPlacement::Below
        } else {
            PopupPlacement::Above
        }
    }

    /// Hitung penempatan dan posisi vertikal popup dalam piksel logis.
    ///
    /// `anchor_top_px` dan `anchor_height_px` menggambarkan baris
    /// jangkar di dalam viewport setinggi `viewport_height_px`. Aturan
    /// pembalikan sama dengan [`HoverPopup::placement_for_lines`];
    /// posisi hasil selalu dijepit ke dalam viewport.
    pub fn position_px(
        &self,
        anchor_top_px: f32,
        anchor_height_px: f32,
        popup_height_px: f32,
        viewport_height_px: f32,
    ) -> PopupPosition {
        let anchor_top = anchor_top_px.max(0.0);
        let anchor_bottom = anchor_top + anchor_height_px.max(0.0);
        let popup_height = popup_height_px.max(0.0);
        let viewport_height = viewport_height_px.max(0.0);
        let space_below = (viewport_height - anchor_bottom).max(0.0);
        let space_above = anchor_top;
        let placement = if popup_height <= space_below || space_above <= space_below {
            PopupPlacement::Below
        } else {
            PopupPlacement::Above
        };
        let max_y = (viewport_height - popup_height).max(0.0);
        let y_px = match placement {
            PopupPlacement::Below => anchor_bottom.min(max_y),
            PopupPlacement::Above => (anchor_top - popup_height).clamp(0.0, max_y),
        };
        PopupPosition { placement, y_px }
    }
}

/// Satu kecocokan pencarian, sebagai rentang byte di dalam teks yang
/// dicari (ujung eksklusif, selalu pada batas karakter).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FindMatch {
    pub start: usize,
    pub end: usize,
}

impl FindMatch {
    /// Panjang kecocokan dalam byte.
    pub const fn len(&self) -> usize {
        self.end.saturating_sub(self.start)
    }

    /// Benar bila rentang ini kosong.
    pub const fn is_empty(&self) -> bool {
        self.end <= self.start
    }
}

/// Bilah cari-ganti (find/replace): kueri, daftar kecocokan, navigasi
/// melingkar, penggantian, dan saklar peka huruf/regex/kata utuh.
///
/// Pencarian harfiah (literal) dilakukan sendiri oleh model ini. Mode
/// regex hanya disimpan sebagai state: mesin regex adalah urusan
/// aplikasi, yang menyerahkan hasilnya lewat [`FindReplaceBar::set_matches`]
/// (di showcase: `nyawit_editor::FindState`, lengkap dengan ekspansi
/// grup tangkapan `$1` dan undo transaksional); navigasi dan
/// penghitungan penggantian model ini tetap bekerja di atas daftar
/// kecocokan itu, dengan teks pengganti diperlakukan harfiah.
///
/// Mengubah kueri atau saklar membatalkan daftar kecocokan lama, karena
/// daftar itu tidak lagi mencerminkan pengaturan baru; aplikasi memanggil
/// [`FindReplaceBar::search`] lagi sesudahnya.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FindReplaceBar {
    pub query: String,
    pub replacement: String,
    pub case_sensitive: bool,
    pub use_regex: bool,
    pub whole_word: bool,
    pub open: bool,
    /// Benar bila bagian ganti (replace) sedang ditampilkan.
    pub show_replace: bool,
    /// Pesan kesalahan terakhir, mis. pencarian regex tanpa mesin regex.
    pub last_error: Option<String>,
    matches: Vec<FindMatch>,
    current: Option<usize>,
}

impl FindReplaceBar {
    /// Bilah tertutup dengan pengaturan bawaan.
    pub fn new() -> Self {
        Self::default()
    }

    /// Buka bilah; `with_replace` menampilkan bagian ganti sekalian.
    pub fn open(&mut self, with_replace: bool) {
        self.open = true;
        self.show_replace = with_replace;
    }

    /// Tutup bilah. Kueri dan kecocokan dipertahankan untuk dibuka lagi.
    pub fn close(&mut self) {
        self.open = false;
    }

    /// Benar bila bilah sedang terbuka.
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Ubah kueri; kecocokan lama dibatalkan bila kueri berubah.
    pub fn set_query(&mut self, query: impl Into<String>) {
        let query = query.into();
        if query != self.query {
            self.query = query;
            self.invalidate_matches();
        }
    }

    /// Ubah teks pengganti. Tidak membatalkan kecocokan.
    pub fn set_replacement(&mut self, replacement: impl Into<String>) {
        self.replacement = replacement.into();
    }

    /// Balik saklar peka huruf besar/kecil; kembalikan nilai barunya.
    pub fn toggle_case_sensitive(&mut self) -> bool {
        self.case_sensitive = !self.case_sensitive;
        self.invalidate_matches();
        self.case_sensitive
    }

    /// Balik saklar mode regex; kembalikan nilai barunya.
    pub fn toggle_regex(&mut self) -> bool {
        self.use_regex = !self.use_regex;
        self.invalidate_matches();
        self.use_regex
    }

    /// Balik saklar kata utuh; kembalikan nilai barunya.
    pub fn toggle_whole_word(&mut self) -> bool {
        self.whole_word = !self.whole_word;
        self.invalidate_matches();
        self.whole_word
    }

    /// Cari kueri harfiah di dalam `text` dan kembalikan jumlah
    /// kecocokan. Kecocokan tidak tumpang tindih dan pilihan aktif
    /// pindah ke kecocokan pertama.
    ///
    /// Pada mode regex pencarian tidak dilakukan: daftar dikosongkan,
    /// [`FindReplaceBar::last_error`] diisi, dan nol dikembalikan,
    /// karena hasil regex harus diserahkan aplikasi lewat
    /// [`FindReplaceBar::set_matches`].
    pub fn search(&mut self, text: &str) -> usize {
        self.search_from(text, 0)
    }

    /// Seperti [`FindReplaceBar::search`], tetapi pilihan aktif pindah
    /// ke kecocokan pertama pada atau sesudah offset byte `from_byte`,
    /// melingkar ke kecocokan pertama bila tidak ada.
    pub fn search_from(&mut self, text: &str, from_byte: usize) -> usize {
        if self.use_regex {
            self.matches.clear();
            self.current = None;
            self.last_error = Some(
                "Mode regex memerlukan mesin regex aplikasi; serahkan hasil lewat set_matches."
                    .to_string(),
            );
            return 0;
        }
        self.last_error = None;
        self.matches =
            find_literal_matches(text, &self.query, self.case_sensitive, self.whole_word);
        self.current = if self.matches.is_empty() {
            None
        } else {
            Some(
                self.matches
                    .iter()
                    .position(|found| found.start >= from_byte)
                    .unwrap_or(0),
            )
        };
        self.matches.len()
    }

    /// Serahkan daftar kecocokan dari mesin pencari aplikasi, mis. hasil
    /// regex. Daftar diurutkan, rentang terbalik dibuang, duplikat
    /// persis disatukan, dan `current` dijepit ke dalam daftar.
    pub fn set_matches(&mut self, matches: Vec<FindMatch>, current: Option<usize>) {
        let mut matches: Vec<FindMatch> = matches
            .into_iter()
            .filter(|found| found.end >= found.start)
            .collect();
        matches.sort_by_key(|found| (found.start, found.end));
        matches.dedup();
        self.matches = matches;
        self.current = if self.matches.is_empty() {
            None
        } else {
            Some(current.unwrap_or(0).min(self.matches.len() - 1))
        };
        self.last_error = None;
    }

    /// Seluruh kecocokan saat ini, terurut menurut posisi.
    pub fn matches(&self) -> &[FindMatch] {
        &self.matches
    }

    /// Jumlah kecocokan saat ini.
    pub fn match_count(&self) -> usize {
        self.matches.len()
    }

    /// Posisi kecocokan aktif di dalam daftar, berbasis nol.
    pub fn current_index(&self) -> Option<usize> {
        self.current
    }

    /// Kecocokan aktif saat ini, bila ada.
    pub fn current_match(&self) -> Option<FindMatch> {
        self.current
            .and_then(|index| self.matches.get(index).copied())
    }

    /// Label penghitung untuk ditampilkan, mis. `3/10` atau `0/0`.
    pub fn counter_label(&self) -> String {
        match self.current {
            Some(index) => format!("{}/{}", index + 1, self.matches.len()),
            None => format!("0/{}", self.matches.len()),
        }
    }

    /// Pindah ke kecocokan berikutnya, melingkar ke awal setelah yang
    /// terakhir. Mengembalikan kecocokan aktif baru.
    pub fn next_match(&mut self) -> Option<FindMatch> {
        let count = self.matches.len();
        if count == 0 {
            self.current = None;
            return None;
        }
        self.current = Some(match self.current {
            Some(index) => (index + 1) % count,
            None => 0,
        });
        self.current_match()
    }

    /// Pindah ke kecocokan sebelumnya, melingkar ke akhir sebelum yang
    /// pertama. Mengembalikan kecocokan aktif baru.
    pub fn previous_match(&mut self) -> Option<FindMatch> {
        let count = self.matches.len();
        if count == 0 {
            self.current = None;
            return None;
        }
        self.current = Some(match self.current {
            Some(0) | None => count - 1,
            Some(index) => index - 1,
        });
        self.current_match()
    }

    /// Jadikan kecocokan ke-`index` aktif, mis. dari klik penanda.
    ///
    /// Mengembalikan `false` bila indeks di luar daftar.
    pub fn go_to(&mut self, index: usize) -> bool {
        if index < self.matches.len() {
            self.current = Some(index);
            true
        } else {
            false
        }
    }

    /// Ganti kecocokan aktif di dalam `text` dengan teks pengganti.
    ///
    /// Mengembalikan teks baru beserta jumlah penggantian (selalu satu)
    /// atau `None` bila tidak ada kecocokan aktif yang sah di dalam
    /// `text`. Sesudah penggantian, pencarian harfiah dijalankan ulang
    /// pada teks baru dan pilihan aktif pindah ke kecocokan berikutnya
    /// sesudah teks sisipan; pada mode regex daftar kecocokan
    /// dikosongkan menunggu hasil baru dari aplikasi.
    pub fn replace_current(&mut self, text: &str) -> Option<(String, usize)> {
        let found = self.current_match()?;
        if !is_valid_range(text, found) {
            return None;
        }
        let mut new_text = String::with_capacity(text.len() + self.replacement.len());
        new_text.push_str(&text[..found.start]);
        new_text.push_str(&self.replacement);
        new_text.push_str(&text[found.end..]);
        let after_insert = found.start + self.replacement.len();
        if self.use_regex {
            self.matches.clear();
            self.current = None;
        } else {
            self.search_from(&new_text, after_insert);
        }
        Some((new_text, 1))
    }

    /// Ganti semua kecocokan di dalam `text` dengan teks pengganti.
    ///
    /// Mengembalikan teks baru beserta jumlah penggantian yang benar-
    /// benar dilakukan. Pada mode harfiah pencarian dijalankan lebih
    /// dulu pada `text` agar daftar kecocokan selalu segar, dan sekali
    /// lagi pada teks hasil agar kecocokan baru (mis. bila teks
    /// pengganti mengandung kueri) ikut terhitung untuk navigasi
    /// berikutnya, tanpa ikut diganti pada putaran ini. Pada mode regex
    /// dipakai daftar dari [`FindReplaceBar::set_matches`], lalu daftar
    /// dikosongkan. Rentang yang tidak sah atau tumpang tindih dengan
    /// penggantian sebelumnya dilewati dan tidak terhitung.
    pub fn replace_all(&mut self, text: &str) -> (String, usize) {
        if !self.use_regex {
            self.search(text);
        }
        if self.matches.is_empty() {
            return (text.to_string(), 0);
        }
        let mut new_text = String::with_capacity(text.len());
        let mut cursor = 0;
        let mut replaced = 0;
        for &found in &self.matches {
            if found.start < cursor || !is_valid_range(text, found) {
                continue;
            }
            new_text.push_str(&text[cursor..found.start]);
            new_text.push_str(&self.replacement);
            cursor = found.end;
            replaced += 1;
        }
        new_text.push_str(&text[cursor..]);
        if self.use_regex {
            self.matches.clear();
            self.current = None;
        } else {
            self.search(&new_text);
        }
        (new_text, replaced)
    }

    fn invalidate_matches(&mut self) {
        self.matches.clear();
        self.current = None;
        self.last_error = None;
    }
}

fn is_valid_range(text: &str, found: FindMatch) -> bool {
    found.start <= found.end
        && found.end <= text.len()
        && text.is_char_boundary(found.start)
        && text.is_char_boundary(found.end)
}

fn is_word_char(character: char) -> bool {
    character.is_alphanumeric() || character == '_'
}

fn has_word_boundaries(text: &str, start: usize, end: usize) -> bool {
    let before_ok = text[..start]
        .chars()
        .next_back()
        .is_none_or(|character| !is_word_char(character));
    let after_ok = text[end..]
        .chars()
        .next()
        .is_none_or(|character| !is_word_char(character));
    before_ok && after_ok
}

fn find_literal_matches(
    text: &str,
    query: &str,
    case_sensitive: bool,
    whole_word: bool,
) -> Vec<FindMatch> {
    if query.is_empty() || text.is_empty() {
        return Vec::new();
    }
    if case_sensitive {
        let mut matches = Vec::new();
        let mut search_from = 0;
        while let Some(relative) = text[search_from..].find(query) {
            let start = search_from + relative;
            let end = start + query.len();
            if !whole_word || has_word_boundaries(text, start, end) {
                matches.push(FindMatch { start, end });
                search_from = end;
            } else {
                let step = text[start..].chars().next().map_or(1, char::len_utf8);
                search_from = start + step;
            }
        }
        return matches;
    }
    if text.is_ascii() && query.is_ascii() {
        let haystack = text.as_bytes();
        let needle = query.as_bytes();
        let mut matches = Vec::new();
        let mut start = 0;
        while start + needle.len() <= haystack.len() {
            if haystack[start..start + needle.len()].eq_ignore_ascii_case(needle) {
                let end = start + needle.len();
                let before_ok =
                    !whole_word || start == 0 || !is_word_char(haystack[start - 1] as char);
                let after_ok =
                    !whole_word || end >= haystack.len() || !is_word_char(haystack[end] as char);
                if before_ok && after_ok {
                    matches.push(FindMatch { start, end });
                    start = end;
                    continue;
                }
            }
            start += 1;
        }
        return matches;
    }
    // Streaming case-insensitive Unicode tanpa mengalokasikan seluruh dokumen.
    let query_lower: Vec<char> = query.chars().flat_map(char::to_lowercase).collect();
    if query_lower.is_empty() {
        return Vec::new();
    }
    let mut matches = Vec::new();
    let mut start = 0;
    while start < text.len() {
        let mut iter = text[start..].char_indices();
        let mut qi = 0;
        let mut end = start;
        let mut matched = true;
        while qi < query_lower.len() {
            let Some((relative, character)) = iter.next() else {
                matched = false;
                break;
            };
            let ch_end = start + relative + character.len_utf8();
            if character.is_ascii() {
                if character.to_ascii_lowercase() != query_lower[qi] {
                    matched = false;
                    break;
                }
                qi += 1;
                end = ch_end;
            } else {
                for lower in character.to_lowercase() {
                    if qi >= query_lower.len() || lower != query_lower[qi] {
                        matched = false;
                        break;
                    }
                    qi += 1;
                }
                if !matched {
                    break;
                }
                end = ch_end;
            }
        }
        if matched && (!whole_word || has_word_boundaries(text, start, end)) {
            matches.push(FindMatch { start, end });
            start = end;
            continue;
        }
        let step = text[start..].chars().next().map_or(1, char::len_utf8);
        start += step;
    }
    matches
}

/// Satu scope untuk sticky scroll: kepala scope/fungsi yang
/// menempel di atas viewport saat isinya digulir.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StickyScope {
    /// Baris kepala scope, berbasis nol.
    pub start_line: usize,
    /// Baris terakhir isi scope, berbasis nol.
    pub end_line: usize,
    /// Kedalaman sarang scope (0 terluar), untuk jorokan tampilan.
    pub depth: usize,
    /// Label kepala scope yang ditampilkan.
    pub label: String,
}

impl StickyScope {
    /// Scope dari baris `start_line` sampai `end_line` berlabel
    /// `label`, kedalaman nol.
    pub fn new(start_line: usize, end_line: usize, label: impl Into<String>) -> Self {
        Self {
            start_line,
            end_line,
            depth: 0,
            label: label.into(),
        }
    }

    /// Menetapkan kedalaman sarang scope ini.
    pub fn with_depth(mut self, depth: usize) -> Self {
        self.depth = depth;
        self
    }
}

/// Memilih kepala scope yang menempel untuk viewport yang dimulai
/// di baris `scroll_line`: kepalanya sudah tergulir keluar di atas
/// tetapi isinya masih mengisi viewport. Terurut terluar ke
/// terdalam; melebihi `max_headers`, yang terdalam dipertahankan.
pub fn sticky_headers(
    scopes: &[StickyScope],
    scroll_line: usize,
    max_headers: usize,
) -> Vec<StickyScope> {
    if max_headers == 0 || scroll_line == 0 {
        return Vec::new();
    }
    let mut headers: Vec<StickyScope> = scopes
        .iter()
        .filter(|scope| scope.start_line < scroll_line && scroll_line <= scope.end_line)
        .cloned()
        .collect();
    headers.sort_by_key(|scope| (scope.depth, scope.start_line));
    if headers.len() > max_headers {
        headers.drain(..headers.len() - max_headers);
    }
    headers
}

/// Deretan kepala scope menempel (sticky scroll) siap gambar.
/// Klik satu kepala melaporkan `Selected("StickyScroll", baris)`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct StickyScroll {
    /// Kepala yang sedang menempel, terluar ke terdalam.
    pub headers: Vec<StickyScope>,
}

impl StickyScroll {
    /// Sticky scroll kosong.
    pub fn new() -> Self {
        Self::default()
    }

    /// Memperbarui kepala menempel dari scope dokumen dan baris
    /// gulir saat ini.
    pub fn update(&mut self, scopes: &[StickyScope], scroll_line: usize, max_headers: usize) {
        self.headers = sticky_headers(scopes, scroll_line, max_headers);
    }

    /// Benar bila tidak ada kepala yang menempel.
    pub fn is_empty(&self) -> bool {
        self.headers.is_empty()
    }
}

/// Bilah status editor: posisi kursor, bahasa, dan ringkasan lain
/// di kaki chrome.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditorStatusBar {
    /// Baris kursor, berbasis nol (ditampilkan berbasis satu).
    pub line: usize,
    /// Kolom kursor, berbasis nol (ditampilkan berbasis satu).
    pub column: usize,
    /// Nama bahasa dokumen aktif, mis. "Rust".
    pub language: String,
    /// Jumlah kursor/selection aktif; ditampilkan bila lebih dari 1.
    pub selection_count: usize,
    /// Ringkasan diagnostik, mis. "✕ 2  ⚠ 1", bila ada.
    pub diagnostics: Option<String>,
    /// Teks tambahan di ujung kanan, mis. encoding atau akhir baris.
    pub extra: Option<String>,
}

impl Default for EditorStatusBar {
    fn default() -> Self {
        Self::new(0, 0, "Teks Polos")
    }
}

impl EditorStatusBar {
    /// Bilah status pada posisi dan bahasa tersebut.
    pub fn new(line: usize, column: usize, language: impl Into<String>) -> Self {
        Self {
            line,
            column,
            language: language.into(),
            selection_count: 1,
            diagnostics: None,
            extra: None,
        }
    }

    /// Label posisi kursor untuk ditampilkan, berbasis satu.
    pub fn position_label(&self) -> String {
        format!("Baris {}, Kolom {}", self.line + 1, self.column + 1)
    }
}

/// Chrome editor siap pakai (opsional): merangkai tab bar berkas,
/// breadcrumb simbol, bilah cari/ganti terpadu, area editor host,
/// dan bilah status posisi kursor/bahasa menjadi satu kolom.
///
/// Chrome ini murni perangkai komponen yang sudah ada
/// ([`TabBar`], [`Breadcrumb`], [`FindReplaceBar`]); area editornya
/// sendiri dipasok host sebagai element (mis. `CodeEditor` dari
/// crate editor) sehingga host lama yang tidak memakainya tidak
/// berubah sama sekali. Peristiwa komponen diteruskan apa adanya
/// sebagai [`ComponentEvent`] (tab: `Selected("TabBar", i)`,
/// breadcrumb: `Selected("breadcrumb", i)`, cari/ganti:
/// `FindReplaceBar:*`), dipetakan ke pesan host lewat
/// [`EditorChrome::view`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditorChrome {
    /// Tab bar berkas terbuka.
    pub tabs: TabBar,
    /// Breadcrumb jalur/simbol dokumen aktif.
    pub breadcrumb: Breadcrumb,
    /// Bilah cari/ganti terpadu; tertutup berarti tidak digambar.
    pub find: FindReplaceBar,
    /// Bilah status di kaki chrome.
    pub status: EditorStatusBar,
    /// Tampilkan tab bar.
    pub show_tabs: bool,
    /// Tampilkan breadcrumb.
    pub show_breadcrumb: bool,
    /// Tampilkan bilah status.
    pub show_status: bool,
}

impl Default for EditorChrome {
    fn default() -> Self {
        Self::new(
            TabBar::default(),
            Breadcrumb::default(),
            EditorStatusBar::default(),
        )
    }
}

impl EditorChrome {
    /// Chrome dari tab bar, breadcrumb, dan bilah status; bilah
    /// cari/ganti mulai tertutup.
    pub fn new(tabs: TabBar, breadcrumb: Breadcrumb, status: EditorStatusBar) -> Self {
        Self {
            tabs,
            breadcrumb,
            find: FindReplaceBar::new(),
            status,
            show_tabs: true,
            show_breadcrumb: true,
            show_status: true,
        }
    }

    /// Memasang bilah cari/ganti yang sudah diatur host.
    pub fn with_find(mut self, find: FindReplaceBar) -> Self {
        self.find = find;
        self
    }

    /// Menampilkan/menyembunyikan tab bar.
    pub fn show_tabs(mut self, show: bool) -> Self {
        self.show_tabs = show;
        self
    }

    /// Menampilkan/menyembunyikan breadcrumb.
    pub fn show_breadcrumb(mut self, show: bool) -> Self {
        self.show_breadcrumb = show;
        self
    }

    /// Menampilkan/menyembunyikan bilah status.
    pub fn show_status(mut self, show: bool) -> Self {
        self.show_status = show;
        self
    }

    /// Memperbarui posisi kursor dan bahasa pada bilah status,
    /// mis. sesudah setiap peristiwa editor host.
    pub fn set_cursor(&mut self, line: usize, column: usize, language: impl Into<String>) {
        self.status.line = line;
        self.status.column = column;
        self.status.language = language.into();
    }
}

// ---------------------------------------------------------------------------
// Keyboard permukaan editor: aplikasi meneruskan tombol ke
// komponen yang sedang fokus; `true` berarti tombol ditangani.
// ---------------------------------------------------------------------------

impl Gutter {
    /// Panah atas/bawah memindah baris kursor, PageUp/PageDown
    /// sepuluh baris, Home/End ke awal/akhir dokumen.
    pub fn handle_key(&mut self, key: Key) -> bool {
        if self.total_lines == 0 {
            return false;
        }
        let last = self.total_lines - 1;
        let current = self.current_line.unwrap_or(0).min(last);
        let next = match key {
            Key::Down => current.saturating_add(1).min(last),
            Key::Up => current.saturating_sub(1),
            Key::PageDown => current.saturating_add(10).min(last),
            Key::PageUp => current.saturating_sub(10),
            Key::Home => 0,
            Key::End => last,
            _ => return false,
        };
        self.set_current_line(Some(next));
        true
    }
}

impl Minimap {
    /// Panah atas/bawah menggulir viewport sehalaman kecil,
    /// PageUp/PageDown seviewport, Home/End ke ujung dokumen.
    pub fn handle_key(&mut self, key: Key) -> bool {
        if self.total_lines == 0 {
            return false;
        }
        let page = self.viewport_lines.max(1);
        let step = (page / 4).max(1);
        let max_start = self.total_lines.saturating_sub(page);
        let start = self.viewport_start.min(max_start);
        let next = match key {
            Key::Down => start.saturating_add(step).min(max_start),
            Key::Up => start.saturating_sub(step),
            Key::PageDown => start.saturating_add(page).min(max_start),
            Key::PageUp => start.saturating_sub(page),
            Key::Home => 0,
            Key::End => max_start,
            _ => return false,
        };
        self.set_viewport(next, page);
        true
    }
}

impl CompletionPopup {
    /// Panah atas/bawah memilih saran, Enter menerima saran
    /// terpilih (popup tertutup), Escape menutup tanpa menerima.
    /// Tertutup menolak semua tombol.
    pub fn handle_key(&mut self, key: Key) -> bool {
        if !self.is_open() {
            return false;
        }
        match key {
            Key::Down => self.select_next().is_some(),
            Key::Up => self.select_previous().is_some(),
            Key::Enter => self.accept().is_some(),
            Key::Escape => {
                self.close();
                true
            }
            _ => false,
        }
    }
}

impl HoverPopup {
    /// Escape menyembunyikan hover yang tampil.
    pub fn handle_key(&mut self, key: Key) -> bool {
        if key != Key::Escape || !self.is_open() {
            return false;
        }
        self.hide();
        true
    }
}

impl FindReplaceBar {
    /// Enter ke temuan berikutnya, panah atas/bawah temuan
    /// sebelumnya/berikutnya, Escape menutup bilah. Tertutup
    /// menolak semua tombol.
    pub fn handle_key(&mut self, key: Key) -> bool {
        if !self.is_open() {
            return false;
        }
        match key {
            Key::Enter | Key::Down => {
                self.next_match();
                true
            }
            Key::Up => {
                self.previous_match();
                true
            }
            Key::Escape => {
                self.close();
                true
            }
            _ => false,
        }
    }
}

impl EditorChrome {
    /// Escape menutup bilah cari yang terbuka; selain itu tombol
    /// diteruskan ke bilah cari (bila terbuka) atau tab bar.
    pub fn handle_key(&mut self, key: Key) -> bool {
        if self.find.is_open() {
            return self.find.handle_key(key);
        }
        self.tabs.handle_key(key)
    }
}

// ---------------------------------------------------------------------------
// Tampilan iced native
// ---------------------------------------------------------------------------

/// Tinggi satu baris gutter dalam piksel logis.
/// Baris gutter terbanyak yang digambar sekaligus; sisanya diringkas,
/// karena gutter normalnya hanya setinggi viewport editor.
const GUTTER_MAX_ROWS: usize = 500;

/// Simbol teks tingkat diagnostik.
fn severity_glyph(severity: Severity) -> &'static str {
    match severity {
        Severity::Error => "✕",
        Severity::Warning => "⚠",
        Severity::Info => "ℹ",
        Severity::Hint => "◆",
    }
}

/// Warna tingkat diagnostik pada tema.
fn severity_color(severity: Severity, theme: &Theme) -> Color {
    match severity {
        Severity::Hint => theme.line_number,
        _ => severity.tone().color(theme),
    }
}

/// Tombol kecil lama: tinggi 24, padding-x 8, radius 5, semibold
/// 11.5px; aktif aksen lembut berbingkai aksen teks aksen, lain
/// `raised` berbingkai teks foreground.
fn chip_button<'a>(
    label: &str,
    active: bool,
    theme: &Theme,
    event: ComponentEvent,
) -> Element<'a, ComponentEvent> {
    let (background, foreground, border) = if active {
        (accent_bg(theme), theme.accent, theme.accent)
    } else {
        (raised(theme), theme.foreground, theme.border)
    };
    let theme = theme.clone();
    let context = render_context();
    button(
        text(label.to_string())
            .size(context_font_size(11.5))
            .font(iced::Font {
                weight: iced::font::Weight::Semibold,
                ..iced::Font::DEFAULT
            })
            .color(iced_color(context_text_color(foreground))),
    )
    .padding([0.0, 8.0])
    .height(24.0)
    .on_press(event)
    .style(move |_, status| button::Style {
        background: Some(Background::Color(iced_color(match status {
            button::Status::Hovered | button::Status::Pressed if !active => hover(&theme),
            _ => background,
        }))),
        text_color: iced_color(context_text_color_for(
            context,
            foreground,
            match status {
                button::Status::Hovered => ComponentState::Hover,
                button::Status::Pressed => ComponentState::Pressed,
                button::Status::Disabled => ComponentState::Disabled,
                button::Status::Active => ComponentState::Enabled,
            },
        )),
        border: Border {
            color: iced_color(border),
            width: 1.0,
            radius: 5.0.into(),
        },
        shadow: Shadow::default(),
        snap: false,
    })
    .into()
}

/// Gaya masukan teks bertema Hutan.
fn input_style(theme: &Theme) -> impl Fn(&iced::Theme, text_input::Status) -> text_input::Style {
    let background = iced_color(theme.background);
    let border = iced_color(theme.border);
    let accent = iced_color(theme.accent);
    let foreground = iced_color(context_text_color(theme.foreground));
    let placeholder = iced_color(theme.line_number);
    let selection = iced_color(theme.selection);
    move |_, status| text_input::Style {
        background: Background::Color(background),
        border: Border {
            color: if matches!(status, text_input::Status::Focused { .. }) {
                accent
            } else {
                border
            },
            width: 1.0,
            radius: 6.0.into(),
        },
        icon: placeholder,
        placeholder,
        value: foreground,
        selection,
    }
}

impl Gutter {
    /// Gambar gutter: lebar mengikuti [`Gutter::width_px`], padding-y 6
    /// radius 7 latar gutter berbingkai; kolom kiri ke kanan sesuai
    /// model: penanda Git, titik diagnostik 6px, nomor baris rata kanan
    /// dengan font mono tema (bila ditampilkan), lalu penanda lipatan.
    /// Bila jumlah baris melebihi `GUTTER_MAX_ROWS` (500), indikator sisa
    /// baris ditampilkan di bawah. Klik baris melaporkan
    /// `Selected("Gutter", baris)`.
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        let mono = crate::fonts::mono_font(theme);
        let gutter_width = self.width_px(8.5, 18.0);
        let shown = self.total_lines.min(GUTTER_MAX_ROWS);
        let mut rows: Vec<Element<'_, ComponentEvent>> = (0..shown)
            .map(|line| {
                let current = self.current_line == Some(line);
                let git_marker = self.git_marker(line);
                let git_glyph = git_marker.map_or(" ", GitMarker::symbol);
                let git_color = git_marker
                    .map(|marker| marker.tone().color(theme))
                    .unwrap_or(theme.gutter_background);
                let dot_color = self
                    .diagnostic(line)
                    .map(|severity| severity_color(severity, theme));
                let number_color = if current {
                    theme.line_number_active
                } else {
                    theme.line_number
                };
                let fold = self.fold_marker(line).map_or(" ", FoldMarker::symbol);
                let theme_row = theme.clone();
                let mut cells: Vec<Element<'_, ComponentEvent>> = vec![
                    container(
                        text(git_glyph)
                            .size(context_font_size(11.5))
                            .font(mono)
                            .color(if git_marker.is_some() {
                                iced_color(context_text_color(git_color))
                            } else {
                                iced::Color::TRANSPARENT
                            }),
                    )
                    .width(Length::Fixed(8.0))
                    .align_x(alignment::Horizontal::Center)
                    .into(),
                    container(space().width(6.0).height(6.0))
                        .width(6.0)
                        .height(6.0)
                        .style(move |_| container::Style {
                            text_color: None,
                            background: dot_color.map(|color| Background::Color(iced_color(color))),
                            border: Border {
                                color: dot_color.map_or(iced::Color::TRANSPARENT, iced_color),
                                width: 0.0,
                                radius: 3.0.into(),
                            },
                            shadow: Shadow::default(),
                            snap: false,
                        })
                        .into(),
                ];
                if self.show_line_numbers {
                    cells.push(
                        text(self.padded_line_number_label(line).unwrap_or_default())
                            .size(context_font_size(11.5))
                            .font(mono)
                            .color(iced_color(context_text_color(number_color)))
                            .into(),
                    );
                }
                cells.push(themed_text(fold, 11.0, muted(theme)));
                button(
                    row(cells)
                        .spacing(6)
                        .align_y(alignment::Vertical::Center)
                        .width(Length::Fill),
                )
                .padding([2.0, 8.0])
                .width(Length::Fill)
                .on_press(ComponentEvent::Selected("Gutter".to_string(), line))
                .style(move |_, status| button::Style {
                    background: Some(Background::Color(iced_color(
                        if current || matches!(status, button::Status::Hovered) {
                            theme_row.current_line
                        } else {
                            theme_row.gutter_background
                        },
                    ))),
                    text_color: iced_color(theme_row.foreground),
                    border: Border::default(),
                    shadow: Shadow::default(),
                    snap: false,
                })
                .into()
            })
            .collect();
        if self.total_lines > shown {
            rows.push(
                container(muted_text(
                    format!("… +{}", self.total_lines - shown),
                    10.5,
                    theme,
                ))
                .width(Length::Fill)
                .padding([2.0, 8.0])
                .into(),
            );
        }
        let theme = theme.clone();
        container(column(rows).spacing(0))
            .width(Length::Fixed(gutter_width))
            .padding([6.0, 0.0])
            .style(move |_| container::Style {
                text_color: Some(iced_color(theme.foreground)),
                background: Some(Background::Color(iced_color(theme.gutter_background))),
                border: Border {
                    color: iced_color(theme.border),
                    width: 1.0,
                    radius: 7.0.into(),
                },
                shadow: Shadow::default(),
                snap: false,
            })
            .into()
    }
}

/// Program canvas minimap: segmen token tekstur dan persegi viewport.
struct MinimapProgram {
    rows: usize,
    total_lines: usize,
    viewport: Option<MinimapViewport>,
    background: iced::Color,
    viewport_border: iced::Color,
    texture: Option<Arc<MinimapTexture>>,
}

struct MinimapSignature {
    rows: usize,
    total_lines: usize,
    viewport: Option<MinimapViewport>,
    texture: Option<Weak<MinimapTexture>>,
    texture_version: u64,
    texture_lines: usize,
    texture_max_column: usize,
    bounds_bits: (u32, u32),
    background: [u32; 4],
    viewport_border: [u32; 4],
}

impl PartialEq for MinimapSignature {
    fn eq(&self, other: &Self) -> bool {
        let same_texture = match (&self.texture, &other.texture) {
            (None, None) => true,
            (Some(a), Some(b)) => match (a.upgrade(), b.upgrade()) {
                (Some(a), Some(b)) => Arc::ptr_eq(&a, &b),
                _ => false,
            },
            _ => false,
        };
        self.rows == other.rows
            && self.total_lines == other.total_lines
            && self.viewport == other.viewport
            && same_texture
            && self.texture_version == other.texture_version
            && self.texture_lines == other.texture_lines
            && self.texture_max_column == other.texture_max_column
            && self.bounds_bits == other.bounds_bits
            && self.background == other.background
            && self.viewport_border == other.viewport_border
    }
}

impl Eq for MinimapSignature {}

struct MinimapCanvasState {
    cache: canvas::Cache,
    last_signature: std::cell::RefCell<Option<MinimapSignature>>,
}

impl Default for MinimapCanvasState {
    fn default() -> Self {
        Self {
            cache: canvas::Cache::new(),
            last_signature: std::cell::RefCell::new(None),
        }
    }
}

fn color_bits(color: iced::Color) -> [u32; 4] {
    [
        color.r.to_bits(),
        color.g.to_bits(),
        color.b.to_bits(),
        color.a.to_bits(),
    ]
}

impl MinimapProgram {
    fn signature(&self, size: Size) -> MinimapSignature {
        let (texture, texture_version, texture_lines, texture_max_column) = match &self.texture {
            Some(tex) => (
                Some(Arc::downgrade(tex)),
                tex.buffer_version(),
                tex.total_lines(),
                tex.max_column(),
            ),
            None => (None, 0, 0, 0),
        };
        MinimapSignature {
            rows: self.rows,
            total_lines: self.total_lines,
            viewport: self.viewport,
            texture,
            texture_version,
            texture_lines,
            texture_max_column,
            bounds_bits: (size.width.to_bits(), size.height.to_bits()),
            background: color_bits(self.background),
            viewport_border: color_bits(self.viewport_border),
        }
    }
}

impl canvas::Program<ComponentEvent> for MinimapProgram {
    type State = MinimapCanvasState;

    fn update(
        &self,
        _state: &mut Self::State,
        event: &canvas::Event,
        bounds: iced::Rectangle,
        cursor: iced::mouse::Cursor,
    ) -> Option<canvas::Action<ComponentEvent>> {
        if let canvas::Event::Mouse(iced::mouse::Event::ButtonPressed(iced::mouse::Button::Left)) =
            event
        {
            let position = cursor.position_in(bounds)?;
            // Baris minimap berjarak 7px mulai padding 6, dijepit ke baris efektif.
            let fraction = if self.rows > 0 {
                let max_row = self.rows.saturating_sub(1) as f32;
                let row = ((position.y - 6.0) / 7.0).floor().clamp(0.0, max_row);
                (row / self.rows as f32).clamp(0.0, 1.0)
            } else {
                0.0
            };
            return Some(
                canvas::Action::publish(ComponentEvent::ValueChanged(
                    "Minimap".to_string(),
                    fraction,
                ))
                .and_capture(),
            );
        }
        None
    }

    fn draw(
        &self,
        state: &Self::State,
        renderer: &iced::Renderer,
        _theme: &iced::Theme,
        bounds: iced::Rectangle,
        _cursor: iced::mouse::Cursor,
    ) -> Vec<Geometry> {
        let signature = self.signature(bounds.size());
        if state.last_signature.borrow().as_ref() != Some(&signature) {
            state.cache.clear();
            *state.last_signature.borrow_mut() = Some(signature);
        }
        let geometry = state.cache.draw(renderer, bounds.size(), |frame| {
            frame.fill_rectangle(Point::ORIGIN, bounds.size(), self.background);
            // Tekstur asli: segmen token berwarna diskalakan ke baris
            // minimap; baris minimap yang mewakili banyak baris dokumen
            // menggambar contoh baris-barisnya bertumpuk (maks 8).
            // Tanpa tekstur tidak ada batang karangan yang digambar.
            if let Some(texture) = &self.texture {
                let total = self.total_lines.max(1);
                let rows = self.rows.max(1);
                let scale = 52.0 / texture.max_column().max(40) as f32;
                let mut drawn = 0_usize;
                for row_index in 0..self.rows {
                    let line_start = mul_div_usize(row_index, total, rows);
                    let line_end = mul_div_usize(row_index.saturating_add(1), total, rows)
                        .max(line_start.saturating_add(1))
                        .min(total);
                    let represented = line_end.saturating_sub(line_start).max(1);
                    let stride = represented.div_ceil(8).max(1);
                    let mut line = line_start;
                    while line < line_end && drawn < 6000 {
                        for token in texture.line_tokens(line) {
                            let x = 6.0 + token.start_column as f32 * scale;
                            if x >= 62.0 {
                                continue;
                            }
                            let width =
                                ((token.end_column - token.start_column) as f32 * scale).max(1.0);
                            frame.fill_rectangle(
                                Point::new(x, 6.0 + row_index as f32 * 7.0),
                                Size::new(width.min(62.0 - x), 4.0),
                                iced::Color {
                                    a: 0.8,
                                    ..iced_color(token.color)
                                },
                            );
                            drawn += 1;
                        }
                        line = line.saturating_add(stride);
                    }
                }
            }
            if let Some(viewport) = self.viewport {
                let max_row = self.rows.saturating_sub(1);
                let start_row = viewport.start_row.min(max_row);
                let end_row = viewport
                    .end_row
                    .min(self.rows)
                    .max(start_row.saturating_add(1));
                let rect_height = ((end_row.saturating_sub(start_row)) as f32 * 7.0)
                    .max(14.0)
                    .min((bounds.height - 1.0).max(1.0));
                let max_top = (bounds.height - rect_height - 0.5).max(0.5);
                let top = (6.0 + start_row as f32 * 7.0).clamp(0.5, max_top);
                frame.stroke_rectangle(
                    Point::new(2.5, top),
                    Size::new(59.0, (rect_height - 1.0).max(1.0)),
                    Stroke::default()
                        .with_color(self.viewport_border)
                        .with_width(1.0),
                );
            }
        });
        vec![geometry]
    }

    fn mouse_interaction(
        &self,
        _state: &Self::State,
        bounds: iced::Rectangle,
        cursor: iced::mouse::Cursor,
    ) -> iced::mouse::Interaction {
        if cursor.position_over(bounds).is_some() {
            iced::mouse::Interaction::Pointer
        } else {
            iced::mouse::Interaction::default()
        }
    }
}

impl Minimap {
    /// Gambar minimap: kotak lebar 64 radius 7 latar gutter
    /// berbingkai, segmen token tekstur asli setinggi 4 berjarak 3,
    /// persegi viewport hanya berbingkai aksen. Klik melaporkan
    /// `ValueChanged("Minimap", pecahan baris)`.
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        let rows = self.effective_rows();
        let height = 12.0 + rows as f32 * 7.0 - 3.0;
        let program = MinimapProgram {
            rows,
            total_lines: self.total_lines,
            viewport: self.viewport_rect(),
            background: iced_color(theme.gutter_background),
            viewport_border: iced_color(theme.accent),
            texture: self.texture.clone(),
        };
        let theme = theme.clone();
        container(
            Canvas::new(program)
                .width(Length::Fixed(64.0))
                .height(Length::Fixed(height.max(24.0))),
        )
        .style(move |_| container::Style {
            text_color: Some(iced_color(theme.foreground)),
            background: Some(Background::Color(iced_color(theme.gutter_background))),
            border: Border {
                color: iced_color(theme.border),
                width: 1.0,
                radius: 7.0.into(),
            },
            shadow: Shadow::default(),
            snap: false,
        })
        .into()
    }
}

impl DiagnosticSummary {
    /// Gambar ringkasan sebagai deretan lencana ikon + hitungan per
    /// tingkat yang tidak nol; bersih berarti satu lencana centang.
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        if self.total() == 0 {
            return row(vec![
                themed_text("✓", 13.0, theme.syntax.string),
                muted_text("Tidak ada diagnostik", 12.0, theme),
            ])
            .spacing(6)
            .align_y(alignment::Vertical::Center)
            .into();
        }
        let counts = [
            (Severity::Error, self.errors),
            (Severity::Warning, self.warnings),
            (Severity::Info, self.infos),
            (Severity::Hint, self.hints),
        ];
        let chips: Vec<Element<'_, ComponentEvent>> = counts
            .into_iter()
            .filter(|(_, count)| *count > 0)
            .map(|(severity, count)| {
                let background = iced_color(raised(theme));
                let border = iced_color(theme.border);
                container(
                    row(vec![
                        themed_text(
                            severity_glyph(severity),
                            11.0,
                            severity_color(severity, theme),
                        ),
                        themed_text(count.to_string(), 11.0, severity_color(severity, theme)),
                    ])
                    .spacing(4)
                    .align_y(alignment::Vertical::Center),
                )
                .padding([2.0, 8.0])
                .style(move |_| container::Style {
                    text_color: None,
                    background: Some(Background::Color(background)),
                    border: Border {
                        color: border,
                        width: 1.0,
                        radius: 999.0.into(),
                    },
                    shadow: Shadow::default(),
                    snap: false,
                })
                .into()
            })
            .collect();
        row(chips).spacing(8).into()
    }
}

impl InlineDiagnostics {
    /// Gambar diagnostik lama: kotak `raised` padding 9x6 radius 6
    /// batang kiri 2px warna tingkat, glif 11.5px, teks tampilan
    /// redup 11.5px. Kosong: "✓ Tidak ada diagnostik" aksen 12px.
    /// Klik baris melaporkan `Selected("InlineDiagnostics", indeks)`.
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        if self.is_empty() {
            return themed_text("✓ Tidak ada diagnostik", 12.0, theme.accent);
        }
        const MAX_ROWS: usize = 100;
        let mut rows: Vec<Element<'_, ComponentEvent>> = self
            .items()
            .iter()
            .take(MAX_ROWS)
            .enumerate()
            .map(|(index, diagnostic)| {
                let color = severity_color(diagnostic.severity, theme);
                let theme_row = theme.clone();
                button(
                    row(vec![
                        container(space().width(2.0).height(Length::Fill))
                            .width(2.0)
                            .style(move |_| container::Style {
                                text_color: None,
                                background: Some(Background::Color(iced_color(color))),
                                border: Border::default(),
                                shadow: Shadow::default(),
                                snap: false,
                            })
                            .into(),
                        themed_text(severity_glyph(diagnostic.severity), 11.5, color),
                        themed_text(diagnostic.display_text(38), 11.5, muted(theme)),
                    ])
                    .spacing(6)
                    .align_y(alignment::Vertical::Center),
                )
                .width(Length::Fill)
                .padding([6.0, 9.0])
                .on_press(ComponentEvent::Selected(
                    "InlineDiagnostics".to_string(),
                    index,
                ))
                .style(move |_, status| button::Style {
                    background: Some(Background::Color(iced_color(match status {
                        button::Status::Hovered | button::Status::Pressed => hover(&theme_row),
                        _ => raised(&theme_row),
                    }))),
                    text_color: iced_color(theme_row.foreground),
                    border: Border {
                        color: iced_color(raised(&theme_row)),
                        width: 0.0,
                        radius: 6.0.into(),
                    },
                    shadow: Shadow::default(),
                    snap: false,
                })
                .into()
            })
            .collect();
        if self.count() > MAX_ROWS {
            rows.push(muted_text(
                format!("… {} diagnostik lagi", self.count() - MAX_ROWS),
                11.0,
                theme,
            ));
        }
        column(rows).spacing(8).width(Length::Fill).into()
    }
}

impl CompletionPopup {
    /// Gambar popup: panel padding 5 radius 9 `raised` berbingkai jarak 2;
    /// baris padding 11x5 radius 6 (terpilih aksen lembut, lain `raised`),
    /// lencana jenis penyelesaian, label mono tema 12.5px, detail pudar
    /// 10.5px di kanan, serta indikator sisa item bila terpotong jendela.
    /// Klik melaporkan `Selected("CompletionPopup", posisi)`. Tertutup kosong.
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        if !self.open {
            return space().width(0.0).height(0.0).into();
        }
        let mono = crate::fonts::mono_font(theme);
        let filtered = self.filtered_items();
        let selected = self.selected_index();
        // Jendela 12 baris di sekitar pilihan: daftar saran panjang
        // tidak meledak setinggi dokumen, pilihan selalu terlihat.
        const MAX_VISIBLE: usize = 12;
        let window_start = selected
            .map_or(0, |position| position.saturating_sub(MAX_VISIBLE / 2))
            .min(filtered.len().saturating_sub(MAX_VISIBLE));
        let mut rows: Vec<Element<'_, ComponentEvent>> = Vec::new();
        if filtered.is_empty() {
            rows.push(muted_text("Tidak ada saran", 12.0, theme));
        } else {
            let before = window_start;
            let after = filtered.len().saturating_sub(window_start + MAX_VISIBLE);
            if before > 0 {
                rows.push(
                    container(muted_text(
                        format!("↑ {before} saran sebelumnya"),
                        10.5,
                        theme,
                    ))
                    .padding([2.0, 11.0])
                    .into(),
                );
            }
            rows.extend(
                filtered
                    .iter()
                    .enumerate()
                    .skip(window_start)
                    .take(MAX_VISIBLE)
                    .map(|(position, item)| {
                        let label_color = if item.deprecated {
                            theme.line_number
                        } else {
                            theme.foreground
                        };
                        let theme_badge = theme.clone();
                        let kind_badge =
                            container(themed_text(item.kind.label(), 10.0, faint(theme)))
                                .padding([1.0, 5.0])
                                .style(move |_| container::Style {
                                    text_color: None,
                                    background: Some(Background::Color(iced_color(hover(
                                        &theme_badge,
                                    )))),
                                    border: Border {
                                        color: iced_color(theme_badge.border),
                                        width: 1.0,
                                        radius: 4.0.into(),
                                    },
                                    shadow: Shadow::default(),
                                    snap: false,
                                });
                        let mut parts: Vec<Element<'_, ComponentEvent>> = vec![
                            kind_badge.into(),
                            text(item.label.clone())
                                .size(context_font_size(12.5))
                                .font(mono)
                                .color(iced_color(context_text_color(label_color)))
                                .into(),
                        ];
                        parts.push(space().width(Length::Fill).into());
                        if let Some(detail) = &item.detail {
                            parts.push(themed_text(detail.clone(), 10.5, faint(theme)));
                        }
                        let is_selected = selected == Some(position);
                        let theme_row = theme.clone();
                        button(
                            row(parts)
                                .spacing(8)
                                .align_y(alignment::Vertical::Center)
                                .width(Length::Fill),
                        )
                        .width(Length::Fill)
                        .padding([5.0, 11.0])
                        .on_press(ComponentEvent::Selected(
                            "CompletionPopup".to_string(),
                            position,
                        ))
                        .style(move |_, status| button::Style {
                            background: Some(Background::Color(iced_color(if is_selected {
                                accent_bg(&theme_row)
                            } else if matches!(
                                status,
                                button::Status::Hovered | button::Status::Pressed
                            ) {
                                hover(&theme_row)
                            } else {
                                raised(&theme_row)
                            }))),
                            text_color: iced_color(theme_row.foreground),
                            border: Border {
                                color: iced_color(raised(&theme_row)),
                                width: 0.0,
                                radius: 6.0.into(),
                            },
                            shadow: Shadow::default(),
                            snap: false,
                        })
                        .into()
                    }),
            );
            if after > 0 {
                rows.push(
                    container(muted_text(format!("↓ {after} saran lagi"), 10.5, theme))
                        .padding([2.0, 11.0])
                        .into(),
                );
            }
        }
        let theme = theme.clone();
        container(column(rows).spacing(2).width(Length::Fill))
            .padding(5.0)
            .width(Length::Fill)
            .style(move |_| container::Style {
                text_color: Some(iced_color(theme.foreground)),
                background: Some(Background::Color(iced_color(raised(&theme)))),
                border: Border {
                    color: iced_color(theme.border),
                    width: 1.0,
                    radius: 9.0.into(),
                },
                shadow: Shadow::default(),
                snap: false,
            })
            .into()
    }
}

impl HoverPopup {
    /// Gambar hover lama: panel padding 12 radius 9 `raised`
    /// berbingkai, judul mono tema 12px biru fungsi, isi redup 12px.
    /// Tertutup/kosong berarti element kosong.
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        if !self.open || self.is_empty() {
            return space().width(0.0).height(0.0).into();
        }
        let mono = crate::fonts::mono_font(theme);
        let mut lines: Vec<Element<'_, ComponentEvent>> = Vec::new();
        if let Some(title) = &self.title {
            if !title.is_empty() {
                lines.push(
                    text(title.clone())
                        .size(context_font_size(12.0))
                        .font(mono)
                        .color(iced_color(context_text_color(theme.syntax.function)))
                        .into(),
                );
            }
        }
        lines.push(themed_text(self.body.clone(), 12.0, muted(theme)));
        let theme = theme.clone();
        container(column(lines).spacing(8).width(Length::Fill))
            .padding(12.0)
            .width(Length::Fill)
            .style(move |_| container::Style {
                text_color: Some(iced_color(theme.foreground)),
                background: Some(Background::Color(iced_color(raised(&theme)))),
                border: Border {
                    color: iced_color(theme.border),
                    width: 1.0,
                    radius: 9.0.into(),
                },
                shadow: Shadow::default(),
                snap: false,
            })
            .into()
    }
}

impl FindReplaceBar {
    /// Gambar bilah tanpa kartu: baris masukan mono tema 12px padding
    /// 9x6 radius 6 + penghitung pudar 11.5px + ↑/↓ + tombol tutup ×;
    /// baris pengganti dan Ganti/Semua; baris saklar Aa/ab/.*. Peristiwa
    /// sama seperti sebelumnya (`FindReplaceBar:query`, `FindReplaceBar:close`
    /// dst). Tertutup kosong.
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        if !self.open {
            return space().width(0.0).height(0.0).into();
        }
        let mono = crate::fonts::mono_font(theme);
        let pressed = |name: &str| ComponentEvent::Pressed(format!("FindReplaceBar:{name}"));
        let counter_color = if !self.query.is_empty() && self.match_count() == 0 {
            theme.syntax.error
        } else {
            faint(theme)
        };
        let query_input = text_input("Cari…", &self.query)
            .on_input(|value| {
                ComponentEvent::TextChanged("FindReplaceBar:query".to_string(), value)
            })
            .on_submit(ComponentEvent::Submitted(
                "FindReplaceBar:query".to_string(),
                self.query.clone(),
            ))
            .padding([6.0, 9.0])
            .size(context_font_size(12.0))
            .font(mono)
            .style(input_style(theme))
            .width(Length::Fill);
        let search_row = row(vec![
            query_input.into(),
            themed_text(self.counter_label(), 11.5, counter_color),
            chip_button("↑", false, theme, pressed("previous")),
            chip_button("↓", false, theme, pressed("next")),
            chip_button("×", false, theme, pressed("close")),
        ])
        .spacing(8)
        .align_y(alignment::Vertical::Center);
        let replacement_input = text_input("Ganti…", &self.replacement)
            .on_input(|value| {
                ComponentEvent::TextChanged("FindReplaceBar:replacement".to_string(), value)
            })
            .on_submit(ComponentEvent::Submitted(
                "FindReplaceBar:replacement".to_string(),
                self.replacement.clone(),
            ))
            .padding([6.0, 9.0])
            .size(context_font_size(12.0))
            .font(mono)
            .style(input_style(theme))
            .width(Length::Fill);
        let replace_row = row(vec![
            replacement_input.into(),
            chip_button("Ganti", false, theme, pressed("replace")),
            chip_button("Semua", false, theme, pressed("replace-all")),
        ])
        .spacing(8)
        .align_y(alignment::Vertical::Center);
        let toggle_row = row(vec![
            chip_button("Aa", self.case_sensitive, theme, pressed("toggle-case")),
            chip_button("ab", self.whole_word, theme, pressed("toggle-word")),
            chip_button(".*", self.use_regex, theme, pressed("toggle-regex")),
        ])
        .spacing(8)
        .align_y(alignment::Vertical::Center);
        let mut parts: Vec<Element<'_, ComponentEvent>> = vec![search_row.into()];
        if self.show_replace {
            parts.push(replace_row.into());
        }
        parts.push(toggle_row.into());
        if let Some(error) = &self.last_error {
            parts.push(themed_text(error.clone(), 11.0, theme.syntax.error));
        }
        column(parts).spacing(8).width(Length::Fill).into()
    }
}

impl StickyScroll {
    /// Gambar kepala menempel sebagai deretan baris latar baris
    /// saat ini berbingkai bawah, menjorok menurut kedalaman. Klik
    /// melaporkan `Selected("StickyScroll", baris kepala)`. Kosong
    /// berarti element kosong.
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        if self.headers.is_empty() {
            return space().width(0.0).height(0.0).into();
        }
        let mono = crate::fonts::mono_font(theme);
        let border_color = iced_color(theme.border);
        let rows: Vec<Element<'_, ComponentEvent>> = self
            .headers
            .iter()
            .map(|header| {
                let theme_row = theme.clone();
                let header_button = button(
                    row(vec![
                        muted_text((header.start_line + 1).to_string(), 11.0, theme),
                        text(header.label.clone())
                            .size(context_font_size(12.0))
                            .font(mono)
                            .color(iced_color(context_text_color(theme.foreground)))
                            .into(),
                    ])
                    .spacing(8)
                    .align_y(alignment::Vertical::Center),
                )
                .width(Length::Fill)
                .padding([3.0, 8.0 + header.depth as f32 * 16.0])
                .on_press(ComponentEvent::Selected(
                    "StickyScroll".to_string(),
                    header.start_line,
                ))
                .style(move |_, status| button::Style {
                    background: Some(Background::Color(iced_color(
                        if matches!(status, button::Status::Hovered | button::Status::Pressed) {
                            hover(&theme_row)
                        } else {
                            theme_row.current_line
                        },
                    ))),
                    text_color: iced_color(theme_row.foreground),
                    border: Border::default(),
                    shadow: Shadow::default(),
                    snap: false,
                });
                let bottom_border = container(space().width(Length::Fill).height(1.0))
                    .width(Length::Fill)
                    .height(1.0)
                    .style(move |_| container::Style {
                        background: Some(Background::Color(border_color)),
                        ..container::Style::default()
                    });
                column(vec![header_button.into(), bottom_border.into()])
                    .spacing(0)
                    .width(Length::Fill)
                    .into()
            })
            .collect();
        column(rows).spacing(0).width(Length::Fill).into()
    }
}

impl EditorStatusBar {
    /// Gambar bilah status: posisi kursor dan bahasa di kiri,
    /// diagnostik/selection/ekstra menyusul, latar `raised`
    /// berbingkai atas.
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        let mut parts: Vec<Element<'_, ComponentEvent>> = vec![
            themed_text(self.position_label(), 11.5, muted(theme)),
            themed_text(self.language.clone(), 11.5, muted(theme)),
        ];
        if self.selection_count > 1 {
            parts.push(themed_text(
                format!("{} kursor", self.selection_count),
                11.5,
                muted(theme),
            ));
        }
        if let Some(diagnostics) = &self.diagnostics {
            parts.push(themed_text(diagnostics.clone(), 11.5, muted(theme)));
        }
        parts.push(space().width(Length::Fill).into());
        if let Some(extra) = &self.extra {
            parts.push(themed_text(extra.clone(), 11.5, faint(theme)));
        }
        let border_color = iced_color(theme.border);
        let top_border = container(space().width(Length::Fill).height(1.0))
            .width(Length::Fill)
            .height(1.0)
            .style(move |_| container::Style {
                background: Some(Background::Color(border_color)),
                ..container::Style::default()
            });
        let theme = theme.clone();
        let body = container(
            row(parts)
                .spacing(14)
                .align_y(alignment::Vertical::Center)
                .width(Length::Fill),
        )
        .padding([4.0, 10.0])
        .width(Length::Fill)
        .style(move |_| container::Style {
            text_color: Some(iced_color(theme.foreground)),
            background: Some(Background::Color(iced_color(raised(&theme)))),
            border: Border::default(),
            shadow: Shadow::default(),
            snap: false,
        });
        column(vec![top_border.into(), body.into()])
            .spacing(0)
            .width(Length::Fill)
            .into()
    }
}

impl EditorChrome {
    /// Merangkai chrome mengelilingi element editor host: tab bar,
    /// breadcrumb, bilah cari/ganti (bila terbuka), editor, lalu
    /// bilah status. Peristiwa komponen dipetakan ke pesan host
    /// lewat `From<ComponentEvent>`; peristiwa editor host sendiri
    /// tidak disentuh.
    pub fn view<'a, Message>(
        &'a self,
        theme: &Theme,
        editor: Element<'a, Message>,
    ) -> Element<'a, Message>
    where
        Message: From<ComponentEvent> + Clone + 'a,
    {
        let mut parts: Vec<Element<'a, Message>> = Vec::new();
        if self.show_tabs && !self.tabs.tabs.is_empty() {
            parts.push(self.tabs.view(theme).map(Message::from));
        }
        if self.show_breadcrumb && !self.breadcrumb.items.is_empty() {
            parts.push(self.breadcrumb.view(theme).map(Message::from));
        }
        if self.find.is_open() {
            parts.push(self.find.view(theme).map(Message::from));
        }
        parts.push(editor);
        if self.show_status {
            parts.push(self.status.view(theme).map(Message::from));
        }
        column(parts)
            .spacing(6)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }

    /// Seperti [`EditorChrome::view`] untuk host yang pesannya
    /// memang [`ComponentEvent`].
    pub fn view_component<'a>(
        &'a self,
        theme: &Theme,
        editor: Element<'a, ComponentEvent>,
    ) -> Element<'a, ComponentEvent> {
        self.view(theme, editor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn severity_ordering_and_labels() {
        assert!(Severity::Error > Severity::Warning);
        assert!(Severity::Warning > Severity::Info);
        assert_eq!(Severity::Error.worst(Severity::Hint), Severity::Error);
        assert_eq!(Severity::Warning.label(), "Peringatan");
        assert_eq!(Severity::Error.tone(), Tone::Danger);
    }

    #[test]
    fn gutter_width_grows_with_digits() {
        assert_eq!(Gutter::new(0).digits(), 1);
        assert_eq!(Gutter::new(9).digits(), 1);
        assert_eq!(Gutter::new(10).digits(), 2);
        assert_eq!(Gutter::new(1000).digits(), 4);
        assert_eq!(Gutter::new(1000).width_chars(), 7);
        let mut gutter = Gutter::new(1000);
        gutter.show_line_numbers = false;
        assert_eq!(gutter.width_chars(), 3);
        assert_eq!(Gutter::new(99).width_px(8.0, 4.0), 5.0 * 8.0 + 8.0);
    }

    #[test]
    fn gutter_labels_absolute_relative_and_padded() {
        let mut gutter = Gutter::new(120);
        gutter.set_current_line(Some(9));
        assert_eq!(gutter.line_number_label(9).as_deref(), Some("10"));
        assert_eq!(gutter.padded_line_number_label(9).as_deref(), Some(" 10"));
        assert_eq!(gutter.line_number_label(120), None);
        gutter.relative_line_numbers = true;
        assert_eq!(gutter.line_number_label(9).as_deref(), Some("10"));
        assert_eq!(gutter.line_number_label(12).as_deref(), Some("3"));
        assert_eq!(gutter.line_number_label(0).as_deref(), Some("9"));
        gutter.show_line_numbers = false;
        assert_eq!(gutter.line_number_label(9), None);
    }

    #[test]
    fn gutter_markers_fold_diagnostic_git() {
        let mut gutter = Gutter::new(50);
        gutter.set_fold(4, Some(FoldMarker::Expanded));
        gutter.set_fold(9, Some(FoldMarker::Collapsed));
        assert_eq!(gutter.toggle_fold(4), Some(FoldMarker::Collapsed));
        assert_eq!(gutter.toggle_fold(5), None);
        assert_eq!(gutter.collapsed_count(), 2);

        gutter.raise_diagnostic(4, Severity::Warning);
        gutter.raise_diagnostic(4, Severity::Error);
        gutter.raise_diagnostic(4, Severity::Hint);
        assert_eq!(gutter.diagnostic(4), Some(Severity::Error));

        gutter.set_git(4, Some(GitMarker::Modified));
        gutter.set_git(6, Some(GitMarker::Added));
        gutter.set_git(7, Some(GitMarker::Deleted));
        assert_eq!(gutter.git_counts(), (1, 1, 1));
        assert_eq!(gutter.markers().len(), 4);

        gutter.set_git(6, None);
        assert_eq!(gutter.marker_for(6), None);
        gutter.set_total_lines(5);
        assert_eq!(gutter.markers().len(), 1);
        assert_eq!(
            gutter.marker_for(4).map(|marker| marker.display_number()),
            Some(5)
        );
    }

    #[test]
    fn minimap_scales_lines_to_rows() {
        let minimap = Minimap::new(1000, 50);
        assert_eq!(minimap.rows(), 50);
        assert_eq!(minimap.lines_per_row(), 20.0);
        assert_eq!(minimap.row_for_line(0), Some(0));
        assert_eq!(minimap.row_for_line(999), Some(49));
        assert_eq!(minimap.row_for_line(1000), None);
        assert_eq!(minimap.line_range_for_row(1), Some((20, 40)));
        assert_eq!(minimap.line_for_row(49), Some(980));
        assert_eq!(minimap.line_for_row(500), Some(980));

        let short = Minimap::new(10, 50);
        assert_eq!(short.rows(), 10);
        assert_eq!(short.row_for_line(9), Some(9));
        assert_eq!(short.line_for_row(9), Some(9));
        assert_eq!(Minimap::new(0, 50).line_for_row(0), None);
    }

    #[test]
    fn minimap_viewport_rect_and_click() {
        let mut minimap = Minimap::new(1000, 50);
        minimap.set_viewport(200, 100);
        let rect = minimap.viewport_rect().expect("viewport ada");
        assert_eq!((rect.start_row, rect.end_row), (10, 15));
        assert_eq!((rect.start_line, rect.end_line), (200, 300));
        assert_eq!(rect.height_rows(), 5);
        assert!(minimap.is_line_in_viewport(299));
        assert!(!minimap.is_line_in_viewport(300));
        assert_eq!(minimap.viewport_fraction(), (0.2, 0.3));

        assert_eq!(minimap.click_row(25), Some(500));
        assert_eq!(minimap.viewport_start, 450);
        assert_eq!(minimap.line_for_y(26.0 * 4.0, 4.0), Some(520));
        assert_eq!(minimap.line_for_y(10.0, 0.0), None);

        minimap.set_viewport(990, 100);
        assert_eq!(minimap.viewport_end(), 1000);
        assert_eq!(minimap.center_on_line(999), 900);
    }

    #[test]
    fn diagnostics_per_line_severity_and_truncation() {
        let mut diagnostics = InlineDiagnostics::new();
        diagnostics.add(Diagnostic::new(
            3,
            Severity::Warning,
            "variabel tak terpakai",
        ));
        diagnostics.add(
            Diagnostic::new(3, Severity::Error, "tipe tidak cocok sama sekali di sini")
                .with_source("pemeriksa")
                .with_column(8),
        );
        diagnostics.add(Diagnostic::new(
            7,
            Severity::Hint,
            "pertimbangkan konstanta",
        ));
        assert_eq!(diagnostics.severity_for_line(3), Some(Severity::Error));
        assert_eq!(diagnostics.severity_for_line(4), None);
        assert_eq!(diagnostics.for_line(3)[0].severity, Severity::Error);
        assert_eq!(diagnostics.affected_lines(), vec![3, 7]);
        let summary = diagnostics.summary();
        assert_eq!((summary.errors, summary.warnings, summary.hints), (1, 1, 1));
        assert!(summary.has_errors());
        assert_eq!(diagnostics.worst_severity(), Some(Severity::Error));

        let display = diagnostics.display_for_line(3, 20).expect("ada tampilan");
        assert_eq!(display.chars().count(), 20);
        assert!(display.ends_with('…'));
        assert_eq!(truncate_chars("héllo wörld", 5), "héll…");
        assert_eq!(truncate_chars("abc", 0), "");
        assert_eq!(truncate_chars("abc", 1), "…");
        assert_eq!(truncate_chars("abc", 3), "abc");

        diagnostics.prune(7);
        assert_eq!(diagnostics.count(), 2);
        assert_eq!(diagnostics.remove_for_line(3), 2);
        assert!(diagnostics.is_empty());
    }

    #[test]
    fn completion_filter_ranking_and_navigation() {
        let mut popup = CompletionPopup::new(vec![
            CompletionItem::new("println!", CompletionKind::Function),
            CompletionItem::new("print", CompletionKind::Function),
            CompletionItem::new("sprint", CompletionKind::Variable),
            CompletionItem::new("push", CompletionKind::Method),
        ]);
        popup.open_with("pri");
        assert!(popup.is_open());
        let labels: Vec<&str> = popup
            .filtered_items()
            .iter()
            .map(|item| item.label.as_str())
            .collect();
        assert_eq!(labels, vec!["println!", "print", "sprint"]);
        assert_eq!(
            popup.selected_item().map(|item| item.label.as_str()),
            Some("println!")
        );
        assert_eq!(popup.select_next(), Some(1));
        assert_eq!(popup.select_next(), Some(2));
        assert_eq!(popup.select_next(), Some(0));
        assert_eq!(popup.select_previous(), Some(2));
        assert!(popup.select_index(1));
        assert!(!popup.select_index(3));

        popup.set_query("PRINT");
        assert_eq!(popup.visible_count(), 3);
        popup.set_query("tidakada");
        assert!(popup.is_empty());
        assert_eq!(popup.select_next(), None);
        assert_eq!(popup.accept(), None);
        assert!(popup.is_open());
    }

    #[test]
    fn completion_accept_closes_and_returns_insert_text() {
        let mut popup = CompletionPopup::new(vec![
            CompletionItem::new("fn", CompletionKind::Snippet)
                .with_insert_text("fn nama() {\n}")
                .with_detail("kerangka fungsi"),
            CompletionItem::new("for", CompletionKind::Keyword).deprecated(),
        ]);
        popup.open_with("f");
        popup.select_next();
        assert!(popup.selected_item().expect("terpilih").deprecated);
        popup.select_previous();
        assert_eq!(
            popup.accept_insert_text().as_deref(),
            Some("fn nama() {\n}")
        );
        assert!(!popup.is_open());
    }

    #[test]
    fn hover_placement_flips_when_space_runs_out() {
        let mut hover =
            HoverPopup::new("baris satu\nbaris dua yang cukup panjang").with_title("fungsi contoh");
        hover.show(5, 2);
        assert!(hover.is_open());
        assert_eq!(hover.placement_for_lines(0, 40, 6), PopupPlacement::Below);
        hover.show(38, 2);
        assert_eq!(hover.placement_for_lines(0, 40, 6), PopupPlacement::Above);
        hover.show(10, 2);
        assert_eq!(hover.placement_for_lines(0, 40, 30), PopupPlacement::Below);

        let below = hover.position_px(100.0, 16.0, 80.0, 400.0);
        assert_eq!(below.placement, PopupPlacement::Below);
        assert_eq!(below.y_px, 116.0);
        let above = hover.position_px(360.0, 16.0, 80.0, 400.0);
        assert_eq!(above.placement, PopupPlacement::Above);
        assert_eq!(above.y_px, 280.0);

        assert_eq!(hover.display_lines(1, 10), vec!["baris satu".to_string()]);
        assert!(!hover.is_empty());
        hover.hide();
        assert!(!hover.is_open());
    }

    #[test]
    fn find_counts_and_wraps_navigation() {
        let mut bar = FindReplaceBar::new();
        bar.open(false);
        assert!(bar.is_open());
        bar.set_query("sawit");
        assert_eq!(bar.search("Sawit dan sawit dan SAWIT"), 3);
        assert_eq!(bar.counter_label(), "1/3");
        assert_eq!(bar.current_match(), Some(FindMatch { start: 0, end: 5 }));
        assert_eq!(bar.next_match().map(|found| found.start), Some(10));
        assert_eq!(bar.next_match().map(|found| found.start), Some(20));
        assert_eq!(bar.next_match().map(|found| found.start), Some(0));
        assert_eq!(bar.previous_match().map(|found| found.start), Some(20));
        assert_eq!(bar.counter_label(), "3/3");
        assert!(bar.go_to(1));
        assert!(!bar.go_to(3));

        assert!(bar.toggle_case_sensitive());
        assert_eq!(bar.match_count(), 0);
        assert_eq!(bar.search("Sawit dan sawit dan SAWIT"), 1);
        bar.set_query("");
        assert_eq!(bar.search("apa pun"), 0);
        assert_eq!(bar.counter_label(), "0/0");
        assert_eq!(bar.next_match(), None);
    }

    #[test]
    fn find_whole_word_and_non_overlapping() {
        let mut bar = FindReplaceBar::new();
        bar.set_query("aa");
        assert_eq!(bar.search("aaaa"), 2);
        bar.set_query("sawit");
        bar.toggle_whole_word();
        assert_eq!(bar.search("sawit sawitan bersawit sawit."), 2);
    }

    #[test]
    fn replace_current_and_all_counting() {
        let mut bar = FindReplaceBar::new();
        bar.open(true);
        bar.set_query("sawit");
        bar.set_replacement("hutan");
        assert_eq!(bar.search("sawit sawit sawit"), 3);
        let (text, replaced) = bar.replace_current("sawit sawit sawit").expect("terganti");
        assert_eq!((text.as_str(), replaced), ("hutan sawit sawit", 1));
        assert_eq!(bar.match_count(), 2);
        assert_eq!(bar.current_index(), Some(0));

        let (text, replaced) = bar.replace_all(&text);
        assert_eq!((text.as_str(), replaced), ("hutan hutan hutan", 2));
        assert_eq!(bar.match_count(), 0);

        bar.set_query("hutan");
        bar.set_replacement("hutan rimba");
        let (text, replaced) = bar.replace_all(&text);
        assert_eq!(replaced, 3);
        assert_eq!(text, "hutan rimba hutan rimba hutan rimba");
        assert_eq!(bar.match_count(), 3);
    }

    #[test]
    fn regex_mode_is_state_for_adapter_matches() {
        let mut bar = FindReplaceBar::new();
        bar.set_query(r"\d+");
        assert!(bar.toggle_regex());
        assert_eq!(bar.search("a1 b22"), 0);
        assert!(bar.last_error.is_some());

        bar.set_replacement("#");
        bar.set_matches(
            vec![
                FindMatch { start: 4, end: 6 },
                FindMatch { start: 1, end: 2 },
                FindMatch { start: 1, end: 2 },
            ],
            Some(9),
        );
        assert_eq!(bar.match_count(), 2);
        assert_eq!(bar.counter_label(), "2/2");
        assert!(bar.last_error.is_none());
        let (text, replaced) = bar.replace_all("a1 b22");
        assert_eq!((text.as_str(), replaced), ("a# b#", 2));
        assert_eq!(bar.match_count(), 0);
    }
    #[test]
    fn minimap_texture_dan_cache_invalidasi_versi() {
        use std::cell::Cell;
        let token = |line, start, end| MinimapToken {
            line,
            start_column: start,
            end_column: end,
            color: Color::rgb(255, 0, 0),
        };
        let texture = MinimapTexture::build(
            3,
            7,
            [
                token(0, 0, 2),
                token(0, 3, 7),
                token(2, 2, 5),
                token(9, 0, 1),
            ],
        );
        assert_eq!(texture.line_tokens(0).len(), 2);
        assert!(texture.line_tokens(1).is_empty());
        assert_eq!(texture.max_column(), 7);
        assert!(texture.is_current(7, 3));
        assert!(!texture.is_current(8, 3));

        let builds = Cell::new(0);
        let mut cache = MinimapTextureCache::new();
        let build = |version: u64| {
            builds.set(builds.get() + 1);
            MinimapTexture::build(3, version, [token(0, 0, 2)])
        };
        let first = cache.get_or_build(1, 3, || build(1));
        let again = cache.get_or_build(1, 3, || build(1));
        assert_eq!(builds.get(), 1);
        assert!(Arc::ptr_eq(&first, &again));
        // Versi buffer berubah: tekstur lama dibuang.
        let next = cache.get_or_build(2, 3, || build(2));
        assert_eq!(builds.get(), 2);
        assert_eq!(next.buffer_version(), 2);
        cache.invalidate();
        assert!(!cache.is_valid(2, 3));

        let minimap = Minimap::new(3, 10).with_texture(next);
        assert_eq!(minimap.texture().unwrap().buffer_version(), 2);
    }

    #[test]
    fn sticky_scroll_memilih_kepala_yang_benar() {
        let scopes = vec![
            StickyScope::new(0, 8, "impl Mesin {"),
            StickyScope::new(1, 4, "fn jalan() {").with_depth(1),
            StickyScope::new(2, 3, "if siap {").with_depth(2),
            StickyScope::new(5, 7, "fn berhenti() {").with_depth(1),
        ];
        assert!(sticky_headers(&scopes, 0, 4).is_empty());
        let headers = sticky_headers(&scopes, 3, 4);
        let labels: Vec<&str> = headers.iter().map(|header| header.label.as_str()).collect();
        assert_eq!(labels, vec!["impl Mesin {", "fn jalan() {", "if siap {"]);
        assert_eq!(sticky_headers(&scopes, 3, 1)[0].label, "if siap {");
        let headers = sticky_headers(&scopes, 6, 4);
        let labels: Vec<&str> = headers.iter().map(|header| header.label.as_str()).collect();
        assert_eq!(labels, vec!["impl Mesin {", "fn berhenti() {"]);
        let mut sticky = StickyScroll::new();
        sticky.update(&scopes, 3, 4);
        assert_eq!(sticky.headers.len(), 3);
        sticky.update(&scopes, 0, 4);
        assert!(sticky.is_empty());
    }

    #[test]
    fn editor_chrome_status_dan_kursor() {
        let mut chrome = EditorChrome::default();
        chrome.set_cursor(4, 9, "Rust");
        assert_eq!(chrome.status.position_label(), "Baris 5, Kolom 10");
        assert_eq!(chrome.status.language, "Rust");
        assert!(!chrome.find.is_open());
        chrome.find.open(true);
        assert!(chrome.find.is_open() && chrome.find.show_replace);
    }

    #[test]
    fn gutter_view_git_marker_dan_overflow_500() {
        let theme = Theme::hutan_malam();
        let mut gutter = Gutter::new(GUTTER_MAX_ROWS + 25);
        gutter.set_current_line(Some(0));
        gutter.set_git(0, Some(GitMarker::Added));
        gutter.set_git(1, Some(GitMarker::Modified));
        gutter.set_git(2, Some(GitMarker::Deleted));
        gutter.set_diagnostic(1, Some(Severity::Warning));
        gutter.set_fold(0, Some(FoldMarker::Expanded));
        assert_eq!(gutter.git_counts(), (1, 1, 1));
        assert!(gutter.width_px(8.5, 18.0) > 0.0);
        assert!(gutter.total_lines > GUTTER_MAX_ROWS);
        let _ = gutter.view(&theme);
    }

    #[test]
    fn minimap_clamp_200_dan_overflow_aman() {
        let theme = Theme::hutan_malam();
        let mut minimap = Minimap::new(1000, 500);
        minimap.set_viewport(950, 100);
        assert_eq!(minimap.effective_rows(), MINIMAP_MAX_ROWS);
        let rect = minimap.viewport_rect().expect("viewport ada");
        assert!(rect.end_row <= MINIMAP_MAX_ROWS);
        assert!(rect.start_row < rect.end_row);
        let _ = minimap.view(&theme);

        // Nilai sangat besar tidak boleh panic/overflow pada aritmetika u128.
        let huge = Minimap::new(usize::MAX / 2, 1000);
        assert_eq!(huge.effective_rows(), MINIMAP_MAX_ROWS);
        assert!(huge.row_for_line(usize::MAX / 4).is_some());
        assert!(huge.line_range_for_row(500).is_some());
    }

    #[test]
    fn find_literal_ascii_unicode_dan_case_insensitive() {
        let mut bar = FindReplaceBar::new();
        // ASCII case-insensitive & whole word.
        bar.set_query("foo");
        assert_eq!(bar.search("Foo bar FOO baz foo_1"), 3);
        bar.toggle_whole_word();
        assert_eq!(bar.search("Foo bar FOO baz foo_1"), 2);
        bar.toggle_whole_word();

        // Non-ASCII case-insensitive streaming (tanpa alokasi Vec dokumen).
        bar.set_query("café");
        assert_eq!(bar.search("CAFÉ dan café serta Café"), 3);
        assert_eq!(bar.current_match(), Some(FindMatch { start: 0, end: 5 }));

        // Case-sensitive UTF-8.
        bar.toggle_case_sensitive();
        assert_eq!(bar.search("CAFÉ dan café serta Café"), 1);
        assert_eq!(bar.current_match(), Some(FindMatch { start: 10, end: 15 }));

        // Non-ASCII expanding lowercase (İ -> i\u{307}) tidak false-match 'i'.
        bar.toggle_case_sensitive();
        bar.set_query("i");
        assert_eq!(bar.search("İ i"), 1);
        assert_eq!(bar.current_match(), Some(FindMatch { start: 3, end: 4 }));
    }
}
