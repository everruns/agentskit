#!/usr/bin/env python3
"""Validate the repository's Open Knowledge Format (OKF) v0.2 bundle."""

from __future__ import annotations

import argparse
from datetime import date
import json
import pathlib
import re
import sys

DATE_HEADING = re.compile(r"^## \d{4}-\d{2}-\d{2}\s*$")
LINK = re.compile(r"\[[^\]]*\]\(([^)]+)\)")
EXTERNAL = re.compile(r"\A(?:[a-z][a-z0-9+.-]*:|//|#)")
CODE = re.compile(r"^```.*?^```|``.*?``|`[^`\n]*`", re.DOTALL | re.MULTILINE)
FENCED_CODE = re.compile(r"^```.*?^```", re.DOTALL | re.MULTILINE)


def strip_code(text: str) -> str:
    return CODE.sub(lambda match: "\n" * match.group(0).count("\n"), text)


def split_frontmatter(text: str) -> tuple[str | None, str]:
    if not text.startswith("---\n"):
        return None, text
    end = text.find("\n---\n", 3)
    if end == -1:
        raise ValueError("unterminated frontmatter block")
    return text[4:end], text[end + 5 :]


def parse_frontmatter(frontmatter: str) -> dict[str, object]:
    """Parse the scalar, scalar-list, and one-level-map subset used here."""
    data: dict[str, object] = {}
    key: str | None = None
    for lineno, raw in enumerate(frontmatter.splitlines(), start=2):
        line = raw.rstrip()
        if not line or line.lstrip().startswith("#"):
            continue
        if line.startswith("  "):
            if key is None:
                raise ValueError(f"line {lineno}: indented entry without a key")
            item = line.strip()
            if item.startswith("- "):
                existing = data.get(key)
                items = existing if isinstance(existing, list) else []
                data[key] = items + [item[2:].strip()]
            elif ":" in item:
                nested = data.get(key)
                if not isinstance(nested, dict):
                    nested = {}
                    data[key] = nested
                subkey, _, value = item.partition(":")
                nested[subkey.strip()] = value.strip()
            else:
                raise ValueError(f"line {lineno}: unparseable entry {item!r}")
            continue
        if ":" not in line:
            raise ValueError(f"line {lineno}: unparseable key line {line!r}")
        key, _, value = line.partition(":")
        key = key.strip()
        data[key] = value.strip()
    return data


def scalar_value(value: object) -> str | None:
    if not isinstance(value, str) or not value:
        return None
    if len(value) >= 2 and value[0] == value[-1] and value[0] in "\"'":
        if value[0] == "'":
            return value[1:-1].replace("''", "'")
        return json.loads(value)
    return value


def check_links(path: pathlib.Path, rel: str, errors: list[str]) -> None:
    _, body = split_frontmatter(path.read_text())
    for target in LINK.findall(strip_code(body)):
        if EXTERNAL.match(target):
            continue
        resolved = target.split("#", 1)[0]
        if resolved and not (path.parent / resolved).exists():
            errors.append(f"{rel}: link target does not exist: {target}")


def check_concept(path: pathlib.Path, rel: str, errors: list[str]) -> None:
    frontmatter, _ = split_frontmatter(path.read_text())
    if frontmatter is None:
        errors.append(f"{rel}: missing YAML frontmatter block")
        return
    metadata = parse_frontmatter(frontmatter)
    for field in ("type", "title", "description"):
        value = scalar_value(metadata.get(field))
        if not value or not value.strip() or value.strip() in ("|", ">", "[]", "{}", "null", "~"):
            errors.append(f"{rel}: frontmatter must contain a non-empty '{field}'")
    if "summary" in metadata:
        errors.append(f"{rel}: 'summary' is not an OKF field; use 'description'")


