//! Model kolaborasi, panel agen, dan indikator status editor.
//!
//! Komponen di modul ini adalah padanan clean-room buatan sendiri untuk
//! permukaan khas editor kolaboratif: tumpukan avatar peserta
//! ([`Facepile`]), panel agen AI ([`AgentPanel`]), tampilan pintasan
//! keyboard ([`KeybindingDisplay`]), ringkasan diagnostik
//! ([`DiagnosticCounts`]), dan indikator status Git
//! ([`GitStatusIndicator`]).
//!
//! Seperti katalog utama, setiap komponen menyimpan state dan
//! perilakunya sekaligus menggambar dirinya sendiri secara native di
//! iced lewat metode `view(&self, theme)` yang mengembalikan
//! `iced::Element<'_, ComponentEvent>` bertema Hutan, tanpa lapisan
//! perantara.

use iced::widget::{button, column, container, row, scrollable, stack, text, text_input, Space};
use iced::{Alignment, Background, Border, Element, Font, Length, Shadow};
use nyawit_editor_theme::{Color, Theme};

use crate::general::Key;
use crate::native::{
    accent_bg, context_font_size, context_text_color, context_text_color_for, faint, hover,
    iced_color, icon_glyph, muted, muted_text, raised, render_context, surface_style, themed_text,
    ComponentEvent,
};
use crate::style::ComponentState;
use crate::{Avatar, Size, Tone};

/// Teks tebal/semibold bertema.
fn bold_text<'a>(
    content: impl Into<String>,
    size: f32,
    color: Color,
    semibold: bool,
) -> Element<'a, ComponentEvent> {
    text(content.into())
        .size(context_font_size(size))
        .font(Font {
            weight: if semibold {
                iced::font::Weight::Semibold
            } else {
                iced::font::Weight::Bold
            },
            ..Font::DEFAULT
        })
        .color(iced_color(context_text_color(color)))
        .into()
}

/// Pil lama: padding 8x2, radius penuh, teks semibold 11px.
fn pill<'a>(label: String, fg: Color, bg: Color) -> Element<'a, ComponentEvent> {
    container(bold_text(label, 11.0, fg, true))
        .padding([2.0, 8.0])
        .style(move |_theme| flat_container(bg, fg, bg, 0.0, 999.0))
        .into()
}

/// Status kehadiran seorang peserta kolaborasi.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PresenceStatus {
    /// Sedang aktif di sesi.
    #[default]
    Online,
    /// Terhubung tetapi tidak aktif beberapa saat.
    Away,
    /// Sibuk; jangan diganggu.
    Busy,
    /// Tidak terhubung.
    Offline,
}

impl PresenceStatus {
    /// Label Bahasa Indonesia untuk status ini.
    pub const fn label(self) -> &'static str {
        match self {
            PresenceStatus::Online => "daring",
            PresenceStatus::Away => "jauh",
            PresenceStatus::Busy => "sibuk",
            PresenceStatus::Offline => "luring",
        }
    }

    /// Nada titik status (status dot) pada avatar.
    pub const fn tone(self) -> Tone {
        match self {
            PresenceStatus::Online => Tone::Success,
            PresenceStatus::Away => Tone::Warning,
            PresenceStatus::Busy => Tone::Danger,
            PresenceStatus::Offline => Tone::Neutral,
        }
    }

    /// Nama ikon status untuk tampilan.
    pub const fn icon_name(self) -> &'static str {
        match self {
            PresenceStatus::Online => "presence-online",
            PresenceStatus::Away => "presence-away",
            PresenceStatus::Busy => "presence-busy",
            PresenceStatus::Offline => "presence-offline",
        }
    }

    /// Apakah peserta bisa diajak berinteraksi saat ini.
    pub const fn is_available(self) -> bool {
        matches!(self, PresenceStatus::Online | PresenceStatus::Away)
    }
}

/// Warna penanda peserta (kursor, seleksi, cincin avatar).
///
/// Paletnya tetap dan berputar, sehingga peserta ke-n selalu mendapat
/// warna yang sama di semua klien tanpa perlu negosiasi.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ParticipantColor {
    /// Hijau daun, warna bawaan peserta pertama.
    #[default]
    Green,
    /// Biru kehijauan.
    Teal,
    /// Biru.
    Blue,
    /// Ungu.
    Violet,
    /// Merah muda.
    Pink,
    /// Merah.
    Rose,
    /// Oranye.
    Orange,
    /// Kuning keemasan.
    Amber,
}

impl ParticipantColor {
    /// Seluruh palet, urut sesuai giliran peserta.
    pub const PALETTE: [ParticipantColor; 8] = [
        ParticipantColor::Green,
        ParticipantColor::Teal,
        ParticipantColor::Blue,
        ParticipantColor::Violet,
        ParticipantColor::Pink,
        ParticipantColor::Rose,
        ParticipantColor::Orange,
        ParticipantColor::Amber,
    ];

    /// Warna untuk peserta ke-`index`, berputar melewati akhir palet.
    pub const fn from_index(index: usize) -> Self {
        Self::PALETTE[index % Self::PALETTE.len()]
    }

    /// Nilai heksadesimal warna ini, dipakai cincin dan latar avatar.
    pub const fn hex(self) -> &'static str {
        match self {
            ParticipantColor::Green => "#3d9970",
            ParticipantColor::Teal => "#1f9e9a",
            ParticipantColor::Blue => "#3b82c4",
            ParticipantColor::Violet => "#7c5cd6",
            ParticipantColor::Pink => "#d65ca0",
            ParticipantColor::Rose => "#d64545",
            ParticipantColor::Orange => "#e07b2a",
            ParticipantColor::Amber => "#d9a521",
        }
    }

    /// Nama warna dalam Bahasa Indonesia.
    pub const fn label(self) -> &'static str {
        match self {
            ParticipantColor::Green => "hijau",
            ParticipantColor::Teal => "toska",
            ParticipantColor::Blue => "biru",
            ParticipantColor::Violet => "ungu",
            ParticipantColor::Pink => "merah muda",
            ParticipantColor::Rose => "merah",
            ParticipantColor::Orange => "oranye",
            ParticipantColor::Amber => "kuning keemasan",
        }
    }
}

/// Avatar satu peserta kolaborasi, lengkap dengan kehadiran dan
/// indikator sedang berbicara (mis. di panggilan suara sesi).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParticipantAvatar {
    /// Nama tampilan peserta.
    pub name: String,
    /// Status kehadiran peserta.
    pub status: PresenceStatus,
    /// Apakah peserta sedang berbicara; `view` menggambar cincin
    /// berwarna [`ParticipantAvatar::color`] di sekeliling avatar.
    pub speaking: bool,
    /// Warna penanda peserta ini di seluruh sesi.
    pub color: ParticipantColor,
    /// Apakah peserta ini adalah pengguna sendiri.
    pub is_self: bool,
    /// Ukuran avatar.
    pub size: Size,
}

impl ParticipantAvatar {
    /// Peserta daring dengan warna giliran ke-`color_index`.
    pub fn new(name: impl Into<String>, color_index: usize) -> Self {
        Self {
            name: name.into(),
            status: PresenceStatus::Online,
            speaking: false,
            color: ParticipantColor::from_index(color_index),
            is_self: false,
            size: Size::default(),
        }
    }

    /// Inisial nama, sama seperti [`Avatar`] katalog utama.
    pub fn initials(&self) -> String {
        Avatar::new(self.name.clone()).initials()
    }

    /// Nada titik status kehadiran.
    pub const fn status_tone(&self) -> Tone {
        self.status.tone()
    }

    /// Apakah cincin "sedang berbicara" perlu digambar.
    pub const fn ring_visible(&self) -> bool {
        self.speaking && !matches!(self.status, PresenceStatus::Offline)
    }

    /// Label aksesibilitas, mis. `"Ringga (daring, sedang berbicara)"`.
    pub fn accessibility_label(&self) -> String {
        let mut label = if self.ring_visible() {
            format!("{} ({}, sedang berbicara)", self.name, self.status.label())
        } else {
            format!("{} ({})", self.name, self.status.label())
        };
        if self.is_self {
            label.push_str(" — Anda");
        }
        label
    }
}

/// Tumpukan avatar peserta yang saling tumpang tindih.
///
/// Hanya `max_visible` avatar pertama yang digambar; sisanya diringkas
/// `view` menjadi chip luapan `+N` memakai [`Facepile::overflow_label`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Facepile {
    /// Seluruh peserta, urut sesuai urutan tampil.
    pub participants: Vec<ParticipantAvatar>,
    /// Jumlah avatar maksimum yang digambar sebelum chip `+N`.
    pub max_visible: usize,
    /// Ukuran tiap avatar di tumpukan.
    pub size: Size,
}

impl Default for Facepile {
    fn default() -> Self {
        Self {
            participants: Vec::new(),
            max_visible: 5,
            size: Size::default(),
        }
    }
}

impl Facepile {
    /// Facepile dari daftar peserta dengan batas tampil bawaan.
    pub fn new(participants: Vec<ParticipantAvatar>) -> Self {
        Self {
            participants,
            ..Self::default()
        }
    }

    /// Peserta yang benar-benar digambar sebagai avatar.
    pub fn visible_participants(&self) -> &[ParticipantAvatar] {
        let end = self.max_visible.min(self.participants.len());
        &self.participants[..end]
    }

    /// Jumlah peserta yang tersembunyi di balik chip luapan.
    pub fn overflow_count(&self) -> usize {
        self.participants.len() - self.visible_participants().len()
    }

    /// Label chip luapan, mis. `"+3"`; `None` bila semua peserta terlihat.
    pub fn overflow_label(&self) -> Option<String> {
        let overflow = self.overflow_count();
        (overflow > 0).then(|| format!("+{overflow}"))
    }

    /// Jumlah seluruh peserta.
    pub fn total(&self) -> usize {
        self.participants.len()
    }

    /// Jumlah peserta yang sedang daring.
    pub fn online_count(&self) -> usize {
        self.participants
            .iter()
            .filter(|participant| participant.status == PresenceStatus::Online)
            .count()
    }

    /// Peserta yang sedang berbicara saat ini.
    pub fn speaking_participants(&self) -> Vec<&ParticipantAvatar> {
        self.participants
            .iter()
            .filter(|participant| participant.ring_visible())
            .collect()
    }

    /// Tambahkan peserta di akhir tumpukan.
    pub fn add(&mut self, participant: ParticipantAvatar) {
        self.participants.push(participant);
    }

    /// Keluarkan peserta bernama `name`; mengembalikan apakah ada yang keluar.
    pub fn remove_by_name(&mut self, name: &str) -> bool {
        let before = self.participants.len();
        self.participants
            .retain(|participant| participant.name != name);
        self.participants.len() != before
    }

    /// Ringkasan satu baris, mis. `"7 peserta, 5 daring"`.
    pub fn summary(&self) -> String {
        if self.participants.is_empty() {
            "Tidak ada peserta".to_string()
        } else {
            format!("{} peserta, {} daring", self.total(), self.online_count())
        }
    }
}

/// Peran pengirim satu pesan di panel agen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AgentRole {
    /// Pesan dari pengguna.
    #[default]
    User,
    /// Jawaban model/agen.
    Assistant,
    /// Instruksi sistem; biasanya tidak ditampilkan apa adanya.
    System,
    /// Hasil pemanggilan alat yang disisipkan ke percakapan.
    Tool,
}

