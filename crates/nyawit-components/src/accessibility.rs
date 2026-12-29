//! Keterangan aksesibel ([`Accessible`]) untuk seluruh komponen
//! katalog yang belum memilikinya di modul asalnya.
//!
//! Setiap komponen katalog 76 + permukaan editor pendamping
//! (EditorChrome, StickyScroll, EditorStatusBar, Image, PromptInput,
//! ToolCallCard, AgentMessage, AgentThread, GitStatusSummary,
//! DiagnosticSummary, SnackbarHost) kini bisa menjelaskan dirinya:
//! label yang dibacakan, peran, nilai saat ini, dan keadaan
//! terbuka/terpilih/nonaktifnya. Karena iced 0.14 belum punya API
//! semantics/screen reader, ini kontrak datanya: aplikasi bisa
//! menampilkannya, mengujinya, atau meneruskannya ke jembatan
//! aksesibilitas platform bila ada. Lihat [`crate::extra::Semantics`].

use crate::collab::{
    AgentMessage, AgentPanel, AgentThread, DiagnosticIndicator, Facepile, GitStatusIndicator,
    GitStatusSummary, KeybindingDisplay, ParticipantAvatar, PromptInput, ToolCallCard,
};
use crate::editor_advanced::{
    CompletionPopup, DiagnosticSummary, EditorChrome, EditorStatusBar, FindReplaceBar, Gutter,
    HoverPopup, InlineDiagnostics, Minimap, StickyScroll,
};
use crate::extra::{Accessible, AccessibleRole, Semantics};
use crate::general::{
    Accordion, Breadcrumb, Image, ImageState, MarkdownPreview, Pagination, ProgressBar, Spinner,
    Splitter, Thumbnail,
};
use crate::git_graph::GitLogGraph;
use crate::material3::{
    Badge, BottomAppBar, BottomSheet, Card, Carousel, DatePicker, Dialog, ExtendedFab, Fab,
    NavigationBar, NavigationDrawer, NavigationRail, ProgressIndicator, SearchBar, SearchView,
    Snackbar, SnackbarHost, TimePicker, TopAppBar,
};
use crate::{
    Avatar, Banner, Callout, Chip, Divider, Icon, Label, Modal, Notification, Popover, Scrollbar,
    Tab, Tooltip, TreeNode,
};

fn percent_text(value: f32) -> String {
    let value = if value.is_finite() {
        value.clamp(0.0, 1.0)
    } else {
        0.0
    };
    format!("{} persen", (value * 100.0).round())
}

fn label_or(label: &str, fallback: &str) -> String {
    if label.trim().is_empty() {
        fallback.to_string()
    } else {
        label.to_string()
    }
}

// ---------------------------------------------------------------------------
// Dasar
// ---------------------------------------------------------------------------

impl Accessible for Label {
    fn semantics(&self) -> Semantics {
        Semantics::new(AccessibleRole::Text, label_or(&self.text, "Label"))
    }
}

impl Accessible for Icon {
    fn semantics(&self) -> Semantics {
        Semantics::new(AccessibleRole::Image, label_or(&self.name, "Ikon"))
    }
}

impl Accessible for Divider {
    fn semantics(&self) -> Semantics {
        Semantics::new(
            AccessibleRole::Separator,
            if self.vertical {
                "Pemisah tegak"
            } else {
                "Pemisah mendatar"
            },
        )
    }
}

impl Accessible for Avatar {
    fn semantics(&self) -> Semantics {
        Semantics::new(AccessibleRole::Image, label_or(&self.name, "Avatar"))
            .with_value(self.initials())
    }
}

impl Accessible for Chip {
    fn semantics(&self) -> Semantics {
        let mut semantics = Semantics::new(AccessibleRole::Button, label_or(&self.label, "Chip"));
        if self.removable {
            semantics = semantics.with_hint("dapat dihapus");
        }
        semantics
    }
}

impl Accessible for Tooltip {
    fn semantics(&self) -> Semantics {
        Semantics::new(AccessibleRole::Text, label_or(&self.text, "Tooltip"))
    }
}

impl Accessible for Tab {
    fn semantics(&self) -> Semantics {
        let mut semantics = Semantics::new(AccessibleRole::Tab, label_or(&self.title, "Tab"));
        if self.dirty {
            semantics = semantics.with_value("belum tersimpan".to_string());
        }
        if self.closable {
            semantics = semantics.with_hint("dapat ditutup");
        }
        semantics
    }
}

impl Accessible for TreeNode {
    fn semantics(&self) -> Semantics {
        Semantics::new(AccessibleRole::Tree, label_or(&self.label, "TreeView"))
            .with_value(format!("{} baris terlihat", self.visible_count()))
            .with_expanded(self.expanded)
            .with_hint("panah kanan membuka, panah kiri menutup, Enter membalik")
    }
}

impl Accessible for Scrollbar {
    fn semantics(&self) -> Semantics {
        Semantics::new(AccessibleRole::ScrollBar, "Scrollbar")
            .with_value(percent_text(self.position))
            .with_disabled(!self.visible || !self.is_scrollable())
            .with_hint("panah dan PageUp/PageDown menggulir")
    }
}

// ---------------------------------------------------------------------------
// Overlay & pemberitahuan
// ---------------------------------------------------------------------------

impl Accessible for Popover {
    fn semantics(&self) -> Semantics {
        Semantics::new(
            AccessibleRole::Dialog,
            self.title
                .as_deref()
                .map(|title| label_or(title, "Popover"))
                .unwrap_or_else(|| "Popover".to_string()),
        )
        .with_value(self.body.clone())
        .with_expanded(self.open)
        .with_hint("Escape menutup")
    }
}

