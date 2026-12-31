# Troubleshooting

Find the message you see, then follow the cause and fix. Messages are quoted from real runs where marked. For what a check asserts, see the [check catalogue](reference/checks.md).

## Build and setup

| Message or symptom | Cause | Fix |
|---|---|---|
| `error: soroban-sdk requires stellar-cli v30.0.0+ to build a contract` (from the SDK's build script) | The contract was built with `cargo build` or with a stellar-cli older than 30 | Install stellar-cli 30 or later and run `stellar contract build --package <name>`. CI uses `stellar/stellar-cli@v30.0.1` |
| `build the Wasm first (<path>): <os error>` | `tests/reference_wasm.rs` cannot find the compiled file | Build it first, or set `NULLCHECK_REFERENCE_WASM` to its path |
| `reference_wasm` shows `running 0 tests` | The `wasm-tests` feature is off | Add `--features wasm-tests` |
| `usage: local_wasm <pool.wasm> <documented-ttl-ledgers>`, exit status 2 | Missing or non-numeric argument | Pass the Wasm path and an unsigned integer |
| `cannot read <path>: <error>`, exit status 2 | Wrong path or permissions | Check the path |
| Type errors mentioning `Address`, `Env` or `BytesN` from two crates | Two `soroban-sdk` versions in the dependency tree | Pin `=30.0.0` everywhere and check with `cargo tree -d` |
| `error: the lock file needs to be updated but --locked was passed` | `Cargo.lock` is out of date | Run without `--locked`, commit the lockfile |
| The first build takes minutes | `soroban-sdk` and the host compile with test utilities | Use a build cache (`Swatinem/rust-cache@v2` in CI) |

## The run itself

| Message or symptom | Cause | Fix |
|---|---|---|
| The whole run panics with `HostError: Error(Value, InvalidInput)` and the log shows `mis-tagged object reference` (observed) | An `Address` created in one adapter's environment was used with another adapter | Create accounts and notes from the adapter that you call; never reuse them across adapters |
| The run panics at construction with a `HostError` or your `init` error | `init` failed inside `SorobanAdapter::build`: the register closure already initialized the contract, or `init` has a different signature | Do not call `init` in the closure; make `init(token: Address)` match |
| `[unsupported]` with `missing capabilities: ...` and `result  : FAIL` | A required check needs a capability the adapter did not declare | Implement and declare it, or mark the check optional with a written reason |
| `result  : OK` and no check lines | `Suite::empty()` with no checks added | Start from `Suite::new()` or add checks |
| `expected : check completes without an unexpected host panic` / `observed : unexpected panic in adapter or contract` | The adapter or contract panicked inside a check | Run the failing scenario by hand; the panic message and host event log are on standard error |
| `expected : deposit succeeds` / `observed : deposit rejected: contract error: Error(Contract, #N)` | The deposit setup step was refused | Look up `#N` in your contract's error enum. Typical causes: insufficient balance because the adapter funds a different asset, duplicate commitment, an amount rule |
| `expected : withdraw succeeds` / `observed : withdraw rejected: contract error: Error(Contract, #N)` for every withdrawal check | Prover and verifier disagree (for the bundled fixture `#6` is `InvalidProof`) | Provide the right `with_prover`; check the nullifier, root and amount order your verifier uses |
| `expected : event kind = "deposit"` / `observed : event kind = "<other>"` | `NC-DEP-001` and `NC-WDR-001` require the kinds `deposit` and `withdraw` when `public-events` is declared | Rename the events, or drop the capability and accept `unsupported` event coverage |
| `expected : event kind in documented schema [...]` / `observed : undocumented event kind "<k>"` | An event kind is not in `event_schema()` | Add it to the schema if documented, or remove the event |
| `expected : number of pool events = 2` with a different observed count | The pool emitted more or fewer events than one per operation | Reduce to one event per deposit and per withdrawal, or adjust the pool's documentation and the check |
| ``fields of `deposit` event = [...]`` mismatch | A field was added, removed or renamed | Correct the contract or the schema passed to `with_event_schema` |
| `expected : pool state TTL after writing >= N ledgers` | A write path does not extend an entry far enough, or the documented number exceeds the real one | Extend every written entry and the instance to the documented value, or document the real value |
| `expected : pool state TTL at half lifetime >= N ledgers` | Entries are extended but with a shorter value than documented | As above |
| `used marker lost` (in `NC-RST-001`) | Spent markers or needed state are in temporary storage | Use persistent storage for state that must survive archival |
| `expected : used note still marked used ...` in `NC-TTL-001` | The marker disappeared while the pool was idle | Check storage type and extension |
| `expected : pool custody after deposit = X` / `observed ... = Y` | Custody did not move by the deposited amount | A fee, a missing transfer, or the adapter reading the wrong account |
| A failure for a pool that follows a different root policy | `NC-LIF-001` and `NC-RST-001` assume every historical root stays valid | See [Limitations](limitations.md); document the difference and consider an optional or custom check |

## Passing tests print nothing

`cargo test` hides output of passing tests. To see the report: `cargo test -- --nocapture` with a `println!("{}", report.render())` in the test, or use an example that prints and exits with `report.exit_code()`.

## The report differs between native and Wasm

The checks are identical, so a difference points to a real difference between the Rust source and the compiled artifact (conversion of arguments, a feature enabled in one build only, a stale `.wasm`). Rebuild the Wasm, confirm the file the test reads (`NULLCHECK_REFERENCE_WASM` or the default path) and diff the two reports.

## Slow runs

The suite creates a fresh environment per check and the mutation tests run the whole suite once per fault. With a warm cache the bundled tests take seconds. If your adapter constructor is slow (for example, loading a large Wasm file on each call), read the file once outside the factory, as in the [maintainer guide](guides/maintainers.md#step-8-add-a-compiled-wasm-run).

## Still stuck

Search the [issues](https://github.com/privyy-bit/nullcheck/issues) and open a bug report with: the Nullcheck commit, your `soroban-sdk` version, the full rendered report, and a description of the adapter (bundled or custom). Do not paste real keys or secrets. For security-relevant findings use private vulnerability reporting instead; see [Security and scope](security-and-scope.md#reporting).
