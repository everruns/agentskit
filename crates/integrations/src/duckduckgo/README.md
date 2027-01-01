# DuckDuckGo

Module [`agentskit_integrations::duckduckgo`](mod.rs) · Cargo feature `duckduckgo`

> DuckDuckGo Instant Answer search for Agentskit agents.

`agentskit-integrations` adds a small, no-key capability that lets
agents pull quick facts, abstracts, definitions, and related topics from the
DuckDuckGo Instant Answer API. It registers a single stateless
`duckduckgo_instant_answer` tool, a low-friction way to give an agent quick
fact lookups without configuring any credentials. This is an instant-answer
lookup, not a full web/SERP search: an empty result does not mean no matching
web pages exist.

## Quick Example

```rust
use agentskit_contracts::runtime::capabilities::Capability;
use agentskit_integrations::duckduckgo::DuckDuckGoCapability;

let capability = DuckDuckGoCapability;

assert_eq!(capability.id(), "duckduckgo");
assert_eq!(capability.tools().len(), 1);
```

## What It Provides

- `duckduckgo_instant_answer` tool registration
- No API-key setup
- Stateless instant-answer lookup for agents (not full web/SERP search)
- Inventory-based Everruns integration registration

## Related guides

- [DuckDuckGo integration](https://everruns.com/docs/integrations/duckduckgo/)
- [Give an agent web access](https://everruns.com/docs/how-to/give-an-agent-web-access/)
- [Everruns documentation](https://everruns.com/docs)

## Check the adapter

Run this from the Agentskit repository root. It builds the adapter without making a service request.

```sh
cargo check --locked -p agentskit-integrations --no-default-features --features duckduckgo
```
