# Genesis Project Documentation

## Overview

Genesis is a focused set of skills for Claude Code centered on intelligent workflows: checkpoints, handoffs, memory, and cross-model collaboration. Built on the **BRAIN** system, battle-tested in daily cross-model work.

Since **brain 1.15.0**, BRAIN uses the **PARA layout** and the **`brain-search`** engine in Rust. Every BRAIN command searches first and opens only the best one to three notes.

## Project Structure

```
genesis/
├── .claude/
│   └── skills/
│       ├── brain/           ← Entry point: search first, then route BRAIN commands
│       ├── brain-init/      ← One-time setup of the PARA layout (+ templates/BRAIN/)
│       ├── brain-ops/       ← Daily operations (checkpoints, sessions, handoffs, hygiene)
│       └── brain-memory/    ← Remember and recall patterns through brain-search
├── tools/
│   └── brain-search/        ← Rust search engine (BM25, synonyms, stemmer), Linux + Windows
├── examples/
│   └── sample-project/      ← Fictional BRAIN in the PARA layout
├── docs/
│   ├── BRAIN.md             ← Architecture and PARA layout
│   ├── FRONTMATTER.md       ← Entry frontmatter standard
│   ├── ROADMAP.md           ← Timeline
│   ├── CONTRIBUTING.md      ← How to create skills
│   └── SKILL_DIRECTORY.md   ← All skills documented
├── install-global.ps1       ← Windows: link skills globally, optionally build brain-search
├── README.md                ← User-facing intro
├── CLAUDE.md                ← This file
├── LICENSE                  ← MIT
└── .gitignore
```

## Working with BRAIN

- Buckets: `projects/` (has an end), `areas/` (ongoing), `resources/` (kept for later),
  `archives/` (closed), `inbox/` (not sorted yet). `system/` holds the quick reference,
  taxonomy and search configuration.
- Search first:
  ```bash
  brain-search index --root BRAIN
  brain-search query "topic" --root BRAIN --top 5
  ```
- The scripts in `brain-ops/scripts/` read both the PARA layout and the flat 1.0 layout.

## Tests

```bash
for t in .claude/skills/brain-ops/scripts/test_*.py; do python3 "$t"; done
cargo test --locked --manifest-path tools/brain-search/Cargo.toml
```

## How Skills Work

Each skill lives in `.claude/skills/<name>/` and contains a `SKILL.md` with YAML frontmatter. Claude Code reads the frontmatter description to decide when to activate the skill.

The `brain` skill acts as the main entry point — it routes all `brain ...` phrases to the right sub-skill.

## Development Workflow

1. **Create skill** — Add to `.claude/skills/[name]/`
2. **Test locally** — Use in Claude Code session
3. **Document** — Add SKILL.md with proper frontmatter
4. **Commit** — Clear, descriptive messages
5. **Release** — Tag version, update ROADMAP

## Skill Format

```yaml
---
name: my-skill
description: >
  One-line description Claude uses to trigger this skill.
metadata:
  short-description: "Brief summary"
  category: "workflow"
  tags: ["tag1", "tag2"]
---

# my-skill — Title

## What it does
...
```

## Key Principles

- **Quality** — Each skill earns its place before release
- **Focus** — One skill, one responsibility
- **Composable** — Skills work together seamlessly
- **Transparent** — System patterns visible to users
- **Evolvable** — Grows with real-world feedback

## Timeline

See [docs/ROADMAP.md](docs/ROADMAP.md).

## Team

- **Creator:** themattwick
- **Contributors:** Community-driven

## Links

- GitHub: https://github.com/themattwick/claude-code-genesis
- Issues: https://github.com/themattwick/claude-code-genesis/issues
- Discussions: https://github.com/themattwick/claude-code-genesis/discussions
