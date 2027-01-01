# Browserless

Module [`agentskit_integrations::browserless`](mod.rs) · Cargo feature `browserless`

> Cloud browser automation for Agentskit agents.

`agentskit-integrations` gives agents a headless cloud browser through
the [Browserless](https://www.browserless.io) REST API and CDP (Chrome DevTools
Protocol) WebSocket sessions. Agents can capture screenshots, read the DOM, scrape
structured data, and drive multi-step browser flows.

## Quick Example

```rust
use agentskit_contracts::runtime::capabilities::Capability;
use agentskit_integrations::browserless::BrowserlessCapability;

let capability = BrowserlessCapability;

assert_eq!(capability.id(), "browserless");
```

## What It Provides

- Screenshots and DOM reads of remote pages
- Structured scraping of page content
- Multi-step browser automation over CDP WebSocket sessions
- Bring-your-own Browserless API key via the user connection provider
- Inventory-based Everruns integration registration

## Related guides

- [Browserless integration](https://everruns.com/docs/capabilities/browserless/)
- [Give an agent web access](https://everruns.com/docs/how-to/give-an-agent-web-access/)
- [Everruns documentation](https://everruns.com/docs)

## Check the adapter

Run this from the Agentskit repository root. It builds the adapter without making a service request.

```sh
cargo check --locked -p agentskit-integrations --no-default-features --features browserless
```
