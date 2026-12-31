# Nullcheck

Nullcheck is a Rust test crate for Soroban privacy-pool contracts. It packages a fixed set of eight conformance checks that you run from `cargo test` (or from a small binary) against your own pool contract, inside Soroban's local test environment. A run produces a plain-text report with one line per check, the invariant behind any failure, the expected and observed public values, and an exit code that a CI job can act on.

This documentation covers installation, the concepts behind the checks, a guide for each kind of reader, a complete reference derived from the source, and the developer workflow for contributing to Nullcheck itself.

## The problem

A privacy pool lets users deposit funds against a commitment and later withdraw them by revealing a nullifier and presenting a proof. The contract's visible behavior has to stay correct while the code underneath changes: the Soroban SDK is upgraded, a storage layout is refactored, a verifier is swapped, an event gains a field. Several properties matter after every such change:

- the pool's custody of the asset equals deposits minus withdrawals, with no unit lost or created;
- a withdrawal with a bad proof, an unknown root or an already-used nullifier is rejected and changes nothing;
- public events carry only the fields the interface documents, and none of the note's secret material;
- the state the pool needs to operate (spent markers, known roots) is extended far enough and survives archival and restoration.

Each pool team can write these tests itself. Nullcheck provides them once, with stable identifiers (`NC-ACC-001` through `NC-RST-001`), a consistent report format, and a mutation suite that shows each check fails when the property it guards is broken.

## Who it is for

| Reader | Start here |
|---|---|
| Maintainer of a Soroban privacy pool who wants these checks in CI | [Quick start](quickstart.md), then [Pool maintainers](guides/maintainers.md) |
| Maintainer whose contract uses other entry-point names | [Writing an adapter for a custom contract](guides/custom-adapter.md) |
| CI or release engineer wiring the suite into a pipeline | [CI engineers](guides/ci-engineers.md) |
| Security reviewer or auditor reading a Nullcheck report | [Security reviewers](guides/reviewers.md) and [Security and scope](security-and-scope.md) |
| Contributor adding a check, a fault mode or an adapter | [Contributors](guides/contributors.md) and the [developer guide](developer/setup.md) |

## What it does

- Registers your contract (native Rust or compiled Wasm) in a fresh `soroban_sdk::Env` for every check, so no check can depend on another's state.
- Drives the contract through a small trait, `PoolAdapter`: fund an account, deposit, withdraw, read balances, roots, spent markers and events, advance ledgers.
- Runs eight checks: accounting conservation, deposit behavior, withdrawal behavior, rejected proof input, note and root lifecycle, public event schema, storage TTL lifetime, and archived state restoration. See the [check catalogue](reference/checks.md).
- Reports each check as `passed`, `failed` or `unsupported`. A check is required by default, and a required check that the adapter cannot run fails the job. See [Concepts](concepts.md).
- States in every report which runtime executed (native or compiled Wasm) and which verifier backend was used, with a coverage line saying what that does not prove.

## What it does not do

- **It does not verify zero-knowledge proofs.** The bundled verifier is a mock: a SHA-256 digest comparison defined by the fixture. Reports for it say `real proof verification is NOT covered`. No proof-system coverage is claimed.
- It does not audit a contract. It checks a fixed list of observable behaviors on a fixed set of synthetic inputs. See [Security and scope](security-and-scope.md).
- It does not talk to a network. Everything runs in the local test host; there is no RPC endpoint, no testnet account and no credential involved.
- It does not check deposit authorization: the adapter mocks all authorizations. See [Limitations](limitations.md).
- It does not produce JSON or other machine-readable reports. Output is plain text plus an exit code. This is a tracked [Wave issue](wave-issues.md).

## Status

Version 0.1.0, pre-1.0. The API can change between minor versions. The crate has not been published to crates.io; use it as a git dependency. It has not been audited, the bundled fixture has no cryptographic privacy and must never hold real funds, and the intended use is local development and CI only. The pinned toolchain is `soroban-sdk` 30.0.0 and Rust 1.91 or later; see [Compatibility](compatibility.md).

## How the pieces fit

```text
 your CI job / cargo test
          |
          v
   +-------------+      factory()      +--------------------+
   |    Suite    |-------------------->|  PoolAdapter       |  one fresh adapter
   | (checks +   |   once per check    |  (SorobanAdapter   |  (fresh Env) per check
   |  required / |                     |   or your own)     |
   |  optional)  |                     +---------+----------+
   +------+------+                               |
          |  capabilities gate each check        | deposit / withdraw / reads
          |  (missing -> unsupported)            v
          |                              +---------------+
          |                              | contract under|   native Rust or
          |                              | test          |   compiled Wasm
          |                              +---------------+
          v
   +-------------+     render()      "[passed     ] NC-ACC-001 ..."
   |   Report    |-----------------> coverage lines, result OK / FAIL
   +------+------+
          |  exit_code(): 0 or 1
          v
   CI pass / fail

 Bundled with the crate:
   fixtures/reference-pool   synthetic pool (mock verifier) used by the examples,
                             the tests and the mutation suite
   SorobanAdapter            adapter for any contract exposing the six documented
                             entry points
```

The **suite** (`Suite`) selects checks and decides which are required. The **adapter** (`PoolAdapter`, with `SorobanAdapter` as the ready-made implementation) is the only code that touches your contract. The **reference fixture** (`nullcheck-reference-pool`) is a deliberately simple pool that passes every check, and it has a test-only `fault-injection` feature so the repository's own tests can prove that each check fails when it should.

## Reading order

1. [Quick start](quickstart.md): run the suite against the bundled fixture and read the report.
2. [Concepts and worked examples](concepts.md): what passed, failed and unsupported mean, with numbers.
3. The guide for your role (table above).
4. [Reference](reference/api.md) when you need an exact signature, check or fault mode.
5. [Limitations](limitations.md) before you describe what a green run means.

Maintainer contact is the GitHub login [privyy-bit](https://github.com/privyy-bit). Nullcheck is licensed under Apache-2.0.
