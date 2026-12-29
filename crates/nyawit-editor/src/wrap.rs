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
//!
//! Inlay hint ikut dalam peta yang sama lewat
//! [`VisualLineMap::build_with_inlays`]: lebar hint adalah sel
//! tampilan atomik yang disisipkan sebelum karakter pada offsetnya,
//! jadi pemutusan baris, kolom kursor/seleksi, klik, dan gerak
//! vertikal semuanya memperhitungkan hint dan wrap sekaligus, bukan
//! hint digeser belakangan di atas baris yang sudah terputus. Hint
//! tepat di titik putus milik baris lanjutan berikutnya (sama
//! seperti kursor di titik putus), hint di ujung baris buffer milik
//! baris visual terakhir baris itu, dan kursor tepat di offset hint
//! duduk sesudah hint-nya.

use std::ops::Range;

use unicode_width::UnicodeWidthChar;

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

/// Lebar sel default untuk karakter tab.
pub const DEFAULT_TAB_SIZE: usize = 4;

/// Sel visual satu karakter: tab selalu 4 sel seperti panel lama,
/// karakter lebar (CJK, emoji) 2 sel, tanda gabung/kontrol 0 sel,
/// sisanya 1 sel.
pub fn char_cells(ch: char) -> usize {
    if ch == '\t' {
        DEFAULT_TAB_SIZE
    } else {
        UnicodeWidthChar::width(ch).unwrap_or(0)
    }
}

/// Lebar sel satu karakter pada kolom tampilan `column` dengan ukuran
/// tab `tab_size` (tab berhenti di kelipatan `tab_size` berikutnya).
pub fn char_cells_at(ch: char, column: usize, tab_size: usize) -> usize {
    if ch == '\t' {
        let size = tab_size.max(1);
        size - (column % size)
    } else {
        UnicodeWidthChar::width(ch).unwrap_or(0)
    }
}

/// Karakter yang tidak memakan sel grid sendiri: tanda gabung
/// (combining marks), pemilih variasi, penggabung lebar-nol, dan
/// kontrol. Tanpa ini, teks seperti "e\u{301}" atau emoji berurutan
/// ZWJ menggeser kolom kursor/seleksi dari glif yang digambar.
pub fn is_zero_width(ch: char) -> bool {
    if ch == '\t' {
        return false;
    }
    UnicodeWidthChar::width(ch).unwrap_or(0) == 0
}

/// Karakter lebar ganda (CJK, emoji modern, bentuk fullwidth).
pub fn is_wide(ch: char) -> bool {
    UnicodeWidthChar::width(ch).unwrap_or(0) >= 2
}

/// Kolom visual offset byte di dalam satu baris dengan ukuran tab tertentu.
pub fn visual_column_with_tab(line: &str, byte_in_line: usize, tab_size: usize) -> usize {
    let mut column = 0_usize;
    for (index, ch) in line.char_indices() {
        if index >= byte_in_line {
            break;
        }
        column = column.saturating_add(char_cells_at(ch, column, tab_size));
    }
    column
}

/// Kolom visual offset byte di dalam satu baris (tab size default 4).
pub fn visual_column(line: &str, byte_in_line: usize) -> usize {
    visual_column_with_tab(line, byte_in_line, DEFAULT_TAB_SIZE)
}

/// Offset byte terdekat untuk kolom visual target di dalam baris
/// dengan ukuran tab tertentu.
pub fn byte_at_visual_with_tab(line: &str, target_column: usize, tab_size: usize) -> usize {
    let mut column = 0_usize;
    for (index, ch) in line.char_indices() {
        let cells = char_cells_at(ch, column, tab_size);
        if target_column <= column.saturating_add(cells / 2) {
            return index;
        }
        column = column.saturating_add(cells);
    }
    line.len()
}

/// Offset byte terdekat untuk kolom visual target di dalam baris
/// (tab size default 4).
pub fn byte_at_visual(line: &str, target_column: usize) -> usize {
    byte_at_visual_with_tab(line, target_column, DEFAULT_TAB_SIZE)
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
    /// Total sel inlay hint yang digambar pada baris visual ini.
    /// Nol bila peta dibangun tanpa inlay.
    pub inlay_cells: usize,
}

