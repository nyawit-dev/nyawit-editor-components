//! Klien Language Server Protocol dasar di atas JSON-RPC 2.0.
//!
//! Transport adalah trait: [`StdioTransport`] menjalankan proses
//! server sungguhan dengan framing `Content-Length`, sedangkan
//! [`MemoryTransport`] menghubungkan klien ke server palsu di dalam
//! proses yang sama untuk pengujian tanpa server eksternal.
//!
//! Yang didukung: `initialize`/`initialized`, `textDocument/didOpen`,
//! `didChange` (sinkronisasi penuh), `didClose`,
//! `textDocument/publishDiagnostics`, `textDocument/completion`,
//! `textDocument/hover`, `shutdown`, dan `exit`.

use std::collections::BTreeMap;
use std::fmt;
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::mpsc::{channel, Receiver, Sender};

use serde_json::{json, Value};

/// Posisi LSP: baris dan karakter berbasis nol. Karakter dihitung
/// dalam satuan UTF-16 menurut spesifikasi; konversi dari offset
/// byte dokumen ada di [`crate::EditorState`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct LspPosition {
    /// Baris berbasis nol.
    pub line: u32,
    /// Karakter berbasis nol dalam satuan UTF-16.
    pub character: u32,
}

impl LspPosition {
    /// Membuat posisi baru.
    pub const fn new(line: u32, character: u32) -> Self {
        Self { line, character }
    }

    fn to_json(self) -> Value {
        json!({ "line": self.line, "character": self.character })
    }

    fn from_json(value: &Value) -> Option<Self> {
        Some(Self::new(
            value.get("line")?.as_u64()? as u32,
            value.get("character")?.as_u64()? as u32,
        ))
    }
}

/// Range LSP dari posisi awal ke posisi akhir (eksklusif).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct LspRange {
    /// Posisi awal.
    pub start: LspPosition,
    /// Posisi akhir eksklusif.
    pub end: LspPosition,
}

impl LspRange {
    /// Membuat range baru.
    pub const fn new(start: LspPosition, end: LspPosition) -> Self {
        Self { start, end }
    }

    fn from_json(value: &Value) -> Option<Self> {
        Some(Self::new(
            LspPosition::from_json(value.get("start")?)?,
            LspPosition::from_json(value.get("end")?)?,
        ))
    }
}

/// Tingkat keparahan diagnostik LSP.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DiagnosticSeverity {
    /// Kesalahan.
    Error,
    /// Peringatan.
    Warning,
    /// Informasi.
    Information,
    /// Petunjuk.
    Hint,
}

impl DiagnosticSeverity {
    fn from_code(code: u64) -> Self {
        match code {
            1 => Self::Error,
            2 => Self::Warning,
            3 => Self::Information,
            _ => Self::Hint,
        }
    }

    /// Kode numerik LSP tingkat ini.
    pub const fn code(self) -> u64 {
        match self {
            Self::Error => 1,
            Self::Warning => 2,
            Self::Information => 3,
            Self::Hint => 4,
        }
    }
}

/// Satu diagnostik dari server bahasa.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LspDiagnostic {
    /// Range yang bermasalah.
    pub range: LspRange,
    /// Tingkat keparahan.
    pub severity: DiagnosticSeverity,
    /// Pesan diagnostik.
    pub message: String,
    /// Sumber diagnostik, misalnya nama linter.
    pub source: Option<String>,
    /// Kode diagnostik server, bila ada.
    pub code: Option<String>,
}

impl LspDiagnostic {
    fn from_json(value: &Value) -> Option<Self> {
        Some(Self {
            range: LspRange::from_json(value.get("range")?)?,
            severity: value
                .get("severity")
                .and_then(Value::as_u64)
                .map_or(DiagnosticSeverity::Error, DiagnosticSeverity::from_code),
            message: value.get("message")?.as_str()?.to_owned(),
            source: value
                .get("source")
                .and_then(Value::as_str)
                .map(str::to_owned),
            code: value.get("code").and_then(|code| match code {
                Value::String(text) => Some(text.clone()),
                Value::Number(number) => Some(number.to_string()),
                _ => None,
            }),
        })
    }
}

