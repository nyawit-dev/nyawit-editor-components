//! Soft-wrap: peta baris visual di atas buffer.
//!
//! Satu baris buffer yang panjang dapat menempati beberapa baris
//! visual (baris layar) tanpa mengubah teks: pemutusan hanya terjadi
//! pada tampilan, persis perilaku `soft_wrap` editor acuan yang
//! didokumentasikan publik (mode mati, selebar editor, atau selebar
//! panjang baris pilihan). [`VisualLineMap`] adalah hasil pemetaan
//! itu: setiap baris visual menunjuk rentang byte satu baris buffer,
//! rentang-rentang itu membagi habis baris buffernya tanpa celah,
//! dan semua pemetaan kursor/seleksi/navigasi vertikal berjalan di
//! atas peta ini, bukan di atas baris buffer mentah.
//!
//! Lebar diukur dalam sel grid monospace yang sama dengan widget:
//! tab empat sel, karakter lebar (CJK, emoji) dua sel, tanda gabung
//! dan kontrol nol sel. Pemutusan mengutamakan batas kata (sesudah
//! spasi atau tanda hubung); kata yang lebih panjang dari lebar
//! putus dipotong keras di batas sel, tidak pernah di tengah
//! karakter lebar dan tidak pernah memisahkan tanda gabung dari
//! karakter dasarnya. Baris lanjutan menjorok mengikuti indentasi
//! baris buffernya (hanging indent), dibatasi agar ruang isi tetap
//! tersisa.

use std::ops::Range;

/// Mode soft-wrap editor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum SoftWrap {
    /// Tanpa wrap: satu baris buffer adalah satu baris visual,
    /// gulir mendatar menjangkau sisanya. Bawaan, perilaku lama.
    #[default]
    None,
    /// Putus selebar area teks editor saat ini. Lebar selnya
    /// dipasok widget/host lewat [`SoftWrap::wrap_column`].
    EditorWidth,
    /// Putus pada panjang baris pilihan (dalam sel), berapa pun
    /// lebar editornya.
    PreferredLineLength(usize),
}

impl SoftWrap {
    /// Apakah wrap aktif pada mode ini.
    pub const fn is_enabled(&self) -> bool {
        !matches!(self, SoftWrap::None)
    }

    /// Kolom putus (dalam sel) untuk mode ini, bila diketahui.
    ///
    /// `editor_columns` adalah lebar area teks dalam sel; hanya
    /// dipakai [`SoftWrap::EditorWidth`]. Mengembalikan `None` bila
    /// wrap mati atau lebar editor belum diketahui, yang berarti
    /// pemanggil memperlakukan dokumen tanpa wrap untuk sementara.
    pub fn wrap_column(&self, editor_columns: Option<usize>) -> Option<usize> {
        match self {
            SoftWrap::None => None,
            SoftWrap::EditorWidth => editor_columns.map(|columns| columns.max(1)),
            SoftWrap::PreferredLineLength(length) => Some((*length).max(1)),
        }
    }
}

/// Sel visual satu karakter: tab selalu 4 sel seperti panel lama,
/// karakter lebar (CJK, emoji) 2 sel, sisanya 1 sel.
pub fn char_cells(ch: char) -> usize {
    match ch {
        '\t' => 4,
        ch if is_zero_width(ch) => 0,
        ch if is_wide(ch) => 2,
        _ => 1,
    }
}

