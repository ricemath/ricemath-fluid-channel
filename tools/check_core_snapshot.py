"""Check the vendored copy of the shared number crate against its SNAPSHOT file.

python3 -I tools/check_core_snapshot.py [FOLDER]   default vendor/generated/num-core
python3 -I tools/check_core_snapshot.py --self-test  works on copies below target/

Each `file <sha256> <path>` line of SNAPSHOT must match one regular file of the folder. A missing,
extra, changed or linked file fails, and the message names the file. Standard library only.
"""

import hashlib
import os
import shutil
import sys
from pathlib import Path

DEFAULT = "vendor/generated/num-core"


def check(folder: Path) -> list[str]:
    """Return the faults of a folder (an empty list when it matches SNAPSHOT)."""
    snap = folder / "SNAPSHOT"
    if not snap.is_file() or snap.is_symlink():
        return [f"{snap}: SNAPSHOT is missing"]
    want: dict[str, str] = {}
    for line in snap.read_text(encoding="utf-8").splitlines():
        parts = line.split(" ", 2)
        if len(parts) == 3 and parts[0] == "file":
            want[parts[2]] = parts[1]
    faults = []
    seen = set()
    for root, dirs, files in os.walk(folder, followlinks=False):
        for name in dirs + files:
            full = Path(root) / name
            rel = full.relative_to(folder).as_posix()
            if full.is_symlink():
                faults.append(f"{rel}: is a link")
            elif full.is_file() and rel != "SNAPSHOT":
                seen.add(rel)
                if rel not in want:
                    faults.append(f"{rel}: extra file")
    for rel, digest in want.items():
        full = folder / rel
        if rel not in seen:
            if not full.is_symlink():
                faults.append(f"{rel}: missing file")
        elif hashlib.sha256(full.read_bytes()).hexdigest() != digest:
            faults.append(f"{rel}: changed file")
    return faults


def self_test() -> int:
    """Check that each kind of fault is found, on copies below target/."""
    base = Path("target/check_core_snapshot_selftest")
    shutil.rmtree(base, ignore_errors=True)
    base.mkdir(parents=True)
    try:
        def fresh(tag: str) -> Path:
            dest = base / tag
            shutil.copytree(DEFAULT, dest, symlinks=True)
            return dest

        if check(fresh("same")):
            print("self-test: a clean copy fails")
            return 1
        changed = fresh("changed")
        with open(changed / "src" / "measured.rs", "ab") as f:
            f.write(b" ")
        missing = fresh("missing")
        (missing / "NOTICE").unlink()
        extra = fresh("extra")
        (extra / "src" / "more.rs").write_text("", encoding="utf-8")
        linked = fresh("linked")
        (linked / "src" / "lnk.rs").symlink_to("measured.rs")
        for tag, name, word in (
            ("changed", "src/measured.rs", "changed"),
            ("missing", "NOTICE", "missing"),
            ("extra", "src/more.rs", "extra"),
            ("linked", "src/lnk.rs", "link"),
        ):
            faults = check(base / tag)
            if not any(name in x and word in x for x in faults):
                print(f"self-test: fault `{tag}` not named: {faults}")
                return 1
        print("check_core_snapshot: self-test ok")
        return 0
    finally:
        shutil.rmtree(base, ignore_errors=True)


def main(argv: list[str]) -> int:
    """Run the check or the self-test."""
    if argv == ["--self-test"]:
        return self_test()
    folder = Path(argv[0] if argv else DEFAULT)
    faults = check(folder)
    for x in faults:
        print(f"check_core_snapshot: {x}")
    if faults:
        return 1
    print("check_core_snapshot: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
