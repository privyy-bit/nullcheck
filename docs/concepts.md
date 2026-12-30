# Concepts and worked examples

**Adapter.** The interface between the checks and a pool: deposit, withdraw, read balances and public state, advance ledgers.
`SorobanAdapter` drives a contract in a fresh local `Env`.

**Capability.** What an adapter can do (`deposit`, `withdraw`, `invalid-proof`, `note-state`, `public-events`, `ttl-advance`,
`state-ttl`). Each check lists the capabilities it needs.

**Outcome.** `passed`, `failed` or `unsupported`. A check is *required* by default: an `unsupported` required check fails CI.
Mark a check optional to let it report `unsupported` without failing.

## Worked example: accounting

`NC-ACC-001` deposits four notes of 1, 7, 1,000,000,000,000 and 12,345,678,901 base units, then withdraws the 1-unit note
and the 1,000,000,000,000 note. Pool custody starts at 0, so it must end at
`1 + 7 + 1,000,000,000,000 + 12,345,678,901 - 1 - 1,000,000,000,000 = 12,345,678,908`. The check reads the pool's token
balance independently after every step and compares it with this running sum. A pool that keeps a fee, or pays out one unit
too many, fails with the expected and observed values in the report.

## Worked example: rejected proof

The adapter builds its standard invalid proof, submits a withdrawal and expects a rejection. `NC-PRF-001` then checks that the
pool balance, the used-note set and the root are the same as before the attempt.

## Coverage notes

Every report prints the runtime (native or compiled Wasm) and the verifier backend. With the bundled mock verifier the report
says real proof verification is not covered. Only a run of published conformance vectors can change that line.
