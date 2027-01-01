# Resume a conversation

| If you need… | Keep… | On return… |
| --- | --- | --- |
| Another turn in the same process | Engine and session ID | Call `engine.resume(id).await?` |
| Restart on one machine | Local data directory, session ID and trusted agent configuration | Rebuild the agent with the same local profile, attach it and resume |
| Multiple workers | An authoritative host with durable commands and receipts | Recover accepted work under a valid lease |

## History and shared memory

[Session events](events.md) describe what happened in one conversation. For files
that should outlive a conversation, mount a `MemoryDirectory` and enable
`session_file_system`. Choose the directory after checking the caller’s identity.
[The example](../examples/extensions/src/main.rs) mounts a guide read-only.

## Retry a lost response

Assign an ID to the logical request **before** sending it. Use the same key
and session when delivery is uncertain. Give each new question a new key,
even if two questions have identical text.

```rust
let key = IdempotencyKey::new("customer-request-42")?;
let sent = session.send_idempotent(&key, question).await?;
let turn = sent.wait().await?;
```

The first accepted submission wins while its receipt is retained. Reusing a
key for a corrected question can return the old answer. If a process dies
after a tool writes to another system, the receipt alone cannot tell you
whether that write succeeded. [Design the tool for recovery](tools.md).

## Reopen local history

With an OpenAI key set, run this from the repository root. The example makes
live calls and stores conversation data under the supplied directory.

```sh
cargo run --locked -p example-sessions -- target/history-demo
```

[The sessions example](../examples/sessions/src/main.rs)
creates a session, records a project name and drops the first engine. A new
engine attaches a trusted definition to that session, reads history two
messages at a time and asks for the project name. Each invocation starts a
fresh conversation. To resume across invocations, persist the ID as well.

For shared storage, review [admission and fencing](../knowledge/execution.md)
before putting workers behind a load balancer.
