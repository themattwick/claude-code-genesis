//! Synonimy i frazy pomijane z pliku TOML: `[grupy]` z tablicami haseł i `[pomijane]` z tablicą `frazy`.
use crate::config::{SynonymConfig, TextConfig};
use crate::error::{in_file, read_utf8, Result};
use crate::text::{normalize, words};
use crate::toml::{self, Value};

/// Jedno hasło grupy, np. „decyzj” albo „parse error”.
#[derive(Debug)]
struct Entry {
    /// Słowa hasła bez stemmingu: początki słów w pytaniu i w indeksie.
    roots: Vec<String>,
    /// Terminy indeksu dla hasła.
    stems: Vec<String>,
}

#[derive(Debug, Default)]
pub struct Synonyms {
    groups: Vec<Vec<Entry>>,
    phrases: Vec<String>,
}

impl Synonyms {
    pub fn load(config: &SynonymConfig, text: &TextConfig) -> Result<Synonyms> {
        let content = read_utf8(&config.file)?;
        Synonyms::parse(&content, text).map_err(|e| in_file(&config.file, e))
    }

    pub fn parse(content: &str, text: &TextConfig) -> std::result::Result<Synonyms, String> {
        let (table, sections) = toml::parse(content)?;
        if let Some(unknown) = sections.iter().find(|s| !["grupy", "pomijane"].contains(&s.as_str())) {
            return Err(format!("unknown section [{unknown}]"));
        }
        let mut out = Synonyms::default();
        for ((section, key), value) in table {
            let Value::List(items) = value else {
                return Err(format!("`{key}`: expected an array of strings"));
            };
            let normalized: Vec<String> = items.iter().map(|i| normalize(i)).collect();
            if normalized.iter().any(|i| words(i).is_empty()) {
                return Err(format!("`{key}`: entry without letters or digits"));
            }
            match (section.as_str(), key.as_str()) {
                ("grupy", _) if normalized.len() < 2 => return Err(format!("`{key}`: a group needs at least 2 entries")),
                ("grupy", _) => out.groups.push(normalized.iter().map(|i| Entry::new(i, text)).collect()),
                ("pomijane", "frazy") => out.phrases = normalized,
                _ => return Err(format!("unknown key `{key}`")),
            }
        }
        // Dłuższa fraza najpierw, żeby krótsza nie zostawiła jej resztek.
        out.phrases.sort_by_key(|p| std::cmp::Reverse(p.len()));
        Ok(out)
    }

    /// Usuwa z pytania (po `normalize`) frazy pomijane, tylko na granicach słów.
    pub fn strip_phrases(&self, query: &str) -> String {
        self.phrases.iter().fold(query.to_string(), |q, phrase| remove_phrase(&q, phrase))
    }

    /// Terminy do dołączenia do pytania. `query` to pytanie po `normalize`, `terms` to jego terminy.
    pub fn expand(&self, query: &str, terms: &[String], min_match_chars: usize) -> Vec<String> {
        let query_words = words(query);
        let mut out: Vec<String> = Vec::new();
        for group in self.groups.iter().filter(|g| g.iter().any(|e| e.matches(&query_words, min_match_chars))) {
            for term in group.iter().flat_map(|e| e.stems.iter().chain(&e.roots)) {
                if !terms.contains(term) && !out.contains(term) {
                    out.push(term.clone());
                }
            }
        }
        out
    }
}

impl Entry {
    fn new(normalized: &str, text: &TextConfig) -> Entry {
        let roots = words(normalized).into_iter().filter(|w| w.chars().count() >= text.min_token_chars).collect();
        Entry { roots, stems: text.terms(normalized) }
    }

    /// Każde słowo hasła musi mieć w pytaniu słowo o tym początku (albo odwrotnie, gdy słowo pytania jest dość długie).
    fn matches(&self, query_words: &[String], min_match_chars: usize) -> bool {
        !self.roots.is_empty()
            && self.roots.iter().all(|root| {
                query_words
                    .iter()
                    .any(|w| w.starts_with(root.as_str()) || (w.chars().count() >= min_match_chars && root.starts_with(w.as_str())))
            })
    }
}

fn remove_phrase(query: &str, phrase: &str) -> String {
    let mut out = String::with_capacity(query.len());
    let mut from = 0;
    while let Some(found) = query[from..].find(phrase) {
        let (start, end) = (from + found, from + found + phrase.len());
        let before = query[..start].chars().next_back();
        let after = query[end..].chars().next();
        out.push_str(&query[from..start]);
        let is_whole = ![before, after].iter().flatten().any(|c| c.is_alphanumeric());
        out.push_str(if is_whole { " " } else { phrase });
        from = end;
    }
    out.push_str(&query[from..]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    use std::path::Path;

    fn text_config() -> TextConfig {
        Config::parse(include_str!("../brain-search.toml"), Path::new("")).unwrap().text
    }

    fn shipped() -> Synonyms {
        Synonyms::parse(include_str!("../synonimy.toml"), &text_config()).unwrap()
    }

    fn expand(query: &str) -> Vec<String> {
        let q = normalize(query);
        shipped().expand(&q, &text_config().terms(&q), 4)
    }

    #[test]
    fn inflected_query_word_triggers_its_group() {
        assert!(expand("jaka była decyzję w sprawie").contains(&"decision".to_string()));
        assert!(expand("błędów").contains(&"bug".to_string()));
        assert!(expand("krowa").is_empty());
    }

    #[test]
    fn multi_word_entry_needs_all_its_words() {
        assert!(expand("kopia zapasowa").contains(&"backup".to_string()));
        assert!(!expand("kopia pliku").contains(&"backup".to_string()));
    }

    #[test]
    fn phrases_with_diacritics_are_removed_on_word_boundaries() {
        let s = shipped();
        assert_eq!(s.strip_phrases(&normalize("Następne kroki misji")).trim(), "misji");
        assert_eq!(s.strip_phrases("co dalejsze"), "co dalejsze");
    }

    #[test]
    fn damaged_file_is_an_error() {
        for bad in ["[grupy]\na = [\"x\"]", "[grupy]\na = \"x\"", "[inne]", "[pomijane]\nx = [\"a\"]", "[grupy]\na = [\"\", \"b\"]", "a = [\"b\", \"c\"]"] {
            assert!(Synonyms::parse(bad, &text_config()).is_err(), "powinno być błędem: {bad:?}");
        }
    }
}
