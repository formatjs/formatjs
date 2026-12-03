"""Smoke test for the built py_intl_temporal wheel."""

from pathlib import Path
import sys
import tempfile
import unittest
import zipfile


WHEEL_PATH = Path(sys.argv.pop(1))


class WheelTest(unittest.TestCase):
    def test_wheel_contents_and_import(self) -> None:
        self.assertTrue(WHEEL_PATH.is_file(), f"missing wheel: {WHEEL_PATH}")
        with zipfile.ZipFile(WHEEL_PATH) as zf:
            names = set(zf.namelist())
            self.assertIn("temporal/__init__.py", names)
            self.assertIn("temporal/__init__.pyi", names)
            self.assertIn("temporal/py.typed", names)
            self.assertTrue(
                any(n.startswith("temporal/_native.") for n in names),
                f"missing native extension in {sorted(names)}",
            )

            with tempfile.TemporaryDirectory() as tmp:
                zf.extractall(tmp)
                sys.path.insert(0, tmp)
                try:
                    import temporal

                    zdt = temporal.ZonedDateTime.from_str(
                        "2026-03-08T01:30:00-05:00[America/New_York]"
                    )
                    self.assertEqual(zdt.hours_in_day, 23.0)
                    self.assertEqual(
                        zdt.add(temporal.Duration(hours=1)).offset, "-04:00"
                    )
                finally:
                    sys.path.remove(tmp)


if __name__ == "__main__":
    unittest.main()