impl Accessible for Modal {
    fn semantics(&self) -> Semantics {
        Semantics::new(AccessibleRole::Dialog, label_or(&self.title, "Modal"))
            .with_value(self.body.clone())
            .with_expanded(self.open)
            .with_hint(if self.dismissible {
                "Escape membatalkan"
            } else {
                "wajib memilih aksi"
            })
    }
}

impl Accessible for Notification {
    fn semantics(&self) -> Semantics {
        Semantics::new(AccessibleRole::Alert, label_or(&self.title, "Notification"))
            .with_value(self.body.clone())
    }
}

impl Accessible for Banner {
    fn semantics(&self) -> Semantics {
        let mut semantics =
            Semantics::new(AccessibleRole::Alert, label_or(&self.message, "Banner"))
                .with_expanded(!self.dismissed);
        if self.dismissible && !self.dismissed {
            semantics = semantics.with_hint("Escape menutup");
        }
        semantics
    }
}

impl Accessible for Callout {
    fn semantics(&self) -> Semantics {
        Semantics::new(
            AccessibleRole::Alert,
            self.title
                .as_deref()
                .map(|title| label_or(title, "Callout"))
                .unwrap_or_else(|| "Callout".to_string()),
        )
        .with_value(self.body.clone())
    }
}

// ---------------------------------------------------------------------------
// Data, masukan, navigasi umum
// ---------------------------------------------------------------------------

impl Accessible for ProgressBar {
    fn semantics(&self) -> Semantics {
        let label = self
            .label
            .as_deref()
            .map(|label| label_or(label, "ProgressBar"))
            .unwrap_or_else(|| "ProgressBar".to_string());
        let value = if self.indeterminate {
            "tak tentu".to_string()
        } else {
            self.percent_text()
        };
        Semantics::new(AccessibleRole::ProgressBar, label)
            .with_value(value)
            .with_disabled(self.disabled)
    }
}

impl Accessible for Spinner {
    fn semantics(&self) -> Semantics {
        let label = self
            .label
            .as_deref()
            .map(|label| label_or(label, "Spinner"))
            .unwrap_or_else(|| "Spinner".to_string());
        Semantics::new(AccessibleRole::ProgressBar, label)
            .with_value(if self.running { "berputar" } else { "berhenti" }.to_string())
    }
}

impl Accessible for Breadcrumb {
    fn semantics(&self) -> Semantics {
        Semantics::new(AccessibleRole::Navigation, "Breadcrumb")
            .with_value(self.path_text())
            .with_hint("panah kiri/kanan berpindah, Enter membuka")
    }
}

impl Accessible for Pagination {
    fn semantics(&self) -> Semantics {
        Semantics::new(AccessibleRole::Navigation, "Pagination")
            .with_value(format!(
                "halaman {} dari {}",
                if self.total_pages == 0 {
                    0
                } else {
                    self.page.min(self.total_pages - 1) + 1
                },
                self.total_pages
            ))
            .with_disabled(self.disabled)
            .with_hint("panah kiri/kanan berpindah halaman")
    }
}

impl Accessible for Accordion {
    fn semantics(&self) -> Semantics {
        let terbuka = self.expanded_indices().len();
        Semantics::new(AccessibleRole::Group, "Accordion")
            .with_value(format!("{terbuka} dari {} terbuka", self.items.len()))
            .with_expanded(terbuka > 0)
            .with_hint("panah atas/bawah berpindah, Enter membuka atau menutup")
    }
}

impl Accessible for Splitter {
    fn semantics(&self) -> Semantics {
        Semantics::new(AccessibleRole::Separator, "Splitter")
            .with_value(percent_text(self.ratio))
            .with_disabled(self.disabled)
            .with_hint("panah menggeser pembagi")
    }
}

impl Accessible for Image {
    fn semantics(&self) -> Semantics {
        let state = match self.state {
            ImageState::Loading => "memuat",
            ImageState::Loaded => "termuat",
            ImageState::Failed => "gagal dimuat",
        };
        Semantics::new(AccessibleRole::Image, label_or(&self.alt, "Gambar"))
            .with_value(state.to_string())
    }
}

impl Accessible for Thumbnail {
    fn semantics(&self) -> Semantics {
        Semantics::new(
            AccessibleRole::Button,
            label_or(&self.image.alt, "Thumbnail"),
        )
        .with_selected(self.selected)
        .with_disabled(self.disabled)
        .with_hint("Enter memilih")
    }
}

impl Accessible for MarkdownPreview {
    fn semantics(&self) -> Semantics {
        let headings = self.headings();
        let value = headings
            .first()
            .map(|(_, title)| title.clone())
            .unwrap_or_else(|| format!("{} kata", self.word_count()));
        Semantics::new(AccessibleRole::Article, "MarkdownPreview").with_value(value)
    }
}

// ---------------------------------------------------------------------------
// Kolaborasi & agen
// ---------------------------------------------------------------------------

impl Accessible for Facepile {
    fn semantics(&self) -> Semantics {
        Semantics::new(AccessibleRole::Group, "Facepile").with_value(self.summary())
    }
}

impl Accessible for ParticipantAvatar {
    fn semantics(&self) -> Semantics {
        Semantics::new(AccessibleRole::Image, self.accessibility_label())
            .with_selected(self.speaking)
    }
}

