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

check: check-okf runner boundary framework core guides macros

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
