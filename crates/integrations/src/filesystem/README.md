# Session filesystem

Module [`agentskit_integrations::filesystem`](mod.rs) · Cargo feature `filesystem`

> Session filesystem tools for Agentskit agents.

`agentskit-integrations` implements the `session_file_system`
capability over the neutral session-filesystem contract. It provides
read, write, edit, list, grep, delete, and stat tools while retaining path and
mount policy enforcement supplied by the host.

## Quick Example

```rust
use agentskit_contracts::runtime::capabilities::Capability;
use agentskit_integrations::filesystem::FileSystemCapability;

assert_eq!(FileSystemCapability.id(), "session_file_system");
```

## What It Provides

- Session-scoped filesystem tool implementations
- Traversal-safe path and mount adaptation
- Hash-gated text edits and bounded single-file or ordered multi-file reads/searches
- Model-visible path narration and binary image handling

## Related guides

- [Framework workspace security](https://everruns.com/docs/framework/workspaces-and-environments/)

## Check the adapter

Run this from the Agentskit repository root. It builds the adapter without making a service request.

```sh
cargo check --locked -p agentskit-integrations --no-default-features --features filesystem
```
