# Example applications

Run these applications from the repository root. Each directory has a manifest,
a README and a `src/main.rs`. Extensions and the schema test use repository fixtures. To use a self-contained example outside the workspace, replace its
local paths with [Git dependencies](../docs/embedding.md) and remove the
workspace lint inheritance.

| Application | What to look for | Command |
| --- | --- | --- |
| [Hello](hello/) | First turn with a simulated model | `cargo run -p example-hello` |
| [Providers](providers/) | Simulated answer or opt-in Meta, OpenRouter, OpenAI and Anthropic | `cargo run -p example-providers` |
| [Extensions](extensions/) | Local MCP, plugin, memory, sandbox tools and decisions. Requires Python 3 | `cargo run -p example-extensions` |
| [Events](events/) | Decode the canonical envelope and project a trace | `cargo run -p example-events` |
| [Bike shop](bike-shop/) | Typed stock lookup and keyed retry | `cargo run -p example-bike-shop` |
| [Custom host](custom-host/) | Resume a session on a second engine | `cargo run -p example-custom-host` |
| [Coding agent](coding-agent/) | Inspect sandbox code navigation tools | `cargo run -p example-coding-agent` |
| [Tools](tools/) | Live clock tool and event stream | `cargo run -p example-tools` |
| [Sessions](sessions/) | Reopen SQLite state and page through history | `cargo run -p example-sessions` |

Tools and Sessions require `OPENAI_API_KEY` and may incur charges. Bike shop
also has an [optional live mode](../docs/quickstart.md). See the
[complete Cargo target list](../docs/examples.md) for advanced examples.
