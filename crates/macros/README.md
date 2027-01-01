# agentskit-macros

> Procedural-macro implementation for typed Agentskit framework tools.

`agentskit-macros` implements the tool attribute that generates argument JSON
Schema and an async function adapter.

Run `just macros` for accepted signatures and expected compiler diagnostics. See the [aliased consumer](../../tests/consumer/src/lib.rs) for dependency renaming. Applications depend on `agentskit` and
use the default-enabled `agentskit::tool` re-export.

## Quick Example

```rust
use agentskit::{Agent, Model};

#[agentskit::tool]
/// Add two integers.
async fn add(left: i64, right: i64) -> Result<i64, String> {
    Ok(left + right)
}

let agent = Agent::builder()
    .instructions("Use the tool for arithmetic.")
    .model(Model::simulated("Ready."))
    .tool(add())
    .build()?;
# Ok::<(), agentskit::BuildError>(())
```

## What It Provides

- The implementation behind `#[agentskit::tool]`
- Typed argument schema generation
- Async function and result adaptation
- Compile-time validation for unsupported signatures