/// Karakter yang tidak memakan sel grid sendiri: tanda gabung
/// (combining marks), pemilih variasi, penggabung lebar-nol, dan
/// kontrol. Tanpa ini, teks seperti "e\u{301}" atau emoji berurutan
/// ZWJ menggeser kolom kursor/seleksi dari glif yang digambar.
pub fn is_zero_width(ch: char) -> bool {
    matches!(ch as u32,
        0x00..=0x1F
        | 0x7F..=0x9F
        | 0x0300..=0x036F
        | 0x0483..=0x0489
        | 0x0591..=0x05BD
        | 0x0610..=0x061A
        | 0x064B..=0x065F
        | 0x0670
        | 0x06D6..=0x06DC
        | 0x0E31
        | 0x0E34..=0x0E3A
        | 0x0E47..=0x0E4E
        | 0x1AB0..=0x1AFF
        | 0x1DC0..=0x1DFF
        | 0x200B..=0x200F
        | 0x202A..=0x202E
        | 0x2060..=0x2064
        | 0x20D0..=0x20FF
        | 0x3099..=0x309A
        | 0xFE00..=0xFE0F
        | 0xFE20..=0xFE2F
        | 0xFEFF
        | 0xFFF9..=0xFFFB
        | 0x101FD
        | 0x102E0
        | 0x10376..=0x1037A
        | 0x10A01..=0x10A0F
        | 0x1BCA0..=0x1BCAF
        | 0x1D165..=0x1D169
        | 0x1D16D..=0x1D172
        | 0x1D17B..=0x1D182
        | 0x1D185..=0x1D18B
        | 0x1D1AA..=0x1D1AD
        | 0x1D242..=0x1D244
        | 0xE0020..=0xE007F
        | 0xE0100..=0xE01EF)
}

/// Karakter lebar ganda (CJK, emoji, bentuk fullwidth).
pub fn is_wide(ch: char) -> bool {
    matches!(ch as u32,
        0x1100..=0x115F
        | 0x2E80..=0xA4CF
        | 0xAC00..=0xD7A3
        | 0xF900..=0xFAFF
        | 0xFE30..=0xFE6F
        | 0xFF00..=0xFF60
        | 0xFFE0..=0xFFE6
        | 0x1F300..=0x1F64F
        | 0x1F900..=0x1F9FF
        | 0x20000..=0x3FFFD)
}

/// Kolom visual offset byte di dalam satu baris.
pub fn visual_column(line: &str, byte_in_line: usize) -> usize {
    let mut column = 0;
    for (index, ch) in line.char_indices() {
        if index >= byte_in_line {
            break;
        }
        column += char_cells(ch);
    }
    column
}

/// Offset byte terdekat untuk kolom visual target di dalam baris.
pub fn byte_at_visual(line: &str, target_column: usize) -> usize {
    let mut column = 0;
    for (index, ch) in line.char_indices() {
        let cells = char_cells(ch);
        if target_column <= column + cells / 2 {
            return index;
        }
        column += cells;
    }
    line.len()
}

/// Satu baris visual: potongan satu baris buffer yang digambar
/// sebagai satu baris layar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisualLine {
    /// Baris buffer pemilik potongan ini, berbasis nol.
    pub buffer_line: usize,
    /// Rentang byte potongan di dokumen, tanpa newline.
    pub range: Range<usize>,
    /// Kolom visual awal potongan di dalam baris buffernya.
    pub start_column: usize,
    /// Kolom visual akhir potongan di dalam baris buffernya.
    pub end_column: usize,
    /// Jorokan tampilan baris lanjutan (hanging indent) dalam sel;
    /// nol untuk baris visual pertama satu baris buffer.
    pub hanging_columns: usize,
}

impl VisualLine {
    /// Benar bila ini baris lanjutan, bukan awal baris buffer.
    pub const fn is_continuation(&self) -> bool {
        self.start_column > 0
    }

    /// Lebar tampilan potongan ini dalam sel, termasuk jorokan.
    pub const fn display_width(&self) -> usize {
        self.hanging_columns + (self.end_column - self.start_column)
    }

    /// Kolom tampilan offset byte di dalam potongan ini.
    ///
    /// `line_text` adalah teks baris buffer pemiliknya dan
    /// `line_start` offset byte awal baris itu. Offset dijepit ke
    /// rentang potongan.
    pub fn display_column(&self, line_text: &str, line_start: usize, offset: usize) -> usize {
        let offset = offset.clamp(self.range.start, self.range.end);
        let column = visual_column(line_text, offset.saturating_sub(line_start));
        self.hanging_columns + column.saturating_sub(self.start_column)
    }
}

/// Peta seluruh baris visual dokumen pada satu lebar putus.
///
/// Baris buffer yang disembunyikan lipatan tidak punya baris visual
/// sama sekali, sehingga navigasi vertikal, gulir, dan gambar
/// semuanya melewatinya secara konsisten.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisualLineMap {
    rows: Vec<VisualLine>,
    line_rows: Vec<Option<Range<usize>>>,
    wrap_column: Option<usize>,
}

