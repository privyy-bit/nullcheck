# Quick start

This page takes about five minutes once the dependencies are compiled. You will run the full suite against the bundled fixture, read the report, see a failing report, and then point the suite at a compiled Wasm file. All output below was captured from real runs of this repository.

## Prerequisites

| Requirement | Version | Used for |
|---|---|---|
| Rust (via rustup) | 1.91 or later; `rust-toolchain.toml` selects `stable` and adds the `wasm32v1-none` target plus `rustfmt` and `clippy` | everything |
| stellar-cli | 30.0.0 or later | only to build a contract to Wasm (`stellar contract build`) |
| Network access | none while running checks | the first build downloads crates |

No account, key, RPC endpoint or environment variable is needed to run the native suite.

## 1. Get the code

```sh
git clone https://github.com/privyy-bit/nullcheck
cd nullcheck
```

## 2. Run the tests

```sh
cargo test --workspace --locked
```

The first run compiles `soroban-sdk` and its dependencies and takes several minutes. Subsequent runs take seconds. A passing run ends like this (the captured run had 22 tests in four test binaries plus one doctest; `tests/reference_wasm.rs` runs no tests without its feature; paths are shown as printed on Windows):

```text
     Running tests\capabilities.rs
running 4 tests
test note_debug_never_prints_secret ... ok
test synthetic_notes_are_distinct_and_deterministic ... ok
test optional_unsupported_check_does_not_fail_ci ... ok
test required_check_that_cannot_run_fails_ci ... ok
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out

     Running tests\conformance.rs
running 5 tests
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out

     Running tests\mutations.rs
running 10 tests
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out

     Running tests\reference_native.rs
running 3 tests
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out

   Doc-tests nullcheck
running 1 test
test src\lib.rs - (line 6) ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

What each test binary covers:

| Test file | What it proves |
|---|---|
| `tests/reference_native.rs` | The bundled fixture passes all eight checks natively, the report names the backend and coverage limits, and check order does not matter |
| `tests/mutations.rs` | Each injected fault in the fixture is caught by the intended check, and a failed report carries expected versus observed text and a non-zero exit code |
| `tests/capabilities.rs` | An unsupported required check fails the job, an unsupported optional check does not, and `Note` never prints its secret |
| `tests/conformance.rs` | A report names conformance vectors only after they were run; constant verifiers and one-sided vector sets are refused |
| `tests/reference_wasm.rs` | The compiled-Wasm run; it only exists with `--features wasm-tests` (step 5) |

The doctest in `src/lib.rs` is the two-line integration shown in step 4.

## 3. Run the quickstart example

```sh
cargo run --locked --example quickstart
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

How to read it:

- The first five lines identify exactly what ran: the adapter and its version, the runtime (`native`), the verifier backend (`mock verifier`), the network (always the local test host for bundled adapters) and the SDK version.
- Each check line is `[outcome] id name (required|optional)`. The outcome label is padded to 11 characters.
- `summary:` counts outcomes. The parenthesized number is how many unsupported checks were required, which is what turns a run red.
- The two `coverage:` lines are the honest limits of the run. A green run on the fixture means the lifecycle wiring behaves; it says nothing about a real proof system.
- `result  : OK` is printed when no check failed and no required check was unsupported. The example then exits with `Report::exit_code()`, which is `0` here.

## 4. Use it from your own test

In the crate that holds your pool's tests, add the dependency:

```toml
[dev-dependencies]
nullcheck = { git = "https://github.com/privyy-bit/nullcheck" }
```

and write a test (this is the bundled fixture; replace the adapter factory with your own, see the [maintainer guide](guides/maintainers.md)):

```rust
#[test]
fn pool_passes_nullcheck() {
    nullcheck::Suite::new()
        .run(nullcheck::adapter::reference_native)
        .assert_success();
}
```

`assert_success` panics with the full rendered report if anything failed, which `cargo test` shows. Passing tests hide their output; add `-- --nocapture` and `println!("{}", report.render())` if you want the report in a green run.

## 5. Run against a compiled Wasm

Build the fixture, then run the Wasm integration test. The build needs stellar-cli 30 or later, because soroban-sdk 30 refuses to compile a contract with an older one (with an older CLI the build fails with `soroban-sdk requires stellar-cli v30.0.0+ to build a contract`).

```sh
stellar contract build --package nullcheck-reference-pool
cargo test --locked --features wasm-tests --test reference_wasm -- --nocapture
```

The test reads `target/wasm32v1-none/release/nullcheck_reference_pool.wasm` (under `CARGO_TARGET_DIR` when that variable is set), or the path in `NULLCHECK_REFERENCE_WASM`. The captured output:

```text
running 2 tests
test shipped_wasm_has_no_fault_switch ... ok
nullcheck report
  adapter : reference-pool (compiled wasm) v0.1.0
  runtime : compiled-wasm
  verifier: mock verifier
  network : local soroban test env (no network access)
  sdk     : soroban-sdk 30.0.0
[passed     ] NC-ACC-001 accounting conservation (required)
...
summary: 8 passed, 0 failed, 0 unsupported (0 required unsupported)
coverage: proof checks use a mock verifier; real proof verification is NOT covered
coverage: compiled Wasm executed by the local host VM
result  : OK

test compiled_wasm_fixture_passes_every_required_check ... ok
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

Only the runtime line and its coverage line changed. The second test, `shipped_wasm_has_no_fault_switch`, checks that the string `set_fault` is absent from the compiled file, so the fault switch used by the mutation suite cannot ship.

To run any Wasm that implements the pool interface, use the `local_wasm` example with the path and the number of ledgers your pool documents its state stays live:

```sh
cargo run --locked --example local_wasm -- target/wasm32v1-none/release/nullcheck_reference_pool.wasm 120000
```

The report has the same shape, with `adapter : local pool unversioned` (the example gives the adapter the name `local pool` and the version `unversioned`; the `v` prefix is only added when a version starts with a digit). Run without arguments it prints `usage: local_wasm <pool.wasm> <documented-ttl-ledgers>` and exits with status 2; a file that cannot be read prints `cannot read <path>: <os error>` and also exits with status 2.

## 6. See a failing report

Pass a lifetime the pool does not provide. The fixture extends its state to 120,000 ledgers; claiming 500,000 makes `NC-TTL-001` fail and the process exit with status 1:

```sh
cargo run --locked --example local_wasm -- target/wasm32v1-none/release/nullcheck_reference_pool.wasm 500000
```

```text
[passed     ] NC-LIF-001 note and root lifecycle (required)
[passed     ] NC-EVT-001 public event schema (required)
[failed     ] NC-TTL-001 storage TTL lifetime (required)
    invariant: state needed for normal operation stays live for the documented storage lifetime
    expected : pool state TTL after writing >= 500000 ledgers
    observed : pool state TTL after writing = 120000 ledgers
[passed     ] NC-RST-001 archived state restoration (required)
summary: 7 passed, 1 failed, 0 unsupported (0 required unsupported)
coverage: proof checks use a mock verifier; real proof verification is NOT covered
coverage: compiled Wasm executed by the local host VM
result  : FAIL
```

A failed check prints three extra lines: the invariant the check protects, what was expected and what was observed, in terms of public values only.

## Next steps

- Connect your own pool: [Pool maintainers](guides/maintainers.md).
- Contract uses other function names: [Writing an adapter](guides/custom-adapter.md).
- Put it in CI: [CI engineers](guides/ci-engineers.md).
- Understand every number: [Concepts and worked examples](concepts.md).
- Something failed: [Troubleshooting](troubleshooting.md).
