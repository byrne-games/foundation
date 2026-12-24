# List the available commands.
default:
    @just --list

# Install the development tools and Git hooks.
setup:
    cargo install --locked cargo-binstall
    cargo binstall --no-confirm bacon cargo-deny cargo-nextest prek taplo-cli typos-cli
    prek install

# Check formatting, lints and dependencies.
lint:
    prek run --all-files
    CARGO_BUILD_WARNINGS=deny cargo clippy --workspace --all-targets --locked -- -D warnings
    cargo deny --locked check licenses bans sources

# Run all the tests.
test:
    cargo nextest run --workspace --locked --no-tests=pass
    cargo test --workspace --doc --locked

# Run everything CI runs.
check: lint test
