---
type: Specification
title: Session authority and recovery
description: How libraries and hosts share the durable execution contract.
tags: [execution, compatibility]
---

# Session authority and recovery

A session handle identifies work. Its owner decides which writes are valid.
The [engine](../crates/agentskit/src/engine.rs) holds definitions
and dispatches to a [hosting profile](../crates/agentskit/src/hosting/mod.rs).
The memory profile lasts as long as the engine. A persistent host must retain
the definitions and receipts needed to reconstruct accepted work.

## Admission

The first accepted submission for a stable key wins while its receipt is
retained. Read the existing receipt on retry, including after a competing
submission wins. Apply [command preparation](../crates/core/src/session_commands/mod.rs)
to a locked or revision-checked view. Commit its effects, reply and activation
obligation together. Only a trusted host can attach verified authorization
context. A client cannot submit its own prepared effects.

## Execution

The [actor](../crates/core/src/host/session_actor/turn.rs) folds the
log and picks a new turn, a resumed one or completion. Each append must be
fenced at commit time. A stale holder must neither append nor release the
replacement owner's lease. Hosts own placement and replication. Credentials
and connector authority stay scoped to the executing host.

Receipt deduplication cannot establish exactly-once external effects.
If a tool may have acted before the process died, consult its declared
recovery policy. Test ambiguous outcomes separately from safe retries.

## Compatibility

The baseline standalone daemon supports write protocols through version 5.
New permission fields and grant revocations require a capability check before
proposal, including nested batches. A defaulted field permits some old reads
without making new records safe for an old voter. Preserve the old vocabulary
until all readers and writers qualify. Avoid binary rollback onto data written
by a newer, incompatible protocol. Upgrade tests use a copy of baseline state.
