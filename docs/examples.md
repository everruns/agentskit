# Cargo example catalog

Start with the [standalone applications](../examples/README.md) for offline runs.
These lower-level targets may require keys, arguments, external services or local files.
Read the linked source before running a command. Live requests can incur charges.

Commands below compile a single target without running it. Replace `check` with `run`
and append `--` followed by any required arguments to execute it. For batch targets,
also select a vendor feature such as `anthropic` and set `BATCH_PROVIDER`.

Refresh this page with `python3 verifiers/examples.py --write`.

## agentskit

| Source | Compile |
| --- | --- |
| [advanced_capability](../crates/agentskit/examples/advanced_capability.rs) | `cargo check -p agentskit --features capabilities,openai --example advanced_capability` |
| [ag_ui_axum](../crates/agentskit/examples/ag_ui_axum.rs) | `cargo check -p agentskit --features ag-ui-axum,openai --example ag_ui_axum` |
| [agent_decisions](../crates/agentskit/examples/agent_decisions.rs) | `cargo check -p agentskit --features typesafe,openai --example agent_decisions` |
| [ask_user](../crates/agentskit/examples/ask_user.rs) | `cargo check -p agentskit --features openai --example ask_user` |
| [batch_classification](../crates/agentskit/examples/batch_classification.rs) | `cargo check -p agentskit --example batch_classification` |
| [batch_eval](../crates/agentskit/examples/batch_eval.rs) | `cargo check -p agentskit --example batch_eval` |
| [canonical_events](../crates/agentskit/examples/canonical_events.rs) | `cargo check -p agentskit --features openai --example canonical_events` |
| [capability_configuration](../crates/agentskit/examples/capability_configuration.rs) | `cargo check -p agentskit --features capabilities,openai --example capability_configuration` |
| [cloudflare_direct_llm](../crates/agentskit/examples/cloudflare_direct_llm.rs) | `cargo check -p agentskit --features cloudflare --example cloudflare_direct_llm` |
| [custom_child_agents](../crates/agentskit/examples/custom_child_agents.rs) | `cargo check -p agentskit --features openai --example custom_child_agents` |
| [direct_cloudflare_extractions](../crates/agentskit/examples/direct_cloudflare_extractions.rs) | `cargo check -p agentskit --features cloudflare --example direct_cloudflare_extractions` |
| [direct_decisions](../crates/agentskit/examples/direct_decisions.rs) | `cargo check -p agentskit --features openai --example direct_decisions` |
| [direct_extractions](../crates/agentskit/examples/direct_extractions.rs) | `cargo check -p agentskit --features utility-llm --example direct_extractions` |
| [direct_llm](../crates/agentskit/examples/direct_llm.rs) | `cargo check -p agentskit --features openai --example direct_llm` |
| [dreaming](../crates/agentskit/examples/dreaming.rs) | `cargo check -p agentskit --features openai,builtins,filesystem --example dreaming` |
| [engine_sessions](../crates/agentskit/examples/engine_sessions.rs) | `cargo check -p agentskit --features openai --example engine_sessions` |
| [explicit_communication](../crates/agentskit/examples/explicit_communication.rs) | `cargo check -p agentskit --features openai --example explicit_communication` |
| [file_agent](../crates/agentskit/examples/file_agent.rs) | `cargo check -p agentskit --features agent-package-fs,openai --example file_agent` |
| [framework_observability](../crates/agentskit/examples/framework_observability.rs) | `cargo check -p agentskit --features openai,otel,braintrust --example framework_observability` |
| [github_monitor](../crates/agentskit/examples/github_monitor.rs) | `cargo check -p agentskit --features openai --example github_monitor` |
| [github_review](../crates/agentskit/examples/github_review.rs) | `cargo check -p agentskit --features github,openai --example github_review` |
| [image_generation](../crates/agentskit/examples/image_generation.rs) | `cargo check -p agentskit --features openai,images,local --example image_generation` |
| [in_process_runtime](../crates/agentskit/examples/advanced/in_process_runtime.rs) | `cargo check -p agentskit --features openai --example in_process_runtime` |
| [inspect_context](../crates/agentskit/examples/advanced/inspect_context.rs) | `cargo check -p agentskit --features openai --example inspect_context` |
| [lifecycle_hooks](../crates/agentskit/examples/lifecycle_hooks.rs) | `cargo check -p agentskit --features macros,openai --example lifecycle_hooks` |
| [live_session](../crates/agentskit/examples/live_session.rs) | `cargo check -p agentskit --features openai --example live_session` |
| [mcp_oauth](../crates/agentskit/examples/mcp_oauth.rs) | `cargo check -p agentskit --features openai,mcp-auth --example mcp_oauth` |
| [mcp_resources](../crates/agentskit/examples/mcp_resources.rs) | `cargo check -p agentskit --features openai,mcp-stdio --example mcp_resources` |
| [mistral_responses](../crates/agentskit/examples/mistral_responses.rs) | `cargo check -p agentskit --features mistral --example mistral_responses` |
| [model_catalog](../crates/agentskit/examples/model_catalog.rs) | `cargo check -p agentskit --features openai --example model_catalog` |
| [mount_fs_workspace](../crates/agentskit/examples/advanced/mount_fs_workspace.rs) | `cargo check -p agentskit --example mount_fs_workspace` |
| [observe_and_cancel](../crates/agentskit/examples/observe_and_cancel.rs) | `cargo check -p agentskit --features openai --example observe_and_cancel` |
| [plugin_from_dir](../crates/agentskit/examples/advanced/plugin_from_dir.rs) | `cargo check -p agentskit --features openai --example plugin_from_dir` |
| [production_agent](../crates/agentskit/examples/production_agent.rs) | `cargo check -p agentskit --features openai --example production_agent` |
| [python_code_mode](../crates/agentskit/examples/python_code_mode.rs) | `cargo check -p agentskit --features monty,openai --example python_code_mode` |
| [real_disk_agent_instructions](../crates/agentskit/examples/advanced/real_disk_agent_instructions.rs) | `cargo check -p agentskit --features openai --example real_disk_agent_instructions` |
| [real_disk_file_system_tools](../crates/agentskit/examples/advanced/real_disk_file_system_tools.rs) | `cargo check -p agentskit --features filesystem,openai --example real_disk_file_system_tools` |
| [service_credentials](../crates/agentskit/examples/service_credentials.rs) | `cargo check -p agentskit --features openai,cursor,browserless,e2b --example service_credentials` |
| [service_data](../crates/agentskit/examples/service_data.rs) | `cargo check -p agentskit --features openai,sql-database,knowledge --example service_data` |
| [service_evaluation](../crates/agentskit/examples/service_evaluation.rs) | `cargo check -p agentskit --features openai,evaluation --example service_evaluation` |
| [service_triggers](../crates/agentskit/examples/service_triggers.rs) | `cargo check -p agentskit --features openai,local,triggers --example service_triggers` |
| [session_work](../crates/agentskit/examples/session_work.rs) | `cargo check -p agentskit --features openai --example session_work` |
| [slack_actions](../crates/agentskit/examples/slack_actions.rs) | `cargo check -p agentskit --features openai,slack-actions --example slack_actions` |
| [slack_channel](../crates/agentskit/examples/slack_channel.rs) | `cargo check -p agentskit --features openai,channels --example slack_channel` |
| [spawn_agents](../crates/agentskit/examples/spawn_agents.rs) | `cargo check -p agentskit --features openai,local --example spawn_agents` |
| [vercel_gateway](../crates/agentskit/examples/vercel_gateway.rs) | `cargo check -p agentskit --features macros,vercel --example vercel_gateway` |
| [video_generation](../crates/agentskit/examples/video_generation.rs) | `cargo check -p agentskit --features openai,videos,local --example video_generation` |
| [workspace_heads](../crates/agentskit/examples/workspace_heads.rs) | `cargo check -p agentskit --features local,openai --example workspace_heads` |
| [workspace_policy](../crates/agentskit/examples/workspace_policy.rs) | `cargo check -p agentskit --features openai --example workspace_policy` |