impl AgentRole {
    /// Label Bahasa Indonesia untuk peran ini.
    pub const fn label(self) -> &'static str {
        match self {
            AgentRole::User => "Anda",
            AgentRole::Assistant => "Agen",
            AgentRole::System => "Sistem",
            AgentRole::Tool => "Alat",
        }
    }

    /// Nama ikon peran untuk tampilan.
    pub const fn icon_name(self) -> &'static str {
        match self {
            AgentRole::User => "user",
            AgentRole::Assistant => "sparkles",
            AgentRole::System => "settings",
            AgentRole::Tool => "wrench",
        }
    }

    /// Nada aksen pesan peran ini.
    pub const fn tone(self) -> Tone {
        match self {
            AgentRole::User => Tone::Accent,
            AgentRole::Assistant => Tone::Neutral,
            AgentRole::System => Tone::Warning,
            AgentRole::Tool => Tone::Success,
        }
    }

    /// Apakah pesan ini berasal dari manusia.
    pub const fn is_human(self) -> bool {
        matches!(self, AgentRole::User)
    }
}

/// Keadaan satu pemanggilan alat oleh agen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ToolCallStatus {
    /// Menunggu giliran dijalankan.
    #[default]
    Pending,
    /// Sedang berjalan.
    Running,
    /// Selesai dengan sukses.
    Succeeded,
    /// Selesai dengan kegagalan.
    Failed,
    /// Dibatalkan pengguna atau sistem.
    Cancelled,
}

impl ToolCallStatus {
    /// Label Bahasa Indonesia untuk keadaan ini.
    pub const fn label(self) -> &'static str {
        match self {
            ToolCallStatus::Pending => "Menunggu",
            ToolCallStatus::Running => "Berjalan",
            ToolCallStatus::Succeeded => "Berhasil",
            ToolCallStatus::Failed => "Gagal",
            ToolCallStatus::Cancelled => "Dibatalkan",
        }
    }

    /// Nada indikator keadaan.
    pub const fn tone(self) -> Tone {
        match self {
            ToolCallStatus::Pending => Tone::Neutral,
            ToolCallStatus::Running => Tone::Accent,
            ToolCallStatus::Succeeded => Tone::Success,
            ToolCallStatus::Failed => Tone::Danger,
            ToolCallStatus::Cancelled => Tone::Warning,
        }
    }

    /// Nama ikon keadaan untuk tampilan.
    pub const fn icon_name(self) -> &'static str {
        match self {
            ToolCallStatus::Pending => "clock",
            ToolCallStatus::Running => "loader",
            ToolCallStatus::Succeeded => "check",
            ToolCallStatus::Failed => "x",
            ToolCallStatus::Cancelled => "ban",
        }
    }

    /// Apakah pemanggilan sudah selesai (tidak akan berubah lagi).
    pub const fn is_terminal(self) -> bool {
        matches!(
            self,
            ToolCallStatus::Succeeded | ToolCallStatus::Failed | ToolCallStatus::Cancelled
        )
    }

    /// Apakah pemanggilan sedang aktif dan masih bisa dibatalkan.
    pub const fn is_active(self) -> bool {
        matches!(self, ToolCallStatus::Pending | ToolCallStatus::Running)
    }
}

/// Kartu satu pemanggilan alat di dalam pesan agen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolCallCard {
    /// Nama alat, mis. `"baca_berkas"`.
    pub name: String,
    /// Ringkasan argumen atau hasil, mis. jalur berkas yang dibaca.
    pub detail: Option<String>,
    /// Keadaan pemanggilan saat ini.
    pub status: ToolCallStatus,
    /// Apakah kartu sedang dibuka untuk melihat detail penuh.
    pub expanded: bool,
    /// Lama berjalan dalam milidetik, terisi setelah selesai.
    pub duration_ms: Option<u64>,
}

impl ToolCallCard {
    /// Kartu pemanggilan yang masih menunggu dijalankan.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            detail: None,
            status: ToolCallStatus::Pending,
            expanded: false,
            duration_ms: None,
        }
    }

    /// Tandai mulai berjalan; diabaikan bila sudah selesai.
    pub fn start(&mut self) -> bool {
        if self.status == ToolCallStatus::Pending {
            self.status = ToolCallStatus::Running;
            true
        } else {
            false
        }
    }

    /// Tandai selesai; `success` menentukan berhasil atau gagal.
    /// Mengembalikan `false` bila kartu sudah dalam keadaan akhir.
    pub fn finish(&mut self, success: bool, duration_ms: Option<u64>) -> bool {
        if self.status.is_terminal() {
            return false;
        }
        self.status = if success {
            ToolCallStatus::Succeeded
        } else {
            ToolCallStatus::Failed
        };
        self.duration_ms = duration_ms;
        true
    }

    /// Batalkan pemanggilan yang masih aktif.
    pub fn cancel(&mut self) -> bool {
        if self.status.is_active() {
            self.status = ToolCallStatus::Cancelled;
            true
        } else {
            false
        }
    }

    /// Buka/tutup detail kartu; mengembalikan keadaan sesudahnya.
    pub fn toggle_expanded(&mut self) -> bool {
        self.expanded = !self.expanded;
        self.expanded
    }

    /// Label lama berjalan, mis. `"320 mdtk"` atau `"1,2 dtk"`.
    pub fn duration_label(&self) -> Option<String> {
        self.duration_ms.map(|ms| {
            if ms < 1_000 {
                format!("{ms} mdtk")
            } else {
                format!("{:.1} dtk", ms as f64 / 1_000.0).replace('.', ",")
            }
        })
    }

    /// Judul kartu satu baris, mis. `"baca_berkas — src/main.rs"`.
    pub fn title(&self) -> String {
        match &self.detail {
            Some(detail) if !detail.is_empty() => format!("{} — {}", self.name, detail),
            _ => self.name.clone(),
        }
    }
}

/// Satu pesan di panel agen; jawaban agen bisa mengalir (streaming)
/// potongan demi potongan sebelum selesai.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentMessage {
    /// Peran pengirim pesan.
    pub role: AgentRole,
    /// Isi pesan sejauh ini.
    pub content: String,
    /// Apakah isi masih mengalir dari model.
    pub streaming: bool,
    /// Pesan kesalahan bila aliran gagal di tengah jalan.
    pub error: Option<String>,
    /// Pemanggilan alat yang menyertai pesan ini.
    pub tool_calls: Vec<ToolCallCard>,
}

impl AgentMessage {
    /// Pesan selesai dengan isi utuh.
    pub fn new(role: AgentRole, content: impl Into<String>) -> Self {
        Self {
            role,
            content: content.into(),
            streaming: false,
            error: None,
            tool_calls: Vec::new(),
        }
    }

    /// Pesan pengguna.
    pub fn user(content: impl Into<String>) -> Self {
        Self::new(AgentRole::User, content)
    }

    /// Pesan agen kosong yang siap menerima aliran potongan teks.
    pub fn assistant_streaming() -> Self {
        Self {
            role: AgentRole::Assistant,
            content: String::new(),
            streaming: true,
            error: None,
            tool_calls: Vec::new(),
        }
    }

    /// Tambahkan potongan teks aliran; hanya diterima selagi streaming.
    /// Mengembalikan apakah potongan benar-benar ditambahkan.
    pub fn append_chunk(&mut self, chunk: &str) -> bool {
        if self.streaming {
            self.content.push_str(chunk);
            true
        } else {
            false
        }
    }

    /// Akhiri aliran dengan sukses.
    pub fn finish_stream(&mut self) {
        self.streaming = false;
    }

    /// Akhiri aliran karena kegagalan, menyimpan pesan kesalahannya.
    pub fn fail_stream(&mut self, error: impl Into<String>) {
        self.streaming = false;
        self.error = Some(error.into());
    }

    /// Apakah pesan belum punya isi maupun pemanggilan alat.
    pub fn is_empty(&self) -> bool {
        self.content.trim().is_empty() && self.tool_calls.is_empty()
    }

    /// Apakah ada pemanggilan alat yang masih aktif di pesan ini.
    pub fn has_active_tool_call(&self) -> bool {
        self.tool_calls.iter().any(|card| card.status.is_active())
    }

    /// Label keadaan pesan: `"Menulis…"` selagi mengalir, `"Gagal"`
    /// bila aliran putus, selain itu label perannya.
    pub fn status_label(&self) -> &'static str {
        if self.streaming {
            "Menulis…"
        } else if self.error.is_some() {
            "Gagal"
        } else {
            self.role.label()
        }
    }
}

/// Satu utas percakapan dengan agen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentThread {
    /// Identitas utas, stabil antar sesi.
    pub id: String,
    /// Judul utas; kosong berarti belum diberi judul.
    pub title: String,
    /// Pesan-pesan di utas, urut dari yang tertua.
    pub messages: Vec<AgentMessage>,
    /// Utas terarsip disembunyikan dari daftar utama.
    pub archived: bool,
}

impl AgentThread {
    /// Utas kosong baru.
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            messages: Vec::new(),
            archived: false,
        }
    }

    /// Judul yang ditampilkan; utas tanpa judul memakai judul bawaan.
    pub fn display_title(&self) -> &str {
        if self.title.trim().is_empty() {
            "Percakapan baru"
        } else {
            self.title.trim()
        }
    }

    /// Tambahkan pesan ke akhir utas.
    pub fn add_message(&mut self, message: AgentMessage) {
        self.messages.push(message);
    }

    /// Pesan terakhir di utas, bila ada.
    pub fn last_message(&self) -> Option<&AgentMessage> {
        self.messages.last()
    }

    /// Apakah agen sedang bekerja di utas ini (mengalir atau menjalankan alat).
    pub fn is_busy(&self) -> bool {
        self.messages
            .iter()
            .any(|message| message.streaming || message.has_active_tool_call())
    }

    /// Cuplikan satu baris dari pesan terakhir yang berisi, untuk daftar utas.
    pub fn preview(&self) -> Option<String> {
        self.messages
            .iter()
            .rev()
            .find(|message| !message.content.trim().is_empty())
            .map(|message| truncate_chars(message.content.trim(), 48))
    }
}

/// Kotak masukan prompt di dasar panel agen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PromptInput {
    /// Teks yang sedang diketik pengguna.
    pub value: String,
    /// Teks petunjuk saat kotak kosong.
    pub placeholder: String,
    /// Apakah kotak sedang menerima fokus keyboard.
    pub focused: bool,
    /// Apakah masukan dinonaktifkan sepenuhnya.
    pub disabled: bool,
    /// Apakah prompt sebelumnya sedang dikirim/diproses agen.
    pub submitting: bool,
    /// Jumlah berkas/gambar yang dilampirkan ke prompt ini.
    pub attachment_count: usize,
    /// Ukuran kotak masukan.
    pub size: Size,
}

impl Default for PromptInput {
    fn default() -> Self {
        Self {
            value: String::new(),
            placeholder: "Tulis pesan untuk agen…".to_string(),
            focused: false,
            disabled: false,
            submitting: false,
            attachment_count: 0,
            size: Size::default(),
        }
    }
}

impl PromptInput {
    /// Kotak prompt kosong dengan placeholder bawaan.
    pub fn new() -> Self {
        Self::default()
    }

    /// Apakah prompt siap dikirim: ada isi berarti, tidak nonaktif,
    /// dan tidak sedang mengirim.
    pub fn can_submit(&self) -> bool {
        !self.disabled && !self.submitting && !self.value.trim().is_empty()
    }

