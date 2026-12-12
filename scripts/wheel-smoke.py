#!/usr/bin/env python3
"""Wheel smoke: the pip-installed wheel must run the shared stream
vectors with its bundled native library.
Usage: wheel-smoke.py <vectors-dir>"""

import json
import os
import pathlib
import sys
import unittest

assert not os.environ.get("STATEMENTKIT_LIB"), "env override must be unset"

import statementkit

assert statementkit.__file__, "installed package must have __file__"
PKG_DIR = pathlib.Path(statementkit.__file__).resolve().parent
VECTORS = pathlib.Path(sys.argv[1])


class WheelSmoke(unittest.TestCase):
    def test_bundled_library(self):
        hits = [p for pat in ("*statementkit_c*.so", "*statementkit_c*.dylib",
                              "*statementkit_c*.dll", "*statementkit_c*.pyd")
                for p in PKG_DIR.glob(pat)]
        self.assertTrue(hits, f"no bundled native lib in {PKG_DIR}")

    def test_version(self):
        self.assertRegex(statementkit.version(), r"^\d+\.\d+\.\d+")

    def test_stream_vectors(self):
        for name in ("stream.json", "stream_filter.json", "flex_stream.json", "flex_full.json",
                     "report_meta.json", "record_account.json",
                     "portfolio_stream.json", "portfolio_multi.json",
                     "portfolio_daily.json", "cash_books.json", "pa_attribution.json",
                     "benchmark_series.json"):
            vec = json.loads((VECTORS / name).read_text(encoding="utf-8"))
            with statementkit.Session(vec["targets"], vec.get("tickers") or []) as s:
                for f in vec["files"]:
                    s.feed((VECTORS / f).resolve().read_bytes())
                    s.end_file()
                report = s.report()
            for frag in vec["expect"]:
                self.assertIn(frag, report, f"{name}: missing fragment {frag[:60]!r}")

    def test_unknown_target_message(self):
        with self.assertRaises(statementkit.StatementKitError) as cm:
            statementkit.Session(["nope"])
        self.assertIn("unknown targets: nope", str(cm.exception))


if __name__ == "__main__":
    unittest.main(argv=[sys.argv[0]], verbosity=2)
