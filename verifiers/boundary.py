"""Check every workspace edge and the actual default application graph."""

import json
from pathlib import Path
import subprocess
import tomllib

ROOT = Path(__file__).resolve().parents[1]
WORKSPACE = ROOT
RUNTIME = {
    "agentskit-" + name
    for name in (
        "runner", "contracts", "core", "macros", "llmsim", "drivers",
        "integrations", "capabilities", "coding", "cli-contract",
    )
}
RUNTIME.add("agentskit")
DEFAULT = RUNTIME - {
    "agentskit-drivers", "agentskit-coding", "agentskit-cli-contract",
    "agentskit-capabilities",
}


def require(ok, message):
    if not ok:
        raise SystemExit(message)


def lock_packages(path):
    packages = tomllib.loads(path.read_text())["package"]
    for package in packages:
        name = package["name"]
        source = package.get("source", "")
        require(not name.startswith("everruns") and "github.com/everruns/everruns" not in source,
                f"{path} contains upstream dependency {name}")
        require(not source.startswith("git+"), f"Unexpected Git dependency {name}")
    return packages


def cargo(*args):
    return subprocess.check_output(["cargo", *args], cwd=WORKSPACE, text=True)


def check():
    metadata = json.loads(cargo("metadata", "--locked", "--format-version=1", "--no-deps"))
    packages = {p["name"]: p for p in metadata["packages"]}
    expected = RUNTIME | {"agentskit-test-support", "agentskit-llm-tests", "framework-consumer"}
    expected.update("example-" + d.name for d in (ROOT / "examples").iterdir()
                    if (d / "Cargo.toml").is_file())
    require(not packages["agentskit-runner"]["dependencies"], "Runner must stay dependency-free")
    require(packages.keys() == expected, f"Review workspace changes: {packages.keys() ^ expected}")
    for name, package in packages.items():
        if name in RUNTIME:
            directory = ROOT / "crates" / name.removeprefix("agentskit-")
            require(Path(package["manifest_path"]).parent == directory, f"Unexpected layout: {name}")
        require(package["publish"] == [], f"Unexpected publish target: {name}")
        for dep in package["dependencies"]:
            target = dep["name"]
            if dep.get("path"):
                path = Path(dep["path"]).resolve()
                require(target in packages and path.is_relative_to(WORKSPACE)
                        and path == Path(packages[target]["manifest_path"]).parent,
                        f"Foreign path dependency: {name} -> {target}")
            if dep["kind"] == "dev":
                continue
            if name in RUNTIME:
                require(target not in {"agentskit-test-support", "agentskit-llm-tests"}, f"Test dependency in {name}")
            if target in RUNTIME and name in {"agentskit-core", "agentskit-contracts"}:
                require(name == "agentskit-core" and target == "agentskit-contracts",
                        f"Reverse dependency: {name} -> {target}")

    for lock in [WORKSPACE / "Cargo.lock", *WORKSPACE.glob("crates/**/Cargo.lock")]:
        seen = set()
        for p in lock_packages(lock):
            if p["name"] == "agentskit" or p["name"].startswith("agentskit-"):
                require("source" not in p and p["name"] in expected and p["name"] not in seen,
                        f"Duplicated or foreign package in {lock}: {p['name']}")
                seen.add(p["name"])

    tree = cargo("tree", "--locked", "-p", "framework-consumer", "-e", "normal,build",
                 "--prefix", "none", "--format", "{p}|{f}")
    active = set()
    for entry in tree.splitlines():
        identity, features = entry.removesuffix(" (*)").split("|")
        name = identity.split()[0]
        if name in packages:
            active.add(name)
        if name == "agentskit-integrations":
            require(features == "filesystem", f"Default integrations changed: {features}")
        if name == "agentskit-core":
            forbidden = {"direct-egress", "process", "host-shell", "mcp", "otel"}
            require(not forbidden.intersection(features.split(",")), "Unexpected host features")
    require(active == DEFAULT | {"framework-consumer"}, f"Review default graph: {sorted(active)}")
    print("Verified independent runner, workspace edges and default application graph")


if __name__ == "__main__":
    check()
