# Nullcheck

[![CI](https://github.com/privyy-bit/nullcheck/actions/workflows/ci.yml/badge.svg)](https://github.com/privyy-bit/nullcheck/actions/workflows/ci.yml)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)

A repeatable CI suite for Soroban privacy-pool contracts. It runs in Soroban's local test environment, against a bundled
reference fixture or your own contract build, and checks accounting, rejected proof input, note and root lifecycle,
public event shape and storage lifetime.

## Why it matters for Stellar

Privacy is one of SDF's 2026 priorities, and several privacy-pool implementations are being built on Soroban
(for example [Stellar Private Payments](https://stellar.org/blog/developers/developer-preview-stellar-private-payments)).
Every one of them needs the same guarantees re-checked after each contract or dependency change: funds are conserved, a bad
proof changes nothing, a used note stays used, events do not leak secrets, and state survives archival.
Nullcheck packages those checks so a maintainer adds them to `cargo test` instead of writing them again.

## Install

Not on crates.io yet. Use it as a git dependency in the crate that holds your pool's tests:

```toml
[dev-dependencies]
nullcheck = { git = "https://github.com/privyy-bit/nullcheck" }
```

Requires Rust 1.91 or later. `rust-toolchain.toml` selects stable with `wasm32v1-none`. Building Wasm with soroban-sdk 30
needs stellar-cli 30 or later.

## Quick start

```sh
cargo run --example quickstart
```

```text
nullcheck report
  adapter : reference-pool (bundled fixture) v0.1.0
  runtime : native
  verifier: mock verifier
  network : local soroban test env (no network access)
  sdk     : soroban-sdk 30.0.0
[passed     ] NC-ACC-001 accounting conservation (required)
[passed     ] NC-DEP-001 deposit behavior (required)
[passed     ] NC-WDR-001 withdrawal behavior (required)
[passed     ] NC-PRF-001 rejected proof input (required)
[passed     ] NC-LIF-001 note and root lifecycle (required)
[passed     ] NC-EVT-001 public event schema (required)
[passed     ] NC-TTL-001 storage TTL lifetime (required)
[passed     ] NC-RST-001 archived state restoration (required)
summary: 8 passed, 0 failed, 0 unsupported (0 required unsupported)
coverage: proof checks use a mock verifier; real proof verification is NOT covered
coverage: native Rust execution; the compiled Wasm is NOT exercised
result  : OK
```

From a test:

```rust
#[test]
fn pool_passes_nullcheck() {
    nullcheck::Suite::new()
        .run(nullcheck::adapter::reference_native) // replace with your adapter
        .assert_success();
}
```

To run against your own compiled pool, build it and use `examples/local_wasm.rs`:

```sh
cargo run --example local_wasm -- path/to/pool.wasm <documented-ttl-ledgers>
```

The contract must expose `init`, `deposit`, `withdraw`, `root`, `is_known_root` and `is_spent` (see `SorobanAdapter`), and
accept the mock proof rule, i.e. a test build with the verifier swapped out. For a real verifier, add `.with_prover(..)`.
A contract with other entry-point names needs its own `PoolAdapter`; the [adapter walkthrough](docs/guides/custom-adapter.md)
shows a complete one.

## Checks

| Id | Check | What it asserts |
|---|---|---|
| NC-ACC-001 | accounting conservation | starting balances + deposits - withdrawals == pool custody, in integer base units |
| NC-DEP-001 | deposit behavior | a valid deposit raises custody by exactly the amount and changes the root |
| NC-WDR-001 | withdrawal behavior | a valid withdrawal pays exactly the amount and marks the note used |
| NC-PRF-001 | rejected proof input | an invalid proof is rejected and leaves balances and pool state unchanged |
| NC-LIF-001 | note and root lifecycle | a used note stays used, double spends and unknown roots are rejected, rejection changes nothing |
| NC-EVT-001 | public event schema | events publish exactly the documented public fields and no note secret material |
| NC-TTL-001 | storage TTL lifetime | state needed for normal operation stays live for the documented storage lifetime |
| NC-RST-001 | archived state restoration | after archival and restoration, used notes stay used, known roots stay known, unspent notes can be withdrawn |

Each check runs on fresh ledger state. Outcomes are `passed`, `failed` or `unsupported`. A required check that the adapter
cannot run fails the job; `Suite::optional` lets it report `unsupported` instead. `Report::exit_code()` is 0 or 1.

## Configuration

| Name | Purpose |
|---|---|
| `NULLCHECK_REFERENCE_WASM` | Path of the compiled reference pool for the `wasm-tests` feature |

## Compatibility

soroban-sdk 30.0.0 (Protocol 30), pinned. Rust 1.91 or later; stellar-cli 30 or later to build Wasm. Runtimes: native and
compiled Wasm. Local test environment only; no network access. Full matrix: [docs/compatibility.md](docs/compatibility.md).

## Testing

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --locked
stellar contract build --package nullcheck-reference-pool
cargo test --locked --features wasm-tests --test reference_wasm
```

`tests/mutations.rs` injects faults into the fixture (skipped proof check, double spend, leaking event field, missing TTL
extension, missing custody, any root accepted, temporary spent markers) and asserts the intended check fails.

## Current limitations

- The bundled verifier is a mock. Reports say so, and real proof verification is not covered until a verifier and published
  conformance vectors are run through `Conformance` (a [Wave issue](docs/wave-issues.md)).
- `SorobanAdapter` calls fixed entry-point names; other pools implement `PoolAdapter`. With `public-events` declared, the
  deposit and withdrawal checks expect event kinds named `deposit` and `withdraw`.
- Deposit authorization is not checked: the adapter mocks all auths.
- The bundled fixture has no cryptographic privacy and must never hold real funds.
- Not audited. Local and testnet use only.

## Documentation

GitBook documentation lives in [docs/](docs/README.md):

| Start here | If you are |
|---|---|
| [Quick start](docs/quickstart.md) | running the suite for the first time |
| [Pool maintainers](docs/guides/maintainers.md) and [Writing an adapter](docs/guides/custom-adapter.md) | integrating your own pool contract |
| [CI engineers](docs/guides/ci-engineers.md) | adding the suite to a pipeline |
| [Security reviewers](docs/guides/reviewers.md) and [Security and scope](docs/security-and-scope.md) | reading a report or judging what it shows |
| [Check catalogue](docs/reference/checks.md), [API](docs/reference/api.md), [reference pool](docs/reference/reference-pool.md) | looking up exact behavior |
| [Developer guide](docs/developer/setup.md) and [Contributors](docs/guides/contributors.md) | changing Nullcheck itself |
| [Compatibility](docs/compatibility.md), [Limitations](docs/limitations.md), [Troubleshooting](docs/troubleshooting.md) | checking versions, gaps and errors |

Open tasks: [docs/wave-issues.md](docs/wave-issues.md).

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). Security reports: [SECURITY.md](SECURITY.md).

## Maintainer

[privyy-bit](https://github.com/privyy-bit)

[![Contributors](https://contrib.rocks/image?repo=privyy-bit/nullcheck)](https://github.com/privyy-bit/nullcheck/graphs/contributors)

## License

Apache-2.0
