# brain-search

Word search for BRAIN notes, written in Rust. It ranks notes with **BM25**, expands
the query with **synonyms**, and reduces words to stems with a stemmer for Polish
and English. It has **no external dependencies** (nothing is downloaded at build
time) and builds on Linux and Windows.

Version 1.15.0. It combines two ideas that used to be separate variants:

- BM25 with synonyms: a query for "bug" can also find "error" or "failure";
- a stronger stemmer: "project" can also match "projects".

## Build

Requires a stable Rust toolchain (`cargo`).

```bash
cargo build --release --locked --manifest-path tools/brain-search/Cargo.toml
```

The binary is `tools/brain-search/target/release/brain-search`
(`brain-search.exe` on Windows). Copy it somewhere on your `PATH` if you like.
On Windows, `install-global.ps1` can build it for you when `cargo` is available.

## Use

```bash
brain-search index --root BRAIN
brain-search query "why does the list endpoint get slow" --root BRAIN --top 5
brain-search query "authentication" --root BRAIN --type decision --status active --tag auth --json
brain-search check --root BRAIN      # reads notes and configuration, writes nothing
```

- The index is stored in `<root>/.cache/brain-search/`. Add `.cache/` to `.gitignore`.
- After notes change, run `index` again. `query` does not detect changes on disk.
- Exit codes: 0 success (also when there are no results), 1 data or configuration
  error, 2 wrong usage.

## Configuration

By default the configuration is read from `<root>/system/brain-search/brain-search.toml`,
which is where `/brain-init` puts it. Use `--config <file>` to point elsewhere, for
example at the copies in this directory.

- `brain-search.toml`: language, stemmer, `k1` and `b`, field weights, thresholds,
  fragments, exclusions. Every key is required.
- `synonimy.toml`: synonym groups and phrases ignored in questions. The file name is
  set by `synonyms.file`. A change applies immediately, without a new index.
- BM25 without the stronger stemmer: `stemmer_passes = 1` and
  `consonant_alternations = false`. Stemmer without synonyms: `synonyms.weight = 0`.
- `language` is `"pl"` or `"en"`. The shipped file uses `"pl"`, which enables the
  Polish consonant alternations; synonym groups include both Polish and English words.

## Errors and warnings

- Error (exit code 1, file name on stderr, the previous index is kept): unclosed
  frontmatter, a file that is not UTF-8, bad configuration or synonyms, a damaged
  index, a directory without notes.
- Warning: an empty note and a symbolic link are skipped.

## Fragments

- A file up to 6144 bytes is one fragment. Larger files are split at headings once a
  fragment has at least 300 characters.
- 2400 characters is a hard limit per fragment.
- A result is one entry per file, merged from at most 3 fragments.

## Tests

```bash
cargo test --locked --manifest-path tools/brain-search/Cargo.toml
```
