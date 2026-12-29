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
//! `textDocument/hover`, `textDocument/inlayHint` (plus
//! `inlayHint/resolve`), `textDocument/signatureHelp`,
//! `textDocument/codeAction` (plus `codeAction/resolve`),
//! `workspace/executeCommand`, `shutdown`, dan `exit`.
//!
//! Request dari server ke klien juga dijawab supaya server tidak
//! menggantung: `workspace/applyEdit` diteruskan ke penangan yang
//! dipasang aplikasi lewat
//! [`LspClient::set_apply_edit_handler`] (tanpa penangan, dijawab
//! `applied: false` dengan alasan), `workspace/configuration`
//! dijawab `null` per butir, permintaan refresh
//! (`workspace/inlayHint/refresh` dan sejenisnya) dicatat sebagai
//! notifikasi lalu dijawab `null`, dan metode lain dijawab error
//! JSON-RPC `-32601` (metode tidak ditemukan).

use std::collections::BTreeMap;
use std::fmt;
use std::io::{BufRead, BufReader, Read, Write};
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
            u32::try_from(value.get("line")?.as_u64()?).ok()?,
            u32::try_from(value.get("character")?.as_u64()?).ok()?,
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

    /// Range kosong pada satu posisi (kursor tanpa seleksi).
    pub const fn point(position: LspPosition) -> Self {
        Self::new(position, position)
    }

    /// Apakah posisi berada di dalam range (ujung akhir eksklusif,
    /// kecuali range kosong yang hanya memuat posisinya sendiri).
    pub fn contains(self, position: LspPosition) -> bool {
        if self.start == self.end {
            return position == self.start;
        }
        position >= self.start && position < self.end
    }

    /// Apakah dua range bersinggungan atau tumpang tindih.
    pub fn intersects(self, other: Self) -> bool {
        self.start <= other.end && other.start <= self.end
    }

    fn to_json(self) -> Value {
        json!({ "start": self.start.to_json(), "end": self.end.to_json() })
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
#[derive(Debug, Clone, PartialEq)]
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
    /// Data buram milik server (`data`), dipertahankan apa adanya
    /// supaya bisa dikembalikan utuh pada konteks
    /// `textDocument/codeAction`; server memakai data ini untuk
    /// mengenali diagnostiknya sendiri.
    pub data: Option<Value>,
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
            data: value.get("data").cloned(),
        })
    }

    fn to_json(&self) -> Value {
        let mut object = json!({
            "range": self.range.to_json(),
            "severity": self.severity.code(),
            "message": self.message,
        });
        if let Some(source) = &self.source {
            object["source"] = json!(source);
        }
        if let Some(code) = &self.code {
            object["code"] = json!(code);
        }
        if let Some(data) = &self.data {
            object["data"] = data.clone();
        }
        object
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

/// Teks dari nilai dokumentasi/tooltip LSP: string polos atau
/// objek `MarkupContent` (`{ kind, value }`).
fn markup_text(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => Some(text.clone()),
        object => object
            .get("value")
            .and_then(Value::as_str)
            .map(str::to_owned),
    }
}

/// Mengurai larik JSON secara ketat: field yang tidak ada berarti
/// larik kosong, tetapi field yang ada dan bukan larik, atau satu
/// saja entrinya rusak, menggagalkan seluruhnya. Untuk edit teks,
/// parameter, dan sejenisnya, membuang entri rusak diam-diam
/// mengubah makna sisanya (edit terapan sebagian, indeks parameter
/// aktif bergeser, operasi berkas hilang).
fn parse_array_strict<T>(
    value: Option<&Value>,
    parse: impl Fn(&Value) -> Option<T>,
) -> Option<Vec<T>> {
    match value {
        None => Some(Vec::new()),
        Some(Value::Array(items)) => items.iter().map(parse).collect(),
        Some(_) => None,
    }
}

/// Lokasi di dokumen lain (URI + range), misalnya tujuan label
/// inlay hint yang bisa diklik.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LspLocation {
    /// URI dokumen tujuan.
    pub uri: String,
    /// Range di dokumen tujuan.
    pub range: LspRange,
}

impl LspLocation {
    fn from_json(value: &Value) -> Option<Self> {
        Some(Self {
            uri: value.get("uri")?.as_str()?.to_owned(),
            range: LspRange::from_json(value.get("range")?)?,
        })
    }

    fn to_json(&self) -> Value {
        json!({ "uri": self.uri, "range": self.range.to_json() })
    }
}

/// Satu edit teks: ganti `range` dengan `new_text` (range kosong
/// berarti sisip, `new_text` kosong berarti hapus).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LspTextEdit {
    /// Range yang diganti, dalam koordinat dokumen sebelum edit.
    pub range: LspRange,
    /// Teks pengganti.
    pub new_text: String,
    /// Identitas anotasi perubahan (`annotationId` pada
    /// `AnnotatedTextEdit`), mengacu ke
    /// [`LspWorkspaceEdit::change_annotations`].
    pub annotation_id: Option<String>,
}

impl LspTextEdit {
    /// Membuat edit penggantian.
    pub fn new(range: LspRange, new_text: impl Into<String>) -> Self {
        Self {
            range,
            new_text: new_text.into(),
            annotation_id: None,
        }
    }

    fn from_json(value: &Value) -> Option<Self> {
        Some(Self {
            range: LspRange::from_json(value.get("range")?)?,
            new_text: value.get("newText")?.as_str()?.to_owned(),
            annotation_id: value
                .get("annotationId")
                .and_then(Value::as_str)
                .map(str::to_owned),
        })
    }

    fn to_json(&self) -> Value {
        let mut object = json!({
            "range": self.range.to_json(),
            "newText": self.new_text,
        });
        if let Some(annotation_id) = &self.annotation_id {
            object["annotationId"] = json!(annotation_id);
        }
        object
    }
}

/// Anotasi satu kelompok perubahan pada workspace edit, misalnya
/// label "Ubah nama simbol" yang perlu konfirmasi pengguna.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LspChangeAnnotation {
    /// Label kelompok perubahan.
    pub label: String,
    /// Apakah pengguna harus mengonfirmasi sebelum diterapkan.
    pub needs_confirmation: bool,
    /// Keterangan tambahan, bila ada.
    pub description: Option<String>,
}

impl LspChangeAnnotation {
    fn from_json(value: &Value) -> Option<Self> {
        Some(Self {
            label: value.get("label")?.as_str()?.to_owned(),
            needs_confirmation: value
                .get("needsConfirmation")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            description: value
                .get("description")
                .and_then(Value::as_str)
                .map(str::to_owned),
        })
    }

    fn to_json(&self) -> Value {
        let mut object = json!({ "label": self.label });
        if self.needs_confirmation {
            object["needsConfirmation"] = json!(true);
        }
        if let Some(description) = &self.description {
            object["description"] = json!(description);
        }
        object
    }
}

/// Satu perubahan dokumen pada `documentChanges` workspace edit:
/// edit teks satu dokumen, atau operasi berkas
/// buat/ganti-nama/hapus.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LspDocumentChange {
    /// Edit teks pada satu dokumen (`TextDocumentEdit`).
    TextDocument {
        /// URI dokumen yang diedit.
        uri: String,
        /// Versi dokumen yang diharapkan server, bila dikirim.
        version: Option<i64>,
        /// Edit teksnya, dalam koordinat dokumen sebelum edit.
        edits: Vec<LspTextEdit>,
    },
    /// Buat berkas baru (`CreateFile`).
    Create {
        /// URI berkas yang dibuat.
        uri: String,
        /// Timpa berkas yang sudah ada.
        overwrite: bool,
        /// Abaikan bila berkas sudah ada.
        ignore_if_exists: bool,
    },
    /// Ganti nama berkas (`RenameFile`).
    Rename {
        /// URI lama.
        old_uri: String,
        /// URI baru.
        new_uri: String,
        /// Timpa berkas tujuan yang sudah ada.
        overwrite: bool,
        /// Abaikan bila berkas tujuan sudah ada.
        ignore_if_exists: bool,
    },
    /// Hapus berkas (`DeleteFile`).
    Delete {
        /// URI berkas yang dihapus.
        uri: String,
        /// Hapus folder beserta isinya.
        recursive: bool,
        /// Abaikan bila berkas tidak ada.
        ignore_if_not_exists: bool,
    },
}

impl LspDocumentChange {
    fn from_json(value: &Value) -> Option<Self> {
        let option_bool = |name: &str| {
            value
                .pointer(&format!("/options/{name}"))
                .and_then(Value::as_bool)
                .unwrap_or(false)
        };
        match value.get("kind") {
            Some(Value::String(kind)) => match kind.as_str() {
                "create" => Some(Self::Create {
                    uri: value.get("uri")?.as_str()?.to_owned(),
                    overwrite: option_bool("overwrite"),
                    ignore_if_exists: option_bool("ignoreIfExists"),
                }),
                "rename" => Some(Self::Rename {
                    old_uri: value.get("oldUri")?.as_str()?.to_owned(),
                    new_uri: value.get("newUri")?.as_str()?.to_owned(),
                    overwrite: option_bool("overwrite"),
                    ignore_if_exists: option_bool("ignoreIfExists"),
                }),
                "delete" => Some(Self::Delete {
                    uri: value.get("uri")?.as_str()?.to_owned(),
                    recursive: option_bool("recursive"),
                    ignore_if_not_exists: option_bool("ignoreIfNotExists"),
                }),
                _ => None,
            },
            Some(_) => None,
            None => {
                let document = value.get("textDocument")?;
                Some(Self::TextDocument {
                    uri: document.get("uri")?.as_str()?.to_owned(),
                    version: document.get("version").and_then(Value::as_i64),
                    edits: parse_array_strict(value.get("edits"), LspTextEdit::from_json)?,
                })
            }
        }
    }

