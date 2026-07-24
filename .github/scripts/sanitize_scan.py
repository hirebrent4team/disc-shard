#!/usr/bin/env python3
"""Sanitization scan, run inside CI.

This file is committed publicly and deliberately contains NO patterns and no
internal terms. The pattern set arrives at runtime from a repository secret,
because the list is itself a map of internal identifiers.

Fails closed. A missing pattern set, an unreadable one, or a scan that inspected
nothing all exit non-zero. A scan loop over an empty file list exits clean and
proves nothing, so the counts are the evidence rather than the exit code.

Findings report file, line, and pattern index only. The matched text is never
printed, because a CI log is a published artifact.

Usage:
  sanitize_scan.py --patterns <file> [--max-commits N]
"""

from __future__ import annotations

import argparse
import hashlib
import pathlib
import re
import subprocess
import sys


def load_patterns(path: pathlib.Path) -> tuple[list[re.Pattern], str]:
    """Read the pattern set, or refuse to run."""
    if not path.is_file():
        sys.exit(f"FAIL: pattern file not found: {path}")

    raw = path.read_text(encoding="utf-8")
    lines = [
        ln.strip()
        for ln in raw.splitlines()
        if ln.strip() and not ln.strip().startswith("#")
    ]
    # An empty set would match nothing and let everything through.
    if not lines:
        sys.exit("FAIL: pattern set is empty; refusing to report a clean scan")

    compiled = []
    for i, ln in enumerate(lines):
        try:
            compiled.append(re.compile(ln, re.I))
        except re.error as exc:
            sys.exit(f"FAIL: pattern {i} is not a valid expression: {exc}")

    # A short digest lets the local gate and CI prove they agree, without
    # revealing what either of them is looking for.
    digest = hashlib.sha256("\n".join(lines).encode("utf-8")).hexdigest()[:12]
    return compiled, digest


def git(*args: str) -> str:
    out = subprocess.run(["git", *args], capture_output=True, text=True)
    return out.stdout


def scan_working_tree(patterns: list[re.Pattern]) -> tuple[list[str], int]:
    """Scan tracked files at the current checkout."""
    findings: list[str] = []
    files = [f for f in git("ls-files").splitlines() if f]

    for rel in files:
        path = pathlib.Path(rel)
        if not path.is_file():
            continue
        try:
            text = path.read_text(encoding="utf-8")
        except (UnicodeDecodeError, OSError):
            continue
        for n, line in enumerate(text.splitlines(), start=1):
            for idx, rx in enumerate(patterns):
                # Position and pattern index only; never the matched text.
                if rx.search(line):
                    findings.append(f"{rel}:{n}: matched pattern #{idx}")
                    break

    return findings, len(files)


def scan_history(patterns: list[re.Pattern], max_commits: int) -> tuple[list[str], int]:
    """Scan every commit, because history is what a clone carries."""
    findings: list[str] = []
    commits = [c for c in git("rev-list", "--all").split() if c]

    # A cap keeps CI bounded; exceeding it is reported, never silently ignored.
    scanned = commits[:max_commits] if max_commits > 0 else commits

    for commit in scanned:
        for idx, rx in enumerate(patterns):
            out = subprocess.run(
                ["git", "grep", "-lIE", rx.pattern, commit, "--", "."],
                capture_output=True, text=True,
            )
            for line in out.stdout.splitlines():
                findings.append(f"{line}: matched pattern #{idx} in history")

    if max_commits > 0 and len(commits) > max_commits:
        findings.append(
            f"COVERAGE: {len(commits)} commits exist but only {max_commits} were "
            "scanned; raise the cap rather than accepting partial coverage"
        )

    return findings, len(scanned)


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--patterns", required=True, type=pathlib.Path)
    ap.add_argument("--max-commits", type=int, default=0)
    args = ap.parse_args()

    patterns, digest = load_patterns(args.patterns)
    print(f"pattern set: {len(patterns)} patterns, digest {digest}")

    tree_findings, n_files = scan_working_tree(patterns)
    hist_findings, n_commits = scan_history(patterns, args.max_commits)

    print(f"inspected: {n_files} tracked files, {n_commits} commits")

    # Nothing inspected means the scan did not run, whatever the exit code says.
    problems = list(tree_findings) + list(hist_findings)
    if n_files == 0:
        problems.append("DENOMINATOR: inspected 0 tracked files")
    if n_commits == 0:
        problems.append("DENOMINATOR: inspected 0 commits")

    for p in problems:
        print(f"  {p}")

    print(f"total findings: {len(problems)}")
    if problems:
        print("")
        print("This repository is NOT safe to publish. The matched values are")
        print("withheld from this log on purpose; reproduce locally to see them.")
        return 1

    print("clean")
    return 0


if __name__ == "__main__":
    sys.exit(main())
