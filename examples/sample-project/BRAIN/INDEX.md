# BRAIN — Index

_Auto-generated 2026-12-28 09:05. Do not edit by hand — run `build_index.py`._

## Current state

- **Latest handoff:** [HANDOFF — Claude → Grok — 2026-06-12](projects/handoffs/2026-06-12-claude-to-grok.md) (2026-06-12)
- **Active entries:** 6  ·  **Retired:** 3
- **Learnings & patterns:** 0 global  ·  0 tentative

## Active knowledge

### Decisions (1)

| Date | Title | Tags |
|------|-------|------|
| 2026-06-10 | [Decision — JWT access/refresh tokens over server-side sessions](projects/taskflow/decisions/2026-06-10-jwt-vs-sessions.md) | `auth`, `jwt`, `security` |

### Learnings (1)

| Date | Title | Confidence | Scope | Tags |
|------|-------|------------|-------|------|
| 2026-06-12 | [Learning — Lazy ORM relations are an N+1 trap in list endpoints](areas/learnings/2026-06-12-orm-lazy-relations.md) | confirmed | project | `orm`, `performance`, `testing` |

### Patterns (1)

| Date | Title | Confidence | Scope | Tags |
|------|-------|------------|-------|------|
| 2026-06-13 | [Pattern — Assert a query-count ceiling on list endpoints](areas/patterns/2026-06-13-query-count-ceiling.md) | confirmed | project | `testing`, `performance`, `orm` |

### Bugs (1)

| Date | Title | Tags |
|------|-------|------|
| 2026-06-11 | [N+1 query on GET /tasks (assignee lookup)](projects/taskflow/bugs/2026-06-11-task-list-n-plus-1.md) | `performance`, `orm` |

### Handoffs (1)

| Date | Title | Tags |
|------|-------|------|
| 2026-06-12 | [HANDOFF — Claude → Grok — 2026-06-12](projects/handoffs/2026-06-12-claude-to-grok.md) | `auth`, `handoff` |

### Experiments (1)

| Date | Title | Tags |
|------|-------|------|
| 2026-06-14 | [Experiment — Cache repeated GET /tasks list responses](resources/experiments/2026-06-14-response-cache-for-task-lists.md) | `performance`, `cache`, `tasks` |

## Retired (superseded / archived)

| Date | Title | Tags |
|------|-------|------|
| 2026-06-11 | [Checkpoint — Task filtering endpoint + spotted an N+1](archives/checkpoints/2026-06-11-0930-task-filtering-n-plus-1.md) | `tasks`, `performance` |
| 2026-06-10 | [Checkpoint — Auth middleware wired into the request pipeline](archives/checkpoints/2026-06-10-1420-auth-middleware-wired.md) | `auth`, `jwt` |
| 2026-05-20 | [Decision — Start with HTTP Basic Auth for the prototype](archives/decisions/2026-05-20-basic-auth-first-pass.md) | `auth`, `security` |