    /// Kirim prompt: mengembalikan teks terpotong spasi tepinya dan
    /// mengosongkan kotak. `None` bila belum bisa dikirim.
    pub fn submit(&mut self) -> Option<String> {
        if !self.can_submit() {
            return None;
        }
        let text = self.value.trim().to_string();
        self.value.clear();
        self.attachment_count = 0;
        Some(text)
    }

    /// Sisipkan teks di akhir; diabaikan bila nonaktif.
    pub fn insert(&mut self, text: &str) {
        if !self.disabled {
            self.value.push_str(text);
        }
    }

    /// Hapus karakter terakhir; mengembalikan karakter yang terhapus.
    pub fn backspace(&mut self) -> Option<char> {
        if self.disabled {
            None
        } else {
            self.value.pop()
        }
    }

    /// Jumlah baris teks saat ini (minimal 1).
    pub fn line_count(&self) -> usize {
        self.value.matches('\n').count() + 1
    }

    /// Label tombol kirim sesuai keadaan.
    pub const fn submit_label(&self) -> &'static str {
        if self.submitting {
            "Mengirim…"
        } else {
            "Kirim"
        }
    }

    /// Petunjuk pintasan di bawah kotak masukan.
    pub const fn hint(&self) -> &'static str {
        if self.submitting {
            "Agen sedang bekerja…"
        } else {
            "Enter untuk kirim, Shift+Enter untuk baris baru"
        }
    }
}

/// Panel agen: daftar utas percakapan, utas aktif, dan kotak prompt.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AgentPanel {
    /// Seluruh utas, termasuk yang terarsip.
    pub threads: Vec<AgentThread>,
    /// Indeks utas aktif di `threads`, bila ada.
    pub active: Option<usize>,
    /// Kotak masukan prompt panel ini.
    pub prompt: PromptInput,
}

impl AgentPanel {
    /// Panel kosong tanpa utas.
    pub fn new() -> Self {
        Self::default()
    }

    /// Tambahkan utas dan jadikan aktif; mengembalikan indeksnya.
    pub fn add_thread(&mut self, thread: AgentThread) -> usize {
        self.threads.push(thread);
        self.active = Some(self.threads.len() - 1);
        self.threads.len() - 1
    }

    /// Utas yang sedang aktif, bila ada.
    pub fn active_thread(&self) -> Option<&AgentThread> {
        self.active.and_then(|index| self.threads.get(index))
    }

    /// Utas aktif yang bisa diubah, bila ada.
    pub fn active_thread_mut(&mut self) -> Option<&mut AgentThread> {
        match self.active {
            Some(index) => self.threads.get_mut(index),
            None => None,
        }
    }

    /// Jadikan utas pada indeks `index` aktif; `false` bila di luar jangkauan.
    pub fn select(&mut self, index: usize) -> bool {
        if index < self.threads.len() {
            self.active = Some(index);
            true
        } else {
            false
        }
    }

    /// Jadikan utas ber-`id` aktif; `false` bila tidak ditemukan.
    pub fn select_by_id(&mut self, id: &str) -> bool {
        match self.threads.iter().position(|thread| thread.id == id) {
            Some(index) => self.select(index),
            None => false,
        }
    }

    /// Utas yang tampil di daftar utama (yang tidak terarsip).
    pub fn visible_threads(&self) -> Vec<&AgentThread> {
        self.threads
            .iter()
            .filter(|thread| !thread.archived)
            .collect()
    }

    /// Hapus utas pada indeks `index`, menggeser utas aktif agar tetap
    /// masuk akal. Mengembalikan apakah ada utas yang terhapus.
    pub fn remove_thread(&mut self, index: usize) -> bool {
        if index >= self.threads.len() {
            return false;
        }
        self.threads.remove(index);
        self.active = match self.active {
            _ if self.threads.is_empty() => None,
            Some(active) if active > index || active >= self.threads.len() => {
                Some(active.saturating_sub(1))
            }
            other => other,
        };
        true
    }

    /// Apakah agen sedang bekerja di utas aktif.
    pub fn is_busy(&self) -> bool {
        self.active_thread().is_some_and(AgentThread::is_busy)
    }

    /// Kirim isi kotak prompt sebagai pesan pengguna ke utas aktif.
    ///
    /// Bila belum ada utas aktif, utas baru dibuat dengan judul dari
    /// awal prompt. Mengembalikan teks yang terkirim, atau `None`
    /// bila prompt belum bisa dikirim.
    pub fn submit_prompt(&mut self) -> Option<String> {
        let text = self.prompt.submit()?;
        if self.active_thread().is_none() {
            let id = format!("thread-{}", self.threads.len() + 1);
            let title = truncate_chars(&text, 32);
            self.add_thread(AgentThread::new(id, title));
        }
        if let Some(thread) = self.active_thread_mut() {
            thread.add_message(AgentMessage::user(text.clone()));
        }
        Some(text)
    }
}

impl ToolCallCard {
    /// Enter/Space membuka/menutup rincian panggilan alat.
    pub fn handle_key(&mut self, key: Key) -> bool {
        if !matches!(key, Key::Enter | Key::Space) {
            return false;
        }
        self.toggle_expanded();
        true
    }
}

impl PromptInput {
    /// Enter mengirim prompt yang bisa dikirim, Escape
    /// mengosongkannya. Nonaktif/sedang mengirim menolak.
    pub fn handle_key(&mut self, key: Key) -> bool {
        if self.disabled || self.submitting {
            return false;
        }
        match key {
            Key::Enter => self.submit().is_some(),
            Key::Escape => {
                self.value.clear();
                true
            }
            _ => false,
        }
    }
}

impl AgentPanel {
    /// Panah kiri/kanan berpindah utas yang tidak terarsip
    /// (berputar), Enter mengirim prompt panel.
    pub fn handle_key(&mut self, key: Key) -> bool {
        match key {
            Key::Enter => self.submit_prompt().is_some(),
            Key::Right | Key::Left => {
                let visible: Vec<usize> = self
                    .threads
                    .iter()
                    .enumerate()
                    .filter(|(_, thread)| !thread.archived)
                    .map(|(index, _)| index)
                    .collect();
                if visible.is_empty() {
                    return false;
                }
                let current = self
                    .active
                    .and_then(|active| visible.iter().position(|index| *index == active));
                let next = match (current, key) {
                    (Some(position), Key::Right) => visible[(position + 1) % visible.len()],
                    (Some(0), Key::Left) => visible[visible.len() - 1],
                    (Some(position), Key::Left) => visible[position - 1],
                    _ => visible[0],
                };
                self.select(next)
            }
            _ => false,
        }
    }
}

/// Platform tujuan tampilan pintasan keyboard.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Platform {
    /// macOS: simbol ⌘⌥⇧⌃ tanpa pemisah.
    MacOs,
    /// Windows: `Ctrl+Alt+Shift+Win` dengan pemisah `+`.
    #[default]
    Windows,
    /// Linux: seperti Windows, tombol Meta disebut `Super`.
    Linux,
}

impl Platform {
    /// Platform tempat kode ini berjalan.
    pub const fn current() -> Self {
        if cfg!(target_os = "macos") {
            Platform::MacOs
        } else if cfg!(target_os = "windows") {
            Platform::Windows
        } else {
            Platform::Linux
        }
    }

    /// Apakah platform ini memakai simbol modifier ala macOS.
    pub const fn is_mac(self) -> bool {
        matches!(self, Platform::MacOs)
    }

    /// Nama platform untuk ditampilkan.
    pub const fn label(self) -> &'static str {
        match self {
            Platform::MacOs => "macOS",
            Platform::Windows => "Windows",
            Platform::Linux => "Linux",
        }
    }
}

/// Tombol modifier pada satu akor pintasan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Modifier {
    /// Control.
    Control,
    /// Alt di Windows/Linux, Option di macOS.
    Alt,
    /// Shift.
    Shift,
    /// Command di macOS, tombol Windows/Super di platform lain.
    Meta,
}

impl Modifier {
    /// Label modifier pada platform tertentu: simbol di macOS,
    /// nama tombol di platform lain.
    pub const fn label(self, platform: Platform) -> &'static str {
        match (self, platform) {
            (Modifier::Control, Platform::MacOs) => "⌃",
            (Modifier::Alt, Platform::MacOs) => "⌥",
            (Modifier::Shift, Platform::MacOs) => "⇧",
            (Modifier::Meta, Platform::MacOs) => "⌘",
            (Modifier::Control, _) => "Ctrl",
            (Modifier::Alt, _) => "Alt",
            (Modifier::Shift, _) => "Shift",
            (Modifier::Meta, Platform::Windows) => "Win",
            (Modifier::Meta, Platform::Linux) => "Super",
        }
    }

    /// Nama modifier yang dieja penuh, untuk label aksesibilitas.
    pub const fn spoken_label(self, platform: Platform) -> &'static str {
        match (self, platform) {
            (Modifier::Control, Platform::MacOs) => "Control",
            (Modifier::Alt, Platform::MacOs) => "Option",
            (Modifier::Shift, Platform::MacOs) => "Shift",
            (Modifier::Meta, Platform::MacOs) => "Command",
            (Modifier::Meta, Platform::Windows) => "Windows",
            (Modifier::Meta, Platform::Linux) => "Super",
            (Modifier::Control, _) => "Ctrl",
            (Modifier::Alt, _) => "Alt",
            (Modifier::Shift, _) => "Shift",
        }
    }

    fn from_token(token: &str) -> Option<Self> {
        match token.to_ascii_lowercase().as_str() {
            "ctrl" | "control" | "⌃" => Some(Modifier::Control),
            "alt" | "opt" | "option" | "⌥" => Some(Modifier::Alt),
            "shift" | "⇧" => Some(Modifier::Shift),
            "cmd" | "command" | "meta" | "super" | "win" | "⌘" => Some(Modifier::Meta),
            _ => None,
        }
    }
}

/// Satu akor pintasan: sekumpulan modifier plus satu tombol utama.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyChord {
    /// Modifier akor ini, selalu terurut kanonis dan tanpa duplikat.
    pub modifiers: Vec<Modifier>,
    /// Nama tombol utama, mis. `"p"`, `"enter"`, `"f5"`, `"["`.
    pub key: String,
}

impl KeyChord {
    /// Akor baru; modifier diurutkan kanonis (Control, Alt, Shift, Meta)
    /// dan duplikatnya dibuang.
    pub fn new(modifiers: impl IntoIterator<Item = Modifier>, key: impl Into<String>) -> Self {
        let mut modifiers: Vec<Modifier> = modifiers.into_iter().collect();
        modifiers.sort();
        modifiers.dedup();
        Self {
            modifiers,
            key: key.into(),
        }
    }

    /// Urai satu akor dari teks seperti `"cmd+shift+p"` atau `"ctrl-k"`.
    /// `None` bila tidak ada tombol utama.
    pub fn parse(spec: &str) -> Option<Self> {
        let mut modifiers = Vec::new();
        let mut key = None;
        for token in spec.split(['+', '-']).filter(|token| !token.is_empty()) {
            match Modifier::from_token(token) {
                Some(modifier) => modifiers.push(modifier),
                None => {
                    if key.is_some() {
                        return None;
                    }
                    key = Some(token.to_string());
                }
            }
        }
        key.map(|key| Self::new(modifiers, key))
    }

