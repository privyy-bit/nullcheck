# Glossary

**Accounting conservation.** The property that starting balances plus deposits minus withdrawals equal the pool's custody of the asset. Checked by `NC-ACC-001` with balances read from the asset contract.

**Adapter.** An implementation of the `PoolAdapter` trait: the layer between the checks and a contract. `SorobanAdapter` is the bundled implementation. See [Adapter and capabilities](reference/adapter.md).

**Archival.** When a persistent ledger entry's time to live runs out it is archived and must be restored before use. Temporary entries are deleted instead. Nullcheck's `archive_all_state` advances the local ledger past the maximum entry TTL to simulate this.

**Base unit.** The smallest indivisible unit of the pool's asset. All amounts in Nullcheck are `i128` counts of base units.

**Capability.** A declared ability of an adapter (`Capability` enum): `deposit`, `withdraw`, `invalid-proof`, `note-state`, `public-events`, `ttl-advance`, `state-ttl`. Checks list the capabilities they need.

**Check.** One conformance test with a stable id (`NC-XXX-NNN`), an invariant sentence and required capabilities. Eight are bundled.

**Commitment.** The 32-byte value published when a note is deposited. In the fixture it is an opaque identifier chained into the root with SHA-256.

**Conformance (`Conformance`).** A record that a verifier function agreed with a set of published vectors (at least one valid and one invalid). It is the only way to obtain `VerifierBackend::Confirmed`.

**Custody.** The pool contract's own balance of the asset, read from the asset contract (`pool_balance()`).

**Fault injection.** A test-only Cargo feature of the reference pool that adds a `set_fault(code)` function and alternative behaviors, used to prove that checks fail when they should. Never enabled in the shipped Wasm.

**Fixture.** The bundled synthetic pool in `fixtures/reference-pool` (crate `nullcheck-reference-pool`). It models the lifecycle of a pool with no cryptographic privacy.

**Mock verifier.** The fixture's proof rule: a proof is valid if it equals `sha256("nullcheck-mock" || nullifier || root || amount_be)`. It is not a zero-knowledge verifier.

**Mutation test.** A test in `tests/mutations.rs` that turns on one fault in the fixture and asserts that the intended check fails.

**Note.** Synthetic test material for one deposit: `secret`, `nullifier`, `commitment`. `Debug` output is always `Note { <redacted> }`.

**Nullifier.** The 32-byte value revealed when a note is withdrawn. A pool records it as spent so the note cannot be withdrawn twice.

**Outcome.** The result of a check: `passed`, `failed` or `unsupported`.

**Proof.** Opaque bytes (`Vec<u8>`) that the pool's verifier must accept for a nullifier, root and amount.

**Prover.** The closure an adapter uses to build a valid proof. The default builds the fixture's mock proof; `with_prover` replaces it.

**Public event.** A contract event as an outside observer sees it: the first topic symbol, the number of further topics and the sorted names of the data fields. The raw XDR is kept only to scan for secret bytes and is never printed.

**Required check.** A check whose `unsupported` outcome fails the job. All checks are required in `Suite::new()`.

**Restoration.** Bringing an archived persistent entry back into the ledger. In the local test host this happens automatically when a contract call touches the entry. `NC-RST-001` verifies that the pool's state is still correct after archival.

**Root.** The 32-byte value summarizing the pool's commitments after each deposit. In the fixture `root' = sha256(root || commitment)`, starting from 32 zero bytes. Every root ever produced stays valid.

**SAC (Stellar Asset Contract).** The built-in token contract for a classic asset, exposing the SEP-41 interface. `SorobanAdapter` creates one per environment as the pool's asset.

**SEP-41.** The Soroban token interface. The adapter reads balances and mints test funds through it.

**Suite.** The set of selected checks and their required or optional status (`Suite`).

**TTL (time to live).** The number of ledgers until a ledger entry expires. Contracts extend it with `extend_ttl(threshold, extend_to)`.

**Wasm runtime.** Execution of a compiled `.wasm` build of the contract in the host's virtual machine, as opposed to native execution of the Rust source registered directly in the test host.
