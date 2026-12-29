//! Model bantuan LSP untuk permukaan editor: inlay hint tampilan,
//! popup bantuan tanda tangan, menu code action, dan penerapan edit
//! server ke [`EditorState`].
//!
//! Pembagian tanggung jawab mengikuti pola diagnostik dan popup
//! penyelesaian yang sudah ada: aplikasi memegang state bantuan ini
//! dan memasoknya ke widget [`crate::CodeEditor`] setiap frame,
//! widget menggambarnya dan menerbitkan event pemicu
//! ([`crate::CodeEditorEvent::SignatureHelpRequested`],
//! [`crate::CodeEditorEvent::CodeActionRequested`], dan
//! kawan-kawannya). Aplikasi yang berbicara ke server lewat
//! [`crate::lsp::LspClient`], lalu menyerahkan hasilnya ke model di
//! modul ini:
//!
//! ```ignore
//! // Sesudah mengetik '(' atau ',' aplikasi menerima event pemicu,
//! // meminta bantuan ke server, lalu menampilkan popup-nya:
//! if let Some(help) = client.signature_help_with_context(uri, pos, Some(&ctx))? {
//!     signature_popup.show(help, line, column);
//! }
//! // Di view:
//! CodeEditor::new(&state)
//!     .inlay_hints(&inlay_hints)
//!     .signature_help(&signature_popup)
//!     .code_action_menu(&code_action_menu)
//! ```

use std::fmt;
use std::ops::Range;

use crate::lsp::{
    InlayHintKind, LspCodeAction, LspInlayHint, LspSignatureHelp, LspSignatureHelpContext,
    LspTextEdit, LspWorkspaceEdit,
};
use crate::{Edit, EditorState, Selection};

/// Inlay hint siap gambar: teks sisipan non-buffer pada offset byte
/// dokumen. Widget menggambarnya menyela teks baris (teks sesudahnya
/// bergeser), tetapi hint tidak pernah masuk buffer, selection,
/// salinan, atau pencarian.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct EditorInlayHint {
    /// Offset byte posisi sisipan di dokumen.
    pub offset: usize,
    /// Teks yang digambar, termasuk spasi padding dari server.
    pub text: String,
    /// Jenis hint; petunjuk parameter digambar dengan latar chip,
    /// petunjuk tipe sebagai teks redup miring.
    pub kind: Option<InlayHintKind>,
    /// Tooltip hint, bila server mengirimnya. Widget belum
    /// menggambar tooltip saat hover; aplikasi bisa menampilkannya
    /// sendiri dari field ini.
    pub tooltip: Option<String>,
}

impl EditorInlayHint {
    /// Membuat hint tampilan pada offset byte.
    pub fn new(offset: usize, text: impl Into<String>) -> Self {
        Self {
            offset,
            text: sanitize_hint_text(&text.into()),
            kind: None,
            tooltip: None,
        }
    }

    /// Menetapkan jenis hint.
    pub fn with_kind(mut self, kind: InlayHintKind) -> Self {
        self.kind = Some(kind);
        self
    }

    /// Mengubah hint LSP menjadi hint tampilan untuk dokumen
    /// `state` (posisi UTF-16 server menjadi offset byte).
    pub fn from_lsp(state: &EditorState, hint: &LspInlayHint) -> Self {
        Self {
            offset: state.lsp_position_to_byte(hint.position),
            text: sanitize_hint_text(&hint.display_text()),
            kind: hint.kind,
            tooltip: hint.tooltip.clone(),
        }
    }
}

/// Teks hint tidak boleh memecah baris gambar: karakter kontrol
/// (termasuk baris baru dari label server) menjadi spasi.
fn sanitize_hint_text(text: &str) -> String {
    text.chars()
        .map(|ch| if ch.is_control() { ' ' } else { ch })
        .collect()
}

/// Karakter pemicu bantuan tanda tangan bawaan bila aplikasi tidak
/// memasok daftar dari kemampuan server
/// (`signatureHelpProvider.triggerCharacters`).
pub const DEFAULT_SIGNATURE_TRIGGER_CHARS: &str = "(,";

