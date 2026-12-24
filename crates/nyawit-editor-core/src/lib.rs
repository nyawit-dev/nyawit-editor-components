//! Inti teks untuk komponen editor Nyawit.
//!
//! Crate ini tidak tahu apa pun soal jendela, GPU, atau rendering. Ia hanya
//! menyediakan rope buffer, indeks baris, selection, transaksi edit, dan
//! undo/redo yang dipakai widget iced CodeEditor. Semua offset adalah
//! offset byte UTF-8 dan harus berada di batas karakter.

#![warn(missing_docs)]

use std::cmp::Ordering;
use std::fmt;
use std::ops::Range;

const MAX_CHUNK_BYTES: usize = 1024;

/// Kesalahan edit yang bisa terjadi pada buffer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EditError {
    /// Offset berada di luar panjang teks.
    OutOfBounds {
        /// Offset yang diminta.
        offset: usize,
        /// Panjang teks saat ini dalam byte.
        len: usize,
    },
    /// Range tidak valid karena awalnya melewati akhirnya.
    InvalidRange {
        /// Range yang diminta.
        range: Range<usize>,
    },
    /// Offset tidak berada di batas karakter UTF-8.
    NotCharBoundary {
        /// Offset yang diminta.
        offset: usize,
    },
    /// Edit dalam satu transaksi tumpang tindih.
    OverlappingEdits,
    /// Edit dalam satu transaksi tidak terurut menaik.
    UnsortedEdits,
}

impl fmt::Display for EditError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OutOfBounds { offset, len } => {
                write!(f, "offset {offset} di luar panjang teks {len}")
            }
            Self::InvalidRange { range } => write!(f, "range tidak valid: {range:?}"),
            Self::NotCharBoundary { offset } => {
                write!(f, "offset {offset} bukan batas karakter UTF-8")
            }
            Self::OverlappingEdits => write!(f, "edit dalam transaksi tumpang tindih"),
            Self::UnsortedEdits => write!(f, "edit dalam transaksi harus terurut menaik"),
        }
    }
}

impl std::error::Error for EditError {}

/// Posisi baris dan kolom byte di dalam teks.
///
/// Baris dan kolom sama-sama berbasis nol. Kolom adalah offset byte dari
/// awal baris, bukan jumlah karakter dan bukan lebar visual.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Position {
    /// Nomor baris berbasis nol.
    pub line: usize,
    /// Offset byte dari awal baris.
    pub column: usize,
}

impl Position {
    /// Membuat posisi baru.
    pub const fn new(line: usize, column: usize) -> Self {
        Self { line, column }
    }
}

/// Rope sederhana buatan sendiri: teks disimpan sebagai potongan string.
///
/// Fase-1 sengaja sederhana dan benar dulu. Insert dan delete hanya menyentuh
/// potongan yang relevan lalu menormalkan potongan tetangga; belum ada pohon
/// seimbang, ringkasan per simpul, atau berbagi struktural antar snapshot.
/// Antarmuka publiknya sudah berbentuk rope supaya implementasi pohon bisa
/// menggantikan isi dalamnya tanpa mengubah pemakai.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Rope {
    chunks: Vec<String>,
    len_bytes: usize,
}

impl Rope {
    /// Membuat rope kosong.
    pub fn new() -> Self {
        Self::default()
    }

    /// Membuat rope dari teks.
    pub fn from_text(text: &str) -> Self {
        let mut rope = Self::new();
        rope.len_bytes = text.len();
        let mut start = 0;
        while start < text.len() {
            let mut end = (start + MAX_CHUNK_BYTES).min(text.len());
            while end > start && !text.is_char_boundary(end) {
                end -= 1;
            }
            if end == start {
                end = text[start..]
                    .char_indices()
                    .nth(1)
                    .map_or(text.len(), |(offset, _)| start + offset);
            }
            rope.chunks.push(text[start..end].to_owned());
            start = end;
        }
        rope
    }

    /// Panjang teks dalam byte.
    pub fn len_bytes(&self) -> usize {
        self.len_bytes
    }

    /// Apakah teks kosong.
    pub fn is_empty(&self) -> bool {
        self.len_bytes == 0
    }

    /// Jumlah potongan penyimpanan saat ini.
    pub fn chunk_count(&self) -> usize {
        self.chunks.len()
    }

    /// Iterator atas potongan teks.
    pub fn chunks(&self) -> impl Iterator<Item = &str> {
        self.chunks.iter().map(String::as_str)
    }

    /// Menggabungkan seluruh teks menjadi satu string.
    pub fn to_text(&self) -> String {
        let mut text = String::with_capacity(self.len_bytes);
        for chunk in &self.chunks {
            text.push_str(chunk);
        }
        text
    }

