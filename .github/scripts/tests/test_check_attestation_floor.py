"""Unit tests for `.github/scripts/check-attestation-floor.py`.

The gate itself needs cargo and the packaged crate, so CI runs it in the
package job. These tests drive its decision rule directly and prove it goes
red in every direction it should.
"""

from __future__ import annotations

import importlib.util
import unittest
from pathlib import Path

SCRIPT = Path(__file__).resolve().parents[1] / "check-attestation-floor.py"
_spec = importlib.util.spec_from_file_location("check_attestation_floor", SCRIPT)
assert _spec is not None and _spec.loader is not None
floor = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(floor)


class WireOnly(unittest.TestCase):
    def test_no_curve25519_passes(self) -> None:
        self.assertIsNone(floor.problem(None, set()))

    def test_any_curve25519_fails(self) -> None:
        self.assertIn("Wire-only", floor.problem(None, {"5.1.0"}))


class Attestation(unittest.TestCase):
    def test_patched_version_passes(self) -> None:
        for feature in ("attestation", "record-attestation"):
            self.assertIsNone(floor.problem(feature, {"5.1.0"}))
            self.assertIsNone(floor.problem(feature, {"5.2.3"}))

    def test_affected_version_fails(self) -> None:
        self.assertIn("5.0.0", floor.problem("attestation", {"5.0.0"}))

    def test_old_major_fails(self) -> None:
        self.assertIn("4.1.3", floor.problem("attestation", {"4.1.3"}))

    def test_one_affected_among_several_fails(self) -> None:
        self.assertIn("4.1.3", floor.problem("record-attestation", {"5.1.0", "4.1.3"}))

    def test_nothing_resolved_fails(self) -> None:
        self.assertIn("no Curve25519", floor.problem("attestation", set()))

    def test_prerelease_of_the_floor_counts_as_the_floor(self) -> None:
        self.assertIsNone(floor.problem("attestation", {"5.1.0-pre.1"}))

    def test_malformed_version_is_refused(self) -> None:
        with self.assertRaises(ValueError):
            floor.problem("attestation", {"five"})


class Coverage(unittest.TestCase):
    def test_every_attestation_feature_is_exercised(self) -> None:
        self.assertEqual(floor.FEATURES, [None, "attestation", "record-attestation"])


if __name__ == "__main__":
    unittest.main()
