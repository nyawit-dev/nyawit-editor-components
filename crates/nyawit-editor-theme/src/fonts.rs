//! Font terbundel bawaan tema: Inter (UI) dan JetBrains Mono (mono).
//!
//! Kedua font berlisensi bebas SIL Open Font License 1.1; teks lisensi
//! lengkapnya ikut terbundel di `assets/fonts/` dan tersedia sebagai
//! [`INTER_LICENSE`] / [`JETBRAINS_MONO_LICENSE`]. Asal-usul, versi, dan
//! URL unduhan resmi dicatat di `docs/PROVENANCE.md` repo ini.
//!
//! Crate tema ini tetap data murni tanpa dependensi toolkit grafis:
//! modul ini hanya menyediakan byte font dan nama familinya. Pendaftaran
//! ke iced (mekanisme `Application::font` saat boot atau
//! `iced::font::load` saat runtime) dilakukan crate komponen lewat
//! `nyawit_components::fonts`.
//!
//! Pengguna yang lebih suka font sistem memilih [`FontChoice::System`]
//! pada tema; dalam mode itu nama famili di bawah tidak dipakai dan
//! byte terbundel tidak perlu didaftarkan sama sekali.
//!
//! Byte font disematkan `build.rs` dari `assets/fonts/*.ttf`. Bila
//! berkas resminya belum ditaruh di sana, byte-nya kosong,
//! [`bundled_fonts_available`] mengembalikan `false`, dan pemakai
//! wajib jatuh ke font sistem — tidak ada berkas font karangan.

/// Nama famili font UI terbundel, persis seperti tertulis di berkasnya.
pub const INTER_FAMILY: &str = "Inter";

/// Nama famili font mono terbundel, persis seperti tertulis di berkasnya.
pub const JETBRAINS_MONO_FAMILY: &str = "JetBrains Mono";

mod bytes {
    include!(concat!(env!("OUT_DIR"), "/bundled_font_bytes.rs"));
}

/// Pilihan sumber font untuk tema.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum FontChoice {
    /// Font terbundel: Inter untuk UI, JetBrains Mono untuk mono.
    /// Ini bawaan tema, agar tampilan sama di semua mesin.
    #[default]
    Bundled,
    /// Font sistem operasi (sans-serif dan monospace generik),
    /// tanpa mendaftarkan byte terbundel.
    System,
}

impl FontChoice {
    /// Apakah pilihan ini memakai font terbundel.
    pub const fn is_bundled(self) -> bool {
        matches!(self, Self::Bundled)
    }

    /// Nama famili font UI untuk pilihan ini; `None` berarti serahkan
    /// ke sans-serif generik sistem.
    pub const fn ui_family(self) -> Option<&'static str> {
        match self {
            Self::Bundled => Some(INTER_FAMILY),
            Self::System => None,
        }
    }

    /// Nama famili font mono untuk pilihan ini; `None` berarti serahkan
    /// ke monospace generik sistem.
    pub const fn mono_family(self) -> Option<&'static str> {
        match self {
            Self::Bundled => Some(JETBRAINS_MONO_FAMILY),
            Self::System => None,
        }
    }
}

/// Satu berkas font terbundel beserta metadatanya.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BundledFont {
    /// Nama berkas aset, mis. `"Inter-Regular.ttf"`.
    pub file_name: &'static str,
    /// Nama famili di dalam berkas font.
    pub family: &'static str,
    /// Byte berkas font (TrueType), siap didaftarkan ke toolkit grafis.
    /// Kosong bila berkas resminya belum ditaruh di `assets/fonts/`.
    pub bytes: &'static [u8],
}

impl BundledFont {
    /// Apakah byte font ini benar-benar ada (berkas resmi sudah
    /// ditaruh dan tersemat saat build).
    pub const fn is_available(&self) -> bool {
        !self.bytes.is_empty()
    }
}

/// Inter Regular (400), font UI utama.
pub const INTER_REGULAR: BundledFont = BundledFont {
    file_name: "Inter-Regular.ttf",
    family: INTER_FAMILY,
    bytes: bytes::INTER_REGULAR_BYTES,
};

/// Inter Medium (500).
pub const INTER_MEDIUM: BundledFont = BundledFont {
    file_name: "Inter-Medium.ttf",
    family: INTER_FAMILY,
    bytes: bytes::INTER_MEDIUM_BYTES,
};

/// Inter SemiBold (600), untuk label dan judul kecil.
pub const INTER_SEMIBOLD: BundledFont = BundledFont {
    file_name: "Inter-SemiBold.ttf",
    family: INTER_FAMILY,
    bytes: bytes::INTER_SEMIBOLD_BYTES,
};

/// Inter Bold (700).
pub const INTER_BOLD: BundledFont = BundledFont {
    file_name: "Inter-Bold.ttf",
    family: INTER_FAMILY,
    bytes: bytes::INTER_BOLD_BYTES,
};

/// Inter Italic (400 miring).
pub const INTER_ITALIC: BundledFont = BundledFont {
    file_name: "Inter-Italic.ttf",
    family: INTER_FAMILY,
    bytes: bytes::INTER_ITALIC_BYTES,
};