/// Konteks permintaan bantuan tanda tangan untuk karakter yang baru
/// diketik: karakter pemicu membuka/memajukan bantuan, kurung tutup
/// memicu ulang supaya aplikasi bisa menutup popup bila kursor
/// sudah keluar panggilan (server membalas `null`), dan karakter
/// lain tidak memicu apa pun.
pub fn signature_context_for_char(
    character: char,
    trigger_chars: &str,
    popup_open: bool,
) -> Option<LspSignatureHelpContext> {
    if trigger_chars.contains(character) {
        Some(LspSignatureHelpContext::trigger_character(
            character, popup_open,
        ))
    } else if popup_open && matches!(character, ')' | ']' | '}') {
        Some(LspSignatureHelpContext::content_change())
    } else {
        None
    }
}

/// Popup bantuan tanda tangan: overload aktif dengan parameter aktif
/// disorot, berjangkar pada baris/kolom kursor saat diminta.
///
/// Aplikasi memperbaruinya setiap jawaban server; jawaban `null`
/// atau tanpa overload menutup popup lewat
/// [`SignatureHelpPopup::update`].
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SignatureHelpPopup {
    help: Option<LspSignatureHelp>,
    open: bool,
    /// Baris jangkar berbasis nol.
    pub anchor_line: usize,
    /// Kolom byte jangkar di dalam barisnya.
    pub anchor_column: usize,
}

impl SignatureHelpPopup {
    /// Popup tertutup kosong.
    pub fn new() -> Self {
        Self::default()
    }

    /// Menampilkan bantuan berjangkar pada baris dan kolom byte.
    /// Bantuan tanpa overload tidak ditampilkan.
    pub fn show(&mut self, help: LspSignatureHelp, line: usize, column: usize) {
        self.anchor_line = line;
        self.anchor_column = column;
        self.open = !help.signatures.is_empty();
        self.help = Some(help);
    }

    /// Memperbarui isi popup yang sedang tampil (picu ulang sesudah
    /// koma/kurung). `None` atau bantuan tanpa overload menutup
    /// popup. Mengembalikan apakah popup masih tampil.
    pub fn update(&mut self, help: Option<LspSignatureHelp>) -> bool {
        match help {
            Some(help) if !help.signatures.is_empty() => {
                self.help = Some(help);
                self.open = true;
            }
            _ => {
                self.help = None;
                self.open = false;
            }
        }
        self.open
    }

    /// Menutup popup.
    pub fn hide(&mut self) {
        self.open = false;
    }

    /// Apakah popup sedang tampil.
    pub fn is_open(&self) -> bool {
        self.open && self.help.is_some()
    }

    /// Bantuan tanda tangan yang sedang ditampilkan, bila ada.
    pub fn help(&self) -> Option<&LspSignatureHelp> {
        self.help.as_ref()
    }

    /// Label overload aktif terpotong menjadi segmen
    /// `(teks, apakah parameter aktif)` untuk digambar.
    pub fn label_segments(&self) -> Vec<(String, bool)> {
        self.help
            .as_ref()
            .map(LspSignatureHelp::label_segments)
            .unwrap_or_default()
    }

    /// Penanda posisi overload, misalnya `2/3`, hanya bila server
    /// mengirim lebih dari satu overload.
    pub fn counter_text(&self) -> Option<String> {
        let help = self.help.as_ref()?;
        if help.signatures.len() < 2 {
            return None;
        }
        let active = help.active_signature_index()? + 1;
        Some(format!("{active}/{}", help.signatures.len()))
    }

    /// Baris dokumentasi untuk ditampilkan di bawah label:
    /// dokumentasi parameter aktif lebih dulu, lalu dokumentasi
    /// overload aktif, masing-masing dipotong `max_lines` baris
    /// gabungan.
    pub fn documentation_lines(&self, max_lines: usize) -> Vec<String> {
        let Some(help) = &self.help else {
            return Vec::new();
        };
        let mut lines = Vec::new();
        if let Some(documentation) = help
            .active_parameter()
            .and_then(|parameter| parameter.documentation.as_deref())
        {
            lines.extend(documentation.lines().map(str::to_owned));
        }
        if let Some(documentation) = help
            .active_signature()
            .and_then(|signature| signature.documentation.as_deref())
        {
            lines.extend(documentation.lines().map(str::to_owned));
        }
        lines.retain(|line| !line.trim().is_empty());
        lines.truncate(max_lines);
        lines
    }
}

