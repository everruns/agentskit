# TypeSafe Integration

[Adapter](mod.rs) · [Setup](README.md) · [Workspace features](../../../../docs/features.md)

Platform registration, UI and seeded agents described here refer to Everruns.
Agentskit supplies library code. Live tests are opt-in and can incur charges.

The [client](client/) implements the vendor protocol. Hosts compose the decision service explicitly.

## Boundaries

- The [client](client/) owns the HTTP endpoint, typed responses, retry policy and credential-safe errors.
- The [capability](capability.rs) exposes the [tool protocol](evaluate.rs) to an agent.
- The [framework adapter](framework.rs) attaches the tool. The [decision driver](decisions.rs) serves direct judgments.

## Capability

`jev` contributes one tool, `jev_decision`. The agent supplies the
content and its own typed questions; the tool returns every answer with its
distribution. Score answers additionally carry `normalized`, `level`, and
`label` so the calling code can threshold without re-deriving the level count.

Bounds enforced at the tool boundary, before the network: at most 20 questions,
32 KiB of state, 2000 characters of instructions per question, 20
options/levels per question.

The content being judged is passed as request *state*, never as instructions,
and the tool description and system-prompt addition both say the content is data
to be inspected rather than obeyed.

Credentials resolve from the user's `typesafe` connection first, then the
`TYPESAFE_API_KEY` session secret — the same contract as `brave_search`. The
Framework adapter (`TypeSafeAI::new`) instead keeps an application-owned
credential inside the client, where it never reaches capability config or
metadata.

## Connection

The `typesafe` connector stores an API key. Validation asks the smallest real
question the API accepts — one noul over a two-word state — because there is no
dedicated auth probe; `401`/`403` means the key is invalid, `429` means it is
valid but throttled.

## Tests

- [Facade tests](../../../agentskit/tests/typesafe_framework.rs) — the tool through the Framework facade; hosted and
  embedded adapters share one tool protocol.
- [Registration tests](../../tests/typesafe_plugin_registration.rs) — inventory registration and deployment gating.

The client's own coverage — wire shape, retries, terminal statuses, credential
safety, pre-flight validation, and the real-API smoke tests behind the
`typesafe-live-tests` feature — lives in
[`tests/typesafe_client.rs`](../../tests/typesafe_client.rs).
