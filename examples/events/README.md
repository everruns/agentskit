# Read a stored turn

```sh
cargo run --locked -p example-events
cargo test --locked -p example-events
```

[The program](src/main.rs) runs a simulated turn, reads stored events from
the beginning of the session, decodes their canonical envelopes and checks
that the public event names and positions match. It prints only positions,
names and a step count. The test compares the [JSON Schema](../../docs/event.schema.json)
with the runtime vocabulary and payload definitions. Run `just event-schema` to regenerate it. See the [event guide](../../docs/events.md)
for live deltas and replay rules.
