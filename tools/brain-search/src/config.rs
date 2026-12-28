//! Konfiguracja z `brain-search.toml`. Nie ma wartości domyślnych w kodzie: brak klucza to błąd.
use crate::error::{in_file, read_utf8, Result};
use crate::toml::{self, Table, Value};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Language {
    Polish,
    English,
}

#[derive(Debug, Clone)]
pub struct TextConfig {
    pub language: Language,
    pub stemmer_passes: usize,
    pub min_stem_chars: usize,
    pub min_token_chars: usize,
    pub consonant_alternations: bool,
    pub min_chars_cie: usize,
    pub min_chars_dzie: usize,
    pub min_chars_k: usize,
}

#[derive(Debug, Clone)]
pub struct Weights {
    pub title: f32,
    pub path: f32,
    pub tags: f32,
    pub summary: f32,
    pub body: f32,
}

#[derive(Debug, Clone)]
pub struct Fragments {
    pub min_chars: usize,
    pub max_chars: usize,
    pub whole_file_bytes: usize,
}

#[derive(Debug, Clone)]
pub struct SynonymConfig {
    pub file: PathBuf,
    pub weight: f32,
    pub prefix_factor: f32,
    pub prefix_limit: usize,
    pub min_match_chars: usize,
}

#[derive(Debug, Clone)]
pub struct SearchConfig {
    pub k1: f32,
    pub b: f32,
    pub top: usize,
    pub per_file: usize,
    pub pool: usize,
    pub min_score: f32,
    pub snippet_chars: usize,
}

#[derive(Debug, Clone)]
pub struct Config {
    pub text: TextConfig,
    pub weights: Weights,
    pub fragments: Fragments,
    pub exclude: Vec<String>,
    pub synonyms: SynonymConfig,
    pub search: SearchConfig,
}

impl Config {
    pub fn load(path: &Path) -> Result<Config> {
        let text = read_utf8(path)?;
        let dir = path.parent().unwrap_or(Path::new(""));
        Config::parse(&text, dir).map_err(|e| in_file(path, e))
    }

    /// `dir` to folder, względem którego liczona jest ścieżka pliku synonimów.
    pub fn parse(text: &str, dir: &Path) -> std::result::Result<Config, String> {
        let (table, sections) = toml::parse(text)?;
        let mut r = Reader { table };
        let config = Config {
            text: TextConfig {
                language: match r.string("", "language")?.as_str() {
                    "pl" => Language::Polish,
                    "en" => Language::English,
                    other => return Err(format!("language: nieobsługiwany język `{other}` (dozwolone: pl, en)")),
                },
                stemmer_passes: r.count("", "stemmer_passes", 0)?,
                min_stem_chars: r.count("stemmer", "min_stem_chars", 1)?,
                min_token_chars: r.count("stemmer", "min_token_chars", 1)?,
                consonant_alternations: r.boolean("stemmer", "consonant_alternations")?,
                min_chars_cie: r.count("stemmer", "min_chars_cie", 4)?,
                min_chars_dzie: r.count("stemmer", "min_chars_dzie", 5)?,
                min_chars_k: r.count("stemmer", "min_chars_k", 2)?,
            },
            weights: Weights {
                title: r.number("fields", "title")?,
                path: r.number("fields", "path")?,
                tags: r.number("fields", "tags")?,
                summary: r.number("fields", "summary")?,
                body: r.number("fields", "body")?,
            },
            fragments: Fragments {
                min_chars: r.count("fragments", "min_chars", 0)?,
                max_chars: r.count("fragments", "max_chars", 1)?,
                whole_file_bytes: r.count("fragments", "whole_file_bytes", 0)?,
            },
            exclude: r.list("exclude", "patterns")?,
            synonyms: SynonymConfig {
                file: dir.join(r.string("synonyms", "file")?),
                weight: r.number("synonyms", "weight")?,
                prefix_factor: r.number("synonyms", "prefix_factor")?,
                prefix_limit: r.count("synonyms", "prefix_limit", 0)?,
                min_match_chars: r.count("synonyms", "min_match_chars", 1)?,
            },
            search: SearchConfig {
                k1: r.number("bm25", "k1")?,
                b: r.number("bm25", "b")?,
                top: r.count("search", "top", 1)?,
                per_file: r.count("search", "per_file", 1)?,
                pool: r.count("search", "pool", 1)?,
                min_score: r.number("search", "min_score")?,
                snippet_chars: r.count("search", "snippet_chars", 0)?,
            },
        };
        r.finish(&sections)?;
        if config.search.b > 1.0 {
            return Err("bm25.b: wartość musi być w zakresie od 0 do 1".into());
        }
        if config.fragments.min_chars > config.fragments.max_chars {
            return Err("fragments: min_chars jest większe niż max_chars".into());
        }
        if config.exclude.iter().any(|p| p.trim_matches('/').is_empty()) {
            return Err("exclude.patterns: pusty wzorzec".into());
        }
        Ok(config)
    }

    /// Opis ustawień, od których zależy treść indeksu. Inny opis oznacza, że indeks trzeba zbudować ponownie.
    pub fn index_fingerprint(&self) -> String {
        format!("{:?}|{:?}|{:?}|{:?}", self.text, self.weights, self.fragments, self.exclude)
    }
}

