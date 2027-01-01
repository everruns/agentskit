# Consume session events

Use the [offline example](../examples/events/) to inspect a complete turn.
The [JSON Schema](event.schema.json) checks the common canonical envelope
and selects the payload definition using the event type. The [Rust contract](../crates/contracts/src/runtime/events/mod.rs)
defines each payload. Enable `runtime` on `agentskit-contracts` for direct
access to `agentskit_contracts::runtime::events::{Event, EventData, VALID_EVENT_TYPES}`.

## Live output or stored history?

| Goal | Read | Ordering |
| --- | --- | --- |
| Render text as it arrives | Subscribe with `session.events()` before sending | Receive order, including ephemeral deltas |
| Recover after a disconnect | `session.events_after(last_sequence)` | Durable positions within one session |
| Build a trace | `Trace::project(&events)` | One complete, contiguous stored prefix starting at 1 |

`SessionEventKind` is non-exhaustive. Handle `Other` and keep a wildcard arm.
`is_terminal()` applies to the current turn. A session can accept more turns.
For streaming text, append deltas and honor replacements. A completed message
already includes the completed text. Appending it again duplicates the reply.

## Canonical envelope

| Field | Meaning |
| --- | --- |
| `id`, `session_id` | Opaque event and session identifiers |
| `type` | Dot-separated event name such as `turn.started` |
| `ts` | RFC 3339 timestamp |
| `context` | Optional correlation fields inside a required object, including turn, input message, execution, trace and span IDs |
| `data` | Payload selected by `type` |
| `sequence` | Optional signed integer. Live-only deltas lack a durable position |
| `tags`, `metadata` | Optional string list and application metadata |

Store the session ID and cursor together. Advance the cursor after processing
a durable event. Deduplicate a replay by event ID if delivery can repeat.
Never use timestamps to infer a total order across sessions.

## Choose what crosses a boundary

Prefer `event.kind`, `event.data()` or `event.as_json()` for application views.
They expose a reviewed projection. Even projected text can be sensitive.
Restrict `canonical_json()` to authorized consumers. It can include prompts,
arguments and full tool outputs. The redundant accumulated prefix on streaming
deltas is omitted at ingest.

## Validate a payload

For a `turn.started` record, the `data` object requires `turn_id` and
`input_message_id`. A `tool.started` record requires `tool_call` instead.
Changing just the type of a valid turn start will fail validation. Validate
the complete envelope against the Draft 2020-12 schema so the discriminator
is available. Extension fields are allowed. A string ID can still fail the
stricter domain checks in Rust.

The schema describes this revision. A strict consumer rejects unknown event
names. Rust keeps unknown names and malformed known payloads as
`EventData::Unsupported`. Check `is_unsupported()` before projecting them.

Run `just event-schema` after editing payloads. The [generator](../examples/events/tests/schema.rs)
combines the common [envelope](../examples/events/envelope.json) with the Rust
decoder mapping and OpenAPI components. CI compares the checked-in file,
tests mismatched payloads and validates a stored turn. See the
[stream tests](../crates/agentskit/tests/facade/session_events.rs) and
[trace implementation](../crates/agentskit/src/trace.rs).