    /// Mengambil teks pada range byte.
    pub fn slice(&self, range: Range<usize>) -> Result<String, EditError> {
        self.validate_range(&range)?;
        let mut out = String::with_capacity(range.end - range.start);
        let mut offset = 0;
        for chunk in &self.chunks {
            let chunk_end = offset + chunk.len();
            if chunk_end > range.start && offset < range.end {
                let start = range.start.saturating_sub(offset);
                let end = (range.end - offset).min(chunk.len());
                out.push_str(&chunk[start..end]);
            }
            offset = chunk_end;
            if offset >= range.end {
                break;
            }
        }
        Ok(out)
    }

    /// Menyisipkan teks pada offset byte.
    pub fn insert(&mut self, offset: usize, text: &str) -> Result<(), EditError> {
        if offset > self.len_bytes {
            return Err(EditError::OutOfBounds {
                offset,
                len: self.len_bytes,
            });
        }
        if text.is_empty() {
            return Ok(());
        }
        if self.chunks.is_empty() {
            *self = Self::from_text(text);
            return Ok(());
        }
        let (index, inner) = self.locate(offset);
        if !self.chunks[index].is_char_boundary(inner) {
            return Err(EditError::NotCharBoundary { offset });
        }
        self.chunks[index].insert_str(inner, text);
        self.len_bytes += text.len();
        self.normalize_around(index);
        Ok(())
    }

    /// Menghapus teks pada range byte dan mengembalikan teks yang terhapus.
    pub fn delete(&mut self, range: Range<usize>) -> Result<String, EditError> {
        let deleted = self.slice(range.clone())?;
        if range.is_empty() {
            return Ok(deleted);
        }
        let mut offset = 0;
        let mut kept = Vec::with_capacity(self.chunks.len());
        for chunk in self.chunks.drain(..) {
            let chunk_end = offset + chunk.len();
            if chunk_end <= range.start || offset >= range.end {
                kept.push(chunk);
            } else {
                let mut piece = String::new();
                if offset < range.start {
                    piece.push_str(&chunk[..range.start - offset]);
                }
                if chunk_end > range.end {
                    piece.push_str(&chunk[range.end - offset..]);
                }
                if !piece.is_empty() {
                    kept.push(piece);
                }
            }
            offset = chunk_end;
        }
        self.chunks = kept;
        self.len_bytes -= range.end - range.start;
        self.normalize_all();
        Ok(deleted)
    }

    fn validate_range(&self, range: &Range<usize>) -> Result<(), EditError> {
        if range.start > range.end {
            return Err(EditError::InvalidRange {
                range: range.clone(),
            });
        }
        if range.end > self.len_bytes {
            return Err(EditError::OutOfBounds {
                offset: range.end,
                len: self.len_bytes,
            });
        }
        for offset in [range.start, range.end] {
            if !self.is_char_boundary(offset) {
                return Err(EditError::NotCharBoundary { offset });
            }
        }
        Ok(())
    }

    fn is_char_boundary(&self, offset: usize) -> bool {
        if offset == 0 || offset == self.len_bytes {
            return true;
        }
        if offset > self.len_bytes {
            return false;
        }
        let (index, inner) = self.locate(offset);
        self.chunks[index].is_char_boundary(inner)
    }

    fn locate(&self, offset: usize) -> (usize, usize) {
        let mut remaining = offset;
        for (index, chunk) in self.chunks.iter().enumerate() {
            if remaining < chunk.len() || index + 1 == self.chunks.len() {
                return (index, remaining.min(chunk.len()));
            }
            remaining -= chunk.len();
        }
        (0, 0)
    }

    fn normalize_around(&mut self, index: usize) {
        let start = index.saturating_sub(1);
        let end = (index + 2).min(self.chunks.len());
        let joined: String = self.chunks[start..end].concat();
        let replacement = Self::from_text(&joined).chunks;
        self.chunks.splice(start..end, replacement);
    }

    fn normalize_all(&mut self) {
        let mut normalized: Vec<String> = Vec::with_capacity(self.chunks.len());
        for chunk in self.chunks.drain(..) {
            if chunk.len() > MAX_CHUNK_BYTES {
                normalized.extend(Self::from_text(&chunk).chunks);
            } else if let Some(last) = normalized.last_mut() {
                if last.len() + chunk.len() <= MAX_CHUNK_BYTES {
                    last.push_str(&chunk);
                } else {
                    normalized.push(chunk);
                }
            } else {
                normalized.push(chunk);
            }
        }
        self.chunks = normalized;
    }
}

impl From<&str> for Rope {
    fn from(text: &str) -> Self {
        Self::from_text(text)
    }
}

impl fmt::Display for Rope {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for chunk in &self.chunks {
            f.write_str(chunk)?;
        }
        Ok(())
    }
}

/// Indeks awal setiap baris.
///
/// Fase-1 membangun ulang indeks setelah edit. Itu `O(n)` per edit, tetapi
/// benar dan cukup untuk komponen awal; fase berikutnya memindahkan ringkasan
/// baris ke dalam simpul rope agar pembaruan menjadi logaritmik.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineIndex {
    starts: Vec<usize>,
    len_bytes: usize,
}

