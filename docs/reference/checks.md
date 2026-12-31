# Check catalogue

Nullcheck 0.1.0 has eight checks. Each is described below with its id, the invariant printed in failure reports, the capabilities an adapter must declare, the exact scenario, the assertions in order, the failure messages you can expect and the fault in the bundled fixture that the mutation suite uses to show the check can fail. Amounts are integer base units. Every check runs on a fresh adapter, and every note comes from `Note::synthetic(seed)` unless the adapter overrides `make_note`.

## Summary

| Id | Name | Invariant | Required capabilities |
|---|---|---|---|
| `NC-ACC-001` | accounting conservation | starting balances + deposits - withdrawals == pool custody, in integer base units | `deposit`, `withdraw` |
| `NC-DEP-001` | deposit behavior | a valid deposit raises custody by exactly the amount and changes the root | `deposit`, `note-state` |
| `NC-WDR-001` | withdrawal behavior | a valid withdrawal pays exactly the amount and marks the note used | `deposit`, `withdraw`, `note-state` |
| `NC-PRF-001` | rejected proof input | an invalid proof is rejected and leaves balances and pool state unchanged | `deposit`, `withdraw`, `invalid-proof`, `note-state` |
| `NC-LIF-001` | note and root lifecycle | a used note stays used, double spends and unknown roots are rejected, rejection changes nothing | `deposit`, `withdraw`, `note-state` |
| `NC-EVT-001` | public event schema | events publish exactly the documented public fields and no note secret material | `deposit`, `withdraw`, `public-events` |
| `NC-TTL-001` | storage TTL lifetime | state needed for normal operation stays live for the documented storage lifetime | `deposit`, `withdraw`, `note-state`, `ttl-advance`, `state-ttl` |
| `NC-RST-001` | archived state restoration | after archival and restoration, used notes stay used, known roots stay known and unspent notes can be withdrawn | `deposit`, `withdraw`, `note-state`, `ttl-advance` |

Checks run in the order of the table. `Suite::new()` makes all eight required.

## Conventions in failure text

- A failure has `expected` and `observed` lines. `eq` comparisons are printed as `<what> = <value>`.
- An operation that had to succeed but was refused: `expected : <operation> succeeds`, `observed : <operation> rejected: <reason>`. The reason is the adapter's `Rejection` text, for example `contract error: Error(Contract, #6)`. Seeing this for a *setup* step (a deposit, or a withdrawal with a valid proof) usually means an adapter, prover or configuration problem, not a pool defect. See [Troubleshooting](../troubleshooting.md).
- An operation that had to be refused but succeeded: `expected : <operation> rejected`, `observed : <operation> accepted`.
- Rejection is judged only by whether the call returned an error of any kind (contract error, host error or conversion error). A check cannot tell *why* a call was refused.
- A panic inside the adapter or contract becomes `expected : check completes without an unexpected host panic` and `observed : unexpected panic in adapter or contract`.

## NC-ACC-001: accounting conservation

**Invariant.** Starting balances plus deposits minus withdrawals equal the pool's custody, in integer base units.

**Needs.** `deposit`, `withdraw`.

**Scenario.**

1. Fund a user with `1 + 7 + 1,000,000,000,000 + 12,345,678,901 + 5 = 1,012,345,678,914` units and a recipient with `0`. Record the three starting balances (user, pool, recipient).
2. For each of the amounts `1`, `7`, `1,000,000,000,000`, `12,345,678,901` (note seeds 100 to 103): deposit it and compare the pool's custody with the running expectation.
3. Compare the user's balance with `start - sum of deposits`.
4. Read the current root and withdraw the first note (amount 1) and the third (amount 1,000,000,000,000), each with `valid_proof` for that root, to the recipient; compare custody with the running expectation after each.
5. Compare the recipient's balance with `start + withdrawn`.
6. Compare `user + recipient + pool` with `start_user + start_pool + start_recipient`.
7. Compare custody with `start_pool + sum of deposits - withdrawn`.

**Assertion labels.** `pool custody after deposit`, `user balance`, `pool custody after withdraw`, `recipient balance`, `sum of all balances`, `pool custody`, plus `deposit`/`withdraw` succeeds.

**Failure modes.** A fee or rounding on deposit or withdrawal; a deposit that records a note without moving tokens; a withdrawal that pays a different amount or pays twice; a pool that only works for small amounts (the third amount exceeds 10^12).

**Mutation.** Fault `NO_CUSTODY`: `expected : pool custody after deposit = 1`, `observed : pool custody after deposit = 0`.

**Not covered.** Zero, negative and near-`i64::MAX` amounts; fees by design; amounts above those used. A [tracked task](../wave-issues.md) extends the boundaries.

## NC-DEP-001: deposit behavior

**Invariant.** A valid deposit raises custody by exactly the amount and changes the root.

**Needs.** `deposit`, `note-state`.

