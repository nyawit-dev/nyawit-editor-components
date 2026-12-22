//! Model perintah gambar katalog komponen + editor untuk adapter GPUI.
//!
//! Adapter menerjemahkan model komponen framework-agnostic menjadi daftar
//! [`PaintCommand`] berkoordinat logis dengan warna tema Hutan. Lapisan
//! jendela GPUI yang sesungguhnya tinggal menjalankan perintah ini;
//! demo terminal memakai daftar yang sama sebagai bukti layout.

use nyawit_editor_theme::{Color, Theme};

/// Persegi logis.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    /// Kiri.
    pub x: f32,
    /// Atas.
    pub y: f32,
    /// Lebar.
    pub width: f32,
    /// Tinggi.
    pub height: f32,
}

impl Rect {
    /// Membuat persegi.
    pub const fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }
}

/// Satu perintah gambar.
#[derive(Debug, Clone, PartialEq)]
pub enum PaintCommand {
    /// Isi persegi dengan warna, radius sudut logis.
    FillRect {
        /// Area.
        rect: Rect,
        /// Warna isi.
        color: Color,
        /// Radius sudut.
        radius: f32,
    },
    /// Garis tepi persegi.
    Border {
        /// Area.
        rect: Rect,
        /// Warna garis.
        color: Color,
        /// Radius sudut.
        radius: f32,
    },
    /// Teks pada posisi.
    Text {
        /// Posisi kiri-atas.
        x: f32,
        /// Posisi atas.
        y: f32,
        /// Isi teks.
        text: String,
        /// Warna teks.
        color: Color,
        /// Ukuran font logis.
        size: f32,
    },
    /// Lingkaran (avatar, spinner, titik diagnostik).
    Circle {
        /// Pusat x.
        cx: f32,
        /// Pusat y.
        cy: f32,
        /// Jari-jari.
        radius: f32,
        /// Warna isi.
        color: Color,
    },
}

/// Nama seluruh komponen katalog, urutan showcase.
pub const CATALOG: &[&str] = &[
    "Label",
    "Icon",
    "Divider",
    "Avatar",
    "Chip",
    "Button",
    "IconButton",
    "Toggle",
    "Tooltip",
    "Tab",
    "TabBar",
    "List",
    "TreeView",
    "Scrollbar",
    "Dropdown",
    "ContextMenu",
    "Popover",
    "Modal",
    "Notification",
    "Banner",
    "Callout",
    "DataTable",
    "TextField",
    "Checkbox",
    "Switch",
    "ProgressBar",
    "Spinner",
    "Slider",
    "RadioGroup",
    "SegmentedControl",
    "Breadcrumb",
    "Pagination",
    "Accordion",
    "Splitter",
    "Thumbnail",
    "MarkdownPreview",
    "Facepile",
    "ParticipantAvatar",
    "AgentPanel",
    "KeybindingDisplay",
    "DiagnosticIndicator",
    "GitStatusIndicator",
    "GitLogGraph",
    "Gutter",
    "Minimap",
    "InlineDiagnostics",
    "CompletionPopup",
    "HoverPopup",
    "FindReplaceBar",
    "CodeEditor",
];

/// Menggambar showcase seluruh katalog: latar, kartu per komponen, label.
pub fn paint_showcase(theme: &Theme, width: f32) -> Vec<PaintCommand> {
    let columns = 4usize;
    let gap = 12.0;
    let card_w = ((width - gap * (columns as f32 + 1.0)) / columns as f32).max(80.0);
    let card_h = 64.0;
    let rows = CATALOG.len().div_ceil(columns);
    let height = gap + rows as f32 * (card_h + gap);
    let mut commands = vec![PaintCommand::FillRect {
        rect: Rect::new(0.0, 0.0, width, height),
        color: theme.background,
        radius: 0.0,
    }];
    for (index, name) in CATALOG.iter().enumerate() {
        let col = (index % columns) as f32;
        let row = (index / columns) as f32;
        let x = gap + col * (card_w + gap);
        let y = gap + row * (card_h + gap);
        let rect = Rect::new(x, y, card_w, card_h);
        commands.push(PaintCommand::FillRect {
            rect,
            color: theme.current_line,
            radius: 8.0,
        });
        commands.push(PaintCommand::Border {
            rect,
            color: theme.border,
            radius: 8.0,
        });
        commands.push(PaintCommand::Circle {
            cx: x + 18.0,
            cy: y + 20.0,
            radius: 7.0,
            color: theme.accent,
        });
        commands.push(PaintCommand::Text {
            x: x + 12.0,
            y: y + 36.0,
            text: (*name).to_owned(),
            color: theme.foreground,
            size: 13.0,
        });
    }
    commands
}

