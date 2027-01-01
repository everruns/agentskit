//! Exercises configured evidence through the host's Act entry point, with a
//! deterministic validation tool and the real session filesystem. No provider calls.
#![cfg(all(feature = "filesystem", feature = "builtins"))]
use super::runtime_host_test::{
    harness, mock_host, reason_tool_definitions, session, set_default_model_spec,
};
use agentskit_contracts::CapabilityRef;
use agentskit_contracts::tool_types::ToolCall;
use agentskit_contracts::typed_id::{HarnessId, MessageId, SessionId, TurnId};
use agentskit_core::builtins::ProgressGuardCapability;
use agentskit_core::capabilities::{Capability, CapabilityStatus};
use agentskit_core::engine::ActInput;
use agentskit_core::host::execute_act_activity;
use agentskit_core::{ExecutionContext, HarnessDefinition, Tool, ToolExecutionResult};
use agentskit_integrations::filesystem::FileSystemCapability;
use async_trait::async_trait;
use serde_json::{Value, json};

struct ValidationFixture;

#[async_trait]
impl Tool for ValidationFixture {
    fn name(&self) -> &str {
        "bash"
    }
    fn description(&self) -> &str {
        "Deterministic validation exit status fixture"
    }
    fn parameters_schema(&self) -> Value {
        json!({"type": "object", "properties": {"commands": {"type": "string"}}})
    }
    async fn execute(&self, _arguments: Value) -> ToolExecutionResult {
        ToolExecutionResult::success(json!({"exit_code": 0, "stdout": "passed"}))
    }
}

struct ValidationFixtureCapability;

impl Capability for ValidationFixtureCapability {
    fn id(&self) -> &str {
        "validation_fixture"
    }
    fn name(&self) -> &str {
        "Validation fixture"
    }
    fn description(&self) -> &str {
        "Offline validation fixture"
    }
    fn status(&self) -> CapabilityStatus {
        CapabilityStatus::Available
    }
    fn tools(&self) -> Vec<Box<dyn Tool>> {
        vec![Box::new(ValidationFixture)]
    }
}

#[tokio::test]
async fn configured_progress_guard_evidence_survives_hook_reload_and_workspace_write() {
    let mut adapter = mock_host();
    set_default_model_spec(&adapter).await;
    adapter
        .capability_registry
        .register(ProgressGuardCapability::new());
    adapter.capability_registry.register(FileSystemCapability);
    adapter
        .capability_registry
        .register(ValidationFixtureCapability);
    let harness_id = HarnessId::new();
    let session_id = SessionId::new();
    adapter
        .harness_store
        .add_harness(
            harness_id,
            HarnessDefinition {
                capabilities: vec![
                    CapabilityRef::new("validation_fixture"),
                    CapabilityRef::new("session_file_system"),
                    CapabilityRef::with_config(
                        "progress_guard",
                        json!({"track_validation_evidence": true}),
                    ),
                ],
                ..harness()
            },
        )
        .await;
    adapter
        .session_store
        .insert(session(session_id, harness_id))
        .await;
    let definitions = reason_tool_definitions(&adapter, session_id, harness_id, None).await;
    for (index, (name, arguments, stale)) in [
        ("bash", json!({"commands": "cargo test"}), false),
        (
            "write_file",
            json!({"path": "/workspace/evidence.txt", "content": "changed"}),
            true,
        ),
        (
            "read_file",
            json!({"path": "/workspace/evidence.txt"}),
            true,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let act = execute_act_activity(
            &adapter,
            ActInput {
                org_id: Some(1),
                context: ExecutionContext::new(session_id, TurnId::new(), MessageId::new()),
                harness_id,
                agent_id: None,
                tool_calls: vec![ToolCall {
                    id: format!("evidence-{index}"),
                    name: name.into(),
                    arguments,
                }],
                tool_definitions: definitions.clone(),
                locale: None,
                blueprint_id: None,
                network_access: None,
                parallel_tool_calls: None,
            },
        )
        .await
        .unwrap();
        assert_eq!(act.success_count, 1, "{name}");
        assert_eq!(act.error_count, 0, "{name}");
        let value = act.results[0].result.result.as_ref().unwrap();
        let evidence = &value["progress_guard_validation"];
        assert_eq!(evidence["exit_code"], 0, "{name}: {value}");
        assert_eq!(evidence["outcome"], "passed");
        assert_eq!(evidence["stale"], stale);
        if name == "read_file" {
            assert_eq!(value["content"], "1|changed");
        }
    }
}
