# Kustomisasi

## Tema Hutan Malam & Hutan Siang

```rust
use nyawit_editor::{EditorState, Language, Theme};

let mut editor = EditorState::with_text("fn main() {}\n", Language::Rust);
editor.set_theme(Theme::hutan_malam()); // gelap, bawaan
editor.set_theme(Theme::hutan_siang()); // terang
```

| Token | Hutan Malam | Hutan Siang |
| --- | --- | --- |
| `background` | `#0b1410` | `#f7faf5` |
| `foreground` | `#d8e6d9` | `#1c2b20` |
| `accent` | `#57c76e` | `#1e7a34` |
| `gutter_background` | `#09100c` | `#eef4ea` |

Token lengkap pada `Theme`: `name`, `is_dark`, `background`, `foreground`,
`current_line`, `selection`, `cursor`, `gutter_background`, `line_number`,
`line_number_active`, `border`, `accent`, dan `syntax` (`SyntaxTheme`:
`text`, `keyword`, `string`, `number`, `comment`, `function`, `type`,
`variable`, `property`, `punctuation`, `operator`, `constant`, `attribute`,
`tag`, `error`). Warna per token: `theme.color_for(TokenKind::Keyword)`.

### Tema sendiri

Mulai dari tema bawaan lalu timpa token yang perlu:

```rust
use nyawit_editor::{Color, Theme};

let mut theme = Theme::hutan_malam();
theme.name = "Hutan Saya".into();
theme.accent = Color::from_hex("#e8c87a").unwrap();
theme.syntax.keyword = Color::rgb(0x7f, 0xdb, 0x8a);
assert!(theme.foreground.contrast_ratio(&theme.background) > 4.5);
```

`Color::from_hex` menerima `#rgb`, `#rrggbb`, `#rrggbbaa`;
`color.to_hex()`, `relative_luminance()`, dan `contrast_ratio()` membantu
menjaga keterbacaan (target ≥ 4.5:1 untuk teks).

## Ukuran dan nada komponen

```rust
use nyawit_components::{Button, Size, Tone};

let mut button = Button::new("Hapus");
button.size = Size::Small;   // Small 22px · Medium 28px · Large 34px
button.tone = Tone::Danger;  // Neutral · Accent · Success · Warning · Danger
button.disabled = true;
```

`Size` menyediakan `height()`, `padding_x()`, `font_size()`. `Tone::color(&theme)`
memetakan nada ke token tema aktif, jadi ganti tema cukup sekali di adapter.

## Props & state

Semua komponen adalah struct dengan field publik: buat dengan konstruktor
(`Button::new`, `ProgressBar::new`, `RadioGroup::from_labels`, …), lalu ubah
field (`disabled`, `loading`, `open`, `selected`, …) sebelum digambar.
Perilaku lewat metode: `toggle.flip()`, `menu.next()`, `table.sort_by(0)`,
`slider.handle_key(Key::Right)`. Contoh per komponen ada di
[halaman katalog](README.md#katalog-komponen-49).

## Keymap & action editor

```rust
use nyawit_editor::{Action, KeyCode, KeyEvent, Keymap, Modifiers};

let mut keymap = Keymap::default_keymap();
keymap.bind(
    KeyEvent::new(KeyCode::Char('s'), Modifiers::CTRL),
    Action::SelectAll,
);
assert_eq!(
    keymap.resolve(KeyEvent::new(KeyCode::Char('s'), Modifiers::CTRL)),
    Some(Action::SelectAll)
);
```

`Keymap::empty()` untuk mulai dari nol. Karakter tercetak tanpa
Ctrl/Alt/Meta selalu menjadi `Action::InsertChar`. Daftar `Action`:
gerak kursor/kata/baris/dokumen (dengan `extend` untuk selection),
`Insert`/`InsertChar`, `DeleteBackward`/`DeleteForward`, `Undo`, `Redo`,
`SelectAll`, `SelectWord`.

Tampilan pintasan untuk UI memakai `KeybindingDisplay` (macOS simbol,
Windows/Linux nama tombol) — lihat
[kolaborasi & agen](components/kolaborasi-agen.md#keybindingdisplay).

## Bahasa & highlight

`Language::Rust`, `Language::Json`, `Language::PlainText`;
`Language::from_path(path)` / `from_extension("rs")` untuk deteksi.
Fitur `tree-sitter` pada crate `nyawit-editor` mengaktifkan backend
tree-sitter; tanpa fitur itu tokenizer fallback bawaan yang dipakai.
