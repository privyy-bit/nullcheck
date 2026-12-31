# API reference

Every public item of the `nullcheck` crate (version 0.1.0), grouped by module. Signatures are copied from the source; the behavior notes come from the code. Items marked *details* are expanded on other reference pages: [Adapter and capabilities](adapter.md), [Check catalogue](checks.md), [Reports and exit codes](reports.md).

Crate root re-exports: `adapter::{PoolAdapter, SorobanAdapter}`, `checks::CheckId`, `report::{CheckResult, Outcome, Report}`. Note that `nullcheck::CheckResult` is the *report row struct* (`report::CheckResult`), whereas `nullcheck::checks::CheckResult` is a type alias for `Result<(), Mismatch>`.

## Crate root (`src/lib.rs`)

### `pub const SOROBAN_SDK_VERSION: &str`

`"30.0.0"`. The `soroban-sdk` version the harness is pinned to. It is printed on the `sdk` line of every report by the bundled adapter and is kept equal to the workspace pin by hand.

### `pub struct Suite`

Derives `Clone`, `Debug`. Implements `Default` (same as `new`). Holds a map from `CheckId` to a *required* flag.

| Method | Signature | Behavior |
|---|---|---|
| `new` | `fn new() -> Suite` | Every check in `CheckId::ALL`, all required |
| `empty` | `fn empty() -> Suite` | No checks. A suite that stays empty runs nothing and reports success |
| `require` | `fn require(self, id: CheckId) -> Suite` | Select `id` as required, replacing any earlier setting |
| `optional` | `fn optional(self, id: CheckId) -> Suite` | Select `id` as optional: `unsupported` does not fail CI. Replaces any earlier setting |
| `run` | `fn run<A, F>(&self, factory: F) -> Report where A: PoolAdapter, F: Fn() -> A` | Calls `factory()` once for the report header and once for each selected check, in `CheckId` order. Checks missing capabilities are `unsupported`. A panic inside a check body is caught and reported as `failed`. A panic inside `factory` is not caught |

## `nullcheck::adapter`

### `pub enum Capability`

Derives `Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash`.

| Variant | Label | Meaning |
|---|---|---|
| `Deposit` | `deposit` | Can submit a deposit |
| `Withdraw` | `withdraw` | Can submit a withdrawal with a proof the contract accepts |
| `InvalidProof` | `invalid-proof` | Can build a standard invalid proof input and observe rejection |
| `NoteState` | `note-state` | Exposes spent-note and root-membership reads |
| `PublicEvents` | `public-events` | Exposes public events and a documented event schema |
| `TtlAdvance` | `ttl-advance` | Can advance ledgers, and documents a storage lifetime |
| `StateTtl` | `state-ttl` | Can read the remaining TTL of the pool's persistent state |

Methods: `fn label(self) -> &'static str`; `fn all() -> BTreeSet<Capability>`.

### `pub enum Runtime`

Derives `Clone, Copy, Debug, PartialEq, Eq`. Variants `Native` (label `native`) and `Wasm` (label `compiled-wasm`). Methods `label(self)` and `coverage_note(self)`, which return `native Rust execution; the compiled Wasm is NOT exercised` and `compiled Wasm executed by the local host VM` respectively.

### `pub enum VerifierBackend`

Derives `Clone, Debug, PartialEq, Eq`.

| Variant | `label()` | `coverage_note()` |
|---|---|---|
| `Mock` | `mock verifier` | `proof checks use a mock verifier; real proof verification is NOT covered` |
| `Unconfirmed` | `adapter-supplied prover (unconfirmed)` | `no conformance vectors were run; real proof verification is NOT claimed` |
| `Confirmed(Conformance)` | `conformance vectors from <source> (<accepted> accepted, <rejected> rejected)` | `the verifier function agreed with the listed vectors; soundness is NOT proven` |

`label(&self) -> String`, `coverage_note(&self) -> &'static str`.

### `pub struct AdapterInfo`

Derives `Clone, Debug, PartialEq, Eq`. All fields are public.