impl Default for LineIndex {
    fn default() -> Self {
        Self {
            starts: vec![0],
            len_bytes: 0,
        }
    }
}

impl LineIndex {
    /// Membangun indeks dari teks.
    pub fn from_text(text: &str) -> Self {
        let mut starts = vec![0];
        for (offset, byte) in text.bytes().enumerate() {
            if byte == b'\n' {
                starts.push(offset + 1);
            }
        }
        Self {
            starts,
            len_bytes: text.len(),
        }
    }

    /// Jumlah baris. Teks kosong dihitung satu baris.
    pub fn line_count(&self) -> usize {
        self.starts.len()
    }

    /// Offset byte awal baris, bila barisnya ada.
    pub fn line_start(&self, line: usize) -> Option<usize> {
        self.starts.get(line).copied()
    }

    /// Range byte baris tanpa karakter newline penutupnya.
    pub fn line_range(&self, line: usize, text: &str) -> Option<Range<usize>> {
        let start = self.line_start(line)?;
        let raw_end = self
            .starts
            .get(line + 1)
            .map_or(self.len_bytes, |next| next.saturating_sub(1));
        let mut end = raw_end;
        if end > start && text.as_bytes().get(end - 1) == Some(&b'\r') {
            end -= 1;
        }
        Some(start..end)
    }

    /// Mengubah offset byte menjadi posisi baris/kolom.
    pub fn byte_to_position(&self, offset: usize) -> Position {
        let offset = offset.min(self.len_bytes);
        let line = match self.starts.binary_search(&offset) {
            Ok(line) => line,
            Err(next) => next.saturating_sub(1),
        };
        Position::new(line, offset - self.starts[line])
    }

    /// Mengubah posisi menjadi offset byte dengan penjepitan ke teks.
    pub fn position_to_byte(&self, position: Position, text: &str) -> usize {
        let line = position.line.min(self.starts.len().saturating_sub(1));
        let range = self.line_range(line, text).unwrap_or(0..0);
        let mut offset = (range.start + position.column).min(range.end);
        while offset > range.start && !text.is_char_boundary(offset) {
            offset -= 1;
        }
        offset
    }
}

/// Selection dengan jangkar dan kepala.
///
/// Kepala adalah ujung yang bergerak saat selection diperluas; jangkar tetap.
/// Selection kosong adalah kursor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Selection {
    /// Ujung tetap selection.
    pub anchor: usize,
    /// Ujung bergerak selection, tempat kursor digambar.
    pub head: usize,
}

impl Selection {
    /// Membuat selection dari jangkar dan kepala.
    pub const fn new(anchor: usize, head: usize) -> Self {
        Self { anchor, head }
    }

    /// Membuat kursor tanpa selection pada offset.
    pub const fn cursor(offset: usize) -> Self {
        Self::new(offset, offset)
    }

    /// Apakah selection kosong.
    pub const fn is_empty(&self) -> bool {
        self.anchor == self.head
    }

    /// Range terurut dari selection.
    pub fn range(&self) -> Range<usize> {
        self.anchor.min(self.head)..self.anchor.max(self.head)
    }

    /// Apakah kepala berada sebelum jangkar.
    pub const fn is_reversed(&self) -> bool {
        self.head < self.anchor
    }

    /// Selection kosong pada kepala.
    pub const fn collapsed(&self) -> Self {
        Self::cursor(self.head)
    }

    /// Selection kosong pada awal range.
    pub fn collapsed_to_start(&self) -> Self {
        Self::cursor(self.range().start)
    }

    /// Selection kosong pada akhir range.
    pub fn collapsed_to_end(&self) -> Self {
        Self::cursor(self.range().end)
    }

    /// Menggerakkan kepala sambil mempertahankan jangkar.
    pub const fn extend_to(&self, head: usize) -> Self {
        Self::new(self.anchor, head)
    }
}

/// Kumpulan selection untuk multi-kursor sungguhan.
///
/// Selection terurut menurut awal range dan yang tumpang tindih atau
/// bersentuhan digabung, jadi dua kursor tidak pernah menempati tempat
/// yang sama. Satu selection ditandai primer untuk status bar dan
/// gulir mengikuti kursor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectionSet {
    selections: Vec<Selection>,
    primary: usize,
}

impl Default for SelectionSet {
    fn default() -> Self {
        Self {
            selections: vec![Selection::default()],
            primary: 0,
        }
    }
}

impl SelectionSet {
    /// Membuat kumpulan dari satu selection.
    pub fn single(selection: Selection) -> Self {
        Self {
            selections: vec![selection],
            primary: 0,
        }
    }

    /// Membuat kumpulan dari banyak selection; yang tumpang tindih
    /// digabung dan selection pertama menjadi primer.
    pub fn from_selections(selections: Vec<Selection>) -> Self {
        let mut set = Self {
            selections: if selections.is_empty() {
                vec![Selection::default()]
            } else {
                selections
            },
            primary: 0,
        };
        set.normalize();
        set
    }

