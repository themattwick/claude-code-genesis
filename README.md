# Genesis — Skills for Claude Code

**The origin of intelligent workflows.**

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](./LICENSE)
[![Claude Code](https://img.shields.io/badge/Claude%20Code-2.1%2B-green.svg)]()

Genesis is a focused set of skills for Claude Code, built on the **BRAIN** system — a memory layer battle-tested in daily cross-model work (Claude ↔ Grok). Start with checkpoints, handoffs, and persistent memory.

**Version 1.15.0** organizes BRAIN in the **PARA layout** and adds **`brain-search`**, a small search engine written in Rust with no external dependencies. The rule is simple: *search first, then open only the best one to three notes.*

## Why Genesis?

Claude Code is powerful, but context is fragile. Genesis solves real problems:
- 💾 **Lost progress?** Save checkpoints, resume anywhere
- 🔄 **Switching models?** Hand off context to Opus or Sonnet without losing state
- 🧠 **Forgetting patterns?** Remember what you learned across sessions
- 🔎 **Too many notes to read?** Search them by words, synonyms and word stems

## Installation

Copy the skills you want into your project's `.claude/skills/` directory:

```bash
# Clone the repo
git clone https://github.com/themattwick/claude-code-genesis.git

# Copy all brain skills to your project
cp -r claude-code-genesis/.claude/skills/brain* your-project/.claude/skills/
```

On Windows, `install-global.ps1` links the skills into `~/.claude/skills` for every
project and can build `brain-search` when Rust is installed (see below).

**Old global skills shadow new ones.** A skill in `~/.claude/skills` overrides a project
skill of the same name. If you installed `brain`, `brain-init`, `brain-ops` or
`brain-memory` globally before 1.15.0, those older copies win over the 1.15.0 skills in
your projects. `install-global.ps1` checks for them and prints a warning with the update
command: `powershell -ExecutionPolicy Bypass -File .\install-global.ps1 -Force`. It
replaces the existing skills with links to this clone and keeps a backup of real
directories as `<name>.bak-<timestamp>`. You can also move the old global skill folders
away by hand.

Then use them in any Claude Code session:

```
/brain-init         # one-time project init in the PARA layout (user-invoked)
brain search "how did we fix the list endpoint"
brain checkpoint "Designed database schema"
brain load           # check current state
brain handoff        # prepare context for another model
```

## Brain System: Core Foundation

Genesis is built on the **Project BRAIN** system — a filesystem-based long-term memory shared between AI sessions and models. Just markdown in folders, versioned by git, readable by any model. No database.

### How knowledge flows

![BRAIN entry lifecycle](./docs/assets/brain-lifecycle.svg)

Entries aren't dumped and forgotten — they move through a lifecycle. Capture is cheap; consolidation keeps the signal; durable knowledge gets curated; stale entries are retired, not deleted. In the PARA layout, closed and superseded notes also move to `archives/`. A generated [`BRAIN/INDEX.md`](./docs/BRAIN.md) gives you a one-look current state, and `brain-search` finds the notes that match a question. See [FRONTMATTER.md](./docs/FRONTMATTER.md) for the entry format.

### Core Skills (1.15.0)

| Skill | Purpose | Status |
|-------|---------|--------|
| **brain** | Entry point: search first, then route load, search, checkpoint, session, handoff, consolidate, hygiene | ✅ Ready |
| **brain-init** | One-time project setup in the PARA layout | ✅ Ready |
| **brain-ops** | Daily operations (checkpoints, sessions, handoffs, consolidation, hygiene) | ✅ Ready |
| **brain-memory** | Remember and recall patterns through `brain-search` | ✅ Ready |

### Available Commands

```bash
# Setup & initialization
/brain-init                      # One-time project setup in the PARA layout (user-invoked skill)

# Find things (search first)
brain search "topic"             # brain-search query, then open the best 1-3 hits
brain load                       # Current state (INDEX.md) plus search hits for the task
brain status                     # Quick status

# Daily operations
brain checkpoint "description"   # Save progress snapshot (projects/checkpoints/)
brain session                    # Session summary (projects/sessions/)
brain handoff                    # Prepare cross-model context transfer (projects/handoffs/)
brain hygiene                    # Health check on BRAIN/ structure and search configuration
brain index                      # Regenerate BRAIN/INDEX.md from entries

# Knowledge management
brain consolidate                # Synthesize checkpoints into decisions/learnings, move sources to archives/
brain organize                   # Same as consolidate
brain remember "pattern"         # Save a pattern (areas/patterns/)
brain recall "topic"             # Find a pattern through search
```

### BRAIN Directory Structure (PARA layout)

Each project gets a `BRAIN/` directory after running `/brain-init`. Pick the bucket
first, by how active the note is; the type folder lives inside the bucket.

```
BRAIN/
├── INDEX.md         # Auto-generated current state + entry index
├── projects/        # Work with an end
│   ├── checkpoints/ # Progress snapshots (save/resume)
│   ├── sessions/    # Session summaries
│   ├── handoffs/    # Cross-model transfer docs
│   └── <project>/   # decisions/, bugs/, ... for one project
├── areas/           # Ongoing responsibilities: learnings/, patterns/, glossary/
├── resources/       # Kept for later: reference/, experiments/
├── archives/        # Closed or superseded notes, kept for history
├── inbox/           # New notes that do not have a place yet
└── system/          # QUICK-REFERENCE.md, taxonomy.yaml, brain-search/ config
```

The older flat 1.0 layout (type folders directly under `BRAIN/`) is still read by
the scripts, so an existing knowledge base keeps working without migration.

## brain-search

`tools/brain-search/` is a Rust command-line search engine for BRAIN notes. It ranks
notes with BM25, expands queries with synonyms, and stems Polish and English words.
It has no external dependencies and builds on Linux and Windows.

```bash
cargo build --release --locked --manifest-path tools/brain-search/Cargo.toml

tools/brain-search/target/release/brain-search index --root BRAIN
tools/brain-search/target/release/brain-search query "lazy relations in list endpoints" --root BRAIN --top 5
tools/brain-search/target/release/brain-search check --root BRAIN
```

On Windows the binary is `brain-search.exe`. Details: [tools/brain-search/README.md](./tools/brain-search/README.md).

## See It In Action

Want to know what a real `BRAIN/` looks like after a week of work? Check out
[examples/sample-project/](./examples/sample-project) — a worked fictional example in
the PARA layout with checkpoints, a decision (and a superseded one in `archives/`),
a bug linked to its learning, an experiment card, a cross-model handoff, and a
generated [`INDEX.md`](./examples/sample-project/BRAIN/INDEX.md) tying it all together.

## Philosophy

- **Quality over quantity** — Each skill earns its place
- **Single responsibility** — Each skill solves one problem well
- **Composable** — Skills work together seamlessly
- **Transparent** — System prompts and patterns visible
- **Evolvable** — Grows with real-world feedback

## Roadmap

See [ROADMAP.md](./docs/ROADMAP.md) for what's shipped, what's next, and what's
still just an idea.

## Documentation

- **[BRAIN.md](./docs/BRAIN.md)** — BRAIN architecture, PARA layout, entry lifecycle, and the index
- **[FRONTMATTER.md](./docs/FRONTMATTER.md)** — Entry frontmatter standard
- **[brain-search README](./tools/brain-search/README.md)** — Build and use the search engine
- **[CLAUDE.md](./CLAUDE.md)** — Project structure and setup
- **[ROADMAP.md](./docs/ROADMAP.md)** — what's shipped, next, and exploring
- **[CONTRIBUTING.md](./docs/CONTRIBUTING.md)** — How to create skills
- **[Skills Directory](./docs/SKILL_DIRECTORY.md)** — All skills documented

## License

MIT — Use freely in your projects.

## Support

- 🐛 **Issues:** [Report bugs](https://github.com/themattwick/claude-code-genesis/issues)
- 💬 **Discussions:** [Share ideas](https://github.com/themattwick/claude-code-genesis/discussions)
- 📚 **Docs:** [Full documentation](./docs)

---

**Built with 🧠 by [themattwick](https://github.com/themattwick)**

*"The origin of intelligent workflows."*
