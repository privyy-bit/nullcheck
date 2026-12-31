# Security reviewers: reading and trusting a Nullcheck report

This guide is for a security reviewer, auditor or release approver who receives a Nullcheck report for a pool and has to decide what it supports. It explains how to read the report, what to inspect besides the report, how the tool's own tests establish that the checks can fail, and how to turn a red report into a useful finding. Read it together with [Security and scope](../security-and-scope.md) and [Limitations](../limitations.md).

## The one-paragraph version

A report shows that a fixed list of behaviors held on a fixed list of synthetic inputs, in a local test host, through an adapter that the pool's maintainers wrote. The adapter is part of what you must review, because a report is only as informative as the adapter's honesty. The verifier line and the two `coverage:` lines tell you what the run does not show. Nothing in the report is a statement about proof soundness, privacy, authorization, or any deployed contract.

## Step 1: read the header and the coverage lines

```text
nullcheck report
  adapter : reference-pool (bundled fixture) v0.1.0
  runtime : native
  verifier: mock verifier
  network : local soroban test env (no network access)
  sdk     : soroban-sdk 30.0.0
...
coverage: proof checks use a mock verifier; real proof verification is NOT covered
coverage: native Rust execution; the compiled Wasm is NOT exercised
result  : OK
```

| Line | Question to ask |
|---|---|
| `adapter` | Is this the pool and version under review? The name and version are free text set by the adapter author |
| `runtime` | `native` means the Rust source ran inside the test host. Ask for a `compiled-wasm` report of the artifact that will be deployed |
| `verifier` | `mock verifier` and `adapter-supplied prover (unconfirmed)` mean no real proof verification is claimed. `conformance vectors from <source> (<n> accepted, <m> rejected)` means a verify function agreed with that vector set; ask which code that function was and whether it is the contract's verifier |
| `network` | Bundled adapters always say the local test environment. A custom adapter can write any string here |
| `sdk` | The constant compiled into Nullcheck, not necessarily the SDK version of the pool; compare with the pool's lockfile |

## Step 2: read the check lines

Look at three things beyond `result: OK`:

1. **All eight checks are present.** The ids are `NC-ACC-001`, `NC-DEP-001`, `NC-WDR-001`, `NC-PRF-001`, `NC-LIF-001`, `NC-EVT-001`, `NC-TTL-001`, `NC-RST-001`. A report with fewer lines means a hand-built suite. A suite with no checks reports `OK`.
2. **Nothing is `(optional)` without a reason.** An optional check that is `unsupported` does not turn the job red. Ask why it is optional and what replaces its coverage.
3. **No `unsupported` at all**, or each one explained. `missing capabilities:` names what the adapter did not declare.

## Step 3: review the adapter

The adapter is a few hundred lines of ordinary Rust. These are the points where an adapter can cause a report to overstate what was exercised:

| Adapter element | What a reviewer verifies |
|---|---|
| `capabilities()` | Every declared capability is really implemented. A declared but faked `note-state` (for example `is_spent` always returning what the checks expect) would pass checks the pool should fail |
| `balance_of`, `pool_balance` | They read the asset contract's balance and not a counter inside the pool. Independence is what gives `NC-ACC-001` value |
| `valid_proof`, `invalid_proof` | `valid_proof` builds what the contract's real verification path accepts; `invalid_proof` is rejected by that same path. If the contract is a test build with the verifier replaced, review what was replaced and that the replacement is not compiled into release builds |
| `event_schema()` | The documented schema is the interface's real documented schema. An overly permissive schema makes `NC-EVT-001` easy to pass. Every field the interface promises to keep private must be absent from it |
| `public_events()` | Events are collected from the pool contract only, after each successful call, and not filtered further |
| `documented_ttl_ledgers()` | The number matches what the pool documents; check that the pool's own `extend_ttl` arguments are consistent with it |
| `min_state_ttl()` | Covers the pool's instance and persistent entries. It does not look at temporary entries, the contract code entry or the asset contract's entries |
| `info()` | The name, version and verifier backend are accurate; the verifier backend must not claim `Confirmed` unless the conformance run exists |
| Contract registration | The code registered is the code under review (native source or the exact `.wasm`) and its version is recorded |
| Mocked authorizations | `SorobanAdapter::fresh_env` calls `mock_all_auths()`. No check can detect a missing `require_auth` |

With the bundled `SorobanAdapter` most of these are already fixed by code you can read once in `src/adapter.rs`; what remains is the closure that registers the contract, `with_prover`, `with_event_schema`, `with_capabilities` and `with_verifier`.

## Step 4: understand what the tool's own tests establish

The repository includes a mutation suite, `tests/mutations.rs`. It runs the full suite against the bundled fixture with one deliberate fault switched on, and asserts that the intended check fails. This shows that each check is capable of failing for the property it names, on the fixture. It does not show that the same fault in your pool would be detected, because your adapter is different. The faults:

