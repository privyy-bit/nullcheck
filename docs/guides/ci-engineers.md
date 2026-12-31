# CI engineers: run Nullcheck in a pipeline

This guide is for whoever owns the CI configuration of a repository that runs Nullcheck against its pool. It covers the two ways to run the suite, what the exit codes mean, a sample workflow, caching and timing, how to keep reports as build artifacts, and what to do when the job goes red. Maintainers who still need to write the adapter should start with [Pool maintainers](maintainers.md).

## Two ways to run the suite

| Style | How | Exit status on failure | Output |
|---|---|---|---|
| Test | `Suite::new().run(adapter).assert_success()` inside a `#[test]` | `cargo test` exits non-zero (101 for a failed test) | Rendered report is the panic message; hidden for passing tests unless `--nocapture` |
| Binary or example | Build a small `main` like `examples/quickstart.rs`: print `report.render()` and call `std::process::exit(report.exit_code())` | `1` | Report on standard output, always |

`Report::exit_code()` returns `0` when no check failed and every required check ran and passed, and `1` otherwise. The bundled `local_wasm` example additionally exits `2` for bad arguments or an unreadable file, so a wrapper script can tell a usage mistake from a red report.

```rust
// examples/nullcheck_report.rs in your pool's repository
fn main() {
    let report = nullcheck::Suite::new().run(my_pool);
    print!("{}", report.render());
    std::process::exit(report.exit_code());
}
```

Use the test style for the main gate (it fits into the existing `cargo test` job) and the binary style when you want the report in the log and in an artifact even on success.

## What turns the job red

- any check with outcome `failed`;
- any *required* check with outcome `unsupported`.

Nothing else does: an `unsupported` optional check is reported and passes, and a suite with zero checks passes. Review changes to the suite definition (`optional(..)`, `empty()`) in code review with the same care as changes to the contract, because they change what the job guarantees. A useful guard is a second test that asserts the number of results:

```rust
let report = nullcheck::Suite::new().run(my_pool);
assert_eq!(report.results.len(), 8);
report.assert_success();
```

## A sample workflow

This example is based on the workflow that runs in the Nullcheck repository itself (the action names and versions below are the ones it uses). It has not been run against your repository, so adapt names and paths.

```yaml
name: nullcheck

on:
  push:
    branches: [main]
  pull_request:

permissions:
  contents: read

env:
  CARGO_TERM_COLOR: always

jobs:
  native:
    name: Nullcheck (native)
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
        with:
          targets: wasm32v1-none
      - uses: Swatinem/rust-cache@v2
      - name: Run Nullcheck
        run: |
          set -o pipefail
          cargo run --locked --example nullcheck_report | tee nullcheck-report.txt
      # upload nullcheck-report.txt with your CI's artifact action

  wasm:
    name: Nullcheck (compiled Wasm)
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
        with:
          targets: wasm32v1-none
      - uses: Swatinem/rust-cache@v2
      # soroban-sdk 30 refuses to build a contract with an older stellar-cli.
      - uses: stellar/stellar-cli@v30.0.1
      - run: stellar contract build --package my-pool
      - run: cargo test --locked --test nullcheck_wasm -- --nocapture
```

Points to keep:

- `set -o pipefail` makes `tee` not hide the example's exit status.
- `--locked` fails the build when `Cargo.lock` is out of date, so dependency changes are explicit.
- The `stellar-cli` version must be 30.0.0 or later when the contract is built with `soroban-sdk` 30. The error with an older CLI is `soroban-sdk requires stellar-cli v30.0.0+ to build a contract`; it comes from the SDK's build script and fails the Wasm build step, not Nullcheck.
- The Wasm test must run after the build step; it reads the `.wasm` file from disk.
- `permissions: contents: read` is enough: Nullcheck needs no tokens or secrets, and nothing in the job should have any.

## Native and Wasm in one matrix

If you prefer one job definition, the two runs differ only in the build step. Keep them as separate jobs unless build time is small: the native job does not need `stellar-cli` and fails fast.

## Caching and timing

Observed on a developer machine with a warm cache, in the dev profile:

| Step | Time |
|---|---|
| Mutation tests, `tests/mutations.rs` (10 tests, each runs a full suite against a faulted pool) | 2.3 s |
| Native suite against the fixture (`tests/reference_native.rs`, 3 tests) | 0.6 s |
| Compiled-Wasm suite (`tests/reference_wasm.rs`, 2 tests) | 1.0 s |
| The doctest, including its compile | about 12 s |

A cold build compiles `soroban-sdk` and `soroban-env-host` and takes minutes, which is why `Swatinem/rust-cache@v2` is in every job. Cache keys are derived from `Cargo.lock`; commit it.

## Keeping the output safe

Nullcheck's own output never includes a note's secret, nullifier or commitment values or raw event bytes. Failure text contains public values such as balances, counts and field names. Two things are outside its control:

- A panic inside your adapter or contract is caught and reported as `unexpected panic in adapter or contract`, but the default panic hook still writes the panic message and, for Soroban, the host's event log to standard error. If your own prover or contract prints secrets in a panic message, they reach the CI log. Keep synthetic values only.
- Anything your adapter prints.

Keep the job free of secrets (it needs none) and run it on pull requests from forks without special trust.

## When the job fails

1. Open the log and find the first line starting with `[failed` or `[unsupported`.
2. Read the three lines under it: `invariant`, `expected`, `observed`.
3. Look the check up in the [check catalogue](../reference/checks.md), which lists its steps and failure modes.
4. If the message names an adapter problem (`missing capabilities`, `unexpected panic in adapter or contract`, `withdraw rejected: contract error: ...` during setup of a check), see [Troubleshooting](../troubleshooting.md).
5. If a check legitimately cannot apply to the pool, change the suite definition in a reviewed pull request; do not silence the job.

## Pinning and upgrades

- Nullcheck pins `soroban-sdk` to `=30.0.0` and keeps the constant `nullcheck::SOROBAN_SDK_VERSION` in step by hand; the report prints it on the `sdk` line. When you bump your SDK, bump Nullcheck in the same pull request and read the [changelog](../project/changelog.md).
- Pin the git revision of Nullcheck in `Cargo.toml` and update it deliberately.
- A new Nullcheck release can add checks. Because new checks are required by default in `Suite::new()`, an upgrade can turn a green job red. That is the intended behavior; review the new check's [catalogue entry](../reference/checks.md) in the upgrade pull request.
