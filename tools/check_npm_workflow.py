"""Check .github/workflows/npm.yml: npm publish runs only on a tag push, from environment npm.

Standard library only. The file is read line by line, so each failure names the line.
Rules:
  1. A line that runs `npm publish` without `--dry-run` sits in a job with
     `environment: npm`, and its `if:` needs `github.event_name == 'push'` and
     `github.ref_type == 'tag'`.
  2. The tag pattern under `on: push: tags:` is `npm-v*`.
  3. The tag/version check (`npm-v${version}`) is present.
  4. Every `uses:` line pins the action by a 40-character commit sha.
  5. `workflow_dispatch` is a trigger.

Usage: python3 -I tools/check_npm_workflow.py PATH
       python3 -I tools/check_npm_workflow.py --self-test
"""

import pathlib
import re
import sys

JOB_RE = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
JOB_IF_RE = re.compile(r"^    if:\s*(.*)$")
JOB_ENV_RE = re.compile(r"^    environment:\s*(\S+)\s*$")
TAGS_RE = re.compile(r"^\s+tags:\s*(.*)$")
USES_RE = re.compile(r"^\s*(?:-\s*)?uses:")
SHA_RE = re.compile(r"@[0-9a-f]{40}(?:\s|$)")
TAG_CHECK = "npm-v${version}"
PUSH_ONLY = "github.event_name == 'push'"
TAG_ONLY = "github.ref_type == 'tag'"

Failure = tuple[int, str]


def parse_jobs(lines: list[str]) -> dict[str, tuple[int, str, str]]:
    """Return job name -> (start line, job-level if text, environment name)."""
    jobs: dict[str, tuple[int, str, str]] = {}
    in_jobs = False
    current = ""
    for number, line in enumerate(lines, start=1):
        if line.startswith("jobs:"):
            in_jobs = True
        elif re.match(r"^\S", line):
            in_jobs = False
        if not in_jobs:
            continue
        header = JOB_RE.match(line)
        if header:
            current = header.group(1)
            jobs[current] = (number, "", "")
            continue
        if current:
            start, job_if, env = jobs[current]
            condition = JOB_IF_RE.match(line)
            environment = JOB_ENV_RE.match(line)
            if condition:
                job_if = condition.group(1)
            if environment:
                env = environment.group(1)
            jobs[current] = (start, job_if, env)
    return jobs


def job_for_line(jobs: dict[str, tuple[int, str, str]], number: int) -> str:
    """Return the name of the job that holds the line, or an empty string."""
    found = ""
    found_start = 0
    for name, (start, _, _) in jobs.items():
        if found_start < start <= number:
            found = name
            found_start = start
    return found


def publish_failures(lines: list[str]) -> list[Failure]:
    """Check rule 1: each publish without --dry-run is tag-only and in environment npm."""
    jobs = parse_jobs(lines)
    failures: list[Failure] = []
    for number, line in enumerate(lines, start=1):
        if line.lstrip().startswith("#") or "npm publish" not in line or "--dry-run" in line:
            continue
        name = job_for_line(jobs, number)
        if not name:
            failures.append((number, "publish without --dry-run is outside any job"))
            continue
        _, job_if, env = jobs[name]
        if env != "npm":
            failures.append((number, f"publish has no environment: npm (job {name})"))
        if PUSH_ONLY not in job_if:
            failures.append((number, f"publish can run on workflow_dispatch (job {name})"))
        if TAG_ONLY not in job_if:
            failures.append((number, f"publish is not limited to a tag (job {name})"))
    return failures


def tag_failures(lines: list[str]) -> list[Failure]:
    """Check rule 2: the tag pattern is npm-v*."""
    found = [
        (number, match.group(1))
        for number, line in enumerate(lines, start=1)
        if (match := TAGS_RE.match(line))
    ]
    if not found:
        return [(1, "tag pattern is not npm-v*: no tags: line under on: push:")]
    return [
        (number, "tag pattern is not npm-v*")
        for number, value in found
        if "'npm-v*'" not in value and '"npm-v*"' not in value
    ]


