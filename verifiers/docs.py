"""Check local guide links and execute the README's offline example."""

from pathlib import Path
import re
import subprocess

root = Path(__file__).resolve().parents[1]
readme = (root / "README.md").read_text()
for page in [root / "README.md", *root.glob("docs/*.md"), *root.glob("examples/**/README.md"),
             root / "skills/agentskit/SKILL.md", root / "tests/conformance/README.md",
             root / "crates/agentskit/examples/README.md"]:
    for link in re.findall(r'\]\(([^)]+)\)|(?:href|src)="([^"]+)"', page.read_text()):
        path = "".join(link).split("#")[0]
        if path and "://" not in path and not (page.parent / path).exists():
            raise SystemExit(f"{page}: broken link {path}")

output = subprocess.check_output(
    ["cargo", "run", "--locked", "-p", "example-bike-shop"], cwd=root, text=True
)
if f"```text\n{output}```" not in readme:
    raise SystemExit(f"README transcript differs from bike-shop output:\n{output}")
