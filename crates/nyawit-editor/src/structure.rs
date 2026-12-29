//! Struktur kode: folding, bracket matching, dan indent guides.
//!
//! Semua model di sini murni dari teks dan konfigurasi bahasa, jadi
//! widget iced CodeEditor menggambarnya tanpa logika sendiri.

use std::collections::{BTreeSet, HashMap};
use std::ops::Range;

use nyawit_editor_highlight::{BracketPair, HighlightSpan, TokenKind};

/// Asal satu wilayah lipat.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FoldKind {
    /// Wilayah ditentukan pasangan bracket pembuka dan penutup.
    Bracket,
    /// Wilayah ditentukan kenaikan indentasi baris berikutnya.
    Indent,
}

/// Satu wilayah kode yang bisa dilipat: baris `start_line` tetap
/// terlihat, baris sesudahnya sampai `end_line` disembunyikan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FoldRange {
    /// Baris kepala wilayah, tetap terlihat saat dilipat.
    pub start_line: usize,
    /// Baris terakhir wilayah yang disembunyikan saat dilipat.
    pub end_line: usize,
    /// Asal wilayah lipat.
    pub kind: FoldKind,
}

impl FoldRange {
    /// Jumlah baris yang disembunyikan saat wilayah ini dilipat.
    pub const fn hidden_lines(&self) -> usize {
        self.end_line.saturating_sub(self.start_line)
    }

    /// Apakah baris disembunyikan oleh lipatan wilayah ini.
    pub const fn hides(&self, line: usize) -> bool {
        line > self.start_line && line <= self.end_line
    }
}

fn line_indent(line: &str, tab_size: usize) -> usize {
    let mut columns = 0;
    for ch in line.chars() {
        match ch {
            ' ' => columns += 1,
            '\t' => columns += tab_size.max(1),
            _ => break,
        }
    }
    columns
}

fn bracket_fold_ranges(
    text: &str,
    pairs: &[BracketPair],
    excluded: &ExcludedSpans,
) -> Vec<FoldRange> {
    let mut ranges = Vec::new();
    let mut stack: Vec<(char, usize)> = Vec::new();
    let mut line = 0_usize;
    let mut cursor = 0_usize;
    for (offset, ch) in text.char_indices() {
        if ch == '\n' {
            line += 1;
            continue;
        }
        if excluded.contains_monotonic(offset, &mut cursor) {
            continue;
        }
        if pairs.iter().any(|pair| pair.open == ch) {
            stack.push((ch, line));
        } else if let Some(pair) = pairs.iter().find(|pair| pair.close == ch) {
            if let Some(position) = stack.iter().rposition(|(open, _)| *open == pair.open) {
                let (_, start_line) = stack[position];
                stack.truncate(position);
                if line > start_line {
                    ranges.push(FoldRange {
                        start_line,
                        end_line: line - 1,
                        kind: FoldKind::Bracket,
                    });
                }
            }
        }
    }
    ranges
}

fn indent_fold_ranges(lines: &[&str], tab_size: usize) -> Vec<FoldRange> {
    let mut ranges = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let indent = line_indent(line, tab_size);
        let mut end = index;
        let mut cursor = index + 1;
        while cursor < lines.len() {
            let next = lines[cursor];
            if next.trim().is_empty() {
                cursor += 1;
                continue;
            }
            if line_indent(next, tab_size) > indent {
                end = cursor;
                cursor += 1;
            } else {
                break;
            }
        }
        if end > index {
            ranges.push(FoldRange {
                start_line: index,
                end_line: end,
                kind: FoldKind::Indent,
            });
        }
    }
    ranges
}

