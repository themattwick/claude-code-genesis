//! Czytanie notatek z katalogu: wykluczenia, frontmatter OKF, linki `[[...]]` i podział na fragmenty.
use crate::config::Fragments;
use crate::error::{in_file, read_utf8, Error, Result};
use std::path::{Path, PathBuf};

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Note {
    /// Ścieżka względem korzenia, zawsze z `/`.
    pub path: String,
    pub title: String,
    pub kind: String,
    pub status: String,
    pub date: String,
    pub summary: String,
    pub tags: Vec<String>,
    pub links: Vec<String>,
    /// Fragmenty treści bez frontmatteru.
    pub fragments: Vec<String>,
}

#[derive(Debug)]
pub struct Corpus {
    pub notes: Vec<Note>,
    pub warnings: Vec<String>,
}

/// Wczytuje wszystkie notatki. Zepsute pliki są zgłaszane razem, w jednym błędzie.
pub fn load(root: &Path, exclude: &[String], fragments: &Fragments) -> Result<Corpus> {
    if !root.is_dir() {
        return Err(in_file(root, "to nie jest katalog"));
    }
    let mut paths = Vec::new();
    let mut corpus = Corpus { notes: Vec::new(), warnings: Vec::new() };
    walk(root, "", exclude, &mut paths, &mut corpus.warnings)?;
    let mut problems = Vec::new();
    for (relative, path) in paths {
        let parsed = read_utf8(&path).and_then(|text| parse(&relative, &text, fragments).map_err(|e| in_file(&path, e)));
        match parsed {
            Err(e) => problems.push(e.to_string()),
            Ok(note) if note.fragments.is_empty() => corpus.warnings.push(format!("{relative}: pusta notatka, pominięta")),
            Ok(note) => corpus.notes.push(note),
        }
    }
    if !problems.is_empty() {
        return Err(Error::Data(problems.join("\n")));
    }
    if corpus.notes.is_empty() {
        return Err(in_file(root, "nie ma tu żadnych notatek .md"));
    }
    Ok(corpus)
}

fn walk(dir: &Path, prefix: &str, exclude: &[String], out: &mut Vec<(String, PathBuf)>, warnings: &mut Vec<String>) -> Result<()> {
    let failed = |e: std::io::Error| in_file(dir, format!("nie można odczytać katalogu ({e})"));
    let mut entries = std::fs::read_dir(dir).map_err(failed)?.collect::<std::io::Result<Vec<_>>>().map_err(failed)?;
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let path = entry.path();
        let name = entry.file_name().into_string().map_err(|_| in_file(&path, "nazwa nie jest w UTF-8"))?;
        let relative = if prefix.is_empty() { name.clone() } else { format!("{prefix}/{name}") };
        if is_excluded(&relative, &name, exclude) {
            continue;
        }
        let kind = entry.file_type().map_err(failed)?;
        if kind.is_symlink() {
            warnings.push(format!("{relative}: dowiązanie, pominięte"));
        } else if kind.is_dir() {
            walk(&path, &relative, exclude, out, warnings)?;
        } else if name.ends_with(".md") {
            out.push((relative, path));
        }
    }
    Ok(())
}

fn is_excluded(relative: &str, name: &str, patterns: &[String]) -> bool {
    patterns.iter().any(|p| {
        let pattern = p.trim_end_matches('/');
        if pattern.contains('/') { matches_glob(pattern.trim_start_matches('/'), relative) } else { matches_glob(pattern, name) }
    })
}

/// Jedyny znak specjalny to `*`, czyli dowolny ciąg bez `/`.
fn matches_glob(pattern: &str, text: &str) -> bool {
    let Some((head, tail)) = pattern.split_once('*') else { return pattern == text };
    let Some(rest) = text.strip_prefix(head) else { return false };
    let reach = rest.find('/').unwrap_or(rest.len());
    rest.char_indices().map(|(i, _)| i).chain([rest.len()]).take_while(|&i| i <= reach).any(|i| matches_glob(tail, &rest[i..]))
}

