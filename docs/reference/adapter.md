# Adapter and capabilities

The adapter is the layer between the checks and a contract. This page documents the `PoolAdapter` trait method by method, the `SorobanAdapter` implementation with its required contract interface and builder options, and the capability declarations. Walkthroughs: [Pool maintainers](../guides/maintainers.md) and [Writing an adapter](../guides/custom-adapter.md).

## Capabilities

An adapter returns the set it genuinely supports from `capabilities()`. `Suite::run` compares each check's required set with it; any missing capability makes the check `unsupported` with those labels in the report (`missing capabilities: ttl-advance`).

| Capability | Label | What the adapter promises | Checks that need it |
|---|---|---|---|
| `Deposit` | `deposit` | `deposit` works and moves funds into custody | all eight |
| `Withdraw` | `withdraw` | `withdraw` works with `valid_proof` | all except `NC-DEP-001` |
| `InvalidProof` | `invalid-proof` | `invalid_proof` returns an input the verifier must reject | `NC-PRF-001` |
| `NoteState` | `note-state` | `is_spent` and `is_known_root` read real pool state | `NC-DEP-001`, `NC-WDR-001`, `NC-PRF-001`, `NC-LIF-001`, `NC-TTL-001`, `NC-RST-001` |
| `PublicEvents` | `public-events` | `public_events` returns the pool's events and `event_schema` the documented shapes | `NC-EVT-001` (and event assertions inside `NC-DEP-001` and `NC-WDR-001`) |
| `TtlAdvance` | `ttl-advance` | `advance_ledgers`, `archive_all_state` and `documented_ttl_ledgers` are implemented | `NC-TTL-001`, `NC-RST-001` |
| `StateTtl` | `state-ttl` | `min_state_ttl` reads the real remaining TTL | `NC-TTL-001` |