def check_index(path: pathlib.Path, rel: str, is_root: bool, errors: list[str]) -> None:
    frontmatter, body = split_frontmatter(path.read_text())
    metadata = parse_frontmatter(frontmatter) if frontmatter is not None else {}
    if not is_root and frontmatter is not None:
        errors.append(f"{rel}: domain indexes must omit frontmatter")
    allowed = {"okf_version"} if is_root else set()
    extra = sorted(set(metadata) - allowed)
    if extra:
        errors.append(f"{rel}: index.md has forbidden frontmatter keys: {extra}")
    if is_root and metadata.get("okf_version") not in ('"0.2"', "'0.2'", "0.2"):
        errors.append(f"{rel}: root index must declare okf_version: \"0.2\"")
    expected = {child.name for child in path.parent.iterdir()
                if child.is_dir() or (child.suffix == ".md" and child.name != "index.md")}
    listed = set()
    for line in body.splitlines():
        if not line.strip() or re.match(r"^#{1,6} ", line):
            continue
        match = re.fullmatch(r"[-*] \[[^]]+\]\(([^)]+)\)(?: .*)?", line)
        if not match or len(LINK.findall(line)) != 1:
            errors.append(f"{rel}: expected a single list link per line: {line}")
            continue
        name = match[1].removesuffix("/")
        if name not in expected:
            errors.append(f"{rel}: expected an immediate child, got {name}")
        if name in listed:
            errors.append(f"{rel}: duplicate entry for {name}")
        listed.add(name)
    for missing in sorted(expected - listed):
        errors.append(f"{rel}: missing entry for {missing}")
    if not body.strip():
        errors.append(f"{rel}: index.md body is empty")


def check_log(path: pathlib.Path, rel: str, errors: list[str]) -> None:
    frontmatter, body = split_frontmatter(path.read_text())
    if frontmatter is not None:
        errors.append(f"{rel}: log.md may not carry frontmatter")
    headings = [line for line in FENCED_CODE.sub("", body).splitlines() if line.startswith("## ")]
    if not headings:
        errors.append(f"{rel}: log.md needs a '## YYYY-MM-DD' heading")
    previous = None
    for heading in headings:
        try:
            current = date.fromisoformat(heading[3:].strip())
            if not DATE_HEADING.fullmatch(heading):
                raise ValueError
            if previous is not None and current >= previous:
                errors.append(f"{rel}: group updates by date, newest first")
            previous = current
        except ValueError:
            errors.append(f"{rel}: invalid log heading: {heading!r}")


def check_bundle(root: pathlib.Path) -> tuple[list[str], dict[str, int]]:
    errors: list[str] = []
    counts = {"concepts": 0, "indexes": 0, "logs": 0}
    if not (root / "log.md").is_file():
        errors.append("log.md: bundle update log is missing")
    for directory in [root, *sorted(p for p in root.rglob("*") if p.is_dir())]:
        if not (directory / "index.md").is_file():
            errors.append(f"{directory.relative_to(root)}/index.md: missing index")

    for path in sorted(root.rglob("*.md")):
        rel = path.relative_to(root).as_posix()
        try:
            if path.name == "index.md":
                counts["indexes"] += 1
                check_index(path, rel, path.parent == root, errors)
            elif path.name == "log.md":
                counts["logs"] += 1
                check_log(path, rel, errors)
            else:
                counts["concepts"] += 1
                check_concept(path, rel, errors)
            check_links(path, rel, errors)
        except ValueError as error:
            errors.append(f"{rel}: {error}")
    return errors, counts


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("bundle", nargs="?", default="knowledge", type=pathlib.Path)
    args = parser.parse_args(argv)
    if not args.bundle.is_dir():
        print(f"error: {args.bundle} is not a directory", file=sys.stderr)
        return 2
    errors, counts = check_bundle(args.bundle)
    if errors:
        print(f"{args.bundle}: {len(errors)} OKF conformance error(s)", file=sys.stderr)
        for error in errors:
            print(f"  {error}", file=sys.stderr)
        return 1
    print(
        f"{args.bundle}: OKF v0.2 conformant ({counts['concepts']} concepts, "
        f"{counts['indexes']} index files, {counts['logs']} log files)"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
