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
| Sandboxes and search | `just sandbox` runs offline [Daytona](../crates/integrations/src/daytona/README.md) lifecycle and migration fixtures, network policy checks, and Brave and DuckDuckGo tests |
| Standalone daemon | [Consumer verifier](../verifiers/agentd.py) checks third-party identities, type-checks all daemon features and runs local and remote hosting conformance |

## Standalone daemon

Every main and verification push tests a pinned [agentd](https://github.com/everruns/agentd)
commit. CI fetches the exact Git object into a temporary bare repository.
Run `just agentd ../agentd` against a clone containing that commit or
`python3 verifiers/agentd.py --fetch` to reproduce CI from scratch.
The temporary source substitution keeps all daemon features and the original
lockfile as the control. The local and remote scenarios cover authority,
lease expiry, waiting and retained builds against a single-node shard.

To advance the consumer, first land a green daemon commit that pins a
released or committed Agentskit revision. Update `DAEMON` in the
[verifier](../verifiers/agentd.py) to its full object ID. Run the full
check. All eleven framework packages must resolve locally exactly once.
Review changes to external versions, sources or checksums in the daemon
before updating the pin. Never regenerate its lockfile to hide drift.

Run replicated failover, mixed-version upgrades and protocol fixtures separately
before changing durable formats or adopting the candidate in production.
Network providers, production throughput and Wasm deployment need independent
evidence. Never infer those properties from simulated turns or a type check.