`Capability::all()` returns the full set; `SorobanAdapter` starts with it. A capability is a statement by the adapter author. Nullcheck cannot verify it, so reviewers should read the adapter ([guide](../guides/reviewers.md#step-3-review-the-adapter)).

## The `PoolAdapter` trait

```rust
pub trait PoolAdapter {
    fn info(&self) -> AdapterInfo;
    fn capabilities(&self) -> BTreeSet<Capability>;

    fn new_funded_account(&self, amount: i128) -> Address;
    fn balance_of(&self, who: &Address) -> i128;
    fn pool_balance(&self) -> i128;

    fn make_note(&self, seed: u32) -> Note { Note::synthetic(seed) }
    fn current_root(&self) -> [u8; 32];
    fn deposit(&self, from: &Address, amount: i128, note: &Note) -> Result<(), Rejection>;
    fn withdraw(&self, to: &Address, amount: i128, note: &Note, root: [u8; 32], proof: Proof)
        -> Result<(), Rejection>;
    fn valid_proof(&self, note: &Note, root: [u8; 32], amount: i128) -> Proof;
    fn invalid_proof(&self, note: &Note, root: [u8; 32], amount: i128) -> Proof;

    fn is_spent(&self, note: &Note) -> bool;
    fn is_known_root(&self, root: [u8; 32]) -> bool;

    fn public_events(&self) -> Vec<PublicEvent>;
    fn event_schema(&self) -> Vec<EventSchema>;

    fn advance_ledgers(&self, ledgers: u32);
    fn archive_all_state(&self);
    fn documented_ttl_ledgers(&self) -> u32;
    fn min_state_ttl(&self) -> u32;
}
```

The trait takes `&self` everywhere. Interior mutability (as in the `RefCell` event list of `SorobanAdapter`) is how an adapter records events.

| Method | Contract the checks rely on |
|---|---|
| `info` | Identity and coverage shown in the report header. Called on a separate factory instance before any check runs |
| `capabilities` | The capabilities really implemented; evaluated per check on that check's own adapter |
| `new_funded_account(amount)` | A new account holding exactly `amount` base units of the pool asset (zero is allowed). Called with positive and zero amounts |
| `balance_of(who)` | The account's balance read from the asset itself, independent of the pool |
| `pool_balance()` | The pool's custody of the asset, read from the asset itself |
| `make_note(seed)` | A synthetic note. Default `Note::synthetic(seed)`. Override when your commitments need a real scheme. Different seeds must give different commitments and nullifiers |
| `current_root()` | The latest root. Must change after every successful deposit |
| `deposit(from, amount, note)` | Submit a deposit of `amount` against `note.commitment`. `Err(Rejection)` if the contract refuses it |
| `withdraw(to, amount, note, root, proof)` | Submit a withdrawal revealing `note.nullifier` against `root` with `proof`. `Err` when refused. A refused call must leave no state change |
| `valid_proof(note, root, amount)` | A proof the verifier accepts for exactly these inputs |
| `invalid_proof(note, root, amount)` | The adapter's standard invalid input; the contract must reject it |
| `is_spent(note)` | Whether the note's nullifier is marked used |
| `is_known_root(root)` | Whether the pool accepts the root |
| `public_events()` | Events the pool contract published since the adapter was created, oldest first. Only events from the pool, no asset events |
| `event_schema()` | The documented public shape of each event kind |
| `advance_ledgers(n)` | Move the ledger sequence forward by `n` |
| `archive_all_state()` | Advance far enough that every persistent entry written so far has expired |
| `documented_ttl_ledgers()` | The number of ledgers that normal-operation state is documented to stay live after a write |
| `min_state_ttl()` | The smallest remaining TTL (in ledgers) over the pool's instance and persistent entries; `0` if any has expired |

## `SorobanAdapter`

`SorobanAdapter` runs a contract in a fresh `soroban_sdk::Env`.

### Required contract interface

```text
init(token: Address)
deposit(from: Address, amount: i128, commitment: BytesN<32>)
withdraw(to: Address, amount: i128, nullifier: BytesN<32>, root: BytesN<32>, proof: Bytes)
root() -> BytesN<32>
is_known_root(root: BytesN<32>) -> bool
is_spent(nullifier: BytesN<32>) -> bool
```

`init` is invoked by `SorobanAdapter::build` itself right after the register closure returns, so the closure must not call it. `deposit` and `withdraw` must return `()` (or `Result<(), E>`); the adapter treats any non-success outcome as a rejection. `withdraw` receives the nullifier in the position of the note's nullifier and the proof as `Bytes`.

### Construction

`SorobanAdapter::build(name, version, runtime, documented_ttl_ledgers, register)`:

1. creates a new environment with `fresh_env()`;
2. creates a Stellar Asset Contract with a generated admin (`register_stellar_asset_contract_v2`);
3. calls `register(&env)`, which must register the pool and return its address;
4. calls `init(token)` on the pool with `invoke_contract`. A failing `init` panics here;
5. returns an adapter with the defaults below.

| Default | Value |
|---|---|
| Verifier backend | `VerifierBackend::Mock` |
| Network string | `local soroban test env (no network access)` |
| SDK version string | `SOROBAN_SDK_VERSION` (`30.0.0`) |
| Capabilities | `Capability::all()` |
| Event schema | `deposit`: 0 extra topics, fields `amount`, `commitment`, `root`; `withdraw`: 0 extra topics, fields `amount`, `nullifier`, `to` |
| Prover | The fixture's mock rule (`nullcheck_reference_pool::mock_proof`): `sha256("nullcheck-mock" || nullifier || root || amount as 16 big-endian bytes)` |

### `fresh_env()`

`Env::new_with_config(EnvTestConfig { capture_snapshot_at_drop: false })`, then `mock_all_auths()`, then the ledger is set to sequence number `1_000`, timestamp `1_700_000_000`, `min_persistent_entry_ttl = 4_096` and `max_entry_ttl = 6_312_000`. No snapshot files are written to disk. Because all authorizations are mocked, no check can detect a missing `require_auth`.

### Builder options

| Option | Effect on behavior | Effect on the report |
|---|---|---|
| `with_prover(f)` | `valid_proof` calls `f(env, note, root, amount)`. `invalid_proof` is derived from it | Sets the verifier backend to `Unconfirmed` (call `with_verifier` afterwards to override) |
| `with_verifier(b)` | None | Sets the verifier backend shown: `Mock`, `Unconfirmed` or `Confirmed(conformance)` |
| `with_event_schema(s)` | Replaces the documented shapes used by event assertions | None directly |
| `with_capabilities(c)` | Replaces the declared set | Checks that need a missing capability become `unsupported` |
| `env()` / `pool_address()` | Accessors for tests that need to poke the environment or the pool (the mutation tests use them to call `set_fault`) | None |

Order matters for `with_prover` and `with_verifier`: `with_prover` resets the backend to `Unconfirmed`, so call `with_verifier` after it.

### How operations map to host calls

| Trait method | Host operation |
|---|---|
| `new_funded_account` | `Address::generate`, then `StellarAssetClient::mint` |
| `balance_of`, `pool_balance` | `token::Client::balance` |
| `deposit`, `withdraw` | `try_invoke_contract::<(), soroban_sdk::Error>` on the pool. `Ok(Ok(()))` is success and events are copied. Other results are `Rejection`s with `conversion error`, `contract error` or `host error` text |
| `current_root`, `is_known_root`, `is_spent` | `invoke_contract` (panics on failure) |
| `invalid_proof` | The valid proof with its first byte XOR `0xff`; an empty valid proof becomes `[0]` |
| `public_events` | Events copied after each successful call from the pool contract, as `PublicEvent`s. Events from calls that failed are not copied |
| `advance_ledgers` | Adds to the ledger sequence number (saturating) |
| `archive_all_state` | `advance_ledgers(max_entry_ttl + 1)` |
| `min_state_ttl` | Over `env.to_ledger_snapshot().ledger_entries`: for each `ContractData` entry of the pool with persistent durability (which includes the instance entry), `live_until - sequence` saturating at 0; the minimum; `0` if there is none |

### What `min_state_ttl` does not see

Temporary entries, the contract code entry, and entries of other contracts (including the asset). `NC-TTL-001` therefore says nothing about the lifetime of a Wasm code entry or of the token's own state.

## Helpers

```rust
pub fn reference_native() -> SorobanAdapter
pub fn wasm_adapter(name: &str, version: &str, wasm: &[u8], ttl: u32) -> SorobanAdapter
```

`reference_native` registers the bundled `ReferencePool` natively. `wasm_adapter` registers any Wasm bytes. Both build on `SorobanAdapter::build` and therefore call `init(token)`.

## Verifier backends

| Backend | How you get it | Meaning |
|---|---|---|
| `Mock` | The default | The contract under test uses a fixture-defined digest check. Shows lifecycle wiring only |
| `Unconfirmed` | `with_prover` | A prover supplied by the adapter author, with no conformance run |
| `Confirmed(Conformance)` | `with_verifier(VerifierBackend::Confirmed(c))` with `c` from `Conformance::run` | A verify function agreed with every vector in a set containing valid and invalid cases. Soundness is not proven |

A `Conformance` value can only come from running vectors. Nullcheck itself ships no upstream verifier and no proof vectors; the toy vectors in `tests/conformance.rs` test the gate only. Real vector coverage is a tracked [Wave issue](../wave-issues.md).

## Implementing the trait yourself

Implement `PoolAdapter` when entry points, argument shapes or note schemes differ. Obligations:

- Build a fresh environment inside the constructor, because `Suite::run` calls your factory repeatedly and expects independent state each time.
- Report only events from the pool contract; copy them right after each successful call.
- Never include secrets in anything an `info()` or `Rejection` string can carry.
- Declare only what you implement.

See [Writing an adapter](../guides/custom-adapter.md) for a complete compiled example.