/// Menggambar editor: gutter nomor baris, teks baris, kursor, minimap.
pub fn paint_editor(
    theme: &Theme,
    lines: &[String],
    cursor_line: usize,
    width: f32,
    height: f32,
) -> Vec<PaintCommand> {
    let gutter_w = 48.0;
    let minimap_w = 64.0;
    let line_h = 20.0;
    let mut commands = vec![
        PaintCommand::FillRect {
            rect: Rect::new(0.0, 0.0, width, height),
            color: theme.background,
            radius: 0.0,
        },
        PaintCommand::FillRect {
            rect: Rect::new(0.0, 0.0, gutter_w, height),
            color: theme.gutter_background,
            radius: 0.0,
        },
        PaintCommand::FillRect {
            rect: Rect::new(width - minimap_w, 0.0, minimap_w, height),
            color: theme.current_line,
            radius: 0.0,
        },
    ];
    for (index, line) in lines.iter().enumerate() {
        let y = index as f32 * line_h;
        if y + line_h > height {
            break;
        }
        if index == cursor_line {
            commands.push(PaintCommand::FillRect {
                rect: Rect::new(gutter_w, y, width - gutter_w - minimap_w, line_h),
                color: theme.current_line,
                radius: 0.0,
            });
            commands.push(PaintCommand::FillRect {
                rect: Rect::new(gutter_w + 8.0, y + 3.0, 2.0, line_h - 6.0),
                color: theme.cursor,
                radius: 0.0,
            });
        }
        commands.push(PaintCommand::Text {
            x: 8.0,
            y: y + 4.0,
            text: format!("{}", index + 1),
            color: if index == cursor_line {
                theme.line_number_active
            } else {
                theme.line_number
            },
            size: 12.0,
        });
        commands.push(PaintCommand::Text {
            x: gutter_w + 12.0,
            y: y + 4.0,
            text: line.clone(),
            color: theme.foreground,
            size: 13.0,
        });
        let mini_w = (line.chars().count() as f32 * 1.5).min(minimap_w - 8.0);
        if mini_w > 0.0 {
            commands.push(PaintCommand::FillRect {
                rect: Rect::new(width - minimap_w + 4.0, y / 4.0, mini_w, 2.0),
                color: theme.accent,
                radius: 1.0,
            });
        }
    }
    commands
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn showcase_covers_entire_catalog() {
        let theme = Theme::hutan_malam();
        let commands = paint_showcase(&theme, 960.0);
        let labels: Vec<&str> = commands
            .iter()
            .filter_map(|command| match command {
                PaintCommand::Text { text, .. } => Some(text.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(labels.len(), CATALOG.len());
        assert!(labels.contains(&"FindReplaceBar"));
        assert!(labels.contains(&"CodeEditor"));
    }

    #[test]
    fn editor_paints_gutter_cursor_minimap() {
        let theme = Theme::hutan_siang();
        let lines = vec!["fn main() {}".to_owned(), "let x = 1;".to_owned()];
        let commands = paint_editor(&theme, &lines, 1, 800.0, 400.0);
        assert!(commands.iter().any(|command| matches!(
            command,
            PaintCommand::FillRect { color, .. } if *color == theme.cursor
        )));
        assert!(commands.len() > 8);
    }
}
