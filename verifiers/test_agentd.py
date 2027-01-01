"""Regression checks for the temporary daemon manifest."""

from pathlib import Path
from tempfile import TemporaryDirectory
import tomllib
import unittest

from agentd import FRAMEWORK, RUNTIME, redirect


class ConsumerPin(unittest.TestCase):
    def setUp(self):
        tmp = TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        revision = "a" * 40
        self.lock = [
            {"name": name, "source": f"git+{FRAMEWORK}?rev={revision}#{revision}"}
            for name in sorted(RUNTIME)
        ]
        self.manifest = self.root / "Cargo.toml"
        self.direct = RUNTIME - {"agentskit-macros", "agentskit-runner"}
        self.manifest.write_text("[workspace.dependencies]\n" + "".join(
            f'{name} = {{ git = "{FRAMEWORK}", rev = "{revision}", '
            'default-features = false, features = ["example"] }\n'
            for name in sorted(self.direct)
        ))

    def test_only_sources_change(self):
        redirect(self.root, self.lock)
        redirected = tomllib.loads(self.manifest.read_text())["workspace"]["dependencies"]
        self.assertEqual(set(redirected), self.direct)
        for name, dep in redirected.items():
            package = Path(dep.pop("path")) / "Cargo.toml"
            self.assertEqual(tomllib.loads(package.read_text())["package"]["name"], name)
            self.assertEqual(dep, {"default-features": False, "features": ["example"]})

    def test_reject_duplicate_or_missing_crate(self):
        for packages in (self.lock + self.lock[:1], self.lock[:-1]):
            with self.assertRaisesRegex(SystemExit, "one pinned copy"):
                redirect(self.root, packages)

    def test_reject_different_locked_commit(self):
        self.lock[-1]["source"] = self.lock[-1]["source"].split("#")[0] + "#" + "b" * 40
        with self.assertRaisesRegex(SystemExit, "one pinned copy"):
            redirect(self.root, self.lock)
