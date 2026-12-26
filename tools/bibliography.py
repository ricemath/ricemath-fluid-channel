"""Register of sources and methods of the public functions (standard library only).

python3 -I tools/bibliography.py --check [ROOT]   fail, with the name and what to write
python3 -I tools/bibliography.py --write [ROOT]   write the generated files
python3 -I tools/bibliography.py --self-test      the checks fail on a small sample

Inputs: docs/bibliography/works.toml, docs/bibliography/functions.toml, docs/methods/<module>.md,
docs/missing-citations.txt and docs/bibliography/first-gaps.txt. See docs/bibliography/README.md.
Generated: docs/bibliography/works.bib, docs/pages/bibliography.md, the `# References` part of the
rustdoc of each function with an entry, the `Sources` lines of docs/pages/functions.md and one
line of README.md.
"""

import re
import sys
import tempfile
import tomllib
from pathlib import Path

KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
READS = {"direct", "via", "none"}
READ_WORDS = {
    "direct": "read by the author of the record",
    "via": "taken from another work",
    "none": "not read",
}
RANK = {"none": 0, "via": 1, "direct": 2}
IMPL = re.compile(r"^impl(?:<[^>]*>)?\s+(?:[\w:]+(?:<[^>]*>)?\s+for\s+)?(\w+)")
PUB_FN = re.compile(r"^(\s*)pub\s+(?:(?:const|unsafe)\s+)*fn\s+(\w+)")
HOME = "https://github.com/ricemath/ricemath-fluid-channel/blob/main/"
MARK = " <!-- bibliography -->"


def slug(heading: str) -> str:
    """Return the anchor of a heading in the form that GitHub uses."""
    return re.sub(r"[^\w\- ]", "", heading.strip().lower()).replace(" ", "-")


def public_functions(root: Path) -> dict[str, tuple[str, str]]:
    """Return name -> (module, file) of each public function of src/ (not the macro forms)."""
    found: dict[str, tuple[str, str]] = {}
    for path in sorted((root / "src").rglob("*.rs")):
        owner = None
        for line in path.read_text(encoding="utf-8").splitlines():
            if line.startswith("#[cfg(test)]"):
                break
            if line.startswith(("impl", "}")):
                m = IMPL.match(line) if line.startswith("impl") else None
                owner = m.group(1) if m and " for " not in line else None
            m = PUB_FN.match(line)
            if not m:
                continue
            if m.group(1) == "":
                name = m.group(2)
            elif m.group(1) == "    " and owner:
                name = f"{owner}::{m.group(2)}"
            else:
                continue
            found.setdefault(name, (path.stem, str(path.relative_to(root))))
    return found


def read_gaps(path: Path) -> dict[str, str]:
    """Read name<TAB>reason lines."""
    gaps: dict[str, str] = {}
    if path.exists():
        for line in path.read_text(encoding="utf-8").splitlines():
            if line.strip():
                name, _, reason = line.partition("\t")
                gaps[name] = reason
    return gaps


def sections(path: Path) -> dict[str, str]:
    """Return slug -> body of each `##` section of a method file."""
    out: dict[str, str] = {}
    if not path.exists():
        return out
    key = None
    for line in path.read_text(encoding="utf-8").splitlines():
        if line.startswith("## "):
            key = slug(line[3:])
            out[key] = ""
        elif key is not None:
            out[key] += line + "\n"
    return out


