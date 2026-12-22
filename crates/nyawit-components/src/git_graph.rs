//! Komponen grafik Log Git ([`GitLogGraph`]): model lane branch untuk
//! daftar commit, clean-room buatan sendiri.
//!
//! Komponen ini framework-agnostic seperti katalog lainnya: ia hanya
//! menghitung tata letak lane, warna tiap branch, dan geometri garis
//! siku membulatnya. Adapter (iced, GPUI, terminal) menggambar hasilnya
//! dengan renderer masing-masing, sehingga grafik yang sama bisa dipakai
//! di aplikasi mana pun tanpa menggandakan logika lane-nya.

use nyawit_editor_theme::Color;

/// Satu commit masukan untuk [`GitLogGraph`], urutan terbaru dulu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitGraphCommit {
    /// Id commit (hash penuh atau pendek, asal unik di daftar).
    pub id: String,
    /// Id commit induk, induk pertama di depan; kosong untuk commit akar,
    /// dua atau lebih untuk merge.
    pub parents: Vec<String>,
    /// HEAD menunjuk commit ini; lane-nya dipesan sebagai lane 0.
    pub is_head: bool,
}

impl GitGraphCommit {
    /// Commit biasa, bukan HEAD.
    pub fn new(
        id: impl Into<String>,
        parents: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        Self {
            id: id.into(),
            parents: parents.into_iter().map(Into::into).collect(),
            is_head: false,
        }
    }

    /// Tandai commit ini sebagai HEAD.
    pub fn head(mut self) -> Self {
        self.is_head = true;
        self
    }
}

/// Satu garis lane pada satu baris grafik: posisinya dan indeks warna
/// branch-nya (lihat [`git_lane_color`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GitGraphSegment {
    /// Indeks lane, 0 paling kiri.
    pub lane: usize,
    /// Indeks warna branch yang memiliki lane ini; tetap sama selama
    /// branch itu hidup, walau lane-nya dipakai ulang branch lain nanti.
    pub color: usize,
}

/// Tata letak grafik satu baris commit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitGraphRow {
    /// Lane titik commit ini.
    pub lane: usize,
    /// Indeks warna branch commit ini.
    pub color: usize,
    /// Jumlah lane yang disentuh baris ini, untuk lebar kolom grafik.
    pub lanes: usize,
    /// Lane yang tiba di titik dari atas; lane selain `lane` adalah
    /// branch yang melipat masuk ke commit ini.
    pub incoming: Vec<GitGraphSegment>,
    /// Lane yang lewat lurus di samping titik.
    pub passing: Vec<GitGraphSegment>,
    /// Lane yang berangkat dari titik ke induk di bawah; lane selain
    /// `lane` adalah merge yang meraih induk keduanya.
    pub outgoing: Vec<GitGraphSegment>,
}

/// Ukuran gambar grafik; adapter boleh menyesuaikannya.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GitGraphStyle {
    /// Jarak antar pusat lane, piksel logis.
    pub lane_spacing: f32,
    /// Tebal garis lane, piksel logis.
    pub line_width: f32,
    /// Jari-jari titik commit, piksel logis.
    pub dot_radius: f32,
    /// Jari-jari lengkung siku branch/merge, piksel logis.
    pub corner_radius: f32,
    /// Lane terbanyak yang digambar; commit di lane lebih lebar tetap
    /// terdaftar, hanya titiknya jatuh di luar tepi grafik.
    pub max_lanes: usize,
}

impl Default for GitGraphStyle {
    fn default() -> Self {
        Self {
            lane_spacing: 16.0,
            line_width: 2.0,
            dot_radius: 4.0,
            corner_radius: 10.0,
            max_lanes: 10,
        }
    }
}

impl GitGraphStyle {
    /// Lebar kolom grafik untuk `lanes` lane.
    pub fn width(&self, lanes: usize) -> f32 {
        lanes as f32 * self.lane_spacing
    }

    /// Posisi x pusat `lane` dari tepi kiri kolom grafik.
    pub fn lane_x(&self, lane: usize) -> f32 {
        lane as f32 * self.lane_spacing + self.lane_spacing / 2.0
    }
}

/// Grafik Log Git: satu [`GitGraphRow`] per commit masukan, sejajar
/// urutannya dengan daftar commit yang diberikan.
#[derive(Debug, Clone, PartialEq)]
pub struct GitLogGraph {
    /// Baris grafik, sejajar dengan commit masukan.
    pub rows: Vec<GitGraphRow>,
    /// Ukuran gambar yang dipakai adapter.
    pub style: GitGraphStyle,
}

impl GitLogGraph {
    /// Hitung tata letak lane untuk `commits` (terbaru dulu) dengan
    /// gaya bawaan.
    pub fn new(commits: &[GitGraphCommit]) -> Self {
        Self::with_style(commits, GitGraphStyle::default())
    }

