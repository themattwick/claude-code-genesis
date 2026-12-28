# Skill Directory

Complete catalog of all skills in the Genesis hub.

## Core Skills (brain 1.15.0, PARA layout)

### brain
**Entry point for BRAIN** — Searches first with `brain-search`, then routes BRAIN actions.

- Trigger: "brain ...", "brain search", "brain checkpoint", "brain handoff", "brain load"
- Routes to: `brain-init` (setup) or `brain-ops` (operations)
- Location: `.claude/skills/brain/`

---

### brain-init
**One-time BRAIN setup** — Creates `BRAIN/` in the PARA layout.

- Trigger: `/brain-init` (user-invoked)
- Creates: `BRAIN/projects/`, `BRAIN/areas/`, `BRAIN/resources/`, `BRAIN/archives/`, `BRAIN/inbox/`, `BRAIN/system/`
- Location: `.claude/skills/brain-init/`

---

### brain-ops
**Daily BRAIN operations** — Checkpoints, handoffs, hygiene, consolidation.

- Trigger: "brain checkpoint", "brain handoff", "brain hygiene", "brain consolidate"
- Scripts: `create_checkpoint.py` (timestamped entries), `build_index.py`
  (regenerate `INDEX.md`), `brain_hygiene.py` (deterministic health report)
- Location: `.claude/skills/brain-ops/`

---

### brain-memory
**Persistent learning** — Save a pattern and recall what is known through `brain-search`.

- Trigger: "brain remember", "brain recall"
- Status: ready (patterns in `areas/patterns/`, learnings in `areas/learnings/`)
- Location: `.claude/skills/brain-memory/`

---

## See It In Action

[`examples/sample-project/`](../examples/sample-project) shows a healthy `BRAIN/`
in the PARA layout after about a week of work — checkpoints, a decision record, an N+1 bug with
its extracted learning, and a cross-model handoff. The fastest way to understand
how the pieces fit together.

## Roadmap Skills

See [ROADMAP.md](./ROADMAP.md) for planned skills:
- `genesis-research` (v1.1)
- `genesis-tdd` (v1.1)
- `genesis-performance` (v1.2)

## Tool: brain-search

**Word search for BRAIN notes, written in Rust** — BM25 ranking, synonyms and a
Polish/English stemmer, no external dependencies. Builds on Linux and Windows.

- Commands: `brain-search index`, `brain-search query`, `brain-search check`
- Location: `tools/brain-search/` (see its README)
