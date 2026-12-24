# Komponen Diagnostik & Git

Tiga komponen untuk menampilkan jumlah kesalahan/peringatan kode, status perubahan Git, dan grafik lane Log Git di bilah status maupun penjelajah berkas. Semua contoh diverifikasi compiler lewat [docs_examples.rs](../../examples/demo/src/bin/docs_examples.rs).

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

---

## GitLogGraph

Grafik lane branch untuk daftar commit Log Git: tiap branch mendapat lane dan warna sendiri yang konsisten dari ujung sampai lipatannya, garis vertikal kontinu, siku branch/merge membulat, titik commit bercincin warna branch. Komponen ini hanya modelnya — tata letak lane, palet warna, dan geometri sikunya — komponen ini menggambarnya sendiri sebagai widget iced native (canvas). Dipakai Nyawit API untuk panel Log Git-nya.

![Pratinjau GitLogGraph](../previews/git-log-graph.png)

```rust
use nyawit_components::git_graph::{git_lane_color, GitGraphCommit, GitLogGraph};

let commits = vec![
    GitGraphCommit::new("merge", ["main", "feature"]).head(),
    GitGraphCommit::new("main", ["base"]),
    GitGraphCommit::new("feature", ["base"]),
    GitGraphCommit::new("base", [] as [&str; 0]),
];
let grafik = GitLogGraph::new(&commits);
assert_eq!(grafik.rows[0].lane, 0, "HEAD selalu di lane 0");
assert_eq!(grafik.lanes(), 2);
assert_ne!(
    git_lane_color(grafik.rows[0].color, true),
    git_lane_color(grafik.rows[2].color, true),
    "branch yang berdekatan berbeda warna"
);
```

**Kustomisasi & API:**
- `GitLogGraph::new(&commits)` / `with_style(&commits, GitGraphStyle)` — commit terbaru dulu; `GitGraphStyle` mengatur jarak lane, tebal garis, jari-jari titik dan siku, serta lane terbanyak yang digambar.
- `rows` sejajar commit masukan: `lane`/`color` titiknya, `incoming`/`passing`/`outgoing` garis lane baris itu.
- `git_lane_color(color, dark)` — palet sepuluh warna cerah yang berputar, versi gelap dan terang.
- `git_elbow_in_points` / `git_elbow_out_points` — titik garis siku membulat dari lane ke titik commit dan sebaliknya, untuk geometri gambar canvas iced.
