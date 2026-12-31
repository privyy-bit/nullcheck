# Pool maintainers: integrate Nullcheck with your contract

This guide is for the maintainer of a Soroban privacy-pool contract who wants the eight Nullcheck checks to run against their own code in `cargo test` and in CI. It uses `SorobanAdapter`, the bundled adapter that drives a contract with six fixed entry points. If your entry points are named differently, read [Writing an adapter for a custom contract](custom-adapter.md) instead.

## Before you start

You need:

- a Soroban contract written with `soroban-sdk` 30.0.0 (Nullcheck pins `=30.0.0`; both must resolve to one version);
- Rust 1.91 or later;
- a way to run your contract's proof check with synthetic inputs in a test build. Nullcheck's default mock proof rule is `sha256("nullcheck-mock" || nullifier || root || amount_be)`. A real verifier needs a prover closure (step 4).

Nullcheck never needs keys, RPC endpoints or network access. Do not put real note secrets or keys in fixtures.

## Step 1: check your contract against the interface

`SorobanAdapter` calls these entry points by name. Types must match exactly, because the adapter encodes arguments with `into_val` and the host rejects mismatches.

| Entry point | Signature the adapter uses | Notes |
|---|---|---|
| `init` | `init(token: Address)` | Called once by the adapter right after registration. Must return `()` (a `Result<(), E>` return type is fine). Failure panics the factory |
| `deposit` | `deposit(from: Address, amount: i128, commitment: BytesN<32>)` | Must return `()`; failures are reported as rejections |
| `withdraw` | `withdraw(to: Address, amount: i128, nullifier: BytesN<32>, root: BytesN<32>, proof: Bytes)` | Must return `()` |
| `root` | `root() -> BytesN<32>` | The latest root |
| `is_known_root` | `is_known_root(root: BytesN<32>) -> bool` | |
| `is_spent` | `is_spent(nullifier: BytesN<32>) -> bool` | |

The checks also assume the following behavior. If your documented behavior differs, the matching check is the one that will tell you, and you should decide whether the documentation or the contract is wrong.