    /// Selection primer.
    pub fn primary(&self) -> Selection {
        self.selections[self.primary]
    }

    /// Indeks selection primer di dalam [`SelectionSet::selections`].
    pub fn primary_index(&self) -> usize {
        self.primary
    }

    /// Jumlah selection (kursor) dalam kumpulan.
    pub fn len(&self) -> usize {
        self.selections.len()
    }

    /// Apakah kumpulan kosong; tidak pernah benar karena selalu ada
    /// minimal satu kursor.
    pub fn is_empty(&self) -> bool {
        self.selections.is_empty()
    }

    /// Mengganti seluruh kumpulan; selection pertama menjadi primer.
    pub fn set_all(&mut self, selections: Vec<Selection>) {
        *self = Self::from_selections(selections);
    }

    /// Menjadikan selection ke-`index` primer. `false` bila di luar
    /// jangkauan.
    pub fn set_primary_index(&mut self, index: usize) -> bool {
        if index < self.selections.len() {
            self.primary = index;
            true
        } else {
            false
        }
    }

    /// Menghapus selection ke-`index`. Kursor terakhir tidak bisa
    /// dihapus; mengembalikan selection yang terhapus bila berhasil.
    pub fn remove(&mut self, index: usize) -> Option<Selection> {
        if self.selections.len() <= 1 || index >= self.selections.len() {
            return None;
        }
        let removed = self.selections.remove(index);
        if self.primary >= self.selections.len() {
            self.primary = self.selections.len() - 1;
        } else if index < self.primary {
            self.primary -= 1;
        }
        Some(removed)
    }

    /// Menyisakan hanya selection primer.
    pub fn collapse_to_primary(&mut self) {
        let primary = self.primary();
        self.selections = vec![primary];
        self.primary = 0;
    }

    /// Semua selection, terurut menurut awal range.
    pub fn selections(&self) -> &[Selection] {
        &self.selections
    }

    /// Mengganti selection primer.
    pub fn set_primary(&mut self, selection: Selection) {
        self.selections[self.primary] = selection;
        self.normalize();
    }

    /// Menambah selection lalu menggabungkan yang tumpang tindih.
    pub fn add(&mut self, selection: Selection) {
        self.selections.push(selection);
        self.primary = self.selections.len() - 1;
        self.normalize();
    }

    fn normalize(&mut self) {
        let primary_head = self.selections[self.primary].head;
        self.selections
            .sort_by(|a, b| match a.range().start.cmp(&b.range().start) {
                Ordering::Equal => a.range().end.cmp(&b.range().end),
                other => other,
            });
        let mut merged: Vec<Selection> = Vec::with_capacity(self.selections.len());
        for selection in self.selections.drain(..) {
            if let Some(last) = merged.last_mut() {
                let last_range = last.range();
                let range = selection.range();
                if range.start <= last_range.end {
                    let start = last_range.start.min(range.start);
                    let end = last_range.end.max(range.end);
                    *last = if selection.is_reversed() {
                        Selection::new(end, start)
                    } else {
                        Selection::new(start, end)
                    };
                    continue;
                }
            }
            merged.push(selection);
        }
        self.selections = merged;
        self.primary = self
            .selections
            .iter()
            .position(|selection| {
                selection.range().contains(&primary_head) || selection.head == primary_head
            })
            .unwrap_or(0);
    }
}

/// Permintaan edit: ganti range dengan teks baru.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edit {
    /// Range yang diganti.
    pub range: Range<usize>,
    /// Teks pengganti.
    pub inserted: String,
}

impl Edit {
    /// Membuat edit penggantian.
    pub fn replace(range: Range<usize>, inserted: impl Into<String>) -> Self {
        Self {
            range,
            inserted: inserted.into(),
        }
    }

    /// Membuat edit penyisipan.
    pub fn insert(offset: usize, inserted: impl Into<String>) -> Self {
        Self::replace(offset..offset, inserted)
    }

    /// Membuat edit penghapusan.
    pub fn delete(range: Range<usize>) -> Self {
        Self::replace(range, String::new())
    }
}

/// Edit yang sudah diterapkan, lengkap dengan teks yang terhapus.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppliedEdit {
    /// Range sebelum edit diterapkan.
    pub range: Range<usize>,
    /// Teks yang disisipkan.
    pub inserted: String,
    /// Teks yang terhapus.
    pub deleted: String,
}

impl AppliedEdit {
    /// Edit kebalikannya, dalam koordinat sesudah edit ini.
    pub fn inverse(&self) -> Self {
        Self {
            range: self.range.start..self.range.start + self.inserted.len(),
            inserted: self.deleted.clone(),
            deleted: self.inserted.clone(),
        }
    }
}

