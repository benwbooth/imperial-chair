import hashlib
import json
import tempfile
import unittest
from pathlib import Path

from audit_telemetry import check, timing


def frame(t):
    return dict(t_ms=t, raw_hex="00" * 128,
                status=dict(powered_on=True, paused=False, running_state=3,
                            shoulder_scanning=0, shoulder_adjust_countdown=0))


class AuditTest(unittest.TestCase):
    def test_timing(self):
        self.assertEqual(timing([frame(0), frame(140), frame(30140)]), 16)
        for invalid in [[], [frame(2), frame(1)], [dict(frame(0), raw_hex="ff")]]:
            with self.assertRaises(ValueError):
                timing(invalid)

    def test_reviewed_copy_and_drift(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "captures").mkdir()
            export = dict(id="captured-auto-1-1", steps=[dict(duration_secs=1)])
            capture = dict(id="auto-1-1", generated_routine_id=export["id"],
                           program_name="Test", sample_count=2, duration_secs=1,
                           frames=[frame(0), frame(400)])
            source = json.dumps(capture).encode()
            path = root / "captures" / "auto-1-1.json"
            path.write_bytes(source)
            row = ["Test", "2 / 2", "1", "1", "1", hashlib.sha256(source).hexdigest()]
            self.assertEqual(check(root, [export], export, row), (1, []))
            path.write_bytes(source + b"\n")
            edited = dict(export, steps=[dict(duration_secs=1, title="Edited")])
            self.assertEqual(check(root, [edited], export, row),
                             (1, ["capture hash", "saved stages"]))
            wrong = dict(export, steps=[dict(duration_secs=2)])
            for routines in ([], [export, export], [wrong]):
                with self.assertRaises(ValueError):
                    check(root, routines, export, row)
            self.assertEqual(path.read_bytes(), source + b"\n")


if __name__ == "__main__":
    unittest.main()
