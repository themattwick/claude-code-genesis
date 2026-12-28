---
type: experiment
status: active
date: 2026-06-14
tags: [performance, cache, tasks]
summary: "Idea to test: cache GET /tasks responses for repeated list views."
links: [projects/taskflow/bugs/2026-06-11-task-list-n-plus-1.md]
---

# Experiment — Cache repeated GET /tasks list responses

**Idea:** keep a short-lived cache of `GET /tasks` responses for identical
filter and pagination parameters.

**Hypothesis:** at least half of list requests repeat the same parameters within
30 seconds, so a cache would cut database load without users seeing stale data.

**How to test:**
1. Log list requests with their parameters for one day (no response bodies).
2. Count how many repeat within 30 seconds.
3. If the share is above 50%, add an in-memory cache with a 30-second TTL and
   invalidate it on any task write.

**How we will know the result:** the repeat share from step 2, plus p50/p95
latency of `GET /tasks` before and after the cache.

**Related:** `projects/taskflow/bugs/2026-06-11-task-list-n-plus-1.md`
