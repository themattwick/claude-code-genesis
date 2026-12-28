---
type: reference
status: active
date: 2026-06-14
tags: [system, quick-reference, para]
summary: "Short guide for the agent: search first, then where and how to save a note in the PARA layout."
---

# BRAIN — Quick Reference (PARA layout, brain 1.15.0)

## Search first
```bash
brain-search index --root BRAIN
brain-search query "your question" --root BRAIN --top 5
```
Open only the 1-3 best hits. If `brain-search` is not installed, read `BRAIN/INDEX.md`
and say that the search was limited.

## When to write
- After hard debugging or analysis
- After discovering an important edge case
- After an architectural decision
- Every 60-90 minutes of long work (checkpoint)
- After extracting a reusable conclusion

## Where
1. **Bucket**, by how active the note is:
   - `projects/` — work with an end (a project, a task, its checkpoints and handoffs)
   - `areas/` — ongoing responsibilities with no end date (learnings, patterns, glossary)
   - `resources/` — material kept for possible later use (reference, experiments, specs and worksheets that are not decisions)
   - `archives/` — closed or superseded notes, kept for history
   - `inbox/` — new notes that do not have a place yet
2. **Type folder** inside the bucket: `decisions/`, `learnings/`, `patterns/`, `bugs/`,
   `checkpoints/`, `sessions/`, `handoffs/`, `glossary/`, `reference/`,
   `removed/`, `experiments/`.
3. **Attachments** go in `attachments/<bundle>/` next to the note they belong to.

`system/` holds this guide, the taxonomy and the `brain-search` configuration, not notes.

## How
- Frontmatter: `type`, `status`, `date`, `tags`, `summary`, all non-empty.
- Dated, descriptive filenames, e.g. `2026-06-12-orm-lazy-relations.md`.
- Be concrete: paths, examples, line numbers.
- A changed decision or term is a NEW note with `supersedes:`; move the old one to
  `archives/` with `git mv` and set `status: superseded`.
- After writing: rebuild `BRAIN/INDEX.md` and run `brain-search index --root BRAIN`.
