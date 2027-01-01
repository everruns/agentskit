# Agentskit guide

Start with the [bike shop](quickstart.md). Then [embed the framework](embedding.md),
[write a tool](tools.md) and [choose a storage model](sessions.md).

## Pick a task

- [Run Muse Ember, OpenAI or Anthropic](../examples/providers/) with one provider argument.
- [Find a capability or integration](features.md) and check which services the host must supply.
- [Render or replay events](events.md) and inspect the [JSON Schema](event.schema.json).
- [Browse every example target](examples.md) with its Cargo features and source.
- [Run the checks](../CONTRIBUTING.md) and see what each one proves.

## Where does the work happen?

| Component | Responsibility | Source |
| --- | --- | --- |
| Agent | Instructions, model selection and available tools | [Framework](../crates/agentskit/README.md) |
| Engine | Creates sessions and connects their handles to a host | [Engine](../crates/agentskit/src/engine.rs) |
| Core | Decides the next action from session state and events | [Turn driver](../crates/core/src/host/session_actor/turn.rs) |
| Host | Commits writes, guards leases and controls access to services | [Host interface](../crates/agentskit/src/hosting/mod.rs) |

A desktop app can keep the engine and local data together. A service accepting
requests on several machines needs a shared authority for admissions and
writes. Read the [host contract](../knowledge/execution.md) before implementing one.

For a deeper tour, browse the [examples](../examples/README.md) or generate the
API reference locally with `cargo doc --locked -p agentskit --no-deps --open`. Add the same features as your application
to see their conditional APIs.
