# agentskit-test-support

Use this crate as a development dependency for mock tools, failure injection
and in-memory loops. For a simulator inside a production build, depend on
[agentskit-llmsim](../llmsim/) or use `Model::simulated` from the facade.

## Quick Example

```rust
use agentskit_llmsim::LlmSimConfig;
use agentskit_test_support::{InMemoryAgenticLoop, TestMathCapability};

# #[tokio::main]
# async fn main() -> Result<(), Box<dyn std::error::Error>> {
let agent = InMemoryAgenticLoop::builder()
    .with_llm_sim(LlmSimConfig::fixed("2 + 2 = 4"))
    .capability(TestMathCapability)
    .build()
    .await?;

let result = agent.run_turn("What is 2 + 2?").await?;
assert!(result.success);
assert!(result.contains("4"));
# Ok(())
# }
```

## What It Provides

- `InMemoryAgenticLoop`, a complete `input → reason → act` loop over
  host-owned in-memory stores and a canonical in-memory event log, for tests
  and prototypes with no database or network (`sim` + `host` features)
- `InMemoryMessageRetriever` / `InMemoryEventEmitter`, writable deterministic
  fixtures for isolated atom and trait tests; hosted loops instead append once
  to an event log and read through `EventHistory`
- `MockProvider`, `MockToolExecutor`, `EchoToolExecutor`,
  `FailingToolExecutor`, test doubles for the core execution traits
- Fake demo capabilities, `FakeAwsCapability`, `FakeCrmCapability`,
  `FakeFinancialCapability`, `FakeWarehouseCapability`, plus
  `TestMathCapability`, `TestWeatherCapability`, `SampleDataCapability`, and
  `NoopCapability` (`fixtures` feature; never registered by production
  compositions)
- 0.18 compatibility re-exports for simulator types and
  `LlmSimRuntimeExt`; `.llm_sim(...)` remains registration-only and
  `.llm_sim_as_default(...)` explicitly selects the simulator. Their
  implementation and recommended direct import live in `agentskit-llmsim`.
