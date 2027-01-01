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
dependencies. No Everruns checkout is required. To run the same check as CI
without a local clone, use `python3 verifiers/agentd.py --fetch`. Add
`--graph-only` for a quick dependency comparison. See the
[consumer update procedure](knowledge/verification.md) when changing pins.

## Documentation and examples

- `just reference` builds Rustdoc for every library, checks links and runs the
  facade doctests. Use `cargo doc -p agentskit --no-deps --open` for local browsing.
- `just catalog` checks [the target index](docs/examples.md) and compiles every
  crate example with the union of required features for that package. Regenerate
  the index with `python3 verifiers/examples.py --write` after adding a target.
- `just guides` checks local documentation links and the bike shop transcript,
  builds the application examples and runs the starter programs.
- `just adapters` runs offline provider, session and memory tests, checks the
  event schema, exercises a local MCP subprocess and runs the provider demo
  in simulated mode. Python 3 must be on the path.

For an optional live smoke test use [one provider route](examples/providers/).
A build or simulated turn cannot establish model availability or vendor behavior.
