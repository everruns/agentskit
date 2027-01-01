//! Validate persisted events, then project a trace without printing payloads.
use agentskit::{Agent, Engine, Model, trace::Trace};
use agentskit_contracts::runtime::events::{Event, VALID_EVENT_TYPES};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let agent = Agent::builder()
        .instructions("Answer briefly.")
        .model(Model::simulated("Hello"))
        .build()?;
    let engine = Engine::new();
    let session = engine.create(agent);
    let turn = session.send_and_wait("Hi").await?;
    assert!(turn.success);
    let events = session.events_after(0).await?;
    let schema: serde_json::Value =
        serde_json::from_str(include_str!("../../../docs/event.schema.json"))?;
    let validator = jsonschema::validator_for(&schema)?;
    for event in &events {
        assert!(
            validator.is_valid(event.canonical_json()),
            "Unexpected envelope for {}",
            event.event_type()
        );
        let stored: Event = serde_json::from_value(event.canonical_json().clone())?;
        assert!(VALID_EVENT_TYPES.contains(&event.event_type()));
        assert_eq!(stored.event_type, event.event_type());
        assert_eq!(stored.sequence, event.sequence());
        println!(
            "{} {}",
            event.sequence().ok_or("missing sequence")?,
            event.event_type()
        );
    }
    let trace = Trace::project(&events)?;
    assert_eq!(trace.turns.len(), 1);
    println!("{} trace steps", trace.steps.len());
    Ok(())
}

#[test]
fn event_schema_tracks_the_runtime_vocabulary() -> Result<(), Box<dyn std::error::Error>> {
    let schema: serde_json::Value =
        serde_json::from_str(include_str!("../../../docs/event.schema.json"))?;
    assert_eq!(
        schema["properties"]["type"]["enum"],
        serde_json::json!(VALID_EVENT_TYPES)
    );
    Ok(())
}