    fn to_json(&self) -> Value {
        match self {
            Self::TextDocument {
                uri,
                version,
                edits,
            } => json!({
                "textDocument": { "uri": uri, "version": version },
                "edits": edits.iter().map(LspTextEdit::to_json).collect::<Vec<_>>(),
            }),
            Self::Create {
                uri,
                overwrite,
                ignore_if_exists,
            } => json!({
                "kind": "create",
                "uri": uri,
                "options": { "overwrite": overwrite, "ignoreIfExists": ignore_if_exists },
            }),
            Self::Rename {
                old_uri,
                new_uri,
                overwrite,
                ignore_if_exists,
            } => json!({
                "kind": "rename",
                "oldUri": old_uri,
                "newUri": new_uri,
                "options": { "overwrite": overwrite, "ignoreIfExists": ignore_if_exists },
            }),
            Self::Delete {
                uri,
                recursive,
                ignore_if_not_exists,
            } => json!({
                "kind": "delete",
                "uri": uri,
                "options": { "recursive": recursive, "ignoreIfNotExists": ignore_if_not_exists },
            }),
        }
    }
}

/// Edit lintas dokumen dari server: isi `edit` code action dan
/// parameter `workspace/applyEdit`.
///
/// Server mengirim salah satu dari `changes` (peta URI ke edit) atau
/// `document_changes` (daftar berurutan yang juga bisa berisi
/// operasi berkas); bila keduanya ada, `document_changes` yang
/// berlaku menurut spesifikasi. [`LspWorkspaceEdit::edits_for`]
/// mengikuti aturan itu.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LspWorkspaceEdit {
    /// Edit per URI dokumen (bentuk `changes`).
    pub changes: BTreeMap<String, Vec<LspTextEdit>>,
    /// Perubahan berurutan (bentuk `documentChanges`).
    pub document_changes: Vec<LspDocumentChange>,
    /// Anotasi kelompok perubahan per identitasnya.
    pub change_annotations: BTreeMap<String, LspChangeAnnotation>,
}

impl LspWorkspaceEdit {
    /// Apakah edit ini tidak mengubah apa pun.
    pub fn is_empty(&self) -> bool {
        self.changes.values().all(Vec::is_empty) && self.document_changes.is_empty()
    }

    /// Apakah edit ini berisi operasi berkas buat/ganti-nama/hapus,
    /// yang tidak bisa diterapkan editor teks saja.
    pub fn has_resource_operations(&self) -> bool {
        self.document_changes
            .iter()
            .any(|change| !matches!(change, LspDocumentChange::TextDocument { .. }))
    }

    /// Edit teks untuk satu URI dokumen, mengikuti aturan
    /// `documentChanges` mengalahkan `changes`.
    pub fn edits_for(&self, uri: &str) -> Vec<&LspTextEdit> {
        if !self.document_changes.is_empty() {
            return self
                .document_changes
                .iter()
                .filter_map(|change| match change {
                    LspDocumentChange::TextDocument {
                        uri: change_uri,
                        edits,
                        ..
                    } if change_uri == uri => Some(edits.iter()),
                    _ => None,
                })
                .flatten()
                .collect();
        }
        self.changes
            .get(uri)
            .map(|edits| edits.iter().collect())
            .unwrap_or_default()
    }

    /// Semua URI dokumen yang disentuh edit teksnya.
    pub fn uris(&self) -> Vec<&str> {
        if !self.document_changes.is_empty() {
            let mut uris: Vec<&str> = Vec::new();
            for change in &self.document_changes {
                if let LspDocumentChange::TextDocument { uri, .. } = change {
                    if !uris.contains(&uri.as_str()) {
                        uris.push(uri.as_str());
                    }
                }
            }
            return uris;
        }
        self.changes.keys().map(String::as_str).collect()
    }

    fn from_json(value: &Value) -> Option<Self> {
        if !value.is_object() {
            return None;
        }
        let mut changes = BTreeMap::new();
        if let Some(map) = value.get("changes") {
            for (uri, edits) in map.as_object()? {
                let edits = parse_array_strict(Some(edits), LspTextEdit::from_json)?;
                changes.insert(uri.clone(), edits);
            }
        }
        let document_changes =
            parse_array_strict(value.get("documentChanges"), LspDocumentChange::from_json)?;
        let mut change_annotations = BTreeMap::new();
        if let Some(map) = value.get("changeAnnotations") {
            for (id, annotation) in map.as_object()? {
                // Anotasi rusak tidak boleh hilang: kelompok yang
                // perlu konfirmasi bisa terapan tanpa konfirmasi.
                let annotation = LspChangeAnnotation::from_json(annotation)?;
                change_annotations.insert(id.clone(), annotation);
            }
        }
        Some(Self {
            changes,
            document_changes,
            change_annotations,
        })
    }

    fn to_json(&self) -> Value {
        let mut object = json!({});
        if !self.changes.is_empty() {
            let changes: serde_json::Map<String, Value> = self
                .changes
                .iter()
                .map(|(uri, edits)| {
                    (
                        uri.clone(),
                        Value::Array(edits.iter().map(LspTextEdit::to_json).collect()),
                    )
                })
                .collect();
            object["changes"] = Value::Object(changes);
        }
        if !self.document_changes.is_empty() {
            object["documentChanges"] = Value::Array(
                self.document_changes
                    .iter()
                    .map(LspDocumentChange::to_json)
                    .collect(),
            );
        }
        if !self.change_annotations.is_empty() {
            let annotations: serde_json::Map<String, Value> = self
                .change_annotations
                .iter()
                .map(|(id, annotation)| (id.clone(), annotation.to_json()))
                .collect();
            object["changeAnnotations"] = Value::Object(annotations);
        }
        object
    }
}

/// Perintah server yang dijalankan lewat `workspace/executeCommand`,
/// misalnya perintah di balik code action.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LspCommand {
    /// Judul perintah untuk ditampilkan.
    pub title: String,
    /// Identitas perintah di server.
    pub command: String,
    /// Argumen perintah, diteruskan apa adanya ke server.
    pub arguments: Vec<Value>,
}

impl LspCommand {
    fn from_json(value: &Value) -> Option<Self> {
        Some(Self {
            title: value
                .get("title")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned(),
            command: value.get("command")?.as_str()?.to_owned(),
            arguments: value
                .get("arguments")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default(),
        })
    }

    fn to_json(&self) -> Value {
        json!({
            "title": self.title,
            "command": self.command,
            "arguments": self.arguments,
        })
    }
}

/// Jenis inlay hint LSP.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InlayHintKind {
    /// Petunjuk tipe, misalnya `: u32` sesudah nama variabel.
    Type,
    /// Petunjuk nama parameter, misalnya `jumlah:` sebelum argumen.
    Parameter,
    /// Jenis lain dengan kode LSP-nya.
    Other(u64),
}

impl InlayHintKind {
    fn from_code(code: u64) -> Self {
        match code {
            1 => Self::Type,
            2 => Self::Parameter,
            other => Self::Other(other),
        }
    }

    /// Kode numerik LSP jenis ini.
    pub const fn code(self) -> u64 {
        match self {
            Self::Type => 1,
            Self::Parameter => 2,
            Self::Other(code) => code,
        }
    }
}

/// Satu potong label inlay hint; potongan bisa membawa tooltip,
/// tujuan lompat (misalnya definisi tipe), atau perintah.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct InlayHintLabelPart {
    /// Teks potongan label.
    pub value: String,
    /// Tooltip potongan ini, bila server mengirimnya.
    pub tooltip: Option<String>,
    /// Tujuan lompat saat potongan diklik, bila ada.
    pub location: Option<LspLocation>,
    /// Perintah saat potongan diklik, bila ada.
    pub command: Option<LspCommand>,
}

impl InlayHintLabelPart {
    /// Membuat potongan label teks polos.
    pub fn new(value: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            ..Self::default()
        }
    }

    fn from_json(value: &Value) -> Option<Self> {
        Some(Self {
            value: value.get("value")?.as_str()?.to_owned(),
            tooltip: value.get("tooltip").and_then(markup_text),
            location: value.get("location").and_then(LspLocation::from_json),
            command: value.get("command").and_then(LspCommand::from_json),
        })
    }

    fn to_json(&self) -> Value {
        let mut object = json!({ "value": self.value });
        if let Some(tooltip) = &self.tooltip {
            object["tooltip"] = json!(tooltip);
        }
        if let Some(location) = &self.location {
            object["location"] = location.to_json();
        }
        if let Some(command) = &self.command {
            object["command"] = command.to_json();
        }
        object
    }
}

/// Satu inlay hint dari server bahasa: teks sisipan yang digambar
/// di posisi dokumen tanpa menjadi bagian buffer.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LspInlayHint {
    /// Posisi sisipan di dokumen.
    pub position: LspPosition,
    /// Label sebagai potongan-potongan berurutan.
    pub label: Vec<InlayHintLabelPart>,
    /// Jenis hint, bila server mengirimnya.
    pub kind: Option<InlayHintKind>,
    /// Edit yang mewujudkan hint ini ke teks sungguhan, bila ada
    /// (misalnya menuliskan tipe yang disimpulkan).
    pub text_edits: Vec<LspTextEdit>,
    /// Tooltip hint keseluruhan, bila ada.
    pub tooltip: Option<String>,
    /// Beri satu spasi sebelum label saat digambar.
    pub padding_left: bool,
    /// Beri satu spasi sesudah label saat digambar.
    pub padding_right: bool,
    /// Data buram milik server, dikembalikan utuh pada
    /// `inlayHint/resolve`.
    pub data: Option<Value>,
}

