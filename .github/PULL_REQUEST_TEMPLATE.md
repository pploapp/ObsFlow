## Description

<!-- Brief description of what this PR does -->

## Type of Change

- [ ] Bug fix (non-breaking change that fixes an issue)
- [ ] New source (input adapter)
- [ ] New transform
- [ ] New sink (output adapter)
- [ ] Breaking change (fix or feature that would cause existing functionality to not work as expected)
- [ ] Documentation update
- [ ] Performance improvement
- [ ] Refactoring (no functional changes)

## How Has This Been Tested?

- [ ] Unit tests (`cargo test`)
- [ ] Integration tests
- [ ] Manual testing with a test config
- [ ] Benchmark (if performance-related)

## Checklist

- [ ] My code follows the Rust API Guidelines
- [ ] I have performed a self-review of my own code
- [ ] I have added `///` doc comments for all public APIs
- [ ] I have added `#[cfg(test)]` unit tests in the relevant module
- [ ] `cargo clippy -- -D warnings` passes
- [ ] `cargo fmt --check` passes
- [ ] `cargo test` passes
- [ ] No `unsafe` code added (or safety comment if added)
- [ ] Config validation updated if new source/transform/sink added