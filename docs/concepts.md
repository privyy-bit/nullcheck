# Concepts and worked examples

This page explains the vocabulary Nullcheck uses and walks through concrete numbers. Every number and report line below was produced by running the code in this repository (see [Quick start](quickstart.md) for the commands). The [glossary](glossary.md) defines terms in one place.

## The model of a privacy pool

Nullcheck treats a pool as a contract with six observable operations. `SorobanAdapter` expects these entry points; the [adapter reference](reference/adapter.md) has the exact signatures.

| Operation | Meaning |
|---|---|
| `init(token)` | One-time setup: which SEP-41 asset the pool holds |
| `deposit(from, amount, commitment)` | Move `amount` base units from `from` into the pool and record a commitment, producing a new root |
| `withdraw(to, amount, nullifier, root, proof)` | Pay `amount` to `to` if the root is known, the nullifier is unused and the proof verifies |
| `root()` | The latest root |
| `is_known_root(root)` | Whether the pool accepts that root |
| `is_spent(nullifier)` | Whether a withdrawal already used that nullifier |

A **note** is the synthetic test material for one deposit: a `secret`, a `nullifier` and a `commitment` (each 32 bytes). The commitment is published when depositing, the nullifier when withdrawing, and the secret must never appear on chain. `Note::synthetic(seed)` derives a deterministic note from a number. It is test data and not a cryptographic scheme.

Amounts are `i128` **base units**. A check never converts decimals; every amount is an integer count of the smallest unit of the pool's asset.

## Adapter, capability, check

- An **adapter** implements the `PoolAdapter` trait. It is the only code that talks to your contract, and it is created fresh for every check, so each check starts from an independent ledger.
- A **capability** is a declared ability of the adapter: `deposit`, `withdraw`, `invalid-proof`, `note-state`, `public-events`, `ttl-advance`, `state-ttl`. An adapter returns the set it genuinely implements from `capabilities()`.
- A **check** has a stable id (`NC-ACC-001`), an invariant sentence, and a fixed list of capabilities it needs. Before running a check the suite compares that list with the adapter's declared set. If anything is missing, the check is not run and its outcome is `unsupported`, naming the missing capabilities.

The mapping from checks to capabilities is in the [check catalogue](reference/checks.md). For example `NC-ACC-001` needs `deposit` and `withdraw`, while `NC-TTL-001` needs five capabilities including `state-ttl`.

## Outcomes: passed, failed, unsupported

| Outcome | When it happens | Effect on the job |
|---|---|---|
| `passed` | Every assertion in the check held | None |
| `failed` | An assertion did not hold, an operation that had to succeed was rejected, or the check panicked | Always fails the job |
| `unsupported` | The adapter did not declare a capability the check needs; the check body never ran | Fails the job if the check is **required**; reported but harmless if **optional** |

A failed outcome always carries two strings, `expected` and `observed`, describing public state only. A panic inside the adapter or contract is caught and reported as a failure with the generic text `unexpected panic in adapter or contract`; the panic message itself still goes to standard error through Rust's default panic hook, which Nullcheck does not control.

### Required and optional checks

`Suite::new()` selects all eight checks as required. `Suite::empty()` selects none. Use `require(id)` or `optional(id)` to add checks one by one; calling either again for the same id replaces the earlier choice. A required check that is unsupported fails the job, because otherwise a missing capability declaration would quietly remove a guarantee from CI. Marking a check optional is an explicit decision to accept `unsupported`.

Real output from a run where the adapter declares every capability except `ttl-advance`:

```text
[unsupported] NC-TTL-001 storage TTL lifetime (required)
    missing capabilities: ttl-advance
[unsupported] NC-RST-001 archived state restoration (required)
    missing capabilities: ttl-advance
summary: 6 passed, 0 failed, 2 unsupported (2 required unsupported)
result  : FAIL
```

The exit code is `1`. With `.optional(CheckId::Ttl).optional(CheckId::Restoration)` the same run prints `(optional)` after each name, `summary: 6 passed, 0 failed, 2 unsupported (0 required unsupported)`, `result  : OK` and exit code `0`.