impl Accessible for AgentPanel {
    fn semantics(&self) -> Semantics {
        let value = self
            .active_thread()
            .map(|thread| thread.display_title().to_string())
            .unwrap_or_else(|| "tidak ada utas".to_string());
        Semantics::new(AccessibleRole::Group, "AgentPanel")
            .with_value(value)
            .with_hint("panah kiri/kanan berpindah utas")
    }
}

impl Accessible for AgentThread {
    fn semantics(&self) -> Semantics {
        Semantics::new(
            AccessibleRole::Article,
            label_or(self.display_title(), "AgentThread"),
        )
        .with_value(format!("{} pesan", self.messages.len()))
        .with_expanded(!self.archived)
    }
}

impl Accessible for AgentMessage {
    fn semantics(&self) -> Semantics {
        let mut semantics = Semantics::new(AccessibleRole::Article, self.status_label())
            .with_value(self.content.clone());
        if let Some(error) = &self.error {
            semantics = semantics.with_hint(format!("galat: {error}"));
        }
        semantics
    }
}

impl Accessible for PromptInput {
    fn semantics(&self) -> Semantics {
        Semantics::new(
            AccessibleRole::TextField,
            label_or(&self.placeholder, "PromptInput"),
        )
        .with_value(self.value.clone())
        .with_disabled(self.disabled || self.submitting)
        .with_hint(if self.can_submit() {
            "Enter mengirim"
        } else {
            "tulis prompt untuk mengirim"
        })
    }
}

impl Accessible for ToolCallCard {
    fn semantics(&self) -> Semantics {
        Semantics::new(AccessibleRole::Group, label_or(&self.name, "ToolCallCard"))
            .with_value(self.title())
            .with_expanded(self.expanded)
            .with_hint("Enter membuka atau menutup rincian")
    }
}

impl Accessible for KeybindingDisplay {
    fn semantics(&self) -> Semantics {
        Semantics::new(AccessibleRole::Text, self.accessibility_label()).with_value(self.format())
    }
}

impl Accessible for DiagnosticIndicator {
    fn semantics(&self) -> Semantics {
        Semantics::new(AccessibleRole::Status, "DiagnosticIndicator")
            .with_value(self.counts.summary())
    }
}

impl Accessible for GitStatusIndicator {
    fn semantics(&self) -> Semantics {
        Semantics::new(AccessibleRole::Status, self.file_name()).with_value(self.label())
    }
}

impl Accessible for GitStatusSummary {
    fn semantics(&self) -> Semantics {
        Semantics::new(AccessibleRole::Status, "GitStatusSummary").with_value(self.summary())
    }
}

impl Accessible for GitLogGraph {
    fn semantics(&self) -> Semantics {
        Semantics::new(AccessibleRole::Article, "GitLogGraph").with_value(format!(
            "{} commit, {} jalur",
            self.rows.len(),
            self.lanes()
        ))
    }
}

// ---------------------------------------------------------------------------
// Editor
// ---------------------------------------------------------------------------

impl Accessible for Gutter {
    fn semantics(&self) -> Semantics {
        Semantics::new(AccessibleRole::Group, "Gutter")
            .with_value(format!(
                "baris {} dari {}",
                self.current_line.map_or(0, |line| line.saturating_add(1)),
                self.total_lines
            ))
            .with_hint("panah atas/bawah berpindah baris")
    }
}

impl Accessible for Minimap {
    fn semantics(&self) -> Semantics {
        let (start, end) = self.viewport_fraction();
        Semantics::new(AccessibleRole::ScrollBar, "Minimap")
            .with_value(format!(
                "viewport {} sampai {} persen dari {} baris",
                (start * 100.0).round(),
                (end * 100.0).round(),
                self.total_lines
            ))
            .with_hint("panah atas/bawah menggulir viewport")
    }
}

impl Accessible for InlineDiagnostics {
    fn semantics(&self) -> Semantics {
        let summary = self.summary();
        Semantics::new(AccessibleRole::Status, "InlineDiagnostics").with_value(format!(
            "{} galat, {} peringatan, {} info, {} petunjuk",
            summary.errors, summary.warnings, summary.infos, summary.hints
        ))
    }
}

impl Accessible for DiagnosticSummary {
    fn semantics(&self) -> Semantics {
        Semantics::new(AccessibleRole::Status, "DiagnosticSummary").with_value(format!(
            "{} galat, {} peringatan, {} info, {} petunjuk",
            self.errors, self.warnings, self.infos, self.hints
        ))
    }
}

impl Accessible for CompletionPopup {
    fn semantics(&self) -> Semantics {
        let value = self
            .selected_item()
            .map(|item| item.label.clone())
            .unwrap_or_else(|| "tidak ada saran".to_string());
        Semantics::new(AccessibleRole::ListBox, "CompletionPopup")
            .with_value(value)
            .with_expanded(self.is_open())
            .with_hint("panah atas/bawah memilih, Enter menerima, Escape menutup")
    }
}

impl Accessible for HoverPopup {
    fn semantics(&self) -> Semantics {
        Semantics::new(
            AccessibleRole::Dialog,
            self.title
                .as_deref()
                .map(|title| label_or(title, "HoverPopup"))
                .unwrap_or_else(|| "HoverPopup".to_string()),
        )
        .with_value(self.body.clone())
        .with_expanded(self.is_open())
        .with_hint("Escape menutup")
    }
}

impl Accessible for FindReplaceBar {
    fn semantics(&self) -> Semantics {
        let mut semantics = Semantics::new(AccessibleRole::Search, "FindReplaceBar")
            .with_value(self.counter_label())
            .with_expanded(self.is_open())
            .with_hint("Enter ke temuan berikutnya, Escape menutup");
        if let Some(error) = &self.last_error {
            semantics = semantics.with_hint(format!("galat: {error}"));
        }
        semantics
    }
}

