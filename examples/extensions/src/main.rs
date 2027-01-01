//! Inspect real extensions locally. A scripted decision never calls a provider.
use agentskit::{
    Agent, AgentPackage, Decisions, Engine, McpServer, MemoryDirectory, Model, WebSearch,
};
use agentskit_contracts::runtime::capabilities::Capability;
use agentskit_integrations::e2b::E2BCapability;
use std::path::Path;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let triage = root.join("tests/fixtures/agents/triage");
    let package = AgentPackage::load(&triage)?;
    let _configured = package.builder()?.model(Model::simulated("ok")).build()?;
    let probability = Decisions::simulated(0.85)
        .probability("Needs a refund?", "Billed twice")
        .await?;
    assert_eq!(probability, 0.85);
    println!("Refund probability {probability}");

    let server = root.join("crates/agentskit/tests/fixtures/mcp_stdio_server.py");
    let agent = Agent::builder()
        .instructions("Inspect the available tools.")
        .model(Model::simulated("ok"))
        .capability(WebSearch::brave().no_fallback().limit(3))
        .capability("session_file_system")
        .memory(MemoryDirectory::directory("guide", triage).read_only())
        .mcp_server(McpServer::stdio("echo", "python3").arg(server.to_string_lossy()))
        .plugin(Path::new(env!("CARGO_MANIFEST_DIR")).join("plugin"))?
        .build()?;
    let engine = Engine::new();
    let context = engine.create(agent).inspect().await?;
    assert!(context.instructions.contains("Check the return date"));
    for name in ["mcp_echo__echo", "web_search", "read_file"] {
        assert!(
            context.tools.iter().any(|tool| tool.name == name),
            "Missing {name}"
        );
        println!("Discovered {name}");
    }
    let sandbox = E2BCapability;
    assert_eq!(sandbox.id(), "e2b");
    let tools = sandbox.tools();
    assert!(!tools.is_empty());
    println!("E2B exposes {} tools", tools.len());
    Ok(())
}
