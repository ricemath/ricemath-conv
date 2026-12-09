#!/usr/bin/env python3
"""Gate check: pypi-publish.yml publishes on py-v* tags only; wheels.yml stays build-only.

Standard library only. Usage:
  check_pypi_publish_workflow.py --self-test
  check_pypi_publish_workflow.py PUBLISH_YML WHEELS_YML
"""

import re
import sys
from pathlib import Path

PIN = re.compile(r"^\s*(?:-\s+)?uses:\s+(\S+)(.*)$")
FULL_PIN = re.compile(r"@[0-9a-f]{40}\s+#\s+\S")
FORBIDDEN_IN_WHEELS = ("publish", "pypi", "twine", "secrets")


def job_blocks(lines):
    """Map each job name under the top-level jobs key to its text."""
    start = next(i for i, line in enumerate(lines) if line == "jobs:")
    starts = [i for i in range(start + 1, len(lines)) if re.fullmatch(r"  [A-Za-z0-9_-]+:", lines[i])]
    jobs = {}
    for number, first in enumerate(starts):
        end = starts[number + 1] if number + 1 < len(starts) else len(lines)
        jobs[lines[first].strip().rstrip(":")] = "\n".join(lines[first:end])
    return jobs


def check(publish_text, wheels_text):
    """Return a list of problems; an empty list means the setup is right."""
    errors = []
    pub_lines = publish_text.splitlines()
    wheel_lines = wheels_text.splitlines()

    # pypi-publish.yml: tag trigger py-v* only, no v* tag trigger.
    if 'tags: ["py-v*"]' not in publish_text:
        errors.append("pypi-publish.yml must trigger on tags py-v* only")
    if re.search(r"(?<![\w-])v\*", publish_text):
        errors.append("pypi-publish.yml must not have a v* tag trigger")

    jobs = job_blocks(pub_lines)
    if "publish" not in jobs:
        return errors + ["pypi-publish.yml has no job publish"]
    build = jobs.get("build", "")
    if "uses: ./.github/workflows/wheels.yml" not in build or "secrets:" in build:
        errors.append("job build must call ./.github/workflows/wheels.yml without secrets")
    publish = jobs["publish"]
    if not re.search(r"^    needs: build$", publish, re.M):
        errors.append("job publish must need build")
    if not re.search(r"^    if: startsWith\(github\.ref, 'refs/tags/py-v'\)$", publish, re.M):
        errors.append("job publish must run only for refs/tags/py-v")
    if "runs-on: ubuntu-24.04" not in publish:
        errors.append("job publish must run on ubuntu-24.04")
    if "name: pypi" not in publish or "url: https://pypi.org/p/pyrmathconv" not in publish:
        errors.append("job publish must use environment pypi with the pyrmathconv url")
    for name, body in jobs.items():
        if name != "publish" and "id-token" in body:
            errors.append("job " + name + " must not have id-token")
    if "id-token: write" not in publish:
        errors.append("job publish must have id-token: write")
    if "pyproject.toml" not in publish or "GITHUB_REF_NAME" not in publish or "exit 1" not in publish:
        errors.append("job publish needs the version check against the tag")
    if "pattern: wheels-*" not in publish or "merge-multiple: true" not in publish:
        errors.append("job publish must download wheels-*")
    if "pyrmathconv-*" not in publish:
        errors.append("job publish must check that dist holds only pyrmathconv files")
    if "pypa/gh-action-pypi-publish@" not in publish or "packages-dir: dist" not in publish:
        errors.append("job publish must publish with pypa/gh-action-pypi-publish and packages-dir dist")

    # wheels.yml: build-only, triggered by hand or by a call.
    wheels_on = wheels_text.split("\njobs:", 1)[0]
    if re.search(r"^  (push|pull_request|tags)\b", wheels_on, re.M) or re.search(
        r"(?<![\w-])v\*|py-v\*", wheels_on
    ):
        errors.append("wheels.yml must not have a push or tag trigger")
    if "workflow_dispatch" not in wheels_on or "workflow_call" not in wheels_on:
        errors.append("wheels.yml must trigger on workflow_dispatch and workflow_call")
    lowered = wheels_text.lower()
    for word in FORBIDDEN_IN_WHEELS:
        if word in lowered:
            errors.append("wheels.yml must not contain " + word)

    # Every remote uses: line in both files is pinned to a full commit with a version comment.
    for label, lines in (("pypi-publish.yml", pub_lines), ("wheels.yml", wheel_lines)):
        for line in lines:
            match = PIN.match(line)
            if not match:
                continue
            target, rest = match.groups()
            if target.startswith("./"):
                continue
            if not FULL_PIN.search(target + rest):
                errors.append(label + " has an unpinned remote action: " + line.strip())
    return errors


def self_test(publish_text, wheels_text):
    """The real files pass; each broken variant fails."""
    assert check(publish_text, wheels_text) == [], check(publish_text, wheels_text)
    broken = {
        "no publish job": publish_text.replace("\n  publish:\n", "\n  publisher:\n", 1),
        "v* tag trigger": publish_text.replace('tags: ["py-v*"]', 'tags: ["py-v*", "v*"]', 1),
        "unpinned action": publish_text.replace(
            "pypa/gh-action-pypi-publish@aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b",
            "pypa/gh-action-pypi-publish@v1.14.3",
            1,
        ),
        "id-token in build": publish_text.replace(
            "    uses: ./.github/workflows/wheels.yml",
            "    uses: ./.github/workflows/wheels.yml\n    permissions:\n      id-token: write",
            1,
        ),
    }
    for name, text in broken.items():
        assert text != publish_text, name
        assert check(text, wheels_text), name + " was not caught"
    wheels_bad = wheels_text.replace("name: wheels", "name: wheels\n# pypi", 1)
    assert check(publish_text, wheels_bad), "wheels.yml containing pypi was not caught"
    print("check_pypi_publish_workflow: self-test ok")


def main(argv):
    if argv == ["--self-test"]:
        root = Path(__file__).resolve().parent.parent / ".github" / "workflows"
        self_test((root / "pypi-publish.yml").read_text(encoding="utf-8"),
                  (root / "wheels.yml").read_text(encoding="utf-8"))
        return 0
    if len(argv) != 2:
        print(__doc__, file=sys.stderr)
        return 2
    errors = check(Path(argv[0]).read_text(encoding="utf-8"), Path(argv[1]).read_text(encoding="utf-8"))
    for error in errors:
        print("pypi publish: " + error, file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