> A suite with no checks passes. `Suite::empty().run(...)` renders `summary: 0 passed, 0 failed, 0 unsupported (0 required unsupported)` and `result  : OK`. Always add at least one check when you build a suite by hand.

## Worked example 1: accounting conservation (NC-ACC-001)

The check funds a user with the sum of its deposits plus 5 spare units, and creates a recipient with 0. It deposits four notes, then withdraws two of them, and reads the balances through the adapter after every step. The reads use the asset's own `balance` function, not any counter inside the pool, so the pool cannot vouch for itself.

Amounts: `1`, `7`, `1,000,000,000,000`, `12,345,678,901`. Starting balances: user `1,012,345,678,914` (= 1 + 7 + 1,000,000,000,000 + 12,345,678,901 + 5), recipient `0`, pool `0`.

| Step | Pool custody | User | Recipient |
|---|---:|---:|---:|
| Start | 0 | 1,012,345,678,914 | 0 |
| Deposit 1 | 1 | 1,012,345,678,913 | 0 |
| Deposit 7 | 8 | 1,012,345,678,906 | 0 |
| Deposit 1,000,000,000,000 | 1,000,000,000,008 | 12,345,678,906 | 0 |
| Deposit 12,345,678,901 | 1,012,345,678,909 | 5 | 0 |
| Withdraw 1 (to recipient) | 1,012,345,678,908 | 5 | 1 |
| Withdraw 1,000,000,000,000 | 12,345,678,908 | 5 | 1,000,000,000,001 |

The final conservation test sums the three balances independently: `5 + 1,000,000,000,001 + 12,345,678,908 = 1,012,345,678,914`, which must equal the starting total. The pool custody must also equal `0 + (1 + 7 + 1,000,000,000,000 + 12,345,678,901) - (1 + 1,000,000,000,000) = 12,345,678,908`. The amounts include the one-unit boundary and a value above 10^12 so that rounding, fees or truncation show up.

What a failure looks like. When the fixture is switched to the `NO_CUSTODY` fault (it counts deposits but never pulls tokens), the first deposit already breaks the invariant:

```text
[failed     ] NC-ACC-001 accounting conservation (required)
    invariant: starting balances + deposits - withdrawals == pool custody, in integer base units
    expected : pool custody after deposit = 1
    observed : pool custody after deposit = 0
```

## Worked example 2: rejected proof input (NC-PRF-001)

The check deposits 500 units against a note, then tries three withdrawals:

1. With the adapter's *standard invalid proof*: the valid proof with its first byte XOR-ed with `0xff` (for the default `SorobanAdapter`). It must be rejected, and a snapshot of the pool balance, root, the note's spent flag and the balances of both accounts must equal the snapshot taken before the attempt.
2. With a proof that is valid for amount 499, submitted for amount 500. It must also be rejected with the state unchanged.
3. With the valid proof for 500. It must succeed. A pool that rejects the bad proofs but breaks afterwards (for instance by marking the note used) fails here.

Real output with the `SKIP_PROOF` fault, where the pool accepts any proof:

```text
[failed     ] NC-PRF-001 rejected proof input (required)
    invariant: an invalid proof is rejected and leaves balances and pool state unchanged
    expected : withdraw with invalid proof rejected
    observed : withdraw with invalid proof accepted
```

"Rejected" means the call returned any contract error, conversion error or host error. Nullcheck does not look at *why* a call was rejected, only that it was and that nothing changed.

## Worked example 3: storage lifetime (NC-TTL-001)

The check is parameterised by `documented_ttl_ledgers()`, the number of ledgers your pool documents that its state stays live after a write. For the fixture it is `120000` (`TTL_EXTEND_TO`). The check deposits twice, then:

| Moment | What is read or done | Requirement | Observed on the fixture |
|---|---|---|---|
| After the two deposits | `min_state_ttl()`: the smallest remaining TTL over the pool's instance and persistent entries | at least 120,000 ledgers | 120,000 |
| After advancing 60,000 ledgers (half) | `min_state_ttl()` again | at least 120,000 - 60,000 = 60,000 | 60,000 |
| Same moment | Withdraw 400 with the first note | must succeed | succeeds |
| After 90,000 more ledgers (half + a quarter) | `is_spent` for the used note, then a replay of the same withdrawal | still marked used; replay rejected; custody unchanged | passes |

