#!/usr/bin/env python3
"""Check that relative links in tracked Markdown files resolve.

Vendored skills under .agents/ are excluded: they are third-party files
with known broken links that this project does not own. Inline links,
images and reference definitions are checked; absolute URLs and pure
anchors are skipped.
"""

import re
import subprocess
import sys
from pathlib import Path

INLINE_LINK = re.compile(r"!?\[[^\]]*\]\(([^)]+)\)")
REFERENCE_DEFINITION = re.compile(r"^\s{0,3}\[[^\]]+\]:\s*(\S+)")
SKIPPED_PREFIXES = ("http://", "https://", "mailto:", "tel:", "#")
EXCLUDED_DIRS = (".agents/",)
FENCES = ("```", "~~~")


def git_root() -> Path:
    result = subprocess.run(
        ["git", "rev-parse", "--show-toplevel"],
        capture_output=True,
        text=True,
        check=True,
    )
    return Path(result.stdout.strip())


def tracked_markdown(root: Path) -> list[Path]:
    result = subprocess.run(
        ["git", "-C", str(root), "ls-files", "-z", "--", "*.md"],
        capture_output=True,
        check=True,
    )
    names = result.stdout.decode("utf-8").split("\0")
    return [Path(name) for name in names if name]


def normalize(raw: str) -> str | None:
    target = raw.strip()
    if target.startswith("<") and target.endswith(">"):
        target = target[1:-1]
    target = target.split()[0] if target else target
    if not target or target.startswith(SKIPPED_PREFIXES):
        return None
    target = target.split("#", 1)[0].split("?", 1)[0]
    return target or None


def targets(path: Path):
    in_fence = False
    for line in path.read_text(encoding="utf-8").splitlines():
        if line.lstrip().startswith(FENCES):
            in_fence = not in_fence
            continue
        if in_fence:
            continue
        match = REFERENCE_DEFINITION.match(line)
        found = [match.group(1)] if match else INLINE_LINK.findall(line)
        for raw in found:
            target = normalize(raw)
            if target is not None:
                yield target


def main() -> int:
    root = git_root()
    checked = 0
    missing: list[str] = []
    for rel in tracked_markdown(root):
        if rel.as_posix().startswith(EXCLUDED_DIRS):
            continue
        for target in targets(root / rel):
            checked += 1
            if not (root / rel.parent / target).resolve().exists():
                missing.append(f"{rel}: {target}")
    for entry in missing:
        print(f"FEHLER: gebrochener relativer Link: {entry}")
    print(
        f"Relative-Link-Check: {checked} Links geprueft, "
        f"{len(missing)} gebrochen."
    )
    return 1 if missing else 0


if __name__ == "__main__":
    sys.exit(main())