class Register:
    """The data of one repository."""

    def __init__(self, root: Path) -> None:
        """Read the register files and list the public functions of `root`."""
        self.root = root
        bib = root / "docs/bibliography"
        self.works = tomllib.loads((bib / "works.toml").read_text(encoding="utf-8"))
        self.funcs = tomllib.loads((bib / "functions.toml").read_text(encoding="utf-8"))
        self.gaps = read_gaps(root / "docs/missing-citations.txt")
        self.first = set(read_gaps(bib / "first-gaps.txt"))
        self.public = public_functions(root)
        self.cache: dict[Path, dict[str, str]] = {}

    def entry(self, name: str) -> tuple[str | None, dict | None]:
        """Find the entry of a name; `Type::*` covers the accessors of a type."""
        if name in self.funcs:
            return name, self.funcs[name]
        if "::" in name:
            wild = name.split("::", maxsplit=1)[0] + "::*"
            if wild in self.funcs:
                return wild, self.funcs[wild]
        return None, None

    def method_body(self, entry: dict) -> str | None:
        """Return the body of the method section of an entry, or None."""
        file, _, head = str(entry.get("method", "")).partition("#")
        path = self.root / file
        if path not in self.cache:
            self.cache[path] = sections(path)
        return self.cache[path].get(head)

    def problems(self, key: str, entry: dict) -> list[str]:
        """Return the faults of one entry."""
        out = []
        kind = entry.get("kind")
        if kind not in KINDS:
            out.append(f"{key}: kind must be one of {sorted(KINDS)}")
            return out
        if kind == "same-as":
            if entry.get("of") not in self.public:
                out.append(f"{key}: same-as needs `of` = the plain public function")
            if entry.get("refs"):
                out.append(f"{key}: a same-as entry has no refs")
            return out
        if self.method_body(entry) is None:
            out.append(
                f'{key}: heading missing; write `method = "docs/methods/<module>.md#<heading>"`'
                " and a section with that heading"
            )
        for ref in entry.get("refs", []):
            out += self.ref_problems(key, ref)
        return out

    def ref_problems(self, key: str, ref: dict) -> list[str]:
        """Return the faults of one ref."""
        out = []
        work, read = ref.get("work"), ref.get("read")
        if work not in self.works:
            out.append(f"{key}: ref names no work: {work!r}; add [{work}] to works.toml")
        if read not in READS:
            out.append(f"{key}: read must be direct, via or none")
        if ref.get("role") not in ROLES:
            out.append(f"{key}: role must be one of {sorted(ROLES)}")
        if read == "via" and ref.get("via") not in self.works:
            out.append(f"{key}: read = via needs `via` = the key of the work that was read")
        if read in ("direct", "via") and ref.get("locator", "missing") in ("", "missing"):
            out.append(f"{key}: a {read} ref needs a locator")
        return out

    def complete(self, name: str, seen: tuple[str, ...] = ()) -> bool:
        """Tell whether a function is complete."""
        _, entry = self.entry(name)
        if entry is None or name in seen or self.problems(name, entry):
            return False
        kind = entry["kind"]
        if kind == "same-as":
            return self.complete(entry["of"], (*seen, name))
        body = self.method_body(entry) or ""
        if kind == "definition":
            return bool(body.strip())
        if kind == "derived":
            return "Derivation:" in body
        return any(
            r["read"] in ("direct", "via") and r["locator"] not in ("", "missing")
            for r in entry.get("refs", [])
        )

    def function_problems(self, name: str) -> list[str]:
        """Return the faults of one public function against the gap list."""
        _, entry = self.entry(name)
        if entry is None:
            if name in self.gaps:
                return []
            where = "docs/missing-citations.txt"
            return [f'{name}: no entry; add ["{name}"] to functions.toml or a line to {where}']
        done = self.complete(name)
        if done and name in self.gaps:
            return [f"{name}: complete; remove it from docs/missing-citations.txt"]
        if not done and name not in self.gaps:
            return [f"{name}: not complete; add it to docs/missing-citations.txt with a reason"]
        return []

    def check(self) -> list[str]:
        """Return all faults of the register."""
        out = []
        for name in sorted(self.public):
            out += self.function_problems(name)
        for key, entry in self.funcs.items():
            out += self.problems(key, entry)
            base = key.split("::")[0]
            if key not in self.public and not (
                key.endswith("::*") and any(n.startswith(base + "::") for n in self.public)
            ):
                out.append(f"{key}: no such public function in src/")
        for name in sorted(self.gaps):
            if name not in self.public:
                out.append(f"{name}: in missing-citations.txt but not a public function in src/")
            if name not in self.first:
                out.append(f"{name}: not in first-gaps.txt; that list only gets shorter")
        out += [
            f"{n}: in first-gaps.txt but not a public function in src/"
            for n in sorted(self.first)
            if n not in self.public
        ]
        out += self.spec_problems()
        return out

    def best_read(self, work: str) -> int:
        """Return the strongest read state of a work in the register."""
        return max(
            [-1]
            + [
                RANK[r["read"]]
                for e in self.funcs.values()
                for r in e.get("refs", [])
                if r.get("work") == work and r.get("read") in RANK
            ]
        )

    def spec_problems(self) -> list[str]:
        """Check that a spec citation with `work:` says no more than the register."""
        out = []
        for path in sorted((self.root / "spec").glob("*.yaml")):
            work = None
            for line in path.read_text(encoding="utf-8").splitlines():
                m = re.match(r"\s*(?:-\s*)?work:\s*(\S+)", line)
                if m:
                    work = m.group(1).strip("\"'")
                    if work not in self.works:
                        out.append(f"{path.name}: work {work!r} is not in works.toml")
                        work = None
                m = re.match(r"\s*read:\s*(\w+)", line)
                if m and work:
                    if RANK.get(m.group(1), 0) > max(self.best_read(work), 0):
                        out.append(
                            f"{path.name}: read {m.group(1)} for {work} is more than the register"
                        )
                    work = None
        return out

    # ---- generated text ----

    def cite(self, key: str) -> str:
        """Return a short author-year text of a work."""
        w = self.works.get(key)
        if w is None:
            return key
        first = w["authors"][0].split(",")[0]
        more = (
            " and others"
            if len(w["authors"]) > 2
            else (f" and {w['authors'][1].split(',')[0]}" if len(w["authors"]) == 2 else "")
        )
        return f"{first}{more} ({w['year']}), {w['title']}"

    def ref_text(self, ref: dict) -> str:
        """Return the plain text of one ref."""
        loc = ref.get("locator", "missing")
        where = f"locator {loc}" if loc != "missing" else "no locator"
        return f"{self.cite(ref['work'])}; {ref['role']}; {READ_WORDS[ref['read']]}, {where}"

    def users(self) -> dict[str, list[str]]:
        """Return work -> names of the functions that cite it."""
        out: dict[str, list[str]] = {k: [] for k in self.works}
        for name in sorted(self.public):
            _, entry = self.entry(name)
            for ref in (entry or {}).get("refs", []):
                if name not in out.setdefault(ref["work"], []):
                    out[ref["work"]].append(name)
        return out

    def bib(self) -> str:
        """Return works.bib."""
        kinds = {
            "paper": "article",
            "book": "book",
            "report": "techreport",
            "standard": "misc",
            "dataset": "misc",
            "web": "misc",
            "code": "misc",
        }
        out = []
        for key, w in self.works.items():
            lines = [
                f"@{kinds.get(w['kind'], 'misc')}{{{key},",
                f"  author = {{{' and '.join(w['authors'])}}},",
                f"  title = {{{w['title']}}},",
                f"  year = {{{w['year']}}},",
            ]
            for field in (
                "container",
                "volume",
                "issue",
                "pages",
                "publisher",
                "edition",
                "doi",
                "url",
            ):
                if field in w:
                    bib = {
                        "container": "booktitle" if w["kind"] != "paper" else "journal",
                        "issue": "number",
                    }.get(field, field)
                    lines.append(f"  {bib} = {{{w[field]}}},")
            lines.append(f"  note = {{checked: {w['checked']}}}")
            out.append("\n".join(lines) + "\n}")
        return "\n\n".join(out) + "\n"

    def counts(self) -> tuple[int, int]:
        """Return (complete, all) public functions."""
        return sum(self.complete(n) for n in self.public), len(self.public)

    def page(self) -> str:
        """Return docs/pages/bibliography.md."""
        done, total = self.counts()
        users = self.users()
        out = [
            "# Sources of the functions",
            "",
            (
                f"{done} of {total} public functions have a complete record of source and method. "
                "The others are listed in `docs/missing-citations.txt` with the reason."
            ),
            "",
        ]
        for key, w in self.works.items():
            out += [
                f"## {key}",
                "",
                (
                    f"{', '.join(w['authors'])}. *{w['title']}*. {w['year']}. "
                    f"Kind: {w['kind']}. Checked: {w['checked']}."
                ),
                "",
            ]
            best = self.best_read(key)
            state = {
                -1: "no function cites it",
                0: "nobody read it for this library",
                1: "taken from another work",
                2: "read by the author of the record",
            }[best]
            out += [
                f"Read state: {state}.",
                "",
                "Functions: " + (", ".join(f"`{n}`" for n in users[key]) or "none") + ".",
                "",
            ]
        return "\n".join(out)

    def rustdoc(self, entry: dict) -> list[str]:
        """Return the lines of the `# References` part."""
        file, _, head = entry.get("method", "").partition("#")
        out = ["# References", ""]
        if entry["kind"] == "same-as":
            out.append(f"Same method as [`{entry['of']}`]; see its record.")
        else:
            out.append(f"Method: `{file}`, section `{head}`.")
        if entry.get("refs") or entry["kind"] != "same-as":
            out.append("")
        out.extend(f"- {self.ref_text(ref)}." for ref in entry.get("refs", []))
        if entry["kind"] != "same-as" and not entry.get("refs"):
            out.append(
                "- Source: defined or derived in the method section; no outside source is needed."
            )
        return out

    def rust_targets(self, rel: str, lines: list[str]) -> list[tuple[int, str, str]]:
        """Return (line, indent, name) of each public function of a file that has an entry."""
        owner = None
        targets = []
        for i, line in enumerate(lines):
            if line.startswith("#[cfg(test)]"):
                break
            if line.startswith(("impl", "}")):
                m = IMPL.match(line) if line.startswith("impl") else None
                owner = m.group(1) if m and " for " not in line else None
            m = PUB_FN.match(line)
            if not m or m.group(1) not in ("", "    "):
                continue
            name = m.group(2) if m.group(1) == "" else f"{owner}::{m.group(2)}"
            if self.public.get(name, ("", ""))[1] == rel and self.entry(name)[1] is not None:
                targets.append((i, m.group(1), name))
        return targets

    def patch_block(self, lines: list[str], i: int, indent: str, entry: dict) -> None:
        """Replace the `# References` part of the doc block above line i."""
        j = i
        while lines[j - 1].strip().startswith("#["):
            j -= 1
        k = j
        while lines[k - 1].strip().startswith("///"):
            k -= 1
        block = lines[k:j]
        for n, b in enumerate(block):
            if b.strip() == "/// # References":
                block = block[:n]
                while block and block[-1].strip() == "///":
                    block.pop()
                break
        new = [f"{indent}///" if b == "" else f"{indent}/// {b}" for b in self.rustdoc(entry)]
        lines[k:j] = block + ([f"{indent}///"] if block else []) + new

    def patch_rust(self) -> dict[str, str]:
        """Return the new text of each src file whose `# References` part changes."""
        files: dict[str, str] = {}
        for rel in sorted({f for _, f in self.public.values()}):
            lines = (self.root / rel).read_text(encoding="utf-8").split("\n")
            for i, indent, name in reversed(self.rust_targets(rel, lines)):
                entry = self.entry(name)[1]
                if entry is not None:
                    self.patch_block(lines, i, indent, entry)
            files[rel] = "\n".join(lines)
        return files

    def source_line(self, name: str) -> str:
        """Return the Sources line of the functions page."""
        _, entry = self.entry(name)
        if entry is None:
            return f"- **Sources:** not recorded yet ({self.gaps.get(name, 'gap')})."
        parts = [self.ref_text(r) for r in entry.get("refs", [])]
        if entry["kind"] == "same-as":
            parts = [f"same method as `{entry['of']}`"]
        elif not parts:
            parts = ["defined or derived in the method note; no outside source is needed"]
        state = "complete" if self.complete(name) else "gap: " + self.gaps.get(name, "see the list")
        return f"- **Sources:** {'; '.join(parts)} ({state}). Method: `{entry.get('method', '')}`."

    def patch_functions_page(self) -> str | None:
        """Return the new text of docs/pages/functions.md."""
        path = self.root / "docs/pages/functions.md"
        if not path.exists():
            return None
        out = []
        name = None
        for line in path.read_text(encoding="utf-8").split("\n"):
            if line.startswith("- **Sources:**"):
                continue
            out.append(line)
            if line.startswith("### "):
                name = line[4:].strip()
            if line.startswith("- **Method:**") and name in self.public:
                out.append(self.source_line(name))
        return "\n".join(out)

    def patch_readme(self) -> str:
        """Return the new text of README.md."""
        done, total = self.counts()
        line = (
            f"Sources: {done} of {total} public functions have a complete record of source and "
            f"method; see the [list of sources]({HOME}docs/pages/bibliography.md).{MARK}"
        )
        lines = (self.root / "README.md").read_text(encoding="utf-8").split("\n")
        while any(x.endswith(MARK) for x in lines):
            at = next(i for i, x in enumerate(lines) if x.endswith(MARK))
            del lines[at : at + 2]
        at = max(i for i, x in enumerate(lines) if x == "---")
        return "\n".join([*lines[:at], line, "", *lines[at:]])

    def outputs(self) -> dict[str, str]:
        """Return path -> text of each generated file."""
        out = (
            {
                "docs/bibliography/works.bib": self.bib(),
                "docs/pages/bibliography.md": self.page(),
                "README.md": self.patch_readme(),
            }
            | self.patch_rust()
        )
        page = self.patch_functions_page()
        if page is not None:
            out["docs/pages/functions.md"] = page
        return out


