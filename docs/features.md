# What ships in Agentskit

Use [the facade](../crates/agentskit/) for an application. Reach for the
lower-level crates when building a host or implementing a provider. Features
in this table belong to `agentskit` unless a different package is named.

| Need | API and feature | Evidence or starting point |
| --- | --- | --- |
| Base capabilities | `builtins` and `capabilities` enable portable policies, tools and extensions. The optional `agentskit-capabilities` package includes host-dependent services. | [Built-ins](../crates/core/src/builtins/) · [Configuration](../crates/agentskit/examples/capability_configuration.rs) |
| Models | Select vendor features independently. `Model::simulated` works without a key. | [Driver inventory](../crates/drivers/README.md) · [Four configurations](../examples/providers/) |
| Sandboxes | `agentskit-integrations` includes `e2b`, `daytona`, `boxd`, `modal` and `kubernetes-sandbox`. Provisioning needs a host, credentials and cleanup policy. | [Daytona v2 and recovery](../crates/integrations/src/daytona/README.md) · [E2B discovery](../examples/extensions/) · [Sandbox tests](../crates/integrations/tests/) |
| Decisions | `Decisions::simulated`, `Decisions::probability`, OpenAI Decisions and TypeSafe System One | [Offline decision](../examples/extensions/) · [Direct call](../crates/agentskit/examples/direct_decisions.rs) |
| Web search | `web-search` provides `WebSearch`. Set `WebSearch::brave().no_fallback()` to limit routing. | [Search adapters](../crates/integrations/src/web_search/) |
| Find a tool | `ToolSearch` selects deferred tools from an agent's inventory. | [Tool search](../crates/core/src/builtins/tool_search/) |
| MCP | `mcp` for HTTP, `mcp-stdio` for local subprocesses, `mcp-auth` for credentials | [Local discovery](../examples/extensions/) · [Resources](../crates/agentskit/examples/mcp_resources.rs) |
| Skills and plugins | Load an `AgentPackage` with bundled skills or add a trusted local plugin via `AgentBuilder::plugin`. | [Triage skill](../tests/fixtures/agents/triage/.agents/skills/investigate/SKILL.md) · [Plugin](../examples/extensions/plugin/) |
| Tracing | Project saved events with `trace::Trace`. Add `otel` for OpenTelemetry and OTLP or `braintrust` for Braintrust. | [Trace](../examples/events/) · [Exporter setup](../crates/agentskit/examples/framework_observability.rs) |
| Memory | Bind `MemoryDirectory` at `/memory/<name>` with the filesystem capability. A host chooses which sessions can share it. | [Read-only mount](../examples/extensions/) · [Mutation and persistence tests](../crates/agentskit/tests/service_parity.rs) |
| Events | Typed session views and canonical envelopes support rendering and replay. | [Event guide](events.md) · [Schema](event.schema.json) |

## Boundaries that affect deployment

- **ACP.** This workspace has no standalone Agent Client Protocol client or
  server. An editor needs a separate adapter for protocol negotiation,
  permissions, streaming and cancellation. MCP, AG-UI and A2A serve different protocols.
- **Search.** Web search, provider-native search and tool discovery are
  distinct APIs. A general hosted search endpoint is outside the library.
  Check provider fallback before sending a query containing private data.
- **Isolation.** An in-memory session or a named memory directory does not
  isolate untrusted processes. Review outbound access, filesystem bindings,
  identity and resource limits before starting a sandbox or local MCP server.
- **Tracing.** Applications own subscriber setup, content policy and shutdown.
  OTLP can route to compatible collectors. Other vendors need independent
  verification. Do not export raw conversations by default.
- **Storage.** A [session log](sessions.md) records a conversation. Memory
  directories hold files shared by explicit policy. Use the `knowledge` feature
  for local evidence retrieval. Neither grants cross-user access automatically.

See [how verification works](../knowledge/verification.md) before relying on
simulated calls as evidence about hosted services.
