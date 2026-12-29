//! Demo terminal terpisah untuk komponen library nyawit-editor.
//!
//! Crate ini bukan bagian dari library dan tidak diterbitkan. Ia hanya
//! menunjukkan cara memakai `EditorState`, highlight, selection, dan tema
//! dari sisi pemakai, digambar sebagai ANSI truecolor di terminal.

use std::env;
use std::fs;
#[cfg(any(unix, test))]
use std::io::Read;
use std::io::{self, IsTerminal, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use nyawit_editor::{Action, EditorState, FindQuery, Language, Selection};
#[cfg(any(unix, test))]
use nyawit_editor::{KeyCode, KeyEvent, Keymap, Modifiers};
use nyawit_editor_theme::{Color, Theme, TokenKind};

const SAMPLE: &str = "fn jaga_hutan(pohon: u32) -> u32 {\n    let pesan = \"hutan tetap berdiri\";\n    println!(\"{pesan}: {pohon} pohon\");\n    pohon + 1\n}\n\nfn main() {\n    let jumlah = jaga_hutan(42);\n    assert!(jumlah > 42);\n}\n";

#[cfg(any(unix, test))]
#[derive(Debug, Clone, PartialEq, Eq)]
enum DemoCommand {
    Editor(Action),
    ToggleTheme,
    Quit,
    Ignored,
}

#[derive(Debug, Clone, PartialEq)]
struct Options {
    smoke: bool,
    file: Option<PathBuf>,
    theme: Theme,
    language: Option<Language>,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            smoke: false,
            file: None,
            theme: Theme::hutan_malam(),
            language: None,
        }
    }
}

fn print_help() {
    println!("nyawit-editor-demo — demo terminal komponen nyawit-editor (bukan aplikasi library)");
    println!();
    println!("Penggunaan:");
    println!("  cargo run -p nyawit-editor-demo");
    println!("  cargo run -p nyawit-editor-demo -- --smoke");
    println!("  cargo run -p nyawit-editor-demo -- --theme light");
    println!("  cargo run -p nyawit-editor-demo -- --file examples/demo/sample/contoh.rs");
    println!();
    println!("Opsi:");
    println!("  --smoke           jalankan pemeriksaan headless lalu keluar");
    println!("  --theme <nama>    dark | light | hutan-malam | hutan-siang");
    println!("  --file <path>     buka berkas contoh");
    println!("  --language <nama> rust | json | kotlin | typescript | javascript | python | markdown | yaml | toml | plain");
    println!("  -h, --help        tampilkan bantuan ini");
    println!();
    println!("Tombol interaktif: panah, Shift+panah memilih, Ctrl+A/Z/Y,");
    println!("Ctrl+T ganti tema, Ctrl+Q atau Ctrl+C keluar.");
}

fn parse_args() -> Result<Option<Options>, String> {
    let mut options = Options::default();
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => return Ok(None),
            "--smoke" => options.smoke = true,
            "--theme" => {
                let value = args.next().ok_or("--theme butuh nilai")?;
                options.theme = match value.to_ascii_lowercase().as_str() {
                    "dark" | "hutan-malam" | "malam" => Theme::hutan_malam(),
                    "light" | "hutan-siang" | "siang" => Theme::hutan_siang(),
                    other => return Err(format!("tema tidak dikenal: {other}")),
                };
            }
            "--file" => {
                let value = args.next().ok_or("--file butuh path")?;
                options.file = Some(PathBuf::from(value));
            }
            "--language" => {
                let value = args.next().ok_or("--language butuh nilai")?;
                options.language = Some(Language::from_name(&value));
            }
            other => return Err(format!("argumen tidak dikenal: {other}")),
        }
    }
    Ok(Some(options))
}

fn build_editor(options: &Options) -> Result<EditorState, String> {
    let (text, language) = if let Some(path) = &options.file {
        let text = fs::read_to_string(path)
            .map_err(|error| format!("tidak bisa membaca {}: {error}", path.display()))?;
        let language = options
            .language
            .unwrap_or_else(|| Language::from_path(path));
        (text, language)
    } else {
        (
            SAMPLE.to_owned(),
            options.language.unwrap_or(Language::Rust),
        )
    };
    let mut editor = EditorState::with_text(&text, language);
    editor.set_theme(options.theme.clone());
    Ok(editor)
}

fn ansi_fg(color: Color) -> String {
    format!("\x1b[38;2;{};{};{}m", color.r, color.g, color.b)
}