    /// Seperti [`GitLogGraph::new`], dengan gaya gambar sendiri.
    ///
    /// Tiap lane menunggu commit yang ditujunya; ujung branch yang tidak
    /// ditunggu lane mana pun membuka lane baru, merge membuka lane
    /// untuk induk keduanya, dan lane yang bertemu melipat jadi satu.
    /// Lane mempertahankan slotnya saat berakhir, jadi garis branch
    /// tidak pernah melompat menyamping. Lane commit HEAD dipesan
    /// pertama, sehingga branch aktif selalu berjalan di lane 0 walau
    /// ujung branch lain lebih baru — tetapi tidak ada garis di atas
    /// ujung branch mana pun sampai ada commit anak yang menujunya.
    /// Setiap branch yang membuka lane mendapat warna berikutnya dari
    /// palet, jadi branch yang berdekatan selalu berbeda warna dan
    /// warna satu branch konsisten dari ujung sampai lipatannya.
    pub fn with_style(commits: &[GitGraphCommit], style: GitGraphStyle) -> Self {
        // Slot lane: commit yang dituju lane itu berikutnya, apakah
        // commit anak yang membuka tujuan itu (lane pesanan/baru tidak
        // punya garis di atas ujungnya), dan warna branch-nya.
        #[derive(Clone)]
        struct Slot {
            target: String,
            from_child: bool,
            color: usize,
        }
        let mut lanes: Vec<Option<Slot>> = Vec::new();
        let mut next_color = 0usize;
        if let Some(head) = commits.iter().find(|c| c.is_head) {
            lanes.push(Some(Slot {
                target: head.id.clone(),
                from_child: false,
                color: next_color,
            }));
            next_color += 1;
        }
        let mut rows = Vec::with_capacity(commits.len());
        for commit in commits {
            let waiting: Vec<usize> = lanes
                .iter()
                .enumerate()
                .filter(|(_, slot)| slot.as_ref().is_some_and(|s| s.target == commit.id))
                .map(|(lane, _)| lane)
                .collect();
            let (lane, color) = match waiting.first() {
                Some(lane) => (*lane, lanes[*lane].as_ref().map_or(0, |slot| slot.color)),
                None => {
                    let lane = match lanes.iter().position(Option::is_none) {
                        Some(lane) => lane,
                        None => {
                            lanes.push(None);
                            lanes.len() - 1
                        }
                    };
                    let color = next_color;
                    next_color += 1;
                    (lane, color)
                }
            };
            let segment = |lanes: &[Option<Slot>], lane: usize| GitGraphSegment {
                lane,
                color: lanes[lane].as_ref().map_or(color, |slot| slot.color),
            };
            let incoming: Vec<GitGraphSegment> = waiting
                .iter()
                .copied()
                .filter(|lane| lanes[*lane].as_ref().is_some_and(|s| s.from_child))
                .map(|lane| segment(&lanes, lane))
                .collect();
            let passing: Vec<GitGraphSegment> = lanes
                .iter()
                .enumerate()
                .filter(|(_, slot)| {
                    slot.as_ref()
                        .is_some_and(|s| s.from_child && s.target != commit.id)
                })
                .map(|(lane, _)| segment(&lanes, lane))
                .collect();
            for lane in &waiting {
                lanes[*lane] = None;
            }
            lanes[lane] = None;
            let mut outgoing: Vec<GitGraphSegment> = Vec::new();
            for (index, parent) in commit.parents.iter().enumerate() {
                if outgoing.iter().any(|seg| {
                    lanes[seg.lane]
                        .as_ref()
                        .is_some_and(|s| &s.target == parent)
                }) {
                    continue;
                }
                // Induk kedua merge yang sudah dituju lane lain: garis
                // siku meraih lane itu di bawah, dengan warna lane itu.
                // Induk pertama selalu lurus di lane ini, walau lane
                // saudara juga menujunya — keduanya melipat di titik
                // induknya.
                if index > 0 {
                    if let Some(existing) = lanes
                        .iter()
                        .position(|slot| slot.as_ref().is_some_and(|s| &s.target == parent))
                    {
                        outgoing.push(segment(&lanes, existing));
                        continue;
                    }
                }
                let (target, target_color) = if index == 0 {
                    (lane, color)
                } else {
                    let empty = lanes
                        .iter()
                        .enumerate()
                        .find(|(i, slot)| *i > lane && slot.is_none())
                        .map(|(i, _)| i)
                        .or_else(|| lanes.iter().position(Option::is_none));
                    let slot = match empty {
                        Some(slot) => slot,
                        None if lanes.len() < style.max_lanes => {
                            lanes.push(None);
                            lanes.len() - 1
                        }
                        None => continue,
                    };
                    let target_color = next_color;
                    next_color += 1;
                    (slot, target_color)
                };
                lanes[target] = Some(Slot {
                    target: parent.clone(),
                    from_child: true,
                    color: target_color,
                });
                outgoing.push(GitGraphSegment {
                    lane: target,
                    color: target_color,
                });
            }
            let span = incoming
                .iter()
                .chain(&passing)
                .chain(&outgoing)
                .map(|seg| seg.lane)
                .chain(std::iter::once(lane))
                .max()
                .map_or(0, |last| (last + 1).min(style.max_lanes));
            rows.push(GitGraphRow {
                lane,
                color,
                lanes: span,
                incoming,
                passing,
                outgoing,
            });
        }
        Self { rows, style }
    }

