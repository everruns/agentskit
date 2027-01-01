# TypeSafe decisions

Module [`agentskit_integrations::typesafe`](mod.rs) · Cargo feature `typesafe`

> Typed judgments from [TypeSafe](https://typesafe.ai) for Agentskit agents.

`agentskit-integrations` contributes the `jev` capability: one
tool, `jev_decision`, that lets an agent ask typed questions about content
and get calibrated numbers back — a probability, a selected option, a graded
level — instead of forming a second impression in prose. Use it to verify,
rate, route, or classify.

Looking for the client on its own, with no Everruns dependency? That is
the [`client`](client/) module of this crate.

## Quick Example

```rust
use agentskit_contracts::runtime::capabilities::Capability;
use agentskit_integrations::typesafe::JevCapability;

assert_eq!(JevCapability.id(), "jev");
```

An agent's call looks like this:

```json
{
  "state": "Why did the chicken cross the road? To get to the other side.",
  "questions": [
    {"id": "is_funny", "type": "noul", "instructions": "Would a general audience laugh?"},
    {"id": "humor", "type": "score", "instructions": "How funny is it?",
     "levels": ["Not funny at all", "Mildly amusing", "Genuinely funny", "Hilarious"]}
  ]
}
```

## What It Provides

- The `jev` capability and its `jev_decision` tool, with answers
  rendered decision-ready (a score also carries `normalized`, `level`, `label`)
- A user-scoped TypeSafe API-key connection, with a `TYPESAFE_API_KEY` session
  secret as fallback
- `Jev::new(key)` for `AgentBuilder::capability`, keeping an
  application-owned credential inside the client
- Inventory-based Everruns integration and connector registration

## Related guides

- [Design notes](SPEC.md)
- [TypeSafe integration](https://everruns.com/docs/integrations/typesafe/)
- [Everruns documentation](https://everruns.com/docs)

## Check the adapter

Run this from the Agentskit repository root. It builds the adapter without making a service request.

```sh
cargo check --locked -p agentskit-integrations --no-default-features --features typesafe
```
