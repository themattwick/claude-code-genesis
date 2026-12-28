# BRAIN Entry Frontmatter

Every BRAIN entry may carry a small YAML frontmatter block. It is **optional** —
entries without it still work (they're indexed by folder + filename) — but adding
it makes entries filterable, gives them a lifecycle, and powers `BRAIN/INDEX.md`.

## The standard

```yaml
---
type: decision          # checkpoint | session | decision | bug | learning | pattern | handoff | glossary | removal | reference | spec | experiment | unicorn | note | context | tool | audit | index
status: active          # active | proposed | tested | done | superseded | archived | skeleton
date: 2026-06-12        # ISO date (YYYY-MM-DD)
tags: [auth, jwt]       # free-form, lowercase
supersedes: 2026-05-01-old-auth.md     # optional — this entry replaces that one
superseded_by: 2026-07-01-new-auth.md  # optional — set on the old entry, points forward
links: [bugs/2026-06-11-n-plus-1.md]   # optional — related entries
confidence: tentative   # optional — tentative | confirmed (learnings and patterns)
scope: project          # optional — project | global
projects: [shop, api]   # optional — where it was confirmed
summary: "One sentence saying what the note contains."   # recommended in 1.15.0
---

> Write the comment-free form in real entries: `type: decision`, not
> `type: decision   # …`. The parser reads everything after the colon as the value.
```

## Fields

| Field | Required | Purpose |
|-------|----------|---------|
| `type` | recommended | Entry category. Falls back to the folder name if omitted. |
| `status` | recommended | Lifecycle state. Defaults to `active`. `superseded`/`archived` move the entry to the "Retired" section of the index, out of the way of current knowledge. |
| `date` | recommended | ISO date. Falls back to the date parsed from the filename. |
| `tags` | optional | Lowercase keywords for filtering and (later) search. |
| `supersedes` | optional | Filename of the entry this one replaces. Pair with `status: superseded` on the old entry. |
| `superseded_by` | optional | Set on the old entry, pointing forward to its replacement. `brain hygiene` flags a mismatch between the two sides. |
| `links` | optional | Related entries, as `folder/filename.md` paths. The basis for the future backlink graph. |
| `confidence` | optional | `tentative` or `confirmed`. Meant for learnings and patterns. Missing = not stated (shown as "—"); it is never assumed to be `tentative`. |
| `scope` | optional | `project` (default) or `global`. |
| `projects` | optional | Projects in which the entry was confirmed. Used for promotion. |
| `summary` | recommended (1.15.0) | One sentence about the note. `brain-search` gives it its own field weight. |

### Promotion to global

An entry with `confidence: confirmed` that lists **2 or more distinct `projects`** is
*promotable*: the index shows its scope as `global (promoted)` and `brain hygiene`
reports `promotion-due` until you set `scope: global` in the file. `scope: global`
without `confidence: confirmed` is reported as `global-unconfirmed`, and an entry left
`tentative` for more than 60 days as `tentative-stale`. Entries without
these fields are unaffected. (Adapted from ECC's continuous-learning-v2, MIT.)

## Lifecycle

**Retire** is the one word for taking an entry out of the active set. It is never a
deletion, and it happens one of two ways, recorded in `status`:

- **active** — current, trusted knowledge
- **superseded** — replaced by a newer entry (keep for history; see `supersedes`)
- **archived** — no longer relevant, kept for the record

An entry that is replaced is retired as `superseded`; one that is merely finished with is
retired as `archived`.

`status` is how hot/cold separation works, and the index does the sorting.
In the PARA layout of brain 1.15.0, a retired note (`superseded` or `archived`) is
also moved to `archives/` with `git mv`, so the active buckets stay small. In the
flat 1.0 layout the note stays in its folder.

This applies beyond decisions. A `glossary/` entry whose meaning changes follows
the same pattern: don't edit the old definition in place, write a new entry with
`supersedes:`, and set `status: superseded` on the old one. The history of how a
term's meaning drifted is worth keeping, not overwriting.

## Migrating existing entries

You don't have to migrate everything at once. Run the index generator and it will
list entries still missing frontmatter under a "Needs frontmatter" section — a
ready-made TODO list. Add frontmatter as you touch each entry.

See [BRAIN.md](./BRAIN.md) for how this fits the overall architecture.
