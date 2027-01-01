# Daytona

Module [`agentskit_integrations::daytona`](mod.rs) · Cargo feature `daytona`

> Daytona cloud sandboxes for Agentskit agents.

`agentskit-integrations` adds cloud-based sandboxed code execution backed
by the [Daytona](https://www.daytona.io) REST API. Agents can create sandboxes,
run commands with streamed output, and read or write files inside an isolated
environment, managed per session and authenticated with a user-supplied Daytona
API key.

## Quick Example

```rust
use agentskit_contracts::runtime::capabilities::Capability;
use agentskit_integrations::daytona::DaytonaCapability;

let capability = DaytonaCapability;

assert_eq!(capability.id(), "daytona");
```

## What It Provides

- Per-session Daytona sandbox lifecycle (create, reuse, dispose)
- In-sandbox command execution with streamed output
- File read/write tools inside the sandbox
- Bring-your-own Daytona API key via the user connection provider
- Inventory-based Everruns integration registration

## Configuration

The Daytona API key is resolved from the user's `daytona` connection; there is
no platform-owned or environment-variable fallback. Configure the connection
before invoking sandbox tools.

## Related guides

- [Daytona integration](https://everruns.com/docs/capabilities/daytona/)
- [Daytona sandboxes capability](https://everruns.com/docs/capabilities/daytona/)
- [Everruns documentation](https://everruns.com/docs)

## Check the adapter

Run this from the Agentskit repository root. It builds the adapter without making a service request.

```sh
cargo check --locked -p agentskit-integrations --no-default-features --features daytona
```