| Field | Type | Meaning |
|---|---|---|
| `name` | `String` | Pool or adapter name |
| `version` | `String` | Version of the pool build under test |
| `runtime` | `Runtime` | Native or compiled Wasm |
| `verifier` | `VerifierBackend` | Proof verification backend |
| `network` | `String` | Network used; bundled adapters say `local soroban test env (no network access)` |
| `sdk_version` | `String` | `soroban-sdk` version of the harness |

### `pub struct Note`

Derives `Clone, PartialEq, Eq`. Fields (all `[u8; 32]`, all public): `secret`, `nullifier`, `commitment`. `Debug` is implemented by hand and prints `Note { <redacted> }`.

`pub fn synthetic(seed: u32) -> Note` derives a deterministic note. For each of the three arrays it fills byte `i` from the seed with wrapping arithmetic, then overwrites byte 0 with `1`, `2` or `3` (secret, nullifier, commitment) and bytes 1 to 4 with the big-endian seed. Different seeds give different notes; `secret`, `nullifier` and `commitment` of one seed differ from each other. It is test data, not a commitment scheme.

### `pub type Proof = Vec<u8>`

### `pub struct Rejection { pub reason: String }`

Derives `Clone, Debug, PartialEq, Eq`. Returned when the contract under test rejected an operation. `reason` is for diagnostics. `SorobanAdapter` fills it with `contract error: ...`, `host error: ...` or `conversion error: ...` followed by the debug form of the error.

### `pub struct PublicEvent`

Derives `Clone`; `Debug` is hand-written and never prints `raw`.

| Field | Type | Meaning |
|---|---|---|
| `kind` | `String` | First topic symbol, for example `deposit` (empty if the first topic is not a symbol) |
| `extra_topics` | `usize` | Number of topics after the first |
| `fields` | `Vec<String>` | Names of the data map's symbol keys, sorted (empty if the data is not a map) |
| `raw` | `Vec<u8>` | XDR bytes of the whole event, used to scan for secret material |

### `pub struct EventSchema`

Derives `Clone, Debug, PartialEq, Eq`. Fields `kind: String`, `extra_topics: usize`, `fields: Vec<String>`. `pub fn new(kind: &str, extra_topics: usize, fields: &[&str]) -> EventSchema`.

### `pub trait PoolAdapter`

