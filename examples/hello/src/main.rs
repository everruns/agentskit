use agentskit::{Agent, Engine, Model};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let agent = Agent::builder()
        .instructions("Reply with a number.")
        .model(Model::simulated("4"))
        .build()?;
    let engine = Engine::new();
    let turn = engine.create(agent).send_and_wait("What is 2 + 2?").await?;
    assert!(turn.success);
    assert_eq!(turn.response, "4");
    println!("{}", turn.response);
    Ok(())
}
