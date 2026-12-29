//! Tekstur minimap asli dari token highlight.
//!
//! Minimap lama menggambar batang deterministik yang tidak ada
//! hubungannya dengan isi dokumen. Modul ini membangun tekstur
//! sungguhan: setiap baris dokumen menjadi deretan segmen berwarna
//! menurut span highlight yang menutupinya (teks tanpa span memakai
//! warna foreground), dengan celah di tempat spasi. Widget
//! menggambar segmen itu diskalakan ke lebar minimap, sehingga
//! bentuk kode — indentasi, string panjang, komentar, blok kosong —
//! terbaca dari minimapnya.
//!
//! Tekstur dibangun sekali per versi buffer dan disimpan di
//! [`MinimapCache`]; versi buffer yang berubah membatalkannya.

use nyawit_editor_highlight::HighlightSpan;
use nyawit_editor_theme::Color;

use crate::wrap::char_cells;

/// Satu segmen berwarna pada satu baris minimap, dalam sel kolom
/// visual baris buffernya.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MinimapSegment {
    /// Kolom visual awal segmen, inklusif.
    pub start_column: usize,
    /// Kolom visual akhir segmen, eksklusif.
    pub end_column: usize,
    /// Warna token segmen ini.
    pub color: Color,
}

/// Tekstur minimap satu versi dokumen: segmen per baris buffer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MinimapTexture {
    buffer_version: u64,
    text_len: usize,
    max_column: usize,
    lines: Vec<Vec<MinimapSegment>>,
}

impl MinimapTexture {
    /// Membangun tekstur dari teks dan span highlight-nya.
    ///
    /// `resolve_color` menentukan warna akhir satu span (override
    /// capture/tema adalah urusan pemanggil, persis
    /// [`crate::EditorState::span_color`]); karakter bukan spasi di
    /// luar span mana pun memakai `foreground`.
    pub fn build(
        text: &str,
        buffer_version: u64,
        highlights: &[HighlightSpan],
        foreground: Color,
        resolve_color: impl Fn(&HighlightSpan) -> Color,
    ) -> Self {
        // Urutan span dari pemanggil tidak dijamin; algoritma sapu
        // di bawah mengandaikan terurut menurut awalnya. Span yang
        // tidak terurut dulu menghasilkan warna yang salah diam-diam.
        let mut highlights: Vec<&HighlightSpan> = highlights.iter().collect();
        highlights.sort_by_key(|span| (span.range.start, span.range.end));
        let highlights = highlights.as_slice();
        let mut lines: Vec<Vec<MinimapSegment>> = Vec::new();
        let mut max_column = 0_usize;
        let mut span_index = 0_usize;
        let mut line_start = 0_usize;
        loop {
            let line_end = text[line_start..]
                .find('\n')
                .map_or(text.len(), |index| line_start + index);
            let mut content_end = line_end;
            if content_end > line_start && text.as_bytes()[content_end - 1] == b'\r' {
                content_end -= 1;
            }
            while span_index < highlights.len() && highlights[span_index].range.end <= line_start {
                span_index += 1;
            }
            let mut line_span = span_index;
            let mut segments: Vec<MinimapSegment> = Vec::new();
            let mut column = 0_usize;
            let mut open: Option<MinimapSegment> = None;
            for (index, ch) in text[line_start..content_end].char_indices() {
                let offset = line_start + index;
                let cells = char_cells(ch);
                if ch == ' ' || ch == '\t' || ch == '\r' {
                    if let Some(segment) = open.take() {
                        segments.push(segment);
                    }
                    column += cells;
                    continue;
                }
                while line_span < highlights.len() && highlights[line_span].range.end <= offset {
                    line_span += 1;
                }
                let color = highlights[line_span..]
                    .iter()
                    .take_while(|span| span.range.start <= offset)
                    .find(|span| offset < span.range.end)
                    .map_or(foreground, |span| resolve_color(span));
                match open {
                    Some(mut segment) if segment.color == color && segment.end_column == column => {
                        segment.end_column = segment.end_column.max(column + cells);
                        open = Some(segment);
                    }
                    _ => {
                        if let Some(segment) = open.take() {
                            segments.push(segment);
                        }
                        open = Some(MinimapSegment {
                            start_column: column,
                            end_column: column + cells.max(1),
                            color,
                        });
                    }
                }
                column += cells;
            }
            if let Some(segment) = open.take() {
                segments.push(segment);
            }
            max_column = max_column.max(column);
            lines.push(segments);
            if line_end >= text.len() {
                break;
            }
            line_start = line_end + 1;
        }
        Self {
            buffer_version,
            text_len: text.len(),
            max_column,
            lines,
        }
    }

    /// Versi buffer tekstur ini dibangun.
    pub const fn buffer_version(&self) -> u64 {
        self.buffer_version
    }

    /// Panjang teks (byte) tekstur ini dibangun.
    pub const fn text_len(&self) -> usize {
        self.text_len
    }

    /// Jumlah baris buffer dalam tekstur.
    pub fn line_count(&self) -> usize {
        self.lines.len()
    }

    /// Kolom visual terlebar di dokumen, untuk skala mendatar.
    pub const fn max_column(&self) -> usize {
        self.max_column
    }

    /// Segmen satu baris buffer; kosong untuk baris kosong/di luar
    /// dokumen.
    pub fn line_segments(&self, line: usize) -> &[MinimapSegment] {
        self.lines.get(line).map_or(&[], Vec::as_slice)
    }

    /// Semua baris segmen, terurut menurut baris buffer.
    pub fn lines(&self) -> &[Vec<MinimapSegment>] {
        &self.lines
    }