impl LspInlayHint {
    /// Teks label gabungan tanpa padding.
    pub fn label_text(&self) -> String {
        self.label.iter().map(|part| part.value.as_str()).collect()
    }

    /// Teks label siap gambar, termasuk spasi padding yang diminta
    /// server.
    pub fn display_text(&self) -> String {
        let mut text = String::new();
        if self.padding_left {
            text.push(' ');
        }
        text.push_str(&self.label_text());
        if self.padding_right {
            text.push(' ');
        }
        text
    }

    fn from_json(value: &Value) -> Option<Self> {
        let label = match value.get("label")? {
            Value::String(text) => vec![InlayHintLabelPart::new(text.clone())],
            Value::Array(parts) => parts
                .iter()
                .map(InlayHintLabelPart::from_json)
                .collect::<Option<Vec<_>>>()?,
            _ => return None,
        };
        Some(Self {
            position: LspPosition::from_json(value.get("position")?)?,
            label,
            kind: value
                .get("kind")
                .and_then(Value::as_u64)
                .map(InlayHintKind::from_code),
            text_edits: parse_array_strict(value.get("textEdits"), LspTextEdit::from_json)?,
            tooltip: value.get("tooltip").and_then(markup_text),
            padding_left: value
                .get("paddingLeft")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            padding_right: value
                .get("paddingRight")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            data: value.get("data").cloned(),
        })
    }

    fn to_json(&self) -> Value {
        let mut object = json!({
            "position": self.position.to_json(),
            "label": self.label.iter().map(InlayHintLabelPart::to_json).collect::<Vec<_>>(),
        });
        if let Some(kind) = self.kind {
            object["kind"] = json!(kind.code());
        }
        if !self.text_edits.is_empty() {
            object["textEdits"] =
                Value::Array(self.text_edits.iter().map(LspTextEdit::to_json).collect());
        }
        if let Some(tooltip) = &self.tooltip {
            object["tooltip"] = json!(tooltip);
        }
        if self.padding_left {
            object["paddingLeft"] = json!(true);
        }
        if self.padding_right {
            object["paddingRight"] = json!(true);
        }
        if let Some(data) = &self.data {
            object["data"] = data.clone();
        }
        object
    }
}

/// Offset satuan UTF-16 menjadi offset byte di dalam `text`;
/// offset yang jatuh di tengah pasangan surrogate dijepit ke awal
/// karakternya, offset melewati ujung teks menghasilkan `None`.
fn utf16_offset_to_byte(text: &str, units: u32) -> Option<usize> {
    let target = units as usize;
    let mut consumed = 0_usize;
    for (index, ch) in text.char_indices() {
        if target <= consumed + ch.len_utf16() {
            return Some(if target == consumed + ch.len_utf16() {
                index + ch.len_utf8()
            } else {
                index
            });
        }
        consumed += ch.len_utf16();
    }
    if target == consumed {
        Some(text.len())
    } else {
        None
    }
}

/// Label satu parameter tanda tangan: teksnya langsung, atau
/// rentang offset UTF-16 `[awal, akhir)` di dalam label tanda
/// tangan (bentuk yang dikirim server bila klien menyatakan
/// `labelOffsetSupport`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParameterLabel {
    /// Teks label parameter, misalnya `jumlah: u32`.
    Text(String),
    /// Rentang offset satuan UTF-16 di label tanda tangan.
    Offsets(u32, u32),
}

impl ParameterLabel {
    /// Teks label parameter; bentuk offset dipotong dari
    /// `signature_label`.
    pub fn text(&self, signature_label: &str) -> String {
        match self {
            Self::Text(text) => text.clone(),
            Self::Offsets(..) => self
                .byte_range(signature_label)
                .map(|range| signature_label[range].to_owned())
                .unwrap_or_default(),
        }
    }

    /// Rentang byte label parameter di dalam `signature_label`,
    /// untuk menyorot parameter aktif. Bentuk teks dicari sebagai
    /// kemunculan pertama; `None` bila tidak ketemu atau offset
    /// server tidak valid.
    pub fn byte_range(&self, signature_label: &str) -> Option<std::ops::Range<usize>> {
        match self {
            Self::Text(text) => {
                if text.is_empty() {
                    return None;
                }
                let search_start = signature_label.find('(').map_or(0, |index| index + 1);
                let rel_start = signature_label[search_start..].find(text.as_str())?;
                let start = search_start + rel_start;
                Some(start..start + text.len())
            }
            Self::Offsets(start, end) => {
                let start = utf16_offset_to_byte(signature_label, *start)?;
                let end = utf16_offset_to_byte(signature_label, *end)?;
                (start <= end).then_some(start..end)
            }
        }
    }

    fn from_json(value: &Value) -> Option<Self> {
        match value {
            Value::String(text) => Some(Self::Text(text.clone())),
            Value::Array(pair) if pair.len() == 2 => Some(Self::Offsets(
                u32::try_from(pair[0].as_u64()?).ok()?,
                u32::try_from(pair[1].as_u64()?).ok()?,
            )),
            _ => None,
        }
    }
}

/// Satu parameter pada tanda tangan fungsi.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LspParameterInformation {
    /// Label parameter.
    pub label: ParameterLabel,
    /// Dokumentasi parameter, bila server mengirimnya.
    pub documentation: Option<String>,
}

impl LspParameterInformation {
    fn from_json(value: &Value) -> Option<Self> {
        Some(Self {
            label: ParameterLabel::from_json(value.get("label")?)?,
            documentation: value.get("documentation").and_then(markup_text),
        })
    }
}

/// Satu tanda tangan (satu overload) pada bantuan tanda tangan.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LspSignatureInformation {
    /// Label tanda tangan utuh, misalnya `fn tanam(jumlah: u32)`.
    pub label: String,
    /// Dokumentasi tanda tangan, bila ada.
    pub documentation: Option<String>,
    /// Parameter-parameter tanda tangan, berurutan.
    pub parameters: Vec<LspParameterInformation>,
    /// Parameter aktif khusus tanda tangan ini; bila ada, nilai ini
    /// mengalahkan [`LspSignatureHelp::active_parameter`].
    pub active_parameter: Option<usize>,
}

impl LspSignatureInformation {
    /// Teks label parameter ke-`index`, bila ada.
    pub fn parameter_label_text(&self, index: usize) -> Option<String> {
        self.parameters
            .get(index)
            .map(|parameter| parameter.label.text(&self.label))
    }

    fn from_json(value: &Value) -> Option<Self> {
        Some(Self {
            label: value.get("label")?.as_str()?.to_owned(),
            documentation: value.get("documentation").and_then(markup_text),
            parameters: parse_array_strict(
                value.get("parameters"),
                LspParameterInformation::from_json,
            )?,
            active_parameter: value
                .get("activeParameter")
                .and_then(Value::as_u64)
                .map(|index| index as usize),
        })
    }
}

/// Bantuan tanda tangan dari server: daftar overload beserta
/// overload dan parameter yang sedang aktif di posisi kursor.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LspSignatureHelp {
    /// Semua overload yang dikenal server.
    pub signatures: Vec<LspSignatureInformation>,
    /// Indeks overload aktif; kosong atau di luar rentang berarti
    /// overload pertama (aturan spesifikasi).
    pub active_signature: Option<usize>,
    /// Indeks parameter aktif; kosong berarti parameter pertama.
    /// Nilai per-tanda tangan
    /// ([`LspSignatureInformation::active_parameter`]) mengalahkan
    /// nilai ini.
    pub active_parameter: Option<usize>,
}

impl LspSignatureHelp {
    /// Indeks overload aktif yang sudah dijepit ke daftar; `None`
    /// bila server tidak mengirim overload sama sekali.
    pub fn active_signature_index(&self) -> Option<usize> {
        if self.signatures.is_empty() {
            return None;
        }
        match self.active_signature {
            Some(index) if index < self.signatures.len() => Some(index),
            _ => Some(0),
        }
    }

    /// Overload aktif.
    pub fn active_signature(&self) -> Option<&LspSignatureInformation> {
        self.signatures.get(self.active_signature_index()?)
    }

    /// Indeks parameter aktif pada overload aktif, dijepit ke
    /// parameter terakhir bila kursor sudah melewati parameter
    /// terakhir (misalnya argumen variadik); `None` bila overload
    /// aktif tidak berparameter.
    pub fn active_parameter_index(&self) -> Option<usize> {
        let signature = self.active_signature()?;
        if signature.parameters.is_empty() {
            return None;
        }
        let index = signature
            .active_parameter
            .or(self.active_parameter)
            .unwrap_or(0);
        Some(index.min(signature.parameters.len() - 1))
    }

    /// Parameter aktif pada overload aktif.
    pub fn active_parameter(&self) -> Option<&LspParameterInformation> {
        let signature = self.active_signature()?;
        signature.parameters.get(self.active_parameter_index()?)
    }

    /// Rentang byte parameter aktif di dalam label overload aktif,
    /// untuk penyorotan; `None` bila label parameter tidak ketemu
    /// di label tanda tangan.
    pub fn active_parameter_byte_range(&self) -> Option<std::ops::Range<usize>> {
        let signature = self.active_signature()?;
        let parameter = self.active_parameter()?;
        parameter.label.byte_range(&signature.label)
    }

