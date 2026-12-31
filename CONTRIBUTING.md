# Contributing to nullcheck

Thanks for helping. Nullcheck stays small, deterministic, and offline.

## Setup

Rust 1.91 or later. `rust-toolchain.toml` selects stable with the
`wasm32v1-none` target. Building the fixture Wasm also needs
[stellar-cli](https://developers.stellar.org/docs/tools/cli) 30 or later.

```bash
cargo test --workspace
```

## Before opening a pull request

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace
# compiled-Wasm job
stellar contract build --package nullcheck-reference-pool
cargo test --features wasm-tests --test reference_wasm
```

Open tasks are described in [docs/wave-issues.md](docs/wave-issues.md).

## Guidelines

- Every new check needs: a stable id (`NC-XXX-NNN`), an invariant sentence, required
  capabilities, a pass test on the fixture, and a mutation test in `tests/mutations.rs`
  (add a fault code to the fixture's `fault-injection` feature if needed).
- Checks must use fresh adapter state and must not print note secrets or raw event bytes.
- No network access, no secrets, no `.env` files. Testnet and local only.
- Use Conventional Commits (`feat:`, `fix:`, `test:`, `docs:`, `ci:`, `chore:`).
- Say `Closes #<issue>` in the pull request description.
- Pin versions you add by reading them from crates.io.

Security issues: see [SECURITY.md](SECURITY.md).