/// Menu code action: daftar perbaikan/refactor dari server untuk
/// posisi kursor atau diagnostik, dengan navigasi papan ketik yang
/// melompati action nonaktif.
///
/// Action pilihan utama server (`isPreferred`) yang aktif dipilih
/// lebih dulu saat menu dibuka, seperti menu perbaikan cepat pada
/// umumnya; bila tidak ada, action aktif pertama yang dipilih.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CodeActionMenu {
    items: Vec<LspCodeAction>,
    selected: usize,
    open: bool,
    /// Baris jangkar berbasis nol.
    pub anchor_line: usize,
    /// Kolom byte jangkar di dalam barisnya.
    pub anchor_column: usize,
}

impl CodeActionMenu {
    /// Menu tertutup kosong.
    pub fn new() -> Self {
        Self::default()
    }

    /// Membuka menu berisi `items` berjangkar pada baris dan kolom
    /// byte. Menu kosong tidak dibuka.
    pub fn open_with(&mut self, items: Vec<LspCodeAction>, line: usize, column: usize) {
        self.anchor_line = line;
        self.anchor_column = column;
        self.selected = items
            .iter()
            .position(|action| action.is_preferred && !action.is_disabled())
            .or_else(|| items.iter().position(|action| !action.is_disabled()))
            .unwrap_or(0);
        self.open = !items.is_empty();
        self.items = items;
    }

    /// Menutup menu tanpa menjalankan action apa pun.
    pub fn close(&mut self) {
        self.open = false;
    }

    /// Apakah menu sedang tampil.
    pub fn is_open(&self) -> bool {
        self.open && !self.items.is_empty()
    }

    /// Semua action di menu, terurut seperti kiriman server.
    pub fn items(&self) -> &[LspCodeAction] {
        &self.items
    }

    /// Indeks action terpilih; `None` bila menu kosong.
    pub fn selected_index(&self) -> Option<usize> {
        if self.items.is_empty() {
            None
        } else {
            Some(self.selected.min(self.items.len() - 1))
        }
    }

    /// Action terpilih, bila ada.
    pub fn selected_action(&self) -> Option<&LspCodeAction> {
        self.items.get(self.selected_index()?)
    }

    /// Pindah ke action aktif berikutnya, melingkar dan melompati
    /// action nonaktif. Mengembalikan indeks terpilih baru.
    pub fn select_next(&mut self) -> Option<usize> {
        self.step(1)
    }

    /// Pindah ke action aktif sebelumnya, melingkar dan melompati
    /// action nonaktif. Mengembalikan indeks terpilih baru.
    pub fn select_previous(&mut self) -> Option<usize> {
        self.step(-1)
    }

    fn step(&mut self, direction: isize) -> Option<usize> {
        let count = self.items.len();
        if count == 0 {
            return None;
        }
        let mut index = self.selected.min(count - 1);
        for _ in 0..count {
            index = (index as isize + direction).rem_euclid(count as isize) as usize;
            if !self.items[index].is_disabled() {
                self.selected = index;
                return Some(index);
            }
        }
        // Semua nonaktif: pilihan tidak bergerak.
        self.selected_index()
    }

    /// Memilih action pada indeks tertentu, misalnya dari klik.
    /// Action nonaktif boleh dipilih (untuk menampilkan alasannya)
    /// tetapi tidak bisa diterima. Mengembalikan `false` bila
    /// indeks di luar daftar.
    pub fn select_index(&mut self, index: usize) -> bool {
        if index < self.items.len() {
            self.selected = index;
            true
        } else {
            false
        }
    }

    /// Menerima action terpilih: menu ditutup dan action
    /// dikembalikan untuk dijalankan aplikasi (resolve bila perlu,
    /// terapkan edit, jalankan perintah). Action nonaktif tidak
    /// diterima dan menu tetap terbuka.
    pub fn accept(&mut self) -> Option<LspCodeAction> {
        let action = self.selected_action()?;
        if action.is_disabled() {
            return None;
        }
        let action = action.clone();
        self.open = false;
        Some(action)
    }

