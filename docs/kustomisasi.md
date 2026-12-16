# Kustomisasi

## Tema Hutan Malam & Hutan Siang

Dua preset tema bawaan tersedia di `nyawit-editor-theme` (diekspor ulang di `nyawit_editor::Theme`):

```rust
use nyawit_editor::{EditorState, Language, Theme};

let mut editor = EditorState::with_text("fn main() {}\n", Language::Rust);
editor.set_theme(Theme::hutan_malam()); // mode gelap (bawaan)
editor.set_theme(Theme::hutan_siang()); // mode terang
```

| Token Utama | Hutan Malam | Hutan Siang |
| --- | --- | --- |
| `background` | `#0b1410` | `#f7faf5` |
| `foreground` | `#d8e6d9` | `#1c2b20` |
| `accent` | `#57c76e` | `#1e7a34` |
| `gutter_background` | `#09100c` | `#eef4ea` |

Daftar token pada `Theme`: `name`, `is_dark`, `background`, `foreground`, `current_line`, `selection`, `cursor`, `gutter_background`, `line_number`, `line_number_active`, `border`, `accent`, serta `syntax` (`SyntaxTheme`: `text`, `keyword`, `string`, `number`, `comment`, `function`, `type`, `variable`, `property`, `punctuation`, `operator`, `constant`, `attribute`, `tag`, `error`).

### Membuat Tema Turunan

```rust
use nyawit_editor::{Color, Theme};

let mut theme = Theme::hutan_malam();
theme.name = "Hutan Senja".into();
theme.accent = Color::from_hex("#e8c87a").unwrap();
theme.syntax.keyword = Color::rgb(0x7f, 0xdb, 0x8a);
assert!(theme.foreground.contrast_ratio(&theme.background) > 4.5);
```

`Color::from_hex` mendukung `#rgb`, `#rrggbb`, dan `#rrggbbaa`, disertai utilitas `to_hex()`, `relative_luminance()`, serta `contrast_ratio()`.

## Ukuran dan Nada Komponen

```rust
use nyawit_components::{Button, Size, Tone};

let button = Button {
    label: "Hapus".into(),
    size: Size::Small,  // Small (22px), Medium (28px), Large (34px)
    tone: Tone::Danger, // Neutral, Accent, Success, Warning, Danger
    disabled: true,
    loading: false,
};
assert!(!button.is_enabled());
```

`Size` menyediakan `.height()`, `.padding_x()`, dan `.font_size()`. `Tone::color(&theme)` memetakan nada semantik ke palet tema aktif secara otomatis.

## Keymap & Action Editor

```rust
use nyawit_editor::{Action, KeyCode, KeyEvent, Keymap, Modifiers};

let mut keymap = Keymap::default_keymap();
keymap.bind(
    KeyEvent::new(KeyCode::Char('a'), Modifiers::CTRL),
    Action::SelectAll,
);
assert_eq!(
    keymap.resolve(KeyEvent::new(KeyCode::Char('a'), Modifiers::CTRL)),
    Some(Action::SelectAll)
);
```

- Gunakan `Keymap::empty()` jika ingin menyusun pintasan dari awal.
- Untuk menampilkan pintasan ke UI pengguna sesuai OS target, gunakan [`KeybindingDisplay`](components/kolaborasi-agen.md#keybindingdisplay).

## Pemilihan Bahasa & Highlighter

`Language::Rust`, `Language::Json`, dan `Language::PlainText` dapat dideteksi otomatis lewat `Language::from_path(path)` atau `Language::from_extension("rs")`. Aktifkan fitur `tree-sitter` pada crate `nyawit-editor` bila menginginkan backend tree-sitter penuh.
