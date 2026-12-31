# Configuration: features, environment and build settings

Nullcheck has no configuration file and no runtime flags. Configuration is Rust code (the suite and the adapter), two Cargo features, one optional environment variable, and a few pinned build settings. This page lists all of them.

## Cargo features

| Crate | Feature | Default | Effect | Typical use |
|---|---|---|---|---|
| `nullcheck` | `wasm-tests` | off | Compiles `tests/reference_wasm.rs`, which loads the compiled fixture Wasm and runs the suite against it. The feature adds no code to the library itself | CI job `wasm`; local compiled-Wasm verification |
| `nullcheck-reference-pool` | `fault-injection` | off | Adds `set_fault(code)` and the faulty behaviors described in [the fixture page](reference-pool.md#fault-injection-modes), plus two extra event structs | Enabled by `nullcheck`'s `[dev-dependencies]` so `tests/mutations.rs` works. Must never be enabled for a shipped Wasm |

`nullcheck` depends on `soroban-sdk` with its `testutils` feature enabled as a normal dependency, because the adapter runs contracts in a test `Env`. This means the crate is meant for test code and examples, not for inclusion in a contract.

## Environment variables

| Name | Used by | Purpose | Default |
|---|---|---|---|
| `NULLCHECK_REFERENCE_WASM` | `tests/reference_wasm.rs` | Path of the compiled reference pool | `<target dir>/wasm32v1-none/release/nullcheck_reference_pool.wasm`; the target dir is `CARGO_TARGET_DIR` (joined to the manifest directory, so an absolute path is used as is) or `target` |

`.env.example` contains only this name, with an empty value. Nullcheck reads no other variable, needs no credential, and never opens a network connection. The Cargo variables `CARGO_TARGET_DIR`, `CARGO_BUILD_JOBS` and the like affect your build only.

## Suite options (Rust)

| Option | Where | Effect |
|---|---|---|
| Which checks and whether required | `Suite::new`, `Suite::empty`, `require`, `optional` | See [Concepts](../concepts.md#required-and-optional-checks) |
| Adapter | the factory closure passed to `Suite::run` | See [Adapter and capabilities](adapter.md) |

## Adapter options (Rust)

| Option | Method | Default |
|---|---|---|
| Name and version shown in the report | `SorobanAdapter::build(name, version, ..)`, `wasm_adapter(name, version, ..)` | none |
| Runtime label | `Runtime::Native` or `Runtime::Wasm` in `build` | none |
| Documented TTL in ledgers | `documented_ttl_ledgers` argument of `build` or `ttl` of `wasm_adapter` | none |
| Contract registration | the `register` closure | none |
| Proof builder | `with_prover` | the fixture's mock proof rule |
| Verifier backend label | `with_verifier` | `Mock` (becomes `Unconfirmed` after `with_prover`) |
| Event schema | `with_event_schema` | `deposit` (0 topics: `amount`, `commitment`, `root`), `withdraw` (0 topics: `amount`, `nullifier`, `to`) |
| Capabilities | `with_capabilities` | all seven |
| Test environment | `SorobanAdapter::fresh_env()` | sequence 1,000; timestamp 1,700,000,000; `min_persistent_entry_ttl` 4,096; `max_entry_ttl` 6,312,000; all auths mocked; snapshots not written |

## Example command-line arguments

`examples/local_wasm.rs` takes two positional arguments:

| Position | Meaning |
|---|---|
| 1 | Path of the compiled Wasm file |
| 2 | Documented storage lifetime in ledgers (an unsigned 32-bit integer) |

Missing or unparsable arguments print the usage line and exit with status 2. `examples/quickstart.rs` takes none.

## Pinned build settings

| Setting | Value | Where |
|---|---|---|
| `soroban-sdk` | `=30.0.0` | `[workspace.dependencies]` |
| Minimum Rust | 1.91 | `rust-version` in `[workspace.package]` |
| Edition | 2021 | `[workspace.package]` |
| License | Apache-2.0 | `[workspace.package]` and `LICENSE` |
| Toolchain file | stable, target `wasm32v1-none`, components `rustfmt` and `clippy` | `rust-toolchain.toml` |
| Release profile | `opt-level = "z"`, `overflow-checks = true`, `debug = 0`, `strip = "symbols"`, `panic = "abort"`, `codegen-units = 1`, `lto = true` | `[profile.release]`; it shapes the fixture Wasm |
| Resolver | 2 | `[workspace]` |

## Constants

| Constant | Value | Defined in |
|---|---|---|
| `SOROBAN_SDK_VERSION` | `"30.0.0"` | `src/lib.rs` |
| `TTL_THRESHOLD` | `60_000` | `fixtures/reference-pool/src/lib.rs` |
| `TTL_EXTEND_TO` | `120_000` | same |
