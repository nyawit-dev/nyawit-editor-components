//! Facade komponen editor Nyawit.
//!
//! [`EditorState`] menggabungkan buffer, selection, undo/redo, highlight, dan
//! tema menjadi satu entitas yang digerakkan oleh [`Action`]. Adapter UI
//! (GPUI, terminal, atau lainnya) menerjemahkan input native menjadi action,
//! menerapkan action ke state, lalu menggambar ulang dari state. Crate ini
//! adalah library komponen, bukan aplikasi.

#![warn(missing_docs)]

use std::path::Path;

pub use nyawit_editor_core::{Buffer, EditError, Position, Selection, SelectionSet};
pub use nyawit_editor_highlight::{HighlightSpan, Highlighter, Language};
pub use nyawit_editor_theme::{Color, Density, Theme, TokenKind};

/// Perintah tingkat editor yang diterapkan ke [`EditorState`].
///
/// Action adalah kosakata bersama antara keymap, menu, command palette, dan
/// adapter UI: semuanya menghasilkan action yang sama.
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

/// State editor lengkap: buffer, selection, highlight, dan tema.
#[derive(Debug, Clone)]
pub struct EditorState {
    buffer: Buffer,
    selection: Selection,
    highlighter: Highlighter,
    theme: Theme,
    highlights: Vec<HighlightSpan>,
    highlights_dirty: bool,
    goal_column: Option<usize>,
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
        Self {
            buffer: Buffer::from_text(text),
            selection: Selection::default(),
            highlighter: Highlighter::new(language),
            theme: Theme::hutan_malam(),
            highlights: Vec::new(),
            highlights_dirty: true,
            goal_column: None,
        }
    }

    /// Membuat editor dari teks dan path berkas untuk deteksi bahasa.
    pub fn with_text_for_path(text: &str, path: &Path) -> Self {
        Self::with_text(text, Language::from_path(path))
    }

    /// Mengganti seluruh isi dokumen dan mengosongkan riwayat.
    pub fn set_text(&mut self, text: &str) {
        self.buffer = Buffer::from_text(text);
        self.selection = Selection::default();
        self.goal_column = None;
        self.highlights_dirty = true;
    }

    /// Seluruh teks dokumen.
    pub fn text(&self) -> String {
        self.buffer.text()
    }

    /// Buffer di balik editor.
    pub fn buffer(&self) -> &Buffer {
        &self.buffer
    }

    /// Selection saat ini.
    pub fn selection(&self) -> Selection {
        self.selection
    }

    /// Mengatur selection, dijepit ke dalam dokumen.
    pub fn set_selection(&mut self, selection: Selection) {
        let len = self.buffer.len_bytes();
        self.selection = Selection::new(selection.anchor.min(len), selection.head.min(len));
        self.goal_column = None;
    }

    /// Teks yang sedang dipilih.
    pub fn selected_text(&self) -> String {
        self.buffer
            .slice(self.selection.range())
            .unwrap_or_default()
    }

    /// Posisi baris/kolom kursor.
    pub fn cursor_position(&self) -> Position {
        self.buffer.byte_to_position(self.selection.head)
    }

    /// Bahasa dokumen.
    pub fn language(&self) -> Language {
        self.highlighter.language()
    }

    /// Mengganti bahasa dan menandai highlight kotor.
    pub fn set_language(&mut self, language: Language) {
        self.highlighter.set_language(language);
        self.highlights_dirty = true;
    }

    /// Tema saat ini.
    pub fn theme(&self) -> &Theme {
        &self.theme
    }

    /// Mengganti tema.
    pub fn set_theme(&mut self, theme: Theme) {
        self.theme = theme;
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
        self.highlights = self.highlighter.highlight(&text);
        self.highlights_dirty = false;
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
    pub fn apply(&mut self, action: Action) -> EditorEffect {
        let selection_before = self.selection;
        let version_before = self.buffer.version();
        let is_vertical = matches!(action, Action::MoveUp { .. } | Action::MoveDown { .. });
        match action {
            Action::MoveLeft { extend } => self.move_horizontal(-1, extend),
            Action::MoveRight { extend } => self.move_horizontal(1, extend),
            Action::MoveUp { extend } => self.move_vertical(-1, extend),
            Action::MoveDown { extend } => self.move_vertical(1, extend),
            Action::MoveWordLeft { extend } => {
                let target = self.word_boundary_before(self.selection.head);
                self.move_to(target, extend);
            }
            Action::MoveWordRight { extend } => {
                let target = self.word_boundary_after(self.selection.head);
                self.move_to(target, extend);
            }
            Action::MoveLineStart { extend } => {
                let position = self.cursor_position();
                let target = self
                    .buffer
                    .line_range(position.line)
                    .map_or(0, |range| range.start);
                self.move_to(target, extend);
            }
            Action::MoveLineEnd { extend } => {
                let position = self.cursor_position();
                let target = self
                    .buffer
                    .line_range(position.line)
                    .map_or(0, |range| range.end);
                self.move_to(target, extend);
            }
            Action::MoveDocumentStart { extend } => self.move_to(0, extend),
            Action::MoveDocumentEnd { extend } => {
                let target = self.buffer.len_bytes();
                self.move_to(target, extend);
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
                    if let Some(selection) = transaction.selection_before {
                        self.selection = selection;
                    }
                    self.highlights_dirty = true;
                }
            }
            Action::Redo => {
                if let Some(transaction) = self.buffer.redo() {
                    if let Some(selection) = transaction.selection_after {
                        self.selection = selection;
                    }
                    self.highlights_dirty = true;
                }
            }
            Action::SelectAll => {
                self.selection = Selection::new(0, self.buffer.len_bytes());
            }
            Action::SelectWord => {
                let start = self.word_boundary_before(self.selection.head);
                let end = self.word_boundary_after(self.selection.head);
                if start < end {
                    self.selection = Selection::new(start, end);
                }
            }
        }
        if !is_vertical {
            self.goal_column = None;
        }
        EditorEffect {
            text_changed: self.buffer.version() != version_before,
            selection_changed: self.selection != selection_before,
        }
    }

    fn move_to(&mut self, target: usize, extend: bool) {
        self.selection = if extend {
            self.selection.extend_to(target)
        } else {
            Selection::cursor(target)
        };
    }

    fn move_horizontal(&mut self, direction: i32, extend: bool) {
        self.goal_column = None;
        if !extend && !self.selection.is_empty() {
            self.selection = if direction < 0 {
                self.selection.collapsed_to_start()
            } else {
                self.selection.collapsed_to_end()
            };
            return;
        }
        let head = self.selection.head;
        let target = if direction < 0 {
            self.buffer.prev_char_boundary(head)
        } else {
            self.buffer.next_char_boundary(head)
        };
        self.move_to(target, extend);
    }

    fn move_vertical(&mut self, direction: i32, extend: bool) {
        let position = self.cursor_position();
        let goal = self.goal_column.unwrap_or(position.column);
        let target_line = if direction < 0 {
            position.line.saturating_sub(1)
        } else {
            (position.line + 1).min(self.buffer.line_count().saturating_sub(1))
        };
        if target_line == position.line {
            let target = if direction < 0 {
                self.buffer
                    .line_range(position.line)
                    .map_or(0, |range| range.start)
            } else {
                self.buffer
                    .line_range(position.line)
                    .map_or(0, |range| range.end)
            };
            self.move_to(target, extend);
            self.goal_column = Some(goal);
            return;
        }
        let target = self
            .buffer
            .position_to_byte(Position::new(target_line, goal));
        self.move_to(target, extend);
        self.goal_column = Some(goal);
    }

    fn insert_text(&mut self, text: &str) {
        if text.is_empty() && self.selection.is_empty() {
            return;
        }
        let range = self.selection.range();
        let after = Selection::cursor(range.start + text.len());
        if self
            .buffer
            .replace(range, text, Some(self.selection), Some(after))
            .is_ok()
        {
            self.selection = after;
            self.highlights_dirty = true;
            self.goal_column = None;
        }
    }

    fn delete_backward(&mut self) {
        let range = if self.selection.is_empty() {
            let head = self.selection.head;
            if head == 0 {
                return;
            }
            self.buffer.prev_char_boundary(head)..head
        } else {
            self.selection.range()
        };
        let after = Selection::cursor(range.start);
        if self
            .buffer
            .delete(range, Some(self.selection), Some(after))
            .is_ok()
        {
            self.selection = after;
            self.highlights_dirty = true;
            self.goal_column = None;
        }
    }

    fn delete_forward(&mut self) {
        let range = if self.selection.is_empty() {
            let head = self.selection.head;
            if head >= self.buffer.len_bytes() {
                return;
            }
            head..self.buffer.next_char_boundary(head)
        } else {
            self.selection.range()
        };
        let after = Selection::cursor(range.start);
        if self
            .buffer
            .delete(range, Some(self.selection), Some(after))
            .is_ok()
        {
            self.selection = after;
            self.highlights_dirty = true;
            self.goal_column = None;
        }
    }

    fn word_boundary_before(&self, offset: usize) -> usize {
        let text = self.buffer.text();
        let mut index = offset.min(text.len());
        let mut seen_word = false;
        while index > 0 {
            let prev = self.buffer.prev_char_boundary(index);
            let ch = text[prev..index].chars().next().unwrap_or('\0');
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

    fn word_boundary_after(&self, offset: usize) -> usize {
        let text = self.buffer.text();
        let mut index = offset.min(text.len());
        let mut seen_word = false;
        while index < text.len() {
            let ch = text[index..].chars().next().unwrap_or('\0');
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

fn is_word_char(ch: char) -> bool {
    ch == '_' || ch.is_alphanumeric()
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

/// Peta tombol ke action.
///
/// Karakter yang dapat dicetak tanpa Ctrl, Alt, atau Meta selalu menjadi
/// [`Action::InsertChar`] walaupun tidak ada ikatan eksplisitnya.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Keymap {
    bindings: Vec<KeyBinding>,
}

impl Default for Keymap {
    fn default() -> Self {
        Self::default_keymap()
    }
}

impl Keymap {
    /// Keymap kosong.
    pub fn empty() -> Self {
        Self {
            bindings: Vec::new(),
        }
    }

    /// Keymap bawaan bergaya editor umum.
    pub fn default_keymap() -> Self {
        let mut keymap = Self::empty();
        let plain = [
            (KeyCode::Left, Action::MoveLeft { extend: false }),
            (KeyCode::Right, Action::MoveRight { extend: false }),
            (KeyCode::Up, Action::MoveUp { extend: false }),
            (KeyCode::Down, Action::MoveDown { extend: false }),
            (KeyCode::Home, Action::MoveLineStart { extend: false }),
            (KeyCode::End, Action::MoveLineEnd { extend: false }),
            (KeyCode::Backspace, Action::DeleteBackward),
            (KeyCode::Delete, Action::DeleteForward),
            (KeyCode::Enter, Action::Insert("\n".to_owned())),
            (KeyCode::Tab, Action::Insert("\t".to_owned())),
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
        ];
        for (code, action) in shifted {
            keymap.bind(KeyEvent::new(code, Modifiers::SHIFT), action);
        }
        let controlled = [
            (KeyCode::Char('a'), Action::SelectAll),
            (KeyCode::Char('z'), Action::Undo),
            (KeyCode::Char('y'), Action::Redo),
            (KeyCode::Left, Action::MoveWordLeft { extend: false }),
            (KeyCode::Right, Action::MoveWordRight { extend: false }),
            (KeyCode::Home, Action::MoveDocumentStart { extend: false }),
            (KeyCode::End, Action::MoveDocumentEnd { extend: false }),
        ];
        for (code, action) in controlled {
            keymap.bind(KeyEvent::new(code, Modifiers::CTRL), action);
        }
        keymap.bind(
            KeyEvent::new(KeyCode::Char('z'), Modifiers::CTRL_SHIFT),
            Action::Redo,
        );
        keymap.bind(
            KeyEvent::new(KeyCode::Left, Modifiers::CTRL_SHIFT),
            Action::MoveWordLeft { extend: true },
        );
        keymap.bind(
            KeyEvent::new(KeyCode::Right, Modifiers::CTRL_SHIFT),
            Action::MoveWordRight { extend: true },
        );
        keymap
    }

    /// Semua ikatan tombol.
    pub fn bindings(&self) -> &[KeyBinding] {
        &self.bindings
    }

    /// Mengikat tombol ke action, menggantikan ikatan lama untuk tombol itu.
    pub fn bind(&mut self, key: KeyEvent, action: Action) {
        if let Some(binding) = self.bindings.iter_mut().find(|binding| binding.key == key) {
            binding.action = action;
        } else {
            self.bindings.push(KeyBinding { key, action });
        }
    }

    /// Mencari action untuk satu peristiwa tombol.
    pub fn resolve(&self, key: KeyEvent) -> Option<Action> {
        if let Some(binding) = self.bindings.iter().find(|binding| binding.key == key) {
            return Some(binding.action.clone());
        }
        if let KeyCode::Char(ch) = key.code {
            if !key.modifiers.ctrl && !key.modifiers.alt && !key.modifiers.meta {
                return Some(Action::InsertChar(ch));
            }
        }
        None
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
}
