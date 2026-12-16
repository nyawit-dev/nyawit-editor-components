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
    size: Size::Small,
    tone: Tone::Danger, // Neutral, Accent, Success, Warning, Danger
    disabled: true,
    ..Button::filled("Hapus")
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

Bahasa bawaan: Rust, JSON, Kotlin, TypeScript, JavaScript, Python, Markdown, YAML, TOML, dan Plain Text. Deteksi otomatis lewat `Language::from_path(path)`, `Language::from_extension("kt")`, atau registry (`registry.detect_for_path(path)`), yang juga mengenali bahasa custom. Grammar tree-sitter tersedia per bahasa di balik fitur Cargo pada crate `nyawit-editor`/`nyawit-editor-highlight`: `tree-sitter` (Rust + JSON), `tree-sitter-python`, `tree-sitter-javascript`, `tree-sitter-typescript`, `tree-sitter-yaml`, `tree-sitter-toml`, atau `tree-sitter-all`. Tanpa grammar, tokenizer fallback dari konfigurasi bahasa tetap bekerja penuh. Rincian jalur tiap bahasa ada di [editor.md](editor.md#bahasa-bawaan).

## Bahasa Custom & Override Capture

Bahasa adalah data terdaftar di `LanguageRegistry`: daftarkan definisi sendiri (ekstensi, konfigurasi komentar/bracket/indent, aturan tokenizer, injection, grammar + query tree-sitter opsional) tanpa mengubah kode library, lalu pakai lewat `EditorState::with_registry`. Warna sintaksis bisa ditimpa per capture standar (`@keyword`, `@string`, `@function.call`, …) tanpa mengubah tema; override induk berlaku untuk turunannya.

```rust
use std::sync::Arc;
use nyawit_editor::{
    Color, EditorState, LanguageConfig, LanguageDefinition, LanguageId, LanguageRegistry,
    TokenRule,
};

let mut registry = LanguageRegistry::with_builtins();
let mut config = LanguageConfig::default();
config.keywords = vec!["tanam".to_owned()];
config.line_comments = vec!["--".to_owned()];
registry
    .register(
        LanguageDefinition::new("sawit", "Sawit")
            .with_extensions(["swt"])
            .with_config(config)
            .with_rule(TokenRule::words(["hutan"], "tag")),
    )
    .unwrap();
registry.set_capture_override("keyword", Color::rgb(255, 0, 128));

let mut editor = EditorState::with_registry(
    "tanam hutan -- jaga\n",
    Arc::new(registry),
    LanguageId::new("sawit"),
);
let keyword = editor
    .highlights()
    .iter()
    .find(|span| span.capture.as_str() == "keyword")
    .unwrap()
    .clone();
assert_eq!(editor.span_color(&keyword), Color::rgb(255, 0, 128));
```

Contoh lengkap terverifikasi compiler ada di `examples/demo/src/bin/docs_examples.rs` (`contoh_bahasa_custom`, `contoh_override_capture`).

## Kustomisasi Per-Komponen Dinamis (ala Material 3)

Setiap komponen dari 67 katalog bisa disesuaikan per-instance tanpa mengubah tema global, seperti parameter `colors`/`shape`/`contentPadding`/`elevation` pada komponen Material 3 di Compose. Bungkus komponen dengan `.styled()` (dari `StyleExt`), lalu rantai builder-nya:

```rust
use nyawit_components::style::{ComponentState, Padding, StyleExt};
use nyawit_components::Button;
use nyawit_editor_theme::{Color, Theme};

let theme = Theme::hutan_malam();
let ungu = Color::rgb(0x7C, 0x3A, 0xED);
let tombol = Button::filled("Simpan")
    .styled()
    .background(ungu)
    .hover_background(Color::rgb(0xE8, 0x6B, 0x1E))
    .disabled_background(Color::rgb(0x55, 0x55, 0x55))
    .shape(8.0)
    .content_padding(Padding::symmetric(32.0, 12.0))
    .height(56.0)
    .font_size(18.0)
    .elevation(4.0)
    .alpha(0.95);
let gaya = tombol.resolve(&theme, ComponentState::Enabled);
assert_eq!(gaya.background, ungu);
assert_eq!(gaya.height, Some(56.0));
```

Yang bisa dioverride per komponen:

- **Warna per keadaan**: `background`/`foreground`/`border`/`no_border` untuk enabled, plus `disabled_*`, `hover_*`, `pressed_*`, `selected_*`. Bentuk struct-nya juga ada: `StateColors` + `ComponentColors` seperti `ButtonColors`, dipasang lewat `.colors(...)`.
- **Bentuk**: `.shape(radius)` untuk keempat sudut, `.corners(CornerRadius::only(tl, tr, br, bl))` per sudut.
- **Padding konten**: `.padding(nilai)` atau `.content_padding(Padding::symmetric(horizontal, vertikal))` / `Padding::only(kiri, atas, kanan, bawah)`.
- **Ukuran**: `.width(...)`, `.height(...)`, `.size(lebar, tinggi)`, `.font_size(...)`.
- **Elevasi & alpha**: `.elevation(dp)` (0 = tanpa bayangan), `.alpha(0.0..=1.0)`.

Tanpa override, hasil `resolve` persis perilaku bawaan komponen + tema. Field dan metode komponen asli tetap bisa diakses lewat `Deref` (mis. `tombol.label`), dan `.into_inner()` melepas bungkusnya. Contoh lengkap terverifikasi compiler ada di `examples/demo/src/bin/docs_examples.rs` (`contoh_kustomisasi_per_komponen`).

## Scale Visual (seperti `Modifier.scale` Compose)

Scale visual hanya mengubah gambar akhir dari titik pivot; ukuran layout dan komponen tetangga tidak berubah:

```rust
use nyawit_components::style::{ComponentState, StyleExt, TransformOrigin};
use nyawit_components::{Button, Chip};
use nyawit_editor_theme::Theme;

let theme = Theme::hutan_malam();
let gaya = Button::filled("Besar")
    .styled()
    .height(40.0)
    .scale(1.5)
    .resolve(&theme, ComponentState::Enabled);
assert_eq!(gaya.height, Some(40.0));        // layout tetap
assert_eq!(gaya.visual_height(40.0), 60.0); // gambar membesar
assert_eq!(gaya.transform_offset(100.0, 40.0), (-25.0, -10.0));

let lebar = Button::filled("Lebar")
    .styled()
    .scale_xy(1.4, 0.75)
    .resolve(&theme, ComponentState::Enabled);
assert_eq!(lebar.visual_size(100.0, 40.0), (140.0, 30.0));

let sudut = Chip::new("Tag")
    .styled()
    .scale_with_origin(2.0, TransformOrigin::TOP_START)
    .resolve(&theme, ComponentState::Enabled);
assert_eq!(sudut.transform_offset(80.0, 32.0), (0.0, 0.0));
```

- `.scale(faktor)` seragam dari tengah, `.scale_xy(x, y)` terpisah per sumbu, `.scale_with_origin(faktor, pivot)` dari pivot bebas.
- Pivot `TransformOrigin`: `CENTER`, `TOP_START`, `TOP_CENTER`, `TOP_END`, `CENTER_START`, `CENTER_END`, `BOTTOM_START`, `BOTTOM_CENTER`, `BOTTOM_END`, atau `TransformOrigin::new(x, y)` fraksi 0.0..=1.0.
- Hasil resolusi membawa `scale`, `visual_width`/`visual_height`/`visual_size`, dan `transform_offset` agar adapter render bisa menggambar tanpa membuka jendela untuk dites.

## Density & Font Scale (seperti `LocalDensity` Compose)

Density mengubah dp/sp menjadi piksel logis sehingga ukuran layout, padding, radius, dan font benar-benar berubah — beda dari scale visual di atas. Diatur global lewat tema, atau dioverride per komponen:

```rust
use nyawit_components::style::{ComponentState, Density, StyleExt};
use nyawit_components::{Button, Chip};
use nyawit_editor_theme::Theme;

// Global: seluruh aplikasi lebih rapat/longgar + teks lebih besar.
let theme = Theme::hutan_malam().with_density(Density::new(1.3, 1.2));
let gaya = Button::filled("Simpan")
    .styled()
    .resolve(&theme, ComponentState::Enabled);
assert_eq!(gaya.height, Some(52.0));

// Per-komponen menimpa tema.
let kecil = Button::filled("Simpan")
    .styled()
    .density_factor(1.0)
    .font_scale(1.0)
    .resolve(&theme, ComponentState::Enabled);
assert_eq!(kecil.height, Some(40.0));

// Font scale saja: tinggi layout tetap, teks membesar.
let tema_font = Theme::hutan_malam().with_font_scale(1.5);
let gaya_font = Chip::new("Tag")
    .styled()
    .resolve(&tema_font, ComponentState::Enabled);
assert_eq!(gaya_font.height, Some(32.0));
assert_eq!(gaya_font.font_size, 19.5);
```

`Theme::with_density_factor(f)` dan `Theme::with_font_scale(f)` mengatur satu faktor saja. Di showcase GPUI, seksi **Kustomisasi & Scale** mendemokan override, preset scale visual, density, dan font scale secara interaktif.
