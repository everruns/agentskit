---
name: agentskit
description: Embed Agentskit in a Rust application, add typed tools, and verify session recovery with a simulated model.
---

# Build an application with Agentskit

1. Check the application's Rust toolchain. The framework uses Rust 1.100.0.
   Follow [Cargo setup](../../docs/embedding.md) for the Git dependency.
   Version 0.1 on crates.io contains only the bounded runner.
2. Start with [hello](../../examples/hello/src/main.rs). Keep the engine alive
   across requests. Check the turn result after waiting.
3. For a typed tool, follow [bike shop](../../examples/bike-shop/src/main.rs).
   Derive authorization from the host and validate all model-supplied arguments.
4. For retries, store the session ID and request key before sending. Exercise
   the same request twice and verify the tool count. Check external side effects
   separately. See [session recovery](../../docs/sessions.md).
5. From the Agentskit checkout run `cargo test --locked -p framework-consumer`
   and `cargo run --locked -p example-bike-shop`. For another application,
   run its own tests. Leave live provider calls opt-in.