/// Satu langkah undo: beberapa edit beserta selection sebelum dan sesudah.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transaction {
    /// Edit yang diterapkan, terurut menaik menurut posisi awalnya.
    pub edits: Vec<AppliedEdit>,
    /// Selection primer sebelum transaksi.
    pub selection_before: Option<Selection>,
    /// Selection primer sesudah transaksi.
    pub selection_after: Option<Selection>,
    /// Semua selection (multi-kursor) sebelum transaksi.
    pub selections_before: Vec<Selection>,
    /// Semua selection (multi-kursor) sesudah transaksi.
    pub selections_after: Vec<Selection>,
}

impl Transaction {
    /// Transaksi kebalikannya, dalam koordinat teks sesudah transaksi
    /// ini: awal tiap edit digeser selisih panjang edit sebelumnya.
    pub fn inverse(&self) -> Self {
        let mut shift: isize = 0;
        let edits = self
            .edits
            .iter()
            .map(|edit| {
                let start = (edit.range.start as isize + shift).max(0) as usize;
                shift += edit.inserted.len() as isize - edit.deleted.len() as isize;
                AppliedEdit {
                    range: start..start + edit.inserted.len(),
                    inserted: edit.deleted.clone(),
                    deleted: edit.inserted.clone(),
                }
            })
            .collect();
        Self {
            edits,
            selection_before: self.selection_after,
            selection_after: self.selection_before,
            selections_before: self.selections_after.clone(),
            selections_after: self.selections_before.clone(),
        }
    }

    /// Apakah transaksi tidak mengubah teks.
    pub fn is_noop(&self) -> bool {
        self.edits
            .iter()
            .all(|edit| edit.inserted.is_empty() && edit.deleted.is_empty())
    }
}

/// Tumpukan undo dan redo.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct History {
    undo_stack: Vec<Transaction>,
    redo_stack: Vec<Transaction>,
}

impl History {
    /// Membuat riwayat kosong.
    pub fn new() -> Self {
        Self::default()
    }

    /// Mencatat transaksi baru dan membuang cabang redo.
    pub fn push(&mut self, transaction: Transaction) {
        if transaction.is_noop() {
            return;
        }
        self.undo_stack.push(transaction);
        self.redo_stack.clear();
    }

    /// Apakah ada yang bisa di-undo.
    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    /// Apakah ada yang bisa di-redo.
    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    /// Jumlah langkah undo yang tersedia.
    pub fn undo_depth(&self) -> usize {
        self.undo_stack.len()
    }

    /// Jumlah langkah redo yang tersedia.
    pub fn redo_depth(&self) -> usize {
        self.redo_stack.len()
    }

    /// Mengosongkan riwayat.
    pub fn clear(&mut self) {
        self.undo_stack.clear();
        self.redo_stack.clear();
    }
}

/// Buffer teks: rope, indeks baris, versi, dan riwayat undo/redo.
#[derive(Debug, Clone, Default)]
pub struct Buffer {
    rope: Rope,
    line_index: LineIndex,
    history: History,
    version: u64,
}

impl Buffer {
    /// Membuat buffer kosong.
    pub fn new() -> Self {
        Self::default()
    }

    /// Membuat buffer dari teks.
    pub fn from_text(text: &str) -> Self {
        Self {
            rope: Rope::from_text(text),
            line_index: LineIndex::from_text(text),
            history: History::new(),
            version: 0,
        }
    }

    /// Seluruh teks.
    pub fn text(&self) -> String {
        self.rope.to_text()
    }

    /// Rope di balik buffer.
    pub fn rope(&self) -> &Rope {
        &self.rope
    }

    /// Indeks baris buffer.
    pub fn line_index(&self) -> &LineIndex {
        &self.line_index
    }

    /// Panjang teks dalam byte.
    pub fn len_bytes(&self) -> usize {
        self.rope.len_bytes()
    }

    /// Apakah buffer kosong.
    pub fn is_empty(&self) -> bool {
        self.rope.is_empty()
    }

    /// Versi yang naik setiap perubahan teks, untuk invalidasi cache.
    pub fn version(&self) -> u64 {
        self.version
    }

    /// Jumlah baris.
    pub fn line_count(&self) -> usize {
        self.line_index.line_count()
    }

    /// Teks satu baris tanpa newline penutup.
    pub fn line_text(&self, line: usize) -> Option<String> {
        let text = self.text();
        let range = self.line_index.line_range(line, &text)?;
        Some(text[range].to_owned())
    }

    /// Range byte satu baris tanpa newline penutup.
    pub fn line_range(&self, line: usize) -> Option<Range<usize>> {
        let text = self.text();
        self.line_index.line_range(line, &text)
    }

    /// Teks pada range byte.
    pub fn slice(&self, range: Range<usize>) -> Result<String, EditError> {
        self.rope.slice(range)
    }

    /// Posisi baris/kolom untuk offset byte.
    pub fn byte_to_position(&self, offset: usize) -> Position {
        self.line_index.byte_to_position(offset)
    }

    /// Offset byte untuk posisi, dijepit ke dalam teks.
    pub fn position_to_byte(&self, position: Position) -> usize {
        let text = self.text();
        self.line_index.position_to_byte(position, &text)
    }

