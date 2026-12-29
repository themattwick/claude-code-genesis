# -*- coding: utf-8 -*-
"""The SessionStart reminder must point at the current session's checkpoint."""
import io
import json
import os
import subprocess
import sys
import tempfile
import unittest

SCRIPT = os.path.join(os.path.dirname(os.path.abspath(__file__)),
                      "sessionstart_finish_checkpoint.py")
OLDER = "2000-01-01-100000-before-compaction.md"
NEWER = "2000-01-01-110000-before-compaction.md"
MINE = "/srv/p/mine.jsonl"
OTHER = "/srv/p/other.jsonl"


def line(path):
    return "Session transcript: `%s`\n" % path


class OwnSessionTest(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.project = tmp.name
        self.notes = os.path.join(self.project, "BRAIN", "checkpoints")
        os.makedirs(self.notes)

    def note(self, name, tail):
        text = ("## TO BE FILLED IN - still open\n\n_hint_\n\n"
                "## Source\n\n" + tail)
        with io.open(os.path.join(self.notes, name), "w", encoding="utf-8") as f:
            f.write(text)

    def run_hook(self, transcript=MINE):
        data = {"cwd": self.project}
        if transcript is not None:
            data["transcript_path"] = transcript
        env = dict(os.environ, CLAUDE_PROJECT_DIR=self.project,
                   PYTHONDONTWRITEBYTECODE="1")
        done = subprocess.run([sys.executable, SCRIPT], env=env,
                              input=json.dumps(data).encode("utf-8"),
                              capture_output=True, timeout=30)
        self.assertEqual(done.returncode, 0, done.stderr)
        return done.stdout.decode("utf-8").replace("\r\n", "\n")

    def assertPointsAt(self, out, name):
        self.assertIn("The `PreCompact` hook wrote a skeleton: %s\n"
                      % os.path.join(self.notes, name), out)

    def test_own_note_wins_over_newer_foreign_one(self):
        self.note(OLDER, line(MINE))
        self.note(NEWER, line(OTHER))
        self.assertPointsAt(self.run_hook(), OLDER)

    def test_newest_own_note(self):
        self.note(OLDER, line(MINE))
        self.note(NEWER, line(MINE))
        self.assertPointsAt(self.run_hook(), NEWER)

    def test_only_file_name_counts_ignoring_case_and_separator(self):
        self.note(OLDER, line("C:\\p\\MINE.JSONL"))
        self.note(NEWER, line(OTHER))
        self.assertPointsAt(self.run_hook(), OLDER)
        self.assertPointsAt(self.run_hook("D:\\x\\Mine.jsonl"), OLDER)

    def test_silent_when_only_foreign_notes_wait(self):
        self.note(OLDER, line(OTHER))
        self.note(NEWER, line("/p/not-mine.jsonl"))
        self.assertEqual(self.run_hook(), "")

    def test_without_transcript_path_newest_wins(self):
        self.note(OLDER, line(MINE))
        self.note(NEWER, line(OTHER))
        self.assertPointsAt(self.run_hook(None), NEWER)

    def test_unknown_owner_only_when_no_own_note(self):
        for tail in ("", line("unknown")):
            with self.subTest(tail=tail):
                self.note(NEWER, tail)
                self.note(OLDER, line(OTHER))
                self.assertPointsAt(self.run_hook(), NEWER)
                self.note(OLDER, line(MINE))
                self.assertPointsAt(self.run_hook(), OLDER)

    def test_last_transcript_line_counts(self):
        self.note(OLDER, line(OTHER) + "\n" + line(MINE))
        self.note(NEWER, line(MINE) + "\n" + line(OTHER))
        self.assertPointsAt(self.run_hook(), OLDER)

    def test_message_stays_and_para_layout_is_found(self):
        self.note(NEWER, line(OTHER))
        self.assertEqual(self.run_hook(), "")
        self.note(OLDER, line(MINE))
        out = self.run_hook()
        self.assertIn("UNFINISHED PRE-COMPACTION CHECKPOINT.\n", out)
        self.assertIn("1 sections marked `TO BE FILLED IN` are left", out)
        # PARA layout (brain 1.15.0): checkpoints under BRAIN/projects/checkpoints.
        para = os.path.join(self.project, "BRAIN", "projects", "checkpoints")
        os.makedirs(para)
        os.replace(os.path.join(self.notes, OLDER), os.path.join(para, OLDER))
        os.remove(os.path.join(self.notes, NEWER))
        os.rmdir(self.notes)  # the old folder wins while it exists
        self.notes = para
        self.assertPointsAt(self.run_hook(), OLDER)

if __name__ == "__main__":
    unittest.main()
