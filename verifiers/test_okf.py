"""Regression tests for Agentskit's OKF maintenance rules."""
import tempfile
import unittest
from pathlib import Path

from okf import check_bundle


class KnowledgeTest(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name)
        (self.root / "execution").mkdir()
        self.index = self.root / "index.md"
        self.index.write_text('---\nokf_version: "0.2"\n---\n# Bundle\n'
                              '* [Execution](execution/)\n* [History](log.md)\n')
        self.log = self.root / "log.md"
        self.log.write_text("# Updates\n## 2026-12-02\n## 2026-12-01\n")
        self.domain = self.root / "execution/index.md"
        self.domain.write_text("# Execution\n* [Turns](turns.md)\n")
        self.concept = self.root / "execution/turns.md"
        self.concept.write_text("---\ntype: Protocol\ntitle: Turns\ndescription: Session turns.\n---\n# Turns\n")
        self.assertEqual(check_bundle(self.root)[0], [])

    def rejects(self, path, contents):
        path.write_text(contents)
        self.assertTrue(check_bundle(self.root)[0])

    def test_deep_index_link(self):
        self.rejects(self.index, self.index.read_text() + "* [Turns](execution/turns.md)\n")

    def test_duplicate_link(self):
        self.rejects(self.domain, self.domain.read_text() + "* [Again](turns.md)\n")

    def test_duplicate_date(self):
        self.rejects(self.log, self.log.read_text() + "## 2026-12-01\n")

    def test_prose_in_index(self):
        self.rejects(self.domain, self.domain.read_text() + "Unindexed instructions.\n")

    def test_reversed_dates(self):
        self.rejects(self.log, "## 2026-12-01\n## 2026-12-02\n")

    def test_invalid_date(self):
        self.rejects(self.log, "## 2026-02-30\n")

    def test_empty_title(self):
        self.rejects(self.concept, self.concept.read_text().replace("title: Turns", 'title: ""'))

    def test_missing_log(self):
        self.log.unlink()
        self.rejects(self.index, self.index.read_text().split("* [History]")[0])

    def test_missing_concept(self):
        self.rejects(self.domain, "# Execution\n")

    def test_broken_link(self):
        self.rejects(self.concept, self.concept.read_text() + "[Broken](unknown.md)\n")
