# Contributing

Install rustup, just and Python 3.11 or later. Run `just` to list recipes.
Run `just check` from the repository root before sharing a commit.

## Direct changes

Start from current main. Keep commits focused and explain why behavior changes.
Use a `verify/<topic>` branch to run CI on the candidate without a pull request.
Fast-forward main only after that exact commit passes. If main advanced, integrate
the changes and verify again. Never force-push main. Check main after pushing.

## Releases

The publish workflow is limited to the original bounded runner tag `v0.1.0`. All workspace packages are
currently source-only. Before a registry release, review package identities,
versions, dependency order and the supported compiler for each crate.
Keep registry credentials out of this repository.

## Framework checks

Use Rust 1.100.0 with a native C/C++ toolchain, pkg-config and Git. Framework
commands run from the repository root. Use `cargo test --locked -p framework-consumer`
for the small offline application. Use `cargo test --locked -p agentskit
--test facade` for the public API. Run `just boundary` at the root whenever
changing features or dependencies.

For daemon-facing changes, run `just agentd /path/to/agentd`. The checkout
must contain the [pinned revision](verifiers/agentd.py). The verifier exports
the committed tree to a temporary directory, replaces dependency sources there,
checks the graph and runs the host qualification suite. It may download registry
dependencies. No Everruns checkout is required. The check uses the daemon's
existing package aliases so a separate daemon migration can rename imports.