def version_failures(lines: list[str]) -> list[Failure]:
    """Check rules 3 to 5: the tag/version check, the sha pins and the manual trigger."""
    failures: list[Failure] = []
    if not any(TAG_CHECK in line for line in lines):
        failures.append((1, "tag/version check missing: no line has npm-v${version}"))
    for number, line in enumerate(lines, start=1):
        if USES_RE.match(line) and not SHA_RE.search(line):
            failures.append((number, "action is not pinned by a 40-character sha"))
    if not any(line.strip() == "workflow_dispatch:" for line in lines):
        failures.append((1, "workflow_dispatch trigger is missing"))
    return failures


def check_text(text: str) -> list[Failure]:
    """Return the (line, message) failures of the workflow text."""
    lines = text.split("\n")
    return publish_failures(lines) + tag_failures(lines) + version_failures(lines)


GOOD = """name: npm
on:
  push:
    tags: ['npm-v*']
  workflow_dispatch:
permissions:
  contents: read
jobs:
  build:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
      - name: Tag check
        if: github.ref_type == 'tag'
        run: |
          expected="npm-v${version}"
      - name: Dry run
        if: github.event_name == 'workflow_dispatch'
        run: npm publish --dry-run --access public
  publish:
    needs: build
    if: github.event_name == 'push' && github.ref_type == 'tag'
    runs-on: ubuntu-24.04
    environment: npm
    permissions:
      contents: read
      id-token: write
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
      - name: Publish
        run: npm publish --provenance --access public
"""

CHECKOUT = "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1"


def case_error(name: str, text: str, expected: str | None) -> str:
    """Return an error for one self-test case, or an empty string when it is right."""
    failures = check_text(text)
    if expected is None:
        return "" if not failures else f"{name} should pass, got {failures}"
    if not any(expected in message for _, message in failures):
        return f"{name} did not fail with {expected!r}, got {failures}"
    if any(number < 1 for number, _ in failures):
        return f"{name} has a failure without a line number"
    return ""


def self_test() -> int:
    """Check that the good file passes and that each rule's bad file fails with its rule."""
    cases = [
        ("good file", GOOD, None),
        (
            "publish on workflow_dispatch",
            GOOD.replace(
                "if: github.event_name == 'push' && github.ref_type", "if: github.ref_type"
            ),
            "can run on workflow_dispatch",
        ),
        (
            "publish without environment npm",
            GOOD.replace("    environment: npm\n", ""),
            "no environment: npm",
        ),
        (
            "tag pattern not npm-v*",
            GOOD.replace("tags: ['npm-v*']", "tags: ['npm-*']"),
            "tag pattern is not npm-v*",
        ),
        (
            "tag/version check missing",
            GOOD.replace('expected="npm-v${version}"', 'expected="x${version}"'),
            "tag/version check missing",
        ),
        (
            "action not pinned by sha",
            GOOD.replace(CHECKOUT, "actions/checkout@v4"),
            "not pinned by a 40-character sha",
        ),
        (
            "workflow_dispatch removed",
            GOOD.replace("  workflow_dispatch:\n", ""),
            "workflow_dispatch trigger is missing",
        ),
    ]
    errors = [error for error in (case_error(*case) for case in cases) if error]
    for error in errors:
        sys.stderr.write(f"self-test: {error}\n")
    if errors:
        return 1
    sys.stdout.write(f"self-test: ok ({len(cases)} cases)\n")
    return 0


def main(argv: list[str]) -> int:
    """Run the self-test, or check the workflow file named by the one argument."""
    if argv == ["--self-test"]:
        return self_test()
    if len(argv) != 1:
        sys.stderr.write("usage: check_npm_workflow.py PATH | --self-test\n")
        return 2
    text = pathlib.Path(argv[0]).read_text(encoding="utf-8")
    failures = check_text(text)
    for number, message in failures:
        sys.stderr.write(f"{argv[0]}:{number}: {message}\n")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