    /// Tampilan akor ini pada platform tertentu, mis. `"⇧⌘P"` atau
    /// `"Ctrl+Shift+P"`.
    pub fn format(&self, platform: Platform) -> String {
        let key = key_label(&self.key, platform);
        if platform.is_mac() {
            let mut text = String::new();
            for modifier in &self.modifiers {
                text.push_str(modifier.label(platform));
            }
            text.push_str(&key);
            text
        } else {
            let mut parts: Vec<&str> = self
                .modifiers
                .iter()
                .map(|modifier| modifier.label(platform))
                .collect();
            parts.push(&key);
            parts.join("+")
        }
    }

    /// Akor yang dieja penuh untuk pembaca layar, mis. `"Command Shift P"`.
    pub fn accessibility_label(&self, platform: Platform) -> String {
        let mut parts: Vec<String> = self
            .modifiers
            .iter()
            .map(|modifier| modifier.spoken_label(platform).to_string())
            .collect();
        parts.push(key_label(&self.key, platform));
        parts.join(" ")
    }
}

/// Tampilan pintasan keyboard, mendukung rangkaian akor (chord
/// sequence) seperti `Ctrl+K` lalu `Ctrl+S`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeybindingDisplay {
    /// Akor-akor pintasan, urut sesuai urutan penekanan.
    pub chords: Vec<KeyChord>,
    /// Platform yang menentukan gaya tampilan.
    pub platform: Platform,
    /// Ukuran lencana tombol (keycap) yang digambar `view`.
    pub size: Size,
}

impl KeybindingDisplay {
    /// Tampilan dari daftar akor pada platform tertentu.
    pub fn new(chords: Vec<KeyChord>, platform: Platform) -> Self {
        Self {
            chords,
            platform,
            size: Size::default(),
        }
    }

    /// Pintasan satu akor, mis. `single([Modifier::Meta], "s", Platform::MacOs)`.
    pub fn single(
        modifiers: impl IntoIterator<Item = Modifier>,
        key: impl Into<String>,
        platform: Platform,
    ) -> Self {
        Self::new(vec![KeyChord::new(modifiers, key)], platform)
    }

    /// Urai pintasan dari teks; akor dipisah spasi, mis.
    /// `"ctrl+k ctrl+s"` atau `"cmd+shift+p"`. `None` bila ada akor
    /// yang tidak sah atau teksnya kosong.
    pub fn parse(spec: &str, platform: Platform) -> Option<Self> {
        let chords: Option<Vec<KeyChord>> = spec.split_whitespace().map(KeyChord::parse).collect();
        match chords {
            Some(chords) if !chords.is_empty() => Some(Self::new(chords, platform)),
            _ => None,
        }
    }

    /// Apakah pintasan ini rangkaian beberapa akor.
    pub fn is_chord_sequence(&self) -> bool {
        self.chords.len() > 1
    }

    /// Tampilan pintasan utuh, mis. `"⌘S"`, `"Ctrl+Shift+P"`, atau
    /// `"Ctrl+K Ctrl+S"` untuk rangkaian akor.
    pub fn format(&self) -> String {
        self.chords
            .iter()
            .map(|chord| chord.format(self.platform))
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// Pintasan yang dieja penuh untuk pembaca layar.
    pub fn accessibility_label(&self) -> String {
        self.chords
            .iter()
            .map(|chord| chord.accessibility_label(self.platform))
            .collect::<Vec<_>>()
            .join(", lalu ")
    }
}

/// Label tombol utama: simbol khusus di macOS, nama tombol di
/// platform lain, huruf tunggal selalu huruf besar.
fn key_label(key: &str, platform: Platform) -> String {
    let lower = key.to_ascii_lowercase();
    let mac = platform.is_mac();
    match lower.as_str() {
        "enter" | "return" => if mac { "⏎" } else { "Enter" }.to_string(),
        "escape" | "esc" => if mac { "⎋" } else { "Esc" }.to_string(),
        "space" => if mac { "␣" } else { "Space" }.to_string(),
        "tab" => if mac { "⇥" } else { "Tab" }.to_string(),
        "backspace" => if mac { "⌫" } else { "Backspace" }.to_string(),
        "delete" | "del" => if mac { "⌦" } else { "Del" }.to_string(),
        "up" => "↑".to_string(),
        "down" => "↓".to_string(),
        "left" => "←".to_string(),
        "right" => "→".to_string(),
        _ if key.chars().count() == 1 => key.to_uppercase(),
        _ => {
            let mut chars = lower.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        }
    }
}

/// Tingkat keparahan satu diagnostik (error bahasa/pemeriksa).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum DiagnosticSeverity {
    /// Petunjuk halus, mis. kode yang tidak terpakai.
    Hint,
    /// Informasi.
    Info,
    /// Peringatan.
    Warning,
    /// Kesalahan yang harus diperbaiki.
    Error,
}

impl DiagnosticSeverity {
    /// Seluruh tingkat, dari yang paling parah.
    pub const ALL: [DiagnosticSeverity; 4] = [
        DiagnosticSeverity::Error,
        DiagnosticSeverity::Warning,
        DiagnosticSeverity::Info,
        DiagnosticSeverity::Hint,
    ];

    /// Label Bahasa Indonesia untuk tingkat ini.
    pub const fn label(self) -> &'static str {
        match self {
            DiagnosticSeverity::Error => "error",
            DiagnosticSeverity::Warning => "peringatan",
            DiagnosticSeverity::Info => "info",
            DiagnosticSeverity::Hint => "petunjuk",
        }
    }

    /// Nada indikator tingkat ini.
    pub const fn tone(self) -> Tone {
        match self {
            DiagnosticSeverity::Error => Tone::Danger,
            DiagnosticSeverity::Warning => Tone::Warning,
            DiagnosticSeverity::Info => Tone::Accent,
            DiagnosticSeverity::Hint => Tone::Neutral,
        }
    }

    /// Nama ikon tingkat ini untuk tampilan.
    pub const fn icon_name(self) -> &'static str {
        match self {
            DiagnosticSeverity::Error => "circle-x",
            DiagnosticSeverity::Warning => "triangle-alert",
            DiagnosticSeverity::Info => "info",
            DiagnosticSeverity::Hint => "lightbulb",
        }
    }

    /// Simbol teks tingkat ini untuk tampilan ringkas.
    pub const fn symbol(self) -> &'static str {
        match self {
            DiagnosticSeverity::Error => "✕",
            DiagnosticSeverity::Warning => "⚠",
            DiagnosticSeverity::Info => "ℹ",
            DiagnosticSeverity::Hint => "◐",
        }
    }
}

/// Hitungan diagnostik per tingkat keparahan, mis. untuk bilah status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DiagnosticCounts {
    /// Jumlah error.
    pub errors: usize,
    /// Jumlah peringatan.
    pub warnings: usize,
    /// Jumlah info.
    pub infos: usize,
    /// Jumlah petunjuk.
    pub hints: usize,
}

impl DiagnosticCounts {
    /// Hitungan kosong (bersih).
    pub const fn new() -> Self {
        Self {
            errors: 0,
            warnings: 0,
            infos: 0,
            hints: 0,
        }
    }

    /// Hitung dari daftar tingkat diagnostik.
    pub fn from_severities(severities: impl IntoIterator<Item = DiagnosticSeverity>) -> Self {
        let mut counts = Self::new();
        for severity in severities {
            counts.add(severity);
        }
        counts
    }

    /// Tambahkan satu diagnostik.
    pub fn add(&mut self, severity: DiagnosticSeverity) {
        match severity {
            DiagnosticSeverity::Error => self.errors += 1,
            DiagnosticSeverity::Warning => self.warnings += 1,
            DiagnosticSeverity::Info => self.infos += 1,
            DiagnosticSeverity::Hint => self.hints += 1,
        }
    }

    /// Gabungkan hitungan lain ke hitungan ini.
    pub fn merge(&mut self, other: DiagnosticCounts) {
        self.errors += other.errors;
        self.warnings += other.warnings;
        self.infos += other.infos;
        self.hints += other.hints;
    }

    /// Jumlah diagnostik pada tingkat tertentu.
    pub const fn count(&self, severity: DiagnosticSeverity) -> usize {
        match severity {
            DiagnosticSeverity::Error => self.errors,
            DiagnosticSeverity::Warning => self.warnings,
            DiagnosticSeverity::Info => self.infos,
            DiagnosticSeverity::Hint => self.hints,
        }
    }

    /// Jumlah seluruh diagnostik.
    pub const fn total(&self) -> usize {
        self.errors + self.warnings + self.infos + self.hints
    }

    /// Apakah tidak ada diagnostik sama sekali.
    pub const fn is_clean(&self) -> bool {
        self.total() == 0
    }

    /// Tingkat paling parah yang hadir, bila ada.
    pub fn highest(&self) -> Option<DiagnosticSeverity> {
        DiagnosticSeverity::ALL
            .into_iter()
            .find(|severity| self.count(*severity) > 0)
    }

    /// Nada indikator keseluruhan: nada tingkat terparah, atau
    /// [`Tone::Success`] bila bersih.
    pub fn tone(&self) -> Tone {
        self.highest()
            .map_or(Tone::Success, |severity| severity.tone())
    }

    /// Nama ikon keseluruhan: ikon tingkat terparah, atau centang bila bersih.
    pub fn icon_name(&self) -> &'static str {
        self.highest()
            .map_or("check", |severity| severity.icon_name())
    }

    /// Ringkasan Bahasa Indonesia, mis. `"2 error, 1 peringatan"`;
    /// `"Tidak ada masalah"` bila bersih.
    pub fn summary(&self) -> String {
        if self.is_clean() {
            return "Tidak ada masalah".to_string();
        }
        DiagnosticSeverity::ALL
            .into_iter()
            .filter(|severity| self.count(*severity) > 0)
            .map(|severity| format!("{} {}", self.count(severity), severity.label()))
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// Ringkasan simbol ringkas untuk bilah status, mis. `"✕ 2  ⚠ 1"`;
    /// `"✓"` bila bersih.
    pub fn compact_label(&self) -> String {
        if self.is_clean() {
            return "✓".to_string();
        }
        DiagnosticSeverity::ALL
            .into_iter()
            .filter(|severity| self.count(*severity) > 0)
            .map(|severity| format!("{} {}", severity.symbol(), self.count(severity)))
            .collect::<Vec<_>>()
            .join("  ")
    }
}

/// Indikator diagnostik siap gambar: hitungan plus ukuran tampil.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DiagnosticIndicator {
    /// Hitungan diagnostik yang ditampilkan.
    pub counts: DiagnosticCounts,
    /// Ukuran indikator.
    pub size: Size,
}

impl DiagnosticIndicator {
    /// Indikator dari hitungan diagnostik.
    pub fn new(counts: DiagnosticCounts) -> Self {
        Self {
            counts,
            size: Size::default(),
        }
    }
}

/// Status Git satu berkas di pohon kerja.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GitFileStatus {
    /// Tidak ada perubahan.
    #[default]
    Clean,
    /// Isi berkas diubah.
    Modified,
    /// Berkas baru yang sudah terindeks.
    Added,
    /// Berkas dihapus.
    Deleted,
    /// Berkas diganti nama/dipindah.
    Renamed,
    /// Konflik penggabungan yang belum selesai.
    Conflicted,
    /// Berkas diabaikan `.gitignore`.
    Ignored,
    /// Berkas baru yang belum terlacak.
    Untracked,
}

impl GitFileStatus {
    /// Seluruh status yang berarti perubahan, dari prioritas tertinggi.
    pub const CHANGES_BY_PRIORITY: [GitFileStatus; 6] = [
        GitFileStatus::Conflicted,
        GitFileStatus::Deleted,
        GitFileStatus::Modified,
        GitFileStatus::Renamed,
        GitFileStatus::Added,
        GitFileStatus::Untracked,
    ];

