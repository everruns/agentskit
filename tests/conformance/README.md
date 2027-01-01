# Host conformance

Run these from the repository root.

| Check | Command |
| --- | --- |
| Driver fixtures, memory, MCP and recovery | `just adapters` |
| Public engine and host behavior | `cargo test --locked -p agentskit --test host` |
| Aliased dependency, tool execution and receipt reuse | `cargo test --locked -p framework-consumer` |
| Standalone daemon against the local libraries | `just agentd /path/to/agentd` |

The [daemon verifier](../../verifiers/agentd.py) exports a pinned revision,
checks third-party dependency identities, type-checks all daemon features
and runs its local and remote hosting tests. The source checkout stays
untouched. See the [verification limits](../../knowledge/verification.md).
