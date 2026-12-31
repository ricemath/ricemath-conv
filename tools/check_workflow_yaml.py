"""Check that every workflow file of a folder is valid YAML with a `jobs` mapping.

Usage: check_workflow_yaml.py FOLDER | --self-test
"""
import sys
from pathlib import Path

import yaml


def problem(text: str) -> tuple[int, str] | None:
    """Return (line, reason) for the first problem of a workflow text, or None."""
    try:
        doc = yaml.safe_load(text)
    except yaml.YAMLError as err:
        mark = getattr(err, "problem_mark", None)
        line = mark.line + 1 if mark else 0
        reason = getattr(err, "problem", None) or str(err)
        return line, reason
    # PyYAML reads the key `on` as True; that is fine and not checked here.
    if not isinstance(doc, dict) or not isinstance(doc.get("jobs"), dict):
        return 1, "no `jobs` mapping"
    for job_name, job in doc["jobs"].items():
        if not isinstance(job, dict) or "steps" not in job:
            continue
        steps = job["steps"]
        if not isinstance(steps, list):
            return 1, f"job {job_name!r} has no steps list"
        for index, step in enumerate(steps):
            if not isinstance(step, dict):
                return 1, f"job {job_name!r} step {index} is not a mapping"
            has_run, has_uses = "run" in step, "uses" in step
            if has_run == has_uses:
                return 1, f"job {job_name!r} step {index} must have exactly one of `run` and `uses`"
    return None


def self_test() -> int:
    """Prove on texts in memory that a column 1 program line is refused."""
    bad = (
        'jobs:\n  a:\n    steps:\n      - run: |\n          x=$(python3 -c "import os\n'
        'u=1\n          print(u)")\n'
    )
    good = bad.replace("\nu=1\n", "\n          u=1\n")
    res = problem(bad)
    if res is None or res[0] < 5:
        print(f"self-test: column 1 program line not refused at or after line 5: {res}")
        return 1
    if problem(good) is not None:
        print(f"self-test: indented form refused: {problem(good)}")
        return 1
    if problem("on:\n  push:\njobs:\n  a:\n    runs-on: x\n") is not None:
        print("self-test: key `on` refused")
        return 1
    if problem("name: x\n") is None:
        print("self-test: file without jobs accepted")
        return 1
    if problem("jobs:\n  a:\n    steps:\n      - name: broken\n        if: true\n") is None:
        print("self-test: step without run or uses accepted")
        return 1
    if problem("jobs:\n  a:\n    steps:\n      - run: echo ok\n        uses: owner/action@v1\n") is None:
        print("self-test: step with run and uses accepted")
        return 1
    print("self-test ok")
    return 0


def main(argv: list[str]) -> int:
    """Run the self-test or check a folder."""
    if argv == ["--self-test"]:
        return self_test()
    if len(argv) != 1:
        print("usage: check_workflow_yaml.py FOLDER | --self-test")
        return 2
    folder = Path(argv[0])
    if not folder.is_dir():
        print(f"{folder}: workflow folder is missing")
        return 1
    files = sorted(p for p in folder.iterdir() if p.suffix in (".yml", ".yaml"))
    bad = 0
    for path in files:
        res = problem(path.read_text(encoding="utf-8"))
        if res:
            print(f"{path}:{res[0]}: {res[1]}")
            bad += 1
    if bad:
        return 1
    print(f"{len(files)} workflow files ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
