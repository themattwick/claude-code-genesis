//! Ranking BM25 z synonimami i składanie fragmentów w jeden wynik na plik.
use crate::config::Config;
use crate::index::{FileEntry, Index, Posting};
use crate::synonyms::Synonyms;
use crate::text::normalize;

#[derive(Debug, Default)]
pub struct Filters {
    pub kind: Option<String>,
    pub status: Option<String>,
    pub tag: Option<String>,
}

#[derive(Debug, PartialEq)]
pub struct Hit {
    pub path: String,
    pub title: String,
    pub score: f32,
    pub text: String,
    pub links: Vec<String>,
}

/// Rozdziela fragmenty jednego pliku, między którymi pominięto tekst.
const GAP: &str = "\n[…]\n";

fn same(a: &str, b: &str) -> bool {
    a.trim().to_lowercase() == b.trim().to_lowercase()
}

impl Filters {
    fn accept(&self, file: &FileEntry) -> bool {
        self.kind.as_ref().is_none_or(|k| same(k, &file.kind))
            && self.status.as_ref().is_none_or(|s| same(s, &file.status))
            && self.tag.as_ref().is_none_or(|t| file.tags.iter().any(|x| same(x, t)))
    }
}

pub struct Searcher<'a> {
    index: &'a Index,
    config: &'a Config,
    synonyms: &'a Synonyms,
    average_length: f32,
}

