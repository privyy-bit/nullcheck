# Wave issues

Open tasks, each sized for one contributor in a one-week Wave sprint.
Points: Trivial 100, Medium 150, High 200.

Every task starts from the same setup and must keep CI green:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --locked
```

`scripts/create-issues.sh` turns each `## ` section of this page into a GitHub
issue, so keep the layout: a commit-style title, the `Complexity` and `Type`
lines, then `### Summary`, `### Acceptance Criteria` and `### Tech Stack`.

---

## feat(verifier): real proof verifier with pinned conformance vectors

- Complexity: High
- Type: feature

### Summary

Reports for the bundled fixture say real proof verification is not covered. `Conformance` can record a vector run, but no real verifier or vector set is shipped. Add a fixture whose `withdraw` verifies a Groth16 proof, a small vector file from a published source with its commit and licence recorded, and an adapter that uses `with_prover` and `VerifierBackend::Confirmed`.

Affected files: `fixtures/` (new Groth16 verifier fixture on the BN254 or BLS12-381 host functions, plus vectors), `src/conformance.rs`, `tests/`.

### Acceptance Criteria

- [ ] Valid vectors are accepted and invalid ones rejected by the same on-chain verification code the adapter runs; the report names the source and counts; the suite passes against the new fixture; README coverage section updated.
- [ ] `cargo fmt`, `clippy` and `cargo test --workspace` pass

Test command: `cargo test --workspace`

### Tech Stack

Rust, soroban-sdk 30

---

## feat(checks): check that a proof is bound to its recipient

- Complexity: Medium
- Type: feature

### Summary

If a proof does not commit to the recipient, anyone who sees a pending withdrawal can redirect it. The mock proof does not bind the recipient and no check looks for this. Pass the recipient into proof construction, include it in the mock rule, and add check `NC-BND-001` behind its own capability: a proof made for one recipient must be rejected for another, with no state change.

Affected files: `src/adapter.rs` (`valid_proof`), `src/checks/`, `fixtures/reference-pool/src/lib.rs`, `tests/mutations.rs`.

### Acceptance Criteria

- [ ] Passes on the fixture; a new fault that ignores the recipient is caught by `NC-BND-001`.
- [ ] `cargo fmt`, `clippy` and `cargo test --workspace` pass

Test command: `cargo test --workspace`

### Tech Stack

Rust, soroban-sdk 30

---

## feat(checks): check deposit authorization

- Complexity: Medium
- Type: feature

### Summary

`SorobanAdapter::fresh_env` calls `mock_all_auths`, so a pool that forgets `from.require_auth()` still passes every check. Add an adapter hook that reports which addresses authorized the last deposit (`env.auths()` in soroban-sdk testutils) and a check that `from` is among them for the deposit invocation itself.

Affected files: `src/adapter.rs`, new file in `src/checks/`, `fixtures/reference-pool/src/lib.rs`, `tests/mutations.rs`.

### Acceptance Criteria

- [ ] Passes on the fixture; a fault that skips `require_auth` and moves funds by allowance is caught.
- [ ] `cargo fmt`, `clippy` and `cargo test --workspace` pass

Test command: `cargo test --workspace`

### Tech Stack

Rust, soroban-sdk 30

---

## feat(adapter): configurable entry-point names in SorobanAdapter

- Complexity: Medium
- Type: feature

### Summary

`SorobanAdapter` only calls `init`, `deposit`, `withdraw`, `root`, `is_known_root` and `is_spent`. Pools with other names must implement all of `PoolAdapter`. Add an `Interface` struct holding the six names, defaulting to the current ones, and a builder that applies it before `init` is called.

Affected files: `src/adapter.rs`, `fixtures/`, `tests/reference_wasm.rs`, `examples/local_wasm.rs`, README.

### Acceptance Criteria

- [ ] A fixture built with renamed entry points passes the whole suite; default behavior is unchanged.
- [ ] `cargo fmt`, `clippy` and `cargo test --workspace` pass

Test command: `cargo test --workspace`

### Tech Stack

Rust, soroban-sdk 30

---

## feat(checks): amount boundary checks

- Complexity: Medium
- Type: feature

### Summary

`NC-ACC-001` uses four positive amounts. No check shows that zero or negative amounts are rejected, or exercises very large ones. Assert that deposits and withdrawals of `0`, `-1` and `i128::MIN` are rejected without state change, and add deposits near `i64::MAX` the Stellar Asset Contract can hold for a contract balance.

Affected files: `src/checks/accounting.rs`, `fixtures/reference-pool/src/lib.rs`, `tests/mutations.rs`.

### Acceptance Criteria

- [ ] Passes on the fixture; a fault that accepts a zero amount is caught.
- [ ] `cargo fmt`, `clippy` and `cargo test --workspace` pass

Test command: `cargo test --workspace`

### Tech Stack

Rust, soroban-sdk 30

---

## feat(report): machine-readable JSON report

- Complexity: Medium
- Type: feature

### Summary

`Report::render` is plain text, which CI dashboards cannot parse. Add `Report::to_json` with a documented, versioned schema covering adapter info, coverage notes and every result. Note secrets and raw event bytes must not appear.

Affected files: `src/report.rs`, `examples/`, README.

### Acceptance Criteria

- [ ] A test parses the output with `serde_json` (dev dependency) for a passing and a failing run and checks that no note secret appears.
- [ ] `cargo fmt`, `clippy` and `cargo test --workspace` pass

Test command: `cargo test --workspace`

### Tech Stack

Rust, soroban-sdk 30

---

## feat(checks): check event field types

- Complexity: Medium
- Type: feature

### Summary

`NC-EVT-001` compares topic counts and field names, not types. A field that keeps its name but starts carrying a different value passes. Record the XDR `ScVal` type of each field, including the byte length of `Bytes`, and compare it with the documented type.

Affected files: `src/adapter.rs` (`PublicEvent`, `EventSchema`), `src/checks/mod.rs` (`matches_schema`), `fixtures/reference-pool/src/lib.rs`.

### Acceptance Criteria

- [ ] A fault that publishes a field with another type is caught; failure text names types only, never values.
- [ ] `cargo fmt`, `clippy` and `cargo test --workspace` pass

Test command: `cargo test --workspace`

### Tech Stack

Rust, soroban-sdk 30

---

## test(checks): check duplicate commitment rejection

- Complexity: Trivial
- Type: test

### Summary

The fixture rejects a repeated commitment, but no check asserts it, so a regression would pass. Deposit the same note twice, require the second call to be rejected with balances and root unchanged.

Affected files: `src/checks/lifecycle.rs`, `fixtures/reference-pool/src/lib.rs`, `tests/mutations.rs`, README check table.

### Acceptance Criteria

- [ ] Passes on the fixture; a fault that allows the duplicate is caught by `NC-LIF-001`.
- [ ] `cargo fmt`, `clippy` and `cargo test --workspace` pass

Test command: `cargo test --workspace`

### Tech Stack

Rust, soroban-sdk 30

---

## test(readme): keep the README report sample in step with the code

- Complexity: Trivial
- Type: test

### Summary

The sample output in the README is pasted by hand and can drift. Add a test that renders the bundled-fixture report and compares it with the fenced block in `README.md`.

Affected files: `tests/`, README.

### Acceptance Criteria

- [ ] The test fails with a readable diff when either side changes; it passes on Linux and Windows line endings.
- [ ] `cargo fmt`, `clippy` and `cargo test --workspace` pass

Test command: `cargo test --workspace`

### Tech Stack

Rust, soroban-sdk 30
