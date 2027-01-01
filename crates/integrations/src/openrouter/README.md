# OpenRouter

Module [`agentskit_integrations::openrouter`](mod.rs) · Cargo feature `openrouter`

> OpenRouter workspace policy, model scouting, and server tools for Everruns.

`agentskit-integrations` owns the OpenRouter-specific
workspace metadata, compatibility checks, and bounded model-scout probes that
were formerly compiled into the execution kernel. It also owns the opt-in
provider-executed server-tool capability and its routing-config adapter.

## Quick Example

```rust
use agentskit_contracts::runtime::capabilities::Capability;
use agentskit_integrations::openrouter::OpenRouterWorkspaceCapability;

assert_eq!(OpenRouterWorkspaceCapability.id(), "openrouter_workspace");
```

## What It Provides

- OpenRouter key/workspace policy inspection
- Local routing compatibility reports
- Bounded model/provider probe and ranking tools
- High-risk, explicit OpenRouter server-tool routing (`web_search`, `web_fetch`)
- Credential redaction and explicit operator-apply semantics

## Related guides

- [Framework models and providers](https://everruns.com/docs/framework/models-and-providers/)

## Check the adapter

Run this from the Agentskit repository root. It builds the adapter without making a service request.

```sh
cargo check --locked -p agentskit-integrations --no-default-features --features openrouter
```