    /// Label overload aktif terpotong menjadi segmen
    /// `(teks, apakah parameter aktif)`, siap digambar dengan
    /// parameter aktif disorot. Tanpa parameter aktif yang bisa
    /// disorot, hasilnya satu segmen utuh.
    pub fn label_segments(&self) -> Vec<(String, bool)> {
        let Some(signature) = self.active_signature() else {
            return Vec::new();
        };
        let label = &signature.label;
        match self.active_parameter_byte_range() {
            Some(range) if !range.is_empty() => {
                let mut segments = Vec::new();
                if range.start > 0 {
                    segments.push((label[..range.start].to_owned(), false));
                }
                segments.push((label[range.clone()].to_owned(), true));
                if range.end < label.len() {
                    segments.push((label[range.end..].to_owned(), false));
                }
                segments
            }
            _ => vec![(label.clone(), false)],
        }
    }

    fn from_json(value: &Value) -> Option<Self> {
        Some(Self {
            signatures: parse_array_strict(
                value.get("signatures"),
                LspSignatureInformation::from_json,
            )?,
            active_signature: value
                .get("activeSignature")
                .and_then(Value::as_u64)
                .map(|index| index as usize),
            active_parameter: value
                .get("activeParameter")
                .and_then(Value::as_u64)
                .map(|index| index as usize),
        })
    }
}

/// Cara bantuan tanda tangan terpicu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SignatureHelpTriggerKind {
    /// Diminta manual oleh pengguna (misalnya pintasan papan ketik).
    Invoked,
    /// Karakter pemicu diketik, misalnya `(` atau `,`.
    TriggerCharacter,
    /// Isi dokumen berubah selagi bantuan tampil (picu ulang).
    ContentChange,
}

impl SignatureHelpTriggerKind {
    /// Kode numerik LSP jenis pemicu ini.
    pub const fn code(self) -> u64 {
        match self {
            Self::Invoked => 1,
            Self::TriggerCharacter => 2,
            Self::ContentChange => 3,
        }
    }
}

/// Konteks pemicu bantuan tanda tangan yang dikirim ke server.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LspSignatureHelpContext {
    /// Cara terpicu.
    pub trigger_kind: SignatureHelpTriggerKind,
    /// Karakter pemicu, untuk
    /// [`SignatureHelpTriggerKind::TriggerCharacter`].
    pub trigger_character: Option<String>,
    /// Apakah ini picu ulang selagi bantuan sebelumnya masih tampil.
    pub is_retrigger: bool,
}

impl LspSignatureHelpContext {
    /// Konteks permintaan manual.
    pub fn invoked() -> Self {
        Self {
            trigger_kind: SignatureHelpTriggerKind::Invoked,
            trigger_character: None,
            is_retrigger: false,
        }
    }

    /// Konteks karakter pemicu yang baru diketik.
    pub fn trigger_character(character: char, is_retrigger: bool) -> Self {
        Self {
            trigger_kind: SignatureHelpTriggerKind::TriggerCharacter,
            trigger_character: Some(character.to_string()),
            is_retrigger,
        }
    }

    /// Konteks perubahan isi selagi bantuan tampil.
    pub fn content_change() -> Self {
        Self {
            trigger_kind: SignatureHelpTriggerKind::ContentChange,
            trigger_character: None,
            is_retrigger: true,
        }
    }

    fn to_json(&self) -> Value {
        let mut object = json!({
            "triggerKind": self.trigger_kind.code(),
            "isRetrigger": self.is_retrigger,
        });
        if let Some(character) = &self.trigger_character {
            object["triggerCharacter"] = json!(character);
        }
        object
    }
}

/// Cara daftar code action diminta.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CodeActionTriggerKind {
    /// Diminta manual oleh pengguna (misalnya Ctrl+. atau menu).
    Invoked,
    /// Diminta otomatis oleh editor, misalnya saat kursor berhenti
    /// di diagnostik.
    Automatic,
}

impl CodeActionTriggerKind {
    /// Kode numerik LSP jenis pemicu ini.
    pub const fn code(self) -> u64 {
        match self {
            Self::Invoked => 1,
            Self::Automatic => 2,
        }
    }
}

/// Satu code action dari server: perbaikan cepat, refactor, atau
/// aksi sumber, beserta edit dan/atau perintah yang menjalankannya.
///
/// Balasan server berbentuk campuran `CodeAction` dan `Command`
/// polos; keduanya dinormalkan ke struct ini (bentuk `Command`
/// menjadi action yang hanya berisi [`LspCodeAction::command`]).
/// Action yang `edit` dan `command`-nya sama-sama kosong biasanya
/// baru terisi sesudah [`LspClient::resolve_code_action`].
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LspCodeAction {
    /// Judul action untuk ditampilkan di menu.
    pub title: String,
    /// Jenis hierarkis action, misalnya `quickfix`,
    /// `refactor.extract`, atau `source.organizeImports`.
    pub kind: Option<String>,
    /// Diagnostik yang diperbaiki action ini, bila server
    /// menyebutnya.
    pub diagnostics: Vec<LspDiagnostic>,
    /// Action pilihan utama server (misalnya untuk pintasan
    /// perbaikan cepat langsung).
    pub is_preferred: bool,
    /// Alasan action nonaktif; terisi berarti action ditampilkan
    /// redup dan tidak bisa dijalankan.
    pub disabled_reason: Option<String>,
    /// Edit yang diterapkan saat action dipilih, bila sudah ada.
    pub edit: Option<LspWorkspaceEdit>,
    /// Perintah yang dijalankan sesudah edit (atau sebagai
    /// satu-satunya isi action).
    pub command: Option<LspCommand>,
    /// Data buram milik server, dikembalikan utuh pada
    /// `codeAction/resolve`.
    pub data: Option<Value>,
}

