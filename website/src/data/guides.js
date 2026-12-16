export const REPO_URL = 'https://github.com/nyawit-dev/nyawit-editor-components'
export const RELEASE_URL = `${REPO_URL}/releases`
export const RELEASE_TAG = 'v0.1.0'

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
    role: 'Penghasil Vec<HighlightSpan> untuk Rust & JSON (tree-sitter opsional + fallback tokenizer)',
    deps: 'theme, tree-sitter (opsional)',
  },
  {
    name: 'nyawit-editor',
    role: 'Facade EditorState, Action, Keymap, dan EditorEffect',
    deps: 'core, theme, highlight',
  },
  {
    name: 'nyawit-components',
    role: 'Model state & perilaku untuk 49 komponen antarmuka framework-agnostic',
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
  { name: 'syntax.keyword', dark: '#7fdb8a', light: '#156e2c', desc: 'Kata kunci Rust/JSON' },
  { name: 'syntax.string', dark: '#e8c87a', light: '#9a5b00', desc: 'Literal string' },
  { name: 'syntax.function', dark: '#7cc4ff', light: '#0959b5', desc: 'Nama fungsi & method' },
]

export const EDITOR_SHORTCUTS = [
  { keys: 'Drag / 2x / 3x Klik', action: 'Seleksi karakter presisi, seleksi kata, seleksi baris penuh' },
  { keys: 'Shift + Klik / Panah', action: 'Memperluas rentang selection dari jangkar aktif' },
  { keys: 'Ctrl+C / Ctrl+X / Ctrl+V', action: 'Salin, potong, dan tempel teks melalui clipboard sistem' },
  { keys: 'Ctrl+Z / Ctrl+Y', action: 'Undo dan Redo transaksi editor beserta posisi kursor' },
  { keys: 'Ctrl+/', action: 'Toggle komentar baris (`// `) pada baris atau seleksi aktif' },
  { keys: 'Ctrl+D', action: 'Pilih kata di bawah kursor secara cepat' },
  { keys: 'Ctrl+Shift+D / Ctrl+Shift+K', action: 'Duplikat baris aktif / hapus baris aktif' },
  { keys: 'Ctrl+F / Ctrl+Space / Ctrl+S', action: 'Buka Find & Replace, popup Completion, atau simpan buffer' },
]

export const CARGO_INSTALL_TOML = `[dependencies]
nyawit-components = { git = "https://github.com/nyawit-dev/nyawit-editor-components" }
nyawit-editor = { git = "https://github.com/nyawit-dev/nyawit-editor-components" }

# Opsional: aktifkan backend tree-sitter untuk Rust & JSON
# nyawit-editor = { git = "https://github.com/nyawit-dev/nyawit-editor-components", features = ["tree-sitter"] }`

export const FIRST_EXAMPLE_CODE = `use nyawit_components::{Button, Size, Tone};
use nyawit_editor::{Action, EditorState, Language, Theme};

fn main() {
    let simpan = Button {
        label: "Simpan".into(),
        tone: Tone::Accent,
        size: Size::Large,
        disabled: false,
        loading: false,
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

export const SAMPLE_COMMANDS = `# 1. Showcase GPUI native: 49 komponen interaktif + tombol </> contoh kode
cargo run -p nyawit-showcase

# 2. Cetak daftar & contoh kode komponen langsung di terminal
cargo run -p nyawit-showcase -- --list
cargo run -p nyawit-showcase -- --contoh Button

# 3. Demo terminal ANSI truecolor + smoke test
cargo run -p nyawit-editor-demo
cargo run -p nyawit-editor-demo -- --smoke

# 4. Jalankan seluruh 49 contoh dokumentasi terverifikasi compiler
cargo run -p nyawit-editor-demo --bin docs_examples`