impl Accessible for StickyScroll {
    fn semantics(&self) -> Semantics {
        let value = self
            .headers
            .last()
            .map(|header| header.label.clone())
            .unwrap_or_else(|| "tidak ada kepala menempel".to_string());
        Semantics::new(AccessibleRole::Navigation, "StickyScroll").with_value(value)
    }
}

impl Accessible for EditorStatusBar {
    fn semantics(&self) -> Semantics {
        Semantics::new(AccessibleRole::Status, "EditorStatusBar").with_value(format!(
            "{}, {}",
            self.position_label(),
            self.language
        ))
    }
}

impl Accessible for EditorChrome {
    fn semantics(&self) -> Semantics {
        let tab = self
            .tabs
            .active_tab()
            .map(|tab| tab.title.clone())
            .unwrap_or_else(|| "tidak ada tab".to_string());
        Semantics::new(AccessibleRole::Group, "EditorChrome")
            .with_value(format!("{tab}, {}", self.status.position_label()))
            .with_expanded(self.find.is_open())
            .with_hint("Escape menutup bilah cari")
    }
}

// ---------------------------------------------------------------------------
// Material 3
// ---------------------------------------------------------------------------

impl Accessible for Badge {
    fn semantics(&self) -> Semantics {
        Semantics::new(AccessibleRole::Status, "Badge").with_value(
            self.label()
                .unwrap_or_else(|| "ada pemberitahuan".to_string()),
        )
    }
}

impl Accessible for Fab {
    fn semantics(&self) -> Semantics {
        Semantics::new(
            AccessibleRole::Button,
            self.tooltip
                .as_deref()
                .map(|tooltip| label_or(tooltip, "Fab"))
                .unwrap_or_else(|| label_or(&self.icon, "Fab")),
        )
        .with_disabled(self.disabled)
        .with_hint("Enter untuk menekan")
    }
}

impl Accessible for ExtendedFab {
    fn semantics(&self) -> Semantics {
        Semantics::new(AccessibleRole::Button, label_or(&self.label, "ExtendedFab"))
            .with_expanded(self.expanded)
            .with_disabled(self.disabled)
            .with_hint("Enter membentangkan atau menciutkan")
    }
}

impl Accessible for Card {
    fn semantics(&self) -> Semantics {
        Semantics::new(AccessibleRole::Button, label_or(&self.title, "Card"))
            .with_value(self.body.clone())
            .with_selected(self.selected)
            .with_disabled(self.disabled)
            .with_hint("Enter untuk membuka")
    }
}

macro_rules! nav_accessible {
    ($type:ty, $label:literal) => {
        impl Accessible for $type {
            fn semantics(&self) -> Semantics {
                let value = self
                    .selected_item()
                    .map(|item| item.label.clone())
                    .unwrap_or_else(|| "tidak ada tujuan".to_string());
                Semantics::new(AccessibleRole::Navigation, $label)
                    .with_value(value)
                    .with_hint("panah berpindah tujuan")
            }
        }
    };
}

nav_accessible!(NavigationBar, "NavigationBar");
nav_accessible!(NavigationRail, "NavigationRail");

impl Accessible for NavigationDrawer {
    fn semantics(&self) -> Semantics {
        let value = self
            .items
            .get(self.selected)
            .map(|item| item.label.clone())
            .unwrap_or_else(|| "tidak ada tujuan".to_string());
        Semantics::new(
            AccessibleRole::Navigation,
            self.title
                .as_deref()
                .map(|title| label_or(title, "NavigationDrawer"))
                .unwrap_or_else(|| "NavigationDrawer".to_string()),
        )
        .with_value(value)
        .with_expanded(self.open)
        .with_hint("panah atas/bawah berpindah, Escape menutup")
    }
}

impl Accessible for TopAppBar {
    fn semantics(&self) -> Semantics {
        Semantics::new(AccessibleRole::Toolbar, label_or(&self.title, "TopAppBar"))
            .with_value(format!("{} aksi", self.actions.len()))
    }
}

impl Accessible for BottomAppBar {
    fn semantics(&self) -> Semantics {
        Semantics::new(AccessibleRole::Toolbar, "BottomAppBar")
            .with_value(format!("{} aksi", self.actions.len()))
    }
}

impl Accessible for SearchBar {
    fn semantics(&self) -> Semantics {
        Semantics::new(
            AccessibleRole::Search,
            label_or(&self.placeholder, "SearchBar"),
        )
        .with_value(self.query.clone())
        .with_disabled(self.disabled)
        .with_hint("Escape mengosongkan pencarian")
    }
}

impl Accessible for SearchView {
    fn semantics(&self) -> Semantics {
        Semantics::new(AccessibleRole::Search, "SearchView")
            .with_value(format!("{} saran", self.filtered().len()))
            .with_expanded(self.active)
            .with_disabled(self.bar.disabled)
            .with_hint("Escape menutup pencarian")
    }
}

impl Accessible for Dialog {
    fn semantics(&self) -> Semantics {
        Semantics::new(AccessibleRole::Dialog, label_or(&self.title, "Dialog"))
            .with_value(self.body.clone())
            .with_expanded(self.open)
            .with_hint("Enter mengonfirmasi, Escape membatalkan")
    }
}

