#!/usr/bin/env python3
"""Check that relative links in tracked Markdown files resolve.

Vendored skills under .agents/ are excluded: they are third-party files
with known broken links that this project does not own. Inline links,
images and reference definitions are checked; absolute URLs and pure
anchors are skipped. For a target of the form ``file#anchor`` the anchor
is verified against the GitHub-style heading slugs of the target
document.
"""

import re
import subprocess
import sys
from pathlib import Path
from urllib.parse import unquote

INLINE_LINK = re.compile(r"!?\[[^\]]*\]\(([^)]+)\)")
REFERENCE_DEFINITION = re.compile(r"^\s{0,3}\[[^\]]+\]:\s*(.*\S)\s*$")
HEADING = re.compile(r"^\s{0,3}(#{1,6})\s+(.*?)\s*#*\s*$")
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


def strip_title(raw: str) -> str:
    """Remove surrounding angle brackets and an optional link title."""
    target = raw.strip()
    if target.startswith("<"):
        end = target.find(">")
        target = target[1:end] if end != -1 else target[1:]
    else:
        target = target.split()[0] if target else target
    return target


def normalize(raw: str) -> tuple[str, str | None] | None:
    """Split a raw target into (path, anchor); None means skip."""
    target = strip_title(raw)
    if not target or target.startswith(SKIPPED_PREFIXES):
        return None
    anchor: str | None = None
    if "#" in target:
        target, anchor = target.split("#", 1)
        anchor = anchor.split("?", 1)[0] or None
    target = target.split("?", 1)[0]
    if not target:
        return None
    return unquote(target), unquote(anchor) if anchor else None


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
            normalized = normalize(raw)
            if normalized is not None:
                yield normalized


def slugify(text: str) -> str:
    """Approximate GitHub's heading slug algorithm."""
    text = text.strip().lower()
    text = re.sub(r"[^\w\- ]", "", text, flags=re.UNICODE)
    return text.replace(" ", "-")


def heading_slugs(path: Path) -> set[str]:
    slugs: set[str] = set()
    seen: dict[str, int] = {}
    in_fence = False
    for line in path.read_text(encoding="utf-8").splitlines():
        if line.lstrip().startswith(FENCES):
            in_fence = not in_fence
            continue
        if in_fence:
            continue
        match = HEADING.match(line)
        if not match:
            continue
        slug = slugify(match.group(2))
        count = seen.get(slug, 0)
        seen[slug] = count + 1
        slugs.add(slug if count == 0 else f"{slug}-{count}")
    return slugs


def main() -> int:
    root = git_root()
    checked = 0
    missing_links: list[str] = []
    missing_anchors: list[str] = []
    slug_cache: dict[Path, set[str]] = {}
    for rel in tracked_markdown(root):
        if rel.as_posix().startswith(EXCLUDED_DIRS):
            continue
        for target, anchor in targets(root / rel):
            checked += 1
            resolved = (root / rel.parent / target).resolve()
            if not resolved.exists():
                missing_links.append(f"{rel}: {target}")
                continue
            if anchor is None or resolved.suffix.lower() != ".md":
                continue
            if resolved not in slug_cache:
                slug_cache[resolved] = heading_slugs(resolved)
            if anchor not in slug_cache[resolved]:
                missing_anchors.append(f"{rel}: {target}#{anchor}")
    for entry in missing_links:
        print(f"FEHLER: gebrochener relativer Link: {entry}")
    for entry in missing_anchors:
        print(f"FEHLER: gebrochener Anker: {entry}")
    broken = len(missing_links) + len(missing_anchors)
    print(f"Relative-Link-Check: {checked} Links geprueft, {broken} gebrochen.")
    return 1 if broken else 0


if __name__ == "__main__":
    sys.exit(main())
