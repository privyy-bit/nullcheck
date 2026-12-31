# The reference pool fixture

`fixtures/reference-pool` is a Soroban contract (crate `nullcheck-reference-pool`, `publish = false`, built as `cdylib` and `rlib`, `#![no_std]`) that models the *observable lifecycle* of a privacy pool: custody of a SEP-41 token against commitments, a root history, nullifier-based withdrawals, public events and storage extensions. It has **no cryptographic privacy**; its proof is a mock digest; it must never hold real funds. It exists so that the checks have a deterministic subject that runs offline, and so that the mutation suite can break it in controlled ways.

## Contract interface

| Function | Signature | Behavior |
|---|---|---|
| `init` | `init(env, token: Address) -> Result<(), PoolError>` | One-time setup. Stores the token and the genesis root (32 zero bytes), marks the genesis root as known and extends storage. `AlreadyInitialized` if called again |
| `deposit` | `deposit(env, from: Address, amount: i128, commitment: BytesN<32>) -> Result<(), PoolError>` | Requires `from`'s authorization; `InvalidAmount` if `amount <= 0`; `DuplicateCommitment` if the commitment was used; transfers `amount` from `from` to the pool; computes `root' = sha256(root || commitment)`; stores the commitment and the new root as known; adds to the deposited counter; extends storage; publishes `DepositEvent` |
| `withdraw` | `withdraw(env, to: Address, amount: i128, nullifier: BytesN<32>, root: BytesN<32>, proof: Bytes) -> Result<(), PoolError>` | Rejects in this order: `InvalidAmount` (`amount <= 0`), `UnknownRoot`, `NullifierSpent`, `InvalidProof` (proof is not the mock proof for `(nullifier, root, amount)`), `InsufficientPool` (custody below `amount`). Otherwise marks the nullifier spent, extends storage, adds to the withdrawn counter, transfers to `to` and publishes `WithdrawEvent`. It does not call `require_auth` for `to` |
| `root` | `root(env) -> BytesN<32>` | The latest root |
| `is_known_root` | `is_known_root(env, root) -> bool` | Whether a `KnownRoot` entry exists |
| `is_spent` | `is_spent(env, nullifier) -> bool` | Whether the nullifier is marked spent |
| `total_deposited` | `total_deposited(env) -> i128` | Sum of deposited amounts (0 initially). No check reads it |
| `total_withdrawn` | `total_withdrawn(env) -> i128` | Sum of withdrawn amounts. No check reads it |
| `set_fault` | `set_fault(env, code: u32)` | **Only with the `fault-injection` feature.** Stores the active fault code |

The rejection of a failed call leaves no state change (the Soroban host rolls back).

## Errors

`PoolError` (`#[contracterror]`, `repr(u32)`):

| Code | Name | Raised when |
|---:|---|---|
| 1 | `AlreadyInitialized` | `init` is called twice |
| 2 | `NotInitialized` | the token entry is missing |
| 3 | `InvalidAmount` | amount is zero or negative |
| 4 | `UnknownRoot` | the root is not in the known set |
| 5 | `NullifierSpent` | the nullifier is already spent |
| 6 | `InvalidProof` | the proof does not equal the mock proof |
| 7 | `InsufficientPool` | custody is below the amount |
| 8 | `DuplicateCommitment` | the commitment was already deposited |

In a report these show as `contract error: Error(Contract, #N)`.

## Mock proof

