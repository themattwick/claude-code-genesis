//! Testy całego programu: kody wyjścia, nazwy plików w błędach i nienaruszony poprzedni indeks.
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

const NOTE: &str = "---\ntype: reference\nstatus: active\ndate: 2026-12-25\ntags: [szukanie]\nsummary: Test.\n---\n# Wyszukiwanie w indeksie\n\nPolski tekst o wyszukiwaniu notatek, zob. [[inny]].\n";

struct Sandbox(PathBuf);

impl Sandbox {
    fn new() -> Sandbox {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let name = format!("brain-search-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed));
        let dir = std::env::temp_dir().join(name);
        let sandbox = Sandbox(dir);
        let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
        for file in ["brain-search.toml", "synonimy.toml"] {
            sandbox.write(&format!("system/brain-search/{file}"), std::fs::read(crate_dir.join(file)).unwrap());
        }
        sandbox.write("projects/dobry.md", NOTE);
        sandbox.write("inny.md", "# Inny temat\n\nOpis czegoś innego.\n");
        sandbox
    }

    fn write(&self, relative: &str, content: impl AsRef<[u8]>) {
        let path = self.0.join(relative);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, content).unwrap();
    }

    fn index(&self) -> PathBuf {
        self.0.join(".cache/brain-search/index.bsr")
    }