/// Menghitung semua wilayah lipat teks dari bracket dan indentasi.
///
/// Bracket di dalam string dan komentar diabaikan bila `highlights`
/// diberikan. Bila satu baris punya wilayah bracket dan indent,
/// wilayah yang lebih luas menang. Hasil terurut menurut baris awal.
pub fn compute_fold_ranges(
    text: &str,
    pairs: &[BracketPair],
    tab_size: usize,
    highlights: &[HighlightSpan],
) -> Vec<FoldRange> {
    let excluded = ExcludedSpans::from_highlights(highlights);
    let lines: Vec<&str> = text.lines().collect();
    let mut by_start: HashMap<usize, FoldRange> = HashMap::new();
    for range in bracket_fold_ranges(text, pairs, &excluded)
        .into_iter()
        .chain(indent_fold_ranges(&lines, tab_size))
    {
        if range.end_line <= range.start_line {
            continue;
        }
        by_start
            .entry(range.start_line)
            .and_modify(|existing| {
                if range.end_line > existing.end_line {
                    *existing = range;
                }
            })
            .or_insert(range);
    }
    let mut result: Vec<FoldRange> = by_start.into_values().collect();
    result.sort_by_key(|range| (range.start_line, range.end_line));
    result
}

/// Keadaan lipatan dokumen: wilayah yang tersedia dan yang sedang
/// dilipat.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FoldState {
    ranges: Vec<FoldRange>,
    folded: BTreeSet<usize>,
}

impl FoldState {
    /// Keadaan lipatan kosong.
    pub fn new() -> Self {
        Self::default()
    }

    /// Memperbarui wilayah lipat dari teks terbaru; lipatan pada baris
    /// yang tidak lagi punya wilayah dibuang.
    pub fn refresh(
        &mut self,
        text: &str,
        pairs: &[BracketPair],
        tab_size: usize,
        highlights: &[HighlightSpan],
    ) {
        self.ranges = compute_fold_ranges(text, pairs, tab_size, highlights);
        let starts: BTreeSet<usize> = self.ranges.iter().map(|range| range.start_line).collect();
        self.folded.retain(|line| starts.contains(line));
    }

    /// Semua wilayah lipat yang tersedia.
    pub fn ranges(&self) -> &[FoldRange] {
        &self.ranges
    }

    /// Wilayah lipat yang dimulai di baris ini, bila ada.
    pub fn range_at(&self, line: usize) -> Option<FoldRange> {
        self.ranges
            .iter()
            .find(|range| range.start_line == line)
            .copied()
    }

    /// Apakah baris ini kepala wilayah yang sedang dilipat.
    pub fn is_folded(&self, line: usize) -> bool {
        self.folded.contains(&line)
    }

    /// Baris kepala semua wilayah yang sedang dilipat.
    pub fn folded_lines(&self) -> impl Iterator<Item = usize> + '_ {
        self.folded.iter().copied()
    }

    /// Melipat wilayah di baris ini. `false` bila tidak ada wilayah.
    pub fn fold(&mut self, line: usize) -> bool {
        if self.range_at(line).is_some() {
            self.folded.insert(line);
            true
        } else {
            false
        }
    }

    /// Membuka lipatan di baris ini.
    pub fn unfold(&mut self, line: usize) -> bool {
        self.folded.remove(&line)
    }

    /// Membalik lipatan di baris ini; mengembalikan keadaan baru,
    /// atau `None` bila baris tidak punya wilayah lipat.
    pub fn toggle(&mut self, line: usize) -> Option<bool> {
        self.range_at(line)?;
        if self.folded.remove(&line) {
            Some(false)
        } else {
            self.folded.insert(line);
            Some(true)
        }
    }

    /// Melipat semua wilayah.
    pub fn fold_all(&mut self) {
        self.folded = self.ranges.iter().map(|range| range.start_line).collect();
    }

    /// Membuka semua lipatan.
    pub fn unfold_all(&mut self) {
        self.folded.clear();
    }

    /// Apakah baris disembunyikan lipatan mana pun.
    pub fn is_hidden(&self, line: usize) -> bool {
        self.ranges
            .iter()
            .filter(|range| self.folded.contains(&range.start_line))
            .any(|range| range.hides(line))
    }

    /// Baris yang terlihat dari `total_lines` baris dokumen.
    pub fn visible_lines(&self, total_lines: usize) -> Vec<usize> {
        (0..total_lines)
            .filter(|line| !self.is_hidden(*line))
            .collect()
    }

    /// Jumlah baris yang sedang disembunyikan lipatan.
    pub fn hidden_count(&self, total_lines: usize) -> usize {
        total_lines.saturating_sub(self.visible_lines(total_lines).len())
    }
}