impl<'a> Searcher<'a> {
    pub fn new(index: &'a Index, config: &'a Config, synonyms: &'a Synonyms) -> Searcher<'a> {
        let total: f64 = index.fragments.iter().map(|f| f.length as f64).sum();
        let average_length = (total / index.fragments.len().max(1) as f64).max(f64::from(f32::MIN_POSITIVE)) as f32;
        Searcher { index, config, synonyms, average_length }
    }

    fn add(&self, postings: &[Posting], weight: f32, scores: &mut [f32]) {
        let (k1, b) = (self.config.search.k1, self.config.search.b);
        let (n, df) = (self.index.fragments.len() as f32, postings.len() as f32);
        let idf = ((n - df + 0.5) / (df + 0.5) + 1.0).ln();
        for &(id, count) in postings {
            let relative_length = self.index.fragments[id as usize].length / self.average_length;
            scores[id as usize] += weight * idf * count * (k1 + 1.0) / (count + k1 * (1.0 - b + b * relative_length));
        }
    }

    /// Wszystkie pasujące fragmenty (numer, wynik) od najlepszego; remis rozstrzyga kolejność w indeksie.
    pub fn rank(&self, query: &str) -> Vec<(u32, f32)> {
        let normalized = normalize(query);
        let stripped = self.synonyms.strip_phrases(&normalized);
        let mut terms = self.config.text.terms(&stripped);
        if terms.is_empty() {
            terms = self.config.text.terms(&normalized);
        }
        let mut unique: Vec<String> = Vec::new();
        for term in terms {
            if !unique.contains(&term) {
                unique.push(term);
            }
        }
        let mut scores = vec![0.0; self.index.fragments.len()];
        for postings in unique.iter().filter_map(|t| self.index.postings(t)) {
            self.add(postings, 1.0, &mut scores);
        }
        self.add_synonyms(&stripped, &unique, &mut scores);
        let min_score = self.config.search.min_score;
        let mut ranked: Vec<(u32, f32)> = (0..).zip(scores).filter(|(_, s)| *s > min_score).collect();
        ranked.sort_unstable_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        ranked
    }

    fn add_synonyms(&self, query: &str, terms: &[String], scores: &mut [f32]) {
        let synonyms = &self.config.synonyms;
        if synonyms.weight == 0.0 {
            return;
        }
        for extra in self.synonyms.expand(query, terms, synonyms.min_match_chars) {
            if let Some(postings) = self.index.postings(&extra) {
                self.add(postings, synonyms.weight, scores);
                continue;
            }
            for (term, postings) in self.index.terms_with_prefix(&extra).take(synonyms.prefix_limit) {
                if !terms.contains(term) {
                    self.add(postings, synonyms.weight * synonyms.prefix_factor, scores);
                }
            }
        }
    }

    /// Najlepsze pliki; tekst wyniku to do `per_file` fragmentów w kolejności z pliku.
    pub fn search(&self, query: &str, filters: &Filters, top: usize) -> Vec<Hit> {
        let accepted: Vec<bool> = self.index.files.iter().map(|f| filters.accept(f)).collect();
        let ranked: Vec<(u32, f32)> =
            self.rank(query).into_iter().filter(|(id, _)| accepted[self.index.fragments[*id as usize].file as usize]).collect();
        let mut found: Vec<(u32, f32, Vec<u32>)> = Vec::new();
        for (place, &(id, score)) in ranked.iter().enumerate() {
            let file = self.index.fragments[id as usize].file;
            let in_pool = place < self.config.search.pool;
            if let Some((_, _, ids)) = found.iter_mut().find(|(f, _, _)| *f == file) {
                if in_pool && ids.len() < self.config.search.per_file {
                    ids.push(id);
                }
            } else if found.len() < top {
                found.push((file, score, vec![id]));
            } else if !in_pool {
                break;
            }
        }
        found.into_iter().map(|(file, score, ids)| self.hit(file, score, ids)).collect()
    }

    fn hit(&self, file: u32, score: f32, mut ids: Vec<u32>) -> Hit {
        ids.sort_unstable();
        let mut text = String::new();
        for (i, &id) in ids.iter().enumerate() {
            if i > 0 {
                text.push_str(if ids[i - 1] + 1 == id { "\n" } else { GAP });
            }
            text.push_str(&self.index.fragments[id as usize].text);
        }
        let entry = &self.index.files[file as usize];
        Hit { path: entry.path.clone(), title: entry.title.clone(), score, text, links: entry.links.clone() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::notes::{parse, Note};
    use std::path::Path;

    fn config() -> Config {
        Config::parse(include_str!("../brain-search.toml"), Path::new("")).unwrap()
    }

    fn notes(config: &Config) -> Vec<Note> {
        [
            ("a.md", "---\ntype: decision\nstatus: done\ntags: [Rust]\n---\n# Silnik\nPostanowiliśmy wybrać szybki silnik."),
            ("b.md", "---\ntype: bug\nstatus: active\ntags: [git]\n---\n# Awaria\nUsterka przy wypychaniu gałęzi projektowych."),
            ("c.md", "# Ogród\nOpis ogrodu, silnik kosiarki i projekty rabat."),
        ]
        .map(|(path, text)| parse(path, text, &config.fragments).unwrap())
        .into()
    }

    fn paths(config: &Config, query: &str, filters: &Filters) -> Vec<String> {
        let synonyms = Synonyms::parse(include_str!("../synonimy.toml"), &config.text).unwrap();
        let index = Index::build(notes(config), config);
        Searcher::new(&index, config, &synonyms).search(query, filters, 5).into_iter().map(|h| h.path).collect()
    }

    /// B2 i B3 w jednym zapytaniu: `błędy` trafia synonimem, a `projekt` dopiero po drugim przebiegu stemmera.
    #[test]
    fn synonyms_and_second_stemmer_pass_work_together() {
        let both = config();
        assert_eq!(paths(&both, "błędy", &Filters::default()), ["b.md"]);
        assert!(paths(&both, "projekt", &Filters::default()).contains(&"b.md".to_string()));

        let mut no_synonyms = config();
        no_synonyms.synonyms.weight = 0.0;
        assert!(paths(&no_synonyms, "błędy", &Filters::default()).is_empty());

        let mut one_pass = config();
        one_pass.text.stemmer_passes = 1;
        assert!(!paths(&one_pass, "projekt", &Filters::default()).contains(&"b.md".to_string()));
    }

    #[test]
    fn filters_narrow_results() {
        let c = config();
        let by = |kind: Option<&str>, status: Option<&str>, tag: Option<&str>| {
            paths(&c, "silnik", &Filters { kind: kind.map(Into::into), status: status.map(Into::into), tag: tag.map(Into::into) })
        };
        assert_eq!(by(None, None, None).len(), 2);
        assert_eq!(by(Some("decision"), None, None), ["a.md"]);
        assert_eq!(by(None, Some("done"), Some("rust")), ["a.md"]);
        assert!(by(Some("bug"), None, None).is_empty());
    }

    #[test]
    fn one_result_per_file_with_limited_fragments() {
        let c = config();
        let body: String = (0..9).map(|i| format!("## Część {i}\nkosmos {}\n", "wypełniacz ".repeat(120))).collect();
        let index = Index::build(vec![parse("duzy.md", &body, &c.fragments).unwrap()], &c);
        assert_eq!(index.fragments.len(), 9);
        let synonyms = Synonyms::default();
        let hits = Searcher::new(&index, &c, &synonyms).search("kosmos", &Filters::default(), 5);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].text.matches("kosmos").count(), 3);
    }

    #[test]
    fn query_without_searchable_words_finds_nothing() {
        assert!(paths(&config(), "czy to jest?", &Filters::default()).is_empty());
        assert!(paths(&config(), "?!", &Filters::default()).is_empty());
    }
}