/// Jenis item completion LSP yang paling umum.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CompletionKind {
    /// Teks biasa.
    Text,
    /// Metode.
    Method,
    /// Fungsi.
    Function,
    /// Konstruktor.
    Constructor,
    /// Field.
    Field,
    /// Variabel.
    Variable,
    /// Kelas.
    Class,
    /// Antarmuka.
    Interface,
    /// Modul.
    Module,
    /// Properti.
    Property,
    /// Kata kunci.
    Keyword,
    /// Cuplikan kode.
    Snippet,
    /// Jenis lain dengan kode LSP-nya.
    Other(u64),
}

impl CompletionKind {
    fn from_code(code: u64) -> Self {
        match code {
            1 => Self::Text,
            2 => Self::Method,
            3 => Self::Function,
            4 => Self::Constructor,
            5 => Self::Field,
            6 => Self::Variable,
            7 => Self::Class,
            8 => Self::Interface,
            9 => Self::Module,
            10 => Self::Property,
            14 => Self::Keyword,
            15 => Self::Snippet,
            other => Self::Other(other),
        }
    }
}

/// Satu item completion dari server bahasa.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LspCompletionItem {
    /// Label yang ditampilkan.
    pub label: String,
    /// Jenis item.
    pub kind: CompletionKind,
    /// Detail singkat, misalnya tanda tangan fungsi.
    pub detail: Option<String>,
    /// Teks yang disisipkan saat item dipilih; label bila kosong.
    pub insert_text: String,
    /// Dokumentasi item, bila server mengirimnya.
    pub documentation: Option<String>,
}

impl LspCompletionItem {
    fn from_json(value: &Value) -> Option<Self> {
        let label = value.get("label")?.as_str()?.to_owned();
        let insert_text = value
            .get("insertText")
            .and_then(Value::as_str)
            .map_or_else(|| label.clone(), str::to_owned);
        let documentation = match value.get("documentation") {
            Some(Value::String(text)) => Some(text.clone()),
            Some(object) => object
                .get("value")
                .and_then(Value::as_str)
                .map(str::to_owned),
            _ => None,
        };
        Some(Self {
            label,
            kind: value
                .get("kind")
                .and_then(Value::as_u64)
                .map_or(CompletionKind::Text, CompletionKind::from_code),
            detail: value
                .get("detail")
                .and_then(Value::as_str)
                .map(str::to_owned),
            insert_text,
            documentation,
        })
    }
}

/// Hasil hover dari server bahasa.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LspHover {
    /// Isi hover sebagai teks/Markdown gabungan.
    pub contents: String,
    /// Range simbol yang di-hover, bila server mengirimnya.
    pub range: Option<LspRange>,
}

impl LspHover {
    fn from_json(value: &Value) -> Option<Self> {
        let contents = match value.get("contents")? {
            Value::String(text) => text.clone(),
            Value::Array(items) => items
                .iter()
                .filter_map(|item| match item {
                    Value::String(text) => Some(text.clone()),
                    object => object
                        .get("value")
                        .and_then(Value::as_str)
                        .map(str::to_owned),
                })
                .collect::<Vec<_>>()
                .join("\n\n"),
            object => object.get("value")?.as_str()?.to_owned(),
        };
        Some(Self {
            contents,
            range: value.get("range").and_then(LspRange::from_json),
        })
    }
}

/// Kesalahan klien LSP.
#[derive(Debug)]
pub enum LspError {
    /// Transport gagal membaca atau menulis.
    Io(std::io::Error),
    /// Server menutup koneksi.
    Closed,
    /// Server membalas dengan objek error JSON-RPC.
    Server {
        /// Kode error JSON-RPC.
        code: i64,
        /// Pesan error server.
        message: String,
    },
    /// Balasan server tidak berbentuk seperti yang diharapkan.
    Protocol(String),
}

impl fmt::Display for LspError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "transport LSP gagal: {error}"),
            Self::Closed => write!(f, "server bahasa menutup koneksi"),
            Self::Server { code, message } => {
                write!(f, "server bahasa membalas error {code}: {message}")
            }
            Self::Protocol(message) => write!(f, "protokol LSP tidak valid: {message}"),
        }
    }
}

impl std::error::Error for LspError {}

impl From<std::io::Error> for LspError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