impl VisualLineMap {
    /// Membangun peta dari teks dokumen.
    ///
    /// `wrap_column` adalah kolom putus dalam sel (`None` berarti
    /// tanpa wrap) dan `is_hidden` menandai baris buffer yang
    /// disembunyikan lipatan.
    pub fn build(
        text: &str,
        wrap_column: Option<usize>,
        is_hidden: impl Fn(usize) -> bool,
    ) -> Self {
        let wrap_column = wrap_column.map(|column| column.max(1));
        let mut rows = Vec::new();
        let mut line_rows = Vec::new();
        let mut line_start = 0_usize;
        let mut buffer_line = 0_usize;
        loop {
            let line_end = text[line_start..]
                .find('\n')
                .map_or(text.len(), |index| line_start + index);
            let mut content_end = line_end;
            if content_end > line_start && text.as_bytes()[content_end - 1] == b'\r' {
                content_end -= 1;
            }
            if is_hidden(buffer_line) {
                line_rows.push(None);
            } else {
                let first = rows.len();
                wrap_line(
                    &text[line_start..content_end],
                    buffer_line,
                    line_start,
                    wrap_column,
                    &mut rows,
                );
                line_rows.push(Some(first..rows.len()));
            }
            if line_end >= text.len() {
                break;
            }
            line_start = line_end + 1;
            buffer_line += 1;
        }
        Self {
            rows,
            line_rows,
            wrap_column,
        }
    }

    /// Kolom putus peta ini, bila wrap aktif.
    pub const fn wrap_column(&self) -> Option<usize> {
        self.wrap_column
    }

    /// Semua baris visual, terurut dari atas ke bawah.
    pub fn rows(&self) -> &[VisualLine] {
        &self.rows
    }

    /// Jumlah baris visual dokumen.
    pub fn row_count(&self) -> usize {
        self.rows.len()
    }

    /// Baris visual ke-`row`, bila ada.
    pub fn row(&self, row: usize) -> Option<&VisualLine> {
        self.rows.get(row)
    }

    /// Rentang indeks baris visual milik baris buffer `line`;
    /// `None` bila baris itu tersembunyi lipatan atau tidak ada.
    pub fn rows_for_line(&self, line: usize) -> Option<Range<usize>> {
        self.line_rows.get(line).cloned().flatten()
    }

    /// Baris visual pertama milik baris buffer `line`.
    pub fn first_row_of_line(&self, line: usize) -> Option<usize> {
        self.rows_for_line(line).map(|range| range.start)
    }

    /// Indeks baris visual yang memuat offset byte `offset`.
    ///
    /// Offset tepat di titik putus milik baris visual berikutnya
    /// (kursor digambar di awal baris lanjutan), kecuali akhir
    /// baris buffer yang tetap milik baris visual terakhirnya.
    /// Offset di baris tersembunyi mengembalikan baris visual
    /// terlihat terdekat di atasnya, atau baris pertama bila tidak
    /// ada.
    pub fn row_for_offset(&self, offset: usize) -> Option<usize> {
        if self.rows.is_empty() {
            return None;
        }
        let candidate = self
            .rows
            .partition_point(|row| row.range.start <= offset)
            .saturating_sub(1);
        let row = &self.rows[candidate];
        if offset <= row.range.end {
            return Some(candidate);
        }
        // Offset melewati akhir baris visual ini: ia berada di
        // newline atau di baris tersembunyi sesudahnya. Bila baris
        // visual berikutnya adalah lanjutan baris buffer yang sama,
        // offset di titik putusnya sudah tertangani di atas karena
        // awalnya <= offset; di sini berarti baris buffer berikutnya
        // tersembunyi, jadi tetap di baris terlihat ini.
        Some(candidate)
    }

    /// Baris visual dan kolom tampilan offset byte, untuk
    /// menggambar kursor/seleksi/preedit IME.
    pub fn display_position(&self, text: &str, offset: usize) -> Option<(usize, usize)> {
        let row_index = self.row_for_offset(offset)?;
        let row = &self.rows[row_index];
        let line_start = line_start_of(text, row.buffer_line);
        let line_text = line_text_of(text, row.buffer_line);
        Some((row_index, row.display_column(line_text, line_start, offset)))
    }