| Fault (code) | What the fixture does | Check that must fail |
|---|---|---|
| `SKIP_PROOF` (1) | Accepts any proof | `NC-PRF-001` |
| `DOUBLE_SPEND` (2) | Allows the same nullifier to be spent twice | `NC-LIF-001` (also makes `NC-TTL-001` and `NC-RST-001` fail when they replay a note) |
| `LEAKY_EVENT` (3) | Adds an undocumented `viewkey` field to the deposit event | `NC-EVT-001` (and `NC-DEP-001`) |
| `NO_TTL` (4) | Never extends storage TTL | `NC-TTL-001` |
| `NO_CUSTODY` (5) | Counts deposits without moving tokens | `NC-ACC-001` |
| `ANY_ROOT` (6) | Accepts roots the pool never produced | `NC-LIF-001` |
| `TEMP_SPENT` (7) | Stores spent markers in temporary storage | `NC-RST-001` only |
| `LEAKY_TOPIC` (8) | Adds an undocumented topic to the deposit event | `NC-EVT-001` and `NC-DEP-001` |

The tests assert that the named check is among the failures (for `TEMP_SPENT`, that it is the only one). You can reproduce any row by running `cargo test --test mutations`. The captured failing reports for each fault are shown in the [reference pool page](../reference/reference-pool.md#fault-injection-modes).

## Step 5: test the pool yourself

You can apply the same method to the pool under review: make a small deliberate change in a scratch copy (stop checking a nullifier, stop extending TTL, add a field to an event), run the suite, and confirm the corresponding check turns red. If it stays green, either the adapter hides the change or the check does not cover it; both are useful findings. [Writing an adapter](custom-adapter.md#prove-that-the-adapter-can-fail) shows this on a real example.

## Reading failures

| Report text | What it indicates | What to verify next |
|---|---|---|
| `NC-ACC-001` `expected : pool custody after deposit = N` / `observed : ... = M` | The pool's asset balance did not move by the deposited amount | Fee handling, rounding, a deposit path that records without transferring |
| `NC-DEP-001` `expected : root changes after a deposit` | `root()` unchanged by a deposit | Root update logic |
| `NC-WDR-001` `expected : withdraw succeeds` / `observed : withdraw rejected: contract error: Error(Contract, #N)` | A valid withdrawal was refused | Prover/adapter mismatch first, then the contract's verification path; map `#N` through the contract's error enum |
| `NC-PRF-001` `withdraw with invalid proof accepted` | The verifier accepted a mutated proof | Verifier correctness; also check whether the adapter's `invalid_proof` is really invalid for your scheme |
| `NC-PRF-001` `withdraw with proof for another amount accepted` | The proof does not bind the amount | Public inputs of the verification |
| `NC-LIF-001` `double spend accepted` | A used nullifier can be spent again | Spent-marker storage and the order of checks and writes |
| `NC-LIF-001` `withdraw against unknown root accepted` | The pool does not check root membership | Root set lookup |
| `NC-LIF-001` `withdraw above custody accepted` | Over-withdrawal not refused | Balance check before transfer |
| `NC-EVT-001` `fields of ... event = [...]` | An event has more or fewer fields than documented | Which field and whether it is sensitive |
| `NC-EVT-001` `event contains note secret bytes (value withheld)` | The note's secret appears in an event's encoding | Immediate: it means secret material is published |
| `NC-TTL-001` `pool state TTL after writing = N ledgers` | Some persistent or instance entry has less than the documented lifetime left right after writing | Which write path misses `extend_ttl`, and whether the documented number is right |
| `NC-RST-001` `used marker lost` | State needed after archival was in temporary storage or otherwise not restorable | Storage type of spent markers and roots |

A check with `expected : X succeeds` and `observed : X rejected: ...` for an operation the check needs to be meaningful (a deposit or valid withdrawal) is a failure of a *precondition*: look at the adapter and at setup first.

## Responsible reporting

If a check finds a defect in a pool you do not maintain, report it to that project through its own security channel, with the check id, the expected and observed public state, and an impact summary. Do not run the suite against deployments you do not own. Defects in Nullcheck itself go through GitHub private vulnerability reporting for this repository, as described in [Security policy](../project/security.md).

## What you cannot conclude

- That any proof system is sound. The bundled verifier is a mock, and a `Confirmed` backend only records that a function agreed with vectors.
- That the pool is private. Nullcheck looks at event field names and searches for one note's secret bytes. It does not analyze linkability, timing, amounts or access patterns.
- That the pool is safe for real funds. The checks use fixed amounts and fixed sequences of operations.
- That the pool's authorization is correct; authorizations are mocked.