fn ansi_bg(color: Color) -> String {
    format!("\x1b[48;2;{};{};{}m", color.r, color.g, color.b)
}

fn render_frame(editor: &mut EditorState) -> String {
    let theme = editor.theme().clone();
    let highlights = editor.highlights().to_vec();
    let selection = editor.selection();
    let selection_range = selection.range();
    let cursor = editor.cursor_position();
    let text = editor.text();
    let mut out = String::new();
    out.push_str(&ansi_bg(theme.background));
    out.push_str(&ansi_fg(theme.accent));
    out.push_str(&format!(
        " nyawit-editor demo | {} | {} \x1b[0m\n",
        theme.name,
        editor.language().name()
    ));
    for line in 0..editor.buffer().line_count() {
        let Some(range) = editor.buffer().line_range(line) else {
            continue;
        };
        let line_text = &text[range.clone()];
        out.push_str(&ansi_bg(theme.gutter_background));
        out.push_str(&ansi_fg(if line == cursor.line {
            theme.line_number_active
        } else {
            theme.line_number
        }));
        out.push_str(&format!("{:>4} ", line + 1));
        out.push_str("\x1b[0m");
        out.push_str(&ansi_bg(if line == cursor.line {
            theme.current_line
        } else {
            theme.background
        }));
        out.push(' ');
        let mut points: Vec<usize> = vec![range.start, range.end];
        for span in &highlights {
            if span.range.start < range.end && span.range.end > range.start {
                points.push(span.range.start.clamp(range.start, range.end));
                points.push(span.range.end.clamp(range.start, range.end));
            }
        }
        if selection_range.start < range.end && selection_range.end > range.start {
            points.push(selection_range.start.clamp(range.start, range.end));
            points.push(selection_range.end.clamp(range.start, range.end));
        }
        if selection.head >= range.start && selection.head <= range.end {
            points.push(selection.head);
            if selection.head < range.end {
                points.push(editor.buffer().next_char_boundary(selection.head));
            }
        }
        points.sort_unstable();
        points.dedup();
        if line_text.is_empty() {
            if selection.head == range.start {
                out.push_str(&ansi_bg(theme.cursor));
                out.push_str(&ansi_fg(theme.background));
                out.push(' ');
                out.push_str("\x1b[0m");
            }
            out.push('\n');
            continue;
        }
        for window in points.windows(2) {
            let (start, end) = (window[0], window[1]);
            if start >= end {
                continue;
            }
            let kind = highlights
                .iter()
                .find(|span| span.range.start <= start && start < span.range.end)
                .map_or(TokenKind::Text, |span| span.kind);
            let selected = start >= selection_range.start && start < selection_range.end;
            let at_cursor = start == selection.head;
            if at_cursor {
                out.push_str(&ansi_bg(theme.cursor));
                out.push_str(&ansi_fg(theme.background));
            } else {
                if selected {
                    out.push_str(&ansi_bg(theme.selection));
                }
                out.push_str(&ansi_fg(theme.color_for(kind)));
            }
            out.push_str(&text[start..end].replace('\t', "  "));
            out.push_str("\x1b[0m");
            out.push_str(&ansi_bg(if line == cursor.line {
                theme.current_line
            } else {
                theme.background
            }));
        }
        if selection.head == range.end {
            out.push_str(&ansi_bg(theme.cursor));
            out.push_str(&ansi_fg(theme.background));
            out.push(' ');
            out.push_str("\x1b[0m");
        }
        out.push_str("\x1b[0m\n");
    }
    out.push_str(&ansi_bg(theme.gutter_background));
    out.push_str(&ansi_fg(theme.foreground));
    out.push_str(&format!(
        " Baris {}, Kolom {} | pilihan {} byte | {} | Ctrl+T tema, Ctrl+Q keluar \x1b[0m\n",
        cursor.line + 1,
        cursor.column + 1,
        selection_range.end - selection_range.start,
        if editor.can_undo() {
            "undo tersedia"
        } else {
            "bersih"
        },
    ));
    out
}

fn toggle_theme(editor: &mut EditorState) {
    if editor.theme().is_dark {
        editor.set_theme(Theme::hutan_siang());
    } else {
        editor.set_theme(Theme::hutan_malam());
    }
}

