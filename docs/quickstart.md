# One question, one lookup

Install rustup, Git, pkg-config and a native C/C++ toolchain. The repository
pins Rust 1.100.0. The first build downloads dependencies. The default demo
makes no model calls and needs no database setup.

From the repository root, run

```sh
cargo run --locked -p example-bike-shop
```

Read [bike shop source](../examples/bike-shop/src/main.rs) in three passes.

1. **Follow the call.** The script requests `stock` with size `700x32`. The
   Rust function increments a counter and returns three. The next simulated
   turn supplies a fixed sentence.
2. **Lose the reply.** The example saves the session ID, drops the handles
   and resumes on the same engine. The client sends the original request key.
3. **Check the counter.** The repeated request returns the previous answer.
   The assertion fails if the tool runs again.

Try changing the scripted size to `700x28`. The tool returns zero, yet the
sentence stays the same. A script tests orchestration. To test whether a
model reasons correctly about a tool result, run the live variant.

## Try the same prompt on different providers

For a one-turn model comparison, start with the [provider application](../examples/providers/).
Its simulated mode requires no credentials. The `meta` route uses Muse Ember 1.1.

## Switch the bike shop to OpenAI

Set `OPENAI_API_KEY` in your environment. From the same directory run

```sh
cargo run --locked -p example-bike-shop --features openai -- --live
```

This sends the question and tool results to OpenAI and may incur charges.
The feature builds the transport. The flag after `--` selects it at runtime.
If your account lacks access to the configured model, change the model ID in
`model()`. A reply without a stock check fails the example.

Next, [use Agentskit in your own crate](embedding.md).