    /// Offset byte pada baris visual `row` dan kolom tampilan
    /// `display_column`, dijepit ke rentang baris visual itu.
    /// Kebalikan [`VisualLineMap::display_position`].
    pub fn offset_at(&self, text: &str, row: usize, display_column: usize) -> Option<usize> {
        let visual = self.rows.get(row)?;
        let line_start = line_start_of(text, visual.buffer_line);
        let line_text = line_text_of(text, visual.buffer_line);
        let inner = display_column.saturating_sub(visual.hanging_columns);
        let target = visual.start_column + inner;
        let byte = line_start + byte_at_visual(line_text, target);
        Some(byte.clamp(visual.range.start, visual.range.end))
    }

    /// Gerak vertikal `delta_rows` baris visual dari `offset`,
    /// mempertahankan kolom tujuan tampilan `goal` (diisi dari
    /// posisi sekarang bila `None`).
    ///
    /// Mengembalikan offset baru beserta kolom tujuannya, agar
    /// gerak berikutnya melewati baris pendek tetap kembali ke
    /// kolom semula. Di tepi dokumen gerak berhenti di awal/akhir
    /// baris visual saat ini, sama seperti gerak baris buffer lama.
    pub fn move_vertical(
        &self,
        text: &str,
        offset: usize,
        delta_rows: isize,
        goal: Option<usize>,
    ) -> (usize, usize) {
        let Some((row, column)) = self.display_position(text, offset) else {
            return (offset, goal.unwrap_or(0));
        };
        let goal = goal.unwrap_or(column);
        let target = (row as isize + delta_rows).clamp(0, self.rows.len() as isize - 1) as usize;
        if target == row {
            let visual = &self.rows[row];
            let edge = if delta_rows < 0 {
                visual.range.start
            } else {
                visual.range.end
            };
            return (edge, goal);
        }
        let moved = self.offset_at(text, target, goal).unwrap_or(offset);
        (moved, goal)
    }
}

fn line_start_of(text: &str, line: usize) -> usize {
    let mut start = 0;
    for _ in 0..line {
        match text[start..].find('\n') {
            Some(index) => start += index + 1,
            None => return text.len(),
        }
    }
    start
}

fn line_text_of(text: &str, line: usize) -> &str {
    let start = line_start_of(text, line);
    let end = text[start..]
        .find('\n')
        .map_or(text.len(), |index| start + index);
    let mut end = end;
    if end > start && text.as_bytes()[end - 1] == b'\r' {
        end -= 1;
    }
    &text[start..end]
}

