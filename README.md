<p align="center"><img src="docs/mark.svg" width="88" alt=""></p>
<h1 align="center">Agentskit</h1>
<p align="center"><strong>Build agents in Rust. Give them tools. Pick up where they left off.</strong></p>
<p align="center">
  <a href="docs/README.md">Guide</a> ·
  <a href="examples/README.md">Examples</a> ·
  <a href="docs/features.md">Features</a> ·
  <a href="docs/events.md">Events</a> ·
  <a href="docs/sessions.md">Session recovery</a> ·
  <a href="CONTRIBUTING.md">Contributing</a>
</p>

Agentskit runs inside your application. Define a tool as an async Rust function,
give it to an agent, and let the engine manage the conversation. Start in memory,
save sessions to SQLite, or bring your own durable host.

**The framework is experimental and available from Git.** Start with
[the Rust API](crates/agentskit/README.md) or [add the Git dependency](docs/embedding.md).
The [0.1 release](#bounded-execution) on crates.io provides only the step runner.

## Try it without an API key

A customer needs two tires. The agent checks inventory and answers. Then the
client loses the reply and retries. How many times did the tool run?

```sh
git clone https://github.com/everruns/agentskit.git
cd agentskit
cargo run --locked -p example-bike-shop
```

```text
Model: simulated
Customer: Do you have two 700x32 tires in stock?
Shop: Yes. We have 3 in stock.
Stock lookups: 1 (0 more on retry)
```

Only the model is scripted. The [example](examples/bike-shop/src/main.rs)
runs the tool, drops the session handle and resubmits the same request key.
[Walk through the code or switch to a live model](docs/quickstart.md).

## Choose a model

Start with `cargo run -p example-providers` for a simulated answer. With
`LLAMA_API_KEY` set, run `cargo run -p example-providers -- meta` for
Muse Ember 1.1. [OpenAI, Anthropic and OpenRouter](examples/providers/)
use the same application. Live requests can incur charges.

| Explore offline | Command |
| --- | --- |
| Check a plugin, discover an MCP server and inspect sandbox tools | `cargo run -p example-extensions` |
| Decode stored events and project a trace | `cargo run -p example-events` |
| Browse the Rust API in your browser | `cargo doc --locked -p agentskit --no-deps --open` |

## Inside an application

```rust,ignore
let agent = Agent::builder()
    .instructions("Check stock before answering. Never reserve items.")
    .model(model()?)
    .tool(stock())
    .build()?;

let engine = Engine::new();
let session = engine.create(agent);
let turn = session.send_and_wait("Do you have two 700x32 tires?").await?;
```

| I want to… | Start here |
| --- | --- |
| Add Agentskit to an application | [Cargo setup and first turn](docs/embedding.md) |
| Expose a function safely | [Tools and permissions](docs/tools.md) |
| Resume after a restart | [Session storage and recovery](docs/sessions.md) |
| Implement a durable host like [agentd](https://github.com/everruns/agentd) | [Execution contract](knowledge/execution.md) · [Hosting interface](crates/agentskit/src/hosting/mod.rs) |
| Qualify live providers | [Models, credentials and scheduled checks](crates/llm-tests/) |
| Explore more patterns | [Example paths](examples/README.md) · [Full catalog](crates/agentskit/examples/README.md) |

## Repository layout

Run Cargo from the repository root. The default package is [agentskit](crates/agentskit).
All libraries share [one workspace](Cargo.toml) and lockfile.

| Directory | What lives here |
| --- | --- |
| [crates/](crates/) | Public API, core, contracts, model drivers and supporting libraries |
| [examples/](examples/) | Small applications with their own manifests |
| [tests/](tests/) | External consumer, [conformance checks](tests/conformance/README.md) and shared fixtures |
| [docs/](docs/) | Guides for application developers |
| [knowledge/](knowledge/) | Design decisions, source history and verification |
| [skills/](skills/agentskit/SKILL.md) | Instructions for coding agents embedding Agentskit |

## Bounded execution

The [runner](crates/runner) has no dependencies. Existing applications can
stay on `agentskit = "0.1"` for the Rust 1.88 step runner. In the Git framework,
`run_with_budget` is re-exported at the root and its error is called
`BudgetError`. The framework uses `RunError` for agent execution.

A step may continue, produce an output, or return an error. The runner calls
at most the specified number of steps and never retries a failed step.

```rust
use agentskit::run_with_budget;
use std::{convert::Infallible, num::NonZeroUsize, ops::ControlFlow};

let mut state = 0;
let output = run_with_budget(NonZeroUsize::new(4).unwrap(), |_| {
    state += 1;
    Ok::<_, Infallible>(if state == 3 {
        ControlFlow::Break(state)
    } else {
        ControlFlow::Continue(())
    })
});
assert_eq!(output, Ok(3));
```

A step budget does not guarantee a time limit, durable recovery, or exactly-once
external effects. The caller retains responsibility for those boundaries.

## Development

Run `just check` from the repository root. See [Contributing](CONTRIBUTING.md)
for the direct commit workflow and [Knowledge](knowledge/index.md) for
the extraction boundary, execution contract and verification strategy.

## License

[MIT](LICENSE). Agentskit is derived from [Everruns](https://github.com/everruns/everruns).
See [source history and attribution](knowledge/boundary.md#follow-the-source-history).
