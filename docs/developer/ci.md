# How CI works

The workflow is `.github/workflows/ci.yml`. It runs on every push to `main` and on every pull request, with `permissions: contents: read` and `CARGO_TERM_COLOR: always`. It has two jobs, `native` and `wasm`, both on `ubuntu-latest`. They do not depend on each other and run in parallel. No job uses secrets or network services other than downloading actions, crates and tools.

## Job `native`: fmt, clippy, native tests

| Step | Command or action | What it protects |
|---|---|---|
| Checkout | `actions/checkout@v4` | |
| Toolchain | `dtolnay/rust-toolchain@stable` with `components: rustfmt, clippy` and `targets: wasm32v1-none` | Uses the latest stable Rust; the repository requires 1.91 or later |
| Cache | `Swatinem/rust-cache@v2` | Cuts the Soroban host build from minutes to seconds on warm runs |
| Format | `cargo fmt --all --check` | Formatting of both crates, tests and examples |
| Lint | `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | Warnings are errors. `--all-features` compiles `tests/reference_wasm.rs` (feature `wasm-tests`) and the fixture's `fault-injection` code |
| Test | `cargo test --workspace --locked` | Unit tests (none), the four integration test binaries that run without Wasm, the doctest, and `--locked` guards the lockfile |
| Example | `cargo run --locked --example quickstart` | The quickstart still builds, runs and exits `0`. A failing report makes the example exit `1` and fails the job |

This job also compiles `tests/reference_wasm.rs` through clippy but does not run it: without the `wasm-tests` feature `cargo test` builds the file with no tests in it.

## Job `wasm`: compiled-Wasm fixture

| Step | Command or action | What it protects |
|---|---|---|
| Checkout, toolchain, cache | as above, toolchain with `targets: wasm32v1-none` only | |
| stellar-cli | `stellar/stellar-cli@v30.0.1` | Installs a CLI that `soroban-sdk` 30 accepts. The comment in the workflow records why: the SDK's build script refuses older CLIs |
| Build the fixture Wasm | `stellar contract build --package nullcheck-reference-pool` | The fixture still compiles to `wasm32v1-none` with the contract's release profile. Output: `target/wasm32v1-none/release/nullcheck_reference_pool.wasm` |
| Suite against the Wasm | `cargo test --locked --features wasm-tests --test reference_wasm -- --nocapture` | All eight checks pass on the compiled artifact in the host VM; the artifact contains no `set_fault` |
| Local-Wasm example | `cargo run --locked --example local_wasm -- target/wasm32v1-none/release/nullcheck_reference_pool.wasm 120000` | The standalone entry point works against a Wasm file and the documented TTL `120000` (the value of `TTL_EXTEND_TO`) |

## Running the same checks locally

```sh
# job: native
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --locked
cargo run --locked --example quickstart

# job: wasm (needs stellar-cli 30+)
stellar contract build --package nullcheck-reference-pool
cargo test --locked --features wasm-tests --test reference_wasm -- --nocapture
cargo run --locked --example local_wasm -- target/wasm32v1-none/release/nullcheck_reference_pool.wasm 120000
```

## Reading a CI failure

| Failing step | Usual cause | Fix |
|---|---|---|
| Format | Unformatted code | `cargo fmt --all` |
| Lint | A clippy warning, or code only compiled with `--all-features` | Run the exact lint command locally |
| Test | A check or test regressed; `cargo test` prints the rendered report for `assert_success` failures | Read the failing `[failed]` line, see [Reading a failure](../guides/maintainers.md#reading-a-failure) |
| Example | The report is red, or the example does not build | Run `cargo run --locked --example quickstart` |
| Build the fixture Wasm | Contract does not compile for `wasm32v1-none`, or the CLI is older than 30 | Fix the contract; check the pinned `stellar/stellar-cli` version |
| Suite against the Wasm | The artifact behaves differently from native, or the file path changed | Compare with the native run of the same check |
| `--locked` error | `Cargo.lock` is stale | Update and commit it |

## Changing CI

- Keep both jobs in step with the commands in [CONTRIBUTING](../project/contributing.md), the README and this page.
- When the SDK version changes, update the `stellar/stellar-cli` action version, `SOROBAN_SDK_VERSION`, the workspace pin and the [compatibility page](../compatibility.md) together.
- Do not add steps that need secrets or a live network. The tool's guarantee is that it runs offline.
- Pin new actions to a major version or release you have looked up; do not guess versions.