    /// Huruf lencana status, mis. `'M'` untuk diubah dan `'!'` untuk diabaikan.
    pub const fn letter(self) -> char {
        match self {
            GitFileStatus::Clean => ' ',
            GitFileStatus::Modified => 'M',
            GitFileStatus::Added => 'A',
            GitFileStatus::Deleted => 'D',
            GitFileStatus::Renamed => 'R',
            GitFileStatus::Conflicted => 'C',
            GitFileStatus::Ignored => '!',
            GitFileStatus::Untracked => '?',
        }
    }

    /// Label Bahasa Indonesia untuk status ini.
    pub const fn label(self) -> &'static str {
        match self {
            GitFileStatus::Clean => "bersih",
            GitFileStatus::Modified => "diubah",
            GitFileStatus::Added => "ditambah",
            GitFileStatus::Deleted => "dihapus",
            GitFileStatus::Renamed => "diganti nama",
            GitFileStatus::Conflicted => "konflik",
            GitFileStatus::Ignored => "diabaikan",
            GitFileStatus::Untracked => "belum terlacak",
        }
    }

    /// Nada lencana status.
    pub const fn tone(self) -> Tone {
        match self {
            GitFileStatus::Clean | GitFileStatus::Ignored => Tone::Neutral,
            GitFileStatus::Modified | GitFileStatus::Renamed => Tone::Warning,
            GitFileStatus::Added => Tone::Success,
            GitFileStatus::Deleted | GitFileStatus::Conflicted => Tone::Danger,
            GitFileStatus::Untracked => Tone::Accent,
        }
    }

    /// Nama ikon status untuk tampilan.
    pub const fn icon_name(self) -> &'static str {
        match self {
            GitFileStatus::Clean => "check",
            GitFileStatus::Modified => "pencil",
            GitFileStatus::Added => "plus",
            GitFileStatus::Deleted => "trash",
            GitFileStatus::Renamed => "move",
            GitFileStatus::Conflicted => "git-merge-conflict",
            GitFileStatus::Ignored => "eye-off",
            GitFileStatus::Untracked => "file-question",
        }
    }

    /// Apakah status ini perubahan yang perlu perhatian/commit.
    /// Berkas bersih dan yang diabaikan bukan perubahan.
    pub const fn is_change(self) -> bool {
        !matches!(self, GitFileStatus::Clean | GitFileStatus::Ignored)
    }

    /// Apakah status ini menuntut penyelesaian segera (konflik).
    pub const fn needs_attention(self) -> bool {
        matches!(self, GitFileStatus::Conflicted)
    }
}

/// Indikator status Git satu berkas, untuk penjelajah proyek dan
/// panel perubahan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitStatusIndicator {
    /// Jalur berkas relatif terhadap akar repo.
    pub path: String,
    /// Status berkas ini.
    pub status: GitFileStatus,
    /// Apakah perubahan sudah terindeks (staged).
    pub staged: bool,
    /// Jumlah baris ditambah.
    pub additions: u32,
    /// Jumlah baris dihapus.
    pub deletions: u32,
    /// Ukuran lencana status.
    pub size: Size,
}

impl GitStatusIndicator {
    /// Indikator berkas tanpa hitungan baris dan belum terindeks.
    pub fn new(path: impl Into<String>, status: GitFileStatus) -> Self {
        Self {
            path: path.into(),
            status,
            staged: false,
            additions: 0,
            deletions: 0,
            size: Size::default(),
        }
    }

    /// Nama berkas saja, tanpa folder induknya.
    pub fn file_name(&self) -> &str {
        self.path.rsplit('/').next().unwrap_or(&self.path)
    }

    /// Label satu baris, mis. `"M src/main.rs (terindeks)"`.
    pub fn label(&self) -> String {
        let mut label = format!("{} {}", self.status.letter(), self.path);
        if self.staged {
            label.push_str(" (terindeks)");
        }
        label
    }

    /// Ringkasan selisih baris, mis. `"+12 −3"`; `None` bila tidak ada
    /// hitungan baris.
    pub fn diff_label(&self) -> Option<String> {
        if self.additions == 0 && self.deletions == 0 {
            None
        } else {
            Some(format!("+{} −{}", self.additions, self.deletions))
        }
    }

    /// Nada lencana, mengikuti status berkas.
    pub const fn tone(&self) -> Tone {
        self.status.tone()
    }
}

/// Ringkasan agregat status Git seluruh pohon kerja, untuk bilah status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct GitStatusSummary {
    /// Jumlah berkas diubah.
    pub modified: usize,
    /// Jumlah berkas ditambah.
    pub added: usize,
    /// Jumlah berkas dihapus.
    pub deleted: usize,
    /// Jumlah berkas diganti nama.
    pub renamed: usize,
    /// Jumlah berkas berkonflik.
    pub conflicted: usize,
    /// Jumlah berkas diabaikan.
    pub ignored: usize,
    /// Jumlah berkas belum terlacak.
    pub untracked: usize,
}

impl GitStatusSummary {
    /// Ringkasan kosong (pohon kerja bersih).
    pub const fn new() -> Self {
        Self {
            modified: 0,
            added: 0,
            deleted: 0,
            renamed: 0,
            conflicted: 0,
            ignored: 0,
            untracked: 0,
        }
    }

    /// Agregat dari indikator per berkas.
    pub fn from_indicators(indicators: &[GitStatusIndicator]) -> Self {
        Self::from_statuses(indicators.iter().map(|indicator| indicator.status))
    }

    /// Agregat dari daftar status berkas.
    pub fn from_statuses(statuses: impl IntoIterator<Item = GitFileStatus>) -> Self {
        let mut summary = Self::new();
        for status in statuses {
            summary.add(status);
        }
        summary
    }

    /// Tambahkan satu berkas berstatus `status`; berkas bersih diabaikan.
    pub fn add(&mut self, status: GitFileStatus) {
        match status {
            GitFileStatus::Clean => {}
            GitFileStatus::Modified => self.modified += 1,
            GitFileStatus::Added => self.added += 1,
            GitFileStatus::Deleted => self.deleted += 1,
            GitFileStatus::Renamed => self.renamed += 1,
            GitFileStatus::Conflicted => self.conflicted += 1,
            GitFileStatus::Ignored => self.ignored += 1,
            GitFileStatus::Untracked => self.untracked += 1,
        }
    }

    /// Jumlah berkas pada status tertentu.
    pub const fn count(&self, status: GitFileStatus) -> usize {
        match status {
            GitFileStatus::Clean => 0,
            GitFileStatus::Modified => self.modified,
            GitFileStatus::Added => self.added,
            GitFileStatus::Deleted => self.deleted,
            GitFileStatus::Renamed => self.renamed,
            GitFileStatus::Conflicted => self.conflicted,
            GitFileStatus::Ignored => self.ignored,
            GitFileStatus::Untracked => self.untracked,
        }
    }

    /// Jumlah perubahan yang berarti (di luar berkas diabaikan).
    pub const fn changed_total(&self) -> usize {
        self.modified + self.added + self.deleted + self.renamed + self.conflicted + self.untracked
    }

    /// Apakah pohon kerja bersih dari perubahan.
    pub const fn is_clean(&self) -> bool {
        self.changed_total() == 0
    }

    /// Apakah ada konflik penggabungan yang belum selesai.
    pub const fn has_conflicts(&self) -> bool {
        self.conflicted > 0
    }

    /// Status perubahan berprioritas tertinggi yang hadir, bila ada.
    pub fn highest_priority(&self) -> Option<GitFileStatus> {
        GitFileStatus::CHANGES_BY_PRIORITY
            .into_iter()
            .find(|status| self.count(*status) > 0)
    }

    /// Nada indikator agregat: nada status terprioritas, atau
    /// [`Tone::Success`] bila bersih.
    pub fn tone(&self) -> Tone {
        self.highest_priority()
            .map_or(Tone::Success, |status| status.tone())
    }

    /// Ringkasan Bahasa Indonesia, mis.
    /// `"1 konflik, 3 diubah, 2 ditambah"`; `"Bersih"` bila tidak ada
    /// perubahan. Berkas diabaikan tidak ikut disebut.
    pub fn summary(&self) -> String {
        if self.is_clean() {
            return "Bersih".to_string();
        }
        GitFileStatus::CHANGES_BY_PRIORITY
            .into_iter()
            .filter(|status| self.count(*status) > 0)
            .map(|status| format!("{} {}", self.count(status), status.label()))
            .collect::<Vec<_>>()
            .join(", ")
    }
}

// ---------------------------------------------------------------------------
// Tampilan native iced
// ---------------------------------------------------------------------------

/// Gaya container polos: latar, teks, dan bingkai berwarna tema.
fn flat_container(
    background: Color,
    foreground: Color,
    border: Color,
    border_width: f32,
    radius: f32,
) -> container::Style {
    container::Style {
        text_color: Some(iced_color(context_text_color(foreground))),
        background: Some(Background::Color(iced_color(background))),
        border: Border {
            color: iced_color(border),
            width: border_width,
            radius: radius.into(),
        },
        shadow: Shadow::default(),
        snap: false,
    }
}

/// Gaya tombol datar bertema; bingkai menonjol saat hover/tekan.
fn flat_button(
    background: Color,
    foreground: Color,
    border: Color,
    hover_border: Color,
    radius: f32,
) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    let context = render_context();
    move |_theme, status| {
        let (background, border, border_width) = match status {
            button::Status::Hovered | button::Status::Pressed => (background, hover_border, 1.5),
            button::Status::Disabled => (background, border, 1.0),
            button::Status::Active => (background, border, 1.0),
        };
        let state = match status {
            button::Status::Hovered => ComponentState::Hover,
            button::Status::Pressed => ComponentState::Pressed,
            button::Status::Disabled => ComponentState::Disabled,
            button::Status::Active => ComponentState::Enabled,
        };
        button::Style {
            background: Some(Background::Color(iced_color(background))),
            text_color: iced_color(context_text_color_for(context, foreground, state)),
            border: Border {
                color: iced_color(border),
                width: border_width,
                radius: radius.into(),
            },
            shadow: Shadow::default(),
            snap: false,
        }
    }
}

/// Gaya tombol transparan bertema: hover/pressed memberi latar
/// sorot tema, teks mengikuti foreground tema + konteks Styled
/// (bukan putih keras yang salah di tema terang).
fn ghost_style(theme: &Theme) -> impl Fn(&iced::Theme, button::Status) -> button::Style {
    let theme = theme.clone();
    let context = render_context();
    move |_theme, status| {
        let state = match status {
            button::Status::Hovered => ComponentState::Hover,
            button::Status::Pressed => ComponentState::Pressed,
            button::Status::Disabled => ComponentState::Disabled,
            button::Status::Active => ComponentState::Enabled,
        };
        button::Style {
            background: match status {
                button::Status::Hovered | button::Status::Pressed => {
                    Some(Background::Color(iced_color(hover(&theme))))
                }
                _ => None,
            },
            text_color: iced_color(context_text_color_for(context, theme.foreground, state)),
            border: Border::default(),
            shadow: Shadow::default(),
            snap: false,
        }
    }
}

/// Diameter avatar untuk ukuran komponen tertentu.
fn avatar_diameter(size: Size) -> f32 {
    match size {
        Size::Small => 24.0,
        Size::Medium => 32.0,
        Size::Large => 40.0,
    }
}

