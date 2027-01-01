# Inspect an agent before it runs

```sh
cargo run --locked -p example-extensions
```

Requires Python 3 and this repository's fixtures. No API keys are needed.
[The example](src/main.rs) loads the triage agent package with its bundled
skill, asks a simulated decision service for a probability and builds a
second agent with a local plugin, a read-only memory directory and web search.

The inspection starts the [local MCP fixture](../../crates/agentskit/tests/fixtures/mcp_stdio_server.py)
and checks for its echo tool, file reads and web search. The final step lists
E2B tools without allocating a sandbox. It never sends a search query or
executes a skill script. Review plugin and MCP code before loading other sources.
