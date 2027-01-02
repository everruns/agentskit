default:
    @just --list

check-okf:
    python3 verifiers/okf.py
    python3 -m unittest discover -s verifiers

runner:
    cargo fmt --all --check
    cargo clippy --locked -p agentskit-runner --all-targets -- -D warnings
    cargo test --locked -p agentskit-runner
    cargo package --locked -p agentskit-runner

check: check-okf runner boundary framework core guides macros reference adapters catalog

boundary:
    python3 verifiers/boundary.py

framework:
    cargo fmt --all --check
    cargo test --locked -p framework-consumer
    cargo test --locked -p agentskit --lib --test facade --test idempotency --test host

core:
    cargo test --locked -p agentskit-core --features actor-runtime,host,agent-package,agent-package-fs --lib --test agent_package

# Qualify against a clean export of the standalone daemon.
agentd checkout:
    python3 verifiers/agentd.py {{quote(checkout)}}

guides:
    python3 verifiers/docs.py
    cargo check --locked -p 'example-*' --features example-bike-shop/openai
    cargo run --locked -p example-hello
    cargo run --locked -p example-custom-host
    cargo run --locked -p example-coding-agent

macros:
    cargo test --locked -p agentskit --test trybuild

reference:
    RUSTDOCFLAGS="-D rustdoc::broken_intra_doc_links -D rustdoc::private_intra_doc_links -D rustdoc::bare_urls" cargo doc --locked --workspace --lib --no-deps
    cargo test --locked -p agentskit --doc

catalog:
    python3 verifiers/examples.py --check

# Mock Daytona v0/v2 and the search adapters without provider credentials.
sandbox:
    cargo test --locked -p agentskit-integrations --features daytona-test-util,brave-search,duckduckgo --lib --test daytona_api_call_labels_and_tracking --test daytona_plugin_registration --test daytona_session_sandbox_provider --test daytona_tool_integration --test daytona_tool_narration

adapters: sandbox
    cargo test --locked -p agentskit-llm-tests
    cargo test --locked -p agentskit-drivers --features meta,anthropic,openai,openrouter,gemini --lib --test gemini_chat_wire --test anthropic_chat_wire --test openrouter_request_wire --test web_citations_wire
    cargo test --locked -p agentskit --test service_parity --test hosted_sessions
    cargo test --locked -p example-events
    cargo run --locked -p example-events
    cargo run --locked -p example-providers
    cargo run --locked -p example-extensions
    cargo run --locked -p agentskit --example mount_fs_workspace

event-schema:
    WRITE_EVENT_SCHEMA=1 cargo test --locked -p example-events --test schema

live-build:
    cargo build --locked -p agentskit-llm-tests -p example-providers

live: live-build
    python3 verifiers/live.py all

live-provider provider: live-build
    python3 verifiers/live.py {{quote(provider)}}

live-full: live-build
    python3 verifiers/live.py all --full
