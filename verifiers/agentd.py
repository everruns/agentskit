"""Run the pinned standalone daemon against this workspace without editing its checkout."""

import argparse
import json
from pathlib import Path
import re
import subprocess
from tempfile import TemporaryDirectory
import tomllib

from boundary import ROOT, RUNTIME, WORKSPACE, lock_packages, require

DAEMON = "d217c93cc71abf7a686c0f1c86cabd535d3e7c51970318360b6bc6cbdba677af"
BASE = "2020d7c72f74f2f840bbd439698efb80e70b3484"


def identities(packages):
    return sorted(
        (p["name"], p["version"], p.get("source", ""), p.get("checksum", ""))
        for p in packages
    )


def redirect(directory):
    manifest = directory / "Cargo.toml"
    text = manifest.read_text()
    deps = tomllib.loads(text)["workspace"]["dependencies"]
    targets = {}
    for member in tomllib.loads((WORKSPACE / "Cargo.toml").read_text())["workspace"]["members"]:
        path = WORKSPACE / member
        package = tomllib.loads((path / "Cargo.toml").read_text())["package"]["name"]
        if package in RUNTIME:
            targets[package] = path
    for package in RUNTIME - {"agentskit-macros", "agentskit-runner"}:
        key = "everruns" if package == "agentskit" else package.replace("agentskit-", "everruns-")
        require(deps[key].get("rev") == BASE, f"Unexpected baseline for {key}")
        # Keep consumer feature flags and source imports exactly as shipped.
        pattern = rf'^{re.escape(key)} = \{{ git = "https://github.com/everruns/everruns", rev = "{BASE}"'
        entry = f'{key} = {{ package = "{package}", path = {json.dumps(str(targets[package]))}'
        text, count = re.subn(pattern, lambda _: entry, text, flags=re.MULTILINE)
        require(count == 1, f"Could not redirect {key}")
    manifest.write_text(text)


def verify(directory):
    lock = directory / "Cargo.lock"
    old = tomllib.loads(lock.read_text())["package"]
    redirect(directory)
    subprocess.run(["cargo", "tree", "--all-features", "-e", "normal,build,dev"],
                   cwd=directory, stdout=subprocess.DEVNULL, check=True)
    new = lock_packages(lock)
    local = [p for p in new if p["name"] in RUNTIME]
    require(len(local) == len(RUNTIME) and {p["name"] for p in local} == RUNTIME,
            "Expected all runtime packages exactly once")
    require(all("source" not in p for p in local), "Non-local framework dependency")
    original = identities(p for p in old if not p["name"].startswith("everruns"))
    require(original == identities(p for p in new if p not in local),
            "A third-party package or checksum changed")
    print(f"Verified {len(local)} Agentskit libraries and {len(original)} unchanged identities", flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("checkout", type=Path)
    parser.add_argument("--graph-only", action="store_true")
    args = parser.parse_args()
    with TemporaryDirectory(prefix="agentskit-agentd-") as tmp:
        directory = Path(tmp)
        with subprocess.Popen(["git", "-C", args.checkout, "archive", DAEMON],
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