pub fn parse(relative: &str, text: &str, limits: &Fragments) -> std::result::Result<Note, String> {
    let text = text.replace("\r\n", "\n");
    let (fields, body) = split_frontmatter(&text)?;
    let scalar = |key: &str| fields.iter().rev().find(|f| f.key == key).map(Field::scalar).unwrap_or_default();
    let list = |key: &str| fields.iter().rev().find(|f| f.key == key).map(Field::list).transpose().map(Option::unwrap_or_default);
    let mut note = Note {
        path: relative.to_string(),
        title: scalar("title"),
        kind: scalar("type"),
        status: scalar("status"),
        date: scalar("date"),
        summary: scalar("summary"),
        tags: list("tags")?,
        links: Vec::new(),
        fragments: Vec::new(),
    };
    if note.title.is_empty() {
        note.title = first_heading(body).unwrap_or_else(|| file_stem(relative).to_string());
    }
    for link in list("links")?.iter().map(|l| link_target(l.trim_start_matches("[[").trim_end_matches("]]"))).chain(wiki_links(&text)) {
        if !link.is_empty() && !note.links.contains(&link) {
            note.links.push(link);
        }
    }
    note.fragments = split_fragments(body, note.summary.len() + 1, limits);
    if note.fragments.is_empty() && !note.summary.is_empty() {
        note.fragments.push(String::new());
    }
    Ok(note)
}

fn file_stem(relative: &str) -> &str {
    let name = relative.rsplit('/').next().unwrap_or(relative);
    name.strip_suffix(".md").unwrap_or(name)
}

/// Pole frontmatteru: wartość z linii klucza i linie wcięte pod nim.
struct Field {
    key: String,
    value: String,
    nested: Vec<String>,
}

fn split_frontmatter(text: &str) -> std::result::Result<(Vec<Field>, &str), String> {
    let mut lines = text.split_inclusive('\n');
    let Some(first) = lines.next().filter(|l| l.trim_end() == "---") else { return Ok((Vec::new(), text)) };
    let mut fields: Vec<Field> = Vec::new();
    let mut offset = first.len();
    for (index, raw) in lines.enumerate() {
        offset += raw.len();
        let line = raw.trim_end();
        if line == "---" || line == "..." {
            return Ok((fields, &text[offset..]));
        }
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with([' ', '\t', '-']) {
            if let Some(field) = fields.last_mut() {
                field.nested.push(line.trim().to_string());
                continue;
            }
        } else if let Some((key, value)) = split_key(line) {
            fields.push(Field { key: key.to_string(), value: value.trim().to_string(), nested: Vec::new() });
            continue;
        } else if let Some(field) = fields.last_mut().filter(|f| f.value.starts_with('[') && !f.is_closed_list()) {
            field.nested.push(line.to_string());
            continue;
        }
        return Err(format!("niezamknięty albo zepsuty frontmatter (linia {} nie jest polem)", index + 2));
    }
    Err("niezamknięty frontmatter (brak końcowego `---`)".into())
}

fn split_key(line: &str) -> Option<(&str, &str)> {
    let (key, value) = line.split_once(':')?;
    let is_key = key.starts_with(char::is_alphabetic) && key.chars().all(|c| c.is_alphanumeric() || matches!(c, '_' | '-' | ' '));
    (is_key && (value.is_empty() || value.starts_with([' ', '\t']))).then_some((key.trim_end(), value))
}

fn unquote(raw: &str) -> String {
    let s = raw.trim();
    for quote in ['"', '\''] {
        // Po zamykającym cudzysłowie może stać tylko komentarz.
        if let Some(rest) = s.strip_prefix(quote) {
            if let Some((inner, after)) = rest.rsplit_once(quote) {
                if after.trim().is_empty() || after.trim_start().starts_with('#') {
                    return if quote == '"' { inner.replace("\\\"", "\"").replace("\\\\", "\\") } else { inner.replace("''", "'") };
                }
            }
        }
    }
    match s.find(" #") {
        Some(i) => s[..i].trim_end().to_string(),
        None if s.starts_with('#') => String::new(),
        None => s.to_string(),
    }
}

impl Field {
    fn joined(&self) -> String {
        std::iter::once(&self.value).chain(&self.nested).map(String::as_str).collect::<Vec<_>>().join(" ")
    }

    fn is_closed_list(&self) -> bool {
        flow_items(&self.joined()).is_some()
    }

