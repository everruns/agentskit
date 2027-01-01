"""Run only explicit live requests. Never forward raw process output to CI."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import time
from urllib.request import Request, urlopen

PROVIDERS = {
    "meta": ("MODEL_API_KEY", "muse-ember-1.1"),
    "openrouter": ("OPENROUTER_API_KEY", "meta/muse-ember-1.1"),
    "openai": ("OPENAI_API_KEY", "gpt-6-luna"),
    "anthropic": ("ANTHROPIC_API_KEY", "claude-sonnet-5-6"),
    "gemini": ("GEMINI_API_KEY", "gemini-3.8-flash"),
}
DAILY = ["meta", "openrouter", "openai", "anthropic"]
TOKEN_BUDGET = 50_000
FAILURES = {"quota", "credential", "rate-limit", "assertion", "tool-failure", "transport", "bad-request", "not-found", "unsupported", "provider-or-runtime", "timeout"}


def scenarios(provider, full):
    cases = ["stream", "tool"]
    if provider in DAILY:
        cases.insert(0, "example")
    if provider in ("openai", "openrouter"):
        cases.append("structured")
    if full and provider == "openai":
        cases.extend(["reasoning", "mcp", "extensions", "recovery", "memory", "subagent"])
    return cases


def credential(key, doppler):
    if not doppler:
        return os.getenv(key, "").strip()
    token = os.getenv("DOPPLER_TOKEN")
    if not token:
        return ""
    request = Request("https://api.doppler.com/v3/configs/config/secret?name=" + key,
                      headers={"Authorization": "Bearer " + token})
    try:
        with urlopen(request, timeout=15) as response:
            return json.load(response)["value"]["computed"].strip()
    except (OSError, ValueError, KeyError, TypeError, AttributeError):
        return ""


def execute(provider, model, case, env):
    directory = Path(os.getenv("CARGO_TARGET_DIR", "target")) / "debug"
    example = case == "example"
    command = ([directory / "example-providers", provider, model] if example else
               [directory / "agentskit-llm-tests", provider, model, case])
    try:
        result = subprocess.run(command, env=env, capture_output=True, timeout=120,
                                stdin=subprocess.DEVNULL, text=True, errors="replace")
    except subprocess.TimeoutExpired:
        return "timeout", "-"
    if example:
        if result.returncode:
            return "example-error", "-"
        return ("pass" if result.stdout.strip().lower().rstrip(".") == "paris"
                else "assertion"), "-"
    tokens = [int(line[7:]) for line in result.stdout.splitlines()
              if line.startswith("tokens ") and line[7:].isascii() and line[7:].isdigit()]
    status = "pass" if result.returncode == 0 else "provider-or-runtime"
    for line in result.stdout.splitlines():
        if line.startswith("failure ") and line[8:] in FAILURES:
            status = line[8:]
    return status, sum(tokens) if tokens else "-"


def report(line):
    print(line, flush=True)
    if os.getenv("GITHUB_STEP_SUMMARY"):
        with open(os.environ["GITHUB_STEP_SUMMARY"], "a") as output:
            print(line, file=output)


def qualify(provider, full, doppler):
    name, model = PROVIDERS[provider]
    key = credential(name, doppler)
    if not key:
        report(f"| {provider} | {model} | setup | missing credential | - | - |")
        return False
    env = {k: os.environ[k] for k in ("PATH", "HTTPS_PROXY", "NO_PROXY", "SSL_CERT_FILE") if k in os.environ}
    env[name] = key
    passed = True
    used = 0
    for case in scenarios(provider, full):
        start = time.monotonic()
        status, tokens = execute(provider, model, case, env)
        duration = time.monotonic() - start
        report(f"| {provider} | {model} | {case} | {status} | {duration:.1f} | {tokens} |")
        passed &= status == "pass"
        if isinstance(tokens, int):
            used += tokens
        if used > TOKEN_BUDGET:
            report(f"| {provider} | {model} | budget | reported token limit exceeded | - | {used} |")
            return False
        if status in ("quota", "credential", "rate-limit", "timeout"):
            break
    return passed


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("provider", choices=["all", *PROVIDERS])
    parser.add_argument("--full", action="store_true")
    parser.add_argument("--doppler", action="store_true")
    parser.add_argument("--matrix", action="store_true", help="Print job names without using keys")
    args = parser.parse_args()
    providers = list(PROVIDERS) if args.full else DAILY
    if args.provider != "all":
        providers = [args.provider]
    if args.matrix:
        print(json.dumps(providers))
    else:
        report("| Provider | Model | Scenario | Result | Seconds | Reported tokens |")
        report("|---|---|---|---|---:|---:|")
        results = [qualify(p, args.full, args.doppler) for p in providers]
        raise SystemExit(0 if all(results) else 1)
