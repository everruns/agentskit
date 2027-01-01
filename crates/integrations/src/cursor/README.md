# Cursor

Module [`agentskit_integrations::cursor`](mod.rs) · Cargo feature `cursor`

> Cursor Cloud Agents integration for Everruns.

`agentskit-integrations` lets Agentskit agents launch and manage
[Cursor](https://cursor.com) Background / Cloud Agents through Cursor's public
REST API. Agents can delegate coding work to Cursor's cloud agents and track
their progress, authenticated with a user-supplied Cursor API key.

## Quick Example

```rust
use agentskit_contracts::runtime::capabilities::Capability;
use agentskit_integrations::cursor::CursorCapability;

let capability = CursorCapability;

assert_eq!(capability.id(), "cursor");
```

## What It Provides

- Launch and manage Cursor Background / Cloud Agents over the public REST API
- Bring-your-own Cursor API key via the user connection provider
- Inventory-based Everruns integration registration

## Related guides

- [Cursor integration](https://everruns.com/docs/integrations/cursor/)
- [Everruns documentation](https://everruns.com/docs)

## Check the adapter

Run this from the Agentskit repository root. It builds the adapter without making a service request.

```sh
cargo check --locked -p agentskit-integrations --no-default-features --features cursor
```
