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

fn is_word_char(ch: char) -> bool {
    ch.is_alphanumeric() || ch == '_'
}

fn satisfies_whole_word(text: &str, range: &Range<usize>) -> bool {
    let Some(matched) = text.get(range.clone()) else {
        return false;
    };
    let start_ok = match matched.chars().next() {
        Some(first) if is_word_char(first) => text[..range.start]
            .chars()
            .next_back()
            .is_none_or(|prev| !is_word_char(prev)),
        _ => true,
    };
    let end_ok = match matched.chars().next_back() {
        Some(last) if is_word_char(last) => text[range.end..]
            .chars()
            .next()
            .is_none_or(|next| !is_word_char(next)),
        _ => true,
    };
    start_ok && end_ok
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

    /// Mengompilasi pola pencarian menjadi [`regex::Regex`] bila pola tidak kosong.
    pub fn compile_regex(&self) -> Result<Option<regex::Regex>, FindError> {
        if self.pattern.is_empty() {
            return Ok(None);
        }
        let source = if self.use_regex {
            // Untuk regex dengan whole_word, validasi batas kata dilakukan
            // manual pada teks yang cocok agar pola berawalan/berakhiran
            // non-word (mis. `\$foo`, `@tag`, `foo-bar`) tetap bekerja.
            self.pattern.clone()
        } else {
            let escaped = regex::escape(&self.pattern);
            if self.whole_word {
                let starts_word = self.pattern.chars().next().is_some_and(is_word_char);
                let ends_word = self.pattern.chars().next_back().is_some_and(is_word_char);
                match (starts_word, ends_word) {
                    (true, true) => format!(r"\b(?:{escaped})\b"),
                    (true, false) => format!(r"\b(?:{escaped})"),
                    (false, true) => format!(r"(?:{escaped})\b"),
                    (false, false) => escaped,
                }
            } else {
                escaped
            }
        };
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

    pub(crate) fn search_with_regex(
        &mut self,
        text: &str,
        query: FindQuery,
        compiled: Option<&regex::Regex>,
        from_byte: usize,
    ) {
        self.matches = match compiled {
            Some(regex) => find_all_with_regex(text, &query, regex),
            None => Vec::new(),
        };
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

/// Mencari semua kecocokan `query` di `text` memakai regex yang sudah
/// dikompilasi. Menangani kecocokan panjang-nol dengan maju satu
/// karakter UTF-8 secara aman tanpa mengabaikan atau berputar tak terbatas.
pub fn find_all_with_regex(
    text: &str,
    query: &FindQuery,
    compiled: &regex::Regex,
) -> Vec<FindMatch> {
    let manual_whole_word = query.whole_word && query.use_regex;
    let mut matches = Vec::new();
    let mut cursor = 0_usize;
    while cursor <= text.len() {
        let Some(found) = compiled.find_at(text, cursor) else {
            break;
        };
        let range = found.range();
        let whole_ok = !manual_whole_word || satisfies_whole_word(text, &range);
        if range.start == range.end {
            if whole_ok {
                matches.push(FindMatch {
                    range: range.clone(),
                    text: String::new(),
                });
            }
            if range.end >= text.len() {
                break;
            }
            let step = text[range.end..].chars().next().map_or(1, char::len_utf8);
            cursor = range.end + step;
        } else if whole_ok {
            matches.push(FindMatch {
                range: range.clone(),
                text: found.as_str().to_owned(),
            });
            cursor = range.end;
        } else {
            if range.start >= text.len() {
                break;
            }
            let step = text[range.start..].chars().next().map_or(1, char::len_utf8);
            cursor = range.start + step;
        }
    }
    matches
}

/// Mencari semua kecocokan `query` di `text`, tidak tumpang tindih
/// dan terurut menaik.
pub fn find_all(text: &str, query: &FindQuery) -> Result<Vec<FindMatch>, FindError> {
    let Some(compiled) = query.compile_regex()? else {
        return Ok(Vec::new());
    };
    Ok(find_all_with_regex(text, query, &compiled))
}

/// Menghitung teks pengganti untuk satu kecocokan memakai regex yang
/// sudah dikompilasi agar loop `replace_all` tidak mengompilasi ulang pola.
pub fn expand_replacement_with_regex(
    text: &str,
    query: &FindQuery,
    compiled: &regex::Regex,
    found: &FindMatch,
    replacement: &str,
) -> String {
    if !query.use_regex {
        return replacement.to_owned();
    }
    let slice = text.get(found.range.clone()).unwrap_or("");
    match compiled.captures(slice) {
        Some(captures) => {
            let mut expanded = String::new();
            captures.expand(replacement, &mut expanded);
            expanded
        }
        None => replacement.to_owned(),
    }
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
    let Some(compiled) = query.compile_regex()? else {
        return Ok(replacement.to_owned());
    };
    Ok(expand_replacement_with_regex(
        text,
        query,
        &compiled,
        found,
        replacement,
    ))
}

/// Mengganti semua kecocokan `query` di `text` memakai satu kompilasi
/// regex. Mengembalikan `(teks_baru, jumlah_penggantian)`.
pub fn replace_all_with_regex(
    text: &str,
    query: &FindQuery,
    compiled: &regex::Regex,
    replacement: &str,
) -> (String, usize) {
    let matches = find_all_with_regex(text, query, compiled);
    if matches.is_empty() {
        return (text.to_owned(), 0);
    }
    let mut output = String::with_capacity(text.len());
    let mut cursor = 0_usize;
    for found in &matches {
        output.push_str(&text[cursor..found.range.start]);
        let expanded = expand_replacement_with_regex(text, query, compiled, found, replacement);
        output.push_str(&expanded);
        cursor = found.range.end;
    }
    output.push_str(&text[cursor..]);
    (output, matches.len())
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

    #[test]
    fn whole_word_with_non_word_edges() {
        let text = "a $foo $foobar foo-bar xfoo-bar foo-barx @tag @tag2";
        let dollar = find_all(text, &FindQuery::literal("$foo").whole_word(true)).unwrap();
        assert_eq!(dollar.len(), 1);
        assert_eq!(dollar[0].range, 2..6);

        let dollar_re = find_all(text, &FindQuery::regex(r"\$foo").whole_word(true)).unwrap();
        assert_eq!(dollar_re.len(), 1);
        assert_eq!(dollar_re[0].range, 2..6);

        let hyphen = find_all(text, &FindQuery::literal("foo-bar").whole_word(true)).unwrap();
        assert_eq!(hyphen.len(), 1);
        assert_eq!(hyphen[0].range, 15..22);

        let hyphen_re = find_all(text, &FindQuery::regex(r"foo-bar").whole_word(true)).unwrap();
        assert_eq!(hyphen_re.len(), 1);
        assert_eq!(hyphen_re[0].range, 15..22);

        let tag = find_all(text, &FindQuery::literal("@tag").whole_word(true)).unwrap();
        assert_eq!(tag.len(), 1);
        assert_eq!(tag[0].range, 41..45);

        let tag_re = find_all(text, &FindQuery::regex(r"@tag").whole_word(true)).unwrap();
        assert_eq!(tag_re.len(), 1);
        assert_eq!(tag_re[0].range, 41..45);
    }

    #[test]
    fn zero_length_regex_match_advances_utf8_safely() {
        let text = "a\né";
        let matches = find_all(text, &FindQuery::regex(r"^")).unwrap();
        assert_eq!(matches.len(), 2);
        assert_eq!(matches[0].range, 0..0);
        assert_eq!(matches[1].range, 2..2);

        let star = find_all("é", &FindQuery::regex(r"a*")).unwrap();
        assert_eq!(star.len(), 2);
        assert_eq!(star[0].range, 0..0);
        assert_eq!(star[1].range, 2..2);

        let q = FindQuery::regex(r"^");
        let compiled = q.compile_regex().unwrap().unwrap();
        let (replaced, count) = replace_all_with_regex(text, &q, &compiled, "> ");
        assert_eq!(count, 2);
        assert_eq!(replaced, "> a\n> é");
    }
}
