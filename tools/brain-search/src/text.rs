//! Tokenizacja, składanie znaków diakrytycznych, słowa pomijane i stemmery.
use crate::config::{Language, TextConfig};

const STOP_PL: &[&str] = &[
    "aby", "albo", "ale", "bedzie", "bez", "bylo", "czy", "czym", "dla", "dlaczego", "gdy", "gdzie", "ich", "ile", "jak",
    "jaka", "jaki", "jakie", "jego", "jej", "jest", "juz", "kiedy", "ktora", "ktore", "ktory", "mamy", "nie", "oraz",
    "przez", "sie", "tego", "tej", "ten", "tez", "tych", "tylko", "wobec", "zeby", "znaczy",
];

const STOP_EN: &[&str] = &[
    "about", "all", "also", "and", "any", "are", "been", "being", "but", "can", "did", "does", "for", "from", "had", "has",
    "have", "her", "his", "how", "into", "its", "more", "most", "not", "only", "our", "should", "some", "such", "than",
    "that", "the", "their", "then", "there", "they", "this", "was", "were", "what", "when", "which", "who", "why", "will",
    "with", "would", "you", "your",
];

/// Polskie końcówki po złożeniu znaków diakrytycznych. Kolejność ma znaczenie: wygrywa pierwsza pasująca.
const SUFFIXES_PL: &[&str] = &[
    "owania", "owanie", "owaniu", "owac", "anych", "enych", "ujemy", "ujesz", "ujecie", "ujac", "ajac", "ac", "ic", "yc",
    "ec", "aj", "uj", "ych", "ich", "ne", "ny", "na", "osciach", "osci", "osc", "ania", "enia", "anie", "enie", "aniu",
    "eniu", "owie", "ami", "ach", "ego", "emu", "ymi", "imi", "ow", "om", "em", "ie", "ia", "ej", "ym", "im", "cie", "ly",
    "la", "lo", "li", "ni", "a", "e", "y", "i", "u", "o",
];

fn fold(c: char) -> char {
    match c {
        'ą' | 'á' | 'à' | 'â' | 'ä' | 'ã' => 'a',
        'ć' | 'ç' => 'c',
        'ę' | 'é' | 'è' | 'ê' | 'ë' => 'e',
        'í' | 'ì' | 'î' | 'ï' => 'i',
        'ł' => 'l',
        'ń' | 'ñ' => 'n',
        'ó' | 'ô' | 'ö' | 'õ' => 'o',
        'ś' => 's',
        'ú' | 'ù' | 'û' | 'ü' => 'u',
        'ý' | 'ÿ' => 'y',
        'ź' | 'ż' => 'z',
        _ => c,
    }
}

fn is_combining_mark(c: char) -> bool {
    ('\u{300}'..='\u{36f}').contains(&c)
}

/// Małe litery bez znaków diakrytycznych (także zapisanych jako osobne znaki łączące).
pub fn normalize(text: &str) -> String {
    text.to_lowercase().chars().filter(|&c| !is_combining_mark(c)).map(fold).collect()
}

fn is_joiner(c: char) -> bool {
    matches!(c, '.' | '_' | '-' | '@')
}

/// Słowa z tekstu po `normalize`. Nazwy złożone (`plik_a.md`) są zwracane w całości i w częściach.
pub fn words(normalized: &str) -> Vec<String> {
    let chars: Vec<char> = normalized.chars().collect();
    let mut out = Vec::new();
    let mut current = String::new();
    for (i, &c) in chars.iter().enumerate() {
        if c.is_alphanumeric() {
            current.push(c);
            continue;
        }
        if current.is_empty() {
            continue;
        }
        let next_is_word = chars.get(i + 1).is_some_and(|n| n.is_alphanumeric());
        if is_joiner(c) && next_is_word && current.chars().any(char::is_alphabetic) {
            let rest: String = chars[i..].iter().take_while(|&&x| x.is_alphanumeric() || is_joiner(x)).collect();
            out.push(format!("{current}{}", rest.trim_end_matches(is_joiner)));
        }
        out.push(std::mem::take(&mut current));
    }
    if !current.is_empty() {
        out.push(current);
    }
    out
}

fn is_identifier(word: &str) -> bool {
    word.chars().any(|c| c.is_ascii_digit() || is_joiner(c))
}