/// Wyjmuje wartości z tabeli; to, co zostanie na końcu, jest nieznanym kluczem.
struct Reader {
    table: Table,
}

fn label(section: &str, key: &str) -> String {
    if section.is_empty() { key.to_string() } else { format!("{section}.{key}") }
}

impl Reader {
    fn take(&mut self, section: &str, key: &str) -> std::result::Result<Value, String> {
        self.table
            .remove(&(section.to_string(), key.to_string()))
            .ok_or_else(|| format!("brak klucza `{}`", label(section, key)))
    }

    fn string(&mut self, section: &str, key: &str) -> std::result::Result<String, String> {
        match self.take(section, key)? {
            Value::Str(s) if !s.trim().is_empty() => Ok(s),
            _ => Err(format!("{}: oczekiwano niepustego napisu", label(section, key))),
        }
    }

    fn boolean(&mut self, section: &str, key: &str) -> std::result::Result<bool, String> {
        match self.take(section, key)? {
            Value::Bool(b) => Ok(b),
            _ => Err(format!("{}: oczekiwano true albo false", label(section, key))),
        }
    }

    fn list(&mut self, section: &str, key: &str) -> std::result::Result<Vec<String>, String> {
        match self.take(section, key)? {
            Value::List(items) => Ok(items),
            _ => Err(format!("{}: oczekiwano tablicy napisów", label(section, key))),
        }
    }

    fn count(&mut self, section: &str, key: &str, min: usize) -> std::result::Result<usize, String> {
        match self.take(section, key)? {
            Value::Int(n) => usize::try_from(n).ok().filter(|&n| n >= min),
            _ => None,
        }
        .ok_or_else(|| format!("{}: oczekiwano liczby całkowitej od {min}", label(section, key)))
    }

    fn number(&mut self, section: &str, key: &str) -> std::result::Result<f32, String> {
        match self.take(section, key)? {
            Value::Int(n) => Some(n as f32),
            Value::Float(x) => Some(x as f32),
            _ => None,
        }
        .filter(|x| x.is_finite() && *x >= 0.0)
        .ok_or_else(|| format!("{}: oczekiwano liczby nieujemnej", label(section, key)))
    }

    fn finish(&self, sections: &[String]) -> std::result::Result<(), String> {
        const KNOWN: [&str; 7] = ["stemmer", "bm25", "fields", "synonyms", "search", "fragments", "exclude"];
        if let Some((section, key)) = self.table.keys().next() {
            return Err(format!("nieznany klucz `{}`", label(section, key)));
        }
        match sections.iter().find(|s| !KNOWN.contains(&s.as_str())) {
            Some(unknown) => Err(format!("nieznana sekcja [{unknown}]")),
            None => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHIPPED: &str = include_str!("../brain-search.toml");

    fn error_after(from: &str, to: &str) -> String {
        assert!(SHIPPED.contains(from), "wzorca nie ma w konfiguracji: {from}");
        Config::parse(&SHIPPED.replacen(from, to, 1), Path::new("")).unwrap_err()
    }

    #[test]
    fn shipped_config_combines_b2_and_b3() {
        let c = Config::parse(SHIPPED, Path::new("cfg")).unwrap();
        assert_eq!(c.text.language, Language::Polish);
        assert_eq!(c.text.stemmer_passes, 2);
        assert!(c.synonyms.weight > 0.0);
        assert_eq!(c.synonyms.file, Path::new("cfg/synonimy.toml"));
        assert_eq!((c.fragments.min_chars, c.fragments.max_chars, c.fragments.whole_file_bytes), (300, 2400, 6144));
        assert_eq!(c.search.per_file, 3);
    }

    #[test]
    fn bad_configuration_is_an_error() {
        assert!(error_after("k1 = 1.2", "k1 = 1.2\nk2 = 1").contains("nieznany klucz `bm25.k2`"));
        assert!(error_after("k1 = 1.2", "").contains("brak klucza `bm25.k1`"));
        assert!(error_after("k1 = 1.2", "k1 = \"1.2\"").contains("bm25.k1"));
        assert!(error_after("k1 = 1.2", "k1 = -1").contains("bm25.k1"));
        assert!(error_after("b = 0.75", "b = 1.5").contains("bm25.b"));
        assert!(error_after("\"pl\"", "\"de\"").contains("language"));
        assert!(error_after("min_chars = 300", "min_chars = 9000").contains("min_chars"));
        assert!(error_after("[exclude]", "[inne]\n[exclude]").contains("nieznana sekcja"));
    }

    #[test]
    fn fingerprint_follows_index_settings_only() {
        let base = Config::parse(SHIPPED, Path::new("")).unwrap().index_fingerprint();
        let with = |a: &str, b: &str| Config::parse(&SHIPPED.replacen(a, b, 1), Path::new("")).unwrap().index_fingerprint();
        assert_ne!(base, with("stemmer_passes = 2", "stemmer_passes = 1"));
        assert_eq!(base, with("k1 = 1.2", "k1 = 1.5"));
    }
}
