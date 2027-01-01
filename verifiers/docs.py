"""Check local guide links and execute the README's offline example."""

from pathlib import Path
import re
import subprocess

root = Path(__file__).resolve().parents[1]
readme = (root / "README.md").read_text()
pages = subprocess.check_output(
    ["git", "ls-files", "-z", "*README.md", "docs/*.md", "*SPEC.md", "skills/*/SKILL.md",
     "CONTRIBUTING.md", "knowledge/*.md", "AGENTS.md"], cwd=root, text=True
)
for relative in filter(None, pages.split("\0")):
    page = root / relative
    for link in re.findall(r'\]\(([^)]+)\)|(?:href|src)="([^"]+)"', page.read_text()):
        path = "".join(link).split("#")[0]
        for prefix in ("blob", "tree"):
            base = f"https://github.com/everruns/agentskit/{prefix}/main/"
            if path.startswith(base):
                path = str(root / path.removeprefix(base))
        if path and "://" not in path and not (page.parent / path).exists():
            raise SystemExit(f"{page}: broken link {path}")

output = subprocess.check_output(
    ["cargo", "run", "--locked", "-p", "example-bike-shop"], cwd=root, text=True
)
if f"```text\n{output}```" not in readme:
    raise SystemExit(f"README transcript differs from bike-shop output:\n{output}")
