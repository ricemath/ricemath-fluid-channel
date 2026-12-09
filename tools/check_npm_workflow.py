#!/usr/bin/env python3
"""Check .github/workflows/npm.yml: the npm publish runs only on a tag, from environment npm.

Standard library only. Plain text parsing: the file is read line by line, so each failure names
the file and the line. Rules:
  1. A line that runs `npm publish` without `--dry-run` sits in a job that has
     `environment: npm`, an `if:` with `github.event_name == 'push'` and `github.ref_type == 'tag'`.
  2. The tag pattern in `on: push: tags:` is `npm-v*`.
  3. The tag/version check (`npm-v${version}` against wasm/js/package.json) is present.
  4. Every `uses:` line pins the action by a 40-character commit sha.
  5. `workflow_dispatch` is a trigger.

Usage: python3 -I tools/check_npm_workflow.py PATH
       python3 -I tools/check_npm_workflow.py --self-test
Exit 0 when the file passes. Exit 1 when a rule fails.
"""

import re
import sys

JOB_RE = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
JOB_IF_RE = re.compile(r"^    if:\s*(.*)$")
JOB_ENV_RE = re.compile(r"^    environment:\s*(\S+)\s*$")
TAGS_RE = re.compile(r"^\s+tags:\s*(.*)$")
USES_RE = re.compile(r"^\s*(?:-\s*)?uses:")
SHA_RE = re.compile(r"@[0-9a-f]{40}(?:\s|$)")
TAG_CHECK = 'npm-v${version}'


def check_text(text):
    """Return a list of (line_number, message) failures for the workflow text."""
    lines = text.split("\n")
    failures = []
    jobs = {}  # job name -> dict(start, if_line, env)
    current = None
    in_jobs = False
    has_dispatch = False
    tag_lines = []

    for number, line in enumerate(lines, start=1):
        if line.startswith("jobs:"):
            in_jobs = True
            continue
        if re.match(r"^\S", line) and not line.startswith("jobs:"):
            in_jobs = False
        if re.match(r"^\s*workflow_dispatch:", line):
            has_dispatch = True
        tags = TAGS_RE.match(line)
        if tags:
            tag_lines.append((number, tags.group(1)))
        if in_jobs:
            header = JOB_RE.match(line)
            if header:
                current = header.group(1)
                jobs[current] = {"start": number, "if": "", "env": "", "if_line": number}
                continue
            if current is not None:
                job_if = JOB_IF_RE.match(line)
                if job_if:
                    jobs[current]["if"] = job_if.group(1)
                    jobs[current]["if_line"] = number
                job_env = JOB_ENV_RE.match(line)
                if job_env:
                    jobs[current]["env"] = job_env.group(1)

    def job_at(number):
        found = None
        for name, job in jobs.items():
            if job["start"] <= number:
                if found is None or job["start"] > jobs[found]["start"]:
                    found = name
        return found

    # Rule 1: every real publish runs only from a tag push, in environment npm.
    for number, line in enumerate(lines, start=1):
        stripped = line.strip()
        if stripped.startswith("#") or "npm publish" not in line or "--dry-run" in line:
            continue
        job = job_at(number)
        if job is None:
            failures.append((number, "publish without --dry-run is outside any job"))
            continue
        spec = jobs[job]
        if spec["env"] != "npm":
            failures.append((number, "publish without --dry-run has no environment: npm (job %s)" % job))
        if "github.event_name == 'push'" not in spec["if"]:
            failures.append((number, "publish without --dry-run can run on workflow_dispatch (job %s)" % job))
        if "github.ref_type == 'tag'" not in spec["if"]:
            failures.append((number, "publish without --dry-run is not limited to a tag (job %s)" % job))

    # Rule 2: the tag pattern is npm-v*.
    if not tag_lines:
        failures.append((1, "tag pattern is not npm-v*: no tags: line under on: push:"))
    for number, value in tag_lines:
        if "'npm-v*'" not in value and '"npm-v*"' not in value:
            failures.append((number, "tag pattern is not npm-v*"))

    # Rule 3: the tag/version check is present.
    if not any(TAG_CHECK in line for line in lines):
        failures.append((1, "tag/version check missing: no line compares the tag with npm-v${version}"))

    # Rule 4: every action is pinned by a 40-character commit sha.
    for number, line in enumerate(lines, start=1):
        if USES_RE.match(line) and not SHA_RE.search(line):
            failures.append((number, "action is not pinned by a 40-character sha"))

    # Rule 5: manual runs are allowed.
    if not has_dispatch:
        failures.append((1, "workflow_dispatch trigger is missing"))

    return failures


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
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: Tag check
        if: github.ref_type == 'tag'
        run: |
          expected="npm-v${version}"
      - name: Dry run
        if: github.event_name == 'workflow_dispatch'
        run: npm publish --dry-run --access public
  publish:
    needs: build
    if: github.event_name == 'push' && github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    runs-on: ubuntu-24.04
    environment: npm
    permissions:
      contents: read
      id-token: write
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: Publish
        run: npm publish --provenance --access public
"""


def self_test():
    """Each failure is detected, and the good file passes."""
    cases = [
        ("good file", GOOD, None),
        ("publish runs on workflow_dispatch",
         GOOD.replace("if: github.event_name == 'push' && github.ref_type", "if: github.ref_type"),
         "can run on workflow_dispatch"),
        ("publish has no environment npm",
         GOOD.replace("    environment: npm\n", ""),
         "no environment: npm"),
        ("tag pattern is not npm-v*",
         GOOD.replace("tags: ['npm-v*']", "tags: ['npm-*']"),
         "tag pattern is not npm-v*"),
        ("tag/version check missing",
         GOOD.replace('expected="npm-v${version}"', 'expected="x${version}"'),
         "tag/version check missing"),
        ("action not pinned by sha",
         GOOD.replace("actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2",
                      "actions/checkout@v4"),
         "not pinned by a 40-character sha"),
        ("workflow_dispatch removed",
         GOOD.replace("  workflow_dispatch:\n", ""),
         "workflow_dispatch trigger is missing"),
    ]
    for name, text, expected in cases:
        failures = check_text(text)
        if expected is None:
            if failures:
                print("self-test: %s should pass, got %r" % (name, failures), file=sys.stderr)
                return 1
            continue
        if not any(expected in message for _, message in failures):
            print("self-test: %s did not fail with %r, got %r" % (name, expected, failures), file=sys.stderr)
            return 1
        if not all(isinstance(number, int) and number >= 1 for number, _ in failures):
            print("self-test: %s has no line number" % name, file=sys.stderr)
            return 1
    print("self-test: ok (%d cases)" % len(cases))
    return 0


def main(argv):
    if argv == ["--self-test"]:
        return self_test()
    if len(argv) != 1:
        print("usage: check_npm_workflow.py PATH | --self-test", file=sys.stderr)
        return 2
    path = argv[0]
    with open(path, encoding="utf-8") as handle:
        text = handle.read()
    failures = check_text(text)
    for number, message in failures:
        print("%s:%d: %s" % (path, number, message), file=sys.stderr)
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
