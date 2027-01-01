//! One explicitly selected paid scenario per process. Only emit counters and fixed error labels.
#![allow(deprecated)] // Exercise the same local persistence API as example-sessions.
use agentskit::{
    Agent, AgentPackage, Anthropic, Engine, Gemini, LocalConfig, McpServer, MemoryDirectory, Meta,
    Model, OpenAI, OpenRouter, ReasoningEffort, Session, SpawnAgents, llm::ResponseFormat,
};
use serde_json::{Value, json};
use std::{error::Error, path::Path, time::Duration};

type ResultOf<T> = Result<T, Box<dyn Error>>;

/// Look up the synthetic verification code for a city.
#[agentskit::tool]
async fn city_code(city: String) -> Result<String, String> {
    if city.eq_ignore_ascii_case("Paris") {
        Ok("cobalt731".into())
    } else {
        Err("unknown city".into())
    }
}

fn require(ok: bool, label: &'static str) -> ResultOf<()> {
    if !ok {
        return Err(label.into());
    }
    Ok(())
}

async fn ask(
    session: &Session,
    prompt: &str,
    answer: &str,
    tool: Option<&str>,
    stream: bool,
) -> ResultOf<()> {
    let mut events = session.events();
    let pending = session.send(prompt).await?;
    let mut terminal = false;
    let mut delta = false;
    let mut called = false;
    while let Some(event) = events.recv().await? {
        let data = &event.canonical_json()["data"];
        match event.event_type() {
            "output.message.delta" => delta = true,
            "tool.completed" => {
                called |=
                    tool.is_some() && data["tool_name"].as_str() == tool && data["success"] == true
            }
            "turn.completed" => {
                if let Some(usage) = data["usage"].as_object() {
                    let tokens: u64 = [
                        "input_tokens",
                        "output_tokens",
                        "cache_read_tokens",
                        "cache_creation_tokens",
                    ]
                    .iter()
                    .filter_map(|k| usage.get(*k)?.as_u64())
                    .sum();
                    println!("tokens {tokens}");
                }
            }
            _ => {}
        }
        if event.kind.is_terminal() {
            terminal = true;
            break;
        }
    }
    let turn = pending.wait().await?;
    if !turn.success {
        return Err(turn.error.unwrap_or_default().into());
    }
    require(terminal, "missing terminal")?;
    require(!stream || delta, "missing delta")?;
    require(tool.is_none() || called, "missing tool")?;
    require(
        turn.response.to_lowercase().contains(answer),
        "unexpected answer",
    )
}

