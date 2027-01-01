# Clock tool

Register an async tool and observe turn events. Set `OPENAI_API_KEY` first. Live requests can incur charges.

From the repository root run

```sh
cargo run --locked -p example-tools
```

The output includes the reply, tool count and event names. Event order and wording can vary by model. [Read the source](src/main.rs).
