# One question, four provider configurations

[The application](src/main.rs) asks for the capital of France. With no
arguments it returns a fixed simulated answer. No API key is needed.

```sh
cargo run --locked -p example-providers
```

## Make a live request

Use a credential from your chosen provider. Set it in the process environment
and run **one** command from the repository root. Live calls can incur charges.

| Route | Environment variable | Command |
| --- | --- | --- |
| Meta Muse Ember 1.1 | `LLAMA_API_KEY` | `cargo run -p example-providers -- meta` |
| Ember via OpenRouter | `OPENROUTER_API_KEY` | `cargo run -p example-providers -- openrouter` |
| OpenAI | `OPENAI_API_KEY` | `cargo run -p example-providers -- openai` |
| Anthropic | `ANTHROPIC_API_KEY` | `cargo run -p example-providers -- anthropic` |

The respective defaults are `muse-ember-1.1`, `meta/muse-ember-1.1`,
`gpt-6-luna` and `claude-sonnet-5-6`. Model availability depends on the
account. Supply your exact model ID as the second argument to override it.

```sh
cargo run -p example-providers -- anthropic "$ANTHROPIC_MODEL"
```

Set `ANTHROPIC_MODEL` before using this command. A missing credential or a
failed turn returns a nonzero status. The application never silently switches
to another provider. Keep only the Cargo features you need in your own app.