impl VisualLine {
    /// Benar bila ini baris lanjutan, bukan awal baris buffer.
    pub const fn is_continuation(&self) -> bool {
        self.start_column > 0
    }

    /// Lebar tampilan potongan ini dalam sel, termasuk jorokan
    /// dan inlay hint pada baris visual ini.
    pub const fn display_width(&self) -> usize {
        self.hanging_columns
            .saturating_add(self.end_column.saturating_sub(self.start_column))
            .saturating_add(self.inlay_cells)
    }

    /// Kolom tampilan offset byte di dalam potongan ini, hanya dari
    /// teks buffer dan jorokan (tanpa inlay hint).
    ///
    /// `line_text` adalah teks baris buffer pemiliknya dan
    /// `line_start` offset byte awal baris itu. Offset dijepit ke
    /// rentang potongan. Untuk kolom yang memperhitungkan inlay
    /// hint pakai [`VisualLineMap::display_position`].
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
    inlays: Vec<(usize, usize)>,
    tab_size: usize,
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
        Self::build_with_inlays_and_tab(text, wrap_column, is_hidden, &[], DEFAULT_TAB_SIZE)
    }

    /// Membangun peta dari teks dokumen beserta lebar inlay hint
    /// dengan ukuran tab default 4.
    pub fn build_with_inlays(
        text: &str,
        wrap_column: Option<usize>,
        is_hidden: impl Fn(usize) -> bool,
        inlays: &[(usize, usize)],
    ) -> Self {
        Self::build_with_inlays_and_tab(text, wrap_column, is_hidden, inlays, DEFAULT_TAB_SIZE)
    }

    /// Membangun peta dari teks dokumen beserta lebar inlay hint
    /// dan ukuran tab konfigurasi.
    pub fn build_with_inlays_and_tab(
        text: &str,
        wrap_column: Option<usize>,
        is_hidden: impl Fn(usize) -> bool,
        inlays: &[(usize, usize)],
        tab_size: usize,
    ) -> Self {
        let tab_size = tab_size.max(1);
        let wrap_column = wrap_column.map(|column| column.max(1));
        let mut inlays: Vec<(usize, usize)> = if inlays.is_empty() {
            Vec::new()
        } else {
            let mut list: Vec<(usize, usize)> = inlays
                .iter()
                .copied()
                .filter(|(offset, cells)| {
                    *cells > 0 && *offset <= text.len() && text.is_char_boundary(*offset)
                })
                .map(|(offset, cells)| {
                    // Offset tepat sebelum '\n' pada akhiran CRLF adalah
                    // ujung isi baris, sama seperti offset sebelum '\r'.
                    let offset = if offset > 0
                        && offset < text.len()
                        && text.as_bytes()[offset - 1] == b'\r'
                        && text.as_bytes()[offset] == b'\n'
                    {
                        offset - 1
                    } else {
                        offset
                    };
                    (offset, cells)
                })
                .collect();
            list.sort_unstable();
            list
        };
        let mut rows = Vec::new();
        let mut line_rows = Vec::new();
        let mut line_inlays: Vec<(usize, usize)> = Vec::new();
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
                let slice_inlays: &[(usize, usize)] = if inlays.is_empty() {
                    &[]
                } else {
                    line_inlays.clear();
                    let inlay_start = inlays.partition_point(|(offset, _)| *offset < line_start);
                    let inlay_end = inlays.partition_point(|(offset, _)| *offset <= content_end);
                    line_inlays.extend(
                        inlays[inlay_start..inlay_end]
                            .iter()
                            .map(|(offset, cells)| (offset - line_start, *cells)),
                    );
                    &line_inlays
                };
                wrap_line(
                    &text[line_start..content_end],
                    buffer_line,
                    line_start,
                    wrap_column,
                    slice_inlays,
                    tab_size,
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
        inlays.shrink_to_fit();
        Self {
            rows,
            line_rows,
            wrap_column,
            inlays,
            tab_size,
        }
    }

    /// Ukuran tab yang dipakai peta ini.
    pub const fn tab_size(&self) -> usize {
        self.tab_size
    }

    /// Inlay hint yang diterima peta ini sebagai pasangan
    /// `(offset byte, lebar sel)`, terurut menurut offset.
    pub fn inlays(&self) -> &[(usize, usize)] {
        &self.inlays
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

    /// Apakah inlay hint pada `offset` digambar pada baris visual
    /// `row_index`: di dalam rentangnya, atau tepat di ujung baris
    /// buffer pada baris visual terakhir baris itu. Hint tepat di
    /// titik putus milik baris lanjutan berikutnya.
    fn inlay_on_row(&self, row_index: usize, offset: usize) -> bool {
        let Some(row) = self.rows.get(row_index) else {
            return false;
        };
        (row.range.start <= offset && offset < row.range.end)
            || (offset == row.range.end
                && self
                    .rows
                    .get(row_index + 1)
                    .is_none_or(|next| next.buffer_line != row.buffer_line))
    }

    /// Baris visual dan kolom tampilan offset byte, untuk
    /// menggambar kursor/seleksi/preedit IME. Kolom memperhitungkan
    /// jorokan lanjutan dan inlay hint pada baris visual itu yang
    /// jatuh pada atau sebelum offset (kursor tepat di offset hint
    /// duduk sesudah hint-nya).
    pub fn display_position(&self, text: &str, offset: usize) -> Option<(usize, usize)> {
        let row_index = self.row_for_offset(offset)?;
        let row = &self.rows[row_index];
        if row.range.end > text.len()
            || !text.is_char_boundary(row.range.start)
            || !text.is_char_boundary(row.range.end)
        {
            return None;
        }
        let clamped = offset.clamp(row.range.start, row.range.end);
        let clamped = snap_down(text, clamped);
        // Hanya inlay pada baris visual ini, dicari biner dari
        // daftar terurut; bukan memindai semua hint dokumen.
        let lo = self
            .inlays
            .partition_point(|(inlay_offset, _)| *inlay_offset < row.range.start);
        let hi = self
            .inlays
            .partition_point(|(inlay_offset, _)| *inlay_offset <= row.range.end);
        let inlay_cells: usize = self.inlays[lo..hi]
            .iter()
            .filter(|(inlay_offset, _)| {
                *inlay_offset <= clamped && self.inlay_on_row(row_index, *inlay_offset)
            })
            .fold(0_usize, |sum, (_, cells)| sum.saturating_add(*cells));
        // Kolom dari potongan baris visual ini saja. Dulu fungsi ini
        // memindai teks dari awal dokumen untuk menemukan awal
        // barisnya, jadi setiap gambar kursor pada dokumen 100 ribu
        // baris berbiaya O(dokumen).
        let column = visual_column_with_tab(
            &text[row.range.start..clamped],
            clamped - row.range.start,
            self.tab_size,
        );
        Some((
            row_index,
            row.hanging_columns
                .saturating_add(column)
                .saturating_add(inlay_cells),
        ))
    }

    /// Offset byte pada baris visual `row` dan kolom tampilan
    /// `display_column`, dijepit ke rentang baris visual itu.
    /// Kebalikan [`VisualLineMap::display_position`]: kolom yang
    /// jatuh di atas teks inlay hint mendarat di offset sisipan
    /// hint itu, kolom sesudahnya memetakan ke byte buffer yang
    /// benar.
    pub fn offset_at(&self, text: &str, row: usize, display_column: usize) -> Option<usize> {
        let visual = self.rows.get(row)?;
        if visual.range.start > visual.range.end
            || visual.range.end > text.len()
            || !text.is_char_boundary(visual.range.start)
            || !text.is_char_boundary(visual.range.end)
        {
            return None;
        }
        let inner = display_column.saturating_sub(visual.hanging_columns);
        let row_inlays = if self.inlays.is_empty() {
            &[][..]
        } else {
            let lo = self
                .inlays
                .partition_point(|(offset, _)| *offset < visual.range.start);
            let hi = self
                .inlays
                .partition_point(|(offset, _)| *offset <= visual.range.end);
            &self.inlays[lo..hi]
        };
        let mut column = 0_usize;
        let mut inlay_index = 0_usize;
        // Hint pada offset tertentu digambar sebelum karakter di
        // offset itu; kembalikan offset hint bila kolom target
        // jatuh di lebarnya.
        let consume_inlays =
            |column: &mut usize, inlay_index: &mut usize, before_offset: usize| -> Option<usize> {
                while let Some(&(offset, cells)) = row_inlays.get(*inlay_index) {
                    if offset > before_offset {
                        break;
                    }
                    if !self.inlay_on_row(row, offset) {
                        *inlay_index += 1;
                        continue;
                    }
                    if inner < column.saturating_add(cells) {
                        return Some(offset);
                    }
                    *column = column.saturating_add(cells);
                    *inlay_index += 1;
                }
                None
            };
        for (index, ch) in text[visual.range.clone()].char_indices() {
            let byte = visual.range.start + index;
            if let Some(offset) = consume_inlays(&mut column, &mut inlay_index, byte) {
                return Some(offset);
            }
            let cells = char_cells_at(ch, column, self.tab_size);
            if inner <= column.saturating_add(cells / 2) {
                return Some(byte);
            }
            column = column.saturating_add(cells);
        }
        if let Some(offset) = consume_inlays(&mut column, &mut inlay_index, visual.range.end) {
            return Some(offset);
        }
        Some(visual.range.end)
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
        let target = (row as isize)
            .saturating_add(delta_rows)
            .clamp(0, self.rows.len() as isize - 1) as usize;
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

fn snap_down(text: &str, offset: usize) -> usize {
    let mut offset = offset.min(text.len());
    while offset > 0 && !text.is_char_boundary(offset) {
        offset -= 1;
    }
    offset
}

/// Satu satuan tampilan dalam satu baris buffer: karakter buffer
/// atau inlay hint atomik yang disisipkan sebelum karakter pada
/// offset yang sama.
struct WrapItem {
    /// Offset byte di dalam baris buffer.
    byte: usize,
    /// Lebar tampilan dalam sel.
    cells: usize,
    /// Benar bila satuan ini inlay hint, bukan teks buffer.
    inlay: bool,
    /// Benar bila baris visual boleh putus sesudah satuan ini
    /// (spasi, tab, tanda hubung).
    break_after: bool,
    /// Kolom tampilan awal satuan ini di dalam baris buffer,
    /// termasuk inlay sebelumnya.
    disp_before: usize,
    /// Kolom teks buffer (tanpa inlay) pada byte satuan ini.
    /// Dicatat saat satuan dibuat agar `push_row` tidak menghitung
    /// ulang kolom dari awal baris untuk setiap baris visual —
    /// itu membuat wrap satu baris sangat panjang kuadratik.
    text_before: usize,
}

fn wrap_line(
    line_text: &str,
    buffer_line: usize,
    line_start: usize,
    wrap_column: Option<usize>,
    line_inlays: &[(usize, usize)],
    tab_size: usize,
    rows: &mut Vec<VisualLine>,
) {
    let total_column = visual_column_with_tab(line_text, line_text.len(), tab_size);
    let total_inlay: usize = line_inlays
        .iter()
        .fold(0_usize, |sum, (_, cells)| sum.saturating_add(*cells));
    let Some(wrap) = wrap_column.filter(|wrap| total_column.saturating_add(total_inlay) > *wrap)
    else {
        rows.push(VisualLine {
            buffer_line,
            range: line_start..line_start + line_text.len(),
            start_column: 0,
            end_column: total_column,
            hanging_columns: 0,
            inlay_cells: total_inlay,
        });
        return;
    };
    let mut indent = 0_usize;
    for ch in line_text.chars() {
        if ch == ' ' || ch == '\t' {
            indent = indent.saturating_add(char_cells_at(ch, indent, tab_size));
        } else {
            break;
        }
    }
    // Jorokan lanjutan mengikuti indentasi, tetapi sisakan ruang
    // isi yang masuk akal pada lebar putus sempit.
    let hanging = indent.min(wrap.saturating_sub(8).max(wrap / 3));

    // Aliran satuan tampilan: inlay pada satu offset mendahului
    // karakter di offset itu, inlay di ujung baris sesudah karakter
    // terakhir.
    let mut items: Vec<WrapItem> = Vec::new();
    let mut disp = 0_usize;
    let mut text_column = 0_usize;
    let mut inlay_index = 0_usize;
    // Makro kecil agar closure tidak meminjam text_column yang
    // berubah di sela panggilan.
    macro_rules! push_inlays {
        ($upto:expr) => {
            while let Some((byte, cells)) = line_inlays.get(inlay_index) {
                if *byte > $upto {
                    break;
                }
                items.push(WrapItem {
                    byte: *byte,
                    cells: *cells,
                    inlay: true,
                    break_after: false,
                    disp_before: disp,
                    text_before: text_column,
                });
                disp = disp.saturating_add(*cells);
                inlay_index += 1;
            }
        };
    }
    for (index, ch) in line_text.char_indices() {
        push_inlays!(index);
        let cells = char_cells_at(ch, text_column, tab_size);
        items.push(WrapItem {
            byte: index,
            cells,
            inlay: false,
            break_after: ch == ' ' || ch == '\t' || ch == '-',
            disp_before: disp,
            text_before: text_column,
        });
        disp = disp.saturating_add(cells);
        text_column = text_column.saturating_add(cells);
    }
    push_inlays!(line_text.len());

    let width = |first: bool| {
        if first {
            wrap
        } else {
            wrap.saturating_sub(hanging).max(1)
        }
    };
    // Mendorong satu baris visual dari satuan `start..end`; rentang
    // byte-nya dari byte satuan pertama sampai `end_byte`.
    let push_row =
        |rows: &mut Vec<VisualLine>, start: usize, end: usize, end_byte: usize, first: bool| {
            let start_byte = items.get(start).map_or(line_text.len(), |item| item.byte);
            rows.push(VisualLine {
                buffer_line,
                range: line_start + start_byte..line_start + end_byte,
                start_column: items
                    .get(start)
                    .map_or(total_column, |item| item.text_before),
                end_column: items.get(end).map_or(total_column, |item| item.text_before),
                hanging_columns: if first { 0 } else { hanging },
                inlay_cells: items[start..end]
                    .iter()
                    .filter(|item| item.inlay)
                    .fold(0_usize, |sum, item| sum.saturating_add(item.cells)),
            });
        };

    let mut row_start = 0_usize;
    let mut first = true;
    let mut last_break: Option<usize> = None;
    let mut index = 0_usize;
    while index < items.len() {
        let item = &items[index];
        let used = item.disp_before - items[row_start].disp_before;
        if item.cells > 0 && index > row_start && used.saturating_add(item.cells) > width(first) {
            // Putus sebelum satuan ini: di batas kata terakhir bila
            // ada di dalam baris visual ini, selain itu potong keras
            // tepat di sini. Inlay yang mendahului karakter ini ikut
            // pindah ke baris berikutnya bersama karakternya.
            if let Some(break_item) = last_break.filter(|break_item| *break_item + 1 > row_start) {
                let end_byte = items[break_item + 1].byte;
                push_row(rows, row_start, break_item + 1, end_byte, first);
                row_start = break_item + 1;
            } else {
                let mut start = index;
                while start > row_start
                    && items[start - 1].inlay
                    && items[start - 1].byte == item.byte
                {
                    start -= 1;
                }
                if start > row_start {
                    push_row(rows, row_start, start, item.byte, first);
                    row_start = start;
                } else {
                    // Satuan pertama baris ini (atau inlay beserta
                    // karakter pertamanya) lebih lebar dari lebar
                    // putus; terima meluber daripada berputar
                    // selamanya atau memotong inlay/karakter lebar.
                    if item.break_after {
                        last_break = Some(index);
                    }
                    index += 1;
                    continue;
                }
            }
            first = false;
            last_break = None;
            // Pindai ulang dari awal baris visual baru: kata yang
            // sedang berjalan mungkin tetap lebih panjang dari satu
            // baris, dan batas kata di dalamnya harus ditemukan
            // lagi sebelum potong keras berikutnya.
            index = row_start;
            continue;
        }
        if item.break_after {
            last_break = Some(index);
        }
        index += 1;
    }
    push_row(rows, row_start, items.len(), line_text.len(), first);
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

    #[test]
    fn inlay_menggeser_kolom_tanpa_wrap() {
        // "tanam(75);" hint "jumlah: " (8 sel) sebelum "75" (offset 6).
        let text = "tanam(75);";
        let map = VisualLineMap::build_with_inlays(text, None, |_| false, &[(6, 8)]);
        assert_eq!(map.row_count(), 1);
        assert_eq!(map.rows()[0].inlay_cells, 8);
        assert_eq!(map.rows()[0].display_width(), text.len() + 8);
        // Sebelum hint kolom tidak berubah; di offset hint kursor
        // duduk sesudah hint; ujung baris bergeser 8 sel.
        assert_eq!(map.display_position(text, 5), Some((0, 5)));
        assert_eq!(map.display_position(text, 6), Some((0, 14)));
        assert_eq!(
            map.display_position(text, text.len()),
            Some((0, text.len() + 8))
        );
        // Klik di atas teks hint mendarat di offset sisipannya,
        // klik sesudah hint memetakan ke byte buffer yang benar.
        assert_eq!(map.offset_at(text, 0, 6), Some(6));
        assert_eq!(map.offset_at(text, 0, 10), Some(6));
        assert_eq!(map.offset_at(text, 0, 14), Some(6));
        assert_eq!(map.offset_at(text, 0, 15), Some(7));
        assert_eq!(map.offset_at(text, 0, text.len() + 8), Some(text.len()));
    }

    #[test]
    fn inlay_ikut_menentukan_putus_wrap() {
        // Tanpa hint "satu dua tiga" muat 10 sel di baris pertama
        // sampai "satu dua "; hint 4 sel sebelum "dua" (offset 5)
        // membuat baris pertama putus lebih awal dan tidak ada
        // baris visual yang meluber.
        let text = "satu dua tiga empat";
        let map = VisualLineMap::build_with_inlays(text, Some(10), |_| false, &[(5, 4)]);
        assert_eq!(segments(text, &map).concat(), text);
        for row in map.rows() {
            assert!(row.display_width() <= 10, "{row:?}");
        }
        assert_eq!(segments(text, &map)[0], "satu ");
        // Hint digambar pada baris visual yang memuat "dua".
        let hint_row = map
            .rows()
            .iter()
            .position(|row| row.inlay_cells == 4)
            .unwrap();
        assert!(segments(text, &map)[hint_row].contains("dua"));
        // Kolom kursor di awal "dua" sesudah hint, di baris hint.
        let (row, column) = map.display_position(text, 5).unwrap();
        assert_eq!(row, hint_row);
        assert_eq!(column, map.rows()[row].hanging_columns + 4);
        assert_eq!(map.offset_at(text, row, column), Some(5));
    }

    #[test]
    fn inlay_di_titik_putus_milik_baris_lanjutan() {
        // Potong keras di offset 5; hint di offset 5 ikut baris
        // lanjutan bersama karakternya, bukan tertinggal di atas.
        let text = "abcdefghij";
        let map = VisualLineMap::build_with_inlays(text, Some(5), |_| false, &[(5, 2)]);
        assert_eq!(map.rows()[0].inlay_cells, 0);
        assert_eq!(map.rows()[1].inlay_cells, 2);
        assert_eq!(map.display_position(text, 5), Some((1, 2)));
        assert_eq!(map.offset_at(text, 1, 0), Some(5));
        assert_eq!(map.offset_at(text, 1, 1), Some(5));
        assert_eq!(map.offset_at(text, 1, 2), Some(5));
    }

    #[test]
    fn inlay_ujung_baris_dan_baris_tersembunyi() {
        let text = "let x = 1;\nfn sembunyi() {}\nlet y = 2;";
        // Hint tipe di ujung baris pertama, hint pada baris
        // tersembunyi tidak menggeser apa pun.
        let map =
            VisualLineMap::build_with_inlays(text, None, |line| line == 1, &[(10, 5), (15, 7)]);
        assert_eq!(map.row_count(), 2);
        assert_eq!(map.rows()[0].inlay_cells, 5);
        assert_eq!(map.display_position(text, 10), Some((0, 15)));
        assert_eq!(map.offset_at(text, 0, 12), Some(10));
        assert_eq!(map.rows()[1].inlay_cells, 0);
    }

    #[test]
    fn inlay_lebih_lebar_dari_wrap_tidak_berputar() {
        let text = "ab cd";
        let map = VisualLineMap::build_with_inlays(text, Some(4), |_| false, &[(0, 9)]);
        assert_eq!(segments(text, &map).concat(), text);
        assert_eq!(map.rows()[0].inlay_cells, 9);
        // Kursor sesudah hint tetap dapat dipetakan bolak-balik.
        let (row, column) = map.display_position(text, 0).unwrap();
        assert_eq!(map.offset_at(text, row, column), Some(0));
    }

    #[test]
    fn gerak_vertikal_memperhitungkan_inlay() {
        // Baris pertama punya hint 4 sel di awal; turun dari kolom
        // tampilan 6 mendarat di kolom 6 baris kedua, dan naik lagi
        // kembali ke byte yang sama.
        let text = "0123456789\n0123456789";
        let map = VisualLineMap::build_with_inlays(text, None, |_| false, &[(0, 4)]);
        assert_eq!(map.display_position(text, 2), Some((0, 6)));
        let (moved, goal) = map.move_vertical(text, 2, 1, None);
        assert_eq!(goal, 6);
        assert_eq!(moved, 11 + 6);
        let (back, _) = map.move_vertical(text, moved, -1, Some(goal));
        assert_eq!(back, 2);
    }

    #[test]
    fn inlay_raksasa_tidak_overflow() {
        let map = VisualLineMap::build_with_inlays(
            "abc",
            Some(80),
            |_| false,
            &[(1, usize::MAX), (2, usize::MAX)],
        );
        assert!(map.row_count() >= 1);
        assert!(map.display_position("abc", 3).is_some());
        assert!(map.offset_at("abc", 0, usize::MAX).is_some());
    }

    #[test]
    fn baris_sangat_panjang_wrap_linear_dan_utuh() {
        // Regresi kuadratik: dulu push_row menghitung ulang kolom
        // dari awal baris untuk tiap baris visual (200 ribu karakter
        // butuh puluhan detik di build debug).
        let text = "kata ".repeat(40_000);
        let map = map(&text, 80);
        assert_eq!(segments(&text, &map).concat(), text);
        for row in map.rows() {
            assert!(row.display_width() <= 80, "{row:?}");
        }
        let (row, _) = map.display_position(&text, text.len()).unwrap();
        assert_eq!(row, map.row_count() - 1);
    }

    #[test]
    fn gerak_vertikal_delta_ekstrem_tidak_overflow() {
        let text = "satu\ndua\ntiga";
        let map = VisualLineMap::build(text, None, |_| false);
        assert_eq!(map.move_vertical(text, 0, isize::MAX, None).0, 9);
        assert_eq!(map.move_vertical(text, text.len(), isize::MIN, None).0, 4);
    }

    #[test]
    fn offset_at_overflow_dan_batas_utf8_aman() {
        let text = "abc";
        let map = VisualLineMap::build_with_inlays(
            text,
            Some(80),
            |_| false,
            &[(1, usize::MAX - 1), (2, 10)],
        );
        assert!(map.offset_at(text, 0, usize::MAX).is_some());
        // Teks lebih pendek / batas karakter bukan UTF-8 tidak panik.
        let utf8_text = "a🌴b";
        let utf8_map = VisualLineMap::build(utf8_text, None, |_| false);
        assert_eq!(utf8_map.offset_at("a\u{00E9}", 0, 0), None);
        // Range baris 0..3 dari "abc" jatuh di tengah emoji 🌴 (byte 1..5).
        let mid_map = VisualLineMap::build("abc", None, |_| false);
        assert_eq!(mid_map.offset_at(utf8_text, 0, 0), None);
    }

    #[test]
    fn unicode_width_dan_tab_stop_akurat() {
        // Emoji modern di blok 0x1FA70..=0x1FAFF berlebar 2.
        assert_eq!(char_cells('\u{1FA90}'), 2);
        assert!(is_wide('\u{1FA90}'));
        assert!(is_zero_width('\u{0301}'));
        // Tab stop pada kolom 2 dengan tab_size 4 maju 2 sel, bukan 4.
        assert_eq!(visual_column_with_tab("ab\tc", 3, 4), 4);
        assert_eq!(visual_column_with_tab("ab\tc", 3, 8), 8);
        assert_eq!(byte_at_visual_with_tab("ab\tc", 4, 4), 3);
    }
}
