# agentskit-llmsim

> Deterministic, offline LLM simulation for Agentskit agents and runtimes.

`agentskit-llmsim` provides the production-safe simulator driver used by the
Agentskit framework for fixed, echo, sequence, and scripted responses. It runs
in process without credentials or network access and preserves deterministic
tool calls, injected failures, latency controls, and request capture.

The [bike shop](../../examples/bike-shop/) scripts a tool call and verifies retry behavior. The simulator builds on the
provider contracts in `agentskit-contracts`, and optionally pairs with
`agentskit-core/host` for runtime-builder integration.

## Quick start

```rust
use agentskit_llmsim::{LlmSimConfig, LlmSimDriver};

let driver = LlmSimDriver::new(LlmSimConfig::fixed("Hello from the simulator."));
```

Framework applications can keep the shorter facade API:

```rust
use agentskit::Model;

let model = Model::simulated("Hello from the simulator.");
```

## What It Provides

- Fixed, echo, lorem, sequence, and scripted multi-turn responses
- Deterministic text, tool-call, mixed, error, and stalled-stream turns
- Latency, metadata, reasoning-effort, and provider-message controls
- Named load-test scenarios selected by a `[[llmsim:<name>]]` marker in the
  user message (or an `llmsim-scenario-<name>` model id), stateless across
  concurrent sessions
- Driver registry helpers for product and embedded runtimes
- Optional `host` feature with registration-only `.llm_sim(...)` and explicit
  `.llm_sim_as_default(...)` runtime-builder integration