    /// Rentang indeks yang digambar bila menu hanya muat
    /// `max_rows` baris: jendela digeser seperlunya supaya action
    /// terpilih selalu terlihat.
    pub fn visible_range(&self, max_rows: usize) -> Range<usize> {
        let count = self.items.len();
        if count == 0 || max_rows == 0 {
            return 0..0;
        }
        let max_rows = max_rows.min(count);
        let selected = self.selected.min(count - 1);
        let start = selected.saturating_sub(max_rows - 1).min(count - max_rows);
        start..start + max_rows
    }
}

/// Alasan edit server tidak diterapkan ke dokumen ini.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApplyEditError {
    /// Edit-edit server tumpang tindih; menerapkannya akan
    /// menghasilkan teks yang tidak dimaksud server.
    OverlappingEdits,
    /// Edit menyentuh dokumen lain selain dokumen editor ini;
    /// aplikasi harus menerapkannya ke dokumen-dokumen itu sendiri.
    /// Berisi URI dokumen lain tersebut.
    OtherDocuments(Vec<String>),
    /// Edit berisi operasi berkas buat/ganti-nama/hapus yang bukan
    /// urusan editor teks.
    ResourceOperations,
    /// Kelompok perubahan beranotasi meminta konfirmasi pengguna
    /// lebih dulu; berisi label kelompoknya. Panggil lagi dengan
    /// konfirmasi sesudah pengguna menyetujui.
    NeedsConfirmation(String),
    /// Dokumen ini muncul lebih dari sekali di `documentChanges`:
    /// kelompok berikutnya berkoordinat sesudah kelompok
    /// sebelumnya diterapkan, jadi menggabungkannya sebagai edit
    /// serentak satu langkah undo akan salah tempat. Aplikasi
    /// harus menerapkannya berurutan sendiri.
    SequentialDocumentChanges,
}

impl fmt::Display for ApplyEditError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OverlappingEdits => write!(f, "edit server tumpang tindih"),
            Self::OtherDocuments(uris) => {
                write!(f, "edit menyentuh dokumen lain: {}", uris.join(", "))
            }
            Self::ResourceOperations => {
                write!(f, "edit berisi operasi berkas buat/ganti-nama/hapus")
            }
            Self::NeedsConfirmation(label) => {
                write!(f, "perubahan \"{label}\" perlu konfirmasi pengguna")
            }
            Self::SequentialDocumentChanges => write!(
                f,
                "dokumen muncul berurutan beberapa kali di documentChanges"
            ),
        }
    }
}

impl std::error::Error for ApplyEditError {}

impl EditorState {
    /// Mengubah daftar inlay hint LSP menjadi hint tampilan untuk
    /// dokumen ini, terurut menurut posisi sisipannya.
    pub fn inlay_hints_from_lsp(&self, hints: &[LspInlayHint]) -> Vec<EditorInlayHint> {
        let mut display: Vec<EditorInlayHint> = hints
            .iter()
            .map(|hint| EditorInlayHint::from_lsp(self, hint))
            .collect();
        display.sort_by_key(|hint| hint.offset);
        display
    }

    /// Menerapkan edit teks server ke dokumen ini sebagai satu
    /// langkah undo, memetakan kursor/selection yang ada ke teks
    /// baru. Mengembalikan jumlah edit yang diterapkan.
    ///
    /// Edit boleh tidak terurut; edit yang tumpang tindih ditolak
    /// utuh (tidak ada yang diterapkan).
    pub fn apply_lsp_text_edits(&mut self, edits: &[LspTextEdit]) -> Result<usize, ApplyEditError> {
        if edits.is_empty() {
            return Ok(0);
        }
        let mut byte_edits: Vec<Edit> = edits
            .iter()
            .map(|edit| {
                let start = self.lsp_position_to_byte(edit.range.start);
                let end = self.lsp_position_to_byte(edit.range.end).max(start);
                Edit::replace(start..end, edit.new_text.clone())
            })
            .collect();
        // Urutan stabil: sisipan pada posisi yang sama diterapkan
        // menurut urutan kiriman server.
        byte_edits.sort_by_key(|edit| (edit.range.start, edit.range.end));
        for pair in byte_edits.windows(2) {
            if pair[1].range.start < pair[0].range.end {
                return Err(ApplyEditError::OverlappingEdits);
            }
        }
        let map_offset = |offset: usize| {
            let mut shift: isize = 0;
            for edit in &byte_edits {
                let delta =
                    edit.inserted.len() as isize - (edit.range.end - edit.range.start) as isize;
                if edit.range.end <= offset {
                    shift += delta;
                } else if edit.range.start < offset {
                    // Kursor di dalam range yang diganti pindah ke
                    // ujung teks penggantinya.
                    return (edit.range.start as isize + shift).max(0) as usize
                        + edit.inserted.len();
                } else {
                    break;
                }
            }
            (offset as isize + shift).max(0) as usize
        };
        let after: Vec<Selection> = self
            .selections()
            .iter()
            .map(|selection| {
                Selection::new(map_offset(selection.anchor), map_offset(selection.head))
            })
            .collect();
        let count = byte_edits.len();
        self.commit_edits(byte_edits, after);
        Ok(count)
    }

