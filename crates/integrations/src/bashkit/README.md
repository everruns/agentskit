# Bashkit shell

Module [`agentskit_integrations::bashkit`](mod.rs) · Cargo feature `bashkit`

> Sandboxed Bash execution for Agentskit agents.

`agentskit-integrations` adapts the standalone Bashkit interpreter to
Agentskit session filesystems, cancellation, progress, narration, and egress
policy. Network-capable shell builtins remain an explicit capability
configuration opt-in.

## Quick Example

```rust
use agentskit_contracts::runtime::capabilities::Capability;
use agentskit_integrations::bashkit::BashkitShellCapability;

assert_eq!(BashkitShellCapability.id(), "bashkit_shell");
```

## What It Provides

- Sandboxed `bash` tool backed by Bashkit
- Live session-filesystem and indexed-search adapters
- Cooperative cancellation, progress, and output sanitization
- Egress-routed HTTP and user-hook dispatch

## Related guides

- [Framework capability integrations](https://everruns.com/docs/framework/capability-integrations/)

## Check the adapter

Run this from the Agentskit repository root. It builds the adapter without making a service request.

```sh
cargo check --locked -p agentskit-integrations --no-default-features --features bashkit
```
