# Setup and environment

Rust 1.91 or later. `rust-toolchain.toml` selects stable with `wasm32v1-none`.

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --locked
cargo run --locked --example quickstart
```

Compiled-Wasm job (needs stellar-cli 30 or later for soroban-sdk 30):

```sh
stellar contract build --package nullcheck-reference-pool
cargo test --locked --features wasm-tests --test reference_wasm
```

| Variable | Purpose |
|---|---|
| `NULLCHECK_REFERENCE_WASM` | Path of the compiled reference pool for the `wasm-tests` feature |

soroban-sdk is pinned to 30.0.0. No network access is needed.
