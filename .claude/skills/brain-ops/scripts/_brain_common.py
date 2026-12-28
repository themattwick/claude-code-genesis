#!/usr/bin/env python3
"""
Shared helpers for the brain-ops scripts.

Locating BRAIN/, parsing entry frontmatter and normalizing entries must behave
identically for every tool that reads the knowledge base — otherwise the index
and the hygiene report can disagree about the same file. This module is the
single source of truth for that logic.

Zero external dependencies, so the scripts stay portable.
"""
import re
from pathlib import Path

# "specs" is listed only so OLD flat 1.0 bases (BRAIN/specs/) are still read;
# nothing creates a specs/ folder any more.
ENTRY_DIRS = ["handoffs", "checkpoints", "sessions", "decisions", "bugs",
              "learnings", "patterns", "glossary", "reference", "specs", "removed",
              "experiments", "unicorns"]

# PARA layout (brain 1.15.0): type folders live INSIDE buckets, e.g.
# BRAIN/projects/task-tracker/decisions/ or BRAIN/areas/learnings/.
# The flat v1.0 layout (BRAIN/decisions/, ...) is still read, so an older
# knowledge base keeps working without migration.
PARA_BUCKETS = ["projects", "areas", "resources", "archives", "inbox"]
# Inside a bucket these hold evidence attached to a note, not notes.
ATTACHMENT_DIRS = {"attachments"}
SKIP_FILES = {"INDEX.md", "README.md", "QUICK-REFERENCE.md"}

# A directory holding this file contains MATERIAL, not entries: sample output,
# a prototype, imported documents, anything that lives in BRAIN/ as evidence
# attached to an entry rather than as an entry itself. It and everything below
# it is skipped by every tool that reads the knowledge base.
#
# Why a marker file and not a name pattern or a type allowlist: a pattern like
# "prototyp*" silently stops working the day someone names a directory
# differently, and skipping unknown TYPES would also silence the case this
# check exists for — a real entry with a typo in its type. A marker is visible
# when you open the directory and says what it means.
#
# Measured on a real base: without it, 47 prototype files written in a
# different format (OKF concepts and rules, `type: Business Rule`) produced 50
# MEDIUM hygiene findings, every one a false positive. A control that reports
# noise stops being read.
NOT_ENTRIES_MARKER = ".not-brain-entries"
DATE_RE = re.compile(r"(\d{4}-\d{2}-\d{2})")

VALID_TYPES = {"checkpoint", "session", "decision", "bug", "learning",
               "pattern", "handoff", "glossary", "reference", "spec", "removal",
               # brain 1.15.0: experiment cards, standout findings, and plain notes
               # that sit directly in a PARA bucket or project folder.
               "experiment", "unicorn", "note",
               # Types listed in the BRAIN hub taxonomy (system/taxonomy.yaml):
               # folder entry files, tool descriptions, audit results, generated lists.
               "context", "tool", "audit", "index"}
# `skeleton` is written by the PreCompact hook and finished by the SessionStart hook;
# it is a real status, so hygiene must not report it as unknown.
# `proposed`, `tested` and `done` track experiment and project cards (BRAIN hub
# taxonomy); without them hygiene reported every such card as an unknown status.
VALID_STATUSES = {"active", "proposed", "tested", "done", "superseded", "archived",
                  "skeleton"}

# Trust fields (optional). Adapted from the continuous-learning-v2 skill in ECC
# (affaan-m/ECC), MIT. `confidence` says how sure we are; `scope` says where the
# entry applies; `projects` lists where it was actually confirmed.
VALID_CONFIDENCE = {"tentative", "confirmed"}
VALID_SCOPES = {"project", "global"}
# A confirmed entry seen in this many distinct projects is promotable to global.
PROMOTE_MIN_PROJECTS = 2

LINK_FIELDS = ("links", "supersedes", "superseded_by")

# Section order in the generated index. Reference material (decisions,
# glossary, spec notes, reference) surfaces before working history. Any type not
# listed here still gets its own section — appended alphabetically —
# instead of silently vanishing from the index.
PREFERRED_TYPE_ORDER = ["decision", "glossary", "spec", "learning", "pattern",
                        "bug", "reference", "removal", "handoff", "session", "checkpoint"]

# Folder -> type, where the type is not just the folder name minus its "s".
TYPE_FROM_FOLDER = {"removed": "removal"}

# A removal entry records something deliberately taken out, so nobody puts it back.
# These four frontmatter fields are what the index shows and what hygiene requires.
# Adapted from the living-docs-governance skill in ECC (affaan-m/ECC), MIT.
REMOVAL_FIELDS = ("removed", "reason", "replacement", "return_if")

# Section-header plurals that don't follow the plain "+s" rule.
TYPE_PLURALS = {"glossary": "Glossary terms"}


def order_types(present_types) -> list[str]:
    """Preferred types first (if present), then any others alphabetically."""
    ordered = [t for t in PREFERRED_TYPE_ORDER if t in present_types]
    ordered += sorted(set(present_types) - set(ordered))
    return ordered


