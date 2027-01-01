"""Run the pinned standalone daemon against this workspace without editing its checkout."""

import argparse
import json
from pathlib import Path
import re
import subprocess
from tempfile import TemporaryDirectory
import tomllib

from boundary import ROOT, RUNTIME, WORKSPACE, lock_packages, require

DAEMON = "18f26e671844fdd9453468222c54d4d023c3a4ce14b3f1c73d5899b982ac9ad4"
FRAMEWORK = "https://github.com/everruns/agentskit"


def identities(packages):
    return sorted(
        (p["name"], p["version"], p.get("source", ""), p.get("checksum", ""))
        for p in packages
    )


def redirect(directory, old):
    manifest = directory / "Cargo.toml"
    text = manifest.read_text()
    deps = tomllib.loads(text)["workspace"]["dependencies"]
    revision = deps["agentskit-core"]["rev"]
    require(re.fullmatch("[0-9a-f]{40}", revision), "Expected a full framework revision")
    source = f"git+{FRAMEWORK}?rev={revision}#{revision}"
    pinned = [p for p in old if p["name"] in RUNTIME]
    require(sorted(p["name"] for p in pinned) == sorted(RUNTIME)
            and all(p.get("source") == source for p in pinned),
            "Expected exactly one pinned copy of each framework package")
    targets = {}
    for member in tomllib.loads((WORKSPACE / "Cargo.toml").read_text())["workspace"]["members"]:
        path = WORKSPACE / member
        package = tomllib.loads((path / "Cargo.toml").read_text())["package"]["name"]
        if package in RUNTIME:
            targets[package] = path
    for package in RUNTIME - {"agentskit-macros", "agentskit-runner"}:
        # Replace only the source. Preserve the daemon's feature selection.
        prefix = f'{package} = {{ git = "{FRAMEWORK}", rev = "{revision}"'
        entry = f'{package} = {{ path = {json.dumps(str(targets[package]))}'
        text, count = re.subn("^" + re.escape(prefix), lambda _: entry, text, flags=re.MULTILINE)
        require(count == 1, f"Could not redirect {package}")
    manifest.write_text(text)


def verify(directory):
    lock = directory / "Cargo.lock"
    old = tomllib.loads(lock.read_text())["package"]
    redirect(directory, old)
    subprocess.run(["cargo", "tree", "--all-features", "-e", "normal,build,dev"],
                   cwd=directory, stdout=subprocess.DEVNULL, check=True)
    new = lock_packages(lock)
    local = [p for p in new if p["name"] in RUNTIME]
    require(len(local) == len(RUNTIME) and {p["name"] for p in local} == RUNTIME,
            "Expected all runtime packages exactly once")
    require(all("source" not in p for p in local), "Non-local framework dependency")
    original = identities(p for p in old if p["name"] not in RUNTIME)
    require(original == identities(p for p in new if p not in local),
            "A third-party package or checksum changed")
    print(f"Verified {len(local)} Agentskit libraries and {len(original)} unchanged identities", flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    location = parser.add_mutually_exclusive_group(required=True)
    location.add_argument("checkout", type=Path, nargs="?")
    location.add_argument("--fetch", action="store_true", help="fetch only the pinned agentd commit")
    parser.add_argument("--graph-only", action="store_true")
    args = parser.parse_args()
    with TemporaryDirectory(prefix="agentskit-agentd-") as tmp:
        directory = Path(tmp) / "source"
        directory.mkdir()
        checkout = args.checkout
        if args.fetch:
            checkout = Path(tmp) / "agentd.git"
            subprocess.run(["git", "init", "--bare", "--object-format=sha256", checkout], check=True)
            subprocess.run(["git", "-C", checkout, "fetch", "--no-tags", "--depth=1",
                            "https://github.com/everruns/agentd.git", DAEMON], check=True)
        with subprocess.Popen(["git", "-C", checkout, "archive", DAEMON],
                              stdout=subprocess.PIPE) as archive:
            subprocess.run(["tar", "-x", "-C", directory], stdin=archive.stdout, check=True)
            require(archive.wait() == 0, "Could not export pinned agentd revision")
        verify(directory)
        if args.graph_only:
            return
        target = ROOT / "target" / "agentd"
        for command in (["check", "--all-features", "--lib", "--bins", "--tests"],
                        ["test", "--test", "hosting_conformance"]):
            subprocess.run(["cargo", *command, "--locked", "--target-dir", target],
                           cwd=directory, check=True)


if __name__ == "__main__":
    main()
