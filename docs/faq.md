# Frequently asked questions

## General

**What is Nullcheck in one sentence?**
A Rust test crate that runs eight conformance checks (accounting, deposit, withdrawal, rejected proof, note and root lifecycle, public events, storage TTL, archival restoration) against a Soroban privacy-pool contract in the local test environment and reports `passed`, `failed` or `unsupported` per check.

**Does it verify zero-knowledge proofs?**
No. The bundled verifier is a mock, and every report states that real proof verification is not covered. If you plug in your own prover, the report says `adapter-supplied prover (unconfirmed)`. See [Security and scope](security-and-scope.md).

**Is it a security audit?**
No. It runs a fixed list of observable checks on fixed synthetic inputs. A green run tells you those behaviors held; it does not replace review of your contract and proof system.

**Does it talk to testnet or mainnet?**
No. Everything runs in `soroban-sdk`'s local test `Env`. There is no RPC, no account and no key.

**Can I run it against a deployed contract?**
No. You register a build (native source or `.wasm`) in the local environment.

**Which pools does it work with?**
Any contract that exposes the six entry points of `SorobanAdapter`, or any contract for which you write a `PoolAdapter`. It is not tied to one project's implementation; the bundled fixture is a synthetic pool.

**Is it on crates.io?**
Not yet. Use a git dependency.

## Using it

**Why is every check "required" by default?**
So that a missing capability declaration cannot silently remove a guarantee. A required check that the adapter cannot run is `unsupported` and fails the job. Use `Suite::optional(id)` when you decide to accept the gap.

**What is the difference between `failed` and `unsupported`?**
`failed`: the check ran and an assertion did not hold, an operation it needed was refused, or it panicked. `unsupported`: the adapter did not declare a capability the check needs, so the check was not run. See [Concepts](concepts.md#outcomes-passed-failed-unsupported).

**My report is `OK` but shows no checks.**
You built the suite with `Suite::empty()` and added nothing. An empty suite succeeds.

**All my withdrawal checks fail with `Error(Contract, #N)`.**
Most often the adapter's proof does not match what your contract verifies. Provide a prover with `with_prover`. Map `#N` through your contract's error enum. See [Troubleshooting](troubleshooting.md).

**Why do `NC-DEP-001` and `NC-WDR-001` fail on the event kind?**
When the adapter declares `public-events`, these checks require the newest event to be named `deposit` or `withdraw`. If your events have other names, rename them or leave the capability undeclared. See the [adapter walkthrough](guides/custom-adapter.md#pitfalls).

**Can I run just one check?**
Yes: `Suite::empty().require(CheckId::Accounting).run(adapter)`.

**How do I get the report in a passing `cargo test`?**
Print it yourself and run with `-- --nocapture`: `println!("{}", report.render())`. Cargo hides output of passing tests by default.

**Can I get JSON?**
Not in 0.1.0. You can build your own output from `Report::results`, whose fields are public. A JSON report is a tracked task.

**Why does the suite call my factory so many times?**
Once for the report header and once per check, so that every check starts from independent ledger state.

## Results

**What does `NC-TTL-001` actually read?**
`min_state_ttl()`: the smallest remaining TTL over the pool's instance and persistent ledger entries, from the environment's ledger snapshot. It does this because the local host restores expired persistent entries automatically, which hides a missing `extend_ttl` from ordinary calls.

**Why is the observed TTL `4095` in a failing TTL report?**
It is the harness's minimum persistent TTL (4,096) minus one ledger; it means the entry was written but never extended.

**Why does the fixture pass `NC-RST-001` but a pool with temporary spent markers fail?**
Archival restores persistent and instance entries but deletes temporary ones. A spent marker in temporary storage disappears, so the note could be spent again.

**What do the `coverage:` lines mean?**
They state what the run does not prove: whether the verifier is real, and whether the compiled Wasm ran. They come from the adapter's declared runtime and verifier backend.

**Can a `Confirmed` verifier backend be faked?**
It cannot be built without running `Conformance::run` over a vector set with valid and invalid cases. But the function you pass is yours; Nullcheck cannot know whether it is the verifier your contract uses.

## Project

**Which Soroban SDK version does it support?**
`soroban-sdk` 30.0.0, pinned exactly. See [Compatibility](compatibility.md).

**Who maintains it and how do I reach them?**
The maintainer is the GitHub user [privyy-bit](https://github.com/privyy-bit). Use GitHub issues for bugs and tasks and private vulnerability reporting for security reports.

**How do I contribute?**
See [Contributors](guides/contributors.md) and [Contributing](project/contributing.md). Tasks are in [Wave issues](wave-issues.md).

**What license is it under?**
Apache-2.0.