fn run_smoke(editor: &mut EditorState) -> Result<(), String> {
    let highlights = editor.highlights().len();
    if highlights == 0 {
        return Err("smoke gagal: tidak ada span highlight".to_owned());
    }
    editor.apply(Action::MoveDown { extend: false });
    editor.apply(Action::MoveWordRight { extend: false });
    editor.apply(Action::MoveWordLeft { extend: true });
    if editor.selection().is_empty() {
        return Err("smoke gagal: selection kosong sesudah Shift+gerak kata".to_owned());
    }
    let selected = editor.selected_text();
    editor.apply(Action::Insert("pesan_demo".to_owned()));
    if !editor.text().contains("pesan_demo") {
        return Err("smoke gagal: insert tidak masuk".to_owned());
    }
    editor.apply(Action::Undo);
    if editor.text().contains("pesan_demo") {
        return Err("smoke gagal: undo tidak membatalkan insert".to_owned());
    }
    for language in Language::ALL {
        let sample = match language {
            Language::Rust => "fn main() { let x = 1; }",
            Language::Json => "{\"nama\": \"sawit\"}",
            Language::Kotlin => "fun main() { val x = 1 }",
            Language::TypeScript => "const x: number = 1;",
            Language::JavaScript => "const x = 1;",
            Language::Python => "def f():\n    return 1",
            Language::Markdown => "# Judul\n\n```rust\nfn main() {}\n```",
            Language::Yaml => "nama: sawit",
            Language::Toml => "nama = \"sawit\"",
            Language::PlainText => "halo",
        };
        let mut probe = EditorState::with_text(sample, language);
        if language != Language::PlainText && probe.highlights().is_empty() {
            return Err(format!("smoke gagal: highlight {} kosong", language.name()));
        }
    }
    let mut multi = EditorState::with_text("pohon sawit", Language::PlainText);
    multi.set_selection(Selection::cursor(5));
    multi.add_cursor(11);
    multi.apply(Action::InsertChar('!'));
    if multi.text() != "pohon! sawit!" {
        return Err("smoke gagal: multi-kursor".to_owned());
    }
    let mut finder = EditorState::with_text("pohon 12 sawit 3", Language::PlainText);
    if finder.search(FindQuery::regex(r"(\w+) (\d+)")).unwrap_or(0) != 2
        || finder.replace_all("$1!").unwrap_or(0) != 2
        || finder.text() != "pohon! sawit!"
    {
        return Err("smoke gagal: find/replace regex".to_owned());
    }
    print!("{}", render_frame(editor));
    let dark_name = editor.theme().name.clone();
    toggle_theme(editor);
    print!("{}", render_frame(editor));
    println!(
        "Katalog komponen ({}): {}",
        nyawit_components::CATALOG.len(),
        nyawit_components::CATALOG.join(", ")
    );
    println!(
        "SMOKE OK: {highlights} span highlight, selection {selected:?}, tema {dark_name} -> {}",
        editor.theme().name
    );
    Ok(())
}

#[cfg(any(unix, test))]
fn parse_escape_sequence(bytes: &[u8]) -> DemoCommand {
    let keymap = Keymap::default_keymap();
    let resolve = |code: KeyCode, modifiers: Modifiers| {
        keymap
            .resolve(KeyEvent::new(code, modifiers))
            .map_or(DemoCommand::Ignored, DemoCommand::Editor)
    };
    match bytes {
        b"[A" => resolve(KeyCode::Up, Modifiers::NONE),
        b"[B" => resolve(KeyCode::Down, Modifiers::NONE),
        b"[C" => resolve(KeyCode::Right, Modifiers::NONE),
        b"[D" => resolve(KeyCode::Left, Modifiers::NONE),
        b"[H" | b"[1~" => resolve(KeyCode::Home, Modifiers::NONE),
        b"[F" | b"[4~" => resolve(KeyCode::End, Modifiers::NONE),
        b"[3~" => resolve(KeyCode::Delete, Modifiers::NONE),
        b"[1;2A" => resolve(KeyCode::Up, Modifiers::SHIFT),
        b"[1;2B" => resolve(KeyCode::Down, Modifiers::SHIFT),
        b"[1;2C" => resolve(KeyCode::Right, Modifiers::SHIFT),
        b"[1;2D" => resolve(KeyCode::Left, Modifiers::SHIFT),
        b"[1;5C" => resolve(KeyCode::Right, Modifiers::CTRL),
        b"[1;5D" => resolve(KeyCode::Left, Modifiers::CTRL),
        b"[1;6C" => resolve(KeyCode::Right, Modifiers::CTRL_SHIFT),
        b"[1;6D" => resolve(KeyCode::Left, Modifiers::CTRL_SHIFT),
        _ => DemoCommand::Ignored,
    }
}

