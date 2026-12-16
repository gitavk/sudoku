[private]
default:
    @just --list --unsorted

# Run the game
run:
    cargo run

# Run tests (optional filter, e.g. `just test solver`)
test *args:
    cargo test {{ args }}

# Lint
check:
    cargo clippy

# Format the code
fmt:
    cargo fmt

# Everything that must pass before finishing a task
ci:
    cargo fmt --check
    cargo clippy -- -D warnings
    cargo test

# Enable the git hooks in .githooks/ (run once per clone)
hooks:
    git config core.hooksPath .githooks

# Remove build artifacts
clean:
    cargo clean
