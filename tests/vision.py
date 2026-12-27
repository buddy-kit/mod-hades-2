"""Offline test of the packaged Mac helper. Never requests capture access."""
import json
from pathlib import Path
import subprocess
import sys

package = Path(sys.argv[1]).resolve()
lines = subprocess.check_output([package / "hades2-vision", "--fixture"])
assert "Boons of Zeus" in json.loads(lines)
result = subprocess.check_output([package / "hades2-buddy", "--read-menu", "storm"],
                                 input=lines + lines + b"[]\n")
first, stable, closed = map(json.loads, result.splitlines())
assert first is None and stable.startswith("Storm Ring") and closed is None
print("Mac Vision fixture: delayed, recommended Storm Ring, cleared on close")