    /// Uruchamia polecenie z `--root` i zwraca (kod, stdout, stderr).
    fn run(&self, args: &[&str]) -> (i32, String, String) {
        run(&[args, &["--root", self.0.to_str().unwrap()]].concat())
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn run(args: &[&str]) -> (i32, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_brain-search")).args(args).output().unwrap();
    (out.status.code().unwrap(), String::from_utf8(out.stdout).unwrap(), String::from_utf8(out.stderr).unwrap())
}

#[test]
fn index_then_query() {
    let s = Sandbox::new();
    assert_eq!(s.run(&["index"]).0, 0);
    let (code, out, _) = s.run(&["query", "wyszukiwania", "--json"]);
    assert_eq!(code, 0);
    assert!(out.starts_with("{\"results\":[{\"path\":\"projects/dobry.md\",\"title\":\"Wyszukiwanie w indeksie\",\"score\":"), "{out}");
    assert!(out.contains("\"links\":[\"inny\"]"), "{out}");
    let filtered = |extra: &[&str]| s.run(&[&["query", "wyszukiwanie", "--json"], extra].concat()).1;
    assert!(filtered(&["--type", "reference", "--status", "active", "--tag", "szukanie"]).contains("dobry.md"));
    assert_eq!(filtered(&["--type", "bug"]), "{\"results\":[]}\n");
    assert_eq!(s.run(&["query", "nieistniejaceslowo"]).0, 0);
    assert_eq!(run(&["query", "--root", s.0.to_str().unwrap(), "--", "--json"]).0, 0);
}

#[test]
fn check_writes_nothing() {
    let s = Sandbox::new();
    assert_eq!(s.run(&["check"]).0, 0);
    assert!(!s.0.join(".cache").exists());
}

#[test]
fn bad_input_gives_code_1_names_the_file_and_keeps_the_old_index() {
    let cases: [(&str, &[u8]); 7] = [
        ("uciety.md", b"---\ntitle: Uciety\ntags: [a\n"),
        ("bajty.md", b"# T\n\xff\xfe\x80"),
        ("system/brain-search/brain-search.toml", b"k1 =\n"),
        ("system/brain-search/brain-search.toml", b"\xff"),
        ("system/brain-search/synonimy.toml", b"[grupy]\na = [\"x\"\n"),
        ("system/brain-search/synonimy.toml", b"[grupy]\na = [\"x\"]\n"),
        ("system/brain-search/synonimy.toml", b"\xff"),
    ];
    for (file, content) in cases {
        let s = Sandbox::new();
        assert_eq!(s.run(&["index"]).0, 0);
        let before = std::fs::read(s.index()).unwrap();
        s.write(file, content);
        for command in ["index", "check"] {
            let (code, _, err) = s.run(&[command]);
            assert_eq!(code, 1, "{command} {file}");
            assert!(err.contains(file), "{command} {file}: {err}");
        }
        assert_eq!(std::fs::read(s.index()).unwrap(), before, "{file}");
        assert_eq!(std::fs::read_dir(s.index().parent().unwrap()).unwrap().count(), 1, "a temporary file was left behind");
    }
}

#[test]
fn missing_files_give_code_1() {
    for file in ["brain-search.toml", "synonimy.toml"] {
        let s = Sandbox::new();
        std::fs::remove_file(s.0.join("system/brain-search").join(file)).unwrap();
        let (code, _, err) = s.run(&["index"]);
        assert_eq!(code, 1);
        assert!(err.contains(file), "{err}");
        assert!(!s.0.join(".cache").exists());
    }
    assert_eq!(run(&["check", "--root", "/nie/ma/takiego"]).0, 1);
}

#[test]
fn damaged_missing_or_outdated_index_gives_code_1() {
    let s = Sandbox::new();
    let query = || s.run(&["query", "wyszukiwanie"]);
    assert_eq!(query().0, 1);
    s.run(&["index"]);
    let good = std::fs::read(s.index()).unwrap();
    std::fs::write(s.index(), &good[..good.len() / 2]).unwrap();
    let (code, _, err) = query();
    assert_eq!(code, 1);
    assert!(err.contains("index.bsr"), "{err}");
    std::fs::write(s.index(), &good).unwrap();
    assert_eq!(query().0, 0);
    let toml = include_str!("../brain-search.toml").replace("stemmer_passes = 2", "stemmer_passes = 1");
    s.write("system/brain-search/brain-search.toml", toml);
    assert_eq!(query().0, 1);
}

#[test]
fn wrong_usage_gives_code_2() {
    let s = Sandbox::new();
    let cases: [&[&str]; 9] = [
        &["query"],
        &["query", ""],
        &["query", "a", "b"],
        &["query", "a", "--top", "0"],
        &["query", "a", "--top"],
        &["index", "--json"],
        &["index", "zbedny"],
        &["check", "--index-dir", "x"],
        &["inne"],
    ];
    for case in cases {
        assert_eq!(s.run(case).0, 2, "{case:?}");
    }
    assert_eq!(run(&[]).0, 2);
    assert_eq!(run(&["index"]).0, 2);
    assert_eq!(run(&["index", "--root", "a", "--root", "b"]).0, 2);
}

#[test]
fn bench_writes_prototype_format() {
    let s = Sandbox::new();
    s.write("f.jsonl", "{\"id\": 7, \"path\": \"a.md\", \"title\": \"Projekt\", \"txt\": \"pole \\\"path\\\": x\", \"idx\": 0}\n{\"id\": 8, \"path\": \"b.md\", \"title\": \"Pies\", \"txt\": \"tekst\"}\n");
    s.write("q.jsonl", "{\"id\": \"Q1\", \"q\": \"projektowych\"}\n");
    let path = |name: &str| s.0.join(name).to_str().unwrap().to_string();
    let bench = |fragments: &str| {
        let config = path("system/brain-search/brain-search.toml");
        run(&["bench", "--fragments", &path(fragments), "--queries", &path("q.jsonl"), "--out", &path("o.jsonl"), "--config", &config])
    };
    assert_eq!(bench("f.jsonl").0, 0);
    let out = std::fs::read_to_string(path("o.jsonl")).unwrap();
    assert!(out.starts_with("{\"id\":\"Q1\",\"hits\":[7],\"ms\":"), "{out}");
    s.write("zly.jsonl", "{\"id\": 7, \"path\": \"a.md\"");
    let (code, _, err) = bench("zly.jsonl");
    assert_eq!(code, 1);
    assert!(err.contains("zly.jsonl: line 1"), "{err}");
}

#[test]
fn unknown_key_or_section_gives_code_1() {
    let good = include_str!("../brain-search.toml");
    let cases = [
        (good.replace("[search]\n", "[search]\nnieznany = 1\n"), "unknown key `search.nieznany`"),
        (format!("{good}\n[foo]\nx = 1\n"), "unknown"),
        (format!("{good}\n[foo]\n"), "unknown section [foo]"),
    ];
    for (toml, message) in cases {
        assert_ne!(toml, good);
        let s = Sandbox::new();
        s.write("system/brain-search/brain-search.toml", toml);
        let (code, _, err) = s.run(&["check"]);
        assert_eq!(code, 1, "{err}");
        assert!(err.contains(message), "{err}");
    }
}
