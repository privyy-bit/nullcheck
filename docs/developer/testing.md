# Testing: native, compiled Wasm and the mutation suite

Nullcheck tests itself in three layers. This page explains what each layer proves and how to run it.

## Native runs

`cargo test --workspace --locked` registers `nullcheck_reference_pool::ReferencePool` directly in the Soroban test host (`env.register(ReferencePool, ())`). Native execution is fast and gives readable Rust backtraces, but it does not run the compiled contract: no Wasm VM, no host-side conversion of the real artifact, and no VM cost accounting. The report says so on its second coverage line: `native Rust execution; the compiled Wasm is NOT exercised`.

| Test file | Tests |
|---|---|
| `tests/reference_native.rs` | `bundled_fixture_passes_every_required_check` (all 8 results present and `Passed`, runtime `Native`); `report_names_backend_and_coverage_limits` (the text contains `mock verifier`, the NOT-covered sentence and `NC-ACC-001`); `checks_are_independent_of_order` (suite built in reverse order still passes) |
| `tests/capabilities.rs` | `required_check_that_cannot_run_fails_ci`, `optional_unsupported_check_does_not_fail_ci`, `note_debug_never_prints_secret`, `synthetic_notes_are_distinct_and_deterministic`. Defines a wrapper adapter that hides `ttl-advance` |
| `tests/conformance.rs` | `agreeing_verifier_is_recorded_in_the_report`, `constant_verifiers_are_refused`, `one_sided_vector_sets_are_refused`, `custom_prover_is_reported_as_unconfirmed`, `wrong_prover_fails_the_withdrawal_checks`. The vectors are toy values that test the gate and are not proof vectors |
| doctest in `src/lib.rs` | The two-line integration used in the README |

## Compiled-Wasm runs

`tests/reference_wasm.rs` exists only with `--features wasm-tests`. It reads the compiled fixture and registers the bytes with `env.register(wasm, ())` through `wasm_adapter`, then runs the full suite.

```sh
stellar contract build --package nullcheck-reference-pool
cargo test --locked --features wasm-tests --test reference_wasm -- --nocapture
```

Two tests:

- `compiled_wasm_fixture_passes_every_required_check` asserts the runtime is `Wasm`, that all results are `Passed`, and that the suite succeeds.
- `shipped_wasm_has_no_fault_switch` asserts that the bytes `set_fault` appear nowhere in the file, which would mean the `fault-injection` feature leaked into the release artifact.

The Wasm is located through `NULLCHECK_REFERENCE_WASM` if set, otherwise `<CARGO_TARGET_DIR or target>/wasm32v1-none/release/nullcheck_reference_pool.wasm`. If the file is missing the test panics with `build the Wasm first (<path>): <error>`.

Why a separate Wasm job: native and Wasm builds of the same Rust can differ (integer width handling, host function availability, argument conversion, resource limits). The Wasm run is the only layer that exercises the artifact you would deploy. The checks are identical; only the registration differs.

## The mutation suite

`tests/mutations.rs` answers the question "would the suite notice a broken pool?". It builds the bundled adapter, then turns on one fault in the contract through the test-only entry point `set_fault(code)`:

```rust
fn faulty(code: u32) -> SorobanAdapter {
    let a = nullcheck::adapter::reference_native();
    let env: &Env = a.env();
    let args: soroban_sdk::Vec<soroban_sdk::Val> = (code,).into_val(env);
    env.invoke_contract::<()>(a.pool_address(), &Symbol::new(env, "set_fault"), args);
    a
}
```

Because the suite builds a new adapter for every check, the factory closure applies the fault to each. `failed_ids(code)` runs the suite, asserts that it is not successful, and returns the ids of failed checks. The tests then assert that the intended check is among them.

| Test | Fault | Assertion |
|---|---|---|
| `no_fault_is_clean` | `NONE` (0) | the suite succeeds with the switch present but off |
| `accepting_any_proof_is_caught` | `SKIP_PROOF` (1) | `NC-PRF-001` failed |
| `double_spend_is_caught` | `DOUBLE_SPEND` (2) | `NC-LIF-001` failed |
| `leaky_event_is_caught` | `LEAKY_EVENT` (3) | `NC-EVT-001` failed |
| `missing_ttl_extension_is_caught` | `NO_TTL` (4) | `NC-TTL-001` failed |
| `missing_custody_is_caught` | `NO_CUSTODY` (5) | `NC-ACC-001` failed |
| `unknown_root_is_caught` | `ANY_ROOT` (6) | `NC-LIF-001` failed |
| `temporary_spent_markers_are_caught_by_restoration` | `TEMP_SPENT` (7) | the failed ids are exactly `[NC-RST-001]` |
| `undocumented_event_topic_is_caught` | `LEAKY_TOPIC` (8) | `NC-EVT-001` and `NC-DEP-001` failed |
| `failed_report_has_nonzero_exit_and_expected_vs_observed` | `DOUBLE_SPEND` | `exit_code()` is 1 and the text contains `expected`, `observed` and `result  : FAIL` |

The [reference pool page](../reference/reference-pool.md#fault-injection-modes) shows the report each fault produces.

What the mutation suite means, and does not: it demonstrates that every property the checks name can be violated in a pool and that the matching check reports it, for the bundled fixture and adapter. It is evidence about the checks, not about any particular pool, and it covers eight hand-picked faults, not all possible defects.

## Adding to the layers

| You changed | Add or update |
|---|---|
| A check | Mutation test, `reference_native` result count, [checks reference](../reference/checks.md) |
| Report text | `tests/reference_native.rs` assertions if they mention the text, README and [Quick start](../quickstart.md) samples |
| The fixture's behavior | All three layers; rebuild the Wasm |
| Adapter options | A test in `tests/capabilities.rs` or `tests/conformance.rs` |

## Running a subset

```sh
cargo test --locked --test mutations                       # one file
cargo test --locked --test mutations double_spend          # one test by name filter
cargo test --locked --test reference_native -- --nocapture # show the printed report
```

Each mutation test runs the full suite against a faulted pool; the ten take about two seconds in total in the dev profile.