fn wrap_line(
    line_text: &str,
    buffer_line: usize,
    line_start: usize,
    wrap_column: Option<usize>,
    rows: &mut Vec<VisualLine>,
) {
    let total_column = visual_column(line_text, line_text.len());
    let Some(wrap) = wrap_column.filter(|wrap| total_column > *wrap) else {
        rows.push(VisualLine {
            buffer_line,
            range: line_start..line_start + line_text.len(),
            start_column: 0,
            end_column: total_column,
            hanging_columns: 0,
        });
        return;
    };
    let indent = line_text
        .chars()
        .take_while(|ch| *ch == ' ' || *ch == '\t')
        .map(char_cells)
        .sum::<usize>();
    // Jorokan lanjutan mengikuti indentasi, tetapi sisakan ruang
    // isi yang masuk akal pada lebar putus sempit.
    let hanging = indent.min(wrap.saturating_sub(8).max(wrap / 3));
    let mut row_start_byte = 0_usize;
    let mut row_start_column = 0_usize;
    let mut column = 0_usize;
    let mut last_break: Option<(usize, usize)> = None;
    let mut first = true;
    let width = |first: bool| {
        if first {
            wrap
        } else {
            wrap.saturating_sub(hanging).max(1)
        }
    };
    for (index, ch) in line_text.char_indices() {
        let cells = char_cells(ch);
        if cells > 0
            && column > row_start_column
            && column - row_start_column + cells > width(first)
        {
            // Putus sebelum karakter ini: di batas kata terakhir
            // bila ada di dalam baris visual ini, selain itu potong
            // keras tepat di sini. Karakter lebar yang tidak muat
            // di sisa satu sel ikut pindah utuh ke baris berikutnya.
            let (break_byte, break_column) = match last_break {
                Some((byte, break_column))
                    if byte > row_start_byte && break_column > row_start_column =>
                {
                    (byte, break_column)
                }
                _ => (index, column),
            };
            rows.push(VisualLine {
                buffer_line,
                range: line_start + row_start_byte..line_start + break_byte,
                start_column: row_start_column,
                end_column: break_column,
                hanging_columns: if first { 0 } else { hanging },
            });
            first = false;
            row_start_byte = break_byte;
            row_start_column = break_column;
            last_break = None;
            // Sesudah putus di batas kata, kata yang sedang berjalan
            // mungkin tetap lebih panjang dari satu baris visual;
            // potong keras berulang sampai karakter ini muat.
            while column > row_start_column && column - row_start_column + cells > width(first) {
                let (hard_byte, hard_column) =
                    hard_break_before(line_text, row_start_byte, row_start_column, width(first));
                if hard_byte <= row_start_byte {
                    break;
                }
                rows.push(VisualLine {
                    buffer_line,
                    range: line_start + row_start_byte..line_start + hard_byte,
                    start_column: row_start_column,
                    end_column: hard_column,
                    hanging_columns: hanging,
                });
                row_start_byte = hard_byte;
                row_start_column = hard_column;
            }
        }
        column += cells;
        if ch == ' ' || ch == '\t' || ch == '-' {
            // Peluang putus sesudah spasi/tanda hubung, selama
            // baris visual berikutnya tidak diawali sisa spasi saja
            // yang lebih panjang dari lebarnya; itu ditangani
            // potong keras di atas.
            last_break = Some((index + ch.len_utf8(), column));
        }
    }
    rows.push(VisualLine {
        buffer_line,
        range: line_start + row_start_byte..line_start + line_text.len(),
        start_column: row_start_column,
        end_column: column,
        hanging_columns: if first { 0 } else { hanging },
    });
}