/// Lingkaran berlabel (inisial avatar / chip luapan) di tengah kotak tetap.
fn circle_label<'a>(
    label: String,
    diameter: f32,
    font_size: f32,
    background: Color,
    foreground: Color,
    border: Color,
    border_width: f32,
) -> Element<'a, ComponentEvent> {
    container(themed_text(label, font_size, foreground))
        .width(Length::Fixed(diameter))
        .height(Length::Fixed(diameter))
        .center_x(Length::Fixed(diameter))
        .center_y(Length::Fixed(diameter))
        .style(move |_theme| {
            flat_container(background, foreground, border, border_width, diameter / 2.0)
        })
        .into()
}

/// Chip kecil berlabel, mis. status alat atau "terindeks".
fn chip<'a>(
    label: String,
    font_size: f32,
    background: Color,
    foreground: Color,
    border: Color,
) -> Element<'a, ComponentEvent> {
    container(themed_text(label, font_size, foreground))
        .padding([2.0, 8.0])
        .style(move |_theme| flat_container(background, foreground, border, 1.0, 999.0))
        .into()
}

impl ParticipantAvatar {
    /// Gambar peserta lama: avatar 38 aksen berinisial gelap, cincin
    /// padding 2 (aksen saat berbicara, panel selain itu), titik
    /// kehadiran 12px di kanan bawah, nama tebal 13px dan
    /// "{status} · klik ubah status" redup 11.5px. Klik melaporkan
    /// `Pressed(name)`.
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        let ring = if self.ring_visible() {
            theme.accent
        } else {
            theme.current_line
        };
        let dot_color = self.status_tone().color(theme);
        let panel = theme.current_line;
        let avatar = Avatar::initials_element(self.initials(), theme, 38.0, theme.accent);
        let framed = container(stack![
            avatar,
            container(
                container(Space::new().width(12.0).height(12.0))
                    .width(12.0)
                    .height(12.0)
                    .style(move |_theme| flat_container(dot_color, dot_color, panel, 1.0, 999.0,)),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(iced::alignment::Horizontal::Right)
            .align_y(iced::alignment::Vertical::Bottom),
        ])
        .padding(2.0)
        .style(move |_theme| flat_container(panel.with_alpha(0), panel, ring, 1.0, 999.0));
        button(
            row(vec![
                framed.into(),
                column(vec![
                    bold_text(self.name.clone(), 13.0, theme.foreground, false),
                    themed_text(
                        format!("{} · klik ubah status", self.status.label()),
                        11.5,
                        muted(theme),
                    ),
                ])
                .spacing(8)
                .into(),
            ])
            .spacing(10)
            .align_y(Alignment::Center),
        )
        .padding(0)
        .on_press(ComponentEvent::Pressed(self.name.clone()))
        .style(ghost_style(theme))
        .into()
    }

    /// Avatar saja (tanpa nama) untuk tumpukan Facepile: diameter
    /// menurut ukuran, warna aksen/info/peringatan bergilir menurut
    /// indeks peserta bila `color_index` diberikan lewat Facepile.
    pub fn view_sized(&self, theme: &Theme, size: Size) -> Element<'_, ComponentEvent> {
        Avatar::initials_element(self.initials(), theme, avatar_diameter(size), theme.accent)
    }
}

impl Facepile {
    /// Gambar tumpukan lama: avatar 32 warna bergilir
    /// aksen/info/peringatan tumpang tindih -9px, luapan lingkaran
    /// 32 `hover` teks tebal 11px, ringkasan redup 12px di kanan.
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        if self.participants.is_empty() {
            return muted_text(self.summary(), 12.0, theme);
        }
        let mut children: Vec<Element<'_, ComponentEvent>> = self
            .visible_participants()
            .iter()
            .enumerate()
            .map(|(index, participant)| {
                let color = match index % 3 {
                    0 => theme.accent,
                    1 => theme.syntax.function,
                    _ => theme.syntax.number,
                };
                Avatar::initials_element(participant.initials(), theme, 32.0, color)
            })
            .collect();
        if let Some(overflow) = self.overflow_label() {
            children.push(circle_label(
                overflow,
                32.0,
                11.0,
                hover(theme),
                theme.foreground,
                hover(theme),
                0.0,
            ));
        }
        row(vec![
            row(children)
                .spacing(-9.0)
                .align_y(Alignment::Center)
                .into(),
            themed_text(self.summary(), 12.0, muted(theme)),
        ])
        .spacing(8)
        .align_y(Alignment::Center)
        .into()
    }
}

impl ToolCallCard {
    /// Kartu pemanggilan alat: kepala bisa ditekan untuk membuka detail
    /// ([`ComponentEvent::Pressed`] berisi nama alat), plus tombol aksi
    /// batal/ulangi saat relevan.
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        let tone_color = self.status.tone().color(theme);
        let mut header: Vec<Element<'_, ComponentEvent>> = vec![
            themed_text(
                icon_glyph(self.status.icon_name()).to_string(),
                13.0,
                tone_color,
            ),
            themed_text(self.name.clone(), 13.0, theme.foreground),
        ];
        if let Some(detail) = &self.detail {
            if !self.expanded && !detail.is_empty() {
                header.push(muted_text(detail.clone(), 12.0, theme));
            }
        }
        header.push(Space::new().width(Length::Fill).into());
        if let Some(duration) = self.duration_label() {
            header.push(muted_text(duration, 11.0, theme));
        }
        header.push(chip(
            self.status.label().to_string(),
            11.0,
            theme.background,
            tone_color,
            tone_color,
        ));
        header.push(themed_text(
            if self.expanded { "▾" } else { "▸" }.to_string(),
            13.0,
            theme.line_number,
        ));

        let mut body: Vec<Element<'_, ComponentEvent>> =
            vec![button(row(header).spacing(8.0).align_y(Alignment::Center))
                .width(Length::Fill)
                .padding([6.0, 8.0])
                .on_press(ComponentEvent::Pressed(self.name.clone()))
                .style(flat_button(
                    theme.current_line,
                    theme.foreground,
                    theme.current_line,
                    theme.accent,
                    6.0,
                ))
                .into()];

        if self.expanded {
            if let Some(detail) = &self.detail {
                if !detail.is_empty() {
                    body.push(themed_text(detail.clone(), 12.0, theme.foreground));
                }
            }
            let mut meta = format!("Status: {}", self.status.label());
            if let Some(duration) = self.duration_label() {
                meta.push_str(&format!(" · {duration}"));
            }
            body.push(muted_text(meta, 11.0, theme));
            let action = if self.status.is_active() {
                Some((
                    "Batalkan",
                    format!("tool-call-cancel:{}", self.name),
                    theme.syntax.error,
                ))
            } else if matches!(
                self.status,
                ToolCallStatus::Failed | ToolCallStatus::Cancelled
            ) {
                Some((
                    "Jalankan lagi",
                    format!("tool-call-retry:{}", self.name),
                    theme.accent,
                ))
            } else {
                None
            };
            if let Some((label, identity, accent)) = action {
                body.push(
                    button(themed_text(label.to_string(), 12.0, accent))
                        .padding([4.0, 10.0])
                        .on_press(ComponentEvent::Pressed(identity))
                        .style(flat_button(theme.background, accent, accent, accent, 6.0))
                        .into(),
                );
            }
        }

        let theme = theme.clone();
        let context = render_context();
        container(column(body).spacing(6.0))
            .width(Length::Fill)
            .padding(6.0)
            .style(move |_theme| {
                let mut style = surface_style(&theme, 8.0);
                if let Some(context) = context {
                    style.text_color = Some(iced_color(context.apply_to_color(theme.foreground)));
                }
                style
            })
            .into()
    }
}

impl AgentMessage {
    /// Gelembung pesan: pengguna rata kanan berwarna kontainer primer,
    /// agen/sistem/alat rata kiri, lengkap kartu alat dan galat aliran.
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        let (background, foreground, border) = match self.role {
            AgentRole::User => (accent_bg(theme), theme.foreground, theme.accent),
            AgentRole::Assistant => (raised(theme), theme.foreground, theme.border),
            AgentRole::System => (raised(theme), muted(theme), theme.border),
            AgentRole::Tool => (
                theme.current_line,
                theme.foreground,
                Tone::Success.color(theme),
            ),
        };
        let mut body: Vec<Element<'_, ComponentEvent>> = vec![row(vec![
            themed_text(
                icon_glyph(self.role.icon_name()).to_string(),
                12.0,
                self.role.tone().color(theme),
            ),
            muted_text(self.status_label().to_string(), 11.0, theme),
        ])
        .spacing(6.0)
        .align_y(Alignment::Center)
        .into()];
        if !self.content.trim().is_empty() {
            body.push(themed_text(self.content.clone(), 13.0, foreground));
        } else if self.streaming {
            body.push(muted_text("…".to_string(), 13.0, theme));
        }
        for card in &self.tool_calls {
            body.push(card.view(theme));
        }
        if let Some(error) = &self.error {
            body.push(themed_text(format!("✕ {error}"), 12.0, theme.syntax.error));
        }

        let bubble = container(column(body).spacing(6.0))
            .width(Length::FillPortion(4))
            .padding([8.0, 12.0])
            .style(move |_theme| flat_container(background, foreground, border, 1.0, 12.0));
        let spacer: Element<'_, ComponentEvent> = Space::new().width(Length::FillPortion(1)).into();
        if self.role.is_human() {
            row(vec![spacer, bubble.into()]).into()
        } else {
            row(vec![bubble.into(), spacer]).into()
        }
    }
}

impl AgentThread {
    /// Judul utas di atas daftar pesan yang bisa digulir.
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        let mut header: Vec<Element<'_, ComponentEvent>> = vec![themed_text(
            self.display_title().to_string(),
            15.0,
            theme.foreground,
        )];
        if self.is_busy() {
            header.push(themed_text("●".to_string(), 11.0, theme.accent));
            header.push(muted_text("Agen bekerja…".to_string(), 11.0, theme));
        }
        if self.archived {
            header.push(chip(
                "Terarsip".to_string(),
                11.0,
                theme.surface_variant,
                theme.line_number,
                theme.border,
            ));
        }
        let messages: Element<'_, ComponentEvent> = if self.messages.is_empty() {
            container(muted_text("Belum ada pesan".to_string(), 13.0, theme))
                .width(Length::Fill)
                .height(Length::Fill)
                .center_x(Length::Fill)
                .center_y(Length::Fill)
                .into()
        } else {
            scrollable(
                column(
                    self.messages
                        .iter()
                        .map(|message| message.view(theme))
                        .collect::<Vec<_>>(),
                )
                .spacing(10.0)
                .width(Length::Fill),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
        };
        column(vec![
            row(header).spacing(8.0).align_y(Alignment::Center).into(),
            messages,
        ])
        .spacing(10.0)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    }
}