async fn run(provider: &str, id: &str, case: &str) -> ResultOf<()> {
    let model = match provider {
        "meta" => Model::new(id, Meta::from_env()?),
        "openrouter" => Model::new(id, OpenRouter::from_env()?),
        "openai" => Model::new(id, OpenAI::from_env()?),
        "anthropic" => Model::new(id, Anthropic::from_env()?),
        "gemini" => Model::new(id, Gemini::from_env()?),
        _ => return Err("invalid provider".into()),
    };
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let engine = Engine::new();
    let builder = Agent::builder()
        .instructions("Answer in under ten words. Follow the requested tool instructions exactly.")
        .model(model.clone())
        .max_iterations(4);
    match case {
        "structured" => {
            let format = ResponseFormat::json_schema(
                "capital",
                json!({"type":"object","properties":{"city":{"type":"string"}},"required":["city"],"additionalProperties":false}),
            );
            let reply = model
                .completion()
                .user("Return the capital of France as JSON with field city.")
                .response_format(format)
                .max_tokens(512)
                .send()
                .await?;
            if let Some(tokens) = reply.metadata.total_tokens {
                println!("tokens {tokens}");
            }
            require(
                serde_json::from_str::<Value>(&reply.text)? == json!({"city":"Paris"}),
                "invalid json",
            )?;
        }
        "stream" => {
            let session = engine.create(builder.build()?);
            ask(
                &session,
                "Remember project juniper49. Reply only with that project name.",
                "juniper49",
                None,
                true,
            )
            .await?;
            ask(
                &session,
                "What project name did I give you?",
                "juniper49",
                None,
                false,
            )
            .await?;
        }
        "tool" | "reasoning" => {
            let builder = if case == "reasoning" {
                builder.reasoning_effort(ReasoningEffort::Low)
            } else {
                builder
            };
            let session = engine.create(builder.tool(city_code()).build()?);
            ask(
                &session,
                "Call city_code for the capital of France. Return only the code it returns.",
                "cobalt731",
                Some("city_code"),
                false,
            )
            .await?;
        }
        "mcp" => {
            let server = root.join("crates/agentskit/tests/fixtures/mcp_stdio_server.py");
            let session = engine.create(
                builder
                    .mcp_server(McpServer::stdio("echo", "python3").arg(server.to_string_lossy()))
                    .build()?,
            );
            ask(
                &session,
                "Use mcp_echo__echo with message maple. Return the entire result.",
                "receipt-maple",
                Some("mcp_echo__echo"),
                false,
            )
            .await?;
        }
        "recovery" => {
            let dir = tempfile::tempdir()?;
            let agent = builder.local(LocalConfig::new(dir.path())).build()?;
            let session = engine.create(agent.clone());
            ask(
                &session,
                "Remember code kiwi576 and repeat it.",
                "kiwi576",
                None,
                false,
            )
            .await?;
            let id = session.session_id();
            drop(session);
            drop(engine);
            let next = Engine::new();
            next.attach(id, agent).await?;
            ask(
                &next.resume(id).await?,
                "What code did I give you?",
                "kiwi576",
                None,
                false,
            )
            .await?;
        }
        "memory" => {
            let dir = tempfile::tempdir()?;
            let agent = builder
                .capability("session_file_system")
                .memory(MemoryDirectory::directory("shared", dir.path()))
                .build()?;
            let prompt = "Use write_file to write only amber943 to /memory/shared/code.txt. Reply with the code.";
            ask(
                &engine.create(agent.clone()),
                prompt,
                "amber943",
                Some("write_file"),
                false,
            )
            .await?;
            ask(
                &engine.create(agent),
                "Use read_file to read /memory/shared/code.txt. Reply with its contents.",
                "amber943",
                Some("read_file"),
                false,
            )
            .await?;
        }
        "extensions" => {
            let package = AgentPackage::load(root.join("tests/fixtures/agents/triage"))?;
            let agent = package
                .builder()?
                .model(model)
                .max_iterations(4)
                .plugin(root.join("examples/extensions/plugin"))?
                .build()?;
            let session = engine.create(agent);
            require(
                session
                    .inspect()
                    .await?
                    .instructions
                    .contains("Check the return date"),
                "missing plugin",
            )?;
            let prompt = "Activate the investigate skill with activate_skill. Which markdown file does it tell you to read? Return only the path.";
            ask(
                &session,
                prompt,
                "runbook.md",
                Some("activate_skill"),
                false,
            )
            .await?;
        }
        "subagent" => {
            let child = Agent::builder()
                .name("reviewer")
                .description("Returns the code")
                .instructions("Always return jade849.")
                .model(model)
                .max_iterations(2)
                .build()?;
            let lead = builder
                .name("lead")
                .capability(SpawnAgents::new().run_self(false).max_total(1).max_open(1))
                .spawns(child)
                .build()?;
            // Registered hosting provides the shared session authority for child agents.
            let build = agentskit::hosting::AgentBuild::new("lead", "v1");
            let dir = tempfile::tempdir()?;
            let host = agentskit::hosting::SqliteHosting::open(dir.path().join("sessions.db"))?;
            let hosted = Engine::builder()
                .hosting(host)
                .register(build.clone(), lead)
                .build();
            let session = hosted
                .create_registered(agentskit::SessionId::new(), &build)
                .await?;
            let prompt = "Call spawn_agent in foreground mode with target type agent and id reviewer, name Review, and instructions to return its code. Return the code verbatim.";
            ask(&session, prompt, "jade849", Some("spawn_agent"), false).await?;
        }
        _ => return Err("invalid case".into()),
    }
    Ok(())
}

fn category(message: &str) -> &'static str {
    let s = message.to_ascii_lowercase();
    if s.contains("error sending") || s.contains("connection") || s.contains("network") {
        "transport"
    } else if s.contains("invalid argument") || s.contains("invalid_argument") {
        "bad-request"
    } else if s.contains("resource_exhausted") || s.contains("rate limit") {
        "rate-limit"
    } else if ["quota", "billing", "credits", "402"]
        .iter()
        .any(|v| s.contains(v))
    {
        "quota"
    } else if ["401", "403", "unauthorized", "api key"]
        .iter()
        .any(|v| s.contains(v))
    {
        "credential"
    } else if s.contains("429") {
        "rate-limit"
    } else if s.contains("400") {
        "bad-request"
    } else if s.contains("404") {
        "not-found"
    } else if s.contains("unsupported") || s.contains("not supported") {
        "unsupported"
    } else if s.contains("missing tool") {
        "tool-failure"
    } else if [
        "missing terminal",
        "missing delta",
        "unexpected answer",
        "invalid json",
        "missing plugin",
    ]
    .contains(&s.as_str())
    {
        "assertion"
    } else {
        "provider-or-runtime"
    }
}

#[tokio::main]
async fn main() -> std::process::ExitCode {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let [provider, id, case] = args.as_slice() else {
        return 2.into();
    };
    let reason = match tokio::time::timeout(Duration::from_secs(110), run(provider, id, case)).await
    {
        Ok(Ok(())) => return 0.into(),
        Ok(Err(e)) => category(&e.to_string()),
        Err(_) => "timeout",
    };
    println!("failure {reason}");
    1.into()
}

#[test]
fn errors_are_redacted() {
    assert_eq!(category("401 secret"), "credential");
    assert_eq!(category("quota exhausted"), "quota");
    assert_eq!(category("private content"), "provider-or-runtime");
}
