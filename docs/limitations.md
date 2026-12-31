# Limitations and known gaps

These are the boundaries of Nullcheck 0.1.0, stated as they are in the code. Items that have a tracked task link to [Wave issues](wave-issues.md).

## Proof verification

- The bundled verifier is a mock: a proof is valid when it equals `sha256("nullcheck-mock" || nullifier || root || amount_be)`. Reports say `real proof verification is NOT covered`.
- No upstream verifier and no published conformance vectors are bundled. `Conformance` provides the gate that lets a report name vectors only after running them, and its tests use toy vectors for the gate itself. Real vectors and a real verifier fixture are a tracked task.
- `Conformance::run` checks the *function you pass*. Nothing ties that function to the verifier inside your contract.
- The mock proof does not bind the recipient, and no check tests for it (tracked).

## Adapter and interface

- `SorobanAdapter` calls fixed entry-point names (`init`, `deposit`, `withdraw`, `root`, `is_known_root`, `is_spent`). Other names need a hand-written `PoolAdapter` (configurable names are tracked).
- `SorobanAdapter::build` always calls `init(token: Address)` and passes a Stellar Asset Contract it created. Pools with other initialization or other assets need their own adapter.
- `make_note` cannot be overridden on `SorobanAdapter`; pools whose commitments need a real scheme implement `PoolAdapter`.
- The deposit and withdrawal checks require event kinds named literally `deposit` and `withdraw` when the adapter declares `public-events`.
- `NC-EVT-001` requires exactly two events from the pool for one deposit plus one withdrawal.
- A panic while constructing the adapter (for example a failing `init`) is not caught by the suite.
- Capabilities and the event schema are declarations by the adapter author and are not verified.

## What the checks do not exercise

- **Authorization.** All authorizations are mocked, so a missing `require_auth` goes unnoticed (tracked).
- **Amount boundaries.** `NC-ACC-001` uses four positive amounts, including 1 and values above 10^12. Zero, negative and near-maximum amounts are not asserted (tracked).
- **Duplicate commitments.** The fixture rejects them; no check asserts it (tracked).
- **Event field types and values.** `NC-EVT-001` compares topic counts and field names. A field that keeps its name but changes type or content passes (tracked). Only the note's own `secret` bytes are searched for.
- **Rejection reasons.** Any error counts as a rejection. A withdrawal refused for the wrong reason is not distinguished.
- **Root policies other than "every historical root stays valid".** A pool with a bounded root window or expiry has a different documented policy than the one `NC-LIF-001` and `NC-RST-001` encode.
- **Storage coverage.** `min_state_ttl` reads the pool's instance and persistent entries. Temporary entries, the contract code entry and other contracts' entries are not read. `NC-TTL-001` asserts TTL numbers only right after writing and at half the documented lifetime; later steps are behavioral.
- **Archival.** `archive_all_state` expires every entry at once by advancing past the maximum entry TTL. Partial archival, restoration fees and archived contract code are not simulated.
- **Concurrency and ordering.** Operations run sequentially in one environment.
- **Costs.** Budgets and resource usage are not measured.

## Reports

- Plain text only; there is no JSON or other structured output (tracked). The README sample is pasted by hand and a test to keep it in step is tracked.
- A suite with no checks reports success. Review suite definitions.
- The `sdk` line is a constant compiled into Nullcheck, not read from your pool's lockfile.

## Fixture

- No cryptographic privacy. The nullifier is revealed in the clear, commitments are opaque chained hashes, and the root structure is a hash chain without membership proofs.
- `withdraw` does not authenticate the recipient or any caller.
- Roots never expire.
- It must never hold real funds.

## Project

- Pre-1.0: the API, check set and report text can change in a minor version. New checks are required by default in `Suite::new()`.
- Not published to crates.io. The dependency of `nullcheck` on the unpublished `nullcheck-reference-pool` crate has to be resolved before a publication.
- Not audited.
- Local test environment only; no testnet or mainnet runs.
- The compiled-Wasm run needs stellar-cli 30 or later to build the contract.