def pluralize_type(entry_type: str) -> str:
    return TYPE_PLURALS.get(entry_type, f"{entry_type.capitalize()}s")


def find_brain_root(start: Path) -> Path | None:
    """Locate a BRAIN/ directory at or above the start path."""
    candidates = [start / "BRAIN", start]
    candidates += [p / "BRAIN" for p in start.parents]
    for c in candidates:
        if (c / "checkpoints").exists() or c.name == "BRAIN" and c.exists():
            return c
    return None


def parse_frontmatter(text: str) -> dict:
    """Parse a leading --- ... --- YAML-ish block. Supports scalars and [lists]."""
    # A UTF-8 BOM (Windows editors) hid the frontmatter: archived entries read as active.
    text = text.lstrip("\ufeff")
    if not text.startswith("---"):
        return {}
    end = text.find("\n---", 3)
    if end == -1:
        return {}
    block = text[3:end].strip("\n")
    meta: dict = {}
    for line in block.splitlines():
        if ":" not in line:
            continue
        key, _, value = line.partition(":")
        key, value = key.strip(), value.strip()
        if value.startswith("[") and value.endswith("]"):
            items = [v.strip() for v in value[1:-1].split(",") if v.strip()]
            meta[key] = items
        else:
            meta[key] = value
    return meta


def extract_title(text: str, fallback: str) -> str:
    """First markdown H1, else a humanized filename."""
    for line in text.splitlines():
        if line.startswith("# "):
            return line[2:].strip()
    return fallback


def humanize(filename: str) -> str:
    stem = re.sub(r"^\d{4}-\d{2}-\d{2}(-\d{4})?-", "", Path(filename).stem)
    return stem.replace("-", " ")


def trust_fields(meta: dict) -> dict:
    """Confidence / scope for one entry, with defaults that never break old entries.

    - Missing `confidence` stays "" (shown as "—"). It is NOT defaulted to
      "tentative": that would stamp every pre-existing entry with a claim nobody
      made.
    - Missing `scope` is "project" — the narrow, safe reading.
    - `promotable`: stated scope is "project", confidence is "confirmed", and the
      entry lists at least PROMOTE_MIN_PROJECTS distinct `projects`. The effective
      `scope` is then "global" even before anyone edits the file; hygiene reports it
      as a to-do so the file catches up.
    """
    confidence = str(meta.get("confidence", "")).strip().lower()
    stated = str(meta.get("scope", "project")).strip().lower() or "project"
    projects = {p.strip().lower() for p in as_list(meta.get("projects")) if p.strip()}
    promotable = (stated == "project" and confidence == "confirmed"
                  and len(projects) >= PROMOTE_MIN_PROJECTS)
    return {
        "confidence": confidence,
        "stated_scope": stated,
        "scope": "global" if (stated == "global" or promotable) else stated,
        "projects": sorted(projects),
        "promotable": promotable,
    }


def read_entry(path: Path, folder: str, brain_root: Path) -> dict:
    """Build a normalized entry record, applying fallbacks for missing fields.

    `path` in the record is relative to BRAIN/ and POSIX-separated, so it is
    usable as a link target and as a stable identity key on every platform.
    For an entry sitting directly in a known folder this is exactly the old
    "<folder>/<name>" — the change is only visible for nested entries.

    `group` is the sub-path between the folder and the file ("" at the top
    level). It lets a caller keep a nested collection together instead of
    letting its members flood the flat table for their type.
    """
    text = path.read_text(encoding="utf-8", errors="replace")
    meta = parse_frontmatter(text)
    date_match = DATE_RE.search(path.name)
    rel = path.relative_to(brain_root)
    # relative_to() yields "." for a file sitting directly in the folder. Compare
    # against it exactly — stripping dots would also mangle a real directory name
    # that happens to contain one.
    sub = rel.parent.relative_to(folder).as_posix()
    return {
        "type": meta.get("type", TYPE_FROM_FOLDER.get(folder, folder.rstrip("s"))),
        "status": meta.get("status", "active"),
        "date": meta.get("date") or (date_match.group(1) if date_match else "—"),
        "tags": meta.get("tags", []),
        "title": extract_title(text, humanize(path.name)),
        "path": rel.as_posix(),
        "group": "" if sub == "." else sub,
        "has_frontmatter": bool(meta),
        "meta": meta,
        "file": path,
        **trust_fields(meta),
    }


def collect_entries(brain_root: Path) -> list[dict]:
    """Read every entry under the known BRAIN/ subfolders, at any depth.

    ⚠️ It recurses, and that is the point. The first version globbed one level
    deep, so a folder holding a nested collection — a wayfinder map with its
    tickets, a spec with its research notes — was indexed as ZERO entries and
    nothing said so. Measured on a real base: 80 files under specs/, 10 in the
    index, 70 invisible, and the gap had been there since the first run. An
    index that silently omits most of a folder is worse than no index, because
    it looks complete.
    """
    entries = []
    for folder in ENTRY_DIRS:
        d = brain_root / folder
        if not d.exists():
            continue
        for path in sorted(d.rglob("*.md")):
            if path.name in SKIP_FILES or is_material(path, d):
                continue
            entries.append(read_entry(path, folder, brain_root))
    entries += collect_para_entries(brain_root)
    return entries


