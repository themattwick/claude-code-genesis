#!/usr/bin/env python3
"""
Generates BRAIN/INDEX.md — a single, auto-maintained entry point for `brain load`.

Scans every entry in BRAIN/, reads its frontmatter (with graceful fallbacks for
legacy entries that have none), and writes a structured index: a current-state
header plus tables grouped by entry type. Active and superseded/archived entries
are separated so stale knowledge stops competing with current knowledge.

Zero external dependencies — a minimal frontmatter parser keeps this portable.

Usage:
    python3 build_index.py [path-to-project-root]
"""
import sys
from datetime import datetime
from pathlib import Path

from _brain_common import (REMOVAL_FIELDS, collect_entries, field_text, find_brain_root,
                           order_types, pluralize_type)


TRUST_TYPES = {"learning", "pattern"}


def scope_label(e: dict) -> str:
    return "global (promoted)" if e["promotable"] else e["scope"]


def render_table(entries: list[dict], trust: bool = False) -> str:
    """`trust` adds Confidence and Scope columns (learnings and patterns only —
    the fields mean little for a checkpoint, and a column of dashes is noise)."""
    if trust:
        rows = ["| Date | Title | Confidence | Scope | Tags |",
                "|------|-------|------------|-------|------|"]
    else:
        rows = ["| Date | Title | Tags |", "|------|-------|------|"]
    for e in sorted(entries, key=lambda x: x["date"], reverse=True):
        tags = ", ".join(f"`{t}`" for t in e["tags"]) or "—"
        link = f"[{e['title']}]({e['path']})"
        if trust:
            rows.append(f"| {e['date']} | {link} | {e['confidence'] or '—'} | "
                        f"{scope_label(e)} | {tags} |")
        else:
            rows.append(f"| {e['date']} | {link} | {tags} |")
    return "\n".join(rows)


def render_type_section(entries: list[dict], trust: bool = False) -> str:
    """One type's entries: the loose ones as a table, each nested collection
    as its own subsection.

    Nesting is not cosmetic here. A wayfinder map with twenty tickets would
    otherwise contribute twenty rows to a flat table, in date order, mixed in
    with unrelated entries — the collection stops being legible exactly when
    it gets big enough to need an index. Grouping keeps a collection readable
    and keeps one large collection from burying every loose entry beside it.
    """
    loose = [e for e in entries if not e["group"]]
    out = []
    if loose:
        out.append(render_table(loose, trust) + "\n")

    grouped: dict[str, list[dict]] = {}
    for e in entries:
        if e["group"]:
            # Group by the FIRST path segment, so "podzial-domen" and
            # "podzial-domen/issues" stay one collection rather than two.
            grouped.setdefault(e["group"].split("/")[0], []).append(e)

    for name in sorted(grouped):
        members = grouped[name]
        out.append(f"#### `{name}/` ({len(members)})\n")
        out.append(render_table(members, trust) + "\n")
    return "\n".join(out)


def render_removed(entries: list[dict]) -> str:
    """The "do not restore" list: what was deliberately removed, why, what replaced
    it, and the one condition under which bringing it back would be right. Four
    fields, so a reader can act without opening the entry."""
    def cell(e: dict, key: str) -> str:
        return (field_text(e["meta"], key) or "—").replace("|", "\\|")
    rows = ["| Removed | Why | Replacement | Return if |", "|---|---|---|---|"]
    for e in sorted(entries, key=lambda x: x["date"], reverse=True):
        rows.append(f"| [{cell(e, REMOVAL_FIELDS[0])}]({e['path']}) | "
                    + " | ".join(cell(e, k) for k in REMOVAL_FIELDS[1:]) + " |")
    return "\n".join(rows)


def render_index(entries: list[dict]) -> str:
    active = [e for e in entries if e["status"] == "active"]
    retired = [e for e in entries if e["status"] != "active"]
    now = datetime.now().strftime("%Y-%m-%d %H:%M")

    out = [f"# BRAIN — Index\n", f"_Auto-generated {now}. Do not edit by hand — "
           f"run `build_index.py`._\n"]

    # Current state
    handoffs = [e for e in active if e["type"] == "handoff"]
    checkpoints = [e for e in active if e["type"] == "checkpoint"]
    out.append("## Current state\n")
    if handoffs:
        latest = sorted(handoffs, key=lambda x: x["date"], reverse=True)[0]
        out.append(f"- **Latest handoff:** [{latest['title']}]({latest['path']}) "
                   f"({latest['date']})")
    if checkpoints:
        latest_cp = sorted(checkpoints, key=lambda x: x["date"], reverse=True)[0]
        out.append(f"- **Last checkpoint:** [{latest_cp['title']}]({latest_cp['path']}) "
                   f"({latest_cp['date']})")
    out.append(f"- **Active entries:** {len(active)}  ·  "
               f"**Retired:** {len(retired)}")
    trusted = [e for e in active if e["type"] in TRUST_TYPES]
    if trusted:
        out.append(f"- **Learnings & patterns:** "
                   f"{sum(1 for e in trusted if e['scope'] == 'global')} global  ·  "
                   f"{sum(1 for e in trusted if e['confidence'] == 'tentative')} tentative")
    out.append("")

    removed = [e for e in active if e["type"] == "removal"]
    if removed:
        out.append(f"### Deliberately removed — do not restore ({len(removed)})\n")
        out.append(render_removed(removed) + "\n")

    # Active entries grouped by type. Known types render in a preferred
    # order; any other type (a typo, or a new one like "glossary") still
    # gets its own section instead of silently vanishing from the index.
    out.append("## Active knowledge\n")
    # Removals already have their own block in the header; not listed twice.
    present_types = {e["type"] for e in active if e["type"] != "removal"}
    for t in order_types(present_types):
        group = [e for e in active if e["type"] == t]
        if not group:
            continue
        out.append(f"### {pluralize_type(t)} ({len(group)})\n")
        out.append(render_type_section(group, trust=t in TRUST_TYPES))

    # Retired (superseded / archived) — kept out of the way
    if retired:
        out.append("## Retired (superseded / archived)\n")
        out.append(render_table(retired) + "\n")

    # Hygiene note: entries still missing frontmatter
    legacy = [e for e in entries if not e["has_frontmatter"]]
    if legacy:
        out.append(f"## Needs frontmatter ({len(legacy)})\n")
        out.append("These entries were indexed via fallback (folder + filename). "
                   "Add frontmatter to make them filterable:\n")
        for e in legacy:
            out.append(f"- `{e['path']}`")
        out.append("")

    return "\n".join(out)


def main() -> None:
    start = Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else Path.cwd()
    brain_root = find_brain_root(start)
    if not brain_root:
        print("Could not find a BRAIN/ directory at or above:", start)
        sys.exit(1)

    entries = collect_entries(brain_root)
    index_path = brain_root / "INDEX.md"
    index_path.write_text(render_index(entries), encoding="utf-8")
    print(f"Wrote {index_path}  ({len(entries)} entries indexed)")


if __name__ == "__main__":
    main()
