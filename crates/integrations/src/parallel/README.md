# Parallel search

Module [`agentskit_integrations::parallel`](mod.rs) · Cargo feature `parallel`

> Parallel web search and fetch for Agentskit agents.

`agentskit-integrations` contributes [Parallel](https://parallel.ai)'s
hosted MCP server so agents get provider-owned `web_search` and `web_fetch`
tools, free by default, with an optional Parallel API-key connection for
authenticated usage.

## Quick Example

```rust
use agentskit_contracts::runtime::capabilities::Capability;
use agentskit_integrations::parallel::ParallelCapability;

let capability = ParallelCapability;

assert_eq!(capability.id(), "parallel_search");
```

## What It Provides

- `parallel_search` capability contributing the hosted Parallel MCP server
  (`mcp_parallel__web_search`, `mcp_parallel__web_fetch`)
- Optional user-scoped Parallel API-key connection with bearer auth and an
  OAuth-compatible endpoint mode
- Inventory-based Everruns integration registration

## Related guides

- [Parallel integration](https://everruns.com/docs/integrations/parallel/)
- [Give an agent web access](https://everruns.com/docs/how-to/give-an-agent-web-access/)
- [Everruns documentation](https://everruns.com/docs)

## Check the adapter

Run this from the Agentskit repository root. It builds the adapter without making a service request.

```sh
cargo check --locked -p agentskit-integrations --no-default-features --features parallel
```
