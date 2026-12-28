# BRAIN Architecture

BRAIN is a filesystem-based, git-friendly, model-agnostic memory layer. The whole
point is that it's just markdown in folders — readable by any human and any model,
versioned by git, with no database to run.

Since **brain 1.15.0**, BRAIN is organized in the **PARA layout**, and notes are
found with **`brain-search`** before they are opened.

## Directory layout (PARA, 1.15.0)

Choose the bucket first, by how active the note is. The type folder lives inside
the bucket.

```
BRAIN/
├── INDEX.md                  # auto-generated entry point (run build_index.py)
├── projects/                 # work with an end date or a finishing condition
│   ├── checkpoints/          # mid-session progress snapshots
│   ├── sessions/             # session retrospectives
│   ├── handoffs/             # cross-model transfer documents
│   └── <project>/            # one folder per project
│       ├── decisions/        # why we chose X over Y
│       └── bugs/             # hard cases and fixes
├── areas/                    # ongoing responsibilities without an end date
│   ├── learnings/            # extracted insights
│   ├── patterns/             # reusable patterns
│   └── glossary/             # domain terms, one file per term
├── resources/                # material kept for possible later use
│   ├── reference/            # external facts to look up
│   ├── specs/                # specs, worksheets, drafts
│   └── experiments/          # ideas to test: idea, hypothesis, test, result signal
├── archives/                 # closed or superseded notes, kept for history
│   └── removed/              # deliberately removed things: why, replacement, return condition
├── inbox/                    # new notes that do not have a place yet
└── system/                   # not notes
    ├── README.md
    ├── QUICK-REFERENCE.md    # short guide for the agent
    ├── taxonomy.yaml         # buckets, type folders, fields
    └── brain-search/         # brain-search.toml and synonimy.toml
```

Attachments (diagrams, transcripts, exported data) go in `attachments/<bundle>/`
next to the note they belong to. They are evidence, not entries, and are not indexed.

### The flat 1.0 layout

BRAIN 1.0 kept the type folders directly under `BRAIN/` (`BRAIN/decisions/`,
`BRAIN/checkpoints/`, ...). The index, hygiene and checkpoint scripts still read
that layout, so an older knowledge base keeps working without migration. New
knowledge bases are created in the PARA layout by `/brain-init`.

## Search first

Before reading notes, search:

```bash
brain-search index --root BRAIN
brain-search query "your question" --root BRAIN --top 5
```

Open only the 1-3 best hits. `brain-search` is a Rust program with no external
dependencies; see [tools/brain-search/README.md](../tools/brain-search/README.md).
Without it, read `system/QUICK-REFERENCE.md` and `INDEX.md`, and treat the search
as limited.

## The entry lifecycle

Entries are not just dumped and forgotten — they move through a lifecycle. Capture
is cheap and high-volume; consolidation keeps the signal; durable knowledge gets
curated; stale entries are retired (not deleted).

![BRAIN entry lifecycle](./assets/brain-lifecycle.svg)

This lifecycle is expressed through the `status` field in each entry's
[frontmatter](./FRONTMATTER.md). In the PARA layout, a closed or superseded note is
also moved to `archives/`, so the active buckets stay small; the index does the
sorting either way.

`brain consolidate` is what actually moves entries along it: it synthesizes raw
checkpoints into durable entries *and* sets `status: archived` on the sources it
consumed. Without that second half the active set only ever grows.

In the PARA layout, consolidation also moves retired sources into `archives/`
with `git mv`.

## Glossary — domain vocabulary as entries, not a living file

Most tools model a project glossary as one file that gets edited in place
(`CONTEXT.md` in the ADR convention some teams use). BRAIN models it as regular
entries instead: one file per term under `areas/glossary/`, following the same
lifecycle as everything else. A redefined term isn't edited — a new entry
`supersedes` the old one, which becomes `status: superseded`.

This matters because term drift is real: a word's meaning in a codebase changes
over months, and losing the "it used to mean X, now it means Y, here's why" is
losing useful history. Modeling the glossary as dated, superseding entries keeps
that history for free, using the same mechanism decisions already use — no
separate system to maintain.
## INDEX.md — the read path

Instead of re-scanning the whole tree every time you want to know the current
state, `BRAIN/INDEX.md` is a single generated file with:

- a **current state** header (latest handoff, last checkpoint, active/retired counts)
- **active knowledge** grouped by type, newest first
- a **retired** section for superseded/archived entries, kept out of the way
- a **needs frontmatter** hygiene list for legacy entries

Regenerate it any time:

```bash
python .claude/skills/brain-ops/scripts/build_index.py /path/to/project
```

It has zero external dependencies and degrades gracefully: entries without
frontmatter are still indexed (by folder + filename) and flagged for migration.

See [`examples/sample-project/BRAIN/INDEX.md`](../examples/sample-project/BRAIN/INDEX.md)
for a generated index over a worked fictional example in the PARA layout.

## Hygiene — the verification path

`brain hygiene` is a deterministic report rather than an improvised review, so the
same knowledge base always produces the same findings:

```bash
python .claude/skills/brain-ops/scripts/brain_hygiene.py /path/to/project [--days N] [--strict]
```

It checks lifecycle consistency (`supersedes`/`superseded_by` vs `status`), broken
link targets, index staleness, active checkpoints past the staleness threshold,
missing frontmatter, and unknown `type`/`status` values. `--strict` exits non-zero
when anything is found, which makes it usable in CI.

## What's next

Shipped in 1.15.0: the PARA layout and word search with `brain-search` (BM25,
synonyms, stemming). Next could come the backlink graph (`links:` → "referenced
by") and a global layer for universal patterns. See
[ROADMAP.md](./ROADMAP.md).
