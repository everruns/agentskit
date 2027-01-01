# agentskit-drivers

Select the model transports your application needs. The default build
enables no vendor. For a runnable comparison, start with [Muse Ember 1.1,
OpenAI and Anthropic](https://github.com/everruns/agentskit/tree/main/examples/providers).


`agentskit-drivers` registers vendor drivers into a `DriverRegistry` from
`agentskit-contracts`. Vendors whose
API is OpenAI-compatible wrap one of that crate's shared protocol drivers,
`OpenAIProtocolChatDriver` (Chat Completions) or
`OpenResponsesProtocolChatDriver` ([Open Responses](https://openresponses.org)),
and add only identity, credential schema, authentication, base URL, and model
discovery. Anthropic, Gemini, and Bedrock carry their own wire types.

The table lists `agentskit-drivers` features. Application code can select provider features on `agentskit` instead.

| Feature | Module | Driver | Wire protocol |
| --- | --- | --- | --- |
| `anthropic` | `anthropic` | Anthropic Claude | Anthropic Messages |
| `bedrock` | `bedrock` | AWS Bedrock | Bedrock Converse |
| `bedrock-default-credentials` | `bedrock` | AWS default credential chain | |
| `chatgpt` | `chatgpt` | Personal ChatGPT plan | Stateless Responses + open-source OAuth |
| `codex` | `codex` | Legacy Codex | Codex Responses |
| `cloudflare` | `cloudflare` | Cloudflare AI Gateway | OpenAI Chat Completions |
| `fireworks` | `fireworks` | Fireworks AI | OpenAI Chat Completions |
| `groq` | `groq` | Groq | OpenAI Chat Completions |
| `gemini` | `gemini` | Google Gemini | Gemini API |
| `mai` | `mai` | Microsoft AI (Foundry) | OpenAI Chat Completions |
| `meta` | `meta` | Meta | Open Responses |
| `mistral` | `mistral` | Mistral AI (La Plateforme) | OpenAI Chat Completions |
| `openai` | `openai` | OpenAI and Azure OpenAI | Responses and Chat Completions |
| `openrouter` | `openrouter` | OpenRouter | OpenAI Responses-compatible |
| `typesafe` | `typesafe` | TypeSafe (typed decisions) | System One |
| `vercel` | `vercel` | Vercel AI Gateway | Open Responses |

No vendor is enabled by default, so a consumer compiles and ships only the ones
it serves. Vendor dependencies such as the AWS SDK are optional and come in
only with their feature:

```toml
agentskit-drivers = { path = "../agentskit/crates/drivers", features = ["openai", "anthropic"] }
```

## Quick start: get a reply

Add these dependencies to your application's `Cargo.toml`:

```toml
[dependencies]
agentskit-drivers = { path = "../agentskit/crates/drivers", features = ["openai"] }
agentskit-contracts = { path = "../agentskit/crates/contracts", default-features = false }
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

Set `OPENAI_API_KEY` in the environment before running this standalone application.
Replace `your-model-id` with a model available to your account.

```no_run
# #[cfg(feature = "openai")]
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    use agentskit_contracts::{LlmCallConfig, Message, MessageRole};
    use agentskit_drivers::openai;

    let provider = openai::from_env("openai")?;
    let config = LlmCallConfig::new("your-model-id");
    let response = provider
        .chat_completion(
            vec![Message::text(MessageRole::User, "Hello!")],
            &config,
        )
        .await?;

    println!("{}", response.text);
    println!("Token usage: {:?}", response.metadata.total_tokens);
    Ok(())
}
# #[cfg(not(feature = "openai"))]
# fn main() {}
```

`chat_completion` collects the provider stream into a full response. The response
also carries tool calls, reasoning artifacts, and completion metadata. Drivers
perform one model call; your application or the Everruns runtime owns the tool loop.

For Anthropic, enable `anthropic`, use `anthropic::from_env("anthropic")`, and set
`ANTHROPIC_API_KEY`. The message and call configuration types stay the same.

### Credentials and endpoints

A runtime `Provider` binds a driver to its endpoint and authentication.
For a key supplied by your application's configuration, construct it explicitly:

```rust
# #[cfg(feature = "openai")]
# {
use agentskit_drivers::openai;

let provider = openai::provider("my-openai", "your-api-key")
    .base_url("https://your-proxy.example/v1");
assert_eq!(provider.id().as_str(), "my-openai");
# }
```

The provider ID is your connection's identity; `LlmCallConfig::new` takes the
vendor's model ID. `from_env` is an explicit standalone/CLI convenience that
resolves the vendor's declared environment variables, including `OPENAI_BASE_URL`
for OpenAI. Hosts serving multiple tenants should supply each tenant's credentials
explicitly. Personal ChatGPT and Codex connections use host-owned authentication;
see [Personal ChatGPT authentication](#personal-chatgpt-authentication).

## Streaming

Add `futures = "0.3"` to the quick-start dependencies to consume incremental events:

```no_run
# #[cfg(feature = "openai")]
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    use agentskit_contracts::{LlmCallConfig, LlmStreamEvent, Message, MessageRole};
    use agentskit_drivers::openai;
    use futures::StreamExt;
    use std::io::{self, Write};

    let provider = openai::from_env("openai")?;
    let mut stream = provider
        .chat_completion_stream(
            vec![Message::text(MessageRole::User, "Hello!")],
            &LlmCallConfig::new("your-model-id"),
        )
        .await?;

    let mut completed = false;
    while let Some(event) = stream.next().await {
        match event? {
            LlmStreamEvent::TextDelta(delta) => {
                print!("{delta}");
                io::stdout().flush()?;
            }
            LlmStreamEvent::Done(metadata) => {
                completed = true;
                eprintln!("\nToken usage: {:?}", metadata.total_tokens);
            }
            LlmStreamEvent::Error(error) => return Err(error.into()),
            _ => {}
        }
    }
    if !completed {
        return Err("stream ended without a completion event".into());
    }
    println!();
    Ok(())
}
# #[cfg(not(feature = "openai"))]
# fn main() {}
```

Stream items can fail with a transport error, and providers can also emit an
`Error` event. Handle both. `LlmStreamEvent` is non-exhaustive, so keep a wildcard
arm; tool calls and other events need handling when building an agent loop.

## WASM and host HTTP

OpenAI and OpenRouter chat drivers build for `wasm32-unknown-unknown`. Supply
`.with_transport(Arc<dyn HttpTransport>)` from `agentskit_contracts::http_transport`
to use your host's fetch; request encoding, options, SSE, tools and retries stay
in the driver. Native builds keep their existing client by default. The adapter
owns endpoint/DNS policy, redirect refusal, timeouts and cancellation. Non-chat
services and WebSockets remain native. See the
[host fetch guide](https://everruns.com/docs/framework/models-and-providers/#wasm-and-host-fetch)
and the [Workers adapter](https://github.com/everruns/everruns/tree/main/examples/durable-object-agent).

## Register enabled drivers

Hosts that select providers from configuration can register the enabled vendors
once, then create a credential-bearing provider from the registry:

```rust
# #[cfg(feature = "openai")]
# fn main() -> Result<(), Box<dyn std::error::Error>> {
use agentskit_contracts::{DriverId, ProviderConfig};
use agentskit_drivers::{DriverRegistry, register_drivers};

let mut registry = DriverRegistry::new();
register_drivers(&mut registry);

let config = ProviderConfig::new(DriverId::OpenAI)
    .with_api_key("your-api-key");
let provider = registry.create_provider(&config)?;
assert_eq!(provider.id().as_str(), "openai");
# Ok(())
# }
# #[cfg(not(feature = "openai"))]
# fn main() {}
```

Call the returned provider's `chat_completion` or `chat_completion_stream` as
above. `register_drivers` registers every enabled vendor; each module also offers
`register_driver` and `descriptor`. Registering drivers alone does not configure
credentials or contact a vendor. A disabled vendor is absent from the registry.

## Runnable examples

From a checkout of the Everruns repository, set the matching API key and run a
command below. Pass a model ID available to your account; an optional second
argument supplies the prompt.

| Example | Command | Credentials |
| --- | --- | --- |
| [OpenAI streaming](https://github.com/everruns/agentskit/blob/main/crates/drivers/examples/openai-chat.rs) | `cargo run -p agentskit-drivers --features openai --example openai-chat -- <model-id> "Hello!"` | `OPENAI_API_KEY` |
| [Anthropic completion](https://github.com/everruns/agentskit/blob/main/crates/drivers/examples/anthropic-chat.rs) | `cargo run -p agentskit-drivers --features anthropic --example anthropic-chat -- <model-id> "Hello!"` | `ANTHROPIC_API_KEY` |
| [Registry selection](https://github.com/everruns/agentskit/blob/main/crates/drivers/examples/registry-chat.rs) | `cargo run -p agentskit-drivers --features openai --example registry-chat -- <model-id> "Hello!"` | `OPENAI_API_KEY` |

## Personal ChatGPT authentication

Enable `chatgpt` for the public plan route or `codex` for the legacy backend.
Hosts provide the browser opener and an implementation of
`chatgpt::auth::TokenStore`; `RotatingAuth` loads credentials under its lease and
persists the full rotated pair before producing authentication headers. Hosts
with writers outside that lease must implement atomic `compare_and_save`.
`chatgpt::auth::MemoryTokenStore` keeps a grant in process for tests and
ephemeral use.

`codex::driver(store)` assembles the provider: it wires `RotatingAuth`, maps the
typed `TokenRoute` (`Codex` or `ChatGptPlan`) to its backend, and returns one
`Provider` that serves both chat and `list_models`. Options the route cannot
use, malformed URLs, and ephemeral grants that cannot authenticate fail in
`build()` with a named `CodexDriverError`.

```rust,no_run
# #[cfg(feature = "codex")]
# fn grant() -> agentskit_drivers::chatgpt::CodexAuth { unimplemented!() }
# #[cfg(feature = "codex")]
# async fn run() -> Result<(), Box<dyn std::error::Error>> {
use agentskit_drivers::codex::{self, MemoryTokenStore, TokenRoute};
use std::sync::Arc;

let store = Arc::new(MemoryTokenStore::new(grant()));
let provider = codex::driver(store)
    .route(TokenRoute::Codex)
    .originator("my-app")
    .build()?;
let models = provider.list_models().await?;
// Or hold a grant only in memory:
let provider = codex::driver::ephemeral(grant()).build()?;
# Ok(()) }
```
`chatgpt::login::LoginAttempt` handles loopback PKCE and verified dynamic
registration; credentials and registration are host-owned. Embedders can call
`LoginAttempt::with_success_page_html` to replace the default plain-text
login-complete response with their own HTML page.

The `chatgpt-login` example provides a private-file handoff for remote self-hosted
installations. See [ChatGPT plan](https://everruns.com/docs/features/chatgpt/).

## Native offline batches

Native Rust providers expose `ChatDriver::batch_driver()` for Anthropic,
OpenAI Responses / Chat Completions, Gemini inline, Mistral inline and Groq
Files/Batches. Fireworks requires `FireworksChatDriver::with_batch` with an
explicit account and trusted signed-artifact origins. The Framework
[`Batch` guide](https://everruns.com/docs/framework/batch-model-requests/)
shows persistence, recovery, limits and unsupported hosting modes. There is no
synchronous fallback. Fireworks cancellation is explicitly unsupported.
