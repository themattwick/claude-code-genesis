//! Wiersz poleceń brain-search. Kody wyjścia: 0 poprawnie, 1 błąd danych lub konfiguracji, 2 złe użycie.
use brain_search::config::Config;
use brain_search::error::{in_file, read_utf8, Error, Result};
use brain_search::index::Index;
use brain_search::json::{self, Json};
use brain_search::notes::{self, Note};
use brain_search::search::{Filters, Hit, Searcher};
use brain_search::store;
use brain_search::synonyms::Synonyms;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Instant;

const USAGE: &str = "Użycie:
  brain-search index --root DIR [--index-dir DIR] [--config PLIK]
  brain-search query \"tekst\" --root DIR [--index-dir DIR] [--config PLIK] [--top N] [--type T] [--status S] [--tag T] [--json]
  brain-search check --root DIR [--config PLIK]
  brain-search bench --fragments JSONL --queries JSONL --out JSONL [--repeat N] [--config PLIK]

Domyślnie: --index-dir DIR/.cache/brain-search, --config DIR/system/brain-search/brain-search.toml
Przed tekstem zaczynającym się od „-” wstaw `--`.";

const CONFIG_IN_ROOT: &str = "system/brain-search/brain-search.toml";
const INDEX_IN_ROOT: &str = ".cache/brain-search";

fn main() -> ExitCode {
    let args: std::result::Result<Vec<String>, _> = std::env::args_os().skip(1).map(|a| a.into_string()).collect();
    let outcome = args.map_err(|_| Error::Usage("argument nie jest w UTF-8".into())).and_then(|a| run(&a));
    let error = match outcome {
        Ok(text) => match std::io::stdout().write_all(text.as_bytes()) {
            // Odbiorca (np. `head`) może zamknąć potok wcześniej; to nie jest błąd.
            Err(e) if e.kind() != std::io::ErrorKind::BrokenPipe => Error::Data(format!("nie można wypisać wyniku ({e})")),
            _ => return ExitCode::SUCCESS,
        },
        Err(e) => e,
    };
    eprintln!("brain-search: {error}");
    if matches!(error, Error::Usage(_)) {
        eprintln!("\n{USAGE}");
    }
    ExitCode::from(error.exit_code())
}

fn run(args: &[String]) -> Result<String> {
    let Some((command, rest)) = args.split_first() else { return Err(Error::Usage("brak polecenia".into())) };
    match command.as_str() {
        "index" => index_command(&Args::parse(rest, &["--root", "--index-dir", "--config"], &[], 0)?),
        "query" => query_command(&Args::parse(
            rest,
            &["--root", "--index-dir", "--config", "--top", "--type", "--status", "--tag"],
            &["--json"],
            1,
        )?),
        "check" => check_command(&Args::parse(rest, &["--root", "--config"], &[], 0)?),
        "bench" => bench_command(&Args::parse(rest, &["--fragments", "--queries", "--out", "--repeat", "--config"], &[], 0)?),
        "--help" | "-h" | "help" => Ok(format!("{USAGE}\n")),
        other => Err(Error::Usage(format!("nieznane polecenie `{other}`"))),
    }
}

#[derive(Default)]
struct Args {
    options: BTreeMap<String, String>,
    switches: Vec<String>,
    positional: Vec<String>,
}

impl Args {
    fn parse(args: &[String], options: &[&str], switches: &[&str], positional: usize) -> Result<Args> {
        let mut out = Args::default();
        let mut only_positional = false;
        let mut it = args.iter();
        while let Some(arg) = it.next() {
            if only_positional || !arg.starts_with('-') {
                out.positional.push(arg.clone());
            } else if arg == "--" {
                only_positional = true;
            } else if switches.contains(&arg.as_str()) {
                out.switches.push(arg.clone());
            } else if options.contains(&arg.as_str()) {
                let value = it
                    .next()
                    .filter(|v| !v.is_empty() && !v.starts_with("--"))
                    .ok_or_else(|| Error::Usage(format!("brak wartości dla {arg}")))?;
                if out.options.insert(arg.clone(), value.clone()).is_some() {
                    return Err(Error::Usage(format!("powtórzona opcja {arg}")));
                }
            } else {
                return Err(Error::Usage(format!("nieznana opcja {arg}")));
            }
        }
        if out.positional.len() != positional {
            return Err(Error::Usage(format!("liczba argumentów: {}, oczekiwano: {positional}", out.positional.len())));
        }
        Ok(out)
    }