/// Transport pesan JSON-RPC untuk klien LSP.
///
/// Implementasi bebas menentukan mediumnya; klien hanya mengirim dan
/// menerima nilai JSON utuh.
pub trait LspTransport {
    /// Mengirim satu pesan JSON-RPC.
    fn send(&mut self, message: &Value) -> Result<(), LspError>;
    /// Menerima satu pesan JSON-RPC; `None` bila koneksi tertutup.
    fn recv(&mut self) -> Result<Option<Value>, LspError>;
}

/// Menulis satu pesan dengan framing `Content-Length` LSP.
pub fn write_message(writer: &mut impl Write, message: &Value) -> Result<(), LspError> {
    let body =
        serde_json::to_vec(message).map_err(|error| LspError::Protocol(error.to_string()))?;
    write!(writer, "Content-Length: {}\r\n\r\n", body.len())?;
    writer.write_all(&body)?;
    writer.flush()?;
    Ok(())
}

/// Membaca satu pesan ber-framing `Content-Length` LSP; `None` pada
/// akhir aliran yang bersih.
pub fn read_message(reader: &mut impl BufRead) -> Result<Option<Value>, LspError> {
    let mut content_length: Option<usize> = None;
    loop {
        let mut line = String::new();
        let read = reader.read_line(&mut line)?;
        if read == 0 {
            return Ok(None);
        }
        let line = line.trim_end_matches(['\r', '\n']);
        if line.is_empty() {
            break;
        }
        if let Some((name, value)) = line.split_once(':') {
            if name.trim().eq_ignore_ascii_case("content-length") {
                content_length = value.trim().parse().ok();
            }
        }
    }
    let length = content_length
        .ok_or_else(|| LspError::Protocol("header Content-Length hilang".to_owned()))?;
    let mut body = vec![0_u8; length];
    reader.read_exact(&mut body)?;
    let message =
        serde_json::from_slice(&body).map_err(|error| LspError::Protocol(error.to_string()))?;
    Ok(Some(message))
}

/// Transport stdio ke proses server bahasa sungguhan.
pub struct StdioTransport {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
}

impl StdioTransport {
    /// Menjalankan server bahasa `program` dengan argumen `args`,
    /// misalnya `rust-analyzer` tanpa argumen.
    pub fn spawn(program: &str, args: &[&str]) -> Result<Self, LspError> {
        let mut child = Command::new(program)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        let stdin = child
            .stdin
            .take()
            .ok_or_else(|| LspError::Protocol("stdin server tidak tersedia".to_owned()))?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| LspError::Protocol("stdout server tidak tersedia".to_owned()))?;
        Ok(Self {
            child,
            stdin,
            stdout: BufReader::new(stdout),
        })
    }

    /// Apakah proses server masih berjalan.
    pub fn is_running(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }

    /// Menghentikan proses server.
    pub fn kill(&mut self) -> Result<(), LspError> {
        self.child.kill()?;
        let _ = self.child.wait();
        Ok(())
    }
}

impl LspTransport for StdioTransport {
    fn send(&mut self, message: &Value) -> Result<(), LspError> {
        write_message(&mut self.stdin, message)
    }

    fn recv(&mut self) -> Result<Option<Value>, LspError> {
        read_message(&mut self.stdout)
    }
}

impl Drop for StdioTransport {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Transport dalam memori untuk server palsu di pengujian.
///
/// [`MemoryTransport::pair`] memberi dua ujung: satu untuk klien,
/// satu untuk server palsu yang berjalan di utas lain.
pub struct MemoryTransport {
    incoming: Receiver<Value>,
    outgoing: Sender<Value>,
}

impl MemoryTransport {
    /// Membuat pasangan transport yang saling terhubung.
    pub fn pair() -> (Self, Self) {
        let (client_to_server, server_incoming) = channel();
        let (server_to_client, client_incoming) = channel();
        (
            Self {
                incoming: client_incoming,
                outgoing: client_to_server,
            },
            Self {
                incoming: server_incoming,
                outgoing: server_to_client,
            },
        )
    }
}

impl LspTransport for MemoryTransport {
    fn send(&mut self, message: &Value) -> Result<(), LspError> {
        self.outgoing
            .send(message.clone())
            .map_err(|_| LspError::Closed)
    }