**Scenario.** Fund a user with 1,000. Record the root and pool custody. Deposit 400 against the note with seed 1. Assert:

1. pool custody equals the earlier custody plus 400;
2. the user's balance is 600;
3. `current_root()` differs from the earlier root (`expected : root changes after a deposit`);
4. the new root is known (`is_known_root(current_root())`);
5. the note is not marked spent;
6. if the adapter declares `public-events`: the newest event has kind `deposit` and the documented shape (topics and fields) from `event_schema()`.

**Failure modes.** Wrong amount moved; root not updated; new root not recorded; fresh note reported as spent; event with the wrong kind, extra topic or extra field.

**Mutations.** `NO_CUSTODY`: `expected : pool custody = 400`, `observed : pool custody = 0`. `LEAKY_EVENT` (an extra `viewkey` field): ``expected : fields of `deposit` event = ["amount", "commitment", "root"]``, ``observed : fields of `deposit` event = ["amount", "commitment", "root", "viewkey"]``. `LEAKY_TOPIC` (an extra topic): ``expected : extra topics of `deposit` event = 0``, ``observed : extra topics of `deposit` event = 1``.

**Note.** The event kind is the literal string `deposit`. An adapter for a pool whose deposit event has another name should either rename the event or leave `public-events` undeclared; see the [adapter walkthrough](../guides/custom-adapter.md#pitfalls).

## NC-WDR-001: withdrawal behavior

**Invariant.** A valid withdrawal pays exactly the amount and marks the note used.

**Needs.** `deposit`, `withdraw`, `note-state`.

**Scenario.** Fund a user with 1,000 and a recipient with 0. Deposit 1,000 against the note with seed 2. Record the root and custody. Withdraw 1,000 to the recipient with the valid proof. Assert: the recipient has 1,000; custody equals earlier custody minus 1,000; the note is marked spent; if `public-events` is declared, the newest event has kind `withdraw` and the documented shape.

**Failure modes.** Valid withdrawal refused (prover or verifier mismatch); wrong amount paid; spent marker not written; withdrawal event with the wrong shape.

## NC-PRF-001: rejected proof input

**Invariant.** An invalid proof is rejected and leaves balances and pool state unchanged.

**Needs.** `deposit`, `withdraw`, `invalid-proof`, `note-state`.

**Scenario.** Fund a user with 500 and a recipient with 0; deposit 500 against the note with seed 3. Take a snapshot (pool balance, root, spent flag of the note, balances of user and recipient). Then:

1. Withdraw 500 with `invalid_proof` (the valid proof with the first byte inverted). It must be rejected and the snapshot must be unchanged.
2. Withdraw 500 with a proof that is valid for amount 499. It must be rejected and the snapshot must still equal the original.
3. Withdraw 500 with the valid proof. It must succeed.

**Failure modes.** The verifier accepts a corrupted proof (`withdraw with invalid proof accepted`); the proof does not bind the amount (`withdraw with proof for another amount accepted`); a rejected call changes state (`after rejected proof: state unchanged (pool=500, root=xxxxxxxx.., spent=[false], balances=[0, 0])` against `state changed (...)`); a rejected attempt leaves the note unspendable (`withdraw with valid proof afterwards succeeds`).

**Mutation.** `SKIP_PROOF`: `expected : withdraw with invalid proof rejected`, `observed : withdraw with invalid proof accepted`.

**Not covered.** Proofs that bind to the recipient (the mock proof does not; a [tracked task](../wave-issues.md) adds it), malformed proofs of other lengths, and real verifier soundness.

## NC-LIF-001: note and root lifecycle

**Invariant.** A used note stays used, double spends and unknown roots are rejected, rejection changes nothing.

**Needs.** `deposit`, `withdraw`, `note-state`.

**Scenario.** Fund a user with 2,000 and a recipient with 0. Deposit 1,000 against the note with seed 10 (`n1`), remember that root as `root1`, then deposit 1,000 against seed 11 (`n2`). Then:

1. `root1` must still be a known root (historical roots stay valid in the documented root policy).
2. Withdraw `n1` for 1,000 against `root1`: must succeed, and `n1` must be marked spent.
3. Snapshot the state (pool balance, root, spent flags of `n1` and `n2`, balances of user and recipient).
4. Withdraw `n1` again with a valid proof: must be rejected, the snapshot unchanged, and `n1` still spent.
5. Take the current root and XOR its last byte with `0xa5` to get a root the pool never produced. It must not be known. A withdrawal of `n2` against it with a valid proof for that root must be rejected, and the snapshot unchanged.
6. Withdraw 5,000 for `n2` against the current root (custody is 1,000): must be rejected, and the snapshot unchanged.

**Failure modes.** Historical roots expire (`historical root stays known`); double spend accepted; unknown root accepted; over-custody withdrawal accepted; a rejected call has side effects.

**Mutations.** `DOUBLE_SPEND`: `expected : double spend rejected`, `observed : double spend accepted`. `ANY_ROOT`: `expected : withdraw against unknown root rejected`, `observed : ... accepted`.

**Documented root policy.** The check encodes "every root ever produced stays valid". A pool with a bounded root history or root expiry has a different documented policy and does not match this check as written; see [Limitations](../limitations.md).

**Not covered.** Duplicate commitment deposits (the fixture rejects them but no check asserts it; a tracked task adds this).

## NC-EVT-001: public event schema

**Invariant.** Events publish exactly the documented public fields and no note secret material.

**Needs.** `deposit`, `withdraw`, `public-events`.

**Scenario.** Fund a user with 300 and a recipient with 0. Deposit 300 against the note with seed 20, then withdraw 300 with a valid proof. Then:

1. Compare the number of events from the pool with 2 (`number of pool events`).
2. For each event: its kind must appear in `event_schema()`, its extra-topic count must equal the documented count, and its sorted field names must equal the documented sorted names.
3. Scan the full XDR encoding of each event for the 32 bytes of the note's `secret`. Finding them fails the check with `` `<kind>` event contains note secret bytes (value withheld) ``.

**Failure modes.** An undocumented field or topic; a documented field missing; an undocumented event kind; the number of events differs (for example one event per operation more than documented); a secret value published.

**Mutations.** `LEAKY_EVENT` (extra `viewkey` field) and `LEAKY_TOPIC` (extra topic), as shown above.

**Not covered.** Field *types* and values (a tracked task adds types); secrets other than the note's `secret`; events of other contracts; amounts or recipients that the interface leaves public by design (`to` is documented public on withdrawal).

## NC-TTL-001: storage TTL lifetime

**Invariant.** State needed for normal operation stays live for the documented storage lifetime.

**Needs.** `deposit`, `withdraw`, `note-state`, `ttl-advance`, `state-ttl`.

**Parameter.** `documented_ttl_ledgers()` = `ttl` (fixture: 120,000).

**Scenario.** Fund a user with 1,000 and a recipient with 0; deposit 400 against the note with seed 30 (`n1`) and remember the root; deposit 600 against seed 31. Then:

1. `min_state_ttl()` must be at least `ttl` (`pool state TTL after writing >= <ttl> ledgers`).
2. Advance `ttl / 2` ledgers. `min_state_ttl()` must be at least `ttl - ttl / 2`.
3. Withdraw `n1` (400) against the remembered root: must succeed.
4. Advance a further `ttl / 2 + ttl / 4` ledgers. The note must still read as used; replaying the withdrawal must be rejected; custody must equal the value before the withdrawal minus 400.

**Why the TTL is read directly.** The local test host restores expired persistent entries on access, so a missing `extend_ttl` is invisible to normal calls. Only steps 1 and 2 assert on TTL values; steps 3 and 4 are behavioral.

**Failure modes.** A write path that does not extend the entry it writes; an extension shorter than documented; documenting a lifetime longer than the contract provides; the used marker or a root in temporary storage; a replay accepted after enough time.

**Mutation.** `NO_TTL`: `expected : pool state TTL after writing >= 120000 ledgers`, `observed : pool state TTL after writing = 4095 ledgers` (4095 is the harness's 4,096 minimum persistent TTL minus one ledger). `DOUBLE_SPEND` also fails this check at the replay step.

**Not covered.** TTLs of the contract code entry, of temporary entries and of the asset contract. Whether the *documented* number is a sensible one for your pool.

## NC-RST-001: archived state restoration

**Invariant.** After archival and restoration, used notes stay used, known roots stay known and unspent notes can be withdrawn.

**Needs.** `deposit`, `withdraw`, `note-state`, `ttl-advance`.

**Scenario.** Fund a user with 1,000 and a recipient with 0; deposit 400 (seed 40, `n1`), remember the root as `root1`, deposit 600 (seed 41, `n2`); withdraw `n1` against `root1`; record the current root and custody. Call `archive_all_state()` (advance past `max_entry_ttl`). Then:

1. `n1` must still read as used; `n2` must still read as unused.
2. `root1` must still be known.
3. The current root and custody must be unchanged.
4. A replay of `n1` must be rejected.
5. Withdrawing `n2` (600) against the remembered root must succeed, leaving custody at the earlier value minus 600.

The host restores persistent and instance entries automatically when a call touches them; temporary entries are deleted for good. A pool that keeps needed state in temporary storage therefore fails.

**Failure modes.** Spent markers or roots stored as temporary entries; state lost or reset after archival; replay accepted after restoration.

**Mutation.** `TEMP_SPENT`: `expected : used note still marked used after restoration`, `observed : used marker lost`. It is the only check this fault makes fail.

**Not covered.** Costs of restoration, partial archival (only whole-environment expiry is simulated), and archival of the contract's code.