impl LspCodeAction {
    /// Membuat action berjudul saja.
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            ..Self::default()
        }
    }

    /// Apakah action nonaktif.
    pub fn is_disabled(&self) -> bool {
        self.disabled_reason.is_some()
    }

    /// Apakah action masih perlu di-resolve ke server untuk
    /// mendapatkan edit/perintahnya: keduanya kosong tetapi server
    /// menitipkan `data`.
    pub fn needs_resolve(&self) -> bool {
        self.edit.is_none() && self.command.is_none() && self.data.is_some()
    }

    /// Apakah jenis action ini sama dengan atau turunan dari
    /// `kind_prefix` (misalnya `refactor` cocok untuk
    /// `refactor.extract` tetapi tidak untuk `refactoring`).
    pub fn kind_matches(&self, kind_prefix: &str) -> bool {
        match &self.kind {
            Some(kind) => {
                kind == kind_prefix
                    || kind
                        .strip_prefix(kind_prefix)
                        .is_some_and(|rest| rest.starts_with('.'))
            }
            None => false,
        }
    }

    fn from_json(value: &Value) -> Option<Self> {
        // Bentuk Command polos: field `command` berupa string.
        if value.get("command").is_some_and(Value::is_string) {
            let command = LspCommand::from_json(value)?;
            return Some(Self {
                title: command.title.clone(),
                command: Some(command),
                ..Self::default()
            });
        }
        Some(Self {
            title: value.get("title")?.as_str()?.to_owned(),
            kind: value.get("kind").and_then(Value::as_str).map(str::to_owned),
            diagnostics: value
                .get("diagnostics")
                .and_then(Value::as_array)
                .map(|items| items.iter().filter_map(LspDiagnostic::from_json).collect())
                .unwrap_or_default(),
            is_preferred: value
                .get("isPreferred")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            disabled_reason: value
                .pointer("/disabled/reason")
                .and_then(Value::as_str)
                .map(str::to_owned),
            edit: match value.get("edit") {
                None | Some(Value::Null) => None,
                Some(edit) => Some(LspWorkspaceEdit::from_json(edit)?),
            },
            command: match value.get("command") {
                None | Some(Value::Null) => None,
                Some(command) => Some(LspCommand::from_json(command)?),
            },
            data: value.get("data").cloned(),
        })
    }

    fn to_json(&self) -> Value {
        let mut object = json!({ "title": self.title });
        if let Some(kind) = &self.kind {
            object["kind"] = json!(kind);
        }
        if !self.diagnostics.is_empty() {
            object["diagnostics"] = Value::Array(
                self.diagnostics
                    .iter()
                    .map(LspDiagnostic::to_json)
                    .collect(),
            );
        }
        if self.is_preferred {
            object["isPreferred"] = json!(true);
        }
        if let Some(reason) = &self.disabled_reason {
            object["disabled"] = json!({ "reason": reason });
        }
        if let Some(edit) = &self.edit {
            object["edit"] = edit.to_json();
        }
        if let Some(command) = &self.command {
            object["command"] = command.to_json();
        }
        if let Some(data) = &self.data {
            object["data"] = data.clone();
        }
        object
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

/// Batas ukuran maksimum satu pesan LSP (32 MiB).
pub const MAX_MESSAGE_BYTES: usize = 32 * 1024 * 1024;

/// Batas maksimum notifikasi yang disimpan di ring buffer [`LspClient`].
pub const MAX_NOTIFICATIONS: usize = 1024;

/// Membaca satu pesan ber-framing `Content-Length` LSP; `None` pada
/// akhir aliran yang bersih.
pub fn read_message(reader: &mut impl BufRead) -> Result<Option<Value>, LspError> {
    let mut content_length: Option<usize> = None;
    loop {
        let mut line = String::new();
        let read = reader.by_ref().take(64 * 1024 + 1).read_line(&mut line)?;
        if read == 0 {
            return Ok(None);
        }
        if line.len() > 64 * 1024 {
            return Err(LspError::Protocol("header LSP terlalu panjang".to_owned()));
        }
        let line = line.trim_end_matches(['\r', '\n']);
        if line.is_empty() {
            break;
        }
        if let Some((name, value)) = line.split_once(':') {
            if name.trim().eq_ignore_ascii_case("content-length") {
                if content_length.is_some() {
                    return Err(LspError::Protocol(
                        "header Content-Length duplikat".to_owned(),
                    ));
                }
                let parsed: usize = value
                    .trim()
                    .parse()
                    .map_err(|_| LspError::Protocol("Content-Length LSP tidak valid".to_owned()))?;
                if parsed > MAX_MESSAGE_BYTES {
                    return Err(LspError::Protocol(format!(
                        "Content-Length LSP melebihi batas maksimum {MAX_MESSAGE_BYTES} byte"
                    )));
                }
                content_length = Some(parsed);
            }
        }
    }
    let length = content_length
        .ok_or_else(|| LspError::Protocol("header Content-Length hilang".to_owned()))?;
    // Jangan pra-alokasi sebesar Content-Length dari server yang
    // belum tentu jujur; baca bertahap dan periksa panjang sebenarnya.
    let mut body = Vec::new();
    reader.take(length as u64).read_to_end(&mut body)?;
    if body.len() != length {
        return Err(LspError::Protocol(
            "isi pesan LSP terpotong sebelum Content-Length terpenuhi".to_owned(),
        ));
    }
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
        if matches!(self.child.try_wait(), Ok(Some(_))) {
            return;
        }
        let _ = write_message(
            &mut self.stdin,
            &json!({
                "jsonrpc": "2.0",
                "id": i64::MAX,
                "method": "shutdown",
                "params": Value::Null,
            }),
        );
        let _ = write_message(
            &mut self.stdin,
            &json!({
                "jsonrpc": "2.0",
                "method": "exit",
                "params": Value::Null,
            }),
        );
        let deadline = std::time::Instant::now() + std::time::Duration::from_millis(200);
        while std::time::Instant::now() < deadline {
            match self.child.try_wait() {
                Ok(Some(_)) => return,
                Ok(None) => std::thread::sleep(std::time::Duration::from_millis(10)),
                Err(_) => break,
            }
        }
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

/// Penangan permintaan `workspace/applyEdit` dari server:
/// menerima edit yang diminta dan mengembalikan apakah edit
/// berhasil diterapkan.
pub type ApplyEditHandler = Box<dyn FnMut(&LspWorkspaceEdit) -> bool + Send>;

/// Klien LSP dasar di atas satu transport.
pub struct LspClient<T: LspTransport> {
    transport: T,
    next_id: i64,
    diagnostics: BTreeMap<String, Vec<LspDiagnostic>>,
    notifications: Vec<Value>,
    server_capabilities: Option<Value>,
    apply_edit_handler: Option<ApplyEditHandler>,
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
            apply_edit_handler: None,
        }
    }

    /// Memasang penangan `workspace/applyEdit`: dipanggil dengan
    /// edit yang diminta server (misalnya hasil menjalankan perintah
    /// code action) dan mengembalikan apakah edit berhasil
    /// diterapkan, yang diteruskan ke server sebagai `applied`.
    /// Tanpa penangan, permintaan applyEdit dijawab
    /// `applied: false` beserta alasannya.
    pub fn set_apply_edit_handler(
        &mut self,
        handler: impl FnMut(&LspWorkspaceEdit) -> bool + Send + 'static,
    ) {
        self.apply_edit_handler = Some(Box::new(handler));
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

    /// Notifikasi server selain diagnostik yang sudah diterima
    /// (dibatasi sampai [`MAX_NOTIFICATIONS`] entri terakhir).
    pub fn notifications(&self) -> &[Value] {
        &self.notifications
    }

    /// Mengambil dan mengosongkan seluruh notifikasi server yang tertunda.
    pub fn drain_notifications(&mut self) -> Vec<Value> {
        std::mem::take(&mut self.notifications)
    }

    fn push_notification(&mut self, message: Value) {
        if self.notifications.len() >= MAX_NOTIFICATIONS {
            let excess = self.notifications.len() + 1 - MAX_NOTIFICATIONS;
            self.notifications.drain(0..excess);
        }
        self.notifications.push(message);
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
                    "workspace": {
                        "applyEdit": true,
                        "workspaceEdit": {
                            "documentChanges": true,
                            "changeAnnotationSupport": { "groupsOnLabel": true }
                        },
                        "executeCommand": { "dynamicRegistration": false },
                        "configuration": true
                    },
                    "textDocument": {
                        "synchronization": { "didSave": true },
                        "publishDiagnostics": {
                            "relatedInformation": true,
                            "dataSupport": true
                        },
                        "completion": {
                            "completionItem": { "snippetSupport": false }
                        },
                        "hover": { "contentFormat": ["markdown", "plaintext"] },
                        "inlayHint": {
                            "resolveSupport": {
                                "properties": ["tooltip", "textEdits", "label.tooltip", "label.location", "label.command"]
                            }
                        },
                        "signatureHelp": {
                            "contextSupport": true,
                            "signatureInformation": {
                                "documentationFormat": ["markdown", "plaintext"],
                                "parameterInformation": { "labelOffsetSupport": true },
                                "activeParameterSupport": true
                            }
                        },
                        "codeAction": {
                            "dataSupport": true,
                            "isPreferredSupport": true,
                            "disabledSupport": true,
                            "resolveSupport": { "properties": ["edit", "command"] },
                            "codeActionLiteralSupport": {
                                "codeActionKind": {
                                    "valueSet": ["", "quickfix", "refactor", "refactor.extract", "refactor.inline", "refactor.rewrite", "source", "source.organizeImports", "source.fixAll"]
                                }
                            }
                        }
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

    /// Memberi tahu server dokumen disimpan (`textDocument/didSave`).
    pub fn did_save(&mut self, uri: &str, text: Option<&str>) -> Result<(), LspError> {
        let mut params = json!({ "textDocument": { "uri": uri } });
        if let Some(text) = text {
            params["text"] = json!(text);
        }
        self.notify("textDocument/didSave", params)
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

    /// Meminta inlay hint untuk rentang dokumen yang terlihat.
    /// Balasan `null` dari server berarti tidak ada hint.
    pub fn inlay_hints(
        &mut self,
        uri: &str,
        range: LspRange,
    ) -> Result<Vec<LspInlayHint>, LspError> {
        let result = self.request(
            "textDocument/inlayHint",
            json!({
                "textDocument": { "uri": uri },
                "range": range.to_json()
            }),
        )?;
        if result.is_null() {
            return Ok(Vec::new());
        }
        parse_array_strict(Some(&result), LspInlayHint::from_json).ok_or_else(|| {
            LspError::Protocol("balasan textDocument/inlayHint tidak valid".to_owned())
        })
    }

    /// Meminta server melengkapi satu inlay hint
    /// (`inlayHint/resolve`), misalnya tooltip dan text edit yang
    /// belum dikirim pada daftar awal. Hint dikembalikan utuh
    /// termasuk `data`-nya.
    pub fn resolve_inlay_hint(&mut self, hint: &LspInlayHint) -> Result<LspInlayHint, LspError> {
        let result = self.request("inlayHint/resolve", hint.to_json())?;
        LspInlayHint::from_json(&result).ok_or_else(|| {
            LspError::Protocol("balasan inlayHint/resolve tidak berbentuk hint".to_owned())
        })
    }

    /// Meminta bantuan tanda tangan pada posisi dokumen, tanpa
    /// konteks pemicu. Balasan `null` berarti kursor tidak berada
    /// di dalam panggilan yang dikenal server.
    pub fn signature_help(
        &mut self,
        uri: &str,
        position: LspPosition,
    ) -> Result<Option<LspSignatureHelp>, LspError> {
        self.signature_help_with_context(uri, position, None)
    }

    /// Meminta bantuan tanda tangan dengan konteks pemicu, misalnya
    /// karakter `(` atau `,` yang baru diketik, supaya server tahu
    /// parameter aktif harus maju.
    pub fn signature_help_with_context(
        &mut self,
        uri: &str,
        position: LspPosition,
        context: Option<&LspSignatureHelpContext>,
    ) -> Result<Option<LspSignatureHelp>, LspError> {
        let mut params = json!({
            "textDocument": { "uri": uri },
            "position": position.to_json()
        });
        if let Some(context) = context {
            params["context"] = context.to_json();
        }
        let result = self.request("textDocument/signatureHelp", params)?;
        if result.is_null() {
            return Ok(None);
        }
        Ok(LspSignatureHelp::from_json(&result))
    }

    /// Meminta code action untuk rentang dokumen (seleksi atau
    /// titik kursor), dengan diagnostik yang bersinggungan rentang
    /// itu sebagai konteks supaya server bisa menawarkan perbaikan
    /// cepatnya. `only` membatasi jenis action (misalnya
    /// `&["quickfix"]` atau `&["source.organizeImports"]`); kosong
    /// berarti semua jenis.
    pub fn code_actions(
        &mut self,
        uri: &str,
        range: LspRange,
        diagnostics: &[LspDiagnostic],
        only: &[&str],
        trigger: CodeActionTriggerKind,
    ) -> Result<Vec<LspCodeAction>, LspError> {
        let mut context = json!({
            "diagnostics": diagnostics.iter().map(LspDiagnostic::to_json).collect::<Vec<_>>(),
            "triggerKind": trigger.code(),
        });
        if !only.is_empty() {
            context["only"] = json!(only);
        }
        let result = self.request(
            "textDocument/codeAction",
            json!({
                "textDocument": { "uri": uri },
                "range": range.to_json(),
                "context": context
            }),
        )?;
        if result.is_null() {
            return Ok(Vec::new());
        }
        parse_array_strict(Some(&result), LspCodeAction::from_json).ok_or_else(|| {
            LspError::Protocol("balasan textDocument/codeAction tidak valid".to_owned())
        })
    }

    /// Meminta server melengkapi satu code action
    /// (`codeAction/resolve`), biasanya untuk mengisi `edit` yang
    /// sengaja ditunda server sampai action benar-benar dipilih.
    /// Action dikembalikan utuh termasuk `data`-nya.
    pub fn resolve_code_action(
        &mut self,
        action: &LspCodeAction,
    ) -> Result<LspCodeAction, LspError> {
        let result = self.request("codeAction/resolve", action.to_json())?;
        LspCodeAction::from_json(&result).ok_or_else(|| {
            LspError::Protocol("balasan codeAction/resolve tidak berbentuk action".to_owned())
        })
    }

    /// Menjalankan perintah server (`workspace/executeCommand`),
    /// misalnya perintah di balik code action. Server dapat meminta
    /// `workspace/applyEdit` di tengah jalan; permintaan itu
    /// diteruskan ke penangan dari
    /// [`LspClient::set_apply_edit_handler`].
    pub fn execute_command(&mut self, command: &LspCommand) -> Result<Value, LspError> {
        self.request(
            "workspace/executeCommand",
            json!({
                "command": command.command,
                "arguments": command.arguments,
            }),
        )
    }

    /// Membaca pesan server yang tertunda sampai transport kosong
    /// atau tertutup, memperbarui diagnostik. Untuk transport
    /// memblokir seperti stdio, panggil hanya saat pesan memang
    /// diharapkan; permintaan biasa sudah memproses notifikasi yang
    /// datang di tengah jalan.
    pub fn poll_notifications(&mut self) -> Result<usize, LspError> {
        let mut handled = 0;
        while let Some(message) = self.transport.recv()? {
            self.handle_incoming(&message)?;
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
            // Balasan request kita tidak punya `method`; request
            // server ke klien punya, dan id-nya bisa kebetulan sama
            // dengan id kita karena kedua pihak menghitung sendiri.
            if message.get("method").is_none()
                && message.get("id").and_then(Value::as_i64) == Some(id)
            {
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
            self.handle_incoming(&message)?;
        }
    }

    fn notify(&mut self, method: &str, params: Value) -> Result<(), LspError> {
        self.transport.send(&json!({
            "jsonrpc": "2.0",
            "method": method,
            "params": params
        }))
    }

    /// Memproses pesan server yang bukan balasan request yang
    /// sedang ditunggu: notifikasi dicatat (diagnostik diperbarui),
    /// request server ke klien dijawab supaya server tidak
    /// menggantung menunggu balasan yang tidak pernah datang.
    fn handle_incoming(&mut self, message: &Value) -> Result<(), LspError> {
        let Some(method) = message.get("method").and_then(Value::as_str) else {
            return Ok(());
        };
        // JSON-RPC 2.0: id request yang sah hanya string atau angka, bukan `null`.
        let request_id = message
            .get("id")
            .filter(|id| id.is_string() || id.is_number())
            .cloned();
        match method {
            "textDocument/publishDiagnostics" => {
                if let Some(params) = message.get("params") {
                    if let Some(uri) = params.get("uri").and_then(Value::as_str) {
                        if let Some(diagnostics) =
                            parse_array_strict(params.get("diagnostics"), LspDiagnostic::from_json)
                        {
                            self.diagnostics.insert(uri.to_owned(), diagnostics);
                        }
                    }
                }
            }
            "workspace/applyEdit" if request_id.is_some() => {
                let edit = message
                    .pointer("/params/edit")
                    .and_then(LspWorkspaceEdit::from_json);
                let (applied, failure_reason) = match (&mut self.apply_edit_handler, &edit) {
                    (_, None) => (
                        false,
                        Some("edit workspace/applyEdit tidak berbentuk valid".to_owned()),
                    ),
                    (Some(handler), Some(edit)) => (handler(edit), None),
                    (None, Some(_)) => (
                        false,
                        Some(
                            "aplikasi belum memasang penangan applyEdit \
                             (LspClient::set_apply_edit_handler)"
                                .to_owned(),
                        ),
                    ),
                };
                let mut result = json!({ "applied": applied });
                if let Some(reason) = failure_reason {
                    result["failureReason"] = json!(reason);
                }
                self.respond(request_id, result)?;
            }
            "workspace/configuration" if request_id.is_some() => {
                let count = message
                    .pointer("/params/items")
                    .and_then(Value::as_array)
                    .map_or(0, Vec::len);
                self.respond(request_id, Value::Array(vec![Value::Null; count]))?;
            }
            "window/workDoneProgress/create"
            | "workspace/inlayHint/refresh"
            | "workspace/codeLens/refresh"
            | "workspace/semanticTokens/refresh"
            | "workspace/diagnostic/refresh"
                if request_id.is_some() =>
            {
                // Refresh dicatat sebagai notifikasi supaya aplikasi
                // tahu harus meminta ulang datanya.
                if method.ends_with("/refresh") {
                    self.push_notification(message.clone());
                }
                self.respond(request_id, Value::Null)?;
            }
            _ if request_id.is_some() => {
                self.transport.send(&json!({
                    "jsonrpc": "2.0",
                    "id": request_id,
                    "error": {
                        "code": -32601,
                        "message": format!("metode {method} tidak didukung klien ini"),
                    }
                }))?;
            }
            _ => self.push_notification(message.clone()),
        }
        Ok(())
    }

    fn respond(&mut self, id: Option<Value>, result: Value) -> Result<(), LspError> {
        self.transport.send(&json!({
            "jsonrpc": "2.0",
            "id": id.unwrap_or(Value::Null),
            "result": result,
        }))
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
                    "textDocument/inlayHint" => {
                        let _ = transport.send(&json!({
                            "jsonrpc": "2.0",
                            "id": id,
                            "result": [
                                {
                                    "position": { "line": 0, "character": 9 },
                                    "label": ": u32",
                                    "kind": 1,
                                    "paddingLeft": true,
                                    "data": { "hint": "tipe" }
                                },
                                {
                                    "position": { "line": 1, "character": 12 },
                                    "label": [
                                        { "value": "jumlah", "tooltip": "parameter jumlah" },
                                        { "value": ": " }
                                    ],
                                    "kind": 2
                                }
                            ]
                        }));
                    }
                    "inlayHint/resolve" => {
                        let mut hint = message.get("params").cloned().unwrap_or_else(|| json!({}));
                        hint["tooltip"] = json!("tipe disimpulkan server");
                        hint["textEdits"] = json!([{
                            "range": {
                                "start": { "line": 0, "character": 9 },
                                "end": { "line": 0, "character": 9 }
                            },
                            "newText": ": u32"
                        }]);
                        let _ = transport.send(&json!({
                            "jsonrpc": "2.0",
                            "id": id,
                            "result": hint
                        }));
                    }
                    "textDocument/signatureHelp" => {
                        let trigger = message
                            .pointer("/params/context/triggerCharacter")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_owned();
                        let _ = transport.send(&json!({
                            "jsonrpc": "2.0",
                            "id": id,
                            "result": {
                                "signatures": [
                                    {
                                        "label": "fn tanam(jumlah: u32)",
                                        "parameters": [{ "label": "jumlah: u32" }]
                                    },
                                    {
                                        "label": "fn tanam(\u{1f980}pohon: Pohon, jumlah: u32)",
                                        "documentation": { "kind": "markdown", "value": "Menanam pohon." },
                                        "parameters": [
                                            { "label": [9, 23], "documentation": "pohonnya" },
                                            { "label": [25, 36] }
                                        ],
                                        "activeParameter": 1
                                    }
                                ],
                                "activeSignature": 1,
                                "activeParameter": 0,
                                "_trigger": trigger
                            }
                        }));
                    }
                    "textDocument/codeAction" => {
                        let only = message
                            .pointer("/params/context/only/0")
                            .and_then(Value::as_str)
                            .unwrap_or("semua")
                            .to_owned();
                        let diagnostic_data = message
                            .pointer("/params/context/diagnostics/0/data/kode")
                            .and_then(Value::as_str)
                            .unwrap_or("tanpa-data")
                            .to_owned();
                        let _ = transport.send(&json!({
                            "jsonrpc": "2.0",
                            "id": id,
                            "result": [
                                {
                                    "title": format!("Perbaiki ({only}, {diagnostic_data})"),
                                    "kind": "quickfix",
                                    "isPreferred": true,
                                    "data": { "aksi": 7 }
                                },
                                {
                                    "title": "Jalankan perintah server",
                                    "command": "nyawit.tanam",
                                    "arguments": [75]
                                },
                                {
                                    "title": "Ekstrak fungsi",
                                    "kind": "refactor.extract",
                                    "disabled": { "reason": "seleksi kosong" }
                                },
                                {
                                    "title": "Atur impor",
                                    "kind": "source.organizeImports",
                                    "edit": {
                                        "documentChanges": [
                                            {
                                                "textDocument": { "uri": "file:///proyek/main.rs", "version": 3 },
                                                "edits": [{
                                                    "range": {
                                                        "start": { "line": 0, "character": 0 },
                                                        "end": { "line": 0, "character": 0 }
                                                    },
                                                    "newText": "use std::fmt;\n"
                                                }]
                                            },
                                            { "kind": "rename", "oldUri": "file:///proyek/lama.rs", "newUri": "file:///proyek/baru.rs" }
                                        ]
                                    }
                                }
                            ]
                        }));
                    }
                    "codeAction/resolve" => {
                        let mut action =
                            message.get("params").cloned().unwrap_or_else(|| json!({}));
                        action["edit"] = json!({
                            "changes": {
                                "file:///proyek/main.rs": [{
                                    "range": {
                                        "start": { "line": 0, "character": 4 },
                                        "end": { "line": 0, "character": 9 }
                                    },
                                    "newText": "hutan"
                                }]
                            }
                        });
                        let _ = transport.send(&json!({
                            "jsonrpc": "2.0",
                            "id": id,
                            "result": action
                        }));
                    }
                    "workspace/executeCommand" => {
                        // Server meminta refresh lalu applyEdit di
                        // tengah perintah; klien harus menjawab
                        // keduanya sebelum hasil perintah dikirim.
                        let _ = transport.send(&json!({
                            "jsonrpc": "2.0",
                            "id": 98,
                            "method": "workspace/inlayHint/refresh",
                            "params": null
                        }));
                        let mut applied = false;
                        let mut refresh_answered = false;
                        for step in 0..2 {
                            let Ok(Some(reply)) = transport.recv() else {
                                break;
                            };
                            if step == 0 {
                                refresh_answered = reply.get("result").is_some_and(Value::is_null);
                                let _ = transport.send(&json!({
                                    "jsonrpc": "2.0",
                                    "id": 99,
                                    "method": "workspace/applyEdit",
                                    "params": {
                                        "label": "Hasil perintah",
                                        "edit": {
                                            "changes": {
                                                "file:///proyek/main.rs": [{
                                                    "range": {
                                                        "start": { "line": 1, "character": 0 },
                                                        "end": { "line": 1, "character": 0 }
                                                    },
                                                    "newText": "// ditanam\n"
                                                }]
                                            }
                                        }
                                    }
                                }));
                            } else {
                                applied = reply
                                    .pointer("/result/applied")
                                    .and_then(Value::as_bool)
                                    .unwrap_or(false);
                            }
                        }
                        let _ = transport.send(&json!({
                            "jsonrpc": "2.0",
                            "id": id,
                            "result": { "applied": applied, "refreshAnswered": refresh_answered }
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

    #[test]
    fn mock_server_inlay_signature_code_action() {
        use std::sync::{Arc, Mutex};

        let (client_transport, server_transport) = MemoryTransport::pair();
        let server = mock_server(server_transport);
        let mut client = LspClient::new(client_transport);
        let applied_uris = Arc::new(Mutex::new(Vec::new()));
        let recorded = Arc::clone(&applied_uris);
        client.set_apply_edit_handler(move |edit| {
            recorded
                .lock()
                .unwrap()
                .extend(edit.uris().into_iter().map(str::to_owned));
            true
        });
        client.initialize(Some("file:///proyek")).unwrap();
        client
            .did_open(
                "file:///proyek/main.rs",
                "rust",
                1,
                "let sawit = 1;\ntanam(75);\n",
            )
            .unwrap();

        let hints = client
            .inlay_hints(
                "file:///proyek/main.rs",
                LspRange::new(LspPosition::new(0, 0), LspPosition::new(2, 0)),
            )
            .unwrap();
        assert_eq!(hints.len(), 2);
        assert_eq!(hints[0].kind, Some(InlayHintKind::Type));
        assert_eq!(hints[0].display_text(), " : u32");
        assert_eq!(hints[0].data, Some(json!({ "hint": "tipe" })));
        assert_eq!(hints[1].kind, Some(InlayHintKind::Parameter));
        assert_eq!(hints[1].label_text(), "jumlah: ");
        assert_eq!(
            hints[1].label[0].tooltip.as_deref(),
            Some("parameter jumlah")
        );
        let resolved = client.resolve_inlay_hint(&hints[0]).unwrap();
        assert_eq!(resolved.tooltip.as_deref(), Some("tipe disimpulkan server"));
        assert_eq!(resolved.text_edits.len(), 1);
        assert_eq!(resolved.text_edits[0].new_text, ": u32");
        assert_eq!(resolved.data, Some(json!({ "hint": "tipe" })));

        let context = LspSignatureHelpContext::trigger_character(',', true);
        let help = client
            .signature_help_with_context(
                "file:///proyek/main.rs",
                LspPosition::new(1, 9),
                Some(&context),
            )
            .unwrap()
            .expect("bantuan tanda tangan ada");
        assert_eq!(help.active_signature_index(), Some(1));
        // activeParameter per-tanda tangan (1) mengalahkan nilai
        // keseluruhan (0).
        assert_eq!(help.active_parameter_index(), Some(1));
        let signature = help.active_signature().unwrap();
        assert_eq!(
            signature.parameter_label_text(0).as_deref(),
            Some("\u{1f980}pohon: Pohon")
        );
        assert_eq!(
            signature.parameter_label_text(1).as_deref(),
            Some("jumlah: u32")
        );
        assert_eq!(
            help.label_segments(),
            vec![
                ("fn tanam(\u{1f980}pohon: Pohon, ".to_owned(), false),
                ("jumlah: u32".to_owned(), true),
                (")".to_owned(), false),
            ]
        );

        let diagnostic = LspDiagnostic {
            range: LspRange::new(LspPosition::new(0, 4), LspPosition::new(0, 9)),
            severity: DiagnosticSeverity::Error,
            message: "nama tidak dikenal".to_owned(),
            source: Some("mock".to_owned()),
            code: Some("E0001".to_owned()),
            data: Some(json!({ "kode": "E0001-data" })),
        };
        let actions = client
            .code_actions(
                "file:///proyek/main.rs",
                diagnostic.range,
                std::slice::from_ref(&diagnostic),
                &["quickfix"],
                CodeActionTriggerKind::Invoked,
            )
            .unwrap();
        assert_eq!(actions.len(), 4);
        // Judul membuktikan `only` dan data diagnostik sampai utuh.
        assert_eq!(actions[0].title, "Perbaiki (quickfix, E0001-data)");
        assert!(actions[0].is_preferred);
        assert!(actions[0].needs_resolve());
        assert_eq!(
            actions[1]
                .command
                .as_ref()
                .map(|command| command.command.as_str()),
            Some("nyawit.tanam")
        );
        assert!(actions[2].is_disabled());
        assert_eq!(
            actions[2].disabled_reason.as_deref(),
            Some("seleksi kosong")
        );
        assert!(actions[2].kind_matches("refactor"));
        assert!(!actions[2].kind_matches("refactoring"));
        let organize = actions[3].edit.as_ref().expect("edit atur impor");
        assert!(organize.has_resource_operations());
        assert_eq!(organize.edits_for("file:///proyek/main.rs").len(), 1);
        assert_eq!(organize.uris(), vec!["file:///proyek/main.rs"]);

        let resolved = client.resolve_code_action(&actions[0]).unwrap();
        assert!(!resolved.needs_resolve());
        let edit = resolved.edit.as_ref().expect("edit hasil resolve");
        assert_eq!(
            edit.edits_for("file:///proyek/main.rs")[0].new_text,
            "hutan"
        );
        assert_eq!(resolved.data, Some(json!({ "aksi": 7 })));

        let command = actions[1].command.clone().expect("perintah action");
        let outcome = client.execute_command(&command).unwrap();
        assert_eq!(outcome["applied"], json!(true));
        assert_eq!(outcome["refreshAnswered"], json!(true));
        assert_eq!(
            applied_uris.lock().unwrap().as_slice(),
            ["file:///proyek/main.rs"]
        );
        assert!(
            client
                .notifications()
                .iter()
                .any(|message| message["method"] == json!("workspace/inlayHint/refresh")),
            "refresh inlay hint tercatat untuk aplikasi"
        );

        client.shutdown().unwrap();
        let methods = server.join().unwrap();
        assert_eq!(
            methods,
            vec![
                "initialize",
                "initialized",
                "textDocument/didOpen",
                "textDocument/inlayHint",
                "inlayHint/resolve",
                "textDocument/signatureHelp",
                "textDocument/codeAction",
                "codeAction/resolve",
                "workspace/executeCommand",
                "shutdown",
                "exit",
            ]
        );
    }

    #[test]
    fn signature_active_parameter_defaults_and_clamps() {
        let signature = |active: Option<usize>| LspSignatureInformation {
            label: "fn tanam(pohon: Pohon, jumlah: u32)".to_owned(),
            documentation: None,
            parameters: vec![
                LspParameterInformation {
                    label: ParameterLabel::Text("pohon: Pohon".to_owned()),
                    documentation: None,
                },
                LspParameterInformation {
                    label: ParameterLabel::Text("jumlah: u32".to_owned()),
                    documentation: None,
                },
            ],
            active_parameter: active,
        };
        // Tanpa nilai apa pun: overload dan parameter pertama.
        let help = LspSignatureHelp {
            signatures: vec![signature(None)],
            active_signature: None,
            active_parameter: None,
        };
        assert_eq!(help.active_signature_index(), Some(0));
        assert_eq!(help.active_parameter_index(), Some(0));
        // Kursor melewati parameter terakhir (variadik): jepit ke
        // parameter terakhir, bukan hilang.
        let help = LspSignatureHelp {
            active_parameter: Some(9),
            ..help.clone()
        };
        assert_eq!(help.active_parameter_index(), Some(1));
        // Nilai per-tanda tangan mengalahkan nilai keseluruhan.
        let help = LspSignatureHelp {
            signatures: vec![signature(Some(0))],
            active_signature: Some(0),
            active_parameter: Some(1),
        };
        assert_eq!(help.active_parameter_index(), Some(0));
        // Overload aktif di luar rentang kembali ke overload pertama.
        let help = LspSignatureHelp {
            active_signature: Some(7),
            ..help
        };
        assert_eq!(help.active_signature_index(), Some(0));
        // Tanpa parameter tidak ada parameter aktif.
        let help = LspSignatureHelp {
            signatures: vec![LspSignatureInformation {
                label: "fn siram()".to_owned(),
                ..LspSignatureInformation::default()
            }],
            active_signature: None,
            active_parameter: Some(0),
        };
        assert_eq!(help.active_parameter_index(), None);
        assert_eq!(
            help.label_segments(),
            vec![("fn siram()".to_owned(), false)]
        );
        // Label parameter yang tidak ada di label tanda tangan tidak
        // disorot, tetapi parameternya tetap aktif.
        let help = LspSignatureHelp {
            signatures: vec![LspSignatureInformation {
                label: "fn tanam(...)".to_owned(),
                documentation: None,
                parameters: vec![LspParameterInformation {
                    label: ParameterLabel::Text("jumlah: u32".to_owned()),
                    documentation: None,
                }],
                active_parameter: None,
            }],
            active_signature: None,
            active_parameter: None,
        };
        assert_eq!(help.active_parameter_index(), Some(0));
        assert_eq!(help.active_parameter_byte_range(), None);
    }

    #[test]
    fn parse_inlay_signature_code_action_json() {
        let hint = LspInlayHint::from_json(&json!({
            "position": { "line": 3, "character": 8 },
            "label": [
                {
                    "value": ": Pohon",
                    "location": {
                        "uri": "file:///proyek/pohon.rs",
                        "range": {
                            "start": { "line": 0, "character": 7 },
                            "end": { "line": 0, "character": 12 }
                        }
                    },
                    "command": { "title": "Lihat", "command": "nyawit.lihat", "arguments": [] }
                }
            ],
            "kind": 1,
            "paddingRight": true
        }))
        .expect("hint terparse");
        assert_eq!(hint.position, LspPosition::new(3, 8));
        assert_eq!(hint.display_text(), ": Pohon ");
        assert_eq!(
            hint.label[0]
                .location
                .as_ref()
                .map(|location| location.uri.as_str()),
            Some("file:///proyek/pohon.rs")
        );
        assert_eq!(
            hint.label[0]
                .command
                .as_ref()
                .map(|command| command.command.as_str()),
            Some("nyawit.lihat")
        );
        // Label string polos menjadi satu potongan.
        let plain = LspInlayHint::from_json(&json!({
            "position": { "line": 0, "character": 0 },
            "label": "jumlah: "
        }))
        .expect("hint polos terparse");
        assert_eq!(plain.label.len(), 1);
        assert_eq!(plain.kind, None);

        let help = LspSignatureHelp::from_json(&json!({
            "signatures": [{
                "label": "tanam(jumlah: u32, musim: Musim)",
                "parameters": [
                    { "label": "jumlah: u32", "documentation": "berapa banyak" },
                    { "label": [19, 31] }
                ]
            }],
            "activeParameter": 1
        }))
        .expect("signature help terparse");
        assert_eq!(help.active_parameter_index(), Some(1));
        assert_eq!(
            help.active_parameter()
                .and_then(|parameter| parameter.documentation.as_deref()),
            None
        );
        assert_eq!(
            help.active_signature()
                .unwrap()
                .parameter_label_text(1)
                .as_deref(),
            Some("musim: Musim")
        );

        let action = LspCodeAction::from_json(&json!({
            "title": "Ganti nama berkas dan simbol",
            "kind": "refactor.rewrite",
            "diagnostics": [{
                "range": {
                    "start": { "line": 0, "character": 4 },
                    "end": { "line": 0, "character": 9 }
                },
                "severity": 2,
                "message": "nama lama",
                "data": { "kode": "W1" }
            }],
            "edit": {
                "changes": {
                    "file:///proyek/main.rs": [{
                        "range": {
                            "start": { "line": 0, "character": 4 },
                            "end": { "line": 0, "character": 9 }
                        },
                        "newText": "rimba",
                        "annotationId": "ganti-nama"
                    }]
                },
                "changeAnnotations": {
                    "ganti-nama": { "label": "Ganti nama", "needsConfirmation": true }
                }
            },
            "command": { "title": "Sesudah", "command": "nyawit.sesudah", "arguments": [1] }
        }))
        .expect("code action terparse");
        assert_eq!(action.diagnostics[0].data, Some(json!({ "kode": "W1" })));
        let edit = action.edit.as_ref().unwrap();
        assert_eq!(
            edit.edits_for("file:///proyek/main.rs")[0]
                .annotation_id
                .as_deref(),
            Some("ganti-nama")
        );
        assert!(edit.change_annotations["ganti-nama"].needs_confirmation);
        assert_eq!(
            action
                .command
                .as_ref()
                .map(|command| command.command.as_str()),
            Some("nyawit.sesudah")
        );
        // Round-trip resolve mempertahankan data dan anotasi.
        let reparsed = LspCodeAction::from_json(&action.to_json()).expect("round-trip");
        assert_eq!(reparsed, action);
    }

    #[test]
    fn json_rusak_tidak_dibuang_diam_diam() {
        // Satu edit rusak menggagalkan seluruh workspace edit,
        // bukan menerapkan sisanya sebagian.
        assert!(LspWorkspaceEdit::from_json(&json!({
            "changes": { "file:///a.rs": [
                { "range": { "start": {"line":0,"character":0}, "end": {"line":0,"character":1} }, "newText": "x" },
                { "range": { "start": {"line":0,"character":2}, "end": {"line":0,"character":3} } }
            ]}
        })).is_none());
        // Operasi berkas rusak tidak hilang dari documentChanges.
        assert!(LspWorkspaceEdit::from_json(&json!({
            "documentChanges": [
                { "kind": "create" },
                { "textDocument": { "uri": "file:///a.rs", "version": null }, "edits": [] }
            ]
        }))
        .is_none());
        // Anotasi perlu-konfirmasi yang rusak tidak hilang.
        assert!(LspWorkspaceEdit::from_json(&json!({
            "changes": {},
            "changeAnnotations": { "a": { "needsConfirmation": true } }
        }))
        .is_none());
        // Parameter rusak tidak menggeser indeks parameter aktif.
        assert!(LspSignatureHelp::from_json(&json!({
            "signatures": [{ "label": "f(a, b)", "parameters": [{ "label": "a" }, { "documentation": "b" }] }]
        })).is_none());
        // Offset label raksasa tidak dipotong modulo 2^32.
        assert!(LspSignatureHelp::from_json(&json!({
            "signatures": [{ "label": "f(a)", "parameters": [{ "label": [4294967297_u64, 4294967298_u64] }] }]
        })).is_none());
        // Edit code action rusak menggagalkan action-nya.
        assert!(LspCodeAction::from_json(&json!({
            "title": "X",
            "edit": { "changes": { "file:///a.rs": "bukan larik" } }
        }))
        .is_none());
    }

    #[test]
    fn read_message_content_length_raksasa_tidak_pra_alokasi() {
        let mut reader =
            std::io::Cursor::new(b"Content-Length: 18446744073709551615\r\n\r\n{}".to_vec());
        assert!(read_message(&mut reader).is_err());
        let mut reader = std::io::Cursor::new(b"Content-Length: abc\r\n\r\n{}".to_vec());
        assert!(read_message(&mut reader).is_err());
        let mut reader = std::io::Cursor::new(
            format!("Content-Length: {}\r\n\r\n{{}}", MAX_MESSAGE_BYTES + 1).into_bytes(),
        );
        assert!(read_message(&mut reader).is_err());
        let mut reader =
            std::io::Cursor::new(b"Content-Length: 2\r\nContent-Length: 2\r\n\r\n{}".to_vec());
        assert!(read_message(&mut reader).is_err());
    }

    #[test]
    fn document_change_unknown_kind_dan_signature_param_setelah_kurung() {
        assert!(LspDocumentChange::from_json(&json!({
            "kind": "move",
            "uri": "file:///a.rs"
        }))
        .is_none());
        assert!(LspDocumentChange::from_json(&json!({
            "kind": 123,
            "uri": "file:///a.rs"
        }))
        .is_none());

        let sig = "fn jumlah(jumlah: u32)";
        let label = ParameterLabel::Text("jumlah".to_owned());
        let range = label.byte_range(sig).expect("ditemukan sesudah '('");
        assert_eq!(range, 10..16);
        assert_eq!(&sig[range], "jumlah");
        assert!(LspPosition::from_json(&json!({ "line": u64::MAX, "character": 0 })).is_none());
    }

    #[test]
    fn handle_incoming_null_id_diabaikan_dan_drain_notifications() {
        let (client_transport, mut server_transport) = MemoryTransport::pair();
        let mut client = LspClient::new(client_transport);
        // Request dengan `"id": null` tidak boleh dijawab sebagai request valid.
        server_transport
            .send(&json!({
                "jsonrpc": "2.0",
                "id": null,
                "method": "workspace/configuration",
                "params": { "items": [{}] }
            }))
            .unwrap();
        // Notifikasi biasa dicatat lalu bisa dikosongkan lewat drain_notifications.
        server_transport
            .send(&json!({
                "jsonrpc": "2.0",
                "method": "window/logMessage",
                "params": { "type": 3, "message": "halo" }
            }))
            .unwrap();
        drop(server_transport);
        let handled = client.poll_notifications().unwrap();
        assert_eq!(handled, 2);
        let drained = client.drain_notifications();
        assert_eq!(drained.len(), 2);
        assert!(client.notifications().is_empty());
    }

    #[test]
    fn notifications_ring_buffer_terbatas() {
        let (client_transport, server_transport) = MemoryTransport::pair();
        let mut client = LspClient::new(client_transport);
        for i in 0..(MAX_NOTIFICATIONS + 25) {
            client
                .handle_incoming(&json!({
                    "jsonrpc": "2.0",
                    "method": "window/logMessage",
                    "params": { "seq": i }
                }))
                .unwrap();
        }
        assert_eq!(client.notifications().len(), MAX_NOTIFICATIONS);
        assert_eq!(
            client.notifications().first().unwrap()["params"]["seq"],
            json!(25)
        );
        drop(server_transport);
    }
}
