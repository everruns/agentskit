# Embed the framework

Use Rust 1.100.0 and create an application with `cargo new my-agent`.
Replace its empty dependencies section with the following. Commit the generated
lockfile to keep your application on the revision you tested.

```toml
[dependencies]
agentskit = { git = "https://github.com/everruns/agentskit.git", features = ["openai"] }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

For local development alongside this checkout, replace the `git` field with `path = "../agentskit/crates/agentskit"`.

Put this in `src/main.rs`.

```rust
use agentskit::{Agent, Engine, OpenAI};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let agent = Agent::builder()
        .instructions("Explain the answer in one sentence.")
        .provider(OpenAI::from_env()?)
        .model("gpt-6.2-sol")
        .build()?;
    let engine = Engine::new();
    let session = engine.create(agent);
    let turn = session.send_and_wait("What makes a request idempotent?").await?;
    if !turn.success {
        return Err(turn.error.unwrap_or_default().into());
    }
    println!("{}", turn.response);
    Ok(())
}
```

To switch providers, use the [provider feature and constructor](../examples/providers/src/main.rs) together.

Set `OPENAI_API_KEY` and run `cargo run`. The provider may charge for this
request. The first `?` on the send handles submission or waiting errors.
Inspect `turn.success` separately because a completed turn can report a failure.

Keep the engine alive across requests. Store the session ID alongside the
authenticated user's conversation record. Check access before resuming it.
For an offline application test, see the [consumer fixture](../tests/consumer/src/lib.rs).
