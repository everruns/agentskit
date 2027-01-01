"""Index Cargo examples and compile all declared targets with their required features."""

import argparse
import json
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[1]
INDEX = ROOT / "docs/examples.md"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write", action="store_true", help="refresh the Markdown catalog")
    parser.add_argument("--check", action="store_true", help="type-check crate examples")
    args = parser.parse_args()
    metadata = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--locked", "--no-deps", "--format-version", "1"], cwd=ROOT
    ))
    lines = [
        "# Cargo example catalog", "",
        "Start with the [standalone applications](../examples/README.md) for offline runs.",
        "These lower-level targets may require keys, arguments, external services or local files.",
        "Read the linked source before running a command. Live requests can incur charges.", "",
        "Commands below compile a single target without running it. Replace `check` with `run`",
        "and append `--` followed by any required arguments to execute it. For batch targets,",
        "also select a vendor feature such as `anthropic` and set `BATCH_PROVIDER`.", "",
        "Refresh this page with `python3 verifiers/examples.py --write`.",
    ]
    for package in sorted(metadata["packages"], key=lambda p: p["name"]):
        targets = [t for t in package["targets"] if "example" in t["kind"]]
        if not targets:
            continue
        name = package["name"]
        lines.extend(["", f"## {name}", "", "| Source | Compile |", "| --- | --- |"])
        features = set()
        for target in sorted(targets, key=lambda t: t["name"]):
            path = Path(target["src_path"]).relative_to(ROOT)
            required = target.get("required-features", [])
            features.update(required)
            flags = " --features " + ",".join(required) if required else ""
            example = target["name"]
            lines.append(f"| [{example}](../{path}) | `cargo check -p {name}{flags} --example {example}` |")
        if args.check:
            cmd = ["cargo", "check", "--locked", "-p", name, "--examples"]
            if features:
                cmd.extend(["--features", ",".join(sorted(features))])
            subprocess.run(cmd, cwd=ROOT, check=True)
    content = "\n".join(lines) + "\n"
    if args.write:
        INDEX.write_text(content)
    elif INDEX.read_text() != content:
        raise SystemExit("Example inventory changed. Run python3 verifiers/examples.py --write")


if __name__ == "__main__":
    main()