Implemented by `SorobanAdapter`; implement it for contracts that do not fit. 19 methods, one with a default. Full reference with semantics: [Adapter and capabilities](adapter.md#the-pooladapter-trait).

### `pub struct SorobanAdapter`

Adapter for a contract with the six-entry-point interface, run in a local `Env`. Details, builder options and the interface: [Adapter and capabilities](adapter.md#sorobanadapter).

| Item | Signature |
|---|---|
| `build` | `fn build(name: &str, version: &str, runtime: Runtime, documented_ttl_ledgers: u32, register: impl FnOnce(&Env) -> Address) -> SorobanAdapter` |
| `fresh_env` | `fn fresh_env() -> Env` |
| `with_prover` | `fn with_prover(self, prover: impl Fn(&Env, &Note, [u8; 32], i128) -> Proof + 'static) -> Self` |
| `with_verifier` | `fn with_verifier(self, verifier: VerifierBackend) -> Self` |
| `with_event_schema` | `fn with_event_schema(self, schema: Vec<EventSchema>) -> Self` |
| `with_capabilities` | `fn with_capabilities(self, capabilities: BTreeSet<Capability>) -> Self` |
| `env` | `fn env(&self) -> &Env` |
| `pool_address` | `fn pool_address(&self) -> &Address` |

### Free functions

| Function | Signature | Behavior |
|---|---|---|
| `reference_native` | `pub fn reference_native() -> SorobanAdapter` | Registers the bundled `ReferencePool` natively; name `reference-pool (bundled fixture)`, version from `CARGO_PKG_VERSION`, runtime `Native`, documented TTL `TTL_EXTEND_TO` (120,000) |
| `wasm_adapter` | `pub fn wasm_adapter(name: &str, version: &str, wasm: &[u8], ttl: u32) -> SorobanAdapter` | Registers any compiled Wasm with `env.register(wasm, ())`; runtime `Wasm` |

## `nullcheck::checks`

### `pub enum CheckId`

Derives `Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash`. Variants in order: `Accounting`, `Deposit`, `Withdrawal`, `RejectedProof`, `NoteLifecycle`, `EventSchema`, `Ttl`, `Restoration`.

| Item | Signature |
|---|---|
| `ALL` | `pub const ALL: [CheckId; 8]` |
| `id` | `fn id(self) -> &'static str` (for example `NC-ACC-001`) |
| `name` | `fn name(self) -> &'static str` |
| `invariant` | `fn invariant(self) -> &'static str` |
| `required_capabilities` | `fn required_capabilities(self) -> BTreeSet<Capability>` |

Mapping of variants to ids, names, invariants and capabilities: [Check catalogue](checks.md).

### `pub struct Mismatch { pub expected: String, pub observed: String }`

Derives `Clone, Debug, PartialEq, Eq`. What a check body returns on failure.

### `pub type CheckResult = Result<(), Mismatch>`

The return type of a check body. The check implementations themselves are crate-private and run through `Suite`.

## `nullcheck::conformance`

### `pub struct Vector`

Derives `Clone, Debug, PartialEq, Eq`. Fields: `proof: Vec<u8>`, `public_inputs: Vec<u8>`, `valid: bool` (whether the publisher says the verifier must accept it).

### `pub struct Conformance`

Derives `Clone, Debug, PartialEq, Eq`. No public constructor except `run`.

| Method | Signature | Behavior |
|---|---|---|
| `run` | `fn run(source: &str, vectors: &[Vector], verify: impl Fn(&[u8], &[u8]) -> bool) -> Result<Conformance, ConformanceError>` | `Err(Incomplete)` unless at least one valid and one invalid vector exist; `Err(Disagreed { index })` at the first vector whose `verify(proof, public_inputs)` differs from `valid`; otherwise `Ok` |
| `source` | `fn source(&self) -> &str` | Publisher and pinned revision, printed in reports |
| `accepted` | `fn accepted(&self) -> usize` | Count of valid vectors |
| `rejected` | `fn rejected(&self) -> usize` | Count of invalid vectors |

### `pub enum ConformanceError`

Derives `Clone, Debug, PartialEq, Eq`; implements `Display` and `std::error::Error`.

| Variant | `Display` text |
|---|---|
| `Incomplete` | `vectors need at least one valid and one invalid case` |
| `Disagreed { index: usize }` | `verifier disagreed with vector <index>` |

## `nullcheck::report`

### `pub enum Outcome`

Derives `Clone, Debug, PartialEq, Eq`. Variants: `Passed`; `Failed { expected: String, observed: String }`; `Unsupported { missing: Vec<String> }`. `fn label(&self) -> &'static str` returns `passed`, `failed` or `unsupported`.

### `pub struct CheckResult`

Derives `Clone, Debug, PartialEq, Eq`. Fields: `id: &'static str`, `name: &'static str`, `invariant: &'static str`, `required: bool`, `outcome: Outcome`.

### `pub struct Report`

Derives `Clone, Debug`. Fields: `adapter: AdapterInfo`, `results: Vec<CheckResult>`.

| Method | Signature | Behavior |
|---|---|---|
| `failed` | `fn failed(&self) -> Vec<&CheckResult>` | Results with outcome `Failed` |
| `required_unsupported` | `fn required_unsupported(&self) -> Vec<&CheckResult>` | Required results with outcome `Unsupported` |
| `is_success` | `fn is_success(&self) -> bool` | `failed()` and `required_unsupported()` are both empty |
| `exit_code` | `fn exit_code(&self) -> i32` | `0` if `is_success()`, else `1` |
| `assert_success` | `fn assert_success(&self)` | Panics with `nullcheck failed` followed by `render()` unless `is_success()` |
| `render` | `fn render(&self) -> String` | The plain-text report; see [Reports and exit codes](reports.md) |