    /// Menerapkan workspace edit server (isi `edit` code action
    /// atau parameter `workspace/applyEdit`) ke dokumen ini, yang
    /// ber-URI `uri`, sebagai satu langkah undo.
    ///
    /// Edit yang menyentuh dokumen lain, berisi operasi berkas,
    /// atau beranotasi perlu-konfirmasi ditolak utuh dengan alasan
    /// pada [`ApplyEditError`] supaya aplikasi menanganinya
    /// sendiri; `confirmed` menyatakan pengguna sudah menyetujui
    /// kelompok perubahan beranotasi itu.
    pub fn apply_workspace_edit(
        &mut self,
        edit: &LspWorkspaceEdit,
        uri: &str,
        confirmed: bool,
    ) -> Result<usize, ApplyEditError> {
        if edit.has_resource_operations() {
            return Err(ApplyEditError::ResourceOperations);
        }
        let other: Vec<String> = edit
            .uris()
            .into_iter()
            .filter(|other_uri| *other_uri != uri)
            .map(str::to_owned)
            .collect();
        if !other.is_empty() {
            return Err(ApplyEditError::OtherDocuments(other));
        }
        let groups = edit
            .document_changes
            .iter()
            .filter(|change| {
                matches!(
                    change,
                    crate::lsp::LspDocumentChange::TextDocument { uri: change_uri, .. }
                        if change_uri == uri
                )
            })
            .count();
        if groups > 1 {
            return Err(ApplyEditError::SequentialDocumentChanges);
        }
        let edits: Vec<LspTextEdit> = edit.edits_for(uri).into_iter().cloned().collect();
        if !confirmed {
            for text_edit in &edits {
                if let Some(annotation) = text_edit
                    .annotation_id
                    .as_ref()
                    .and_then(|id| edit.change_annotations.get(id))
                {
                    if annotation.needs_confirmation {
                        return Err(ApplyEditError::NeedsConfirmation(annotation.label.clone()));
                    }
                }
            }
        }
        self.apply_lsp_text_edits(&edits)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lsp::{
        InlayHintLabelPart, LspChangeAnnotation, LspDocumentChange, LspParameterInformation,
        LspPosition, LspRange, LspSignatureInformation, ParameterLabel,
    };
    use crate::{Action, Language};
    use std::collections::BTreeMap;

    fn action(title: &str, kind: &str, disabled: bool, preferred: bool) -> LspCodeAction {
        LspCodeAction {
            title: title.to_owned(),
            kind: Some(kind.to_owned()),
            is_preferred: preferred,
            disabled_reason: disabled.then(|| "tidak bisa".to_owned()),
            ..LspCodeAction::default()
        }
    }

    #[test]
    fn menu_code_action_navigasi_melewati_nonaktif() {
        let mut menu = CodeActionMenu::new();
        menu.open_with(
            vec![
                action("Nonaktif", "quickfix", true, false),
                action("Perbaiki", "quickfix", false, false),
                action("Pilihan utama", "refactor", false, true),
                action("Lainnya", "source", false, false),
            ],
            3,
            4,
        );
        assert!(menu.is_open());
        // Pilihan utama server dipilih lebih dulu.
        assert_eq!(menu.selected_index(), Some(2));
        assert_eq!(menu.select_next(), Some(3));
        // Melingkar melewati yang nonaktif di indeks 0.
        assert_eq!(menu.select_next(), Some(1));
        assert_eq!(menu.select_previous(), Some(3));
        assert!(menu.select_index(0));
        assert_eq!(menu.accept(), None);
        assert!(menu.is_open(), "menu tetap terbuka untuk action nonaktif");
        assert!(menu.select_index(1));
        let accepted = menu.accept().expect("action aktif diterima");
        assert_eq!(accepted.title, "Perbaiki");
        assert!(!menu.is_open());
        // Jendela gambar selalu memuat pilihan.
        menu.open_with(
            (0..10)
                .map(|index| action(&format!("Aksi {index}"), "quickfix", false, false))
                .collect(),
            0,
            0,
        );
        assert!(menu.select_index(9));
        assert_eq!(menu.visible_range(4), 6..10);
        assert!(menu.select_index(0));
        assert_eq!(menu.visible_range(4), 0..4);
    }

    #[test]
    fn popup_signature_help_update_dan_dokumentasi() {
        let help = LspSignatureHelp {
            signatures: vec![
                LspSignatureInformation {
                    label: "fn tanam(jumlah: u32)".to_owned(),
                    documentation: Some("Menanam pohon.".to_owned()),
                    parameters: vec![LspParameterInformation {
                        label: ParameterLabel::Text("jumlah: u32".to_owned()),
                        documentation: Some("berapa banyak".to_owned()),
                    }],
                    active_parameter: None,
                },
                LspSignatureInformation {
                    label: "fn tanam()".to_owned(),
                    ..LspSignatureInformation::default()
                },
            ],
            active_signature: Some(0),
            active_parameter: Some(0),
        };
        let mut popup = SignatureHelpPopup::new();
        popup.show(help, 5, 9);
        assert!(popup.is_open());
        assert_eq!(popup.counter_text().as_deref(), Some("1/2"));
        assert_eq!(
            popup.documentation_lines(4),
            vec!["berapa banyak".to_owned(), "Menanam pohon.".to_owned()]
        );
        assert_eq!(
            popup.label_segments(),
            vec![
                ("fn tanam(".to_owned(), false),
                ("jumlah: u32".to_owned(), true),
                (")".to_owned(), false),
            ]
        );
        // Jawaban null server menutup popup.
        assert!(!popup.update(None));
        assert!(!popup.is_open());
        // Karakter pemicu dan kurung tutup menghasilkan konteks.
        assert_eq!(
            signature_context_for_char('(', DEFAULT_SIGNATURE_TRIGGER_CHARS, false)
                .map(|context| context.trigger_character),
            Some(Some("(".to_owned()))
        );
        assert!(signature_context_for_char(')', DEFAULT_SIGNATURE_TRIGGER_CHARS, true).is_some());
        assert!(signature_context_for_char(')', DEFAULT_SIGNATURE_TRIGGER_CHARS, false).is_none());
        assert!(signature_context_for_char('x', DEFAULT_SIGNATURE_TRIGGER_CHARS, true).is_none());
    }

    #[test]
    fn inlay_hint_dari_lsp_offset_byte_unicode() {
        let state = EditorState::with_text("let \u{1f980} = 1;\n", Language::Rust);
        let hint = LspInlayHint {
            // "let " (4 satuan) + kepiting (2 satuan UTF-16).
            position: LspPosition::new(0, 6),
            label: vec![InlayHintLabelPart::new(": u32")],
            kind: Some(InlayHintKind::Type),
            ..LspInlayHint::default()
        };
        let display = state.inlay_hints_from_lsp(&[hint]);
        assert_eq!(display.len(), 1);
        assert_eq!(display[0].offset, 8);
        assert_eq!(display[0].text, ": u32");
        assert_eq!(display[0].kind, Some(InlayHintKind::Type));
    }

    #[test]
    fn terapkan_edit_server_satu_undo() {
        let mut state = EditorState::with_text("let sawit = 1;\n", Language::Rust);
        state.set_selection(Selection::cursor(15));
        let edits = vec![
            LspTextEdit::new(
                LspRange::new(LspPosition::new(0, 12), LspPosition::new(0, 13)),
                "75",
            ),
            LspTextEdit::new(
                LspRange::new(LspPosition::new(0, 4), LspPosition::new(0, 9)),
                "hutan",
            ),
        ];
        assert_eq!(state.apply_lsp_text_edits(&edits), Ok(2));
        assert_eq!(state.text(), "let hutan = 75;\n");
        // Kursor sesudah kedua edit bergeser mengikuti selisihnya.
        assert_eq!(state.selection().head, 16);
        state.apply(Action::Undo);
        assert_eq!(state.text(), "let sawit = 1;\n");
        // Edit tumpang tindih ditolak utuh.
        let overlapping = vec![
            LspTextEdit::new(
                LspRange::new(LspPosition::new(0, 4), LspPosition::new(0, 9)),
                "a",
            ),
            LspTextEdit::new(
                LspRange::new(LspPosition::new(0, 6), LspPosition::new(0, 10)),
                "b",
            ),
        ];
        assert_eq!(
            state.apply_lsp_text_edits(&overlapping),
            Err(ApplyEditError::OverlappingEdits)
        );
        assert_eq!(state.text(), "let sawit = 1;\n");
    }

    #[test]
    fn workspace_edit_sekuensial_satu_dokumen_ditolak() {
        // Kelompok kedua berkoordinat sesudah kelompok pertama;
        // menggabungkannya serentak akan salah tempat.
        let mut state = EditorState::with_text("let sawit = 1;\n", Language::Rust);
        let uri = "file:///proyek/main.rs";
        let group = |text: &str| LspDocumentChange::TextDocument {
            uri: uri.to_owned(),
            version: None,
            edits: vec![LspTextEdit::new(
                LspRange::point(LspPosition::new(0, 0)),
                text,
            )],
        };
        let edit = LspWorkspaceEdit {
            document_changes: vec![group("// a\n"), group("// b\n")],
            ..LspWorkspaceEdit::default()
        };
        assert_eq!(
            state.apply_workspace_edit(&edit, uri, true),
            Err(ApplyEditError::SequentialDocumentChanges)
        );
        assert_eq!(state.text(), "let sawit = 1;\n");
    }

    #[test]
    fn workspace_edit_dokumen_lain_dan_konfirmasi() {
        let mut state = EditorState::with_text("let sawit = 1;\n", Language::Rust);
        let uri = "file:///proyek/main.rs";
        let mut changes = BTreeMap::new();
        changes.insert(
            "file:///proyek/lain.rs".to_owned(),
            vec![LspTextEdit::new(
                LspRange::point(LspPosition::new(0, 0)),
                "// lain\n",
            )],
        );
        let edit = LspWorkspaceEdit {
            changes,
            ..LspWorkspaceEdit::default()
        };
        assert_eq!(
            state.apply_workspace_edit(&edit, uri, true),
            Err(ApplyEditError::OtherDocuments(vec![
                "file:///proyek/lain.rs".to_owned()
            ]))
        );
        let edit = LspWorkspaceEdit {
            document_changes: vec![LspDocumentChange::Create {
                uri: "file:///proyek/baru.rs".to_owned(),
                overwrite: false,
                ignore_if_exists: false,
            }],
            ..LspWorkspaceEdit::default()
        };
        assert_eq!(
            state.apply_workspace_edit(&edit, uri, true),
            Err(ApplyEditError::ResourceOperations)
        );
        let mut annotated = LspTextEdit::new(
            LspRange::new(LspPosition::new(0, 4), LspPosition::new(0, 9)),
            "hutan",
        );
        annotated.annotation_id = Some("ganti".to_owned());
        let mut changes = BTreeMap::new();
        changes.insert(uri.to_owned(), vec![annotated]);
        let mut annotations = BTreeMap::new();
        annotations.insert(
            "ganti".to_owned(),
            LspChangeAnnotation {
                label: "Ganti nama".to_owned(),
                needs_confirmation: true,
                description: None,
            },
        );
        let edit = LspWorkspaceEdit {
            changes,
            change_annotations: annotations,
            ..LspWorkspaceEdit::default()
        };
        assert_eq!(
            state.apply_workspace_edit(&edit, uri, false),
            Err(ApplyEditError::NeedsConfirmation("Ganti nama".to_owned()))
        );
        assert_eq!(state.apply_workspace_edit(&edit, uri, true), Ok(1));
        assert_eq!(state.text(), "let hutan = 1;\n");
    }
}
