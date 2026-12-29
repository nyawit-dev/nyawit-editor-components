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

/// Batas default jumlah transaksi yang disimpan di tumpukan undo [`History`].
pub const DEFAULT_MAX_HISTORY: usize = 1024;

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

    /// Mengambil byte pada offset tertentu tanpa menggabungkan seluruh rope.
    pub fn byte_at(&self, offset: usize) -> Option<u8> {
        if offset >= self.len_bytes {
            return None;
        }
        let (index, inner) = self.locate(offset);
        self.chunks.get(index)?.as_bytes().get(inner).copied()
    }

    /// Mengambil teks pada range byte tanpa validasi ulang bila caller
    /// sudah menjamin range berada pada batas karakter UTF-8.
    ///
    /// Range di luar panjang rope dijepit dan range terbalik menghasilkan
    /// string kosong. Untuk validasi penuh gunakan [`Self::slice`].
    pub fn slice_string(&self, range: Range<usize>) -> String {
        let start_target = range.start.min(self.len_bytes);
        let end_target = range.end.min(self.len_bytes);
        if start_target >= end_target {
            return String::new();
        }
        let mut out = String::with_capacity(end_target - start_target);
        let mut offset = 0;
        for chunk in &self.chunks {
            let chunk_end = offset + chunk.len();
            if chunk_end > start_target && offset < end_target {
                let start = start_target.saturating_sub(offset);
                let end = (end_target - offset).min(chunk.len());
                out.push_str(&chunk[start..end]);
            }
            offset = chunk_end;
            if offset >= end_target {
                break;
            }
        }
        out
    }

    /// Mengambil teks pada range byte.
    pub fn slice(&self, range: Range<usize>) -> Result<String, EditError> {
        self.validate_range(&range)?;
        Ok(self.slice_string(range))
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
        self.validate_range(&range)?;
        if range.is_empty() {
            return Ok(String::new());
        }
        let deleted = self.delete_raw(range);
        self.normalize_all();
        Ok(deleted)
    }

    fn insert_raw(&mut self, offset: usize, text: &str) {
        if text.is_empty() {
            return;
        }
        if self.chunks.is_empty() {
            *self = Self::from_text(text);
            return;
        }
        let (index, inner) = self.locate(offset);
        self.chunks[index].insert_str(inner, text);
        self.len_bytes += text.len();
    }

    fn delete_raw(&mut self, range: Range<usize>) -> String {
        let mut deleted = String::with_capacity(range.end - range.start);
        let mut offset = 0;
        let mut kept = Vec::with_capacity(self.chunks.len());
        for chunk in self.chunks.drain(..) {
            let chunk_end = offset + chunk.len();
            if chunk_end <= range.start || offset >= range.end {
                kept.push(chunk);
            } else {
                let rel_start = range.start.saturating_sub(offset);
                let rel_end = (range.end - offset).min(chunk.len());
                deleted.push_str(&chunk[rel_start..rel_end]);
                let mut piece = String::with_capacity(rel_start + (chunk.len() - rel_end));
                if offset < range.start {
                    piece.push_str(&chunk[..rel_start]);
                }
                if chunk_end > range.end {
                    piece.push_str(&chunk[rel_end..]);
                }
                if !piece.is_empty() {
                    kept.push(piece);
                }
            }
            offset = chunk_end;
        }
        self.chunks = kept;
        self.len_bytes -= range.end - range.start;
        deleted
    }

    fn next_char_boundary(&self, offset: usize) -> usize {
        let mut next = offset.saturating_add(1).min(self.len_bytes);
        if next >= self.len_bytes {
            return self.len_bytes;
        }
        let (index, mut inner) = self.locate(next);
        let chunk = &self.chunks[index];
        while inner < chunk.len() && !chunk.is_char_boundary(inner) {
            inner += 1;
            next += 1;
        }
        next
    }

    fn snap_char_boundary(&self, offset: usize) -> usize {
        let mut snapped = offset.min(self.len_bytes);
        if snapped == 0 || snapped == self.len_bytes {
            return snapped;
        }
        let (index, mut inner) = self.locate(snapped);
        let chunk = &self.chunks[index];
        while inner > 0 && !chunk.is_char_boundary(inner) {
            inner -= 1;
            snapped -= 1;
        }
        snapped
    }

    fn prev_char_boundary(&self, offset: usize) -> usize {
        let prev = offset.min(self.len_bytes).saturating_sub(1);
        self.snap_char_boundary(prev)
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

    /// Membangun indeks langsung dari potongan rope tanpa menggabungkannya.
    fn from_rope(rope: &Rope) -> Self {
        let mut starts = vec![0];
        let mut offset = 0;
        for chunk in rope.chunks() {
            for (rel, byte) in chunk.bytes().enumerate() {
                if byte == b'\n' {
                    starts.push(offset + rel + 1);
                }
            }
            offset += chunk.len();
        }
        Self {
            starts,
            len_bytes: rope.len_bytes(),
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

    /// Range byte baris termasuk karakter newline penutupnya bila ada.
    pub fn line_range_with_ending(&self, line: usize) -> Option<Range<usize>> {
        let start = self.line_start(line)?;
        let end = self.starts.get(line + 1).copied().unwrap_or(self.len_bytes);
        Some(start..end)
    }

    /// Range byte baris tanpa karakter newline penutupnya.
    pub fn line_range(&self, line: usize, text: &str) -> Option<Range<usize>> {
        self.line_range_with_byte_at(line, |offset| text.as_bytes().get(offset).copied())
    }

    fn line_range_with_byte_at(
        &self,
        line: usize,
        byte_at: impl FnOnce(usize) -> Option<u8>,
    ) -> Option<Range<usize>> {
        let start = self.line_start(line)?;
        let Some(&next) = self.starts.get(line + 1) else {
            return Some(start..self.len_bytes);
        };
        let mut end = next.saturating_sub(1);
        if end > start && byte_at(end - 1) == Some(b'\r') {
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
        let mut offset = range.start.saturating_add(position.column).min(range.end);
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
                    *last = if last.is_reversed() || selection.is_reversed() {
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
        let mut added: usize = 0;
        let mut removed: usize = 0;
        let edits = self
            .edits
            .iter()
            .map(|edit| {
                let start = if added >= removed {
                    edit.range.start.saturating_add(added - removed)
                } else {
                    edit.range.start.saturating_sub(removed - added)
                };
                let inserted = edit.inserted.len();
                let deleted = edit.deleted.len();
                if inserted >= deleted {
                    let delta = inserted - deleted;
                    if delta >= removed {
                        added = added.saturating_add(delta - removed);
                        removed = 0;
                    } else {
                        removed -= delta;
                    }
                } else {
                    let delta = deleted - inserted;
                    if delta >= added {
                        removed = removed.saturating_add(delta - added);
                        added = 0;
                    } else {
                        added -= delta;
                    }
                }
                AppliedEdit {
                    range: start..start.saturating_add(inserted),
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

/// Tumpukan undo dan redo dengan batas jumlah transaksi agar memori
/// tidak tumbuh tanpa batas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct History {
    undo_stack: Vec<Transaction>,
    redo_stack: Vec<Transaction>,
    max_entries: usize,
}

impl Default for History {
    fn default() -> Self {
        Self {
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            max_entries: DEFAULT_MAX_HISTORY,
        }
    }
}

impl History {
    /// Membuat riwayat kosong dengan batas [`DEFAULT_MAX_HISTORY`].
    pub fn new() -> Self {
        Self::default()
    }

    /// Membuat riwayat kosong dengan batas jumlah transaksi tertentu.
    pub fn with_max_entries(max_entries: usize) -> Self {
        Self {
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            max_entries,
        }
    }

    /// Batas maksimum transaksi pada tumpukan undo.
    pub fn max_entries(&self) -> usize {
        self.max_entries
    }

    /// Mencatat transaksi baru dan membuang cabang redo.
    pub fn push(&mut self, transaction: Transaction) {
        if transaction.is_noop() {
            return;
        }
        if self.max_entries == 0 {
            self.redo_stack.clear();
            return;
        }
        if self.undo_stack.len() >= self.max_entries {
            let excess = self.undo_stack.len() + 1 - self.max_entries;
            self.undo_stack.drain(0..excess);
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
        let range = self.line_range(line)?;
        Some(self.rope.slice_string(range))
    }

    /// Range byte satu baris tanpa newline penutup.
    pub fn line_range(&self, line: usize) -> Option<Range<usize>> {
        self.line_index
            .line_range_with_byte_at(line, |offset| self.rope.byte_at(offset))
    }

    /// Range byte satu baris termasuk newline penutupnya bila ada.
    pub fn line_range_with_ending(&self, line: usize) -> Option<Range<usize>> {
        self.line_index.line_range_with_ending(line)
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
        let line = position
            .line
            .min(self.line_index.line_count().saturating_sub(1));
        let range = self.line_range(line).unwrap_or(0..0);
        let offset = range.start.saturating_add(position.column).min(range.end);
        self.rope.snap_char_boundary(offset).max(range.start)
    }

    /// Batas karakter berikutnya sesudah offset.
    pub fn next_char_boundary(&self, offset: usize) -> usize {
        self.rope.next_char_boundary(offset)
    }

    /// Jepit offset ke batas karakter terdekat di bawahnya; offset
    /// yang sudah di batas karakter dipertahankan.
    pub fn snap_char_boundary(&self, offset: usize) -> usize {
        self.rope.snap_char_boundary(offset)
    }

    /// Batas karakter sebelumnya sebelum offset.
    pub fn prev_char_boundary(&self, offset: usize) -> usize {
        self.rope.prev_char_boundary(offset)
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
        let mut previous: Option<(usize, usize)> = None;
        for edit in edits {
            self.rope.validate_range(&edit.range)?;
            if let Some((prev_start, prev_end)) = previous {
                if edit.range.start < prev_start {
                    return Err(EditError::UnsortedEdits);
                }
                if edit.range.start < prev_end {
                    return Err(EditError::OverlappingEdits);
                }
            }
            previous = Some((edit.range.start, edit.range.end));
        }
        let mut applied = Vec::with_capacity(edits.len());
        let mut changed = false;
        for edit in edits.iter().rev() {
            let deleted = if edit.range.is_empty() {
                String::new()
            } else {
                self.rope.delete_raw(edit.range.clone())
            };
            if !edit.inserted.is_empty() {
                self.rope.insert_raw(edit.range.start, &edit.inserted);
            }
            if !deleted.is_empty() || !edit.inserted.is_empty() {
                changed = true;
            }
            applied.push(AppliedEdit {
                range: edit.range.clone(),
                inserted: edit.inserted.clone(),
                deleted,
            });
        }
        applied.reverse();
        if changed {
            self.rope.normalize_all();
            self.version += 1;
            self.line_index = LineIndex::from_rope(&self.rope);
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

    #[test]
    fn char_boundaries_handle_overflow_oob_and_mid_utf8() {
        let buffer = Buffer::from_text("a🌴é");
        let len = buffer.len_bytes();
        assert_eq!(len, 7);
        assert_eq!(buffer.next_char_boundary(usize::MAX), len);
        assert_eq!(buffer.next_char_boundary(len + 10), len);
        assert_eq!(buffer.prev_char_boundary(usize::MAX), 5);
        assert_eq!(buffer.prev_char_boundary(len + 10), 5);
        assert_eq!(buffer.snap_char_boundary(usize::MAX), len);
        assert_eq!(buffer.snap_char_boundary(len + 10), len);
        assert_eq!(buffer.next_char_boundary(2), 5);
        assert_eq!(buffer.next_char_boundary(3), 5);
        assert_eq!(buffer.next_char_boundary(4), 5);
        assert_eq!(buffer.prev_char_boundary(2), 1);
        assert_eq!(buffer.prev_char_boundary(4), 1);
        assert_eq!(buffer.prev_char_boundary(6), 5);
        assert_eq!(buffer.snap_char_boundary(2), 1);
        assert_eq!(buffer.snap_char_boundary(4), 1);
        assert_eq!(buffer.snap_char_boundary(6), 5);

        let empty = Buffer::new();
        assert_eq!(empty.next_char_boundary(usize::MAX), 0);
        assert_eq!(empty.prev_char_boundary(usize::MAX), 0);
        assert_eq!(empty.snap_char_boundary(usize::MAX), 0);
    }

    #[test]
    fn crlf_and_trailing_cr_at_eof() {
        let buffer = Buffer::from_text("satu\r\ndua\r");
        assert_eq!(buffer.line_count(), 2);
        assert_eq!(buffer.line_range(0), Some(0..4));
        assert_eq!(buffer.line_text(0).as_deref(), Some("satu"));
        assert_eq!(buffer.line_range_with_ending(0), Some(0..6));
        assert_eq!(buffer.line_range(1), Some(6..10));
        assert_eq!(buffer.line_text(1).as_deref(), Some("dua\r"));
        assert_eq!(buffer.line_range_with_ending(1), Some(6..10));
        assert_eq!(buffer.line_range_with_ending(2), None);

        let trailing_cr = Buffer::from_text("abc\r");
        assert_eq!(trailing_cr.line_range(0), Some(0..4));
        assert_eq!(trailing_cr.line_text(0).as_deref(), Some("abc\r"));
        assert_eq!(trailing_cr.line_range_with_ending(0), Some(0..4));

        let crlf_eof = Buffer::from_text("abc\r\n");
        assert_eq!(crlf_eof.line_count(), 2);
        assert_eq!(crlf_eof.line_range(0), Some(0..3));
        assert_eq!(crlf_eof.line_range_with_ending(0), Some(0..5));
        assert_eq!(crlf_eof.line_range(1), Some(5..5));
        assert_eq!(crlf_eof.line_range_with_ending(1), Some(5..5));
    }

    #[test]
    fn edit_error_classification_nested_identical_and_unsorted() {
        let mut buffer = Buffer::from_text("abcdef");
        assert_eq!(
            buffer.apply_transaction(
                vec![Edit::replace(0..5, "x"), Edit::replace(2..3, "y")],
                None,
                None,
            ),
            Err(EditError::OverlappingEdits)
        );
        assert_eq!(
            buffer.apply_transaction(
                vec![Edit::replace(0..5, "x"), Edit::replace(1..5, "y")],
                None,
                None,
            ),
            Err(EditError::OverlappingEdits)
        );
        assert_eq!(
            buffer.apply_transaction(
                vec![Edit::replace(0..2, "x"), Edit::replace(0..2, "y")],
                None,
                None,
            ),
            Err(EditError::OverlappingEdits)
        );
        assert_eq!(
            buffer.apply_transaction(
                vec![Edit::replace(4..6, "x"), Edit::replace(0..2, "y")],
                None,
                None,
            ),
            Err(EditError::UnsortedEdits)
        );
        assert_eq!(
            buffer.apply_transaction(
                vec![Edit::replace(4..6, "x"), Edit::replace(2..4, "y")],
                None,
                None,
            ),
            Err(EditError::UnsortedEdits)
        );
        assert_eq!(buffer.text(), "abcdef");
    }

    #[test]
    fn rope_delete_across_chunks_and_empty_range() {
        let text = "0123456789abcdef".repeat(300);
        let mut rope = Rope::from_text(&text);
        assert!(rope.chunk_count() > 3);
        assert_eq!(rope.byte_at(0), Some(b'0'));
        assert_eq!(rope.byte_at(rope.len_bytes()), None);
        assert_eq!(rope.slice_string(10..16), "abcdef");
        assert_eq!(rope.delete(100..100).unwrap(), "");
        assert_eq!(rope.to_text(), text);

        let start = 500;
        let end = 3500;
        let deleted = rope.delete(start..end).unwrap();
        assert_eq!(deleted, &text[start..end]);
        assert_eq!(
            rope.to_text(),
            format!("{}{}", &text[..start], &text[end..])
        );
    }

    #[test]
    fn selection_set_normalize_preserves_reversed_direction() {
        let nested =
            SelectionSet::from_selections(vec![Selection::new(10, 0), Selection::new(2, 5)]);
        assert_eq!(nested.selections(), &[Selection::new(10, 0)]);

        let cursor_inside =
            SelectionSet::from_selections(vec![Selection::new(10, 0), Selection::cursor(3)]);
        assert_eq!(cursor_inside.selections(), &[Selection::new(10, 0)]);

        let overlap_forward =
            SelectionSet::from_selections(vec![Selection::new(10, 0), Selection::new(5, 14)]);
        assert_eq!(overlap_forward.selections(), &[Selection::new(14, 0)]);

        let overlap_reversed =
            SelectionSet::from_selections(vec![Selection::new(0, 5), Selection::new(12, 3)]);
        assert_eq!(overlap_reversed.selections(), &[Selection::new(12, 0)]);
    }

    #[test]
    fn transaction_inverse_multi_edit_different_lengths() {
        let original = "aa bbbb c ddddd e";
        let mut buffer = Buffer::from_text(original);
        let tx = buffer
            .apply_transaction(
                vec![
                    Edit::replace(0..2, "12345"),
                    Edit::replace(3..7, "x"),
                    Edit::replace(8..9, "yyy"),
                    Edit::replace(10..15, ""),
                ],
                None,
                None,
            )
            .unwrap();
        assert_eq!(buffer.text(), "12345 x yyy  e");
        let inv = tx.inverse();
        assert_eq!(inv.edits.len(), 4);
        assert_eq!(inv.edits[0].range, 0..5);
        assert_eq!(inv.edits[1].range, 6..7);
        assert_eq!(inv.edits[2].range, 8..11);
        assert_eq!(inv.edits[3].range, 12..12);
        buffer.undo().unwrap();
        assert_eq!(buffer.text(), original);
        buffer.redo().unwrap();
        assert_eq!(buffer.text(), "12345 x yyy  e");

        let mut shrink_first = Buffer::from_text("abcdef");
        shrink_first
            .apply_transaction(
                vec![Edit::replace(0..4, "X"), Edit::replace(5..6, "ZZ")],
                None,
                None,
            )
            .unwrap();
        assert_eq!(shrink_first.text(), "XeZZ");
        shrink_first.undo().unwrap();
        assert_eq!(shrink_first.text(), "abcdef");
    }

    #[test]
    fn history_respects_max_entries() {
        let mut history = History::with_max_entries(2);
        assert_eq!(history.max_entries(), 2);
        let make_tx = |s: &str| Transaction {
            edits: vec![AppliedEdit {
                range: 0..0,
                inserted: s.to_owned(),
                deleted: String::new(),
            }],
            selection_before: None,
            selection_after: None,
            selections_before: Vec::new(),
            selections_after: Vec::new(),
        };
        history.push(make_tx("1"));
        history.push(make_tx("2"));
        history.push(make_tx("3"));
        assert_eq!(history.undo_depth(), 2);

        let mut unbounded_default = History::new();
        assert_eq!(unbounded_default.max_entries(), DEFAULT_MAX_HISTORY);
        for _ in 0..DEFAULT_MAX_HISTORY + 10 {
            unbounded_default.push(make_tx("a"));
        }
        assert_eq!(unbounded_default.undo_depth(), DEFAULT_MAX_HISTORY);

        let mut zero_cap = History::with_max_entries(0);
        zero_cap.push(make_tx("a"));
        assert_eq!(zero_cap.undo_depth(), 0);
    }

    #[test]
    fn buffer_position_to_byte_handles_column_overflow_and_multichunk() {
        let text = format!("{}\nbar 🌴 baz", "a".repeat(2500));
        let buffer = Buffer::from_text(&text);
        assert_eq!(buffer.line_text(1).as_deref(), Some("bar 🌴 baz"));
        assert_eq!(
            buffer.position_to_byte(Position::new(1, usize::MAX)),
            buffer.len_bytes()
        );
        assert_eq!(buffer.position_to_byte(Position::new(1, 5)), 2501 + 4);
    }
}
