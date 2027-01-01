use agentskit::{
    Agent, Engine, Model, SessionId,
    hosting::{AgentBuild, MemoryHosting},
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let host = MemoryHosting::default();
    let build = AgentBuild::new("assistant", "v1");
    let agent = Agent::builder()
        .instructions("Answer briefly.")
        .model(Model::simulated("Hello!"))
        .build()?;
    let engine = || {
        Engine::builder()
            .hosting(host.clone())
            .register(build.clone(), agent.clone())
            .build()
    };
    let id = SessionId::new();
    {
        let first = engine();
        let session = first.create_registered(id, &build).await?;
        assert!(session.send_and_wait("Hello").await?.success);
    }
    let second = engine();
    let resumed = second.resume(id).await?;
    let events = resumed.events_after(0).await?;
    assert!(!events.is_empty());
    println!("Recovered {} events", events.len());
    Ok(())
}