- Deposits move the asset from `from` into the pool contract's own balance, and the asset is a SEP-41 token (`SorobanAdapter` creates a Stellar Asset Contract and passes its address to `init`).
- A deposit changes `root()`, and the new root is accepted by `is_known_root`. Roots issued earlier stay known (root policy: all historical roots are accepted). If your pool expires old roots, `NC-LIF-001` and `NC-RST-001` describe behavior your pool does not have; see [Limitations](../limitations.md).
- Withdrawing marks the nullifier used (`is_spent` becomes `true`), pays the recipient exactly the amount and reduces custody by the same amount.
- Invalid proofs, unknown roots, used nullifiers and amounts above custody are rejected, and a rejected call leaves no observable state change.
- A repeated commitment is not exercised by any check, so the behavior is yours to define.
- Events are published by the pool contract under the topic kinds `deposit` and `withdraw`, with data published as a map of named fields (the default for `#[contractevent]`).
- State needed to operate lives in instance or persistent storage and is extended on write (see [TTL](../reference/checks.md#nc-ttl-001-storage-ttl-lifetime)).

## Step 2: add the dependency

In the crate that holds your pool's tests:

```toml
[dev-dependencies]
nullcheck = { git = "https://github.com/privyy-bit/nullcheck" }
soroban-sdk = { version = "=30.0.0", features = ["testutils"] }
```

Nullcheck is not on crates.io. For reproducible CI, pin a commit with `rev = "<commit>"` and commit your `Cargo.lock`.

## Step 3: build the adapter for a native run

`SorobanAdapter::build` takes a name, a version string for the report, the runtime, your documented TTL in ledgers, and a closure that registers your contract in the supplied `Env` and returns its address. The closure must not call `init`; the adapter does that.

```rust
use nullcheck::adapter::{Runtime, SorobanAdapter};
use nullcheck::Suite;

/// Ledgers your pool documents that its state stays live after a write.
const DOCUMENTED_TTL: u32 = 120_000;

fn my_pool() -> SorobanAdapter {
    SorobanAdapter::build(
        "my-pool",
        env!("CARGO_PKG_VERSION"),
        Runtime::Native,
        DOCUMENTED_TTL,
        |env| env.register(my_pool_crate::MyPool, ()),
    )
}

#[test]
fn pool_passes_nullcheck() {
    Suite::new().run(my_pool).assert_success();
}
```

`env.register(.., ())` registers a contract with no constructor arguments. If your contract has a `__constructor`, pass its arguments in the closure. The closure only receives the `Env`, though, so a constructor that needs the pool's asset address cannot get it there (the adapter creates the asset itself and passes it to `init`); such a contract needs a custom `PoolAdapter`.

`DOCUMENTED_TTL` is the promise `NC-TTL-001` holds you to: immediately after deposits, the smallest remaining TTL of the pool's persistent and instance entries must be at least this number, and half of it must still remain after half this many ledgers. Pick the number from your contract (for example the `extend_to` argument you pass to `extend_ttl`), not from what makes the test pass.

## Step 4: prove withdrawals with your verifier

With no further configuration the adapter builds the bundled mock proof, which your contract will reject. Provide a prover. It receives the test `Env`, the note, the root and the amount, and returns the proof bytes your contract accepts:

```rust
use nullcheck::adapter::{Note, Proof};
use soroban_sdk::{BytesN, Env};

fn my_proof(env: &Env, note: &Note, root: [u8; 32], amount: i128) -> Proof {
    // Build exactly what your verifier accepts for these public inputs.
    my_pool_crate::test_proof(
        env,
        &BytesN::from_array(env, &note.nullifier),
        &BytesN::from_array(env, &root),
        amount,
    )
    .to_array()
    .to_vec()
}

fn my_pool() -> SorobanAdapter {
    SorobanAdapter::build(/* as above */)
        .with_prover(my_proof)
}
```

`with_prover` sets the report's verifier line to `adapter-supplied prover (unconfirmed)` and the coverage line to `no conformance vectors were run; real proof verification is NOT claimed`. That is accurate: Nullcheck cannot know what your closure does. The `invalid-proof` capability uses `valid_proof` with its first byte XOR-ed with `0xff`. If your verifier accepts that mutated proof, `NC-PRF-001` fails with `withdraw with invalid proof accepted`.

A build in which the verifier is replaced for testing is a common pattern. Keep it behind a Cargo feature that never appears in your release build, and add a test that the shipped Wasm does not contain the test hook, as `tests/reference_wasm.rs` does for the fixture's `set_fault`.

If you can run published verifier vectors, record the run with `Conformance::run(source, &vectors, verify)` and pass the result with `.with_verifier(VerifierBackend::Confirmed(conformance))`. The report will then name the source and the vector counts. Nullcheck does not ship vectors or a verifier; see [Concepts](../concepts.md#verifier-backends-and-coverage-lines) and the [security page](../security-and-scope.md) for what this does and does not establish.

## Step 5: describe your events

The default schema is the bundled fixture's:

| Kind | Extra topics | Data fields |
|---|---:|---|
| `deposit` | 0 | `amount`, `commitment`, `root` |
| `withdraw` | 0 | `amount`, `nullifier`, `to` |

Replace it with the shapes your interface documents:

```rust
use nullcheck::adapter::EventSchema;

.with_event_schema(vec![
    EventSchema::new("deposit", 1, &["amount", "commitment", "root"]),
    EventSchema::new("withdraw", 0, &["amount", "nullifier", "to"]),
])
```

Rules the checks apply: the kind is the first topic symbol; the extra-topics number counts topics after the first; the field list must match the data map's symbol keys exactly (order does not matter). An event the schema does not list, a missing field or an extra field fails the check. The deposit and withdrawal checks require the kinds `deposit` and `withdraw` by those literal names; see [Writing an adapter](custom-adapter.md#pitfalls).

## Step 6: declare capabilities truthfully

`SorobanAdapter` declares all seven capabilities by default. If your contract genuinely cannot support something, remove it so the dependent checks report `unsupported` instead of failing for reasons unrelated to your pool:

```rust
use nullcheck::adapter::Capability;

let mut caps = Capability::all();
caps.remove(&Capability::PublicEvents);
let adapter = my_pool().with_capabilities(caps);
```

Removing a capability is a decision about coverage, not a fix. Required checks that become unsupported fail the job. If you accept the gap, mark them optional in the suite and write the reason down:

```rust
use nullcheck::CheckId;

Suite::new().optional(CheckId::EventSchema).run(my_pool).assert_success();
```

Note that removing `public-events` does not only affect `NC-EVT-001`: the deposit and withdrawal checks skip their event assertions when the capability is absent.

## Step 7: run it and read the report

```sh
cargo test --test nullcheck_suite -- --nocapture
```

(`nullcheck_suite` is whatever you named the integration test file. Passing tests hide output without `--nocapture`.) A green run prints the eight `[passed]` lines. For a red run, the section [Reading a failure](#reading-a-failure) below applies.

## Step 8: add a compiled-Wasm run

Native runs register your Rust code directly in the host. They do not exercise the compiled artifact or the host VM. For host-specific behavior (budget limits, conversion of arguments, the real deployed artifact) also run the compiled contract.

```sh
stellar contract build            # needs stellar-cli 30 or later
```

```rust
use nullcheck::adapter::wasm_adapter;

#[test]
fn compiled_pool_passes_nullcheck() {
    let wasm = std::fs::read("target/wasm32v1-none/release/my_pool.wasm").unwrap();
    Suite::new()
        .run(|| wasm_adapter("my-pool (wasm)", env!("CARGO_PKG_VERSION"), &wasm, DOCUMENTED_TTL))
        .assert_success();
}
```

`wasm_adapter` registers the bytes with `env.register(wasm, ())`. Read the file once outside the closure, as above. The test must find the artifact, so build before testing, as the repository's own [CI job](../developer/ci.md) does. The compiled run uses the default mock prover unless you chain `.with_prover(..)`; for a Wasm you can also use `examples/local_wasm.rs` as a starting point for a standalone binary that exits with the report's status.

## Reading a failure

Every failed check prints the invariant and the expected and observed public values:

```text
[failed     ] NC-LIF-001 note and root lifecycle (required)
    invariant: a used note stays used, double spends and unknown roots are rejected, rejection changes nothing
    expected : double spend rejected
    observed : double spend accepted
```

Use the [check catalogue](../reference/checks.md) to see the exact steps and the failure modes of each check, and the [troubleshooting page](../troubleshooting.md) for messages that come from the adapter or the setup.

## Common mistakes

| Mistake | Symptom | Fix |
|---|---|---|
| Registering with `init` already called | `init` runs twice; your `AlreadyInitialized` error panics the factory | Let the adapter call `init`; the register closure only registers |
| Forgetting `with_prover` for a real verifier | Every withdrawal-based check fails with your verifier's error (for the fixture, `Error(Contract, #6)` is `InvalidProof`) | Provide the prover |
| Documenting a TTL larger than the pool extends to | `NC-TTL-001` fails on `pool state TTL after writing` | Extend to the documented value, or document the real one |
| Marking required checks optional to get green | Report says `(optional)` and `unsupported`, job passes | Only do it with a written reason; prefer implementing the capability |
| Running `Suite::empty()` | Report `OK` with zero checks | Add checks with `require` or start from `Suite::new()` |
| Different `soroban-sdk` versions in the tree | Type errors about `Address` or `Env` | Pin `=30.0.0` everywhere (`cargo tree -d` shows duplicates) |
| Using real secrets or keys in a prover | They are never printed by Nullcheck, but they would be in your repository | Use synthetic data only |
| Relying on events for amounts but not declaring `public-events` | Event assertions silently skipped | Keep `public-events` declared when you have documented events |

## What a green run tells you

That, on the synthetic inputs the checks use, your contract behaved as described for each of the eight invariants, under the runtime and verifier backend the report names. It does not establish the soundness of your proof system, authorization behavior, behavior with other amounts or sequences, or anything about deployed contracts. Read [Security and scope](../security-and-scope.md) before you describe a green run to anyone else.
