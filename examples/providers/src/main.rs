//! No arguments means no network. A provider name opts into one live turn.
use agentskit::{Agent, Anthropic, Engine, Meta, Model, OpenAI, OpenRouter};

fn model() -> Result<Model, Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let Some(provider) = args.next() else {
        return Ok(Model::simulated("Paris"));
    };
    let id = args.next();
    if args.next().is_some() {
        return Err("Expected PROVIDER [MODEL]".into());
    }
    let name = |default: &str| id.as_deref().unwrap_or(default).to_owned();
    Ok(match provider.as_str() {
        "meta" => Model::new(name("muse-ember-1.1"), Meta::from_env()?),
        "openrouter" => Model::new(name("meta/muse-ember-1.1"), OpenRouter::from_env()?),
        "openai" => Model::new(name("gpt-6-luna"), OpenAI::from_env()?),
        "anthropic" => Model::new(name("claude-sonnet-5-6"), Anthropic::from_env()?),
        _ => return Err("Choose meta, openrouter, openai or anthropic".into()),
    })
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let agent = Agent::builder()
        .instructions("Answer with the city name alone.")
        .model(model()?)
        .build()?;
    let engine = Engine::new();
    let turn = engine
        .create(agent)
        .send_and_wait("What is the capital of France?")
        .await?;
    if !turn.success {
        return Err(turn.error.unwrap_or_default().into());
    }
    if turn.response.trim().is_empty() {
        return Err("Expected a text response".into());
    }
    println!("{}", turn.response);
    Ok(())
}
