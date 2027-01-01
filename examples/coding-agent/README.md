# Code navigation

List the LSP tools a coding agent can use in a sandbox. This only inspects tool definitions and starts no servers.

From the repository root run

```sh
cargo run --locked -p example-coding-agent
```

The output includes `lsp_definition` and `lsp_references`. Invoking them also requires an appropriate language server. [Read the source](src/main.rs).