#[cfg(unix)]
struct RawTerminal {
    saved: Option<String>,
}

#[cfg(unix)]
impl RawTerminal {
    fn enter() -> Self {
        let saved = std::process::Command::new("stty")
            .arg("-g")
            .stdin(std::process::Stdio::inherit())
            .output()
            .ok()
            .filter(|output| output.status.success())
            .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_owned());
        if saved.is_some() {
            let _ = std::process::Command::new("stty")
                .args([
                    "-echo", "-icanon", "-ixon", "-isig", "min", "1", "time", "0",
                ])
                .stdin(std::process::Stdio::inherit())
                .status();
        }
        Self { saved }
    }
}

#[cfg(unix)]
impl Drop for RawTerminal {
    fn drop(&mut self) {
        if let Some(saved) = &self.saved {
            let _ = std::process::Command::new("stty")
                .arg(saved)
                .stdin(std::process::Stdio::inherit())
                .status();
        }
    }
}

#[cfg(unix)]
struct AltScreen {
    active: bool,
}

#[cfg(unix)]
impl AltScreen {
    fn enter() -> io::Result<Self> {
        let mut stdout = io::stdout().lock();
        write!(stdout, "\x1b[?1049h")?;
        stdout.flush()?;
        Ok(Self { active: true })
    }

    fn leave(&mut self) -> io::Result<()> {
        if self.active {
            self.active = false;
            let mut stdout = io::stdout().lock();
            write!(stdout, "\x1b[?1049l")?;
            stdout.flush()?;
        }
        Ok(())
    }
}

#[cfg(unix)]
impl Drop for AltScreen {
    fn drop(&mut self) {
        if self.active {
            self.active = false;
            let mut stdout = io::stdout().lock();
            let _ = write!(stdout, "\x1b[?1049l");
            let _ = stdout.flush();
        }
    }
}

#[cfg(any(unix, test))]
fn read_command(input: &mut impl Read) -> io::Result<Option<DemoCommand>> {
    let mut first = [0_u8; 1];
    if input.read(&mut first)? == 0 {
        return Ok(None);
    }
    let keymap = Keymap::default_keymap();
    let command = match first[0] {
        3 | 17 => DemoCommand::Quit,
        20 => DemoCommand::ToggleTheme,
        1 => DemoCommand::Editor(Action::SelectAll),
        26 => DemoCommand::Editor(Action::Undo),
        25 => DemoCommand::Editor(Action::Redo),
        13 | 10 => DemoCommand::Editor(Action::Insert("\n".to_owned())),
        9 => DemoCommand::Editor(Action::Insert("\t".to_owned())),
        127 | 8 => DemoCommand::Editor(Action::DeleteBackward),
        27 => {
            let mut sequence = Vec::new();
            let mut byte = [0_u8; 1];
            if input.read(&mut byte)? == 0 {
                // EOF sesudah ESC: bukan urutan sequence ESC valid, jangan paksa Quit.
                return Ok(Some(DemoCommand::Ignored));
            }
            sequence.push(byte[0]);
            if byte[0] == b'[' {
                loop {
                    if input.read(&mut byte)? == 0 {
                        break;
                    }
                    sequence.push(byte[0]);
                    if byte[0].is_ascii_alphabetic() || byte[0] == b'~' {
                        break;
                    }
                    if sequence.len() > 8 {
                        break;
                    }
                }
            }
            parse_escape_sequence(&sequence)
        }
        byte if byte < 0x20 => DemoCommand::Ignored,
        byte => {
            let width = if byte >= 0xF0 {
                4
            } else if byte >= 0xE0 {
                3
            } else if byte >= 0xC0 {
                2
            } else {
                1
            };
            let mut bytes = vec![byte];
            while bytes.len() < width {
                let mut next = [0_u8; 1];
                if input.read(&mut next)? == 0 {
                    break;
                }
                bytes.push(next[0]);
            }
            match std::str::from_utf8(&bytes) {
                Ok(text) => text.chars().next().map_or(DemoCommand::Ignored, |ch| {
                    keymap
                        .resolve(KeyEvent::plain(KeyCode::Char(ch)))
                        .map_or(DemoCommand::Ignored, DemoCommand::Editor)
                }),
                Err(_) => DemoCommand::Ignored,
            }
        }
    };
    Ok(Some(command))
}

