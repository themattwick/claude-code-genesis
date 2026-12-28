#!/usr/bin/env python3
"""Does create_checkpoint.py write a clean filename and a summary field?

    python3 test_checkpoint.py        # exit 1 if anything fails

  A. the filename has no double hyphen for a title with "/" and spaces
  B. the frontmatter has a summary line (default derived from the title)
  C. --summary "x y" is written into the frontmatter
  D. quotes and backslashes in the summary are escaped
  E. a title with only punctuation falls back to the slug "checkpoint"
"""
import os
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = os.path.dirname(os.path.abspath(__file__))
SCRIPT = os.path.join(HERE, "create_checkpoint.py")


def result(ok, name, detail=""):
    print("%s  %s%s" % ("PASS" if ok else "FAIL", name, ("  (%s)" % detail) if detail else ""))
    return bool(ok)


def run(project, title, *extra):
    proc = subprocess.run([sys.executable, SCRIPT, title, *extra], cwd=project,
                          capture_output=True, text=True, encoding="utf-8")
    files = sorted((Path(project) / "BRAIN" / "projects" / "checkpoints").glob("*.md"))
    return proc, files[-1] if files else None


def frontmatter(path):
    text = path.read_text(encoding="utf-8")
    return text.split("---")[1]


def main():
    ok = True
    with tempfile.TemporaryDirectory() as tmp:
        (Path(tmp) / "BRAIN" / "projects" / "checkpoints").mkdir(parents=True)

        proc, f = run(tmp, "Cache GET /tasks benchmark")
        ok &= result(f is not None, "created", proc.stderr.strip()[:80])
        ok &= result(f is not None and "--" not in f.name,
                     "A. no double hyphen in filename", f.name if f else "")
        fm = frontmatter(f)
        ok &= result('summary: "Checkpoint: Cache GET /tasks benchmark"' in fm,
                     "B. default summary present", fm)
        f.unlink()

        proc, f = run(tmp, "Cache GET /tasks benchmark", "--summary", "x y")
        ok &= result('summary: "x y"' in frontmatter(f), "C. --summary written to frontmatter")
        f.unlink()

        proc, f = run(tmp, "Quote test", "--summary", 'say "hi" \\ there')
        ok &= result('summary: "say \\"hi\\" \\\\ there"' in frontmatter(f),
                     "D. quotes and backslashes escaped", frontmatter(f))
        f.unlink()

        proc, f = run(tmp, "///")
        ok &= result(f is not None and f.name.endswith("-checkpoint.md"),
                     "E. empty slug falls back to 'checkpoint'", f.name if f else "")
    print("\nOK" if ok else "\nFAILED")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
