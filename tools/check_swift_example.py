"""Run the Swift example program and compare it, and its output, with swift/README.md."""

import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FENCE = "`" * 3


def block(page: str, language: str) -> str | None:
    """Return the text of the first fenced block with the given language."""
    found = re.search(rf"^{FENCE}{language}\n(.*?)^{FENCE}$", page, re.MULTILINE | re.DOTALL)
    return found.group(1) if found else None


def main() -> int:
    """Compare the example program and its output with the page."""
    page = (ROOT / "swift/README.md").read_text(encoding="utf-8")
    code = block(page, "swift")
    expected = block(page, "text")
    if code is None or expected is None:
        print("FAIL: Swift: the page has no example block or no output block")
        return 1
    path = ROOT / "swift/Sources/RiceMathFluidChannelExample/main.swift"
    if code != path.read_text(encoding="utf-8"):
        print("FAIL: Swift: the example of the page differs from the example program")
        return 1
    run = subprocess.run([sys.argv[1]], capture_output=True, text=True, check=False)
    if run.returncode != 0 or run.stdout != expected:
        print("FAIL: Swift: the output of the example differs from the page:\n" + run.stdout)
        return 1
    print("Swift: the example of the page ran and its output agrees")
    return 0


if __name__ == "__main__":
    sys.exit(main())