/// Indeks terurut dan tergabung atas rentang string & komentar agar
/// pengecekan berjalan O(log H) (atau O(1) amortisasi saat maju).
struct ExcludedSpans {
    ranges: Vec<Range<usize>>,
}

impl ExcludedSpans {
    fn from_highlights(highlights: &[HighlightSpan]) -> Self {
        let mut ranges: Vec<Range<usize>> = highlights
            .iter()
            .filter(|span| {
                matches!(span.kind, TokenKind::String | TokenKind::Comment)
                    && span.range.start < span.range.end
            })
            .map(|span| span.range.clone())
            .collect();
        ranges.sort_unstable_by_key(|range| (range.start, range.end));
        let mut merged: Vec<Range<usize>> = Vec::with_capacity(ranges.len());
        for range in ranges {
            if let Some(last) = merged.last_mut() {
                if range.start <= last.end {
                    last.end = last.end.max(range.end);
                    continue;
                }
            }
            merged.push(range);
        }
        Self { ranges: merged }
    }

    fn contains(&self, offset: usize) -> bool {
        let idx = self.ranges.partition_point(|range| range.end <= offset);
        self.ranges
            .get(idx)
            .is_some_and(|range| range.start <= offset && offset < range.end)
    }

    fn contains_monotonic(&self, offset: usize, cursor: &mut usize) -> bool {
        while let Some(range) = self.ranges.get(*cursor) {
            if range.end <= offset {
                *cursor += 1;
            } else {
                return range.start <= offset;
            }
        }
        false
    }
}

/// Mencari pasangan bracket untuk bracket di dekat `offset`.
///
/// Bracket yang diperiksa adalah karakter tepat di `offset`, atau
/// tepat sebelum `offset` bila di sana tidak ada bracket. Bracket di
/// dalam string dan komentar diabaikan bila `highlights` diberikan.
/// Mengembalikan range kedua bracket, pembuka lebih dulu.
pub fn matching_bracket(
    text: &str,
    offset: usize,
    pairs: &[BracketPair],
    highlights: &[HighlightSpan],
) -> Option<(Range<usize>, Range<usize>)> {
    let excluded = ExcludedSpans::from_highlights(highlights);
    let candidates = [offset, offset.saturating_sub(1)];
    for candidate in candidates {
        if candidate >= text.len() || !text.is_char_boundary(candidate) {
            continue;
        }
        let ch = text[candidate..].chars().next()?;
        if excluded.contains(candidate) {
            continue;
        }
        if let Some(pair) = pairs.iter().find(|pair| pair.open == ch) {
            let mut depth = 0_usize;
            for (index, next) in text[candidate..].char_indices() {
                let at = candidate + index;
                if excluded.contains(at) {
                    continue;
                }
                if next == pair.open {
                    depth += 1;
                } else if next == pair.close {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        return Some((
                            candidate..candidate + ch.len_utf8(),
                            at..at + next.len_utf8(),
                        ));
                    }
                }
            }
            return None;
        }
        if let Some(pair) = pairs.iter().find(|pair| pair.close == ch) {
            let mut depth = 0_usize;
            for (index, previous) in text[..candidate + ch.len_utf8()].char_indices().rev() {
                if excluded.contains(index) {
                    continue;
                }
                if previous == pair.close {
                    depth += 1;
                } else if previous == pair.open {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        return Some((
                            index..index + previous.len_utf8(),
                            candidate..candidate + ch.len_utf8(),
                        ));
                    }
                }
            }
            return None;
        }
    }
    None
}