    /// Batas karakter berikutnya sesudah offset.
    pub fn next_char_boundary(&self, offset: usize) -> usize {
        let text = self.text();
        let mut next = (offset + 1).min(text.len());
        while next < text.len() && !text.is_char_boundary(next) {
            next += 1;
        }
        next
    }

    /// Jepit offset ke batas karakter terdekat di bawahnya; offset
    /// yang sudah di batas karakter dipertahankan.
    pub fn snap_char_boundary(&self, offset: usize) -> usize {
        let text = self.text();
        let mut snapped = offset.min(text.len());
        while snapped > 0 && !text.is_char_boundary(snapped) {
            snapped -= 1;
        }
        snapped
    }

    /// Batas karakter sebelumnya sebelum offset.
    pub fn prev_char_boundary(&self, offset: usize) -> usize {
        let text = self.text();
        let mut prev = offset.min(text.len()).saturating_sub(1);
        while prev > 0 && !text.is_char_boundary(prev) {
            prev -= 1;
        }
        prev
    }

    /// Menerapkan beberapa edit sebagai satu langkah undo.
    ///
    /// Edit harus terurut menaik dan tidak tumpang tindih; koordinatnya
    /// adalah koordinat teks sebelum transaksi.
    pub fn apply_transaction(
        &mut self,
        edits: Vec<Edit>,
        selection_before: Option<Selection>,
        selection_after: Option<Selection>,
    ) -> Result<Transaction, EditError> {
        let transaction = self.apply_edits(&edits, selection_before, selection_after)?;
        self.history.push(transaction.clone());
        Ok(transaction)
    }

    /// Menerapkan beberapa edit multi-kursor sebagai satu langkah
    /// undo, mencatat semua selection sebelum dan sesudah supaya
    /// undo/redo memulihkan seluruh kursor.
    pub fn apply_transaction_with_selections(
        &mut self,
        edits: Vec<Edit>,
        selections_before: Vec<Selection>,
        selections_after: Vec<Selection>,
    ) -> Result<Transaction, EditError> {
        let mut transaction = self.apply_edits(
            &edits,
            selections_before.first().copied(),
            selections_after.first().copied(),
        )?;
        transaction.selections_before = selections_before;
        transaction.selections_after = selections_after;
        self.history.push(transaction.clone());
        Ok(transaction)
    }

    /// Mengganti range dengan teks sebagai satu langkah undo.
    pub fn replace(
        &mut self,
        range: Range<usize>,
        inserted: impl Into<String>,
        selection_before: Option<Selection>,
        selection_after: Option<Selection>,
    ) -> Result<Transaction, EditError> {
        self.apply_transaction(
            vec![Edit::replace(range, inserted)],
            selection_before,
            selection_after,
        )
    }

    /// Menyisipkan teks sebagai satu langkah undo.
    pub fn insert(
        &mut self,
        offset: usize,
        inserted: impl Into<String>,
        selection_before: Option<Selection>,
        selection_after: Option<Selection>,
    ) -> Result<Transaction, EditError> {
        self.replace(offset..offset, inserted, selection_before, selection_after)
    }

    /// Menghapus range sebagai satu langkah undo.
    pub fn delete(
        &mut self,
        range: Range<usize>,
        selection_before: Option<Selection>,
        selection_after: Option<Selection>,
    ) -> Result<Transaction, EditError> {
        self.replace(range, String::new(), selection_before, selection_after)
    }

    /// Apakah ada yang bisa di-undo.
    pub fn can_undo(&self) -> bool {
        self.history.can_undo()
    }

    /// Apakah ada yang bisa di-redo.
    pub fn can_redo(&self) -> bool {
        self.history.can_redo()
    }

    /// Riwayat undo/redo buffer.
    pub fn history(&self) -> &History {
        &self.history
    }

    /// Mengosongkan riwayat tanpa mengubah teks.
    pub fn clear_history(&mut self) {
        self.history.clear();
    }

    /// Membatalkan transaksi terakhir.
    ///
    /// Mengembalikan transaksi aslinya supaya pemakai bisa memulihkan
    /// `selection_before`.
    pub fn undo(&mut self) -> Option<Transaction> {
        let transaction = self.history.undo_stack.pop()?;
        let inverse = transaction.inverse();
        let edits: Vec<Edit> = inverse
            .edits
            .iter()
            .map(|edit| Edit::replace(edit.range.clone(), edit.inserted.clone()))
            .collect();
        if self
            .apply_edits(&edits, inverse.selection_before, inverse.selection_after)
            .is_err()
        {
            self.history.undo_stack.push(transaction);
            return None;
        }
        self.history.redo_stack.push(transaction.clone());
        Some(transaction)
    }

