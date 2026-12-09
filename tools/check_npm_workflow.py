#!/usr/bin/env python3
"""Check the npm publish workflow (.github/workflows/npm.yml).

The check reads the file as text. It uses only the standard library.

Rules:
  1. Every tag trigger is the pattern npm-v*.
  2. Every npm publish without --dry-run sits in a job that has
     environment: npm and runs only for a tag npm-v* (never on workflow_dispatch).
  3. A manual run runs npm publish --dry-run.
  4. A tag run checks that the tag is npm-v + the version of wasm/js/package.json.
  5. Every uses: line pins an action by a full 40-character commit sha.

Usage:
  python3 tools/check_npm_workflow.py [FILE]
  python3 tools/check_npm_workflow.py --self-test

Exit status: 0 when the file passes, 1 when a rule fails. Each failure names the file and line.
"""

import re
import sys

DEFAULT_FILE = ".github/workflows/npm.yml"
JOB_HEADER = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
JOB_IF = re.compile(r"^    if:\s*(.*)$")
ENVIRONMENT = re.compile(r"^\s+environment:\s*npm\s*$")
USES = re.compile(r"^\s*(?:-\s+)?uses:\s*(\S+)")
PINNED = re.compile(r"@[0-9a-f]{40}$")
TAGS = re.compile(r"^\s*tags:\s*(.*)$")
TAG_PATTERN = re.compile(r"""^\[\s*(['"])npm-v\*\1\s*\]$""")
VERSION_CHECK = re.compile(r'require\("\./wasm/js/package\.json"\)\.version')
TAG_NAME_CHECK = re.compile(r'"npm-v\$\{v\}"')


def job_bounds(lines, index):
    """Return (start, end) line indexes of the job that holds line index."""
    start = 0
    for number in range(index, -1, -1):
        if JOB_HEADER.match(lines[number]):
            start = number
            break
    end = len(lines)
    for number in range(start + 1, len(lines)):
        if JOB_HEADER.match(lines[number]):
            end = number
            break
    return start, end


def check_text(text, name):
    """Return a list of failure messages for the workflow text."""
    lines = text.splitlines()
    failures = []

    tag_lines = [n for n, line in enumerate(lines) if TAGS.match(line)]
    if not tag_lines:
        failures.append(name + ": no tags trigger; the tag pattern must be npm-v*")
    for number in tag_lines:
        value = TAGS.match(lines[number]).group(1).strip()
        if not TAG_PATTERN.match(value):
            failures.append("%s:%d: tag pattern is not npm-v*: %s"
                            % (name, number + 1, lines[number].strip()))

    for number, line in enumerate(lines):
        uses = USES.match(line)
        if uses and not PINNED.search(uses.group(1)):
            failures.append("%s:%d: action is not pinned by a 40-character sha: %s"
                            % (name, number + 1, uses.group(1)))

    for number, line in enumerate(lines):
        if "npm publish" not in line or "--dry-run" in line:
            continue
        start, end = job_bounds(lines, number)
        block = lines[start:end]
        if not any(ENVIRONMENT.match(item) for item in block):
            failures.append("%s:%d: publish has no environment: npm" % (name, number + 1))
        job_if = [JOB_IF.match(item).group(1) for item in block if JOB_IF.match(item)]
        guarded = any("github.ref_type == 'tag'" in cond and "startsWith(github.ref_name, 'npm-v')"
                      in cond for cond in job_if)
        if not guarded:
            failures.append("%s:%d: npm publish without --dry-run can run on workflow_dispatch "
                            "(the job needs if: ref_type tag and npm-v tag)" % (name, number + 1))

    if not any("npm publish --dry-run" in line for line in lines):
        failures.append(name + ": a manual run does not run npm publish --dry-run")

    if not any(VERSION_CHECK.search(line) for line in lines) or \
            not any(TAG_NAME_CHECK.search(line) for line in lines):
        failures.append(name + ": the tag/version check (npm-v + wasm/js/package.json version) is missing")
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
          v="$(node -p 'require("./wasm/js/package.json").version')"
          test "${GITHUB_REF_NAME}" = "npm-v${v}"
      - name: Dry run
        if: github.event_name == 'workflow_dispatch'
        working-directory: wasm/js
        run: npm publish --dry-run --access public
  publish:
    needs: build
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    runs-on: ubuntu-24.04
    environment: npm
    permissions:
      contents: read
      id-token: write
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: Publish
        working-directory: wasm/js
        run: npm publish --provenance --access public
"""


def replace_once(text, old, new):
    if old not in text:
        raise SystemExit("self-test: fixture line not found: " + old)
    return text.replace(old, new, 1)


def self_test():
    cases = [
        ("no environment: npm on the publish job", replace_once(GOOD, "    environment: npm\n", ""),
         "publish has no environment: npm"),
        ("publish job without a tag guard", replace_once(
            GOOD, "    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n", ""),
         "can run on workflow_dispatch"),
        ("publish without --dry-run in the manual job", replace_once(
            GOOD, "        run: npm publish --dry-run --access public\n",
            "        run: npm publish --access public\n"), "can run on workflow_dispatch"),
        ("tag pattern is not npm-v*", replace_once(GOOD, "tags: ['npm-v*']", "tags: ['v*']"),
         "tag pattern is not npm-v*"),
        ("tag/version check missing", replace_once(GOOD, '"npm-v${v}"', '"v${v}"'),
         "tag/version check"),
        ("action not pinned by sha", replace_once(
            GOOD, "actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683",
            "actions/checkout@v4"), "not pinned by a 40-character sha"),
        ("manual run has no dry run", replace_once(
            GOOD, "        run: npm publish --dry-run --access public\n", "        run: echo skipped\n"),
         "does not run npm publish --dry-run"),
    ]
    for label, text, expected in cases:
        failures = check_text(text, "bad-" + label.replace(" ", "-") + ".yml")
        if not any(expected in failure for failure in failures):
            print("self-test FAILED: no failure for " + label + ": " + repr(failures))
            return 1
        if not any(":" in failure for failure in failures if expected in failure):
            print("self-test FAILED: failure does not name a file for " + label)
            return 1
    failures = check_text(GOOD, "good.yml")
    if failures:
        print("self-test FAILED: the good file fails: " + repr(failures))
        return 1
    print("check_npm_workflow self-test: %d failure cases and one good file: OK" % len(cases))
    return 0


def main(argv):
    if argv[1:] == ["--self-test"]:
        return self_test()
    path = argv[1] if len(argv) > 1 else DEFAULT_FILE
    with open(path, encoding="utf-8") as handle:
        text = handle.read()
    failures = check_text(text, path)
    for failure in failures:
        print(failure, file=sys.stderr)
    if failures:
        return 1
    print("check_npm_workflow: " + path + " passes")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