    fn scalar(&self) -> String {
        // `>` i `|` otwierają blok tekstu w liniach poniżej.
        if self.value.starts_with(['>', '|']) && self.value.len() <= 2 {
            return self.nested.join(" ");
        }
        unquote(&self.joined())
    }

    fn list(&self) -> std::result::Result<Vec<String>, String> {
        let joined = self.joined();
        let items: Vec<String> = if self.value.starts_with('[') && !self.value.starts_with("[[") {
            flow_items(&joined).ok_or_else(|| format!("frontmatter: niezamknięta lista w polu `{}`", self.key))?
        } else if self.nested.iter().any(|l| l.starts_with('-')) {
            self.nested.iter().filter_map(|l| l.strip_prefix('-')).map(unquote).collect()
        } else {
            joined.split(',').map(unquote).collect()
        };
        Ok(items.into_iter().filter(|i| !i.is_empty()).collect())
    }
}

/// Elementy listy `[a, "b, c"]`; `None`, gdy lista nie jest zamknięta.
fn flow_items(text: &str) -> Option<Vec<String>> {
    let mut items = Vec::new();
    let mut current = String::new();
    let mut quote: Option<char> = None;
    let mut depth = 0;
    for c in text.trim().strip_prefix('[')?.chars() {
        match (quote, c) {
            (Some(q), _) if c == q => quote = None,
            (None, '"' | '\'') if current.trim().is_empty() => quote = Some(c),
            (None, '[') => depth += 1,
            (None, ']') if depth > 0 => depth -= 1,
            (None, ']') => {
                items.push(unquote(&current));
                return Some(items);
            }
            (None, ',') if depth == 0 => {
                items.push(unquote(&current));
                current.clear();
                continue;
            }
            _ => {}
        }
        current.push(c);
    }
    None
}

/// Linie treści poza blokami kodu.
fn prose_lines(text: &str) -> impl Iterator<Item = &str> {
    let mut in_code = false;
    text.lines().filter(move |line| {
        let is_fence = line.trim_start().starts_with("```") || line.trim_start().starts_with("~~~");
        in_code ^= is_fence;
        !in_code && !is_fence
    })
}

fn first_heading(body: &str) -> Option<String> {
    prose_lines(body).filter_map(|l| l.strip_prefix("# ")).map(|h| h.trim().to_string()).find(|h| !h.is_empty())
}

/// Cel linku bez etykiety po `|` i kotwicy po `#`.
fn link_target(inner: &str) -> String {
    inner.split(['|', '#']).next().unwrap_or("").trim().to_string()
}

fn wiki_links(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in prose_lines(text) {
        let mut rest = line;
        while let Some(start) = rest.find("[[") {
            rest = &rest[start + 2..];
            let Some(end) = rest.find("]]") else { break };
            // Spacja po nawiasach to warunek powłoki `[[ ... ]]`, a nie link.
            if !rest.starts_with(' ') {
                out.push(link_target(&rest[..end]));
            }
            rest = &rest[end + 2..];
        }
    }
    out
}

/// Dzieli treść jak dotychczasowy BRAIN: mały plik w całości, większy według nagłówków, z limitem znaków.
/// `extra_bytes` to miejsce na streszczenie dołączane do pierwszego fragmentu.
pub fn split_fragments(body: &str, extra_bytes: usize, limits: &Fragments) -> Vec<String> {
    let body = body.trim_matches('\n');
    if body.trim().is_empty() {
        return Vec::new();
    }
    if body.len() + extra_bytes <= limits.whole_file_bytes {
        return vec![body.to_string()];
    }
    let mut out = Vec::new();
    let mut current = String::new();
    let mut length = 0;
    for line in body.split_inclusive('\n').flat_map(|l| split_long_line(l, limits.max_chars)) {
        let line_length = line.chars().count();
        let starts_section = line.starts_with('#') && length >= limits.min_chars;
        if length > 0 && (starts_section || length + line_length > limits.max_chars) {
            out.push(std::mem::take(&mut current));
            length = 0;
        }
        current.push_str(line);
        length += line_length;
    }
    out.push(current);
    out.retain(|f| !f.trim().is_empty());
    out
}

