# BRAIN in the PARA layout (brain 1.15.0)

This directory is the long-term memory of the fictional *TaskFlow* project, shared
between sessions and between AI tools. It is plain markdown in folders, versioned
by git.

## Layout

Pick the bucket first (how active the note is), then the type folder inside it.

| Bucket | Holds |
|---|---|
| `projects/` | Work with an end: one folder per project, plus `checkpoints/` and `handoffs/` |
| `areas/` | Ongoing responsibilities: learnings, patterns, glossary |
| `resources/` | Material for later: reference notes (including specs), experiment cards |
| `archives/` | Closed or superseded notes, kept for history |
| `inbox/` | New notes that have not been sorted yet |
| `system/` | This README, `QUICK-REFERENCE.md`, `taxonomy.yaml`, `brain-search/` config |

## Rules

1. Search before larger work: `brain-search query "..." --root BRAIN`.
2. Write a note after meaningful progress, a diagnosis or a decision.
3. Use dated, descriptive filenames.
4. Be specific: file paths, code examples, line numbers.
5. Record a changed decision or term as a new note with `supersedes:`; move the old
   note to `archives/`.
6. After writing, rebuild `INDEX.md` and the search index.
