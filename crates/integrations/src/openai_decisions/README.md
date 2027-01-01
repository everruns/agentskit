# OpenAI Decisions

Module [`agentskit_integrations::openai_decisions`](mod.rs) · Cargo feature `openai-decisions`

Ask typed questions through OpenAI's [Decisions API](https://developers.openai.com/api/docs/guides/decisions).
For application code, see [direct_decisions](../../../agentskit/examples/direct_decisions.rs).
To exercise the decision shape without sending content, run `cargo run -p example-extensions`.

## Check the adapter

Run this from the Agentskit repository root. It builds the adapter without making a service request.

```sh
cargo check --locked -p agentskit-integrations --no-default-features --features openai-decisions
```