    fn required(&self, name: &str) -> Result<PathBuf> {
        self.options.get(name).map(PathBuf::from).ok_or_else(|| Error::Usage(format!("brak opcji {name}")))
    }

    fn count(&self, name: &str, default: usize) -> Result<usize> {
        let Some(raw) = self.options.get(name) else { return Ok(default) };
        raw.parse().ok().filter(|&n| n > 0).ok_or_else(|| Error::Usage(format!("{name}: oczekiwano liczby całkowitej od 1")))
    }

    fn index_dir(&self, root: &Path) -> PathBuf {
        self.options.get("--index-dir").map(PathBuf::from).unwrap_or_else(|| root.join(INDEX_IN_ROOT))
    }

    fn config(&self, root: &Path) -> Result<(Config, Synonyms)> {
        let path = self.options.get("--config").map(PathBuf::from).unwrap_or_else(|| root.join(CONFIG_IN_ROOT));
        let config = Config::load(&path)?;
        let synonyms = Synonyms::load(&config.synonyms, &config.text)?;
        Ok((config, synonyms))
    }
}

fn load_notes(root: &Path, config: &Config) -> Result<Vec<Note>> {
    let corpus = notes::load(root, &config.exclude, &config.fragments)?;
    corpus.warnings.iter().for_each(|w| eprintln!("brain-search: uwaga: {w}"));
    Ok(corpus.notes)
}

fn index_command(args: &Args) -> Result<String> {
    let start = Instant::now();
    let root = args.required("--root")?;
    let (config, _) = args.config(&root)?;
    let index = Index::build(load_notes(&root, &config)?, &config);
    let bytes = store::save(&index, &args.index_dir(&root))?;
    Ok(format!(
        "Zaindeksowano: {} notatek, {} fragmentów, {} terminów, {} kB, {:.0} ms\n",
        index.files.len(),
        index.fragments.len(),
        index.terms.len(),
        bytes / 1024,
        start.elapsed().as_secs_f64() * 1000.0
    ))
}

fn check_command(args: &Args) -> Result<String> {
    let root = args.required("--root")?;
    let (config, _) = args.config(&root)?;
    let notes = load_notes(&root, &config)?;
    let fragments: usize = notes.iter().map(|n| n.fragments.len()).sum();
    Ok(format!("Sprawdzono: {} notatek, {fragments} fragmentów, konfiguracja i synonimy poprawne\n", notes.len()))
}

fn query_command(args: &Args) -> Result<String> {
    let root = args.required("--root")?;
    let query = &args.positional[0];
    if query.trim().is_empty() {
        return Err(Error::Usage("puste pytanie".into()));
    }
    let option = |name: &str| args.options.get(name).cloned();
    let filters = Filters { kind: option("--type"), status: option("--status"), tag: option("--tag") };
    let requested_top = args.count("--top", 0)?;
    let (config, synonyms) = args.config(&root)?;
    let top = if requested_top == 0 { config.search.top } else { requested_top };
    let index = store::load(&args.index_dir(&root), &config.index_fingerprint())?;
    let hits = Searcher::new(&index, &config, &synonyms).search(query, &filters, top);
    let as_json = args.switches.iter().any(|s| s == "--json");
    Ok(if as_json { hits_json(&hits) } else { hits_text(&hits, config.search.snippet_chars) })
}

fn hits_json(hits: &[Hit]) -> String {
    let items: Vec<String> = hits
        .iter()
        .map(|h| {
            let links: Vec<String> = h.links.iter().map(|l| json::quote(l)).collect();
            format!(
                "{{\"path\":{},\"title\":{},\"score\":{:.3},\"text\":{},\"links\":[{}]}}",
                json::quote(&h.path),
                json::quote(&h.title),
                h.score,
                json::quote(&h.text),
                links.join(",")
            )
        })
        .collect();
    format!("{{\"results\":[{}]}}\n", items.join(","))
}

