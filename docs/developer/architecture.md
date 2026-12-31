# Architecture

Nullcheck is one library crate (`nullcheck`), one synthetic contract crate (`nullcheck-reference-pool`) and a set of tests and examples. This page describes how a run flows through the code and why it is built that way. For signatures, use the [API reference](../reference/api.md).

## The run, step by step

```text
Suite::run(factory)
 |
 |  info = factory().info()                      (one adapter, only for the report header)
 |
 |  for (check_id, required) in suite.checks     (BTreeMap, so CheckId order)
 |     adapter = factory()                       (fresh Env, fresh contract, fresh asset)
 |     missing = check_id.required_capabilities() - adapter.capabilities()
 |     if missing is not empty:
 |         outcome = Unsupported { missing }
 |     else:
 |         outcome = catch_unwind( check_id.run(&adapter) )
 |             Ok(Ok(()))        -> Passed
 |             Ok(Err(Mismatch))  -> Failed { expected, observed }
 |             Err(panic)        -> Failed { "check completes without an unexpected host panic",
 |                                           "unexpected panic in adapter or contract" }
 |     results.push(CheckResult { id, name, invariant, required, outcome })
 |
 +-> Report { adapter: info, results }
        |- render()      plain text
        |- is_success()  no Failed and no required Unsupported
        |- exit_code()   0 or 1
        '- assert_success()  panic with render() unless success
```

Four design decisions follow from the project's requirements:

1. **A factory, not an adapter.** Each check gets an independent ledger, so no check depends on another's state and the order does not matter. The cost is that the factory is called nine times for a full suite (once for the header, once per check).
2. **Capabilities gate checks.** A check never runs against an adapter that did not declare what it needs. Together with the required/optional flag this guarantees that a missing declaration cannot silently remove coverage: the required check is reported `unsupported` and the job fails.
3. **Checks only see the `PoolAdapter` trait.** They never touch `Env` or the contract directly, so a custom adapter can wrap any contract that can be driven through the trait's operations.
4. **Expected versus observed strings.** A check returns `Err(Mismatch { expected, observed })`; the strings describe public values only. The report adds the invariant sentence from the check's metadata.

The panic guard covers only `id.run(&adapter)`. A panic in `factory()` happens outside it and aborts the whole `Suite::run`.

## Modules

### `src/lib.rs`

Defines `Suite` (a `BTreeMap<CheckId, bool>` where the value means *required*), the constant `SOROBAN_SDK_VERSION` (`"30.0.0"`, used in report headers) and re-exports `PoolAdapter`, `SorobanAdapter`, `CheckId`, `CheckResult`, `Outcome` and `Report`. The crate-level doctest is the shortest complete use.

### `src/adapter.rs`

- Data types: `Capability`, `Runtime`, `VerifierBackend`, `AdapterInfo`, `Note`, `Proof`, `Rejection`, `PublicEvent`, `EventSchema`.
- The `PoolAdapter` trait: 19 methods, one of which (`make_note`) has a default implementation.
- `SorobanAdapter`: holds an `Env`, the pool and asset addresses, an `AdapterInfo`, the documented TTL, the capability set, the event schema, a boxed prover closure and a `RefCell<Vec<PublicEvent>>`.
- Helper constructors `reference_native()` and `wasm_adapter(name, version, wasm, ttl)`.

How `SorobanAdapter` implements the trait:

| Concern | Implementation |
|---|---|
| Environment | `fresh_env()` builds `Env::new_with_config` with `capture_snapshot_at_drop: false` (no snapshot files are written), calls `mock_all_auths()`, and sets sequence 1,000, timestamp 1,700,000,000, `min_persistent_entry_ttl` 4,096 and `max_entry_ttl` 6,312,000 |
| Asset | `register_stellar_asset_contract_v2` with a generated admin; `mint` through `StellarAssetClient`; balances through `token::Client::balance` |
| Pool registration | The user closure registers the contract; `build` then calls `init(token)` with `invoke_contract` |
| Calls | `try_invoke_contract::<(), soroban_sdk::Error>`; `Ok(Ok(()))` succeeds, other results become `Rejection { reason }` with a prefix `conversion error`, `contract error` or `host error` |
| Events | After each successful call, `env.events().all().filter_by_contract(pool)`; each XDR event becomes a `PublicEvent` |
| Reads | `invoke_contract` (panics on failure) |
| Ledger time | `advance_ledgers` adds to the sequence number with saturation; `archive_all_state` advances by `max_entry_ttl + 1` |
| TTL | `min_state_ttl` walks `env.to_ledger_snapshot().ledger_entries`, keeps `ContractData` entries of the pool with persistent durability (instance storage is stored this way too), and returns the minimum of `live_until - now` (saturating at 0), or 0 if there are none |
| Invalid proof | The valid proof with the first byte XOR `0xff` (a byte `0` is pushed if the proof is empty) |