    fn recv(&mut self) -> Result<Option<Value>, LspError> {
        match self.incoming.recv() {
            Ok(message) => Ok(Some(message)),
            Err(_) => Ok(None),
        }
    }
}

/// Klien LSP dasar di atas satu transport.
pub struct LspClient<T: LspTransport> {
    transport: T,
    next_id: i64,
    diagnostics: BTreeMap<String, Vec<LspDiagnostic>>,
    notifications: Vec<Value>,
    server_capabilities: Option<Value>,
}

impl<T: LspTransport> LspClient<T> {
    /// Membuat klien di atas transport; panggil
    /// [`LspClient::initialize`] sebelum permintaan lain.
    pub fn new(transport: T) -> Self {
        Self {
            transport,
            next_id: 1,
            diagnostics: BTreeMap::new(),
            notifications: Vec::new(),
            server_capabilities: None,
        }
    }

    /// Transport di balik klien.
    pub fn transport_mut(&mut self) -> &mut T {
        &mut self.transport
    }

    /// Kemampuan server dari balasan `initialize`, bila sudah ada.
    pub fn server_capabilities(&self) -> Option<&Value> {
        self.server_capabilities.as_ref()
    }

    /// Diagnostik terakhir untuk satu URI dokumen.
    pub fn diagnostics(&self, uri: &str) -> &[LspDiagnostic] {
        self.diagnostics.get(uri).map_or(&[], Vec::as_slice)
    }

    /// Semua diagnostik per URI dokumen.
    pub fn all_diagnostics(&self) -> &BTreeMap<String, Vec<LspDiagnostic>> {
        &self.diagnostics
    }

    /// Notifikasi server selain diagnostik yang sudah diterima.
    pub fn notifications(&self) -> &[Value] {
        &self.notifications
    }

    /// Jabat tangan `initialize` lalu notifikasi `initialized`.
    ///
    /// `root_uri` adalah URI folder proyek, misalnya
    /// `file:///home/tuan/proyek`, atau `None` untuk berkas lepas.
    /// Mengembalikan kemampuan server.
    pub fn initialize(&mut self, root_uri: Option<&str>) -> Result<Value, LspError> {
        let result = self.request(
            "initialize",
            json!({
                "processId": std::process::id(),
                "rootUri": root_uri,
                "capabilities": {
                    "textDocument": {
                        "synchronization": { "didSave": true },
                        "publishDiagnostics": { "relatedInformation": true },
                        "completion": {
                            "completionItem": { "snippetSupport": false }
                        },
                        "hover": { "contentFormat": ["markdown", "plaintext"] }
                    }
                },
                "workspaceFolders": root_uri.map(|uri| json!([{ "uri": uri, "name": "root" }]))
            }),
        )?;
        let capabilities = result
            .get("capabilities")
            .cloned()
            .unwrap_or_else(|| json!({}));
        self.server_capabilities = Some(capabilities.clone());
        self.notify("initialized", json!({}))?;
        Ok(capabilities)
    }

    /// Memberi tahu server dokumen dibuka.
    pub fn did_open(
        &mut self,
        uri: &str,
        language_id: &str,
        version: i64,
        text: &str,
    ) -> Result<(), LspError> {
        self.notify(
            "textDocument/didOpen",
            json!({
                "textDocument": {
                    "uri": uri,
                    "languageId": language_id,
                    "version": version,
                    "text": text
                }
            }),
        )
    }

    /// Memberi tahu server dokumen berubah; sinkronisasi penuh,
    /// seluruh teks baru dikirim.
    pub fn did_change(&mut self, uri: &str, version: i64, text: &str) -> Result<(), LspError> {
        self.notify(
            "textDocument/didChange",
            json!({
                "textDocument": { "uri": uri, "version": version },
                "contentChanges": [{ "text": text }]
            }),
        )
    }

    /// Memberi tahu server dokumen ditutup.
    pub fn did_close(&mut self, uri: &str) -> Result<(), LspError> {
        self.notify(
            "textDocument/didClose",
            json!({ "textDocument": { "uri": uri } }),
        )
    }

    /// Meminta completion pada posisi dokumen.
    pub fn completion(
        &mut self,
        uri: &str,
        position: LspPosition,
    ) -> Result<Vec<LspCompletionItem>, LspError> {
        let result = self.request(
            "textDocument/completion",
            json!({
                "textDocument": { "uri": uri },
                "position": position.to_json()
            }),
        )?;
        let items = match &result {
            Value::Array(items) => items.clone(),
            Value::Object(object) => object
                .get("items")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default(),
            _ => Vec::new(),
        };
        Ok(items
            .iter()
            .filter_map(LspCompletionItem::from_json)
            .collect())
    }

