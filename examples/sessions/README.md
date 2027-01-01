# Session history

Store a conversation locally, attach a new engine and read history. Set `OPENAI_API_KEY` first. Live requests can incur charges.

From the repository root run

```sh
cargo run --locked -p example-sessions
```

Each invocation creates a conversation and reopens it on a second engine. Append `-- target/my-history` to choose where SQLite stores conversation data. [Read the source](src/main.rs).