impl PromptInput {
    /// Kotak prompt lama: padding 10x6, radius 8, latar background
    /// berbingkai (aksen saat fokus), teks 12px, tombol kecil "➤" di
    /// kanan. Ketikan `TextChanged("prompt-input", nilai)`, Enter dan
    /// tombol kirim `Submitted("prompt-input", nilai)`.
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        let input_theme = theme.clone();
        let context = render_context();
        let input = text_input(&self.placeholder, &self.value)
            .width(Length::Fill)
            .padding(0)
            .size(context_font_size(12.0))
            .on_input_maybe((!self.disabled).then_some(|value: String| {
                ComponentEvent::TextChanged("prompt-input".to_string(), value)
            }))
            .on_submit_maybe(
                self.can_submit().then(|| {
                    ComponentEvent::Submitted("prompt-input".to_string(), self.value.clone())
                }),
            )
            .style(move |_theme, status| {
                let border = match status {
                    text_input::Status::Focused { .. } => input_theme.accent,
                    _ => input_theme.background.with_alpha(0),
                };
                text_input::Style {
                    background: Background::Color(iced_color(input_theme.background.with_alpha(0))),
                    border: Border {
                        color: iced_color(border),
                        width: 0.0,
                        radius: 0.0.into(),
                    },
                    icon: iced_color(faint(&input_theme)),
                    placeholder: iced_color(faint(&input_theme)),
                    value: iced_color(context_text_color_for(
                        context,
                        input_theme.foreground,
                        ComponentState::Enabled,
                    )),
                    selection: iced_color(input_theme.selection),
                }
            });
        let can_submit = self.can_submit();
        let theme_send = theme.clone();
        let send_fg = if can_submit {
            theme.foreground
        } else {
            faint(theme)
        };
        let send =
            button(bold_text("➤", 11.5, send_fg, true))
                .padding([0.0, 8.0])
                .height(24.0)
                // Sama seperti Enter: prompt kosong atau nonaktif tidak dikirim.
                .on_press_maybe(can_submit.then(|| {
                    ComponentEvent::Submitted("prompt-input".to_string(), self.value.clone())
                }))
                .style(move |_theme, status| {
                    let bg = if !can_submit {
                        theme_send.current_line
                    } else {
                        match status {
                            button::Status::Hovered | button::Status::Pressed => hover(&theme_send),
                            _ => raised(&theme_send),
                        }
                    };
                    let fg = if can_submit {
                        theme_send.foreground
                    } else {
                        faint(&theme_send)
                    };
                    button::Style {
                        background: Some(Background::Color(iced_color(bg))),
                        text_color: iced_color(fg),
                        border: Border {
                            color: iced_color(if can_submit {
                                theme_send.border
                            } else {
                                theme_send.border.with_alpha(97)
                            }),
                            width: 1.0,
                            radius: 5.0.into(),
                        },
                        shadow: Shadow::default(),
                        snap: false,
                    }
                });
        let theme_box = theme.clone();
        let focused = self.focused;
        container(
            row(vec![input.into(), send.into()])
                .spacing(8)
                .align_y(Alignment::Center),
        )
        .padding([6.0, 10.0])
        .width(Length::Fill)
        .style(move |_theme| {
            let mut style = flat_container(
                theme_box.background,
                theme_box.foreground,
                if focused {
                    theme_box.accent
                } else {
                    theme_box.border
                },
                1.0,
                8.0,
            );
            if let Some(context) = context {
                style.text_color = Some(iced_color(context.apply_to_color(theme_box.foreground)));
            }
            style
        })
        .into()
    }
}

impl AgentPanel {
    /// Panel agen: kepala menampilkan judul & status dari utas aktif
    /// (fallback "Agen Nyawit" / "siap" bila kosong), daftar pesan
    /// memakai komponen [`AgentMessage`] (beserta [`ToolCallCard`])
    /// di dalam `scrollable`, dan kotak prompt di bawahnya.
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        let (title, status_label, status_tone) = match self.active_thread() {
            Some(thread) => {
                let raw_title = thread.display_title().trim();
                let title = if raw_title.is_empty() {
                    "Agen Nyawit".to_string()
                } else {
                    raw_title.to_string()
                };
                if thread.archived {
                    (title, "terarsip", theme.line_number)
                } else if thread.is_busy() {
                    (title, "bekerja", theme.syntax.number)
                } else {
                    (title, "siap", theme.accent)
                }
            }
            None => ("Agen Nyawit".to_string(), "siap", theme.accent),
        };
        let messages_content: Element<'_, ComponentEvent> = match self.active_thread() {
            Some(thread) if !thread.messages.is_empty() => scrollable(
                column(
                    thread
                        .messages
                        .iter()
                        .map(|message| message.view(theme))
                        .collect::<Vec<_>>(),
                )
                .spacing(8.0)
                .width(Length::Fill),
            )
            .width(Length::Fill)
            .height(Length::Fixed(220.0))
            .into(),
            _ => muted_text("Belum ada pesan", 11.5, theme),
        };
        let theme_box = theme.clone();
        let context = render_context();
        column(vec![
            row(vec![
                themed_text("🤖", 14.0, theme.accent),
                bold_text(title, 12.5, theme.foreground, false),
                pill(
                    status_label.to_string(),
                    status_tone,
                    theme.background.blend(status_tone, 0.28),
                ),
            ])
            .spacing(8)
            .align_y(Alignment::Center)
            .into(),
            container(messages_content)
                .padding(9.0)
                .width(Length::Fill)
                .style(move |_theme| {
                    let mut style = flat_container(
                        raised(&theme_box),
                        theme_box.foreground,
                        theme_box.border,
                        1.0,
                        8.0,
                    );
                    if let Some(context) = context {
                        style.text_color =
                            Some(iced_color(context.apply_to_color(theme_box.foreground)));
                    }
                    style
                })
                .into(),
            self.prompt.view(theme),
        ])
        .spacing(8)
        .width(Length::Fill)
        .into()
    }
}

impl KeybindingDisplay {
    /// Satu chip kbd lama berisi format utuh: padding 6x2, radius 5,
    /// latar `raised` berbingkai, mono 11px foreground.
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        let theme_box = theme.clone();
        let context = render_context();
        container(
            text(self.format())
                .size(context_font_size(11.0))
                .font(crate::fonts::mono_font(theme))
                .color(iced_color(context_text_color(theme.foreground))),
        )
        .padding([2.0, 6.0])
        .style(move |_theme| {
            let mut style = flat_container(
                raised(&theme_box),
                theme_box.foreground,
                theme_box.border,
                1.0,
                5.0,
            );
            if let Some(context) = context {
                style.text_color = Some(iced_color(context.apply_to_color(theme_box.foreground)));
            }
            style
        })
        .into()
    }
}

impl DiagnosticIndicator {
    /// Pil per tingkat keparahan ("✕ N error", "⚠ N peringatan",
    /// "ℹ N info", serta "◐ N petunjuk" bila ada/diisi) di atas latar
    /// `raised`, ringkasan redup 11.5px di bawahnya.
    ///
    /// Catatan: nilai bawaan (`DiagnosticIndicator::default()`) mulai
    /// dari `0` sampai diisi lewat [`DiagnosticIndicator::new`] atau
    /// memperbarui field `counts`.
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        let mut pill_items: Vec<Element<'_, ComponentEvent>> = vec![
            pill(
                format!(
                    "{} {} {}",
                    DiagnosticSeverity::Error.symbol(),
                    self.counts.errors,
                    DiagnosticSeverity::Error.label()
                ),
                theme.syntax.error,
                raised(theme),
            ),
            pill(
                format!(
                    "{} {} {}",
                    DiagnosticSeverity::Warning.symbol(),
                    self.counts.warnings,
                    DiagnosticSeverity::Warning.label()
                ),
                theme.syntax.number,
                raised(theme),
            ),
            pill(
                format!(
                    "{} {} {}",
                    DiagnosticSeverity::Info.symbol(),
                    self.counts.infos,
                    DiagnosticSeverity::Info.label()
                ),
                theme.syntax.function,
                raised(theme),
            ),
        ];
        if self.counts.hints > 0 {
            pill_items.push(pill(
                format!(
                    "{} {} {}",
                    DiagnosticSeverity::Hint.symbol(),
                    self.counts.hints,
                    DiagnosticSeverity::Hint.label()
                ),
                muted(theme),
                raised(theme),
            ));
        }
        let pills = row(pill_items).spacing(8).align_y(Alignment::Center);
        column(vec![
            pills.into(),
            themed_text(self.counts.summary(), 11.5, muted(theme)),
        ])
        .spacing(8)
        .into()
    }
}

impl GitStatusIndicator {
    /// Baris lama: pil huruf nada di atas `raised`, jalur redup 12px,
    /// kanan selisih aksen 11px atau "staged". Klik melaporkan
    /// `Pressed(path)`.
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        let tone_color = self.tone().color(theme);
        let right = self.diff_label().unwrap_or_else(|| {
            if self.staged {
                "staged".to_string()
            } else {
                String::new()
            }
        });
        button(
            row(vec![
                pill(self.status.letter().to_string(), tone_color, raised(theme)),
                themed_text(self.path.clone(), 12.0, muted(theme)),
                Space::new().width(Length::Fill).into(),
                themed_text(right, 11.0, theme.accent),
            ])
            .spacing(8)
            .align_y(Alignment::Center)
            .width(Length::Fill),
        )
        .padding(0)
        .width(Length::Fill)
        .on_press(ComponentEvent::Pressed(self.path.clone()))
        .style(ghost_style(theme))
        .into()
    }
}

impl GitStatusSummary {
    /// Ringkasan lama: teks pudar 11px.
    pub fn view(&self, theme: &Theme) -> Element<'_, ComponentEvent> {
        themed_text(self.summary(), 11.0, faint(theme))
    }
}

