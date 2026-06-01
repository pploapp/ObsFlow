# Contributing to ObsFlow

Thank you for your interest in contributing to ObsFlow! This document provides guidelines and instructions for contributing.

## Development Setup

### Prerequisites

- Rust 1.75+ (install via [rustup](https://rustup.rs/))
- Git

### Getting Started

```bash
# Clone the repository
git clone https://github.com/pploapp/ObsFlow.git
cd ObsFlow

# Build
cargo build

# Run tests
cargo test

# Run lints
cargo clippy -- -D warnings
cargo fmt --check

# Run with a sample config
cargo run -- --config config.yaml

# Dry-run (validate config only)
cargo run -- --config config.yaml --dry-run
```

## Development Workflow

1. **Fork** the repository
2. **Create a branch** from `main`: `git checkout -b feat/your-feature`
3. **Make changes** and add tests for your changes
4. **Run tests**: `cargo test`
5. **Run lints**: `cargo clippy -- -D warnings && cargo fmt --check`
6. **Commit** with conventional commits
7. **Push** to your fork
8. **Open a Pull Request** against the `main` branch

## Code Style

- Follow Rust API guidelines: https://rust-lang.github.io/api-guidelines/
- Use `cargo fmt` for formatting
- No `unsafe` code without a safety comment
- No `unwrap()` in production code — use `anyhow::Context` or proper error handling
- Add `#[cfg(test)]` unit tests in each module
- Add integration tests in `tests/` directory
- Document all public APIs with `///` doc comments

## Adding New Components

### New Input (Source)

1. Create `src/inputs/your_input.rs`
2. Implement the `Input` trait with `async fn run()`
3. Register in `src/inputs/mod.rs`
4. Add config variant in `src/config.rs`
5. Wire up in `src/pipeline.rs`
6. Add tests and config examples

### New Transform

1. Create `src/transforms/your_transform.rs`
2. Implement the `Transform` trait with `async fn transform()`
3. Register in `src/transforms/mod.rs`
4. Add config variant in `src/config.rs`
5. Wire up in `src/pipeline.rs`
6. Add tests

### New Output (Sink)

1. Create `src/outputs/your_output.rs`
2. Implement the `Output` trait with `async fn write()`
3. Register in `src/outputs/mod.rs`
4. Add config variant in `src/config.rs`
5. Wire up in `src/pipeline.rs`
6. Add tests

## Commit Messages

We follow [Conventional Commits](https://www.conventionalcommits.org/):

- `feat:` — New feature
- `fix:` — Bug fix
- `docs:` — Documentation changes
- `refactor:` — Code refactoring
- `test:` — Adding or updating tests
- `chore:` — Build or tooling changes

## Pull Request Process

1. Ensure all tests pass (`cargo test`)
2. Ensure clippy passes (`cargo clippy -- -D warnings`)
3. Ensure formatting is correct (`cargo fmt --check`)
4. Update documentation if needed
5. Request review from a maintainer

## Reporting Issues

- Use the [Bug Report](.github/ISSUE_TEMPLATE/bug_report.yml) template for bugs
- Use the [Feature Request](.github/ISSUE_TEMPLATE/feature_request.yml) template for new features
- **Security vulnerabilities**: Please do NOT open public issues. See [SECURITY.md](SECURITY.md).

## License

By contributing, you agree that your contributions will be licensed under the MIT License.