impl Accessible for BottomSheet {
    fn semantics(&self) -> Semantics {
        Semantics::new(
            AccessibleRole::Dialog,
            self.title
                .as_deref()
                .map(|title| label_or(title, "BottomSheet"))
                .unwrap_or_else(|| "BottomSheet".to_string()),
        )
        .with_value(format!("{} terbuka", percent_text(self.expanded_fraction)))
        .with_expanded(self.open)
        .with_hint("panah atas/bawah mengatur tinggi, Escape menutup")
    }
}

impl Accessible for Snackbar {
    fn semantics(&self) -> Semantics {
        let mut semantics =
            Semantics::new(AccessibleRole::Alert, label_or(&self.message, "Snackbar"))
                .with_expanded(self.visible);
        if self.visible {
            semantics = semantics.with_hint("Escape menutup");
        }
        semantics
    }
}

impl Accessible for SnackbarHost {
    fn semantics(&self) -> Semantics {
        let value = self
            .current
            .as_ref()
            .map(|snackbar| snackbar.message.clone())
            .unwrap_or_else(|| "tidak ada snackbar".to_string());
        Semantics::new(AccessibleRole::Alert, "SnackbarHost")
            .with_value(value)
            .with_expanded(self.current.is_some())
    }
}

impl Accessible for DatePicker {
    fn semantics(&self) -> Semantics {
        Semantics::new(AccessibleRole::Group, "DatePicker")
            .with_value(
                self.selected_text()
                    .unwrap_or_else(|| "belum dipilih".to_string()),
            )
            .with_hint("panah berpindah hari, PageUp/PageDown berpindah bulan")
    }
}

impl Accessible for TimePicker {
    fn semantics(&self) -> Semantics {
        Semantics::new(AccessibleRole::Group, "TimePicker")
            .with_value(self.text())
            .with_hint("panah atas/bawah jam, panah kiri/kanan menit")
    }
}

impl Accessible for Carousel {
    fn semantics(&self) -> Semantics {
        let value = if self.items.is_empty() {
            "kosong".to_string()
        } else {
            let index = self.index.min(self.items.len() - 1);
            let title = &self.items[index].title;
            format!(
                "{title}, {} dari {}",
                index.saturating_add(1),
                self.items.len()
            )
        };
        Semantics::new(AccessibleRole::Group, "Carousel")
            .with_value(value)
            .with_hint("panah kiri/kanan berpindah")
    }
}

