export const REPO_URL = 'https://github.com/nyawit-dev/nyawit-editor-components'
export const RELEASE_URL = `${REPO_URL}/releases`
export const RELEASE_TAG = 'v0.2.0'

export const WORKSPACE_CRATES = [
  {
    name: 'nyawit-editor-core',
    role: 'Rope buffer UTF-8, LineIndex, Selection / SelectionSet, Transaction & riwayat undo/redo',
    deps: '—',
  },
  {
    name: 'nyawit-editor-theme',
    role: 'Color (uji kontras WCAG), TokenKind, preset Theme::hutan_malam() & hutan_siang()',
    deps: '—',
  },
  {
    name: 'nyawit-editor-highlight',
    role: 'Registry bahasa + Vec<HighlightSpan> bercapture: Rust, JSON, Kotlin, TypeScript, JavaScript, Python, Markdown, YAML, TOML & bahasa custom (grammar tree-sitter opsional per bahasa + fallback tokenizer)',
    deps: 'theme, tree-sitter (opsional)',
  },
  {
    name: 'nyawit-editor',
    role: 'Facade EditorState multi-kursor, find/replace regex, folding, bracket, klien LSP dasar, Action & Keymap',
    deps: 'core, theme, highlight, regex, serde_json',
  },
  {
    name: 'nyawit-components',
    role: 'Model state & perilaku untuk 67 komponen antarmuka framework-agnostic',
    deps: 'theme',
  },
  {
    name: 'nyawit-editor-gpui',
    role: 'Renderer GPUI 0.3 native (ShowcaseView, GpuiEditorAdapter, component_examples)',
    deps: 'editor, components, gpui',
  },
]

export const THEME_TOKENS = [
  { name: 'background', dark: '#0b1410', light: '#f7faf5', desc: 'Latar utama editor & jendela' },
  { name: 'foreground', dark: '#d8e6d9', light: '#1c2b20', desc: 'Teks utama dengan kontras > 7:1' },
  { name: 'accent', dark: '#57c76e', light: '#1e7a34', desc: 'Aksen aktif hijau rimba Hutan' },
  { name: 'gutter_background', dark: '#09100c', light: '#eef4ea', desc: 'Latar margin nomor baris' },
  { name: 'selection', dark: '#21452e', light: '#cce5cf', desc: 'Sorotan teks terseleksi' },
  { name: 'syntax.keyword', dark: '#7fdb8a', light: '#156e2c', desc: 'Capture @keyword semua bahasa' },
  { name: 'syntax.string', dark: '#e8c87a', light: '#9a5b00', desc: 'Literal string' },
  { name: 'syntax.function', dark: '#7cc4ff', light: '#0959b5', desc: 'Nama fungsi & method' },
]

export const EDITOR_SHORTCUTS = [
  { keys: 'Drag / 2x / 3x Klik', action: 'Seleksi karakter presisi, seleksi kata, seleksi baris penuh' },
  { keys: 'Shift + Klik / Panah', action: 'Memperluas rentang selection dari jangkar aktif' },
  { keys: 'Ctrl+C / Ctrl+X / Ctrl+V', action: 'Salin, potong, dan tempel teks melalui clipboard sistem' },
  { keys: 'Ctrl+Z / Ctrl+Y', action: 'Undo dan Redo transaksi editor beserta posisi kursor' },
  { keys: 'Ctrl+/', action: 'Toggle komentar baris sesuai konfigurasi bahasa aktif' },
  { keys: 'Ctrl+D', action: 'Tambah kursor pada kemunculan berikutnya (multi-kursor)' },
  { keys: 'Ctrl+Alt+↑ / ↓', action: 'Tambah kursor di baris atas/bawah; Esc menyisakan kursor primer' },
  { keys: 'Ctrl+Shift+D / Ctrl+Shift+K', action: 'Duplikat baris aktif / hapus baris aktif' },
  { keys: 'Ctrl+F / Ctrl+Space / Ctrl+S', action: 'Buka Find & Replace, popup Completion, atau simpan buffer' },
]

export const CARGO_INSTALL_TOML = `[dependencies]
nyawit-components = "0.2"
nyawit-editor = "0.2"

# Opsional: backend tree-sitter (Rust + JSON; tree-sitter-all untuk semua grammar)
# nyawit-editor = { version = "0.2", features = ["tree-sitter"] }`

export const FIRST_EXAMPLE_CODE = `use nyawit_components::{Button, Size, Tone};
use nyawit_editor::{Action, EditorState, Language, Theme};

fn main() {
    let simpan = Button {
        tone: Tone::Accent,
        size: Size::Large,
        ..Button::filled("Simpan")
    };
    assert!(simpan.is_enabled());

    let mut editor = EditorState::with_text("fn main() {}\\n", Language::Rust);
    editor.set_theme(Theme::hutan_malam());
    editor.apply(Action::SelectAll);
    assert!(!editor.highlights().is_empty());
}`

export const THEME_CUSTOM_CODE = `use nyawit_editor::{Color, Theme};

let mut theme = Theme::hutan_malam();
theme.name = "Hutan Senja".into();
theme.accent = Color::from_hex("#e8c87a").unwrap();
theme.syntax.keyword = Color::rgb(0x7f, 0xdb, 0x8a);
assert!(theme.foreground.contrast_ratio(&theme.background) > 4.5);`

export const KEYMAP_CUSTOM_CODE = `use nyawit_editor::{Action, KeyCode, KeyEvent, Keymap, Modifiers};

let mut keymap = Keymap::default_keymap();
keymap.bind(
    KeyEvent::new(KeyCode::Char('a'), Modifiers::CTRL),
    Action::SelectAll,
);
assert_eq!(
    keymap.resolve(KeyEvent::new(KeyCode::Char('a'), Modifiers::CTRL)),
    Some(Action::SelectAll)
);`

export const SAMPLE_COMMANDS = `# 1. Showcase GPUI native: 67 komponen interaktif + tombol </> contoh kode
cargo run -p nyawit-showcase

# 2. Cetak daftar & contoh kode komponen langsung di terminal
cargo run -p nyawit-showcase -- --list
cargo run -p nyawit-showcase -- --contoh Button

# 3. Demo terminal ANSI truecolor + smoke test
cargo run -p nyawit-editor-demo
cargo run -p nyawit-editor-demo -- --smoke

# 4. Jalankan seluruh 67 contoh dokumentasi terverifikasi compiler
cargo run -p nyawit-editor-demo --bin docs_examples`

export const CUSTOM_STYLE_CODE = `use nyawit_components::style::{ComponentState, Padding, StyleExt};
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
assert_eq!(gaya.height, Some(56.0));`

export const SCALE_VISUAL_CODE = `use nyawit_components::style::{ComponentState, StyleExt, TransformOrigin};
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
assert_eq!(sudut.transform_offset(80.0, 32.0), (0.0, 0.0));`

export const DENSITY_CODE = `use nyawit_components::style::{ComponentState, Density, StyleExt};
use nyawit_components::{Button, Chip};
use nyawit_editor_theme::Theme;

// Global: seluruh aplikasi lebih longgar + teks lebih besar.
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
assert_eq!(gaya_font.font_size, 19.5);`