/// Semua pasangan bracket yang memuat `range` (isi pasangan
/// memuat range, atau range mencakup pasangan itu persis),
/// terurut dari yang terdalam ke terluar. Bracket di dalam string
/// dan komentar diabaikan, sama seperti [`matching_bracket`].
/// Dipakai seleksi isi bracket yang diperluas berulang.
pub fn enclosing_bracket_pairs(
    text: &str,
    range: &Range<usize>,
    pairs: &[BracketPair],
    highlights: &[HighlightSpan],
) -> Vec<(Range<usize>, Range<usize>)> {
    let excluded = ExcludedSpans::from_highlights(highlights);
    let mut stack: Vec<(char, usize)> = Vec::new();
    let mut enclosing: Vec<(Range<usize>, Range<usize>)> = Vec::new();
    let mut cursor = 0_usize;
    for (index, ch) in text.char_indices() {
        if excluded.contains_monotonic(index, &mut cursor) {
            continue;
        }
        if pairs.iter().any(|pair| pair.open == ch) {
            stack.push((ch, index));
        } else if let Some(pair) = pairs.iter().find(|pair| pair.close == ch) {
            // Pasangan hanya sah bila bracket teratas tumpukan
            // adalah pembukanya; bracket tak seimbang diabaikan.
            if let Some(position) = stack.iter().rposition(|(open, _)| *open == pair.open) {
                let (_, open_index) = stack[position];
                stack.truncate(position);
                let open = open_index..open_index + pair.open.len_utf8();
                let close = index..index + ch.len_utf8();
                let contains_inside = open.end <= range.start && range.end <= close.start;
                let equals_including = range.start == open.start && range.end == close.end;
                if contains_inside || equals_including {
                    enclosing.push((open, close));
                }
            }
        }
    }
    enclosing.sort_by_key(|(open, close)| close.end - open.start);
    enclosing
}

/// Satu garis panduan indentasi untuk digambar widget iced CodeEditor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct IndentGuide {
    /// Baris tempat panduan digambar.
    pub line: usize,
    /// Tingkat indentasi panduan, berbasis nol.
    pub level: usize,
    /// Kolom visual panduan.
    pub column: usize,
    /// Apakah panduan ini milik blok yang memuat baris aktif.
    pub active: bool,
}

/// Menghitung indent guides untuk setiap baris.
///
/// Baris kosong mewarisi tingkat baris tak kosong terdekat supaya
/// panduan tidak putus di tengah blok.
pub fn indent_guides(
    text: &str,
    indent_size: usize,
    tab_size: usize,
    active_line: Option<usize>,
) -> Vec<IndentGuide> {
    let size = indent_size.max(1);
    let lines: Vec<&str> = text.lines().collect();
    let levels: Vec<Option<usize>> = lines
        .iter()
        .map(|line| {
            if line.trim().is_empty() {
                None
            } else {
                Some(line_indent(line, tab_size) / size)
            }
        })
        .collect();
    let active_level = active_line
        .and_then(|line| levels.get(line).copied().flatten())
        .unwrap_or(0);
    let mut prev_non_empty = vec![None; levels.len()];
    let mut last: Option<usize> = None;
    for (index, &level) in levels.iter().enumerate() {
        if level.is_some() {
            last = level;
        }
        prev_non_empty[index] = last;
    }
    let mut next_non_empty = vec![None; levels.len()];
    let mut next: Option<usize> = None;
    for (index, &level) in levels.iter().enumerate().rev() {
        if level.is_some() {
            next = level;
        }
        next_non_empty[index] = next;
    }
    let mut guides = Vec::new();
    for (line, level) in levels.iter().enumerate() {
        let resolved = level
            .or(prev_non_empty[line])
            .or(next_non_empty[line])
            .unwrap_or(0);
        for guide_level in 0..resolved {
            guides.push(IndentGuide {
                line,
                level: guide_level,
                column: guide_level * size,
                active: active_line == Some(line) && guide_level + 1 == active_level,
            });
        }
    }
    guides
}

