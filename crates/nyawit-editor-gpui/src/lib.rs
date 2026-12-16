//! Render GPUI native untuk komponen + editor Nyawit.
//!
//! Crate ini menggambar katalog 67 komponen `nyawit-components` dan
//! editor kode sebagai element GPUI sungguhan (gpui 0.3) dengan warna
//! tema Hutan dari `nyawit-editor-theme`: lihat [`ShowcaseView`] dan
//! [`run_showcase`] untuk jendela showcase-nya (binary
//! `nyawit-showcase` di `examples/showcase/`).
//!
//! Lapisan modelnya tetap ada untuk adapter lain: [`GpuiEditorAdapter`]
//! (baris terlihat + span highlight + kursor) dan [`paint`]
//! (perintah gambar katalog/editor). Crate ini sengaja di luar
//! `default-members` workspace agar build crate inti tetap ringan
//! tanpa pustaka sistem grafis. Tidak ada kode Zed yang disalin ke
//! repo ini; GPUI dipakai sebagai dependensi crates.io (Apache-2.0).

#![warn(missing_docs)]

use std::ops::Range;

pub mod component_examples;
pub mod paint;
pub mod view;

pub use view::{run_showcase, theme_color, ShowcaseView};

use nyawit_components::style::{ComponentState, ComponentStyle, Padding, ResolvedStyle};
pub use nyawit_editor::{
    Action, EditorEffect, EditorSettings, EditorState, FindQuery, FindState, FoldRange, FoldState,
    HighlightSpan, KeyCode, KeyEvent, Keymap, Language, LanguageId, LanguageRegistry, Position,
    Selection, Theme, TokenKind,
};
use nyawit_editor_theme::Color;

/// Satu baris yang siap digambar element editor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisibleLine {
    /// Nomor baris berbasis nol.
    pub number: usize,
    /// Range byte baris di dokumen, tanpa newline.
    pub range: Range<usize>,
    /// Teks baris tanpa newline.
    pub text: String,
    /// Span highlight yang beririsan dengan baris ini, dalam offset dokumen.
    pub spans: Vec<HighlightSpan>,
    /// Apakah kursor berada di baris ini.
    pub is_cursor_line: bool,
    /// Offset byte semua kursor (multi-kursor) di baris ini.
    pub cursor_offsets: Vec<usize>,
    /// Apakah baris ini kepala wilayah yang sedang dilipat.
    pub is_folded: bool,
    /// Apakah baris ini bisa dilipat.
    pub is_foldable: bool,
}

/// Model element editor: yang dibutuhkan lapisan gambar dari state.
///
/// Implementasi GPUI nanti membungkus model ini dalam element-nya sendiri;
/// demo terminal memakai bentuk yang sama untuk menggambar ANSI.
pub trait EditorElementModel {
    /// Baris yang terlihat menurut posisi gulir dan tinggi viewport.
    fn visible_lines(&mut self) -> Vec<VisibleLine>;
    /// Posisi baris/kolom kursor.
    fn cursor_position(&self) -> Position;
    /// Menerapkan action ke entitas editor.
    fn handle_action(&mut self, action: Action) -> EditorEffect;
}

/// Adapter editor untuk GPUI: entitas state, keymap, dan viewport.
#[derive(Debug, Clone)]
pub struct GpuiEditorAdapter {
    state: EditorState,
    keymap: Keymap,
    scroll_line: usize,
    visible_line_count: usize,
}

impl GpuiEditorAdapter {
    /// Membuat adapter dari state editor.
    pub fn new(state: EditorState) -> Self {
        Self {
            state,
            keymap: Keymap::default_keymap(),
            scroll_line: 0,
            visible_line_count: 40,
        }
    }

    /// Membuat adapter berisi teks untuk bahasa tertentu.
    pub fn with_text(text: &str, language: Language) -> Self {
        Self::new(EditorState::with_text(text, language))
    }

    /// State editor di balik adapter.
    pub fn state(&self) -> &EditorState {
        &self.state
    }

    /// State editor yang bisa diubah.
    pub fn state_mut(&mut self) -> &mut EditorState {
        &mut self.state
    }

    /// Keymap adapter.
    pub fn keymap(&self) -> &Keymap {
        &self.keymap
    }

    /// Baris pertama yang terlihat.
    pub fn scroll_line(&self) -> usize {
        self.scroll_line
    }

    /// Mengatur baris pertama yang terlihat.
    pub fn set_scroll_line(&mut self, line: usize) {
        self.scroll_line = line.min(self.state.buffer().line_count().saturating_sub(1));
    }

    /// Menggulir viewport sebesar `delta` baris tanpa memindahkan kursor.
    pub fn scroll_by(&mut self, delta: isize) {
        let max_line = self.state.buffer().line_count().saturating_sub(1) as isize;
        let next = (self.scroll_line as isize + delta).clamp(0, max_line);
        self.scroll_line = next as usize;
    }

    /// Mengatur jumlah baris yang muat di viewport.
    pub fn set_visible_line_count(&mut self, count: usize) {
        self.visible_line_count = count.max(1);
    }

    /// Menerapkan peristiwa tombol lewat keymap.
    ///
    /// Mengembalikan `None` bila tombol tidak terikat ke action apa pun.
    pub fn handle_key(&mut self, key: KeyEvent) -> Option<EditorEffect> {
        let action = self.keymap.resolve(key)?;
        Some(self.handle_action(action))
    }

    fn ensure_cursor_visible(&mut self) {
        let line = self.state.cursor_position().line;
        if line < self.scroll_line {
            self.scroll_line = line;
        } else if line >= self.scroll_line + self.visible_line_count {
            self.scroll_line = line + 1 - self.visible_line_count;
        }
    }
}

