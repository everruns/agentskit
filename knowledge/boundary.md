---
type: Decision
title: Library ownership
description: The runner and framework have separate distribution contracts.
tags: [architecture]
---

# Library ownership

The [root package](../Cargo.toml) is a zero-dependency Rust 1.88 bounded runner.
Its step budget limits calls. It cannot enforce a deadline or recover a tool
effect. Preserve its lockfile and package contents independently.

The framework belongs in a separate workspace so engine dependencies and its
newer compiler do not change that contract. Agentskit owns execution semantics.
Hosts own credentials, authorization, persistence and scheduling. Neither
library may depend on the Everruns platform or a sibling checkout.