def run(root: Path, *, write: bool) -> int:
    """Run --check or --write on a root."""
    reg = Register(root)
    faults = reg.check()
    if write:
        for rel, text in reg.outputs().items():
            (root / rel).parent.mkdir(parents=True, exist_ok=True)
            (root / rel).write_text(text, encoding="utf-8")
        print(f"bibliography: written; {len(faults)} fault(s)")
        return 0
    for rel, text in reg.outputs().items():
        if (root / rel).read_text(encoding="utf-8") != text:
            faults.append(
                f"{rel}: differs from the generated text; run tools/bibliography.py --write"
            )
    for fault in faults:
        print(f"bibliography: {fault}", file=sys.stderr)
    if not faults:
        done, total = reg.counts()
        print(f"bibliography: ok ({done} of {total} complete)")
    return 1 if faults else 0


SAMPLE_WORKS = (
    '[w1]\nkind = "book"\nauthors = ["Doe, A."]\ntitle = "T"\nyear = 2000\nchecked = "no"\n'
)
SAMPLE_FUNCS = (
    '["f"]\nkind = "textbook"\nmethod = "docs/methods/m.md#f"\n'
    'refs = [{work = "w1", locator = "missing", read = "none", role = "formula"}]\n'
)


def sample(base: Path, funcs: str, gaps: str, first: str, extra: str = "") -> Path:
    """Write a small repository in base and return it."""
    for rel, text in {
        "src/m.rs": "/// d\npub fn f() {}\n" + extra,
        "docs/bibliography/works.toml": SAMPLE_WORKS,
        "docs/bibliography/functions.toml": funcs,
        "docs/missing-citations.txt": gaps,
        "docs/bibliography/first-gaps.txt": first,
        "docs/methods/m.md": "## f\n\ntext\n",
        "README.md": "x\n---\nfooter\n",
    }.items():
        (base / rel).parent.mkdir(parents=True, exist_ok=True)
        (base / rel).write_text(text, encoding="utf-8")
    return base