/// Indentasi baris yang memuat `offset`, sebagai string awalan.
/// Offset di tengah karakter UTF-8 dijepit aman ke bawah.
pub fn line_indent_str(text: &str, offset: usize) -> String {
    let mut end = offset.min(text.len());
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    let start = text[..end].rfind('\n').map_or(0, |index| index + 1);
    text[start..]
        .chars()
        .take_while(|ch| *ch == ' ' || *ch == '\t')
        .collect()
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
    /// Label kepala scope: teks baris kepalanya yang dipangkas.
    pub label: String,
}

/// Menurunkan scope sticky dari wilayah lipat dokumen.
///
/// Wilayah lipat yang sama yang menentukan folding juga menentukan
/// scope: kepala wilayah adalah kepala scope-nya. Kedalaman dihitung
/// dari penyarangan wilayah, label diambil dari teks baris kepala.
pub fn sticky_scopes(text: &str, folds: &[FoldRange]) -> Vec<StickyScope> {
    let lines: Vec<&str> = text.lines().collect();
    // Kedalaman satu wilayah = jumlah wilayah lain yang mulai
    // lebih dulu dan berakhir sesudahnya. Dihitung menyapu wilayah
    // menurut baris awal dengan pohon Fenwick atas baris akhir
    // wilayah yang sudah lewat: O(F log F). Cara lama membandingkan
    // semua pasangan wilayah, O(F^2) per gambar — pada dokumen
    // besar dengan ribuan wilayah itu ratusan milidetik per frame.
    let mut ends: Vec<usize> = folds.iter().map(|fold| fold.end_line).collect();
    ends.sort_unstable();
    ends.dedup();
    let mut bit = vec![0_usize; ends.len() + 1];
    let bit_add = |bit: &mut [usize], mut index: usize| {
        index += 1;
        while index < bit.len() {
            bit[index] += 1;
            index += index & index.wrapping_neg();
        }
    };
    // Jumlah wilayah terdaftar dengan end_line < `end`.
    let bit_below = |bit: &[usize], end: usize| -> usize {
        let mut index = ends.partition_point(|candidate| *candidate < end);
        let mut sum = 0_usize;
        while index > 0 {
            sum += bit[index];
            index -= index & index.wrapping_neg();
        }
        sum
    };
    let mut order: Vec<usize> = (0..folds.len()).collect();
    order.sort_by_key(|index| folds[*index].start_line);
    let mut depths = vec![0_usize; folds.len()];
    let mut registered = 0_usize;
    let mut cursor = 0_usize;
    while cursor < order.len() {
        let start_line = folds[order[cursor]].start_line;
        let mut group_end = cursor;
        while group_end < order.len() && folds[order[group_end]].start_line == start_line {
            group_end += 1;
        }
        // Wilayah yang mulai di baris yang sama tidak saling
        // menaungi: nilai kedalaman grup ini sebelum mendaftarkannya.
        for index in &order[cursor..group_end] {
            depths[*index] = registered - bit_below(&bit, folds[*index].end_line);
        }
        for index in &order[cursor..group_end] {
            let position = ends.binary_search(&folds[*index].end_line).unwrap_or(0);
            bit_add(&mut bit, position);
            registered += 1;
        }
        cursor = group_end;
    }
    let mut scopes: Vec<StickyScope> = folds
        .iter()
        .enumerate()
        .map(|(index, fold)| {
            let label = lines
                .get(fold.start_line)
                .map(|line| line.trim())
                .unwrap_or_default();
            let label = if label.chars().count() > 80 {
                let truncated: String = label.chars().take(79).collect();
                format!("{truncated}…")
            } else {
                label.to_owned()
            };
            StickyScope {
                start_line: fold.start_line,
                end_line: fold.end_line,
                depth: depths[index],
                label,
            }
        })
        .collect();
    scopes.sort_by_key(|scope| (scope.depth, scope.start_line));
    scopes
}

