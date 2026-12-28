//! Indeks odwrócony: fragmenty notatek, terminy i ważone liczności.
use crate::config::Config;
use crate::notes::Note;
use std::collections::{BTreeMap, HashMap};

#[derive(Debug, Clone, PartialEq, Default)]
pub struct FileEntry {
    pub path: String,
    pub title: String,
    pub kind: String,
    pub status: String,
    pub tags: Vec<String>,
    pub links: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Fragment {
    /// Numer pliku w `Index::files`.
    pub file: u32,
    /// Kolejność w pliku.
    pub order: u32,
    pub text: String,
    /// Suma ważonych terminów, czyli długość w sensie BM25.
    pub length: f32,
}

/// (numer fragmentu, ważona liczność terminu)
pub type Posting = (u32, f32);

#[derive(Debug, PartialEq, Default)]
pub struct Index {
    pub fingerprint: String,
    pub files: Vec<FileEntry>,
    pub fragments: Vec<Fragment>,
    /// Terminy posortowane rosnąco, bez powtórzeń.
    pub terms: Vec<(String, Vec<Posting>)>,
}

impl Index {
    pub fn build(notes: Vec<Note>, config: &Config) -> Index {
        let mut index = Index { fingerprint: config.index_fingerprint(), ..Index::default() };
        let mut postings: BTreeMap<String, Vec<Posting>> = BTreeMap::new();
        let weights = &config.weights;
        for note in notes {
            let file = index.files.len() as u32;
            // Pola wspólne dla całego pliku liczą się w każdym fragmencie, streszczenie tylko w pierwszym.
            let shared = [
                (weights.title, config.text.terms(&note.title)),
                (weights.path, config.text.terms(&note.path)),
                (weights.tags, config.text.terms(&note.tags.join(" "))),
            ];
            let summary = (weights.summary, config.text.terms(&note.summary));
            for (order, body) in note.fragments.iter().enumerate() {
                let own = (weights.body, config.text.terms(body));
                let first = (order == 0).then_some(&summary);
                let mut counts: HashMap<&str, f32> = HashMap::new();
                let mut length = 0.0;
                for (weight, terms) in shared.iter().chain(first).chain([&own]).filter(|(w, _)| *w > 0.0) {
                    length += weight * terms.len() as f32;
                    for term in terms {
                        *counts.entry(term).or_insert(0.0) += weight;
                    }
                }
                let id = index.fragments.len() as u32;
                for (term, count) in counts {
                    match postings.get_mut(term) {
                        Some(list) => list.push((id, count)),
                        None => {
                            postings.insert(term.to_string(), vec![(id, count)]);
                        }
                    }
                }
                let text = if order == 0 && !note.summary.is_empty() { format!("{}\n{}", note.summary, body) } else { body.clone() };
                index.fragments.push(Fragment { file, order: order as u32, text, length });
            }
            index.files.push(FileEntry {
                path: note.path,
                title: note.title,
                kind: note.kind,
                status: note.status,
                tags: note.tags,
                links: note.links,
            });
        }
        index.terms = postings.into_iter().collect();
        index
    }

    pub fn postings(&self, term: &str) -> Option<&[Posting]> {
        let at = self.terms.binary_search_by(|(t, _)| t.as_str().cmp(term)).ok()?;
        Some(&self.terms[at].1)
    }

    /// Terminy zaczynające się od `prefix`, alfabetycznie.
    pub fn terms_with_prefix<'a>(&'a self, prefix: &'a str) -> impl Iterator<Item = &'a (String, Vec<Posting>)> {
        let start = self.terms.partition_point(|(t, _)| t.as_str() < prefix);
        self.terms[start..].iter().take_while(move |(t, _)| t.starts_with(prefix))
    }
}