#[cfg(unix)]
fn run_interactive(editor: &mut EditorState) -> io::Result<()> {
    let _raw = RawTerminal::enter();
    let mut alt = AltScreen::enter()?;
    {
        let stdin = io::stdin();
        let mut input = stdin.lock();
        let mut stdout = io::stdout().lock();
        loop {
            write!(stdout, "\x1b[2J\x1b[H{}", render_frame(editor))?;
            stdout.flush()?;
            match read_command(&mut input)? {
                None | Some(DemoCommand::Quit) => break,
                Some(DemoCommand::ToggleTheme) => toggle_theme(editor),
                Some(DemoCommand::Editor(action)) => {
                    editor.apply(action);
                }
                Some(DemoCommand::Ignored) => {}
            }
        }
    }
    alt.leave()
}

#[cfg(not(unix))]
fn run_interactive(editor: &mut EditorState) -> io::Result<()> {
    // Catatan: mode raw terminal berbasis `stty` hanya tersedia di Unix.
    // Pada platform non-Unix (mis. Windows), tampilkan satu frame tanpa masuk alt-screen
    // agar terminal tidak terjebak di layar alternatif atau mode line-buffered.
    let mut stdout = io::stdout().lock();
    write!(stdout, "{}", render_frame(editor))?;
    writeln!(
        stdout,
        "(mode interaktif raw-terminal hanya tersedia di Unix; tampil sekali — pakai --smoke untuk pemeriksaan headless)"
    )?;
    stdout.flush()
}

fn main() -> ExitCode {
    let options = match parse_args() {
        Ok(Some(options)) => options,
        Ok(None) => {
            print_help();
            return ExitCode::SUCCESS;
        }
        Err(message) => {
            eprintln!("{message}");
            print_help();
            return ExitCode::FAILURE;
        }
    };
    let mut editor = match build_editor(&options) {
        Ok(editor) => editor,
        Err(message) => {
            eprintln!("{message}");
            return ExitCode::FAILURE;
        }
    };
    if options.smoke {
        return match run_smoke(&mut editor) {
            Ok(()) => ExitCode::SUCCESS,
            Err(message) => {
                eprintln!("{message}");
                ExitCode::FAILURE
            }
        };
    }
    if io::stdin().is_terminal() && io::stdout().is_terminal() {
        match run_interactive(&mut editor) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("demo terminal gagal: {error}");
                ExitCode::FAILURE
            }
        }
    } else {
        print!("{}", render_frame(&mut editor));
        println!("(stdin bukan terminal: tampil sekali; pakai --smoke untuk pemeriksaan headless)");
        ExitCode::SUCCESS
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn render_contains_ansi_sample_and_theme() {
        let mut editor = EditorState::with_text(SAMPLE, Language::Rust);
        let frame = render_frame(&mut editor);
        assert!(frame.contains("\x1b[38;2;"));
        assert!(frame.contains("jaga_hutan"));
        assert!(frame.contains("Hutan Malam"));
        assert!(frame.contains("Baris 1"));
    }

    #[test]
    fn escape_sequences_map_to_actions() {
        assert_eq!(
            parse_escape_sequence(b"[A"),
            DemoCommand::Editor(Action::MoveUp { extend: false })
        );
        assert_eq!(
            parse_escape_sequence(b"[1;2C"),
            DemoCommand::Editor(Action::MoveRight { extend: true })
        );
        assert_eq!(
            parse_escape_sequence(b"[1;5D"),
            DemoCommand::Editor(Action::MoveWordLeft { extend: false })
        );
        assert_eq!(parse_escape_sequence(b"[Z"), DemoCommand::Ignored);
    }

    #[test]
    fn eof_after_escape_is_ignored() {
        let mut input = io::Cursor::new(vec![27_u8]);
        assert_eq!(
            read_command(&mut input).expect("read"),
            Some(DemoCommand::Ignored)
        );
        assert_eq!(read_command(&mut input).expect("eof"), None);
    }

    #[test]
    fn smoke_flow_on_sample() {
        let mut editor = EditorState::with_text(SAMPLE, Language::Rust);
        run_smoke(&mut editor).expect("smoke contoh");
        assert_eq!(editor.theme().name, "Hutan Siang");
    }
}
