"""Smoke test for the built py_intl_temporal wheel."""

import importlib
from pathlib import Path
import subprocess
import sys
import tempfile
import zipfile


def check_wheel(root: Path) -> None:
    sys.path.insert(0, str(root))
    temporal = importlib.import_module("temporal")
    assert Path(temporal.__file__).is_relative_to(root)

    zdt = temporal.ZonedDateTime.from_str(
        "2026-03-08T01:30:00-05:00[America/New_York]"
    )
    assert zdt.hours_in_day == 23.0
    assert zdt.add(temporal.Duration(hours=1)).offset == "-04:00"


if __name__ == "__main__":
    wheel = Path(sys.argv[1])
    if wheel.is_dir():
        check_wheel(wheel)
    else:
        assert wheel.is_file(), f"missing wheel: {wheel}"
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            with zipfile.ZipFile(wheel) as archive:
                names = set(archive.namelist())
                assert "temporal/__init__.py" in names
                assert "temporal/__init__.pyi" in names
                assert "temporal/py.typed" in names
                assert any(n.startswith("temporal/_native.") for n in names), (
                    f"missing native extension in {sorted(names)}"
                )
                archive.extractall(root)
            # Windows releases the imported DLL only after the child exits.
            subprocess.run([sys.executable, __file__, str(root)], check=True)
