# TypeSafe Integration

[Adapter](mod.rs) · [Setup](README.md) · [Workspace features](../../../../docs/features.md)

Platform registration, UI and seeded agents described here refer to Everruns.
Agentskit supplies library code. Live tests are opt-in and can incur charges.

The [client](client/) implements the vendor protocol. Hosts compose the decision service explicitly.

## Split

- [`src/client`](client/) owns the HTTP
  endpoint, the three question types, the typed answers, retries, and the
  credential-safe error contract.
- The [client](client/) implements the vendor protocol. Hosts compose the decision service explicitly. `TypeSafeAI` is
the `typesafe` decision driver (owning `jev-*` model ids) that the platform
registers with its decision router. See
[`knowledge/operations/decisions-service.md`](https://github.com/everruns/everruns/blob/2020d7c72f74f2f840bbd439698efb80e70b3484/knowledge/operations/decisions-service.md).

## Tests

- [Facade tests](../../../agentskit/tests/typesafe_framework.rs) — the tool through the Framework facade; hosted and
  embedded adapters share one tool protocol.
- [Registration tests](../../tests/typesafe_plugin_registration.rs) — inventory registration and deployment gating.

The client's own coverage — wire shape, retries, terminal statuses, credential
safety, pre-flight validation, and the real-API smoke tests behind the
`integration` feature — lives in
[`tests/client.rs`](../../tests/typesafe_client.rs).
