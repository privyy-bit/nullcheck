# Writing an adapter for a custom contract

`SorobanAdapter` drives any contract that exposes six fixed entry-point names (`init`, `deposit`, `withdraw`, `root`, `is_known_root`, `is_spent`). When your contract uses other names or other argument shapes, you implement the `PoolAdapter` trait yourself. This page does that end to end for a small contract whose entry points are called `setup`, `put`, `take`, `tip`, `known` and `used`. The code below was compiled and run against `soroban-sdk` 30.0.0 and this repository; the report in the [run section](#run-it) is its real output.

Make sure first that you need this. You do not if:

- the names and argument types already match `SorobanAdapter`, only the proof rule, events or capabilities differ: use `with_prover`, `with_event_schema` and `with_capabilities` (see [Pool maintainers](maintainers.md));
- you only want to run a compiled Wasm: use `wasm_adapter`.

You do need `PoolAdapter` when entry points are named differently (configurable names are a tracked [Wave issue](../wave-issues.md)), when argument shapes differ, or when commitments need a real scheme (override `make_note`).

## Project layout

```text
minipool/
├── Cargo.toml
├── src/lib.rs          # the contract under test
└── tests/nullcheck.rs  # the adapter and the suite run
```

```toml
[package]
name = "minipool"
version = "0.1.0"
edition = "2021"

[lib]
crate-type = ["cdylib", "rlib"]

[dependencies]
soroban-sdk = "=30.0.0"

[dev-dependencies]
soroban-sdk = { version = "=30.0.0", features = ["testutils"] }
nullcheck = { git = "https://github.com/privyy-bit/nullcheck" }
```

Pin `soroban-sdk` to the exact version Nullcheck pins. Cargo must resolve a single `soroban-sdk`, and `Address`, `Env` and `BytesN` from two versions are different types.

## The contract under test

This is a complete pool in the shape Nullcheck exercises. It uses a different mock proof rule from the bundled fixture (a SHA-256 over a different domain string), which is the usual situation for a pool under test. In a real project this is your contract, with its real verifier or a test build with the verifier swapped out.

```rust
//! A minimal pool with its own entry-point names: setup, put, take, tip, known, used.
#![no_std]

use soroban_sdk::{
    contract, contracterror, contractevent, contractimpl, contracttype, token, Address, Bytes,
    BytesN, Env,
};

const BUMP_THRESHOLD: u32 = 60_000;
pub const BUMP_TO: u32 = 120_000;

#[contracttype]
#[derive(Clone)]
enum Key {
    Asset,
    Tip,
    Root(BytesN<32>),
    Cm(BytesN<32>),
    Used(BytesN<32>),
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Error {
    Already = 1,
    BadAmount = 2,
    UnknownRoot = 3,
    Spent = 4,
    BadProof = 5,
    Short = 6,
    Duplicate = 7,
}

#[contractevent(topics = ["deposit"])]
pub struct Put {
    pub commitment: BytesN<32>,
    pub amount: i128,
    pub root: BytesN<32>,
}

#[contractevent(topics = ["withdraw"])]
pub struct Take {
    pub nullifier: BytesN<32>,
    pub to: Address,
    pub amount: i128,
}

pub fn proof_for(env: &Env, nf: &BytesN<32>, root: &BytesN<32>, amount: i128) -> BytesN<32> {
    let mut buf = Bytes::from_slice(env, b"minipool");
    buf.append(&Bytes::from_array(env, &nf.to_array()));
    buf.append(&Bytes::from_array(env, &root.to_array()));
    buf.append(&Bytes::from_array(env, &amount.to_be_bytes()));
    env.crypto().sha256(&buf).into()
}

fn bump(env: &Env, key: &Key) {
    env.storage()
        .persistent()
        .extend_ttl(key, BUMP_THRESHOLD, BUMP_TO);
}

#[contract]
pub struct MiniPool;

#[contractimpl]
impl MiniPool {
    pub fn setup(env: Env, asset: Address) -> Result<(), Error> {
        if env.storage().instance().has(&Key::Asset) {
            return Err(Error::Already);
        }
        let genesis = BytesN::from_array(&env, &[0u8; 32]);
        env.storage().instance().set(&Key::Asset, &asset);
        env.storage().instance().set(&Key::Tip, &genesis);
        env.storage()
            .persistent()
            .set(&Key::Root(genesis.clone()), &true);
        bump(&env, &Key::Root(genesis));
        env.storage().instance().extend_ttl(BUMP_THRESHOLD, BUMP_TO);
        Ok(())
    }

    pub fn put(env: Env, who: Address, amt: i128, cm: BytesN<32>) -> Result<(), Error> {
        who.require_auth();
        if amt <= 0 {
            return Err(Error::BadAmount);
        }
        if env.storage().persistent().has(&Key::Cm(cm.clone())) {
            return Err(Error::Duplicate);
        }
        let asset: Address = env.storage().instance().get(&Key::Asset).unwrap();
        token::Client::new(&env, &asset).transfer(&who, env.current_contract_address(), &amt);
        let prev: BytesN<32> = env.storage().instance().get(&Key::Tip).unwrap();
        let mut buf = Bytes::from_array(&env, &prev.to_array());
        buf.append(&Bytes::from_array(&env, &cm.to_array()));
        let root: BytesN<32> = env.crypto().sha256(&buf).into();
        env.storage().instance().set(&Key::Tip, &root);
        env.storage().persistent().set(&Key::Cm(cm.clone()), &true);
        bump(&env, &Key::Cm(cm.clone()));
        env.storage()
            .persistent()
            .set(&Key::Root(root.clone()), &true);
        bump(&env, &Key::Root(root.clone()));
        env.storage().instance().extend_ttl(BUMP_THRESHOLD, BUMP_TO);
        Put {
            commitment: cm,
            amount: amt,
            root,
        }
        .publish(&env);
        Ok(())
    }

    pub fn take(
        env: Env,
        to: Address,
        amt: i128,
        nf: BytesN<32>,
        root: BytesN<32>,
        proof: Bytes,
    ) -> Result<(), Error> {
        if amt <= 0 {
            return Err(Error::BadAmount);
        }
        if !env.storage().persistent().has(&Key::Root(root.clone())) {
            return Err(Error::UnknownRoot);
        }
        if env.storage().persistent().has(&Key::Used(nf.clone())) {
            return Err(Error::Spent);
        }
        let want: Bytes = proof_for(&env, &nf, &root, amt).into();
        if proof != want {
            return Err(Error::BadProof);
        }
        let asset: Address = env.storage().instance().get(&Key::Asset).unwrap();
        let client = token::Client::new(&env, &asset);
        let me = env.current_contract_address();
        if client.balance(&me) < amt {
            return Err(Error::Short);
        }
        env.storage()
            .persistent()
            .set(&Key::Used(nf.clone()), &true);
        bump(&env, &Key::Used(nf.clone()));
        bump(&env, &Key::Root(root));
        env.storage().instance().extend_ttl(BUMP_THRESHOLD, BUMP_TO);
        client.transfer(&me, &to, &amt);
        Take {
            nullifier: nf,
            to,
            amount: amt,
        }
        .publish(&env);
        Ok(())
    }

    pub fn tip(env: Env) -> BytesN<32> {
        env.storage().instance().get(&Key::Tip).unwrap()
    }

    pub fn known(env: Env, root: BytesN<32>) -> bool {
        env.storage().persistent().has(&Key::Root(root))
    }

    pub fn used(env: Env, nf: BytesN<32>) -> bool {
        env.storage().persistent().has(&Key::Used(nf))
    }
}
```

Things the checks depend on, all visible in the code above:

- `put` (the deposit) requires the depositor's authorization, rejects non-positive amounts and duplicate commitments, moves the asset into the pool's own balance, derives a new root, and publishes an event named `deposit` whose data fields are `amount`, `commitment` and `root`.
- `take` (the withdrawal) rejects unknown roots, used nullifiers, wrong proofs and amounts above custody, marks the nullifier used in persistent storage, and publishes an event named `withdraw` with `amount`, `nullifier` and `to`.
- Every write extends the persistent entries and the instance to `BUMP_TO` ledgers (120,000), which is the number the adapter will document as the storage lifetime.
- The event names are `deposit` and `withdraw`, although the functions are `put` and `take`. This matters; see [Pitfalls](#pitfalls).

## Writing the adapter, step by step

The full file is at the end of this section. The decisions in it, in order:

1. **Build the environment with `SorobanAdapter::fresh_env()`.** It returns a new `Env` with a deterministic ledger (sequence 1,000, timestamp 1,700,000,000, `min_persistent_entry_ttl` 4,096, `max_entry_ttl` 6,312,000) and `mock_all_auths()` on. Using it keeps your report comparable with the bundled adapters. You can build your own `Env` if you need other settings.
2. **Create the asset.** `env.register_stellar_asset_contract_v2(admin).address()` creates a Stellar Asset Contract, the SEP-41 token the pool holds. `new_funded_account` mints to a fresh `Address::generate` with `StellarAssetClient::mint`; `balance_of` reads `token::Client::balance`. Balances therefore come from the asset contract and not from the pool, which is what makes the accounting check independent.
3. **Register the pool and initialize it.** `env.register(MiniPool, ())` registers the contract natively with no constructor arguments, and `setup` is invoked with the asset address. For a compiled Wasm you would call `env.register(wasm_bytes, ())` instead.
4. **Map entry points in `deposit` and `withdraw`.** Arguments are converted into a `soroban_sdk::Vec<Val>` with `into_val`. The call goes through `try_invoke_contract::<(), soroban_sdk::Error>`, whose nested `Result` distinguishes success from contract errors and host errors. Anything that is not `Ok(Ok(()))` becomes a `Rejection` with a debug string for the report. A trapping contract (a panic) is also a host error and therefore also a rejection, which is what the checks need when a call must be refused.
5. **Copy events right after each successful call.** The host keeps only the events of the last invocation, so the adapter collects them immediately after every success, filtered to the pool's address so asset-contract events are excluded. Each becomes a `PublicEvent`: the first topic symbol as `kind`, the number of further topics as `extra_topics`, the sorted data-map keys as `fields`, and the XDR bytes as `raw`. `raw` is used only to search for the note's secret; `PublicEvent`'s `Debug` output hides it.
6. **Reads use `invoke_contract`.** `current_root`, `is_known_root` and `is_spent` call the view functions and panic on failure, as a read that cannot run should not be mistaken for a negative answer.
7. **Proofs.** `valid_proof` builds exactly what your verifier accepts for the nullifier, root and amount. `invalid_proof` must be an input the verifier rejects; flipping a byte of the valid proof is the convention. For a real verifier this is where you plug in your proof generation or a stored valid proof.
8. **Time and storage.** `advance_ledgers` moves the ledger sequence. `archive_all_state` advances past `max_entry_ttl`, after which every persistent entry written so far has expired. `documented_ttl_ledgers` returns the lifetime you promise (`BUMP_TO`). `min_state_ttl` reads the ledger snapshot and returns the smallest remaining TTL (live-until ledger minus the current sequence) over the pool's instance and persistent entries, or 0 if there are none or any has expired.
9. **Declare capabilities honestly.** `Capability::all()` is correct here because every method above is really implemented. Remove a capability for anything you cannot do and the dependent checks will report `unsupported` rather than pass vacuously.
10. **Describe yourself.** `info()` names the adapter, version, runtime, verifier backend and network. These strings appear verbatim in the report header.

### The complete test file

```rust
//! Integration test: run Nullcheck against `MiniPool` through a hand-written adapter.

use std::cell::RefCell;
use std::collections::BTreeSet;

use minipool::{proof_for, MiniPool, BUMP_TO};
use nullcheck::adapter::{
    AdapterInfo, Capability, EventSchema, Note, PoolAdapter, Proof, PublicEvent, Rejection,
    Runtime, SorobanAdapter, VerifierBackend,
};
use soroban_sdk::testutils::{Address as _, Events as _, Ledger as _};
use soroban_sdk::xdr::{
    ContractDataDurability, ContractEventBody, LedgerKey, Limits, ScAddress, ScVal, WriteXdr,
};
use soroban_sdk::{token, Address, Bytes, BytesN, Env, IntoVal, Symbol, Val};

struct MiniAdapter {
    env: Env,
    pool: Address,
    asset: Address,
    events: RefCell<Vec<PublicEvent>>,
}

impl MiniAdapter {
    fn new() -> MiniAdapter {
        // Same environment the bundled adapter uses: deterministic ledger, mocked auths.
        let env = SorobanAdapter::fresh_env();
        let admin = Address::generate(&env);
        let asset = env.register_stellar_asset_contract_v2(admin).address();
        let pool = env.register(MiniPool, ());
        let args: soroban_sdk::Vec<Val> = (asset.clone(),).into_val(&env);
        env.invoke_contract::<()>(&pool, &Symbol::new(&env, "setup"), args);
        MiniAdapter {
            env,
            pool,
            asset,
            events: RefCell::new(Vec::new()),
        }
    }

    fn b32(&self, bytes: &[u8; 32]) -> BytesN<32> {
        BytesN::from_array(&self.env, bytes)
    }

    fn call(&self, func: &str, args: soroban_sdk::Vec<Val>) -> Result<(), Rejection> {
        let result = self.env.try_invoke_contract::<(), soroban_sdk::Error>(
            &self.pool,
            &Symbol::new(&self.env, func),
            args,
        );
        match result {
            Ok(Ok(())) => {
                // The host keeps only the last invocation's events: copy them now.
                self.collect_events();
                Ok(())
            }
            other => Err(Rejection {
                reason: format!("{other:?}"),
            }),
        }
    }

    fn collect_events(&self) {
        let all = self.env.events().all().filter_by_contract(&self.pool);
        for event in all.events() {
            let ContractEventBody::V0(body) = &event.body;
            let kind = match body.topics.first() {
                Some(ScVal::Symbol(s)) => s.to_utf8_string_lossy(),
                _ => String::new(),
            };
            let mut fields: Vec<String> = match &body.data {
                ScVal::Map(Some(map)) => map
                    .iter()
                    .filter_map(|entry| match &entry.key {
                        ScVal::Symbol(s) => Some(s.to_utf8_string_lossy()),
                        _ => None,
                    })
                    .collect(),
                _ => Vec::new(),
            };
            fields.sort();
            self.events.borrow_mut().push(PublicEvent {
                kind,
                extra_topics: body.topics.len().saturating_sub(1),
                fields,
                raw: event.to_xdr(Limits::none()).expect("event encodes"),
            });
        }
    }
}

impl PoolAdapter for MiniAdapter {
    fn info(&self) -> AdapterInfo {
        AdapterInfo {
            name: "minipool (docs walkthrough)".into(),
            version: "0.0.1".into(),
            runtime: Runtime::Native,
            verifier: VerifierBackend::Mock,
            network: "local soroban test env (no network access)".into(),
            sdk_version: nullcheck::SOROBAN_SDK_VERSION.into(),
        }
    }

    fn capabilities(&self) -> BTreeSet<Capability> {
        Capability::all()
    }

    fn new_funded_account(&self, amount: i128) -> Address {
        let who = Address::generate(&self.env);
        token::StellarAssetClient::new(&self.env, &self.asset).mint(&who, &amount);
        who
    }

    fn balance_of(&self, who: &Address) -> i128 {
        token::Client::new(&self.env, &self.asset).balance(who)
    }

    fn pool_balance(&self) -> i128 {
        self.balance_of(&self.pool)
    }

    fn current_root(&self) -> [u8; 32] {
        let root: BytesN<32> = self.env.invoke_contract(
            &self.pool,
            &Symbol::new(&self.env, "tip"),
            ().into_val(&self.env),
        );
        root.to_array()
    }

    fn deposit(&self, from: &Address, amount: i128, note: &Note) -> Result<(), Rejection> {
        let args: soroban_sdk::Vec<Val> =
            (from.clone(), amount, self.b32(&note.commitment)).into_val(&self.env);
        self.call("put", args)
    }

    fn withdraw(
        &self,
        to: &Address,
        amount: i128,
        note: &Note,
        root: [u8; 32],
        proof: Proof,
    ) -> Result<(), Rejection> {
        let args: soroban_sdk::Vec<Val> = (
            to.clone(),
            amount,
            self.b32(&note.nullifier),
            self.b32(&root),
            Bytes::from_slice(&self.env, &proof),
        )
            .into_val(&self.env);
        self.call("take", args)
    }

    fn valid_proof(&self, note: &Note, root: [u8; 32], amount: i128) -> Proof {
        proof_for(
            &self.env,
            &self.b32(&note.nullifier),
            &self.b32(&root),
            amount,
        )
        .to_array()
        .to_vec()
    }

    fn invalid_proof(&self, note: &Note, root: [u8; 32], amount: i128) -> Proof {
        let mut proof = self.valid_proof(note, root, amount);
        proof[0] ^= 0xff;
        proof
    }

    fn is_spent(&self, note: &Note) -> bool {
        self.env.invoke_contract(
            &self.pool,
            &Symbol::new(&self.env, "used"),
            (self.b32(&note.nullifier),).into_val(&self.env),
        )
    }

    fn is_known_root(&self, root: [u8; 32]) -> bool {
        self.env.invoke_contract(
            &self.pool,
            &Symbol::new(&self.env, "known"),
            (self.b32(&root),).into_val(&self.env),
        )
    }

    fn public_events(&self) -> Vec<PublicEvent> {
        self.events.borrow().clone()
    }

    fn event_schema(&self) -> Vec<EventSchema> {
        vec![
            EventSchema::new("deposit", 0, &["amount", "commitment", "root"]),
            EventSchema::new("withdraw", 0, &["amount", "nullifier", "to"]),
        ]
    }

    fn advance_ledgers(&self, ledgers: u32) {
        self.env.ledger().with_mut(|li| {
            li.sequence_number = li.sequence_number.saturating_add(ledgers);
        });
    }

    fn archive_all_state(&self) {
        // No entry can live longer than max_entry_ttl.
        let max = self.env.ledger().get().max_entry_ttl;
        self.advance_ledgers(max.saturating_add(1));
    }

    fn documented_ttl_ledgers(&self) -> u32 {
        BUMP_TO
    }

    fn min_state_ttl(&self) -> u32 {
        let pool = ScAddress::from(&self.pool);
        let snapshot = self.env.to_ledger_snapshot();
        let now = snapshot.sequence_number;
        snapshot
            .ledger_entries
            .iter()
            .filter_map(|(key, (_, live_until))| match key.as_ref() {
                LedgerKey::ContractData(d)
                    if d.contract == pool && d.durability == ContractDataDurability::Persistent =>
                {
                    Some(live_until.unwrap_or(0).saturating_sub(now))
                }
                _ => None,
            })
            .min()
            .unwrap_or(0)
    }
}

#[test]
fn minipool_passes_nullcheck() {
    let report = nullcheck::Suite::new().run(MiniAdapter::new);
    println!("{}", report.render());
    report.assert_success();
}
```

## Run it

```sh
cargo test --test nullcheck -- --nocapture
```

```text
running 1 test
nullcheck report
  adapter : minipool (docs walkthrough) v0.0.1
  runtime : native
  verifier: mock verifier
  network : local soroban test env (no network access)
  sdk     : soroban-sdk 30.0.0
[passed     ] NC-ACC-001 accounting conservation (required)
[passed     ] NC-DEP-001 deposit behavior (required)
[passed     ] NC-WDR-001 withdrawal behavior (required)
[passed     ] NC-PRF-001 rejected proof input (required)
[passed     ] NC-LIF-001 note and root lifecycle (required)
[passed     ] NC-EVT-001 public event schema (required)
[passed     ] NC-TTL-001 storage TTL lifetime (required)
[passed     ] NC-RST-001 archived state restoration (required)
summary: 8 passed, 0 failed, 0 unsupported (0 required unsupported)
coverage: proof checks use a mock verifier; real proof verification is NOT covered
coverage: native Rust execution; the compiled Wasm is NOT exercised
result  : OK

test minipool_passes_nullcheck ... ok
```

## Prove that the adapter can fail

A green report only means something if the adapter is able to turn red. Break the contract on purpose: delete the line `bump(&env, &Key::Cm(cm.clone()));` from `put`, so a commitment's persistent entry is not extended, and run again. The test then fails, and `assert_success` panics with this report:

```text
[failed     ] NC-TTL-001 storage TTL lifetime (required)
    invariant: state needed for normal operation stays live for the documented storage lifetime
    expected : pool state TTL after writing >= 120000 ledgers
    observed : pool state TTL after writing = 4095 ledgers
[passed     ] NC-RST-001 archived state restoration (required)
summary: 7 passed, 1 failed, 0 unsupported (0 required unsupported)
result  : FAIL
```

`NC-TTL-001` caught it because `min_state_ttl` looks at every persistent entry of the pool, including the one that was not extended. `NC-RST-001` still passed, because the local test host restores expired entries automatically; the TTL check is the one that detects a missing extension. Restore the line afterwards. Do the same for the other properties (let `take` ignore the used marker, drop the `require_auth`, add a field to the event) to see which check reacts. The repository's own [mutation suite](../developer/testing.md) does this systematically for the bundled fixture.

## Pitfalls

- **Event kinds in `NC-DEP-001` and `NC-WDR-001` are fixed.** After a successful deposit, the deposit check looks at the newest event and requires its kind to be the literal string `deposit`; the withdrawal check requires `withdraw`. These two checks do this only when the adapter declares `public-events`. Naming the events `put` and `take` in this contract made both checks fail with `expected : event kind = "deposit"` / `observed : event kind = "put"`, even with a matching `EventSchema`. `NC-EVT-001` itself uses whatever kinds your schema lists. Either name your events `deposit` and `withdraw`, or drop `Capability::PublicEvents` and accept that event checks will be `unsupported` (required checks then fail the job unless marked optional).
- **Exactly two events.** `NC-EVT-001` deposits once and withdraws once and requires exactly two events from the pool contract. A pool that emits an extra event per operation fails the count, with the generic `number of pool events` mismatch.
- **The adapter runs on every check.** `Suite::run` calls your factory once for the header and once per check, nine times in all for a full suite. A slow constructor makes the suite slow.
- **A panic in the factory is not a check failure.** Construction happens outside the panic guard. If `setup` fails, `invoke_contract` panics and the whole run aborts with that panic.
- **Copying events needs the pool filter.** Without `filter_by_contract` the asset contract's `transfer` events appear and break the event checks.
- **Do not reuse the `Env` across checks.** Keep the environment inside the adapter so the factory produces independent state.
