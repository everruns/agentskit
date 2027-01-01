---
type: Playbook
title: Verification strategy
description: Which checks support each claim and what still needs separate testing.
tags: [testing, release]
---

# Verification strategy

| Surface | Evidence |
| --- | --- |
| Runner | Runner tests, README doctest, Clippy and package verification |
| Public API docs | Rustdoc link checks across the workspace and facade doctests |
| Examples | [Cargo inventory](../docs/examples.md), application builds and offline runs. Live providers require separate credentials |
| Events | [Stored turn](../examples/events/src/main.rs), payloads and names checked against the [schema](../docs/event.schema.json) and trace projection |
| Live routes | [Scheduled qualification](../crates/llm-tests/README.md) uses dedicated credentials on main. A missing required route fails the run. Offline CI exercises the launcher without keys |
| Default framework | [Consumer](../tests/consumer/src/lib.rs) using a dependency alias, typed tool, simulated model, resume and keyed retry |
| Core | Native library tests exercise the actor, command state machine and replay. Agent package tests cover templates, archive safety and disk round trips |
| Application API | Library, native host and facade tests, including sessions, provider extension and tool authoring |
| Dependency boundary | [Manifest, lockfile and feature checks](../verifiers/boundary.py) including foreign paths and reverse dependencies |
| Standalone daemon | [Consumer verifier](../verifiers/agentd.py) checks third-party identities, type-checks all daemon features and runs local and remote hosting conformance |

For runtime changes run the daemon verifier against the pinned Git object.
The temporary source substitution keeps all daemon features and the original
lockfile as the control. The local and remote scenarios cover authority,
lease expiry, waiting and retained builds against a single-node shard.

Run replicated failover, mixed-version upgrades and protocol fixtures separately
before changing durable formats or adopting the candidate in production.
Network providers, production throughput and Wasm deployment need independent
evidence. Never infer those properties from simulated turns or a type check.