/// Potong teks sampai `max_chars` karakter, menambah elipsis bila terpotong.
fn truncate_chars(text: &str, max_chars: usize) -> String {
    if text.chars().count() <= max_chars {
        text.to_string()
    } else {
        let mut truncated: String = text.chars().take(max_chars.saturating_sub(1)).collect();
        truncated.push('…');
        truncated
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn peserta(names: &[&str]) -> Vec<ParticipantAvatar> {
        names
            .iter()
            .enumerate()
            .map(|(index, name)| ParticipantAvatar::new(*name, index))
            .collect()
    }

    #[test]
    fn participant_avatar_status_and_speaking() {
        let mut avatar = ParticipantAvatar::new("Ringga Mungo", 0);
        assert_eq!(avatar.initials(), "RM");
        assert_eq!(avatar.color, ParticipantColor::Green);
        assert_eq!(avatar.status_tone(), Tone::Success);
        assert!(!avatar.ring_visible());

        avatar.speaking = true;
        assert!(avatar.ring_visible());
        assert_eq!(
            avatar.accessibility_label(),
            "Ringga Mungo (daring, sedang berbicara)"
        );

        avatar.status = PresenceStatus::Offline;
        assert!(!avatar.ring_visible());
        assert!(!avatar.status.is_available());
        assert_eq!(PresenceStatus::Busy.tone(), Tone::Danger);
    }

    #[test]
    fn participant_color_palette_wraps() {
        assert_eq!(ParticipantColor::from_index(8), ParticipantColor::Green);
        assert_eq!(ParticipantColor::from_index(9), ParticipantColor::Teal);
        assert_eq!(ParticipantColor::Amber.label(), "kuning keemasan");
    }

    #[test]
    fn facepile_overflow() {
        let mut facepile = Facepile::new(peserta(&["A", "B", "C", "D", "E", "F", "G"]));
        assert_eq!(facepile.visible_participants().len(), 5);
        assert_eq!(facepile.overflow_count(), 2);
        assert_eq!(facepile.overflow_label().as_deref(), Some("+2"));
        assert_eq!(facepile.summary(), "7 peserta, 7 daring");

        facepile.max_visible = 10;
        assert_eq!(facepile.overflow_label(), None);

        facepile.max_visible = 0;
        assert_eq!(facepile.overflow_label().as_deref(), Some("+7"));

        assert!(facepile.remove_by_name("G"));
        assert!(!facepile.remove_by_name("Z"));
        assert_eq!(facepile.total(), 6);
        assert_eq!(Facepile::default().summary(), "Tidak ada peserta");
    }

    #[test]
    fn facepile_speaking_and_online() {
        let mut facepile = Facepile::new(peserta(&["A", "B"]));
        facepile.participants[0].speaking = true;
        facepile.participants[1].status = PresenceStatus::Away;
        assert_eq!(facepile.online_count(), 1);
        assert_eq!(facepile.speaking_participants().len(), 1);
    }

    #[test]
    fn agent_message_streaming() {
        let mut message = AgentMessage::assistant_streaming();
        assert_eq!(message.status_label(), "Menulis…");
        assert!(message.append_chunk("Halo "));
        assert!(message.append_chunk("dunia"));
        message.finish_stream();
        assert_eq!(message.content, "Halo dunia");
        assert!(!message.append_chunk("!"));
        assert_eq!(message.status_label(), "Agen");

        let mut failed = AgentMessage::assistant_streaming();
        failed.fail_stream("koneksi putus");
        assert_eq!(failed.status_label(), "Gagal");
        assert_eq!(failed.error.as_deref(), Some("koneksi putus"));
        assert!(AgentMessage::user("halo").role.is_human());
    }

    #[test]
    fn tool_call_card_lifecycle() {
        let mut card = ToolCallCard::new("baca_berkas");
        card.detail = Some("src/main.rs".into());
        assert_eq!(card.title(), "baca_berkas — src/main.rs");
        assert!(card.status.is_active());
        assert!(card.start());
        assert!(!card.start());
        assert!(card.finish(true, Some(1_250)));
        assert_eq!(card.status, ToolCallStatus::Succeeded);
        assert_eq!(card.duration_label().as_deref(), Some("1,2 dtk"));
        assert!(!card.cancel());
        assert!(!card.finish(false, None));
        assert!(card.toggle_expanded());

        let mut cancelled = ToolCallCard::new("jalankan_tes");
        assert!(cancelled.cancel());
        assert_eq!(cancelled.status.tone(), Tone::Warning);
        assert_eq!(cancelled.duration_label(), None);
    }

    #[test]
    fn prompt_input_submit_rules() {
        let mut prompt = PromptInput::new();
        assert!(!prompt.can_submit());
        assert_eq!(prompt.submit(), None);

        prompt.insert("  perbaiki bug  ");
        prompt.attachment_count = 2;
        assert!(prompt.can_submit());
        assert_eq!(prompt.submit().as_deref(), Some("perbaiki bug"));
        assert_eq!(prompt.value, "");
        assert_eq!(prompt.attachment_count, 0);

        prompt.insert("lagi");
        prompt.submitting = true;
        assert!(!prompt.can_submit());
        assert_eq!(prompt.submit_label(), "Mengirim…");
        prompt.submitting = false;
        prompt.disabled = true;
        assert_eq!(prompt.backspace(), None);
        assert_eq!(prompt.line_count(), 1);
    }

    #[test]
    fn agent_panel_threads_and_submit() {
        let mut panel = AgentPanel::new();
        panel.prompt.insert("jelaskan rope ini");
        assert_eq!(panel.submit_prompt().as_deref(), Some("jelaskan rope ini"));
        assert_eq!(panel.threads.len(), 1);
        assert_eq!(
            panel.active_thread().unwrap().display_title(),
            "jelaskan rope ini"
        );
        assert_eq!(panel.active_thread().unwrap().messages.len(), 1);

        let index = panel.add_thread(AgentThread::new("t2", ""));
        assert_eq!(panel.active, Some(index));
        assert_eq!(
            panel.active_thread().unwrap().display_title(),
            "Percakapan baru"
        );
        assert!(panel.select_by_id("thread-1"));
        assert!(!panel.select_by_id("tidak-ada"));
        assert!(!panel.select(99));

        panel.threads[1].archived = true;
        assert_eq!(panel.visible_threads().len(), 1);

        assert!(panel.remove_thread(0));
        assert_eq!(panel.active, Some(0));
        assert!(panel.remove_thread(0));
        assert_eq!(panel.active, None);
        assert!(!panel.is_busy());
    }

    #[test]
    fn agent_thread_busy_and_preview() {
        let mut thread = AgentThread::new("t1", "Judul");
        thread.add_message(AgentMessage::user("pertanyaan"));
        let mut streaming = AgentMessage::assistant_streaming();
        streaming.append_chunk("jawaban sebagian");
        thread.add_message(streaming);
        assert!(thread.is_busy());
        assert_eq!(thread.preview().as_deref(), Some("jawaban sebagian"));
        thread.messages[1].finish_stream();
        assert!(!thread.is_busy());
    }

    #[test]
    fn keybinding_mac_symbols() {
        let binding = KeybindingDisplay::parse("cmd+shift+p", Platform::MacOs).unwrap();
        assert_eq!(binding.format(), "⇧⌘P");
        assert_eq!(binding.accessibility_label(), "Shift Command P");
        assert!(!binding.is_chord_sequence());

        let save = KeybindingDisplay::single([Modifier::Meta], "s", Platform::MacOs);
        assert_eq!(save.format(), "⌘S");
        assert_eq!(
            KeybindingDisplay::parse("alt+enter", Platform::MacOs)
                .unwrap()
                .format(),
            "⌥⏎"
        );
    }

    #[test]
    fn keybinding_windows_and_chords() {
        let binding = KeybindingDisplay::parse("ctrl+shift+p", Platform::Windows).unwrap();
        assert_eq!(binding.format(), "Ctrl+Shift+P");

        let chord = KeybindingDisplay::parse("ctrl-k ctrl-s", Platform::Windows).unwrap();
        assert!(chord.is_chord_sequence());
        assert_eq!(chord.format(), "Ctrl+K Ctrl+S");
        assert_eq!(chord.accessibility_label(), "Ctrl K, lalu Ctrl S");

        let linux = KeybindingDisplay::parse("super+tab", Platform::Linux).unwrap();
        assert_eq!(linux.format(), "Super+Tab");
    }

    #[test]
    fn keybinding_parse_rejects_garbage() {
        assert_eq!(KeybindingDisplay::parse("", Platform::Windows), None);
        assert_eq!(
            KeybindingDisplay::parse("ctrl+shift", Platform::Windows),
            None
        );
        assert_eq!(
            KeybindingDisplay::parse("ctrl+a+b", Platform::Windows),
            None
        );
        let dedup = KeyChord::new([Modifier::Shift, Modifier::Control, Modifier::Shift], "f5");
        assert_eq!(dedup.modifiers, vec![Modifier::Control, Modifier::Shift]);
        assert_eq!(dedup.format(Platform::Windows), "Ctrl+Shift+F5");
    }

    #[test]
    fn diagnostic_counts_summary() {
        let counts = DiagnosticCounts::from_severities([
            DiagnosticSeverity::Error,
            DiagnosticSeverity::Error,
            DiagnosticSeverity::Warning,
            DiagnosticSeverity::Hint,
        ]);
        assert_eq!(counts.total(), 4);
        assert_eq!(counts.highest(), Some(DiagnosticSeverity::Error));
        assert_eq!(counts.tone(), Tone::Danger);
        assert_eq!(counts.icon_name(), "circle-x");
        assert_eq!(counts.summary(), "2 error, 1 peringatan, 1 petunjuk");
        assert_eq!(counts.compact_label(), "✕ 2  ⚠ 1  ◐ 1");

        let clean = DiagnosticCounts::new();
        assert!(clean.is_clean());
        assert_eq!(clean.tone(), Tone::Success);
        assert_eq!(clean.summary(), "Tidak ada masalah");
        assert_eq!(clean.compact_label(), "✓");

        let mut merged = clean;
        merged.merge(counts);
        assert_eq!(merged.errors, 2);
        assert!(DiagnosticSeverity::Error > DiagnosticSeverity::Warning);
    }

    #[test]
    fn git_status_indicator_labels() {
        let mut indicator = GitStatusIndicator::new("src/main.rs", GitFileStatus::Modified);
        indicator.staged = true;
        indicator.additions = 12;
        indicator.deletions = 3;
        assert_eq!(indicator.file_name(), "main.rs");
        assert_eq!(indicator.label(), "M src/main.rs (terindeks)");
        assert_eq!(indicator.diff_label().as_deref(), Some("+12 −3"));
        assert_eq!(indicator.tone(), Tone::Warning);
        assert_eq!(GitFileStatus::Conflicted.letter(), 'C');
        assert!(GitFileStatus::Conflicted.needs_attention());
        assert!(!GitFileStatus::Ignored.is_change());
    }

    #[test]
    fn git_status_summary_aggregate() {
        let indicators = vec![
            GitStatusIndicator::new("a.rs", GitFileStatus::Modified),
            GitStatusIndicator::new("b.rs", GitFileStatus::Modified),
            GitStatusIndicator::new("c.rs", GitFileStatus::Added),
            GitStatusIndicator::new("d.rs", GitFileStatus::Conflicted),
            GitStatusIndicator::new("target/", GitFileStatus::Ignored),
            GitStatusIndicator::new("e.rs", GitFileStatus::Clean),
        ];
        let summary = GitStatusSummary::from_indicators(&indicators);
        assert_eq!(summary.changed_total(), 4);
        assert!(summary.has_conflicts());
        assert_eq!(summary.highest_priority(), Some(GitFileStatus::Conflicted));
        assert_eq!(summary.tone(), Tone::Danger);
        assert_eq!(summary.summary(), "1 konflik, 2 diubah, 1 ditambah");

        let clean = GitStatusSummary::from_statuses([GitFileStatus::Ignored]);
        assert!(clean.is_clean());
        assert_eq!(clean.summary(), "Bersih");
        assert_eq!(clean.tone(), Tone::Success);
    }

    #[test]
    fn tool_call_card_captures_render_context_and_agent_panel_renders() {
        use crate::style::{with_render_context, RenderStyleContext, StyleOverride};
        let theme = Theme::hutan_malam();
        let mut card = ToolCallCard::new("baca_berkas");
        card.detail = Some("src/lib.rs".to_string());
        let mut override_style = StyleOverride::default();
        override_style.colors.enabled.foreground = Some(Color::rgb(0xFF, 0x00, 0xAA));
        let context = RenderStyleContext::from_override(&override_style, &theme, None);
        with_render_context(context, || {
            let _ = card.view(&theme);
        });
        assert_eq!(
            context.apply_to_color(theme.foreground),
            Color::rgb(0xFF, 0x00, 0xAA)
        );

        let mut thread = AgentThread::new("t-1", "Refactor");
        let mut assistant = AgentMessage::new(AgentRole::Assistant, "Memeriksa");
        assistant.tool_calls.push(card);
        thread.add_message(AgentMessage::new(AgentRole::User, "Halo"));
        thread.add_message(assistant);
        let mut panel = AgentPanel::new();
        panel.add_thread(thread);
        let _ = panel.view(&theme);

        let indicator = DiagnosticIndicator::new(DiagnosticCounts::from_severities([
            DiagnosticSeverity::Error,
            DiagnosticSeverity::Hint,
        ]));
        let _ = indicator.view(&theme);
        assert_eq!(indicator.counts.errors, 1);
        assert_eq!(indicator.counts.hints, 1);
    }
}
