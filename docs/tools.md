# Give an agent a tool

With the [framework dependency](embedding.md), describe the function in a
doc comment and use typed arguments. Register the generated tool with
`.tool(stock())` on the agent builder.

```rust
/// Return the quantity available for an exact tire size, such as 700x32.
#[agentskit::tool]
async fn stock(size: String) -> Result<usize, String> {
    match size.as_str() {
        "700x32" => Ok(3),
        "700x28" => Ok(0),
        _ => Err("Unknown size. Check the tire sidewall.".into()),
    }
}
```

The model sees a name, description and argument schema. It can still request
an unknown size. Returning zero would tell the customer a known item sold
out. An error lets the agent ask for a correction.

## Discover tools before sending a prompt

Run `cargo run -p example-extensions`. The [inspection example](../examples/extensions/src/main.rs)
checks the tool names an agent actually sees, including one from a Python MCP
server. A tool appearing in the inventory does not prove a remote service will
authorize a call.

## Before connecting inventory

- Use authenticated application state to choose a store. Treat model arguments
  as untrusted input. Check access and validate the size before making a query.
- Return only the fields needed for the answer. Tool responses can reach a
  model and persist in history. Keep credentials and raw service errors private.
- Separate stock checks from reservations. For a reservation, require the
  appropriate approval and use a stable operation ID at the inventory service.
  After a timeout, query that ID before retrying a write.

Compare the [instrumented lookup](../examples/bike-shop/src/main.rs)
with the [scripted consumer test](../tests/consumer/src/lib.rs).
The latter checks the argument value inside the tool and counts executions.
