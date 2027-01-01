# Example applications

Run these applications from the repository root. Each directory has a manifest,
a README and a `src/main.rs`. To use one outside the workspace, replace its
local paths with [Git dependencies](../docs/embedding.md) and remove the
workspace lint inheritance.

| Application | What to look for | Command |
| --- | --- | --- |
| [Hello](hello/) | First turn with a simulated model | `cargo run -p example-hello` |
| [Bike shop](bike-shop/) | Typed stock lookup and keyed retry | `cargo run -p example-bike-shop` |
| [Custom host](custom-host/) | Resume a session on a second engine | `cargo run -p example-custom-host` |
| [Coding agent](coding-agent/) | Inspect sandbox code navigation tools | `cargo run -p example-coding-agent` |
| [Tools](tools/) | Live clock tool and event stream | `cargo run -p example-tools` |
| [Sessions](sessions/) | Reopen SQLite state and page through history | `cargo run -p example-sessions` |

Tools and Sessions require `OPENAI_API_KEY` and may incur charges. Bike shop
also has an [optional live mode](../docs/quickstart.md). See the
[crate catalog](../crates/agentskit/examples/README.md) for advanced examples.
