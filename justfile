default:
    @just --list

check-okf:
    python3 verifiers/okf.py
    python3 -m unittest discover -s verifiers

runner:
    cargo fmt --all --check
    cargo clippy --locked --all-targets -- -D warnings
    cargo test --locked
    cargo package --locked

check: check-okf runner