`mock_proof(env, nullifier, root, amount) -> BytesN<32>` is `sha256("nullcheck-mock" || nullifier (32 bytes) || root (32 bytes) || amount (16 bytes, big-endian))`. The pool accepts a withdrawal when the supplied proof bytes equal this value. The rule does not bind the recipient (a documented gap, see the contract's doc comment and a tracked [Wave issue](../wave-issues.md)). `SorobanAdapter`'s default prover uses the same function, which is why a pool that implements this rule passes with no further configuration.

## Events

| Struct | Topic | Data fields |
|---|---|---|
| `DepositEvent` | `deposit` | `commitment: BytesN<32>`, `amount: i128`, `root: BytesN<32>` |
| `WithdrawEvent` | `withdraw` | `nullifier: BytesN<32>`, `to: Address`, `amount: i128` |

Both are `#[contractevent]` structs published with their field names as a data map, which is how `PublicEvent::fields` obtains names. The recipient is public by design. With `fault-injection`, two more structs exist: `LeakyDepositEvent` (adds `viewkey: BytesN<32>`) and `LeakyTopicDepositEvent` (adds a `from: Address` topic).

## Storage and TTL

| Key | Storage | Written by | Extended |
|---|---|---|---|
| `Token` | instance | `init` | with the instance |
| `Root` (latest) | instance | `init`, `deposit` | with the instance |
| `Deposited`, `Withdrawn` | instance | `deposit`, `withdraw` | with the instance |
| `Fault` | instance | `set_fault` (feature only) | with the instance |
| `KnownRoot(root)` | persistent | `init` (genesis), `deposit` | on write; also re-extended on a successful `withdraw` for the root used |
| `Commitment(commitment)` | persistent | `deposit` | on write |
| `Spent(nullifier)` | persistent (temporary under `TEMP_SPENT`) | `withdraw` | on write |

Constants: `TTL_THRESHOLD = 60_000` and `TTL_EXTEND_TO = 120_000`. Every write calls `extend_ttl(TTL_THRESHOLD, TTL_EXTEND_TO)` on the entry (persistent) or the instance, so the documented storage lifetime is 120,000 ledgers. `reference_native()` and the Wasm tests document `TTL_EXTEND_TO`.

Observed behavior that matters for the checks: after two deposits `min_state_ttl()` is 120,000; the genesis root, which is only extended in `init`, and commitments are not re-extended by withdrawals, so after 150,000 further ledgers some entries have expired. `NC-TTL-001` only asserts on TTL values up to the half-life point for that reason.

## Known gaps in the fixture

These are properties of the fixture that the documentation states instead of hiding:

- the mock proof does not bind the recipient;
- no cryptographic privacy: the commitment is an opaque value chained by SHA-256, the nullifier is revealed in the clear and linked to nothing;
- `withdraw` does not authenticate `to` or any caller; any address that holds a valid proof can submit it;
- all historical roots stay valid forever, with no bounded root window;
- the root structure is a hash chain, not a Merkle tree, and there is no membership path.

## Fault injection modes

The `fault-injection` Cargo feature adds `set_fault(code)` and the faulty branches. It is enabled only by the `[dev-dependencies]` entry of `nullcheck`, and the release Wasm is built without it (the test `shipped_wasm_has_no_fault_switch` asserts the string `set_fault` is absent from the artifact). Codes are constants in `nullcheck_reference_pool::fault`.

| Code | Constant | Behavior | Checks that fail (captured) |
|---:|---|---|---|
| 0 | `NONE` | No fault | none |
| 1 | `SKIP_PROOF` | `withdraw` accepts any proof | `NC-PRF-001` |
| 2 | `DOUBLE_SPEND` | The spent check is skipped, so one nullifier can be spent twice | `NC-LIF-001`, `NC-TTL-001`, `NC-RST-001` |
| 3 | `LEAKY_EVENT` | The deposit event gets an undocumented `viewkey` field | `NC-DEP-001`, `NC-EVT-001` |
| 4 | `NO_TTL` | No `extend_ttl` anywhere | `NC-TTL-001` |
| 5 | `NO_CUSTODY` | Deposits are counted but tokens are not transferred | all eight |
| 6 | `ANY_ROOT` | `withdraw` does not check root membership | `NC-LIF-001` |
| 7 | `TEMP_SPENT` | Spent markers live in temporary storage | `NC-RST-001` |
| 8 | `LEAKY_TOPIC` | The deposit event gets an undocumented topic (`from`) | `NC-DEP-001`, `NC-EVT-001` |

The "captured" column is the set of failed checks seen when running the suite with the fault active. Representative output:

```text
# fault 1, SKIP_PROOF
[failed     ] NC-PRF-001 rejected proof input (required)
    expected : withdraw with invalid proof rejected
    observed : withdraw with invalid proof accepted
summary: 7 passed, 1 failed, 0 unsupported (0 required unsupported)

# fault 2, DOUBLE_SPEND
[failed     ] NC-LIF-001 note and root lifecycle (required)
    expected : double spend rejected
    observed : double spend accepted
[failed     ] NC-TTL-001 storage TTL lifetime (required)
    expected : replay of used note rejected
    observed : replay of used note accepted
[failed     ] NC-RST-001 archived state restoration (required)
    expected : replay of used note after restoration rejected
    observed : replay of used note after restoration accepted

# fault 3, LEAKY_EVENT
[failed     ] NC-EVT-001 public event schema (required)
    expected : fields of `deposit` event = ["amount", "commitment", "root"]
    observed : fields of `deposit` event = ["amount", "commitment", "root", "viewkey"]

# fault 4, NO_TTL
[failed     ] NC-TTL-001 storage TTL lifetime (required)
    expected : pool state TTL after writing >= 120000 ledgers
    observed : pool state TTL after writing = 4095 ledgers

# fault 6, ANY_ROOT
[failed     ] NC-LIF-001 note and root lifecycle (required)
    expected : withdraw against unknown root rejected
    observed : withdraw against unknown root accepted

# fault 7, TEMP_SPENT
[failed     ] NC-RST-001 archived state restoration (required)
    expected : used note still marked used after restoration
    observed : used marker lost

# fault 8, LEAKY_TOPIC
[failed     ] NC-EVT-001 public event schema (required)
    expected : extra topics of `deposit` event = 0
    observed : extra topics of `deposit` event = 1
```

Fault 5 (`NO_CUSTODY`) breaks every check because no withdrawal can be paid; its first failures are shown in [Reports](reports.md#a-failing-report).

Under `ANY_ROOT` the contract avoids extending a root entry that does not exist (extending a missing entry would trap), which is noted in the contract source. Under `TEMP_SPENT` the spent marker is written to temporary storage with the same TTL extension, so only archival (not normal use within the TTL) shows the difference.

## Using the fixture in your own tests

`nullcheck::adapter::reference_native()` is the supported entry point. To exercise the fault switch in your own experiments, depend on `nullcheck-reference-pool` with `features = ["fault-injection"]` (as `nullcheck`'s `[dev-dependencies]` does) and call `set_fault` through `SorobanAdapter::env()` and `pool_address()`, as `tests/mutations.rs` does. Never enable the feature for a Wasm you ship.
