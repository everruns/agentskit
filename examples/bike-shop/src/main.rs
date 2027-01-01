//! Answer a stock question, drop the session handle and retry the same request.
//! Default mode scripts only the model. The tool and session engine run locally.
//! Enable the openai feature and pass --live to use a real model.

use agentskit::{Agent, Engine, IdempotencyKey, LlmSimConfig, Model, SimToolCall, SimTurn};
use std::sync::atomic::{AtomicUsize, Ordering};

const QUESTION: &str = "Do you have two 700x32 tires in stock?";
static LOOKUPS: AtomicUsize = AtomicUsize::new(0);

/// Look up the number of bike tires in stock for an exact size like 700x32.
#[agentskit::tool]
async fn stock(size: String) -> Result<usize, String> {
    LOOKUPS.fetch_add(1, Ordering::Relaxed);
    match size.as_str() {
        "700x32" => Ok(3),
        "700x28" => Ok(0),
        _ => Err("Unknown size. Ask the customer to check the sidewall.".into()),
    }
}

fn model() -> Result<Model, Box<dyn std::error::Error>> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    match args.as_slice() {
        [] => {
            println!("Model: simulated");
            Ok(Model::simulated_with_config(LlmSimConfig::scripted(vec![
                SimTurn::ToolCalls(vec![SimToolCall {
                    name: "stock".into(),
                    arguments: serde_json::json!({"size": "700x32"}),
                    id: None,
                }]),
                SimTurn::Assistant("Yes. We have 3 in stock.".into()),
            ])))
        }
        [flag] if flag == "--live" => {
            #[cfg(feature = "openai")]
            {
                let provider = agentskit::OpenAI::from_env()?;
                println!("Model: OpenAI");
                Ok(Model::new("gpt-6.2-sol", provider))
            }
            #[cfg(not(feature = "openai"))]
            Err("Add --features openai before -- to use --live".into())
        }
        _ => Err("Usage: example-bike-shop [--live]".into()),
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let agent = Agent::builder()
        .instructions("Check stock before answering. Give the exact quantity. Never reserve items.")
        .model(model()?)
        .tool(stock())
        .build()?;
    let engine = Engine::new();
    let session = engine.create(agent);
    let id = session.session_id();
    let key = IdempotencyKey::new("customer-request-42")?;
    println!("Customer: {QUESTION}");
    let sent = session.send_idempotent(&key, QUESTION).await?;
    let turn = sent.wait().await?;
    if !turn.success {
        return Err(turn.error.unwrap_or_default().into());
    }
    println!("Shop: {}", turn.response);
    let before = LOOKUPS.load(Ordering::Relaxed);
    if before == 0 {
        return Err("The model answered without checking inventory".into());
    }
    drop(sent);
    drop(session);

    // A client can retry after losing a response. Keep the same session and key.
    let resumed = engine.resume(id).await?;
    let retry = resumed.send_idempotent(&key, QUESTION).await?;
    let replay = retry.wait().await?;
    assert!(replay.success);
    assert_eq!(replay.response, turn.response);
    assert_eq!(LOOKUPS.load(Ordering::Relaxed), before);
    println!("Stock lookups: {before} (0 more on retry)");
    Ok(())
}
