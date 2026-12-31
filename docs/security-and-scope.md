# Security and scope

This page states what a Nullcheck result establishes, what it does not, how the project's own tests relate to those claims, and how to report problems. Read it before you quote a report in an audit, a release note or a funding application.

## Trust model

A Nullcheck run involves four parties of code. The result is only as strong as the weakest one for the property in question.

| Component | Written by | What you rely on it for |
|---|---|---|
| The checks (`src/checks/`) | Nullcheck | Correct scenarios and assertions |
| The adapter | The pool's maintainer (or the bundled `SorobanAdapter` plus its closure and options) | Faithfully driving the real contract, reading real state, declaring real capabilities, reporting the true runtime and verifier |
| The contract under test | The pool's maintainer | Being the code under review |
| The Soroban test host (`soroban-sdk` 30.0.0 and its host) | Stellar ecosystem | Executing contracts as the network would |

The adapter is the most flexible part and the easiest to get wrong, so the [reviewer guide](guides/reviewers.md) devotes a step to it.

## What a passing run establishes

On the synthetic inputs of each check, in the local test host, for the runtime and verifier backend the report names:

| Check | Established |
|---|---|
| `NC-ACC-001` | For four deposits and two withdrawals with the listed amounts, the asset balances of user, recipient and pool are conserved and custody equals the running sum |
| `NC-DEP-001` | A deposit of 400 moves exactly 400, changes the root to a known root, leaves the note unspent, and (if declared) emits a correctly shaped `deposit` event |
| `NC-WDR-001` | A withdrawal of 1,000 with a valid proof pays exactly 1,000, marks the note used and emits a correctly shaped `withdraw` event |
| `NC-PRF-001` | A corrupted proof and a proof for another amount are refused with no state change, and the note remains withdrawable |
| `NC-LIF-001` | Historical roots stay known, a used note cannot be spent again, an unknown root and an over-custody amount are refused, and refusals change nothing |
| `NC-EVT-001` | Exactly two pool events appear for a deposit and a withdrawal, with the documented kinds, topic counts and field names, and without the note's `secret` bytes |
| `NC-TTL-001` | Right after writing and at half the documented lifetime, every instance and persistent entry of the pool has at least the required TTL remaining, and after a further `ttl/2 + ttl/4` ledgers a used note still reads as used, a replay is refused and custody is intact |
| `NC-RST-001` | After the ledger is advanced past the maximum entry TTL, spent markers, known roots, custody and the root are intact and an unspent note can still be withdrawn |

## What a passing run does not establish

- **Proof soundness or zero-knowledge.** The bundled verifier is a mock (a digest comparison). A `Confirmed` backend records only that a function agreed with a vector set; it does not show that the function is the contract's verifier, that the vector set is complete or that the proof system is sound. Reports say so in the `coverage:` line.
- **Privacy.** Nullcheck compares event field names and scans for one note's `secret`. It does not analyze linkability, timing, amounts, access patterns, nullifier derivation or the commitment scheme.
- **Authorization.** `SorobanAdapter::fresh_env` calls `mock_all_auths()`. A pool that forgets `require_auth` passes every check. A tracked [task](wave-issues.md) proposes an authorization check.
- **Recipient binding.** The mock proof does not bind the recipient, so no check looks for front-running or redirection.
- **Behavior outside the scenarios.** Inputs, amounts and sequences other than those listed (for example zero or negative amounts, many deposits, concurrent use, other asset behaviors such as fees or rebasing).
- **Deployed contracts.** There is no RPC access. A report describes the artifact you registered, not what is on a network.
- **Cost and limits.** Budgets, resource limits and fees are not measured.
- **The correctness of the adapter's declarations.** `capabilities()`, `event_schema()` and `documented_ttl_ledgers()` are claims by the adapter author.
- **Security of Nullcheck as a dependency of your production code.** It is a test dependency (it enables `soroban-sdk`'s `testutils`) and must not be linked into a deployed contract.

## What the mutation suite means

`tests/mutations.rs` turns on one of eight faults in the bundled fixture and asserts that the intended check reports a failure, and that the report carries a non-zero exit status and `expected`/`observed` text. It is evidence that **each check can fail for the property it names**, for the bundled fixture and the bundled adapter. It is not a measure of how many real-world bugs the suite catches, it uses hand-picked faults, and it says nothing about how your adapter behaves. The reviewer guide describes how to repeat the method on a copy of your pool.

The fault switch is a test-only Cargo feature. The shipped Wasm must not contain it, and `shipped_wasm_has_no_fault_switch` checks that the string `set_fault` is absent from the compiled artifact.

## Data handling

- Notes, accounts and amounts are synthetic and deterministic (`Note::synthetic`). Do not use real secrets in fixtures.
- Reports contain public values only. `Note` prints as `Note { <redacted> }`, `PublicEvent` hides its raw bytes, and event failure text withholds values. The tool does not write files, snapshots (`capture_snapshot_at_drop` is false) or logs.
- The tool makes no network calls and reads no credentials. The only environment variable is the Wasm path used by one test.
- Panics are different: a panic in the adapter or contract is reported generically, but Rust's panic hook and the Soroban host write the full message and event log to standard error.

## Intended use

Local development and CI, with the local test environment. Testnet or mainnet deployments are not involved. The fixture must never hold real funds. The project is pre-1.0 and has not been audited.

## Reporting

| What | Where |
|---|---|
| A vulnerability in Nullcheck | GitHub private vulnerability reporting for `privyy-bit/nullcheck` (the Security tab). Include the affected version, an impact summary, reproduction steps and remediation ideas. Do not open a public issue for an undisclosed problem. Reports are acknowledged within 7 days as a target |
| A defect that Nullcheck found in a pool | That project's own security channel, with the check id, the expected and observed public state and remediation context. Do not run Nullcheck against deployments you do not own, and never put real keys, seed phrases or real note secrets in fixtures or CI logs |
| A bug in a check or in the documentation | A normal GitHub issue |

See also [Limitations](limitations.md) and the [security policy](project/security.md).