/// Kepala scope yang harus menempel untuk viewport yang dimulai di
/// baris buffer `scroll_line`.
///
/// Scope dipilih bila kepalanya sudah tergulir keluar di atas
/// (`start_line < scroll_line`) tetapi isinya masih mengisi
/// viewport (`scroll_line <= end_line`). Kepala yang masih terlihat
/// sendiri tidak diduplikasi. Hasil terurut terluar ke terdalam;
/// bila melebihi `max_headers`, yang terdalam dipertahankan karena
/// itulah konteks terdekat kursor pandang.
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

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "fn main() {\n    if true {\n        tanam();\n    }\n}\n";

    #[test]
    fn bracket_and_indent_folding() {
        let ranges = compute_fold_ranges(SAMPLE, &BracketPair::DEFAULTS, 4, &[]);
        assert!(ranges
            .iter()
            .any(|range| range.start_line == 0 && range.end_line == 3));
        assert!(ranges.iter().any(|range| range.start_line == 1));
        let mut state = FoldState::new();
        state.refresh(SAMPLE, &BracketPair::DEFAULTS, 4, &[]);
        assert_eq!(state.toggle(0), Some(true));
        assert!(state.is_hidden(1));
        assert!(state.is_hidden(3));
        assert!(!state.is_hidden(4));
        assert_eq!(state.visible_lines(5), vec![0, 4]);
        assert_eq!(state.toggle(0), Some(false));
        assert_eq!(state.visible_lines(5).len(), 5);
        state.fold_all();
        assert!(state.hidden_count(5) >= 3);
        state.unfold_all();
        assert_eq!(state.hidden_count(5), 0);
    }

    #[test]
    fn indent_folding_python_style() {
        let text = "def f():\n    x = 1\n    if x:\n        y = 2\nz = 3\n";
        let ranges = compute_fold_ranges(text, &BracketPair::DEFAULTS, 4, &[]);
        assert!(ranges
            .iter()
            .any(|range| range.start_line == 0 && range.end_line == 3));
        assert!(ranges
            .iter()
            .any(|range| range.start_line == 2 && range.end_line == 3));
    }

    #[test]
    fn bracket_matching_skips_strings() {
        let text = "fn f() { let s = \"}\"; g(1); }";
        let highlights = vec![HighlightSpan::new(17..20, TokenKind::String)];
        let (open, close) = matching_bracket(text, 7, &BracketPair::DEFAULTS, &highlights)
            .expect("pasangan kurawal");
        assert_eq!(&text[open], "{");
        assert_eq!(&text[close.clone()], "}");
        assert_eq!(close.start, text.len() - 1);
        let (open, close) = matching_bracket(text, text.len(), &BracketPair::DEFAULTS, &highlights)
            .expect("dari penutup");
        assert_eq!(open.start, 7);
        assert_eq!(close.start, text.len() - 1);
        assert!(matching_bracket("abc", 1, &BracketPair::DEFAULTS, &[]).is_none());
    }

    #[test]
    fn indent_guides_follow_blocks() {
        let guides = indent_guides(SAMPLE, 4, 4, Some(2));
        assert!(guides
            .iter()
            .any(|guide| guide.line == 2 && guide.level == 1));
        assert!(guides.iter().any(|guide| guide.line == 2 && guide.active));
        assert!(!guides.iter().any(|guide| guide.line == 0));
    }
    #[test]
    fn sticky_scopes_banyak_wilayah_kedalaman_benar() {
        // 5000 wilayah bersarang tidak; wilayah sejajar kedalaman 0,
        // dan satu wilayah luar menaungi semuanya.
        let mut text = String::from("luar {\n");
        let mut folds = vec![FoldRange {
            start_line: 0,
            end_line: 10_001,
            kind: FoldKind::Bracket,
        }];
        for i in 0..5000 {
            text.push_str(&format!("fn f{i}() {{\n}}\n"));
            folds.push(FoldRange {
                start_line: 1 + i * 2,
                end_line: 2 + i * 2,
                kind: FoldKind::Bracket,
            });
        }
        let scopes = sticky_scopes(&text, &folds);
        assert_eq!(scopes.len(), 5001);
        assert_eq!(scopes[0].depth, 0);
        assert!(scopes[1..].iter().all(|scope| scope.depth == 1));
    }

    #[test]
    fn sticky_scroll_memilih_kepala_scope_yang_benar() {
        let text = "impl Mesin {\n    fn jalan(&self) {\n        if siap {\n            mulai();\n        }\n    }\n    fn berhenti(&self) {\n        diam();\n    }\n}";
        let folds = compute_fold_ranges(text, &BracketPair::DEFAULTS, 4, &[]);
        let scopes = sticky_scopes(text, &folds);
        // Di awal dokumen belum ada yang menempel.
        assert!(sticky_headers(&scopes, 0, 4).is_empty());
        // Kepala impl masih terlihat: tidak diduplikasi.
        assert!(sticky_headers(&scopes, 1, 4)
            .iter()
            .all(|header| header.start_line != 1));
        // Di dalam if: impl, fn jalan, dan if menempel berurutan.
        let headers = sticky_headers(&scopes, 3, 4);
        let labels: Vec<&str> = headers.iter().map(|header| header.label.as_str()).collect();
        assert_eq!(
            labels,
            vec!["impl Mesin {", "fn jalan(&self) {", "if siap {"]
        );
        assert_eq!(headers[2].depth, 2);
        // Batas jumlah mempertahankan yang terdalam.
        let capped = sticky_headers(&scopes, 3, 2);
        assert_eq!(capped.len(), 2);
        assert_eq!(capped[1].label, "if siap {");
        // Pindah ke fungsi kedua: kepala lama lepas.
        let headers = sticky_headers(&scopes, 7, 4);
        let labels: Vec<&str> = headers.iter().map(|header| header.label.as_str()).collect();
        assert_eq!(labels, vec!["impl Mesin {", "fn berhenti(&self) {"]);
        // Sesudah scope terakhir selesai tidak ada yang menempel.
        assert!(sticky_headers(&scopes, 9, 4).is_empty());
    }

    #[test]
    fn unclosed_inner_bracket_truncated_on_outer_close() {
        let text = "fn outer() {\n    call(\n        x\n}\nfn after() {\n    )\n}\n";
        let ranges = bracket_fold_ranges(
            text,
            &BracketPair::DEFAULTS,
            &ExcludedSpans::from_highlights(&[]),
        );
        // Pasangan `(` yang tidak ditutup di dalam `outer` dibuang saat `}` menutup `outer`,
        // sehingga `)` di dalam `after` tidak boleh berpasangan dengan `(` dari `outer`.
        assert!(ranges
            .iter()
            .any(|range| range.start_line == 0 && range.end_line == 2));
        assert!(!ranges
            .iter()
            .any(|range| range.start_line == 1 && range.end_line == 4));
    }

    #[test]
    fn line_indent_str_non_char_boundary_safe() {
        let text = "  🌴 = 1;\n    é = 2;";
        // Offset 4 berada di tengah emoji 🌴 (byte 2..6).
        assert_eq!(line_indent_str(text, 4), "  ");
        // Offset di tengah 'é' pada baris kedua.
        let e_mid = text.find('é').unwrap() + 1;
        assert_eq!(line_indent_str(text, e_mid), "    ");
    }

    #[test]
    fn indent_guides_blank_lines_inherit_nearest() {
        let text = "fn a() {\n\n    if x {\n\n        y();\n    }\n}\n";
        let guides = indent_guides(text, 4, 4, Some(4));
        // Baris kosong 3 mewarisi tingkat baris non-kosong sebelumnya (1 -> level 0).
        assert!(guides
            .iter()
            .any(|guide| guide.line == 3 && guide.level == 0));
    }
}