fn hits_text(hits: &[Hit], snippet_chars: usize) -> String {
    if hits.is_empty() {
        return "Brak wyników.\n".into();
    }
    let mut out = String::new();
    for (i, h) in hits.iter().enumerate() {
        let flat = h.text.split_whitespace().collect::<Vec<_>>().join(" ");
        let snippet: String = flat.chars().take(snippet_chars).collect();
        let more = if snippet.len() < flat.len() { "…" } else { "" };
        // Zapis do String nie może się nie udać.
        let _ = writeln!(out, "{}. {} ({:.3})\n   {}\n   {snippet}{more}\n", i + 1, h.path, h.score, h.title);
    }
    out
}

/// Czyta obiekty JSONL i przekazuje je do `convert`; błąd podaje plik i numer linii.
fn read_jsonl<T>(path: &Path, convert: impl Fn(&BTreeMap<String, Json>) -> std::result::Result<T, String>) -> Result<Vec<T>> {
    let mut out = Vec::new();
    for (number, line) in read_utf8(path)?.lines().enumerate().filter(|(_, l)| !l.trim().is_empty()) {
        let item = match json::parse(line) {
            Ok(Json::Object(fields)) => convert(&fields),
            Ok(_) => Err("oczekiwano obiektu".into()),
            Err(e) => Err(e),
        };
        out.push(item.map_err(|e| in_file(path, format!("linia {}: {e}", number + 1)))?);
    }
    if out.is_empty() {
        return Err(in_file(path, "brak danych"));
    }
    Ok(out)
}

fn text_field(fields: &BTreeMap<String, Json>, name: &str) -> std::result::Result<String, String> {
    match fields.get(name) {
        Some(Json::Str(s)) => Ok(s.clone()),
        _ => Err(format!("brak pola tekstowego `{name}`")),
    }
}

/// Identyfikator w zapisie JSON: liczba zostaje liczbą, napis napisem.
fn id_field(fields: &BTreeMap<String, Json>) -> std::result::Result<String, String> {
    match fields.get("id") {
        Some(Json::Number(n)) => Ok(n.clone()),
        Some(Json::Str(s)) => Ok(json::quote(s)),
        _ => Err("brak pola `id`".into()),
    }
}

/// Pomiar na gotowych fragmentach: czas to najlepszy z `--repeat` przebiegów po rozgrzewce.
fn bench_command(args: &Args) -> Result<String> {
    let (fragments, queries, out) = (args.required("--fragments")?, args.required("--queries")?, args.required("--out")?);
    let repeat = args.count("--repeat", 1)?;
    let (config, synonyms) = args.config(Path::new(""))?;
    let (ids, notes): (Vec<String>, Vec<Note>) = read_jsonl(&fragments, |f| {
        let note = Note {
            path: text_field(f, "path")?,
            title: text_field(f, "title")?,
            fragments: vec![text_field(f, "txt")?],
            ..Note::default()
        };
        Ok((id_field(f)?, note))
    })?
    .into_iter()
    .unzip();
    let queries = read_jsonl(&queries, |f| Ok((id_field(f)?, text_field(f, "q")?)))?;
    let start = Instant::now();
    let index = Index::build(notes, &config);
    let build_ms = start.elapsed().as_secs_f64() * 1000.0;
    let searcher = Searcher::new(&index, &config, &synonyms);
    let mut lines = String::new();
    let mut times = Vec::with_capacity(queries.len());
    for (id, query) in &queries {
        let mut hits = searcher.rank(query);
        let mut best = f64::INFINITY;
        for _ in 0..repeat {
            let start = Instant::now();
            hits = searcher.rank(query);
            best = best.min(start.elapsed().as_secs_f64() * 1000.0);
        }
        let listed: Vec<&str> = hits.iter().take(config.search.pool).map(|(i, _)| ids[*i as usize].as_str()).collect();
        let _ = writeln!(lines, "{{\"id\":{id},\"hits\":[{}],\"ms\":{best:.4}}}", listed.join(","));
        times.push(best);
    }
    std::fs::write(&out, lines).map_err(|e| in_file(&out, format!("nie można zapisać ({e})")))?;
    times.sort_by(f64::total_cmp);
    let percentile = |p: usize| times[(times.len() * p).div_ceil(100).saturating_sub(1)];
    Ok(format!(
        "Pytań: {}, fragmentów: {}, budowa indeksu: {build_ms:.0} ms, p50: {:.3} ms, p95: {:.3} ms\n",
        queries.len(),
        ids.len(),
        percentile(50),
        percentile(95)
    ))
}
