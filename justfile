run:
    cargo run

test:
    cargo test

check:
    cargo check

lint:
    cargo clippy --all-targets -- -D warnings

fmt:
    cargo fmt --all

qa:
    cargo fmt --all --check
    cargo clippy --all-targets -- -D warnings
    cargo test