If the pool never extends its TTLs (fault `NO_TTL`) the first read already fails:

```text
[failed     ] NC-TTL-001 storage TTL lifetime (required)
    invariant: state needed for normal operation stays live for the documented storage lifetime
    expected : pool state TTL after writing >= 120000 ledgers
    observed : pool state TTL after writing = 4095 ledgers
```

4095 is what remains of the harness's minimum persistent TTL (4096, set in `SorobanAdapter::fresh_env`). The TTL is read from the ledger snapshot because the local test host restores expired persistent entries when a contract call touches them, so a missing `extend_ttl` would otherwise be invisible to ordinary calls. The final stage of the check (replay rejected after 150,000 ledgers in total) is a behavioral assertion; the TTLs themselves are asserted only at the first two moments.

## Worked example 4: events (NC-EVT-001)

After one deposit of 300 and one withdrawal of 300, the adapter must have observed exactly two events from the pool contract (events of the asset contract are filtered out). For the bundled fixture they are:

```text
PublicEvent { kind: deposit, extra_topics: 0, fields: ["amount", "commitment", "root"] }
PublicEvent { kind: withdraw, extra_topics: 0, fields: ["amount", "nullifier", "to"] }
```

The documented schema (`EventSchema`) lists the same kind, topic count and field names. The check compares them exactly, so an extra field is a failure. It also scans the whole XDR encoding of each event for the 32 bytes of the note's `secret`. With the `LEAKY_EVENT` fault (an undocumented `viewkey` field) the report reads:

```text
[failed     ] NC-EVT-001 public event schema (required)
    invariant: events publish exactly the documented public fields and no note secret material
    expected : fields of `deposit` event = ["amount", "commitment", "root"]
    observed : fields of `deposit` event = ["amount", "commitment", "root", "viewkey"]
```

The secret scan only looks for the note's own `secret` bytes. A different leaked value, such as the fault's `viewkey`, is caught by the field-name comparison, not by the scan.

## Verifier backends and coverage lines

Every report ends with two `coverage:` lines, one for the verifier and one for the runtime. They are generated from the adapter's `AdapterInfo` and cannot be edited by a check.

| Backend | Report label | Coverage line |
|---|---|---|
| `VerifierBackend::Mock` (default) | `mock verifier` | `proof checks use a mock verifier; real proof verification is NOT covered` |
| `VerifierBackend::Unconfirmed` (set by `with_prover`) | `adapter-supplied prover (unconfirmed)` | `no conformance vectors were run; real proof verification is NOT claimed` |
| `VerifierBackend::Confirmed(c)` | `conformance vectors from <source> (<n> accepted, <m> rejected)` | `the verifier function agreed with the listed vectors; soundness is NOT proven` |

| Runtime | Coverage line |
|---|---|
| `Runtime::Native` | `native Rust execution; the compiled Wasm is NOT exercised` |
| `Runtime::Wasm` | `compiled Wasm executed by the local host VM` |

`Confirmed` can only be built from a `Conformance` value, and `Conformance::run` returns one only if the supplied verify function accepts every vector marked valid, rejects every vector marked invalid, and the set contains at least one of each. A function that always answers true or always answers false is refused:

```text
Err(Disagreed { index: 1 })   // always-true verifier, vectors [valid, invalid]
Err(Incomplete)               // only valid vectors supplied
```

This gate protects the *wording* of a report. It cannot check that the closure you pass is the verifier your contract runs. That link is the adapter author's responsibility, and the [security page](security-and-scope.md) says so.

## Test isolation

`Suite::run` takes a factory closure, not an adapter. It calls the factory once to read `info()` for the report header and once more for every selected check. For `SorobanAdapter` each call creates a new `Env` with sequence number 1,000, timestamp 1,700,000,000, a minimum persistent TTL of 4,096 and a maximum entry TTL of 6,312,000, with all authorizations mocked. One check cannot leave state behind for the next, and the order checks run in does not matter (`tests/reference_native.rs` runs them in reverse to prove it). Checks run in `CheckId` order: accounting, deposit, withdrawal, rejected proof, lifecycle, events, TTL, restoration.
