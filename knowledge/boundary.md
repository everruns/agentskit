---
type: Decision
title: Library ownership
description: The runner and framework have separate distribution contracts.
tags: [architecture]
---

# Library ownership

The [workspace](../Cargo.toml) has one lockfile. Runtime libraries are direct
children of `crates/`. The default member is [agentskit](../crates/agentskit/Cargo.toml).
[Applications](../examples/README.md) and the [consumer](../tests/consumer/Cargo.toml)
exercise it as a dependency. Shared test assets live under `tests/fixtures/`.

The [runner](../crates/runner/Cargo.toml) retains a Rust 1.88 minimum and zero
dependencies. The facade re-exports its function and names its error `BudgetError`
to avoid a collision with the agent's `RunError`. Published 0.1 consumers can
keep the original API. Framework development uses Rust 1.100.0.

Agentskit owns execution semantics. Hosts own credentials, authorization,
persistence and scheduling. No library may depend on the Everruns platform
or a sibling checkout.

## Source and package identity

The framework started from [Everruns 2020d7c7](https://github.com/everruns/everruns/tree/2020d7c72f74f2f840bbd439698efb80e70b3484),
the common dependency revision of standalone agentd at d217c93c. The
[workspace](../Cargo.toml) retains the original MIT notice and
the ten extracted runtime packages plus the bounded runner. The development-only test support and consumer
exercise the same libraries. No runtime package may load a sibling checkout
or embed host documentation discovered outside its own sources.

This baseline retains Boxd, Modal, Cursor and E2B. A later upstream revision
removed those integrations and changed approval semantics. Port changes
individually. Require explicit review of removed provider IDs, capability
availability, command compatibility and tool schemas before changing defaults.

The application package is `agentskit`. The consumer test imports it as `kit`.
The tool attribute resolves the actual dependency name for Rust, Serde and
Schemars. Retain a single package identity for each shared trait, command and
typed ID across the graph. Standalone agentd imports Agentskit directly.
The [consumer check](verification.md#standalone-daemon) changes dependency
sources in a temporary export only. Preserve persisted event names, command
tags, provider IDs and protocol headers across package renames.

## Dependency direction

Contracts own typed values and provider interfaces. Core implements the
turn planner, commands, replay and actor driver over contracts. The framework
owns application values, engine, session and hosting SPI. Drivers and
capability adapters opt into services. The [boundary verifier](../verifiers/boundary.py)
checks the native default graph, including the filesystem integration.
Native default builds must not acquire provider transports, host shell or MCP.

## Follow the source history

The [filtered tip](https://github.com/everruns/agentskit/commit/c37e275601d14741c27e9a847b9ab1ab154d62bf)
contains 2,381 commits from the public monorepo through the pinned revision.
The import retains the runtime crates, earlier crate locations, selected test
fixtures and license. The former
`crates/everruns` facade maps to `crates/agentskit`. Historical snapshots omit
the platform and the monorepo workspace manifest, so use them for attribution.
Build from the independent workspace after extraction.

Filtering changes Git object IDs. Each imported message has an
`Everruns-Commit` trailer containing the original SHA. Look up that SHA in
[Everruns](https://github.com/everruns/everruns) for the complete diff and
interpret historical issue and pull request numbers there.

```sh
git log --follow -- crates/core/src/lib.rs
git blame crates/agentskit/src/lib.rs
git log --grep='^Everruns-Commit: 2020d7c7'
```

Use `git log --first-parent` for the shorter Agentskit integration history.
