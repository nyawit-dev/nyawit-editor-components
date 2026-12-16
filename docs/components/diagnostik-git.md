# Komponen Diagnostik & Git

Dua komponen ringkas untuk menampilkan jumlah kesalahan/peringatan kode serta status perubahan Git di bilah status maupun penjelajah berkas. Semua contoh diverifikasi compiler lewat [docs_examples.rs](../../examples/demo/src/bin/docs_examples.rs).

---

## DiagnosticIndicator

Penghitung agregat galat (`Error`), peringatan (`Warning`), info (`Info`), dan petunjuk (`Hint`) yang dapat diklik untuk membuka daftar masalah.

![Pratinjau DiagnosticIndicator](../previews/diagnostic-indicator.png)

```rust
use nyawit_components::collab::{DiagnosticCounts, DiagnosticIndicator, DiagnosticSeverity};

let hitungan = DiagnosticCounts::from_severities([
    DiagnosticSeverity::Error,
    DiagnosticSeverity::Error,
    DiagnosticSeverity::Warning,
    DiagnosticSeverity::Info,
]);
let indikator = DiagnosticIndicator::new(hitungan);
assert_eq!(indikator.counts.errors, 2);
assert_eq!(indikator.counts.warnings, 1);
assert!(!indikator.counts.compact_label().is_empty());
```

**Kustomisasi & API:**
- `DiagnosticCounts::from_severities([...])` — otomatis mengelompokkan daftar `DiagnosticSeverity::{Hint, Info, Warning, Error}`.
- `summary()` & `compact_label()` — memformat teks ringkas (mis. `× 2 ⚠ 1`) untuk bilah status editor.

---

## GitStatusIndicator

Penanda status perubahan per berkas (`Added`, `Modified`, `Deleted`, dsb.), status *staging*, serta ringkasan statistik baris proyek (`GitStatusSummary`).

![Pratinjau GitStatusIndicator](../previews/git-status-indicator.png)

```rust
use nyawit_components::collab::{GitFileStatus, GitStatusIndicator, GitStatusSummary};

let mut berkas = GitStatusIndicator::new("src/view.rs", GitFileStatus::Modified);
berkas.staged = true;
berkas.additions = 48;
berkas.deletions = 12;

let ringkasan = GitStatusSummary::from_indicators(&[berkas.clone()]);
assert_eq!(berkas.file_name(), "view.rs");
assert_eq!(berkas.diff_label().as_deref(), Some("+48 −12"));
assert_eq!(ringkasan.modified, 1);
```

**Kustomisasi & API:**
- `staged: bool`, `additions: usize`, `deletions: usize`.
- `diff_label()` -> `Option<String>` (menggunakan tanda minus tipografis `−`, mis. `"+48 −12"`).
- `GitStatusSummary::from_indicators(&[...])` — menjumlahkan berkas termodifikasi, baru, terhapus, dan belum terlacak dalam satu repositori.
