"""List the public function signatures of src/*.rs."""

import re
from pathlib import Path

PATTERN = re.compile(
    r"^\s*pub (?:const )?fn (\w+)(<[^>]*>)?\((.*?)\)\s*(->\s*[^{;]*)?[{;]",
    re.MULTILINE | re.DOTALL,
)
out = {}
for f in Path("src").glob("*.rs"):
    t = f.read_text()
    for m in PATTERN.finditer(t):
        out.setdefault(m.group(1), []).append(
            (
                str(f),
                m.group(2),
                " ".join(m.group(3).split()),
                " ".join((m.group(4) or "").split()),
            ),
        )
for k, v in sorted(out.items()):
    print(k, v)