    /// Apakah tekstur ini masih cocok untuk versi buffer dan
    /// panjang teks tersebut.
    pub const fn is_current(&self, buffer_version: u64, text_len: usize) -> bool {
        self.buffer_version == buffer_version && self.text_len == text_len
    }
}

/// Cache tekstur minimap per versi buffer.
///
/// Tekstur hanya dibangun ulang bila versi buffer (atau panjang
/// teksnya, untuk dokumen baru yang versinya mulai lagi dari nol)
/// berubah; pemanggil menyerahkan pembangunan lewat closure agar
/// cache tidak perlu tahu cara highlight dihitung.
#[derive(Debug, Clone, Default)]
pub struct MinimapCache {
    texture: Option<MinimapTexture>,
}

impl MinimapCache {
    /// Cache kosong.
    pub fn new() -> Self {
        Self::default()
    }

    /// Tekstur tersimpan, bila ada.
    pub fn texture(&self) -> Option<&MinimapTexture> {
        self.texture.as_ref()
    }

    /// Apakah cache memuat tekstur untuk versi dan panjang ini.
    pub fn is_valid(&self, buffer_version: u64, text_len: usize) -> bool {
        self.texture
            .as_ref()
            .is_some_and(|texture| texture.is_current(buffer_version, text_len))
    }

    /// Mengambil tekstur untuk versi ini, membangunnya lewat
    /// `build` hanya bila cache basi.
    pub fn get_or_build(
        &mut self,
        buffer_version: u64,
        text_len: usize,
        build: impl FnOnce() -> MinimapTexture,
    ) -> &MinimapTexture {
        if !self.is_valid(buffer_version, text_len) {
            self.texture = Some(build());
        }
        self.texture.as_ref().expect("tekstur baru saja dibangun")
    }

    /// Membuang tekstur tersimpan, mis. sesudah tema atau bahasa
    /// berganti padahal teksnya sama.
    pub fn invalidate(&mut self) {
        self.texture = None;
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use nyawit_editor_highlight::TokenKind;

    use super::*;

    fn texture(text: &str, version: u64) -> MinimapTexture {
        let highlights = vec![
            HighlightSpan::new(0..2, TokenKind::Keyword),
            HighlightSpan::new(3..7, TokenKind::String),
        ];
        MinimapTexture::build(
            text,
            version,
            &highlights,
            Color::rgb(200, 200, 200),
            |span| match span.kind {
                TokenKind::Keyword => Color::rgb(255, 0, 0),
                TokenKind::String => Color::rgb(0, 255, 0),
                _ => Color::rgb(0, 0, 255),
            },
        )
    }

    #[test]
    fn segmen_mengikuti_token_dan_celah_spasi() {
        let texture = texture("fn \"hi\" x\n\n  y", 1);
        let first = texture.line_segments(0);
        assert_eq!(first.len(), 3);
        assert_eq!(
            (first[0].start_column, first[0].end_column, first[0].color),
            (0, 2, Color::rgb(255, 0, 0))
        );
        assert_eq!(
            (first[1].start_column, first[1].end_column, first[1].color),
            (3, 7, Color::rgb(0, 255, 0))
        );
        // Di luar span: foreground.
        assert_eq!(first[2].color, Color::rgb(200, 200, 200));
        assert!(texture.line_segments(1).is_empty());
        // Indentasi terbaca sebagai awal segmen yang menjorok.
        assert_eq!(texture.line_segments(2)[0].start_column, 2);
        assert_eq!(texture.line_count(), 3);
    }

    #[test]
    fn span_tidak_terurut_tetap_benar() {
        let highlights = vec![
            HighlightSpan::new(3..7, TokenKind::String),
            HighlightSpan::new(0..2, TokenKind::Keyword),
        ];
        let texture = MinimapTexture::build(
            "fn \"hi\"",
            1,
            &highlights,
            Color::rgb(200, 200, 200),
            |span| match span.kind {
                TokenKind::Keyword => Color::rgb(255, 0, 0),
                TokenKind::String => Color::rgb(0, 255, 0),
                _ => Color::rgb(0, 0, 255),
            },
        );
        let first = texture.line_segments(0);
        assert_eq!(first[0].color, Color::rgb(255, 0, 0));
        assert_eq!(first[1].color, Color::rgb(0, 255, 0));
    }

    #[test]
    fn karakter_lebar_memakan_dua_kolom() {
        let texture =
            MinimapTexture::build("あa", 0, &[], Color::rgb(1, 2, 3), |_| Color::rgb(0, 0, 0));
        let segments = texture.line_segments(0);
        assert_eq!(segments.len(), 1);
        assert_eq!(segments[0].end_column, 3);
        assert_eq!(texture.max_column(), 3);
    }

    #[test]
    fn cache_dibangun_sekali_per_versi_buffer() {
        let builds = Cell::new(0);
        let mut cache = MinimapCache::new();
        let build = |version: u64| {
            builds.set(builds.get() + 1);
            texture("fn main() {}", version)
        };
        cache.get_or_build(1, 12, || build(1));
        cache.get_or_build(1, 12, || build(1));
        assert_eq!(builds.get(), 1);
        assert!(cache.is_valid(1, 12));
        // Versi berubah: tekstur lama tidak dipakai lagi.
        cache.get_or_build(2, 12, || build(2));
        assert_eq!(builds.get(), 2);
        assert_eq!(cache.texture().unwrap().buffer_version(), 2);
        // Dokumen baru versinya nol lagi, tetapi panjangnya beda.
        assert!(!cache.is_valid(0, 99));
        cache.invalidate();
        assert!(cache.texture().is_none());
        cache.get_or_build(2, 12, || build(2));
        assert_eq!(builds.get(), 3);
    }
}