    /// Lane terbanyak yang disentuh baris mana pun; lebar kolom grafik
    /// dijaga tetap selebar ini supaya label dan pesan sejajar.
    pub fn lanes(&self) -> usize {
        self.rows.iter().map(|row| row.lanes).max().unwrap_or(0)
    }

    /// Lebar kolom grafik menurut gaya dan lane terbanyaknya.
    pub fn width(&self) -> f32 {
        self.style.width(self.lanes())
    }
}

/// Palet warna lane tema gelap: cerah dan saling berbeda, berputar
/// sesudah sepuluh branch.
const LANE_COLORS_DARK: [(u8, u8, u8); 10] = [
    (0x5b, 0x9c, 0xf5), // biru
    (0xe8, 0x83, 0x3a), // oranye
    (0xd6, 0x5d, 0xb1), // magenta
    (0xe3, 0xb3, 0x41), // kuning
    (0x3f, 0xb2, 0x7f), // hijau
    (0x2b, 0xb3, 0xa3), // teal
    (0x9a, 0x6e, 0xe8), // ungu
    (0xe5, 0x53, 0x4b), // merah
    (0x58, 0xc4, 0xdc), // sian
    (0xb8, 0xc2, 0x56), // lime
];

/// Palet warna lane tema terang: versi lebih dalam dari palet gelap.
const LANE_COLORS_LIGHT: [(u8, u8, u8); 10] = [
    (0x1f, 0x6f, 0xd6),
    (0xc2, 0x5a, 0x10),
    (0xb0, 0x3a, 0x8c),
    (0xa6, 0x7c, 0x00),
    (0x1e, 0x7d, 0x4f),
    (0x0f, 0x7a, 0x6d),
    (0x6d, 0x3f, 0xc2),
    (0xc2, 0x2e, 0x28),
    (0x0e, 0x7d, 0x99),
    (0x6d, 0x7a, 0x14),
];

/// Warna branch untuk indeks warna `color` pada tema gelap/terang.
pub fn git_lane_color(color: usize, dark: bool) -> Color {
    let palette = if dark {
        &LANE_COLORS_DARK
    } else {
        &LANE_COLORS_LIGHT
    };
    let (r, g, b) = palette[color % palette.len()];
    Color { r, g, b, a: 255 }
}

/// Titik-titik garis siku membulat dari lane di tepi atas baris
/// (`from`) masuk ke titik commit (`to`): turun lurus di lane-nya,
/// membelok seperempat lingkaran berjari-jari `corner_radius`, lalu
/// mendatar masuk ke titik. Adapter menyambung titik-titik ini dengan
/// garis setebal `line_width`.
pub fn git_elbow_in_points(
    from: (f32, f32),
    to: (f32, f32),
    corner_radius: f32,
) -> Vec<(f32, f32)> {
    let (x1, y1) = from;
    let (x2, y2) = to;
    let direction = if x2 >= x1 { 1.0 } else { -1.0 };
    let radius = corner_radius.min((x2 - x1).abs()).min((y2 - y1).abs());
    let mut points = vec![from, (x1, y2 - radius)];
    // Busur dari arah turun ke arah mendatar menuju titik.
    let centre = (x1 + direction * radius, y2 - radius);
    for step in 1..=8 {
        let angle = std::f32::consts::FRAC_PI_2 * step as f32 / 8.0;
        points.push((
            centre.0 - direction * radius * angle.cos(),
            centre.1 + radius * angle.sin(),
        ));
    }
    points.push(to);
    points
}