impl Accessible for ProgressIndicator {
    fn semantics(&self) -> Semantics {
        let value = match self.value {
            Some(fraction) => percent_text(fraction),
            None => "tak tentu".to_string(),
        };
        Semantics::new(AccessibleRole::ProgressBar, "ProgressIndicator").with_value(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::general::Key;
    use crate::general::{RadioGroup, SegmentedControl, Slider};
    use crate::{Button, Checkbox, DataTable, List, Menu};
    use crate::{TabBar, TextField, Toggle};

    /// Seluruh katalog 76 + permukaan pendamping punya Semantics
    /// dengan label tidak kosong; nama katalog dipetakan ke instance
    /// nyata agar daftar ini tidak bisa diam-diam tertinggal.
    #[test]
    fn seluruh_katalog_punya_semantics() {
        let labels: Vec<(&str, String)> = vec![
            ("Label", Label::new("Halo").accessible_label()),
            ("Icon", Icon::new("search").accessible_label()),
            ("Divider", Divider::horizontal().accessible_label()),
            ("Avatar", Avatar::new("Ringga Mungo").accessible_label()),
            ("Chip", Chip::new("Rust").accessible_label()),
            ("Button", Button::new("Simpan").accessible_label()),
            (
                "IconButton",
                crate::IconButton::new("search").accessible_label(),
            ),
            ("Toggle", Toggle::default().accessible_label()),
            ("Switch", Toggle::default().accessible_label()),
            ("Checkbox", Checkbox::new("Opsi").accessible_label()),
            ("Tooltip", Tooltip::new("Petunjuk").accessible_label()),
            ("Tab", Tab::new("main.rs").accessible_label()),
            ("TabBar", TabBar::default().accessible_label()),
            ("List", List::default().accessible_label()),
            ("TreeView", TreeNode::new("src").accessible_label()),
            ("Scrollbar", Scrollbar::default().accessible_label()),
            ("Dropdown", crate::Dropdown::default().accessible_label()),
            (
                "ContextMenu",
                crate::ContextMenu::default().accessible_label(),
            ),
            ("Popover", Popover::new("Isi").accessible_label()),
            ("Modal", Modal::new("Hapus?", "Yakin").accessible_label()),
            (
                "Notification",
                Notification::new("Selesai", "Berkas tersimpan").accessible_label(),
            ),
            ("Banner", Banner::new("Tema aktif").accessible_label()),
            ("Callout", Callout::new("Catatan").accessible_label()),
            ("DataTable", DataTable::default().accessible_label()),
            ("TextField", TextField::new("Nama").accessible_label()),
            ("ProgressBar", ProgressBar::new(0.5).accessible_label()),
            ("Spinner", Spinner::default().accessible_label()),
            ("Slider", Slider::default().accessible_label()),
            ("RadioGroup", RadioGroup::default().accessible_label()),
            (
                "SegmentedControl",
                SegmentedControl::default().accessible_label(),
            ),
            ("Breadcrumb", Breadcrumb::default().accessible_label()),
            ("Pagination", Pagination::default().accessible_label()),
            ("Accordion", Accordion::default().accessible_label()),
            ("Splitter", Splitter::default().accessible_label()),
            (
                "Thumbnail",
                Thumbnail::from_image(Image::new("a.png", "Foto")).accessible_label(),
            ),
            (
                "MarkdownPreview",
                MarkdownPreview::new("# Judul").accessible_label(),
            ),
            ("Facepile", Facepile::default().accessible_label()),
            (
                "ParticipantAvatar",
                ParticipantAvatar::new("Ringga", 0).accessible_label(),
            ),
            ("AgentPanel", AgentPanel::new().accessible_label()),
            (
                "KeybindingDisplay",
                KeybindingDisplay::parse("ctrl+s", crate::collab::Platform::Linux)
                    .unwrap()
                    .accessible_label(),
            ),
            (
                "DiagnosticIndicator",
                DiagnosticIndicator::new(crate::collab::DiagnosticCounts::default())
                    .accessible_label(),
            ),
            (
                "GitStatusIndicator",
                GitStatusIndicator::new("src/main.rs", crate::collab::GitFileStatus::Modified)
                    .accessible_label(),
            ),
            ("GitLogGraph", GitLogGraph::new(&[]).accessible_label()),
            ("Gutter", Gutter::default().accessible_label()),
            ("Minimap", Minimap::new(100, 10).accessible_label()),
            (
                "InlineDiagnostics",
                InlineDiagnostics::new().accessible_label(),
            ),
            (
                "CompletionPopup",
                CompletionPopup::new(vec![]).accessible_label(),
            ),
            ("HoverPopup", HoverPopup::new("Isi").accessible_label()),
            ("FindReplaceBar", FindReplaceBar::new().accessible_label()),
            ("Badge", Badge::count(3).accessible_label()),
            ("Fab", Fab::new("add").accessible_label()),
            ("ExtendedFab", ExtendedFab::new("Buat").accessible_label()),
            ("Card", Card::new("Judul", "Isi").accessible_label()),
            (
                "NavigationBar",
                NavigationBar::new(vec![]).accessible_label(),
            ),
            (
                "NavigationRail",
                NavigationRail::new(vec![]).accessible_label(),
            ),
            (
                "NavigationDrawer",
                NavigationDrawer::new(vec![]).accessible_label(),
            ),
            ("TopAppBar", TopAppBar::new("Judul").accessible_label()),
            ("BottomAppBar", BottomAppBar::new(vec![]).accessible_label()),
            ("SearchBar", SearchBar::new("Cari").accessible_label()),
            (
                "SearchView",
                SearchView::new("Cari", vec![]).accessible_label(),
            ),
            ("Dialog", Dialog::basic("Judul", "Isi").accessible_label()),
            ("BottomSheet", BottomSheet::new("Isi").accessible_label()),
            ("Snackbar", Snackbar::new("Tersimpan").accessible_label()),
            ("DatePicker", DatePicker::new(2026, 12).accessible_label()),
            ("TimePicker", TimePicker::new(9, 30).accessible_label()),
            ("Carousel", Carousel::new(vec![]).accessible_label()),
            (
                "ProgressIndicator",
                ProgressIndicator::linear(0.5).accessible_label(),
            ),
            (
                "Select",
                crate::Select::new("Tema", vec![]).accessible_label(),
            ),
            (
                "NumberInput",
                crate::NumberInput::new("Harga", 1.0, 0.0, 10.0).accessible_label(),
            ),
            (
                "ColorPicker",
                crate::ColorPicker::new("Aksen", nyawit_editor_theme::Color::rgb(0x2E, 0x7D, 0x32))
                    .accessible_label(),
            ),
            (
                "RangeSlider",
                crate::RangeSlider::new("Rentang", 2.0, 8.0, 0.0, 10.0).accessible_label(),
            ),
            (
                "SplitButton",
                crate::SplitButton::new("Simpan", vec![]).accessible_label(),
            ),
            (
                "ButtonGroup",
                crate::ButtonGroup::new("Rata", vec![]).accessible_label(),
            ),
            (
                "FabMenu",
                crate::FabMenu::new("Buat", vec![]).accessible_label(),
            ),
            (
                "SideSheet",
                crate::SideSheet::new("Detail", "Isi").accessible_label(),
            ),
            // Permukaan pendamping di luar katalog 76.
            ("EditorChrome", EditorChrome::default().accessible_label()),
            ("StickyScroll", StickyScroll::new().accessible_label()),
            (
                "EditorStatusBar",
                EditorStatusBar::default().accessible_label(),
            ),
            ("Image", Image::new("a.png", "Foto").accessible_label()),
            ("PromptInput", PromptInput::default().accessible_label()),
            (
                "ToolCallCard",
                ToolCallCard::new("cargo").accessible_label(),
            ),
            (
                "AgentMessage",
                AgentMessage::user("halo").accessible_label(),
            ),
            (
                "AgentThread",
                AgentThread::new("1", "Utas").accessible_label(),
            ),
            (
                "GitStatusSummary",
                GitStatusSummary::default().accessible_label(),
            ),
            (
                "DiagnosticSummary",
                DiagnosticSummary::default().accessible_label(),
            ),
            ("SnackbarHost", SnackbarHost::default().accessible_label()),
        ];
        // 76 katalog (CodeEditor di crate editor, diuji di sana)
        // + 11 pendamping.
        assert_eq!(labels.len(), 86);
        for (name, label) in &labels {
            assert!(!label.trim().is_empty(), "{name} label kosong");
        }
        let catalog: Vec<&str> = labels.iter().map(|(name, _)| *name).collect();
        for name in crate::CATALOG {
            if *name == "CodeEditor" {
                continue;
            }
            assert!(catalog.contains(name), "{name} belum punya Semantics");
        }
        let _ = Key::Enter;
        let _ = Menu::default();
    }

    #[test]
    fn semantics_mencerminkan_keadaan() {
        let mut banner = Banner::new("Tema aktif");
        assert_eq!(banner.semantics().expanded, Some(true));
        banner.dismiss();
        assert_eq!(banner.semantics().expanded, Some(false));

        let mut dialog = Dialog::basic("Hapus?", "Yakin");
        assert_eq!(dialog.semantics().expanded, Some(true));
        dialog.dismiss();
        assert_eq!(dialog.semantics().expanded, Some(false));

        let mut card = Card::new("Judul", "Isi");
        card.selected = true;
        card.disabled = true;
        let semantics = card.semantics();
        assert_eq!(semantics.selected, Some(true));
        assert!(semantics.disabled);

        let mut find = FindReplaceBar::new();
        find.last_error = Some("regex rusak".to_string());
        assert!(find.accessible_label().contains("galat: regex rusak"));
    }

    #[test]
    fn keyboard_komponen_yang_dulu_belum_punya() {
        // Dasar: saklar/centang/tombol/pohon/scrollbar/banner/tabel/teks.
        let mut toggle = Toggle::default();
        assert!(toggle.handle_key(Key::Space) && toggle.on);
        toggle.disabled = true;
        assert!(!toggle.handle_key(Key::Space) && toggle.on);

        let mut checkbox = Checkbox::new("Opsi");
        assert!(checkbox.handle_key(Key::Enter) && checkbox.checked);

        let mut button = Button::new("Simpan");
        assert!(button.handle_key(Key::Enter));
        button.disabled = true;
        assert!(!button.handle_key(Key::Enter));

        let mut tree = TreeNode::new("src");
        tree.children.push(TreeNode::new("main.rs"));
        assert!(tree.handle_key(Key::Right) && tree.expanded);
        assert!(tree.handle_key(Key::Left) && !tree.expanded);
        assert!(!TreeNode::new("daun").handle_key(Key::Right));

        let mut scrollbar = Scrollbar {
            position: 0.0,
            viewport_ratio: 0.5,
            visible: true,
        };
        assert!(scrollbar.handle_key(Key::PageDown));
        assert!((scrollbar.position - 0.5).abs() < 0.001);
        assert!(scrollbar.handle_key(Key::End) && scrollbar.position == 1.0);
        assert!(scrollbar.handle_key(Key::Home) && scrollbar.position == 0.0);

        let mut banner = Banner::new("Tema aktif");
        assert!(banner.handle_key(Key::Escape) && banner.dismissed);
        assert!(!banner.handle_key(Key::Escape));

        let mut table = DataTable {
            headers: vec!["nama".into(), "ukuran".into()],
            rows: vec![vec!["b".into(), "2".into()], vec!["a".into(), "1".into()]],
            sort_column: None,
            ascending: true,
        };
        assert!(table.handle_key(Key::Right));
        assert_eq!(table.sort_column, Some(0));
        assert_eq!(table.rows[0][0], "a");
        assert!(table.handle_key(Key::Right));
        assert_eq!(table.sort_column, Some(1));
        assert!(table.handle_key(Key::Enter) && !table.ascending);

        let mut field = TextField::new("Nama");
        field.set_value("halo");
        assert!(field.handle_key(Key::Escape) && field.value.is_empty());

        // Material 3.
        let mut fab = ExtendedFab::new("Buat");
        assert!(fab.handle_key(Key::Enter) && !fab.expanded);

        let mut nav = NavigationBar::new(vec![
            crate::material3::NavigationItem::new("home", "Beranda"),
            crate::material3::NavigationItem {
                disabled: true,
                ..crate::material3::NavigationItem::new("search", "Cari")
            },
            crate::material3::NavigationItem::new("person", "Profil"),
        ]);
        assert!(nav.handle_key(Key::Right));
        assert_eq!(nav.selected, 2, "tujuan nonaktif dilewati");
        assert!(nav.handle_key(Key::Right));
        assert_eq!(nav.selected, 0, "berputar ke awal");

        let mut drawer = NavigationDrawer::new(vec![crate::material3::NavigationItem::new(
            "home", "Beranda",
        )]);
        assert!(!drawer.handle_key(Key::Down), "tertutup menolak");
        drawer.open = true;
        assert!(drawer.handle_key(Key::Escape) && !drawer.open);

        let mut dialog = Dialog::basic("Hapus?", "Yakin");
        assert!(dialog.handle_key(Key::Escape) && !dialog.open);
        assert!(!dialog.handle_key(Key::Enter));

        let mut sheet = BottomSheet::new("Isi");
        let awal = sheet.expanded_fraction;
        assert!(sheet.handle_key(Key::Up));
        assert!(sheet.expanded_fraction > awal);
        assert!(sheet.handle_key(Key::Escape) && !sheet.open);

        let mut snackbar = Snackbar::new("Tersimpan");
        assert!(snackbar.handle_key(Key::Escape) && !snackbar.visible);

        let mut search = SearchBar::new("Cari");
        search.set_query("sawit");
        assert!(search.handle_key(Key::Escape) && search.query.is_empty());

        let mut date = DatePicker::new(2026, 12);
        assert!(date.handle_key(Key::Right));
        assert_eq!(date.selected_day, Some(2));
        assert!(date.handle_key(Key::End));
        assert_eq!(date.selected_day, Some(31));
        assert!(date.handle_key(Key::Right));
        assert_eq!((date.month, date.selected_day), (1, Some(1)));

        let mut time = TimePicker::new(9, 30);
        assert!(time.handle_key(Key::Up));
        assert_eq!(time.text(), "10:30");
        assert!(time.handle_key(Key::Left));
        assert_eq!(time.text(), "10:29");

        let mut carousel = Carousel::new(vec![
            crate::material3::CarouselItem::new("Satu"),
            crate::material3::CarouselItem::new("Dua"),
        ]);
        assert!(carousel.handle_key(Key::Right) && carousel.index == 1);
        assert!(carousel.handle_key(Key::Right) && carousel.index == 0);

        // Kolaborasi/agen.
        let mut panel = AgentPanel::new();
        panel.add_thread(AgentThread::new("1", "Satu"));
        panel.add_thread(AgentThread::new("2", "Dua"));
        assert!(panel.handle_key(Key::Right));
        assert_eq!(panel.active, Some(0));
        panel.prompt.insert("halo");
        assert!(panel.handle_key(Key::Enter));
        assert_eq!(panel.active_thread().unwrap().messages.len(), 1);

        let mut card = ToolCallCard::new("cargo");
        assert!(card.handle_key(Key::Space) && card.expanded);

        // Editor.
        let mut popup = CompletionPopup::new(vec![
            crate::editor_advanced::CompletionItem::new(
                "println",
                crate::editor_advanced::CompletionKind::Function,
            ),
            crate::editor_advanced::CompletionItem::new(
                "print",
                crate::editor_advanced::CompletionKind::Function,
            ),
        ]);
        popup.open_with("");
        assert!(popup.handle_key(Key::Down));
        assert!(popup.handle_key(Key::Enter));
        assert!(!popup.is_open());

        let mut hover = HoverPopup::new("Isi");
        hover.show(0, 0);
        assert!(hover.handle_key(Key::Escape) && !hover.is_open());

        let mut find = FindReplaceBar::new();
        assert!(!find.handle_key(Key::Enter), "tertutup menolak");
        find.open(false);
        assert!(find.handle_key(Key::Escape) && !find.is_open());

        let mut gutter = Gutter::new(100);
        gutter.set_current_line(Some(0));
        assert!(gutter.handle_key(Key::PageDown));
        assert_eq!(gutter.current_line, Some(10));
        assert!(gutter.handle_key(Key::End));
        assert_eq!(gutter.current_line, Some(99));

        let mut minimap = Minimap::new(100, 10);
        minimap.set_viewport(0, 20);
        assert!(minimap.handle_key(Key::PageDown));
        assert_eq!(minimap.viewport_start, 20);
        assert!(minimap.handle_key(Key::End));
        assert_eq!(minimap.viewport_start, 80);

        let mut chrome = EditorChrome::default();
        chrome.tabs.add(Tab::new("a.rs"));
        chrome.tabs.add(Tab::new("b.rs"));
        chrome.tabs.activate(0);
        assert!(chrome.handle_key(Key::Right));
        assert_eq!(chrome.tabs.active, 1);
        chrome.find.open(false);
        assert!(chrome.handle_key(Key::Escape));
        assert!(!chrome.find.is_open());
    }

    #[test]
    fn styled_editor_chrome_dan_sticky_scroll() {
        use crate::{ComponentState, StyleExt};
        let theme = nyawit_editor_theme::Theme::hutan_siang();
        let merah = nyawit_editor_theme::Color::rgb(0xD4, 0x2B, 0x2B);
        let chrome = EditorChrome::default()
            .styled()
            .foreground(merah)
            .font_size(20.0);
        let gaya = chrome.resolve(&theme, ComponentState::Enabled);
        assert_eq!(gaya.foreground, merah);
        assert_eq!(gaya.font_size, 20.0);
        // Render override tidak panik di kedua tema.
        let _ = chrome.view(&theme);
        let _ = chrome.view(&nyawit_editor_theme::Theme::hutan_malam());

        let sticky = StickyScroll::new().styled().scale(1.5);
        let _ = sticky.view(&theme);
        assert_eq!(
            sticky
                .resolve(&theme, ComponentState::Enabled)
                .visual_height(24.0),
            36.0
        );
    }

    #[test]
    fn carousel_semantics_kosong_dan_indeks_dijepit() {
        let empty = Carousel::new(Vec::new());
        assert_eq!(empty.semantics().value.as_deref(), Some("kosong"));

        let mut carousel = Carousel::new(vec![
            crate::material3::CarouselItem::new("Pertama"),
            crate::material3::CarouselItem::new("Kedua"),
        ]);
        carousel.index = 99;
        assert_eq!(
            carousel.semantics().value.as_deref(),
            Some("Kedua, 2 dari 2")
        );
    }

    #[test]
    fn bottom_sheet_dan_progress_indicator_semantics_nan_aman() {
        let mut sheet = BottomSheet::new("Panel");
        sheet.expanded_fraction = f32::NAN;
        assert_eq!(sheet.semantics().value.as_deref(), Some("0 persen terbuka"));
        sheet.expanded_fraction = f32::INFINITY;
        assert_eq!(sheet.semantics().value.as_deref(), Some("0 persen terbuka"));
        sheet.expanded_fraction = 0.75;
        assert_eq!(
            sheet.semantics().value.as_deref(),
            Some("75 persen terbuka")
        );

        let mut progress = ProgressIndicator::linear(f32::NAN);
        assert_eq!(progress.semantics().value.as_deref(), Some("0 persen"));
        progress.value = Some(f32::NEG_INFINITY);
        assert_eq!(progress.semantics().value.as_deref(), Some("0 persen"));
        progress.value = Some(0.42);
        assert_eq!(progress.semantics().value.as_deref(), Some("42 persen"));
        progress.value = None;
        assert_eq!(progress.semantics().value.as_deref(), Some("tak tentu"));
    }
}
