# Daytona

Module [`agentskit_integrations::daytona`](mod.rs) · Cargo feature `daytona`

> Daytona cloud sandboxes for Agentskit agents.

`agentskit-integrations` adds cloud-based sandboxed code execution backed
by the [Daytona](https://www.daytona.io) REST API. Agents can create sandboxes,
run commands with streamed output, and read or write files inside an isolated
environment, managed per session and authenticated with a user-supplied Daytona
API key.

## Register the capability

```rust
use agentskit_contracts::runtime::capabilities::Capability;
use agentskit_integrations::daytona::DaytonaCapability;

let capability = DaytonaCapability;

assert_eq!(capability.id(), "daytona");
```

## What It Provides

- Per-session Daytona sandbox lifecycle (create, reuse, dispose)
- In-sandbox command execution with streamed output
- File read/write tools inside the sandbox
- Bring-your-own Daytona API key via the user connection provider
- Inventory-based integration registration

## Configuration

The Daytona API key is resolved from the user's `daytona` connection; there is
no platform-owned or environment-variable fallback. Configure the connection
before invoking sandbox tools.

## Sandbox lifecycle

New sandboxes use Daytona v2. Stopping a sandbox keeps its disk. Delete it
when finished. If you restrict network access, the client waits for Daytona
to confirm the requested policy revision before running commands. A pending
runner can report a reason while starting. A failed policy stops the operation.

For legacy sessions, retain the original connection and recovery binding.
On eligible resume, the adapter reads the imported backup without modifying it,
verifies the committed revision and restores into separate v2 storage. Persist
the replacement sandbox ID and recovery binding together. Missing or ambiguous
backups require operator intervention. See [recovery](SPEC.md#daytona-v2-migration)
and [v2 API routes](v2-api.md).

## Verify the adapter

Run offline tests from the workspace root. The second command checks public
OpenAPI documents over HTTPS without credentials or sandbox provisioning.

```sh
cargo test --locked -p agentskit-integrations --features daytona-test-util --lib daytona::
cargo test --locked -p agentskit-integrations --features daytona-live-tests --test daytona_live_openapi_test
```

The separate `daytona_live_api_test` target requires a Daytona API key and
provisions billable resources.
