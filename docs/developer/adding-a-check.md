# Adding a check

A check is a function that drives a `PoolAdapter` through a scenario and returns `Ok(())` or a `Mismatch`. This page lists every place that must change, in order, with the helpers you can use. It assumes you have a [green baseline](setup.md).

## Requirements for every check

From [CONTRIBUTING](../project/contributing.md) and the existing checks:

1. A stable identifier `NC-XXX-NNN`: three letters for the area and a three-digit number. Never reuse or renumber an id; ids appear in user CI logs.
2. One invariant sentence that reads correctly after the words "The check asserts that". It is printed with every failure.
3. A list of required capabilities, as small as the check allows.
4. A scenario that runs on the fresh adapter handed to it, with synthetic notes and amounts only.
5. A pass test on the fixture (the whole suite already runs it via `reference_native`).
6. A mutation test: a fault in the fixture that the check must catch.
7. No note secrets, no raw event bytes and no unrelated state in failure text.
8. Documentation: README table, the [checks reference](../reference/checks.md), the changelog.

## Step 1: write the scenario

Create `src/checks/<name>.rs`. Every file starts with `use super::*;` and exposes `pub(super) fn run(a: &dyn PoolAdapter) -> CheckResult`. This is the shape of the existing withdrawal check:

```rust
use super::*;

pub(super) fn run(a: &dyn PoolAdapter) -> CheckResult {
    let user = a.new_funded_account(1_000);
    let to = a.new_funded_account(0);
    let note = a.make_note(2);
    must("deposit", a.deposit(&user, 1_000, &note))?;
    let root = a.current_root();
    let pool_before = a.pool_balance();

    let proof = a.valid_proof(&note, root, 1_000);
    must("withdraw", a.withdraw(&to, 1_000, &note, root, proof))?;

    eq("recipient balance", 1_000, a.balance_of(&to))?;
    eq("pool custody", pool_before - 1_000, a.pool_balance())?;
    if !a.is_spent(&note) {
        return Err(mismatch("note marked used", "note not marked used"));
    }
    last_event_matches(a, "withdraw")
}
```

Helpers available through `use super::*;`:

| Helper | Use it for |
|---|---|
| `must(what, result)` | A setup or follow-up operation that has to succeed. If it does not, the check fails with `expected: <what> succeeds` and the rejection reason |
| `must_reject(what, result)` | An operation that has to be refused |
| `eq(what, expected, observed)` | Comparing values (`PartialEq + Debug`). Values appear in the report, so only compare public data |
| `mismatch(expected, observed)` | A custom failure |
| `snapshot(a, &[&note..], &[&account..])` and `same_state(what, &before, &after)` | Proving that a rejected operation changed nothing |
| `last_event_matches(a, kind)` | Event kind and shape of the newest event, skipped if the adapter lacks `public-events` |
| `matches_schema(&schema, &event)` | Checking one event against the documented schema |

Conventions used by the existing checks: use distinct note seeds (taken: 1, 2, 3, 10, 11, 20, 30, 31, 40, 41 and 100 to 103); compare balances read from the asset, not pool counters; fund accounts with exactly what the scenario needs; make a rejected operation's `before` snapshot after all setup; after rejection prove the pool still works by performing the valid operation.

Avoid reading `a.public_events()` for anything but event checks, and never format `note.secret`, `note.nullifier` or `note.commitment` into a string.

## Step 2: register the check

In `src/checks/mod.rs`:

1. `mod <name>;` with the others.
2. Add the variant to `enum CheckId`. Its position decides the run order, because `CheckId` derives `Ord` and `Suite` stores checks in a `BTreeMap`.
3. Update `CheckId::ALL`: the array length (`[CheckId; 8]` becomes `9`) and the list.
4. Add the match arms in `id()`, `name()`, `invariant()`, `required_capabilities()` and `run()`.

Example arms:

```rust
CheckId::MyCheck => "NC-XYZ-001",
CheckId::MyCheck => "my check name",
CheckId::MyCheck => "one sentence stating the invariant",
CheckId::MyCheck => &[Deposit, Withdraw, NoteState],
CheckId::MyCheck => my_check::run(a),
```

`Suite::new()` iterates `CheckId::ALL`, so a new check is required by default for everybody the next time they update. Say so in the changelog.

## Step 3: add a capability if you need one

Only if the existing seven do not describe what the check needs:

1. Add a variant to `Capability` in `src/adapter.rs`, extend `label()` (the lowercase hyphenated name printed in reports) and `all()`.
2. Add the operation to `PoolAdapter`. Prefer a provided method with a default implementation, so adapters outside the repository keep compiling (the way `make_note` is provided). The test wrapper in `tests/capabilities.rs` implements the whole trait explicitly and needs updating if you add a required method.
3. Implement it in `SorobanAdapter`.
4. If the capability must be provided by the contract, document the entry point in the `SorobanAdapter` documentation and in the [adapter reference](../reference/adapter.md).

## Step 4: add a fault to the fixture

In `fixtures/reference-pool/src/lib.rs`:

1. Add `pub const MY_FAULT: u32 = 9;` (next free number) with a doc comment to `pub mod fault`.
2. Read it with `fault(&env) == fault::MY_FAULT` at the place where the contract should misbehave. The `fault` function reads storage only under the `fault-injection` feature and returns `0` otherwise, so the shipped Wasm cannot misbehave. If you need a new event shape or a type that only exists for the fault, gate it with `#[cfg(feature = "fault-injection")]`, as `LeakyDepositEvent` is. Note the existing comment on the `Fault` storage key: the `#[contracttype]` enum variant itself cannot be feature-gated.
3. Do not add a public entry point. `set_fault` already exists under the feature.

## Step 5: add the mutation test

In `tests/mutations.rs`:

```rust
#[test]
fn my_fault_is_caught() {
    assert!(failed_ids(fault::MY_FAULT).contains(&CheckId::MyCheck.id()));
}
```

`failed_ids` also asserts that the suite as a whole is not successful. If the fault should be caught by exactly one check, assert the exact list as `temporary_spent_markers_are_caught_by_restoration` does.

## Step 6: update tests and docs

- `tests/reference_native.rs` asserts `report.results.len() == 8`; update the number.
- `README.md`: the check table and the sample output.
- `docs/reference/checks.md`: a new section with the id, invariant, capabilities, scenario, inputs, failure modes and the mutation that catches it.
- `docs/quickstart.md` and `docs/concepts.md`: the sample output and any "eight checks" wording (search the repository for `eight` and `8 passed`).
- `CHANGELOG.md` and `docs/project/changelog.md`.
- If the check closes a task, remove or reword it in `docs/wave-issues.md` while keeping the section format [that the issue script parses](../guides/contributors.md#writing-issues-for-the-wave).

## Step 7: verify

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --locked
cargo run --locked --example quickstart
stellar contract build --package nullcheck-reference-pool
cargo test --locked --features wasm-tests --test reference_wasm
```

Run the Wasm job too: a new fixture branch must also work in the compiled artifact. Finally look at the quickstart output and the failing report your mutation produces (run the suite with the fault on and read it), and check that the text is clear to someone who has not read the source.