def is_para_layout(brain_root: Path) -> bool:
    """True when BRAIN/ uses PARA buckets (any of projects/, areas/, ...)."""
    return any((brain_root / b).is_dir() for b in PARA_BUCKETS)


def collect_para_entries(brain_root: Path) -> list[dict]:
    """Read every note inside the PARA buckets, at any depth.

    The entry type comes from the frontmatter `type`. Without frontmatter it
    comes from the nearest type folder above the file (decisions/ -> decision,
    removed/ -> removal); a note sitting straight in a bucket or project folder
    falls back to that folder's name. `system/` holds the quick reference and
    taxonomy, not entries, and is not scanned.
    """
    entries = []
    for bucket in PARA_BUCKETS:
        root = brain_root / bucket
        if not root.is_dir():
            continue
        for path in sorted(root.rglob("*.md")):
            if path.name in SKIP_FILES or is_material(path, root):
                continue
            rel_parts = path.relative_to(root).parts[:-1]
            if ATTACHMENT_DIRS.intersection(rel_parts):
                continue
            folder = root
            for i in range(len(rel_parts) - 1, -1, -1):
                if rel_parts[i] in ENTRY_DIRS:
                    folder = root.joinpath(*rel_parts[: i + 1])
                    break
            else:
                if rel_parts:
                    folder = root.joinpath(*rel_parts)
            entry = read_entry(path, folder.relative_to(brain_root).as_posix(), brain_root)
            if not entry["has_frontmatter"] or "type" not in entry["meta"]:
                if folder.name not in ENTRY_DIRS and folder != root:
                    entry["type"] = "note"
                elif folder == root:
                    entry["type"] = "note"
            entries.append(entry)
    return entries


def is_material(path: Path, folder_root: Path) -> bool:
    """True when the file sits in (or under) a directory marked as material.

    The marker applies to everything below it, not only to its own directory —
    a prototype bundle has its own subfolders and marking each one separately
    is a rule nobody would keep.
    """
    d = path.parent
    while True:
        if (d / NOT_ENTRIES_MARKER).exists():
            return True
        if d == folder_root or d.parent == d:
            return False
        d = d.parent


_BOLD_LABEL_RE = re.compile(r"^\*\*[^*]+:\*\*")
_PLACEHOLDER_RE = re.compile(r"^[-*\d.\s]*\[[^\]]*\]\s*$")
_TABLE_RULE_RE = re.compile(r"^\|[\s:\-|]+\|$")
_EMPTY_ITEM_RE = re.compile(r"^(\d+\.|[-*])?\s*$")


def split_sections(text: str) -> dict[str, list[str]]:
    """Body of an entry as {lowercased heading: lines}. "" holds text before the first
    heading. Frontmatter is dropped, and so is everything from the first `---` rule
    onwards: a footer below the rule is template boilerplate ("Instructions for the
    model...") and must never count as the entry's own content."""
    text = text.lstrip("\ufeff")
    if text.startswith("---"):
        end = text.find("\n---", 3)
        text = text[end + 4:] if end != -1 else text
    sections: dict[str, list[str]] = {"": []}
    current = ""
    for line in text.splitlines():
        if line.strip() == "---":
            break
        m = re.match(r"^#{2,}\s+(.*?)\s*(<!--.*)?$", line)
        if m:
            current = m.group(1).strip().lower()
            sections.setdefault(current, [])
            continue
        sections[current].append(line)
    return sections


def content_lines(lines: list[str]) -> list[str]:
    """Lines that carry actual content: not blank, not a heading, comment, bold
    `**Label:**` metadata line, unfilled `[placeholder]`, empty list item, or a
    table header / rule / all-placeholder row."""
    out = []
    for i, raw in enumerate(lines):
        s = raw.strip()
        if (not s or s.startswith(("#", "<!--", "-->")) or _BOLD_LABEL_RE.match(s)
                or _PLACEHOLDER_RE.match(s) or _EMPTY_ITEM_RE.match(s)
                or _TABLE_RULE_RE.match(s)):
            continue
        if s.startswith("|"):
            nxt = next((l.strip() for l in lines[i + 1:] if l.strip()), "")
            if _TABLE_RULE_RE.match(nxt):          # header row of a table
                continue
            cells = [c.strip() for c in s.strip("|").split("|")]
            if all(not c or (c.startswith("[") and c.endswith("]")) for c in cells):
                continue
        out.append(s)
    return out


def field_text(meta: dict, key: str) -> str:
    """A frontmatter field as one line of text. The parser turns `[a, b]` into a list,
    so a list is joined back. A value that starts with TODO is an unfilled template
    placeholder and counts as missing."""
    value = meta.get(key, "")
    text = ", ".join(value) if isinstance(value, list) else str(value)
    text = text.strip()
    return "" if text.upper().startswith("TODO") else text


def as_list(value) -> list[str]:
    """Normalize a frontmatter field that may be a scalar or a list."""
    if not value:
        return []
    return value if isinstance(value, list) else [value]