### `src/checks/`

`mod.rs` holds `CheckId` (the stable list of checks with `id()`, `name()`, `invariant()`, `required_capabilities()`, the private `run()` dispatch and the constant `ALL`), the public `Mismatch` and `CheckResult` alias, and crate-private helpers used by the check files:

| Helper | Behavior |
|---|---|
| `eq(what, expected, observed)` | `Ok` when equal; otherwise a `Mismatch` formatted `what = <expected:?>` / `what = <observed:?>` |
| `must(what, result)` | Unwraps an operation that has to succeed; a `Rejection` becomes `expected: <what> succeeds`, `observed: <what> rejected: <reason>` |
| `must_reject(what, result)` | Passes only on `Err`; a success becomes `<what> rejected` / `<what> accepted` |
| `snapshot(adapter, notes, accounts)` and `same_state(what, before, after)` | Capture pool balance, root, spent flags of the given notes and balances of the given accounts, and compare two captures |
| `last_event_matches(adapter, kind)` | If the adapter declares `public-events`, the newest event must have this kind and the documented shape; otherwise a no-op |
| `matches_schema(schema, event)` | Kind must be in the schema; topic count and sorted field names must match |

Each check is one file with a `pub(super) fn run(a: &dyn PoolAdapter) -> CheckResult`. The `snapshot` helper never includes secrets: it holds balances, a root (printed as the first four bytes in hex), and spent flags.

### `src/report.rs`

`Outcome`, `CheckResult` (the report row), `Report` with `failed()`, `required_unsupported()`, `is_success()`, `exit_code()`, `assert_success()` and `render()`. `render()` is the only formatter; it writes the header (a `v` is prefixed to the version only when it starts with a digit), one line per check with the label padded to 11 characters, details for failed and unsupported checks, the summary, the two coverage lines and the result.

### `src/conformance.rs`

`Vector`, `Conformance` and `ConformanceError`. `Conformance`'s fields are private and `run` is the only constructor, which is what makes `VerifierBackend::Confirmed` trustworthy as a *statement that vectors were run*. It runs `verify(proof, public_inputs)` for every vector and compares with `valid`; it first refuses sets without at least one valid and one invalid vector (`Incomplete`) and reports the first disagreeing index (`Disagreed { index }`).

## The reference pool

`fixtures/reference-pool/src/lib.rs` is a `#![no_std]` Soroban contract (`ReferencePool`) built as `cdylib` and `rlib`. It models only the observable lifecycle: custody of a SEP-41 token, a chain of roots, spent nullifiers, public events and storage extensions. The [reference pool page](../reference/reference-pool.md) documents its interface, storage, errors and fault switches. It is a library dependency of `nullcheck` so that `reference_native()` can register it natively, and it is built separately to Wasm for the compiled run.

## Why the checks read state independently

Every check obtains balances from the asset contract, roots and spent flags through view functions, and TTLs from the ledger snapshot. It never trusts counters the pool maintains about itself (the fixture exposes `total_deposited` and `total_withdrawn`, which no check uses). A pool that miscounts and a pool that moves the wrong amount are indistinguishable only if the check reads the same wrong number.

## Extension points

| To add | Touch |
|---|---|
| A check | `src/checks/` (see [Adding a check](adding-a-check.md)) |
| A capability | `Capability` (variant, `label`, `all`) in `src/adapter.rs`, then the checks that need it |
| A pool-specific adapter | Implement `PoolAdapter` outside the crate ([guide](../guides/custom-adapter.md)) |
| A verifier backend label | `VerifierBackend` (`label`, `coverage_note`) |
| A fault mode | `fixtures/reference-pool/src/lib.rs` (`mod fault`, behavior) and `tests/mutations.rs` |
| An output format | `src/report.rs`; the fields of `Report` and `CheckResult` are public, so a formatter can also live outside the crate |