/// JetBrains Mono Regular (400), font mono/editor utama.
pub const JETBRAINS_MONO_REGULAR: BundledFont = BundledFont {
    file_name: "JetBrainsMono-Regular.ttf",
    family: JETBRAINS_MONO_FAMILY,
    bytes: bytes::JETBRAINS_MONO_REGULAR_BYTES,
};

/// JetBrains Mono Bold (700).
pub const JETBRAINS_MONO_BOLD: BundledFont = BundledFont {
    file_name: "JetBrainsMono-Bold.ttf",
    family: JETBRAINS_MONO_FAMILY,
    bytes: bytes::JETBRAINS_MONO_BOLD_BYTES,
};

/// JetBrains Mono Italic (400 miring), mis. untuk komentar kode.
pub const JETBRAINS_MONO_ITALIC: BundledFont = BundledFont {
    file_name: "JetBrainsMono-Italic.ttf",
    family: JETBRAINS_MONO_FAMILY,
    bytes: bytes::JETBRAINS_MONO_ITALIC_BYTES,
};

/// Semua berkas font terbundel, urutan pendaftaran yang disarankan:
/// UI dulu (regular ke bold, lalu italic), kemudian mono.
pub const BUNDLED_FONTS: [BundledFont; 8] = [
    INTER_REGULAR,
    INTER_MEDIUM,
    INTER_SEMIBOLD,
    INTER_BOLD,
    INTER_ITALIC,
    JETBRAINS_MONO_REGULAR,
    JETBRAINS_MONO_BOLD,
    JETBRAINS_MONO_ITALIC,
];

/// Apakah semua berkas font terbundel ada. Bila `false`, pilihan
/// [`FontChoice::Bundled`] belum bisa dipenuhi dan pemakai harus
/// jatuh ke font sistem sampai berkas resmi ditaruh di
/// `assets/fonts/` (lihat README di folder itu).
pub fn bundled_fonts_available() -> bool {
    BUNDLED_FONTS.iter().all(BundledFont::is_available)
}

/// Byte font terbundel yang tersedia, untuk didaftarkan satu per satu
/// ke toolkit grafis (mis. `iced` `Application::font` per byte).
/// Berkas yang belum ada dilewati, bukan didaftarkan sebagai kosong.
pub fn bundled_font_bytes() -> impl Iterator<Item = &'static [u8]> {
    BUNDLED_FONTS
        .iter()
        .filter(|font| font.is_available())
        .map(|font| font.bytes)
}

/// Teks lisensi SIL OFL 1.1 Inter, persis seperti dari rilis resminya.
pub const INTER_LICENSE: &str = include_str!("../assets/fonts/LICENSE-Inter.txt");

/// Teks lisensi SIL OFL 1.1 JetBrains Mono, persis seperti dari
/// rilis resminya.
pub const JETBRAINS_MONO_LICENSE: &str = include_str!("../assets/fonts/LICENSE-JetBrainsMono.txt");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pilihan_font_bawaan_terbundel() {
        assert_eq!(FontChoice::default(), FontChoice::Bundled);
        assert!(FontChoice::Bundled.is_bundled());
        assert!(!FontChoice::System.is_bundled());
        assert_eq!(FontChoice::Bundled.ui_family(), Some("Inter"));
        assert_eq!(FontChoice::Bundled.mono_family(), Some("JetBrains Mono"));
        assert_eq!(FontChoice::System.ui_family(), None);
        assert_eq!(FontChoice::System.mono_family(), None);
    }

    #[test]
    fn byte_font_terbundel_adalah_truetype_bila_ada() {
        // Berkas resmi yang sudah ditaruh wajib font sungguhan:
        // magic TrueType 0x00010000, koleksi 'ttcf', atau 'OTTO',
        // dan ukurannya masuk akal. Berkas yang belum ditaruh
        // byte-nya kosong dan dilewati pendaftaran, bukan karangan.
        for font in BUNDLED_FONTS {
            if !font.is_available() {
                continue;
            }
            assert!(
                font.bytes.len() > 50_000,
                "{} terlalu kecil: {} byte",
                font.file_name,
                font.bytes.len()
            );
            assert!(
                font.bytes.starts_with(&[0x00, 0x01, 0x00, 0x00])
                    || font.bytes.starts_with(b"ttcf")
                    || font.bytes.starts_with(b"OTTO"),
                "{} bukan berkas font yang dikenal",
                font.file_name
            );
        }
        assert_eq!(
            bundled_font_bytes().count(),
            BUNDLED_FONTS.iter().filter(|f| f.is_available()).count()
        );
        assert_eq!(
            bundled_fonts_available(),
            BUNDLED_FONTS.iter().all(|f| f.is_available())
        );
    }

    #[test]
    fn lisensi_ofl_ikut_terbundel() {
        for license in [INTER_LICENSE, JETBRAINS_MONO_LICENSE] {
            assert!(license.contains("SIL OPEN FONT LICENSE"));
            assert!(license.contains("Version 1.1"));
        }
    }
}