fn stem_pl_once(word: &str, min_stem: usize) -> &str {
    if word.chars().count() <= min_stem {
        return word;
    }
    SUFFIXES_PL
        .iter()
        .filter_map(|suffix| word.strip_suffix(suffix))
        .find(|stem| stem.chars().count() >= min_stem)
        .unwrap_or(word)
}

fn stem_en(word: &str) -> String {
    let n = word.len();
    let cut = |k: usize| word[..n - k].to_string();
    if n > 5 && word.ends_with("ies") {
        return cut(3) + "y";
    }
    if n > 5 && ["sses", "shes", "ches", "xes"].iter().any(|s| word.ends_with(s)) {
        return cut(2);
    }
    if n > 4 && word.ends_with("ing") {
        return cut(3);
    }
    if n > 4 && (word.ends_with("ed") || word.ends_with("ly")) {
        return cut(2);
    }
    if n > 3 && word.ends_with('s') && !["ss", "us", "is"].iter().any(|s| word.ends_with(s)) {
        return cut(1);
    }
    word.to_string()
}

impl TextConfig {
    fn is_stop_word(&self, word: &str) -> bool {
        match self.language {
            Language::Polish => STOP_PL.contains(&word),
            Language::English => STOP_EN.contains(&word),
        }
    }

    /// Rdzeń słowa, a po nim ewentualne warianty z wymianą spółgłosek.
    pub fn stems(&self, word: &str) -> Vec<String> {
        if is_identifier(word) || self.stemmer_passes == 0 {
            return vec![word.to_string()];
        }
        if self.language == Language::English {
            return vec![stem_en(word)];
        }
        let stem = (0..self.stemmer_passes).fold(word, |w, _| stem_pl_once(w, self.min_stem_chars));
        let mut out = vec![stem.to_string()];
        if !self.consonant_alternations {
            return out;
        }
        let length = word.chars().count();
        if let Some(base) = word.strip_suffix("cie").filter(|_| length >= self.min_chars_cie) {
            out.push(format!("{base}t"));
        }
        if let Some(base) = word.strip_suffix("dzie").filter(|_| length >= self.min_chars_dzie) {
            out.push(format!("{base}d"));
        }
        if let Some(base) = stem.strip_suffix('k').filter(|_| stem.chars().count() >= self.min_chars_k) {
            out.push(format!("{base}c"));
        }
        out
    }

    /// Terminy indeksu dla tekstu; ta sama droga dla notatek i pytań.
    pub fn terms(&self, text: &str) -> Vec<String> {
        words(&normalize(text))
            .iter()
            .filter(|w| w.chars().count() >= self.min_token_chars && !self.is_stop_word(w))
            .flat_map(|w| self.stems(w))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    use std::path::Path;

    fn config(passes: usize) -> TextConfig {
        let mut c = Config::parse(include_str!("../brain-search.toml"), Path::new("")).unwrap().text;
        c.stemmer_passes = passes;
        c
    }

    #[test]
    fn folds_diacritics_in_both_unicode_forms() {
        assert_eq!(normalize("ŻÓŁĆ"), "zolc");
        assert_eq!(normalize("z\u{307}o\u{301}łc\u{301}"), "zolc");
    }

    #[test]
    fn compound_names_are_kept_whole_and_split() {
        assert_eq!(words("plik build_index.py."), ["plik", "build_index.py", "build", "index.py", "index", "py"]);
        assert_eq!(words("2026-12-25"), ["2026", "12", "25"]);
    }

    #[test]
    fn second_pass_joins_forms_that_one_pass_keeps_apart() {
        let (one, two) = (config(1), config(2));
        assert_ne!(one.stems("projektowych")[0], one.stems("projekt")[0]);
        assert_eq!(two.stems("projektowych")[0], two.stems("projekt")[0]);
        assert_eq!(two.stems("wyszukiwanie")[0], two.stems("wyszukiwaniu")[0]);
    }

    #[test]
    fn consonant_alternations_add_variants() {
        assert!(config(2).stems("projekcie").contains(&"projekt".to_string()));
        assert!(config(2).stems("przykladzie").contains(&"przyklad".to_string()));
    }

    #[test]
    fn identifiers_short_and_stop_words() {
        let c = config(2);
        assert_eq!(c.stems("r9a"), ["r9a"]);
        assert!(c.terms("i jest dla").is_empty());
    }

    #[test]
    fn stemmer_accepts_letters_outside_latin() {
        for word in ["жжжжжжcie", "日本語日本語a", "ßßßßßßdzie"] {
            assert!(!config(2).stems(word).is_empty());
        }
    }
}