## agentskit-drivers

| Source | Compile |
| --- | --- |
| [anthropic-chat](../crates/drivers/examples/anthropic-chat.rs) | `cargo check -p agentskit-drivers --features anthropic --example anthropic-chat` |
| [chatgpt-login](../crates/drivers/examples/chatgpt-login.rs) | `cargo check -p agentskit-drivers --features chatgpt --example chatgpt-login` |
| [openai-chat](../crates/drivers/examples/openai-chat.rs) | `cargo check -p agentskit-drivers --features openai --example openai-chat` |
| [registry-chat](../crates/drivers/examples/registry-chat.rs) | `cargo check -p agentskit-drivers --features openai --example registry-chat` |

## agentskit-integrations

| Source | Compile |
| --- | --- |
| [openai_decisions_triage](../crates/integrations/examples/openai_decisions_triage.rs) | `cargo check -p agentskit-integrations --features openai-decisions --example openai_decisions_triage` |
| [typesafe_joke_judge](../crates/integrations/examples/typesafe_joke_judge.rs) | `cargo check -p agentskit-integrations --features typesafe --example typesafe_joke_judge` |
| [typesafe_screen_message](../crates/integrations/examples/typesafe_screen_message.rs) | `cargo check -p agentskit-integrations --features typesafe --example typesafe_screen_message` |
| [typesafe_triage](../crates/integrations/examples/typesafe_triage.rs) | `cargo check -p agentskit-integrations --features typesafe --example typesafe_triage` |
