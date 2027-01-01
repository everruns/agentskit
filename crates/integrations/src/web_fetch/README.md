# Web fetch

Module [`agentskit_integrations::web_fetch`](mod.rs) · Cargo feature `web-fetch`

> Policy-routed web fetching for Agentskit agents.

`agentskit-integrations` adapts FetchKit's schema, extraction,
download, signing, and SSRF controls to Agentskit capability and egress
contracts.

## Quick Example

```rust
use agentskit_contracts::runtime::capabilities::Capability;
use agentskit_integrations::web_fetch::WebFetchCapability;

assert_eq!(WebFetchCapability::new(None).id(), "web_fetch");
```

## What It Provides

- FetchKit-backed `web_fetch` tool and delegated schema
- DNS-pinned SSRF and host egress-policy integration
- Optional session-file downloads
- Cancellation-safe, bounded response handling and request signing

## Related guides

- [Give an agent web access](https://everruns.com/docs/how-to/give-an-agent-web-access/)

## Check the adapter

Run this from the Agentskit repository root. It builds the adapter without making a service request.

```sh
cargo check --locked -p agentskit-integrations --no-default-features --features web-fetch
```
