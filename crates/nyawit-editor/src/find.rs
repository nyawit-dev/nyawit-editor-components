//! Cari dan ganti teks atau regex di dalam dokumen editor.
//!
//! Mesin regex memakai crate `regex` (MIT/Apache-2.0): matang, aman
//! dari backtracking katastrofik, dan mendukung grup tangkapan untuk
//! ekspansi `$1` pada teks pengganti.

use std::fmt;
use std::ops::Range;

/// Pengaturan satu pencarian.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FindQuery {
    /// Pola yang dicari: teks harfiah atau regex menurut `use_regex`.
    pub pattern: String,
    /// Apakah pola diperlakukan sebagai regex.
    pub use_regex: bool,
    /// Apakah pencarian peka huruf besar/kecil.
    pub case_sensitive: bool,
    /// Apakah hanya kata utuh yang cocok.
    pub whole_word: bool,
}

impl FindQuery {
    /// Pencarian teks harfiah peka huruf.
    pub fn literal(pattern: impl Into<String>) -> Self {
        Self {
            pattern: pattern.into(),
            use_regex: false,
            case_sensitive: true,
            whole_word: false,
        }
    }

    /// Pencarian regex peka huruf.
    pub fn regex(pattern: impl Into<String>) -> Self {
        Self {
            pattern: pattern.into(),
            use_regex: true,
            case_sensitive: true,
            whole_word: false,
        }
    }

    /// Builder: atur kepekaan huruf.
    pub fn case_sensitive(mut self, value: bool) -> Self {
        self.case_sensitive = value;
        self
    }

    /// Builder: atur mode kata utuh.
    pub fn whole_word(mut self, value: bool) -> Self {
        self.whole_word = value;
        self
    }

    /// Builder: atur mode regex.
    pub fn use_regex(mut self, value: bool) -> Self {
        self.use_regex = value;
        self
    }

    fn compile(&self) -> Result<Option<regex::Regex>, FindError> {
        if self.pattern.is_empty() {
            return Ok(None);
        }
        let mut source = if self.use_regex {
            self.pattern.clone()
        } else {
            regex::escape(&self.pattern)
        };
        if self.whole_word {
            source = format!(r"\b(?:{source})\b");
        }
        regex::RegexBuilder::new(&source)
            .case_insensitive(!self.case_sensitive)
            .multi_line(true)
            .build()
            .map(Some)
            .map_err(|error| FindError::InvalidRegex(error.to_string()))
    }
}

/// Kesalahan pencarian.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FindError {
    /// Pola regex tidak valid.
    InvalidRegex(String),
}

impl fmt::Display for FindError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidRegex(message) => write!(f, "regex tidak valid: {message}"),
        }
    }
}

impl std::error::Error for FindError {}

/// Satu kecocokan pencarian beserta ekspansi penggantinya.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FindMatch {
    /// Range byte kecocokan di dokumen.
    pub range: Range<usize>,
    /// Teks kecocokan.
    pub text: String,
}

/// Hasil pencarian yang disimpan editor: kueri, semua kecocokan untuk
/// highlight, dan kecocokan aktif untuk navigasi melingkar.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FindState {
    query: Option<FindQuery>,
    matches: Vec<FindMatch>,
    current: Option<usize>,
}

impl FindState {
    /// State pencarian kosong.
    pub fn new() -> Self {
        Self::default()
    }

    /// Kueri aktif, bila ada.
    pub fn query(&self) -> Option<&FindQuery> {
        self.query.as_ref()
    }

    /// Semua kecocokan saat ini, terurut menurut posisi.
    pub fn matches(&self) -> &[FindMatch] {
        &self.matches
    }

    /// Range semua kecocokan, untuk highlight di widget iced CodeEditor.
    pub fn match_ranges(&self) -> Vec<Range<usize>> {
        self.matches
            .iter()
            .map(|found| found.range.clone())
            .collect()
    }

    /// Jumlah kecocokan.
    pub fn match_count(&self) -> usize {
        self.matches.len()
    }

    /// Indeks kecocokan aktif berbasis nol.
    pub fn current_index(&self) -> Option<usize> {
        self.current
    }

    /// Kecocokan aktif, bila ada.
    pub fn current_match(&self) -> Option<&FindMatch> {
        self.current.and_then(|index| self.matches.get(index))
    }

    /// Label penghitung seperti `3/10` atau `0/0`.
    pub fn counter_label(&self) -> String {
        match self.current {
            Some(index) => format!("{}/{}", index + 1, self.matches.len()),
            None => format!("0/{}", self.matches.len()),
        }
    }