    /// Meminta hover pada posisi dokumen.
    pub fn hover(
        &mut self,
        uri: &str,
        position: LspPosition,
    ) -> Result<Option<LspHover>, LspError> {
        let result = self.request(
            "textDocument/hover",
            json!({
                "textDocument": { "uri": uri },
                "position": position.to_json()
            }),
        )?;
        if result.is_null() {
            return Ok(None);
        }
        Ok(LspHover::from_json(&result))
    }

    /// Membaca pesan server yang tertunda sampai transport kosong
    /// atau tertutup, memperbarui diagnostik. Untuk transport
    /// memblokir seperti stdio, panggil hanya saat pesan memang
    /// diharapkan; permintaan biasa sudah memproses notifikasi yang
    /// datang di tengah jalan.
    pub fn poll_notifications(&mut self) -> Result<usize, LspError> {
        let mut handled = 0;
        while let Some(message) = self.transport.recv()? {
            self.handle_incoming(&message);
            handled += 1;
            if handled >= 64 {
                break;
            }
        }
        Ok(handled)
    }

    /// Meminta server berhenti rapi: `shutdown` lalu `exit`.
    pub fn shutdown(&mut self) -> Result<(), LspError> {
        let _ = self.request("shutdown", Value::Null);
        self.notify("exit", Value::Null)
    }

