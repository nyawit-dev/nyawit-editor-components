//! Pendaftaran dan pemilihan font iced dari tema.
//!
//! Tema bawaan memakai font terbundel Inter (UI) dan JetBrains Mono
//! (mono); [`Theme::with_system_fonts`] mengembalikan ke font sistem.
//! Byte font-nya ada di `nyawit_editor_theme::fonts` (SIL OFL 1.1).
//!
//! Ada dua jalur pendaftaran resmi iced 0.14, pilih salah satu:
//!
//! 1. **Saat boot (disarankan)** — daftarkan tiap byte ke builder
//!    aplikasi dan jadikan Inter font bawaan:
//!
//!    ```text
//!    let mut app = iced::application(boot, update, view);
//!    for bytes in nyawit_components::fonts::registration_bytes(&theme) {
//!        app = app.font(bytes);
//!    }
//!    let app = app.default_font(nyawit_components::fonts::ui_font(&theme));
//!    ```
//!
//! 2. **Saat runtime** — [`load_bundled_fonts`] mengembalikan `Task`
//!    `iced::font::load` untuk semua byte terbundel; jalankan dari
//!    `update`/`boot` aplikasi. Berguna bila pilihan font baru
//!    diketahui setelah aplikasi berjalan.
//!
//! Bila berkas font resmi belum ditaruh di aset tema
//! (`bundled_fonts_available() == false`), kedua jalur tidak
//! mendaftarkan apa pun dan [`ui_font`]/[`mono_font`] jatuh ke font
//! sistem, persis seperti mode [`FontChoice::System`].

use iced::font::{Family, Style, Weight};
use iced::Font;
use nyawit_editor_theme::fonts::bundled_font_bytes;
use nyawit_editor_theme::{FontChoice, Theme};

pub use nyawit_editor_theme::fonts::{
    BundledFont, BUNDLED_FONTS, INTER_FAMILY, JETBRAINS_MONO_FAMILY,
};

/// Apakah tema ini benar-benar akan memakai font terbundel:
/// pilihannya terbundel **dan** berkas resminya ada.
pub fn uses_bundled_fonts(theme: &Theme) -> bool {
    theme.font_choice.is_bundled() && family_available(INTER_FAMILY)
}

/// Apakah famili terbundel ini benar-benar ada berkasnya. Ketersediaan
/// dinilai per famili: Inter yang ada tetap dipakai walau berkas
/// JetBrains Mono belum ditaruh, dan sebaliknya.
fn family_available(family: &str) -> bool {
    BUNDLED_FONTS
        .iter()
        .any(|font| font.family == family && font.is_available())
}

/// Byte font yang harus didaftarkan untuk tema ini saat boot
/// (`Application::font` per byte). Kosong untuk font sistem atau
/// bila berkas terbundel belum ada.
pub fn registration_bytes(theme: &Theme) -> Vec<&'static [u8]> {
    if theme.font_choice.is_bundled() {
        bundled_font_bytes().collect()
    } else {
        Vec::new()
    }
}

/// `Task` memuat semua font terbundel saat runtime lewat
/// `iced::font::load`. Untuk font sistem / berkas belum ada,
/// task-nya kosong dan langsung selesai.
pub fn load_bundled_fonts<Message: Send + 'static>(theme: &Theme) -> iced::Task<Message> {
    iced::Task::batch(
        registration_bytes(theme)
            .into_iter()
            .map(|bytes| iced::font::load(bytes).discard()),
    )
}

/// Font UI tema: Inter bila terbundel dan tersedia, selain itu
/// sans-serif sistem.
pub fn ui_font(theme: &Theme) -> Font {
    ui_font_styled(theme, Weight::Normal, Style::Normal)
}

/// Font UI tema dengan bobot dan gaya tertentu. Bobot yang tidak
/// terbundel (mis. Thin) diserahkan ke pencocokan font iced, yang
/// memilih bobot terdekat dari famili yang sama.
pub fn ui_font_styled(theme: &Theme, weight: Weight, style: Style) -> Font {
    Font {
        family: match theme.font_choice.ui_family() {
            Some(name) if family_available(name) => Family::Name(name),
            _ => Family::SansSerif,
        },
        weight,
        style,
        ..Font::DEFAULT
    }
}

/// Font mono tema: JetBrains Mono bila terbundel dan tersedia,
/// selain itu monospace sistem.
pub fn mono_font(theme: &Theme) -> Font {
    mono_font_styled(theme, Weight::Normal, Style::Normal)
}

/// Font mono tema dengan bobot dan gaya tertentu.
pub fn mono_font_styled(theme: &Theme, weight: Weight, style: Style) -> Font {
    Font {
        family: match theme.font_choice.mono_family() {
            Some(name) if family_available(name) => Family::Name(name),
            _ => Family::Monospace,
        },
        weight,
        style,
        ..Font::DEFAULT
    }
}

/// Pilihan font tema saat ini (terbundel atau sistem), tanpa
/// mempertimbangkan ketersediaan berkas.
pub fn font_choice(theme: &Theme) -> FontChoice {
    theme.font_choice
}

#[cfg(test)]
mod tests {
    use super::*;
    use nyawit_editor_theme::fonts::bundled_fonts_available;

    #[test]
    fn font_sistem_tidak_mendaftarkan_byte() {
        let theme = Theme::hutan_malam().with_system_fonts();
        assert!(registration_bytes(&theme).is_empty());
        assert!(!uses_bundled_fonts(&theme));
        assert_eq!(ui_font(&theme).family, Family::SansSerif);
        assert_eq!(mono_font(&theme).family, Family::Monospace);
        assert_eq!(font_choice(&theme), FontChoice::System);
    }

    #[test]
    fn font_terbundel_konsisten_dengan_ketersediaan_berkas() {
        let theme = Theme::hutan_malam();
        assert_eq!(font_choice(&theme), FontChoice::Bundled);
        if bundled_fonts_available() {
            assert!(uses_bundled_fonts(&theme));
            assert_eq!(registration_bytes(&theme).len(), BUNDLED_FONTS.len());
            assert_eq!(ui_font(&theme).family, Family::Name(INTER_FAMILY));
            assert_eq!(
                mono_font(&theme).family,
                Family::Name(JETBRAINS_MONO_FAMILY)
            );
        } else {
            // Berkas resmi belum ditaruh: jatuh ke sistem, jujur.
            assert!(!uses_bundled_fonts(&theme));
            assert!(registration_bytes(&theme).is_empty());
            assert_eq!(ui_font(&theme).family, Family::SansSerif);
            assert_eq!(mono_font(&theme).family, Family::Monospace);
        }
        // Bobot/gaya diteruskan apa pun sumber font-nya.
        let tebal = ui_font_styled(&theme, Weight::Semibold, Style::Italic);
        assert_eq!(tebal.weight, Weight::Semibold);
        assert_eq!(tebal.style, Style::Italic);
    }
}
