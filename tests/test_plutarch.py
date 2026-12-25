import os
import sys
import tempfile
import unittest
from datetime import date
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
os.environ["PLUTARCH_HOME"] = tempfile.mkdtemp(prefix="plutarch-test-")

from plutarch_transcribe import cli, pro  # noqa: E402


class FakeResult:
    words = [{"text": "Hello,", "start": 0.08, "end": 0.48},
             {"text": "world.", "start": 0.5, "end": 0.9}]
    segments = [{"text": "Hello, world.", "start": 0.08, "end": 0.9}]


class FakeEngine:
    def transcribe(self, path, fast=False):
        return ("Hello, world.", 0.1, 1.0)

    def transcribe_detailed(self, path, timestamps=True):
        return FakeResult()


class TestRender(unittest.TestCase):
    def test_txt(self):
        self.assertEqual(cli.render({"text": "Hi."}, "txt"), "Hi.\n")

    def test_srt_vtt(self):
        result = {"text": "Hello, world.", "segments": FakeResult.segments}
        self.assertIn("00:00:00,080 --> 00:00:00,900", cli.render(result, "srt"))
        vtt = cli.render(result, "vtt")
        self.assertTrue(vtt.startswith("WEBVTT"))
        self.assertIn("00:00:00.080 --> 00:00:00.900", vtt)


class TestProGate(unittest.TestCase):
    def test_unknown_code_rejected(self):
        self.assertIsNone(pro.code_month("PLU-NOPE-NOPE"))
        with self.assertRaises(ValueError):
            pro.unlock("PLU-NOPE-NOPE")

    def test_locked_by_default(self):
        self.assertFalse(pro.is_pro(today=date(2026, 12, 26)))

    def test_upsell_names_price(self):
        self.assertIn("US$9/month", pro.upsell("Batch transcription"))


class TestFreeLimit(unittest.TestCase):
    def test_counter(self):
        self.assertEqual(cli.free_files_used_today(), 0)
        cli._record_free_file()
        self.assertEqual(cli.free_files_used_today(), 1)


class TestTranscribeOne(unittest.TestCase):
    def test_plain_and_detailed(self):
        engine = FakeEngine()
        plain = cli.transcribe_one(engine, Path("a.wav"), fast=False, detailed=False)
        self.assertEqual(plain["text"], "Hello, world.")
        detailed = cli.transcribe_one(engine, Path("a.wav"), fast=False, detailed=True)
        self.assertEqual(len(detailed["words"]), 2)


if __name__ == "__main__":
    unittest.main()