def self_test() -> int:
    """Each failure is found on a small sample; the good sample passes."""
    cases = [
        ("good", SAMPLE_FUNCS, "f\tgap\n", "f\n", "", ""),
        ("no entry", "", "", "", "pub fn g() {}\n", "g: no entry"),
        (
            "complete in gap list",
            SAMPLE_FUNCS.replace("textbook", "definition"),
            "f\tx\n",
            "f\n",
            "",
            "f: complete",
        ),
        ("gap not in first-gaps", SAMPLE_FUNCS, "f\tgap\n", "", "", "not in first-gaps"),
        (
            "name not in src",
            SAMPLE_FUNCS + '["h"]\nkind = "definition"\nmethod = "docs/methods/m.md#f"\n',
            "f\tgap\n",
            "f\n",
            "",
            "h: no such public function",
        ),
        (
            "ref names no work",
            SAMPLE_FUNCS.replace('"w1"', '"zz"'),
            "f\tgap\n",
            "f\n",
            "",
            "no work",
        ),
        (
            "via missing",
            SAMPLE_FUNCS.replace('"none"', '"via"').replace("missing", "p. 1"),
            "f\tgap\n",
            "f\n",
            "",
            "needs `via`",
        ),
        (
            "heading missing",
            SAMPLE_FUNCS.replace("#f", "#zz"),
            "f\tgap\n",
            "f\n",
            "",
            "heading missing",
        ),
        (
            "direct without locator",
            SAMPLE_FUNCS.replace('"none"', '"direct"'),
            "f\tgap\n",
            "f\n",
            "",
            "needs a locator",
        ),
        ("file differs", SAMPLE_FUNCS, "f\tgap\n", "f\n", "", "differs from the generated"),
    ]
    bad = 0
    for label, funcs, gaps, first, extra, want in cases:
        with tempfile.TemporaryDirectory() as tmp:
            root = sample(Path(tmp), funcs, gaps, first, extra)
            reg = Register(root)
            if label in {"good", "file differs"}:
                for rel, text in reg.outputs().items():
                    (root / rel).parent.mkdir(parents=True, exist_ok=True)
                    (root / rel).write_text(text, encoding="utf-8")
                if label == "file differs":
                    (root / "docs/pages/bibliography.md").write_text("old\n", encoding="utf-8")
            faults = reg.check() + [
                f"{r}: differs from the generated"
                for r, t in Register(root).outputs().items()
                if not (root / r).exists() or (root / r).read_text(encoding="utf-8") != t
            ]
            ok = (not faults) if not want else any(want in f for f in faults)
            print(f"self-test {label}: {'ok' if ok else 'FAILED ' + str(faults)}")
            bad += not ok
    return 1 if bad else 0


def main(argv: list[str]) -> int:
    """Run the tool."""
    args = [a for a in argv if not a.startswith("--")]
    root = Path(args[0]) if args else Path(__file__).resolve().parent.parent
    if "--self-test" in argv:
        return self_test()
    if "--write" in argv:
        return run(root, write=True)
    if "--check" in argv:
        return run(root, write=False)
    print(__doc__, file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