/// Titik-titik garis siku membulat dari titik commit (`from`) keluar
/// ke lane di tepi bawah baris (`to`): mendatar dari titik, membelok
/// seperempat lingkaran, lalu turun lurus di lane tujuannya.
pub fn git_elbow_out_points(
    from: (f32, f32),
    to: (f32, f32),
    corner_radius: f32,
) -> Vec<(f32, f32)> {
    let (x1, y1) = from;
    let (x2, y2) = to;
    let direction = if x2 >= x1 { 1.0 } else { -1.0 };
    let radius = corner_radius.min((x2 - x1).abs()).min((y2 - y1).abs());
    let mut points = vec![from, (x2 - direction * radius, y1)];
    // Busur dari arah mendatar ke arah turun di lane tujuan.
    let centre = (x2 - direction * radius, y1 + radius);
    for step in 1..=8 {
        let angle = std::f32::consts::FRAC_PI_2 * step as f32 / 8.0;
        points.push((
            centre.0 + direction * radius * angle.sin(),
            centre.1 - radius * angle.cos(),
        ));
    }
    points.push(to);
    points
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lanes(segments: &[GitGraphSegment]) -> Vec<usize> {
        segments.iter().map(|seg| seg.lane).collect()
    }

    #[test]
    fn grafik_mengikuti_branch_dan_merge() {
        // merge <- main, feature; keduanya <- base
        let commits = vec![
            GitGraphCommit::new("merge", ["main", "feature"]),
            GitGraphCommit::new("main", ["base"]),
            GitGraphCommit::new("feature", ["base"]),
            GitGraphCommit::new("base", [] as [&str; 0]),
        ];
        let graph = GitLogGraph::new(&commits);
        let rows = &graph.rows;
        assert_eq!(rows[0].lane, 0);
        assert!(rows[0].incoming.is_empty());
        assert_eq!(lanes(&rows[0].outgoing), [0, 1]);
        assert_eq!(rows[1].lane, 0);
        assert_eq!(lanes(&rows[1].incoming), [0]);
        assert_eq!(lanes(&rows[1].passing), [1]);
        assert_eq!(rows[2].lane, 1);
        assert_eq!(lanes(&rows[2].passing), [0]);
        assert_eq!(rows[3].lane, 0);
        assert_eq!(lanes(&rows[3].incoming), [0, 1]);
        assert!(rows[3].outgoing.is_empty());
        // Warna feature konsisten dari garis merge sampai lipatannya,
        // dan berbeda dari warna main.
        let feature_color = rows[0].outgoing[1].color;
        assert_ne!(feature_color, rows[0].color);
        assert_eq!(rows[2].color, feature_color);
        assert_eq!(rows[3].incoming[1].color, feature_color);
        assert_eq!(graph.lanes(), 2);
    }

    #[test]
    fn head_selalu_lane_nol_dan_branch_baru_warna_baru() {
        let commits = vec![
            GitGraphCommit::new("feature-tip", ["base"]),
            GitGraphCommit::new("main-tip", ["base"]).head(),
            GitGraphCommit::new("base", [] as [&str; 0]),
            GitGraphCommit::new("lain-tip", ["akar"]),
            GitGraphCommit::new("akar", [] as [&str; 0]),
        ];
        let rows = &GitLogGraph::new(&commits).rows;
        assert_eq!(rows[0].lane, 1, "ujung branch lain membuka lane 1");
        assert!(rows[0].incoming.is_empty(), "tidak ada garis di atas ujung");
        assert_eq!(rows[1].lane, 0, "HEAD di lane 0");
        assert_eq!(rows[1].color, 0);
        assert_ne!(rows[0].color, rows[1].color);
        assert_eq!(lanes(&rows[2].incoming), [0, 1]);
        // Branch yang membuka lane sesudahnya mendapat warna berikutnya,
        // bukan mengulang warna slot lane yang dipakai ulang.
        assert_ne!(rows[3].color, rows[0].color);
        assert_ne!(rows[3].color, rows[1].color);
    }

    #[test]
    fn siku_membulat_dari_lane_ke_titik_dan_keluar() {
        let masuk = git_elbow_in_points((40.0, 0.0), (8.0, 14.0), 10.0);
        assert_eq!(masuk.first(), Some(&(40.0, 0.0)));
        assert_eq!(masuk.last(), Some(&(8.0, 14.0)));
        // Turun lurus dulu di lane-nya, lalu mendatar di ketinggian titik.
        assert_eq!(masuk[1], (40.0, 4.0));
        assert!(masuk.iter().all(|(_, y)| *y <= 14.0));
        let keluar = git_elbow_out_points((8.0, 14.0), (40.0, 28.0), 10.0);
        assert_eq!(keluar.first(), Some(&(8.0, 14.0)));
        assert_eq!(keluar.last(), Some(&(40.0, 28.0)));
        assert_eq!(keluar[1], (30.0, 14.0));
        assert!(keluar.iter().all(|(_, y)| *y >= 14.0));
    }

    #[test]
    fn palet_lane_berputar_dan_berbeda() {
        assert_ne!(git_lane_color(0, true), git_lane_color(1, true));
        assert_eq!(git_lane_color(0, true), git_lane_color(10, true));
        assert_ne!(git_lane_color(0, true), git_lane_color(0, false));
    }
}