/// Tnie za długą linię po ostatniej spacji przed limitem, a gdy spacji nie ma, dokładnie na limicie.
fn split_long_line(line: &str, max_chars: usize) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = line;
    while let Some((limit, _)) = rest.char_indices().nth(max_chars) {
        let cut = rest[..limit].rfind(' ').map(|i| i + 1).unwrap_or(limit);
        let (head, tail) = rest.split_at(cut);
        out.push(head);
        rest = tail;
    }
    out.push(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIMITS: Fragments = Fragments { min_chars: 300, max_chars: 2400, whole_file_bytes: 6144 };

    fn note(text: &str) -> Note {
        parse("a/plik.md", text, &LIMITS).unwrap()
    }

    #[test]
    fn reads_okf_fields_and_links() {
        let n = note("---\ntype: decision\nstatus: 'done' # uwaga\ndate: 2026-12-25\ntags: [a, \"b, c\"]\nsummary: \"Ma: \\\"cudzysłów\\\"\"\nlinks:\n  - x/y.md\n---\n# Tytuł\n\nPatrz [[cel|etykieta]], [[inny#sekcja]] i [[cel]].\n```\n[[w-kodzie]]\n```\nif [[ -f plik ]]; then\n");
        assert_eq!((n.kind.as_str(), n.status.as_str(), n.date.as_str()), ("decision", "done", "2026-12-25"));
        assert_eq!(n.tags, ["a", "b, c"]);
        assert_eq!(n.summary, "Ma: \"cudzysłów\"");
        assert_eq!(n.title, "Tytuł");
        assert_eq!(n.links, ["x/y.md", "cel", "inny"]);
        assert!(!n.fragments[0].contains("type:"));
    }

    #[test]
    fn reads_other_yaml_layouts() {
        let n = note("---\ntags:\n- a\n- b\nsummary: >\n  pierwsza\n  druga\nrelated: [a,\n  b]\nsources:\n  - id: x\n    url: y\n---\ntekst");
        assert_eq!(n.tags, ["a", "b"]);
        assert_eq!(n.summary, "pierwsza druga");
        assert_eq!(n.title, "plik");
        assert_eq!(note("---\r\ntags: a, b\r\n---\r\ntekst\r\n").tags, ["a", "b"]);
    }

    #[test]
    fn cut_frontmatter_is_an_error() {
        for bad in [
            "---\ntitle: Ucięty\ntags: [a\n",
            "---\ntitle: x",
            "---\ntitle: x\n\nZwykły tekst bez zamknięcia.\n\n---\n\nDalej.",
            "---\ntags: [a, b\nstatus: done\n---\ntekst",
        ] {
            assert!(parse("x.md", bad, &LIMITS).is_err(), "powinno być błędem: {bad:?}");
        }
    }

    #[test]
    fn globs_and_exclusions() {
        let patterns: Vec<String> = ["tests", "system/brain-search", "*.draft.md"].map(String::from).into();
        let excluded = |p: &str| is_excluded(p, p.rsplit('/').next().unwrap(), &patterns);
        assert!(excluded("a/tests") && excluded("system/brain-search") && excluded("a/note.draft.md"));
        assert!(!excluded("a/brain-search") && !excluded("a/karta.md") && !excluded("a/tests.md"));
        assert!(matches_glob("a/*/c.md", "a/b/c.md") && !matches_glob("a/*.md", "a/b/c.md"));
    }

    #[test]
    fn small_file_stays_whole() {
        let body = format!("# A\n{}\n# B\n{}", "ą ".repeat(1000), "b ".repeat(1000));
        assert_eq!(split_fragments(&body, 0, &LIMITS).len(), 1);
        assert_eq!(split_fragments(&body, 6144, &LIMITS).len(), 2);
    }

    #[test]
    fn large_file_is_split_without_losing_text() {
        let section = format!("## Sekcja\n{}\n", "słowo ".repeat(90));
        let body = format!("{}{}\n{}", section.repeat(12), "długa linia ".repeat(500), "x".repeat(5000));
        let parts = split_fragments(&body, 0, &LIMITS);
        assert_eq!(parts.concat(), body);
        assert!(parts.iter().all(|p| p.chars().count() <= 2400));
        assert!(parts[..12].iter().all(|p| p.chars().count() >= 300 && p.starts_with("## ")));
    }
}