    fn request(&mut self, method: &str, params: Value) -> Result<Value, LspError> {
        let id = self.next_id;
        self.next_id += 1;
        self.transport.send(&json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": method,
            "params": params
        }))?;
        loop {
            let message = self.transport.recv()?.ok_or(LspError::Closed)?;
            if message.get("id").and_then(Value::as_i64) == Some(id) {
                if let Some(error) = message.get("error") {
                    return Err(LspError::Server {
                        code: error.get("code").and_then(Value::as_i64).unwrap_or(-1),
                        message: error
                            .get("message")
                            .and_then(Value::as_str)
                            .unwrap_or("error server tanpa pesan")
                            .to_owned(),
                    });
                }
                return Ok(message.get("result").cloned().unwrap_or(Value::Null));
            }
            self.handle_incoming(&message);
        }
    }

    fn notify(&mut self, method: &str, params: Value) -> Result<(), LspError> {
        self.transport.send(&json!({
            "jsonrpc": "2.0",
            "method": method,
            "params": params
        }))
    }

    fn handle_incoming(&mut self, message: &Value) {
        match message.get("method").and_then(Value::as_str) {
            Some("textDocument/publishDiagnostics") => {
                if let Some(params) = message.get("params") {
                    if let Some(uri) = params.get("uri").and_then(Value::as_str) {
                        let diagnostics = params
                            .get("diagnostics")
                            .and_then(Value::as_array)
                            .map(|items| {
                                items.iter().filter_map(LspDiagnostic::from_json).collect()
                            })
                            .unwrap_or_default();
                        self.diagnostics.insert(uri.to_owned(), diagnostics);
                    }
                }
            }
            Some(_) => self.notifications.push(message.clone()),
            None => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn mock_server(mut transport: MemoryTransport) -> std::thread::JoinHandle<Vec<String>> {
        std::thread::spawn(move || {
            let mut methods = Vec::new();
            while let Ok(Some(message)) = transport.recv() {
                let method = message
                    .get("method")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_owned();
                methods.push(method.clone());
                let id = message.get("id").cloned();
                match method.as_str() {
                    "initialize" => {
                        let _ = transport.send(&json!({
                            "jsonrpc": "2.0",
                            "id": id,
                            "result": {
                                "capabilities": {
                                    "textDocumentSync": 1,
                                    "completionProvider": {},
                                    "hoverProvider": true
                                }
                            }
                        }));
                    }
                    "textDocument/didOpen" | "textDocument/didChange" => {
                        let uri = message
                            .pointer("/params/textDocument/uri")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_owned();
                        let _ = transport.send(&json!({
                            "jsonrpc": "2.0",
                            "method": "textDocument/publishDiagnostics",
                            "params": {
                                "uri": uri,
                                "diagnostics": [{
                                    "range": {
                                        "start": { "line": 0, "character": 4 },
                                        "end": { "line": 0, "character": 9 }
                                    },
                                    "severity": 1,
                                    "source": "mock",
                                    "code": "E0001",
                                    "message": "nama tidak dikenal"
                                }]
                            }
                        }));
                    }
                    "textDocument/completion" => {
                        let _ = transport.send(&json!({
                            "jsonrpc": "2.0",
                            "id": id,
                            "result": {
                                "isIncomplete": false,
                                "items": [
                                    { "label": "tanam", "kind": 3, "detail": "fn tanam()", "insertText": "tanam()" },
                                    { "label": "pohon", "kind": 6 }
                                ]
                            }
                        }));
                    }
                    "textDocument/hover" => {
                        let _ = transport.send(&json!({
                            "jsonrpc": "2.0",
                            "id": id,
                            "result": {
                                "contents": { "kind": "markdown", "value": "```rust\nfn tanam()\n```" },
                                "range": {
                                    "start": { "line": 0, "character": 4 },
                                    "end": { "line": 0, "character": 9 }
                                }
                            }
                        }));
                    }
                    "shutdown" => {
                        let _ = transport.send(&json!({
                            "jsonrpc": "2.0",
                            "id": id,
                            "result": null
                        }));
                    }
                    "exit" => break,
                    _ => {}
                }
            }
            methods
        })
    }

    #[test]
    fn mock_server_diagnostics_completion_hover() {
        let (client_transport, server_transport) = MemoryTransport::pair();
        let server = mock_server(server_transport);
        let mut client = LspClient::new(client_transport);
        let capabilities = client.initialize(Some("file:///proyek")).unwrap();
        assert_eq!(capabilities["hoverProvider"], json!(true));
        client
            .did_open("file:///proyek/main.rs", "rust", 1, "let sawit = 1;\n")
            .unwrap();
        let items = client
            .completion("file:///proyek/main.rs", LspPosition::new(0, 4))
            .unwrap();
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].label, "tanam");
        assert_eq!(items[0].kind, CompletionKind::Function);
        assert_eq!(items[0].insert_text, "tanam()");
        let hover = client
            .hover("file:///proyek/main.rs", LspPosition::new(0, 5))
            .unwrap()
            .expect("hover ada");
        assert!(hover.contents.contains("fn tanam()"));
        let diagnostics = client.diagnostics("file:///proyek/main.rs");
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].severity, DiagnosticSeverity::Error);
        assert_eq!(diagnostics[0].message, "nama tidak dikenal");
        assert_eq!(diagnostics[0].code.as_deref(), Some("E0001"));
        client
            .did_change("file:///proyek/main.rs", 2, "let hutan = 1;\n")
            .unwrap();
        client.shutdown().unwrap();
        let methods = server.join().unwrap();
        assert_eq!(
            methods,
            vec![
                "initialize",
                "initialized",
                "textDocument/didOpen",
                "textDocument/completion",
                "textDocument/hover",
                "textDocument/didChange",
                "shutdown",
                "exit",
            ]
        );
    }

    #[test]
    fn content_length_framing_round_trip() {
        let message = json!({ "jsonrpc": "2.0", "method": "initialized", "params": {} });
        let mut bytes = Vec::new();
        write_message(&mut bytes, &message).unwrap();
        assert!(String::from_utf8_lossy(&bytes).starts_with("Content-Length: "));
        let mut reader = BufReader::new(Cursor::new(bytes));
        assert_eq!(read_message(&mut reader).unwrap(), Some(message));
        assert_eq!(read_message(&mut reader).unwrap(), None);
    }

    #[test]
    fn server_error_is_reported() {
        let (client_transport, mut server_transport) = MemoryTransport::pair();
        let server = std::thread::spawn(move || {
            if let Ok(Some(message)) = server_transport.recv() {
                let _ = server_transport.send(&json!({
                    "jsonrpc": "2.0",
                    "id": message.get("id").cloned().unwrap_or(Value::Null),
                    "error": { "code": -32601, "message": "metode tidak ada" }
                }));
            }
        });
        let mut client = LspClient::new(client_transport);
        let error = client
            .completion("file:///x.rs", LspPosition::new(0, 0))
            .unwrap_err();
        assert!(matches!(error, LspError::Server { code: -32601, .. }));
        server.join().unwrap();
    }
}
