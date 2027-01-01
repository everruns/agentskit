//! Exercise a renamed dependency without direct schema or serialization crates.

#[cfg(test)]
static CALLS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// Return the given text.
#[kit::tool]
pub async fn echo(value: String) -> Result<String, String> {
    #[cfg(test)]
    {
        assert_eq!(value, "hello");
        CALLS.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    }
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::{CALLS, echo};
    use kit::{Agent, Engine, IdempotencyKey, LlmSimConfig, Model, SimToolCall, SimTurn};
    use std::sync::atomic::Ordering;

    #[tokio::test]
    async fn retry_after_resume_returns_the_original_receipt()
    -> Result<(), Box<dyn std::error::Error>> {
        let config = LlmSimConfig::scripted(vec![
            SimTurn::ToolCalls(vec![SimToolCall {
                name: "echo".into(),
                arguments: [("value".to_string(), "hello")].into_iter().collect(),
                id: None,
            }]),
            SimTurn::Assistant("done".into()),
        ]);
        let agent = Agent::builder()
            .instructions("Answer briefly.")
            .model(Model::simulated_with_config(config))
            .tool(echo())
            .build()?;
        let engine = Engine::new();
        let session = engine.create(agent);
        let key = IdempotencyKey::new("request-1")?;
        let sent = session.send_idempotent(&key, "Echo hello").await?;
        let result = sent.wait().await?;
        assert!(result.success);
        assert_eq!(result.response, "done");
        let resumed = engine.resume(session.session_id()).await?;
        let retry = resumed.send_idempotent(&key, "Different content").await?;
        assert_eq!(retry.message_id, sent.message_id);
        assert_eq!(retry.wait().await?.response, "done");
        assert_eq!(CALLS.load(Ordering::SeqCst), 1);
        Ok(())
    }
}
