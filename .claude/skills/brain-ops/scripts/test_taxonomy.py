#!/usr/bin/env python3
"""Do the statuses and types of the BRAIN taxonomy pass hygiene without false alarms?

    python3 test_taxonomy.py         # exit 1 if anything fails

Experiment and project cards use status proposed / tested / done and types such as
context, tool, audit and index. Each allowed value must raise no invalid-field
finding, and a deliberately wrong status or type must still be reported
(fail-closed). The shipped taxonomy.yaml files must list the same vocabulary.
"""
import os
import re
import shutil
import sys
import tempfile
from pathlib import Path

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)

from _brain_common import VALID_STATUSES, VALID_TYPES, collect_entries   # noqa: E402
from brain_hygiene import run_checks                                     # noqa: E402

REPO = Path(HERE).parents[3]
TAXONOMIES = [
    REPO / ".claude/skills/brain-init/templates/BRAIN/system/taxonomy.yaml",
    REPO / "examples/sample-project/BRAIN/system/taxonomy.yaml",
]


def result(state, name, detail=""):
    print("%-4s %-66s %s" % ("OK" if state else "FAIL", name, detail))
    return bool(state)


def flow_list(text, key):
    m = re.search(r"^%s:\s*\[([^\]]*)\]\s*$" % re.escape(key), text, re.M)
    if not m:
        return None
    return {v.strip() for v in m.group(1).split(",") if v.strip()}


def main():
    ok = True
    tmp = Path(tempfile.mkdtemp(prefix="brain-taxonomy-"))
    try:
        brain = tmp / "BRAIN"
        exp = brain / "resources" / "experiments"
        proj = brain / "projects" / "demo"
        exp.mkdir(parents=True)
        proj.mkdir(parents=True)

        def note(folder, name, typ, status):
            (folder / name).write_text(
                "---\ntype: %s\nstatus: %s\ndate: 2026-12-01\ntags: [demo]\n"
                "summary: test card\n---\n\n# %s\n\nBody.\n" % (typ, status, name),
                encoding="utf-8")

        good = []
        for status in sorted(VALID_STATUSES):
            name = "status-%s.md" % status
            note(exp, name, "experiment", status)
            good.append(name)
        for typ in sorted(VALID_TYPES):
            name = "type-%s.md" % typ
            note(proj, name, typ, "active")
            good.append(name)
        note(exp, "bad-status.md", "experiment", "finshed")
        note(proj, "bad-type.md", "experimnt", "active")

        findings = run_checks(brain, collect_entries(brain), 14)
        invalid = [f for f in findings if f.check == "invalid-field"]

        def flagged(name):
            return [f.detail for f in invalid if f.path.endswith(name)]

        for status in ("proposed", "tested", "done"):
            ok &= result(not flagged("status-%s.md" % status),
                         "status: %s raises no invalid-field" % status,
                         "; ".join(flagged("status-%s.md" % status)))
        for name in good:
            if flagged(name):
                ok &= result(False, "allowed value %s raises no invalid-field" % name,
                             "; ".join(flagged(name)))
        ok &= result(all(not flagged(n) for n in good),
                     "every allowed status and type raises no invalid-field")
        ok &= result(any("unknown status" in d for d in flagged("bad-status.md")),
                     "status: finshed is still reported as unknown status")
        ok &= result(any("unknown type" in d for d in flagged("bad-type.md")),
                     "type: experimnt is still reported as unknown type")
    finally:
        shutil.rmtree(tmp, ignore_errors=True)

    for tax in TAXONOMIES:
        text = tax.read_text(encoding="utf-8") if tax.exists() else ""
        statuses = flow_list(text, "statuses")
        types = flow_list(text, "types")
        rel = tax.relative_to(REPO)
        ok &= result(statuses == set(VALID_STATUSES),
                     "%s statuses match VALID_STATUSES" % rel,
                     "diff=%s" % sorted((statuses or set()) ^ set(VALID_STATUSES)))
        ok &= result(types == set(VALID_TYPES),
                     "%s types match VALID_TYPES" % rel,
                     "diff=%s" % sorted((types or set()) ^ set(VALID_TYPES)))

    print("\n%s" % ("ALL PASSED" if ok else "SOMETHING FAILED - see above"))
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