/// Titik potong keras pertama sesudah `start_byte` yang muat dalam
/// `width` sel; mengembalikan byte dan kolomnya. Selalu maju
/// setidaknya satu karakter agar pemanggil tidak berputar selamanya
/// pada lebar yang lebih sempit dari satu karakter lebar.
fn hard_break_before(
    line_text: &str,
    start_byte: usize,
    start_column: usize,
    width: usize,
) -> (usize, usize) {
    let mut column = start_column;
    for (index, ch) in line_text[start_byte..].char_indices() {
        let cells = char_cells(ch);
        if cells > 0 && column > start_column && column - start_column + cells > width {
            return (start_byte + index, column);
        }
        column += cells;
    }
    (line_text.len(), column)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map(text: &str, wrap: usize) -> VisualLineMap {
        VisualLineMap::build(text, Some(wrap), |_| false)
    }

    fn segments<'a>(text: &'a str, map: &VisualLineMap) -> Vec<&'a str> {
        map.rows()
            .iter()
            .map(|row| &text[row.range.clone()])
            .collect()
    }

    #[test]
    fn mode_wrap_menentukan_kolom_putus() {
        assert_eq!(SoftWrap::None.wrap_column(Some(80)), None);
        assert_eq!(SoftWrap::EditorWidth.wrap_column(Some(80)), Some(80));
        assert_eq!(SoftWrap::EditorWidth.wrap_column(None), None);
        assert_eq!(
            SoftWrap::PreferredLineLength(100).wrap_column(Some(80)),
            Some(100)
        );
        assert_eq!(SoftWrap::PreferredLineLength(0).wrap_column(None), Some(1));
    }

    #[test]
    fn tanpa_wrap_satu_baris_visual_per_baris_buffer() {
        let text = "baris yang sangat panjang sekali\npendek";
        let map = VisualLineMap::build(text, None, |_| false);
        assert_eq!(map.row_count(), 2);
        assert_eq!(
            segments(text, &map),
            vec!["baris yang sangat panjang sekali", "pendek"]
        );
    }

    #[test]
    fn wrap_mengutamakan_batas_kata_dan_membagi_habis() {
        let text = "satu dua tiga empat lima";
        let map = map(text, 10);
        let parts = segments(text, &map);
        assert_eq!(parts.concat(), text);
        for row in map.rows() {
            assert!(row.display_width() <= 10, "{row:?}");
        }
        assert_eq!(parts[0], "satu dua ");
        assert!(map.rows()[1].is_continuation());
    }

    #[test]
    fn kata_panjang_dipotong_keras() {
        let text = "abcdefghijklmnopqrst";
        let map = map(text, 8);
        assert_eq!(segments(text, &map), vec!["abcdefgh", "ijklmnop", "qrst"]);
    }

    #[test]
    fn karakter_lebar_tidak_dibelah() {
        // Tiga karakter lebar = 6 sel; lebar 5 hanya muat dua.
        let text = "あいうえお";
        let map = map(text, 5);
        assert_eq!(segments(text, &map), vec!["あい", "うえ", "お"]);
        for row in map.rows() {
            assert!(row.display_width() <= 5);
        }
    }

    #[test]
    fn tanda_gabung_menempel_pada_karakter_dasarnya() {
        // "e + aksen" satu sel; wrap tidak memisahkan aksennya.
        let text = "e\u{301}e\u{301}e\u{301}e\u{301}";
        let map = map(text, 3);
        assert_eq!(map.row_count(), 2);
        for part in segments(text, &map) {
            assert!(part.starts_with('e'), "{part:?}");
        }
        let (row, column) = map.display_position(text, text.len()).unwrap();
        assert_eq!((row, column), (1, 1));
    }

    #[test]
    fn tab_dan_indentasi_menentukan_jorokan_lanjutan() {
        let text = "    kata kata kata kata";
        let map = map(text, 12);
        assert!(map.row_count() > 1);
        assert_eq!(map.rows()[0].hanging_columns, 0);
        assert_eq!(map.rows()[1].hanging_columns, 4);
        assert_eq!(segments(text, &map).concat(), text);
    }

    #[test]
    fn baris_tersembunyi_tidak_punya_baris_visual() {
        let text = "fn a() {\n    isi yang panjang sekali\n}\nfn b() {}";
        let map = VisualLineMap::build(text, Some(10), |line| line == 1 || line == 2);
        assert_eq!(map.rows_for_line(1), None);
        assert_eq!(map.rows_for_line(3), Some(1..2));
        // Offset di baris tersembunyi jatuh ke baris terlihat di atasnya.
        assert_eq!(map.row_for_offset(12), Some(0));
    }

    #[test]
    fn offset_dan_posisi_tampilan_saling_konsisten() {
        let text = "satu dua tiga\nbaris kedua yang panjang";
        let map = map(text, 8);
        for offset in (0..=text.len()).filter(|offset| text.is_char_boundary(*offset)) {
            if text.as_bytes().get(offset) == Some(&b'\n') {
                continue;
            }
            let (row, column) = map.display_position(text, offset).unwrap();
            let back = map.offset_at(text, row, column).unwrap();
            assert_eq!(back, offset, "offset {offset} baris {row} kolom {column}");
        }
    }

    #[test]
    fn kursor_di_titik_putus_milik_baris_lanjutan() {
        let text = "abcdefghij";
        let map = map(text, 5);
        assert_eq!(map.display_position(text, 5), Some((1, 0)));
        assert_eq!(map.display_position(text, 10), Some((1, 5)));
    }

    #[test]
    fn gerak_vertikal_mengikuti_baris_visual_dan_kolom_tujuan() {
        let text = "0123456789ABCDEF\nx\n0123456789ABCDEF";
        let map = map(text, 8);
        // Baris pertama terbelah dua; turun dari kolom 6 masuk ke
        // baris lanjutannya, bukan langsung ke baris buffer kedua.
        let (moved, goal) = map.move_vertical(text, 6, 1, None);
        assert_eq!(moved, 14);
        // Turun lagi melewati baris pendek "x", kolom tujuan tetap 6.
        let (moved, goal) = map.move_vertical(text, moved, 1, Some(goal));
        assert_eq!(moved, 18);
        let (moved, _) = map.move_vertical(text, moved, 1, Some(goal));
        assert_eq!(map.display_position(text, moved).unwrap().1, 6);
        // Naik di baris visual pertama berhenti di awal baris itu.
        let (moved, _) = map.move_vertical(text, 3, -1, None);
        assert_eq!(moved, 0);
    }
}
