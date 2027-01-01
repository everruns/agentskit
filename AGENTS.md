# Agentskit

Start at [knowledge/index.md](knowledge/index.md). Read the relevant decision and
the closest instructions before editing. Keep the bounded runner independent of
the framework. Put libraries directly under `crates/` and application examples
under `examples/`. Run Cargo at the repository root. Use the pinned toolchain for development.

- Use conventional commits. Separate mechanical imports, semantic changes and
  consumer changes. Preserve authorship, upstream provenance and MIT notices.
- No pull requests for now. Use the direct workflow in [CONTRIBUTING.md](CONTRIBUTING.md).
- Run focused checks while iterating and `just check` before shipping. Keep tests
  deterministic and provider calls opt-in. Never commit secrets or live payloads.
- Update the owning knowledge page, index and log when a design contract changes.
  Document application behavior in the README and runnable examples.
- Treat persisted events, IDs, command tags and tool names as compatibility
  surfaces. Never change them as a side effect of renaming a crate.