    /// Mengulang transaksi yang terakhir di-undo.
    pub fn redo(&mut self) -> Option<Transaction> {
        let transaction = self.history.redo_stack.pop()?;
        let edits: Vec<Edit> = transaction
            .edits
            .iter()
            .map(|edit| Edit::replace(edit.range.clone(), edit.inserted.clone()))
            .collect();
        if self
            .apply_edits(
                &edits,
                transaction.selection_before,
                transaction.selection_after,
            )
            .is_err()
        {
            self.history.redo_stack.push(transaction);
            return None;
        }
        self.history.undo_stack.push(transaction.clone());
        Some(transaction)
    }

    fn apply_edits(
        &mut self,
        edits: &[Edit],
        selection_before: Option<Selection>,
        selection_after: Option<Selection>,
    ) -> Result<Transaction, EditError> {
        let mut previous_end: Option<usize> = None;
        for edit in edits {
            self.rope.validate_range(&edit.range)?;
            if let Some(end) = previous_end {
                if edit.range.start < end {
                    return Err(if edit.range.start < end && edit.range.end > end {
                        EditError::OverlappingEdits
                    } else {
                        EditError::UnsortedEdits
                    });
                }
            }
            previous_end = Some(edit.range.end);
        }
        let mut applied = Vec::with_capacity(edits.len());
        for edit in edits {
            applied.push(AppliedEdit {
                range: edit.range.clone(),
                inserted: edit.inserted.clone(),
                deleted: self.rope.slice(edit.range.clone())?,
            });
        }
        let changed = applied
            .iter()
            .any(|edit| !edit.inserted.is_empty() || !edit.deleted.is_empty());
        for edit in edits.iter().rev() {
            self.rope.delete(edit.range.clone())?;
            self.rope.insert(edit.range.start, &edit.inserted)?;
        }
        if changed {
            self.version += 1;
            let text = self.rope.to_text();
            self.line_index = LineIndex::from_text(&text);
        }
        Ok(Transaction {
            edits: applied,
            selections_before: selection_before.into_iter().collect(),
            selections_after: selection_after.into_iter().collect(),
            selection_before,
            selection_after,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rope_insert_delete_slice() {
        let mut rope = Rope::from_text("halo dunia");
        rope.insert(5, "sawit ").unwrap();
        assert_eq!(rope.to_text(), "halo sawit dunia");
        assert_eq!(rope.slice(5..11).unwrap(), "sawit ");
        assert_eq!(rope.delete(5..11).unwrap(), "sawit ");
        assert_eq!(rope.to_text(), "halo dunia");
    }

    #[test]
    fn rope_handles_large_and_unicode_text() {
        let text = "é🌴".repeat(2000);
        let mut rope = Rope::from_text(&text);
        assert!(rope.chunk_count() > 1);
        assert_eq!(rope.to_text(), text);
        let middle = rope.len_bytes() / 2;
        let boundary = (0..=middle)
            .rev()
            .find(|offset| text.is_char_boundary(*offset))
            .unwrap();
        rope.insert(boundary, "X").unwrap();
        assert_eq!(rope.slice(boundary..boundary + 1).unwrap(), "X");
        assert_eq!(rope.delete(boundary..boundary + 1).unwrap(), "X");
        assert_eq!(rope.to_text(), text);
    }

    #[test]
    fn rope_rejects_invalid_offsets() {
        let mut rope = Rope::from_text("é");
        assert_eq!(
            rope.insert(1, "x"),
            Err(EditError::NotCharBoundary { offset: 1 })
        );
        assert!(matches!(
            rope.insert(99, "x"),
            Err(EditError::OutOfBounds { .. })
        ));
        assert!(matches!(
            rope.slice(Range { start: 2, end: 1 }),
            Err(EditError::InvalidRange { .. })
        ));
    }

    #[test]
    fn line_index_positions() {
        let buffer = Buffer::from_text("satu\ndua 🌴\ntiga");
        assert_eq!(buffer.line_count(), 3);
        assert_eq!(buffer.line_text(1).as_deref(), Some("dua 🌴"));
        assert_eq!(buffer.byte_to_position(5), Position::new(1, 0));
        assert_eq!(buffer.position_to_byte(Position::new(1, 4)), 9,);
        assert_eq!(
            buffer.position_to_byte(Position::new(99, 99)),
            buffer.len_bytes()
        );
    }

    #[test]
    fn empty_buffer_has_one_line() {
        let buffer = Buffer::new();
        assert_eq!(buffer.line_count(), 1);
        assert_eq!(buffer.line_text(0).as_deref(), Some(""));
        assert_eq!(buffer.byte_to_position(0), Position::new(0, 0));
    }

    #[test]
    fn selection_range_and_collapse() {
        let selection = Selection::new(10, 4);
        assert!(selection.is_reversed());
        assert_eq!(selection.range(), 4..10);
        assert_eq!(selection.collapsed(), Selection::cursor(4));
        assert_eq!(selection.collapsed_to_start(), Selection::cursor(4));
        assert_eq!(selection.collapsed_to_end(), Selection::cursor(10));
        assert_eq!(selection.extend_to(12), Selection::new(10, 12));
    }

    #[test]
    fn selection_set_merges_overlaps() {
        let mut set = SelectionSet::single(Selection::new(0, 5));
        set.add(Selection::new(3, 8));
        set.add(Selection::cursor(20));
        assert_eq!(set.selections().len(), 2);
        assert_eq!(set.selections()[0].range(), 0..8);
        assert_eq!(set.primary(), Selection::cursor(20));
    }

    #[test]
    fn buffer_replace_undo_redo_restores_selection() {
        let mut buffer = Buffer::from_text("halo");
        let before = Selection::cursor(4);
        let after = Selection::cursor(10);
        buffer
            .insert(4, " dunia", Some(before), Some(after))
            .unwrap();
        assert_eq!(buffer.text(), "halo dunia");
        assert!(buffer.can_undo());
        let undone = buffer.undo().unwrap();
        assert_eq!(buffer.text(), "halo");
        assert_eq!(undone.selection_before, Some(before));
        assert!(buffer.can_redo());
        let redone = buffer.redo().unwrap();
        assert_eq!(buffer.text(), "halo dunia");
        assert_eq!(redone.selection_after, Some(after));
    }

    #[test]
    fn new_edit_clears_redo() {
        let mut buffer = Buffer::from_text("a");
        buffer.insert(1, "b", None, None).unwrap();
        buffer.undo().unwrap();
        assert!(buffer.can_redo());
        buffer.insert(1, "c", None, None).unwrap();
        assert!(!buffer.can_redo());
        assert_eq!(buffer.text(), "ac");
    }

    #[test]
    fn multi_edit_transaction_is_one_undo_step() {
        let mut buffer = Buffer::from_text("a b c");
        buffer
            .apply_transaction(
                vec![Edit::replace(0..1, "x"), Edit::replace(4..5, "z")],
                None,
                None,
            )
            .unwrap();
        assert_eq!(buffer.text(), "x b z");
        assert_eq!(buffer.history().undo_depth(), 1);
        buffer.undo().unwrap();
        assert_eq!(buffer.text(), "a b c");
        buffer.redo().unwrap();
        assert_eq!(buffer.text(), "x b z");
    }

    #[test]
    fn overlapping_transaction_is_rejected_without_change() {
        let mut buffer = Buffer::from_text("abcdef");
        let result = buffer.apply_transaction(
            vec![Edit::replace(0..3, "x"), Edit::replace(2..4, "y")],
            None,
            None,
        );
        assert_eq!(result, Err(EditError::OverlappingEdits));
        assert_eq!(buffer.text(), "abcdef");
        assert!(!buffer.can_undo());
    }

    #[test]
    fn version_changes_only_on_real_change() {
        let mut buffer = Buffer::from_text("a");
        let version = buffer.version();
        buffer.replace(1..1, "", None, None).unwrap();
        assert_eq!(buffer.version(), version);
        buffer.insert(1, "b", None, None).unwrap();
        assert_eq!(buffer.version(), version + 1);
    }

    #[test]
    fn selection_set_multi_cursor_operations() {
        let mut set = SelectionSet::from_selections(vec![
            Selection::cursor(10),
            Selection::cursor(2),
            Selection::cursor(2),
            Selection::new(5, 8),
        ]);
        assert_eq!(set.len(), 3);
        assert_eq!(set.selections()[0], Selection::cursor(2));
        assert!(set.set_primary_index(2));
        assert_eq!(set.primary(), Selection::cursor(10));
        assert_eq!(set.remove(0), Some(Selection::cursor(2)));
        assert_eq!(set.primary(), Selection::cursor(10));
        set.collapse_to_primary();
        assert_eq!(set.len(), 1);
        assert_eq!(set.remove(0), None);
    }

    #[test]
    fn multi_cursor_transaction_records_all_selections() {
        let mut buffer = Buffer::from_text("a b c");
        let before = vec![Selection::cursor(1), Selection::cursor(5)];
        let after = vec![Selection::cursor(2), Selection::cursor(7)];
        buffer
            .apply_transaction_with_selections(
                vec![Edit::insert(1, "x"), Edit::insert(5, "y")],
                before.clone(),
                after.clone(),
            )
            .unwrap();
        assert_eq!(buffer.text(), "ax b cy");
        let undone = buffer.undo().unwrap();
        assert_eq!(buffer.text(), "a b c");
        assert_eq!(undone.selections_before, before);
        let redone = buffer.redo().unwrap();
        assert_eq!(redone.selections_after, after);
    }

    #[test]
    fn char_boundaries_skip_unicode() {
        let buffer = Buffer::from_text("a🌴b");
        assert_eq!(buffer.next_char_boundary(1), 5);
        assert_eq!(buffer.prev_char_boundary(5), 1);
        assert_eq!(buffer.next_char_boundary(6), 6);
        assert_eq!(buffer.prev_char_boundary(0), 0);
    }
}
