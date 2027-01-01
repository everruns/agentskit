"""Offline regression checks for the live provider launcher."""
import subprocess
import unittest
from unittest.mock import patch

import live


class LiveTests(unittest.TestCase):
    def test_matrix(self):
        self.assertEqual(live.DAILY, ["meta", "openrouter", "openai", "anthropic"])
        for provider in live.DAILY:
            cases = live.scenarios(provider, False)
            self.assertTrue({"example", "stream", "tool"}.issubset(cases))
            self.assertTrue(set(cases).issubset(live.scenarios(provider, True)))
        self.assertIn("memory", live.scenarios("openai", True))

    @patch("live.report")
    @patch("live.execute")
    @patch.dict("os.environ", {}, clear=True)
    def test_no_fallback(self, execute, report):
        self.assertFalse(live.qualify("openai", False, False))
        self.assertFalse(live.qualify("openai", False, True))
        execute.assert_not_called()

    @patch("live.report")
    @patch("live.subprocess.run")
    @patch.dict("os.environ", {"OPENAI_API_KEY": "test", "DOPPLER_TOKEN": "private",
                               "ANTHROPIC_API_KEY": "private"})
    def test_redaction_and_isolation(self, run, report):
        run.side_effect = [subprocess.CompletedProcess([], 0, "Paris", ""),
                           subprocess.CompletedProcess([], 1, "failure quota\nprivate", "private")]
        self.assertFalse(live.qualify("openai", False, False))
        self.assertEqual(run.call_count, 2)
        for call in run.call_args_list:
            env = call.kwargs["env"]
            self.assertEqual(env["OPENAI_API_KEY"], "test")
            self.assertNotIn("ANTHROPIC_API_KEY", env)
            self.assertNotIn("DOPPLER_TOKEN", env)
        self.assertNotIn("private", str(report.call_args_list))
        self.assertIn("quota", str(report.call_args_list))

    @patch("live.subprocess.run", side_effect=subprocess.TimeoutExpired("example", 1))
    def test_timeout(self, run):
        self.assertEqual(live.execute("meta", "id", "example", {}), ("timeout", "-"))

    @patch("live.report")
    @patch("live.credential", return_value="test")
    @patch("live.execute", return_value=("pass", live.TOKEN_BUDGET + 1))
    def test_stops_at_reported_budget(self, execute, credential, report):
        self.assertFalse(live.qualify("openai", True, False))
        execute.assert_called_once()