/// CodeEditor ikut jalur kustomisasi per-komponen yang sama dengan
/// katalog: override warna/bentuk/padding/font/scale/density lewat
/// `adapter.styled()` dari `nyawit_components::StyleExt`.
impl ComponentStyle for GpuiEditorAdapter {
    fn base_style(&self, theme: &Theme, _state: ComponentState) -> ResolvedStyle {
        ResolvedStyle::background(theme)
            .with_padding(Padding::all(12.0))
            .with_font_size(13.0)
            .with_border(Some(theme.border))
    }
}

impl EditorElementModel for GpuiEditorAdapter {
    fn visible_lines(&mut self) -> Vec<VisibleLine> {
        let highlights = self.state.highlights().to_vec();
        let cursor_line = self.state.cursor_position().line;
        let selections: Vec<Selection> = self.state.selections().to_vec();
        let fold_ranges = self.state.fold_state().ranges().to_vec();
        let folded: Vec<usize> = self.state.fold_state().folded_lines().collect();
        let last =
            (self.scroll_line + self.visible_line_count).min(self.state.buffer().line_count());
        (self.scroll_line..last)
            .filter(|number| {
                !fold_ranges
                    .iter()
                    .any(|range| folded.contains(&range.start_line) && range.hides(*number))
            })
            .filter_map(|number| {
                let range = self.state.buffer().line_range(number)?;
                let text = self.state.buffer().line_text(number)?;
                let spans = highlights
                    .iter()
                    .filter(|span| span.range.start < range.end && span.range.end > range.start)
                    .cloned()
                    .collect();
                let cursor_offsets: Vec<usize> = selections
                    .iter()
                    .map(|selection| selection.head)
                    .filter(|head| *head >= range.start && *head <= range.end)
                    .collect();
                Some(VisibleLine {
                    number,
                    is_cursor_line: number == cursor_line || !cursor_offsets.is_empty(),
                    cursor_offsets,
                    is_folded: folded.contains(&number),
                    is_foldable: fold_ranges.iter().any(|range| range.start_line == number),
                    range,
                    text,
                    spans,
                })
            })
            .collect()
    }

    fn cursor_position(&self) -> Position {
        self.state.cursor_position()
    }

    fn handle_action(&mut self, action: Action) -> EditorEffect {
        let effect = self.state.apply(action);
        self.ensure_cursor_visible();
        effect
    }
}

/// Mengubah warna tema menjadi komponen RGBA `f32` untuk lapisan grafis.
pub fn color_to_rgba_f32(color: Color) -> [f32; 4] {
    [
        f32::from(color.r) / 255.0,
        f32::from(color.g) / 255.0,
        f32::from(color.b) / 255.0,
        f32::from(color.a) / 255.0,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn visible_lines_carry_spans_and_cursor_flag() {
        let mut adapter = GpuiEditorAdapter::with_text("fn main() {}\nlet x = 1;", Language::Rust);
        adapter.set_visible_line_count(10);
        let lines = adapter.visible_lines();
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0].text, "fn main() {}");
        assert!(lines[0].is_cursor_line);
        assert!(!lines[1].is_cursor_line);
        assert!(lines[0]
            .spans
            .iter()
            .any(|span| span.kind == TokenKind::Keyword));
    }

    #[test]
    fn viewport_follows_cursor() {
        let text = (0..50)
            .map(|number| format!("baris {number}"))
            .collect::<Vec<_>>()
            .join("\n");
        let mut adapter = GpuiEditorAdapter::with_text(&text, Language::PlainText);
        adapter.set_visible_line_count(5);
        adapter.handle_action(Action::MoveDocumentEnd { extend: false });
        assert_eq!(adapter.scroll_line(), 45);
        let lines = adapter.visible_lines();
        assert_eq!(lines.len(), 5);
        assert_eq!(lines[4].number, 49);
    }

    #[test]
    fn keys_flow_through_keymap() {
        let mut adapter = GpuiEditorAdapter::with_text("", Language::PlainText);
        let effect = adapter
            .handle_key(KeyEvent::plain(KeyCode::Char('x')))
            .expect("karakter terikat");
        assert!(effect.text_changed);
        assert_eq!(adapter.state().text(), "x");
        let effect = adapter
            .handle_key(KeyEvent::plain(KeyCode::Escape))
            .expect("escape menyisakan kursor primer");
        assert!(!effect.text_changed);
        assert_eq!(adapter.state().text(), "x");
    }

    #[test]
    fn visible_lines_carry_multi_cursor_and_folds() {
        let mut adapter =
            GpuiEditorAdapter::with_text("fn main() {\n    tanam();\n}\n", Language::Rust);
        adapter.set_visible_line_count(10);
        adapter.state_mut().add_cursor(15);
        let lines = adapter.visible_lines();
        assert_eq!(lines.len(), 4);
        assert!(lines[0].is_foldable);
        assert_eq!(lines[1].cursor_offsets, vec![15]);
        adapter.state_mut().toggle_fold(0);
        let lines = adapter.visible_lines();
        assert_eq!(
            lines.iter().map(|line| line.number).collect::<Vec<_>>(),
            vec![0, 2, 3]
        );
        assert!(lines[0].is_folded);
    }

    #[test]
    fn color_conversion() {
        assert_eq!(
            color_to_rgba_f32(Color::rgb(255, 0, 128)),
            [1.0, 0.0, 128.0 / 255.0, 1.0]
        );
    }
}
