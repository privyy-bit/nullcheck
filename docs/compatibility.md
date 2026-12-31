# Compatibility

Versions come from `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml` and `.github/workflows/ci.yml` at version 0.1.0 of Nullcheck. "Verified locally" lists what was actually run while writing this documentation.

## Matrix

| Component | Version | Source |
|---|---|---|
| Nullcheck | 0.1.0 (pre-1.0) | `[workspace.package]` |
| `soroban-sdk` | `=30.0.0` (exact pin) | `[workspace.dependencies]`; `SOROBAN_SDK_VERSION` |
| `soroban-env-host` and related env crates | 30.0.1 | `Cargo.lock` |
| `stellar-xdr` | 30.0.0 | `Cargo.lock` |
| Stellar protocol | 30, as shipped with `soroban-sdk` 30 | README |
| Rust (minimum) | 1.91 | `rust-version` |
| Rust (CI) | latest `stable` via `dtolnay/rust-toolchain@stable` | `ci.yml` |
| Wasm target | `wasm32v1-none` | `rust-toolchain.toml`, `ci.yml` |
| stellar-cli (to build Wasm) | 30.0.0 or later; CI installs v30.0.1 with `stellar/stellar-cli@v30.0.1` | `ci.yml`; SDK build script |
| Edition | 2021 | `[workspace.package]` |
| License | Apache-2.0 | `LICENSE` |
| CI runner | `ubuntu-latest` | `ci.yml` |
| CI actions | `actions/checkout@v4`, `Swatinem/rust-cache@v2`, `dtolnay/rust-toolchain@stable`, `stellar/stellar-cli@v30.0.1` | `ci.yml` |

## Runtimes and backends

| Dimension | Supported | Reported as |
|---|---|---|
| Native execution (Rust registered in the host) | yes | `runtime : native` |
| Compiled Wasm in the host VM | yes (`wasm_adapter`, `local_wasm`, `wasm-tests`) | `runtime : compiled-wasm` |
| Mock verifier | yes (bundled) | `verifier: mock verifier` |
| Adapter-supplied prover | yes (`with_prover`) | `verifier: adapter-supplied prover (unconfirmed)` |
| Conformance vectors | the gate exists (`Conformance`); no vectors or upstream verifier are bundled | `verifier: conformance vectors from <source> (...)` |
| Network (testnet, mainnet, Quickstart) | no. Local test environment only | `network : local soroban test env (no network access)` |
| Real zero-knowledge verification | not covered | `real proof verification is NOT covered` |

## Contract interface and assumptions

| Item | Requirement |
|---|---|
| Entry points for `SorobanAdapter` | `init`, `deposit`, `withdraw`, `root`, `is_known_root`, `is_spent`, with the signatures in [Adapter and capabilities](reference/adapter.md#required-contract-interface) |
| Asset | A SEP-41 token; the adapter creates a Stellar Asset Contract |
| Amount type | `i128` base units |
| Hash and identifier size | 32-byte values (`BytesN<32>`) for commitments, nullifiers and roots |
| Root policy | Every root the pool produced stays valid |
| Events | Published by the pool with the first topic a symbol and data a map of named fields |
| Storage | State needed to operate in instance or persistent storage |

## Verified locally

| What | Result |
|---|---|
| Host | Windows 11, MSVC toolchain, rustc 1.99.1 |
| `cargo fmt --all --check` | passed |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | passed |
| `cargo test --workspace --locked` | 22 tests and 1 doctest passed |
| `cargo run --locked --example quickstart` | 8 passed, `result  : OK` |
| `cargo test --locked --features wasm-tests --test reference_wasm` | 2 tests passed, using a previously built fixture Wasm |
| `cargo run --locked --example local_wasm -- <wasm> 120000` and `... 500000` | `OK` and `FAIL` as documented |
| `stellar contract build` | not run: the available stellar-cli there was version 27.1.0, which `soroban-sdk` 30 rejects (`soroban-sdk requires stellar-cli v30.0.0+ to build a contract`). The Wasm file used came from an earlier build of the same fixture source |
| The workflow on GitHub Actions | not run as part of this verification |

## Upgrading the SDK

A change of `soroban-sdk` major version is a coordinated change: the workspace pin, `SOROBAN_SDK_VERSION`, the CI `stellar-cli` version, the Rust minimum if the SDK requires it, the fixture (event and storage APIs change between majors), this page and the README. [Release checklist](developer/release.md) lists the places.

Your pool and Nullcheck must resolve to the same `soroban-sdk` version, because `Env`, `Address` and `BytesN` are distinct types in each version. Use `cargo tree -d` to look for duplicates.