    /// Mengosongkan pencarian.
    pub fn clear(&mut self) {
        self.query = None;
        self.matches.clear();
        self.current = None;
    }

    /// Mencari semua kecocokan `query` di `text`; kecocokan aktif
    /// adalah yang pertama pada atau sesudah `from_byte`, melingkar
    /// ke awal bila tidak ada. Mengembalikan jumlah kecocokan.
    pub fn search(
        &mut self,
        text: &str,
        query: FindQuery,
        from_byte: usize,
    ) -> Result<usize, FindError> {
        self.matches = find_all(text, &query)?;
        self.query = Some(query);
        self.current = if self.matches.is_empty() {
            None
        } else {
            Some(
                self.matches
                    .iter()
                    .position(|found| found.range.start >= from_byte)
                    .unwrap_or(0),
            )
        };
        Ok(self.matches.len())
    }

    /// Pindah ke kecocokan berikutnya, melingkar sesudah yang terakhir.
    pub fn next_match(&mut self) -> Option<&FindMatch> {
        if self.matches.is_empty() {
            self.current = None;
            return None;
        }
        self.current = Some(match self.current {
            Some(index) => (index + 1) % self.matches.len(),
            None => 0,
        });
        self.current_match()
    }

    /// Pindah ke kecocokan sebelumnya, melingkar sebelum yang pertama.
    pub fn previous_match(&mut self) -> Option<&FindMatch> {
        if self.matches.is_empty() {
            self.current = None;
            return None;
        }
        self.current = Some(match self.current {
            Some(0) | None => self.matches.len() - 1,
            Some(index) => index - 1,
        });
        self.current_match()
    }

    pub(crate) fn set_matches(&mut self, matches: Vec<FindMatch>, current: Option<usize>) {
        self.matches = matches;
        self.current = if self.matches.is_empty() {
            None
        } else {
            Some(current.unwrap_or(0).min(self.matches.len() - 1))
        };
    }
}

/// Mencari semua kecocokan `query` di `text`, tidak tumpang tindih
/// dan terurut menaik.
pub fn find_all(text: &str, query: &FindQuery) -> Result<Vec<FindMatch>, FindError> {
    let Some(compiled) = query.compile()? else {
        return Ok(Vec::new());
    };
    Ok(compiled
        .find_iter(text)
        .filter(|found| found.start() < found.end())
        .map(|found| FindMatch {
            range: found.range(),
            text: found.as_str().to_owned(),
        })
        .collect())
}

/// Menghitung teks pengganti untuk satu kecocokan.
///
/// Pada mode regex, `$1` dan `${nama}` mengembang ke grup tangkapan;
/// pada mode harfiah teks pengganti dipakai apa adanya.
pub fn expand_replacement(
    text: &str,
    query: &FindQuery,
    found: &FindMatch,
    replacement: &str,
) -> Result<String, FindError> {
    if !query.use_regex {
        return Ok(replacement.to_owned());
    }
    let Some(compiled) = query.compile()? else {
        return Ok(replacement.to_owned());
    };
    let slice = text.get(found.range.clone()).unwrap_or("");
    match compiled.captures(slice) {
        Some(captures) => {
            let mut expanded = String::new();
            captures.expand(replacement, &mut expanded);
            Ok(expanded)
        }
        None => Ok(replacement.to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn literal_case_and_whole_word() {
        let text = "pohon Pohon pohonan pohon";
        assert_eq!(
            find_all(text, &FindQuery::literal("pohon")).unwrap().len(),
            3
        );
        assert_eq!(
            find_all(text, &FindQuery::literal("pohon").case_sensitive(false))
                .unwrap()
                .len(),
            4
        );
        assert_eq!(
            find_all(text, &FindQuery::literal("pohon").whole_word(true))
                .unwrap()
                .len(),
            2
        );
    }

    #[test]
    fn regex_groups_and_expansion() {
        let text = "pohon 12, sawit 3";
        let query = FindQuery::regex(r"(\w+) (\d+)");
        let matches = find_all(text, &query).unwrap();
        assert_eq!(matches.len(), 2);
        assert_eq!(
            expand_replacement(text, &query, &matches[0], "$2 $1").unwrap(),
            "12 pohon"
        );
        assert!(find_all(text, &FindQuery::regex("(")).is_err());
    }

    #[test]
    fn navigation_wraps() {
        let mut state = FindState::new();
        state.search("a a a", FindQuery::literal("a"), 2).unwrap();
        assert_eq!(state.counter_label(), "2/3");
        assert_eq!(state.next_match().unwrap().range, 4..5);
        assert_eq!(state.next_match().unwrap().range, 0..1);
        assert_eq!(state.previous_match().unwrap().range, 4..5);
    }
}
