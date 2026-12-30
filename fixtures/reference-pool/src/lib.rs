//! Synthetic privacy-pool fixture used by nullcheck.
//!
//! This contract models the *observable lifecycle* of a privacy pool: deposits
//! of a SEP-41 token against a commitment, a Merkle-style root history, and
//! withdrawals that spend a nullifier. It has **no cryptographic privacy**.
//! The "proof" is a mock digest check (see [`mock_proof`]). It exists so that
//! nullcheck's checks can run offline against deterministic state.
//!
//! Documented behaviour (what nullcheck asserts):
//! * `deposit` pulls `amount` base units from `from` into the pool and
//!   appends `root' = sha256(root || commitment)`; every root ever produced
//!   stays valid (root policy: "all historical roots accepted").
//! * `withdraw` requires a known root, an unspent nullifier, a valid proof and
//!   `amount <= pool custody`. It marks the nullifier spent and pays `to`.
//! * Failed calls leave no state change.
//! * Events carry only public fields (commitment, nullifier, amount, root).
//! * All state lives in instance or persistent storage, and entries are
//!   extended to [`TTL_EXTEND_TO`] ledgers on write, so it can be restored
//!   after archival.
//!
//! Known gap: the mock proof does not bind the recipient. A real pool must.
#![no_std]

use soroban_sdk::{
    contract, contracterror, contractevent, contractimpl, contracttype, token, Address, Bytes,
    BytesN, Env,
};

/// Remaining-TTL threshold below which entries are re-extended.
pub const TTL_THRESHOLD: u32 = 60_000;
/// Ledgers that storage is extended to on every write.
pub const TTL_EXTEND_TO: u32 = 120_000;

#[contracttype]
#[derive(Clone)]
enum DataKey {
    Token,
    Root,
    Deposited,
    Withdrawn,
    KnownRoot(BytesN<32>),
    Commitment(BytesN<32>),
    Spent(BytesN<32>),
    // Only read or written with the `fault-injection` feature. The variant itself cannot be
    // feature-gated because `#[contracttype]` generates code for every variant.
    #[allow(dead_code)]
    Fault,
}

/// Fault codes for mutation testing nullcheck itself. Only compiled with the
/// `fault-injection` feature; the shipped Wasm has no fault switch.
pub mod fault {
    pub const NONE: u32 = 0;
    /// Accept any proof.
    pub const SKIP_PROOF: u32 = 1;
    /// Allow the same nullifier to be spent twice.
    pub const DOUBLE_SPEND: u32 = 2;
    /// Add an undocumented `viewkey` field to the deposit event.
    pub const LEAKY_EVENT: u32 = 3;
    /// Never extend storage TTL.
    pub const NO_TTL: u32 = 4;
    /// Count deposits without pulling tokens into custody.
    pub const NO_CUSTODY: u32 = 5;
    /// Accept roots the pool never produced.
    pub const ANY_ROOT: u32 = 6;
    /// Keep spent-note markers in temporary storage, which is deleted on expiry.
    pub const TEMP_SPENT: u32 = 7;
    /// Add an undocumented topic to the deposit event.
    pub const LEAKY_TOPIC: u32 = 8;
}

#[cfg(feature = "fault-injection")]
fn fault(env: &Env) -> u32 {
    env.storage().instance().get(&DataKey::Fault).unwrap_or(0)
}

#[cfg(not(feature = "fault-injection"))]
fn fault(_env: &Env) -> u32 {
    0
}

/// Errors returned by the fixture.
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum PoolError {
    AlreadyInitialized = 1,
    NotInitialized = 2,
    InvalidAmount = 3,
    UnknownRoot = 4,
    NullifierSpent = 5,
    InvalidProof = 6,
    InsufficientPool = 7,
    DuplicateCommitment = 8,
}

/// Public deposit event. Fields are exactly what the fixture documents.
#[contractevent(topics = ["deposit"])]
pub struct DepositEvent {
    pub commitment: BytesN<32>,
    pub amount: i128,
    pub root: BytesN<32>,
}

/// Deliberately wrong event shape used only by fault injection.
#[cfg(feature = "fault-injection")]
#[contractevent(topics = ["deposit"])]
pub struct LeakyDepositEvent {
    pub commitment: BytesN<32>,
    pub amount: i128,
    pub root: BytesN<32>,
    pub viewkey: BytesN<32>,
}

/// Deliberately wrong topic list used only by fault injection.
#[cfg(feature = "fault-injection")]
#[contractevent(topics = ["deposit"])]
pub struct LeakyTopicDepositEvent {
    #[topic]
    pub from: Address,
    pub commitment: BytesN<32>,
    pub amount: i128,
    pub root: BytesN<32>,
}

/// Public withdrawal event. The recipient is public by design.
#[contractevent(topics = ["withdraw"])]
pub struct WithdrawEvent {
    pub nullifier: BytesN<32>,
    pub to: Address,
    pub amount: i128,
}

/// Mock verifier rule: the proof is `sha256("nullcheck-mock" || nullifier || root || amount_be)`.
///
/// This is deliberately *not* a zero-knowledge verifier. Reports label it
/// "mock verifier".
pub fn mock_proof(
    env: &Env,
    nullifier: &BytesN<32>,
    root: &BytesN<32>,
    amount: i128,
) -> BytesN<32> {
    let mut buf = Bytes::from_slice(env, b"nullcheck-mock");
    buf.append(&Bytes::from_array(env, &nullifier.to_array()));
    buf.append(&Bytes::from_array(env, &root.to_array()));
    buf.append(&Bytes::from_array(env, &amount.to_be_bytes()));
    env.crypto().sha256(&buf).into()
}

#[contract]
pub struct ReferencePool;

fn token_client(env: &Env) -> Result<token::Client<'_>, PoolError> {
    let id: Address = env
        .storage()
        .instance()
        .get(&DataKey::Token)
        .ok_or(PoolError::NotInitialized)?;
    Ok(token::Client::new(env, &id))
}

fn bump_persistent(env: &Env, key: &DataKey) {
    if fault(env) == fault::NO_TTL {
        return;
    }
    env.storage()
        .persistent()
        .extend_ttl(key, TTL_THRESHOLD, TTL_EXTEND_TO);
}

fn bump_instance(env: &Env) {
    if fault(env) == fault::NO_TTL {
        return;
    }
    env.storage()
        .instance()
        .extend_ttl(TTL_THRESHOLD, TTL_EXTEND_TO);
}

fn is_marked_spent(env: &Env, key: &DataKey) -> bool {
    if fault(env) == fault::TEMP_SPENT {
        env.storage().temporary().has(key)
    } else {
        env.storage().persistent().has(key)
    }
}

fn mark_spent(env: &Env, key: &DataKey) {
    if fault(env) == fault::TEMP_SPENT {
        env.storage().temporary().set(key, &true);
        env.storage()
            .temporary()
            .extend_ttl(key, TTL_THRESHOLD, TTL_EXTEND_TO);
    } else {
        env.storage().persistent().set(key, &true);
        bump_persistent(env, key);
    }
}

fn add_counter(env: &Env, key: DataKey, amount: i128) {
    let cur: i128 = env.storage().instance().get(&key).unwrap_or(0);
    env.storage().instance().set(&key, &(cur + amount));
}

#[contractimpl]
impl ReferencePool {
    /// One-time setup. `token` is the SEP-41 asset held in custody.
    pub fn init(env: Env, token: Address) -> Result<(), PoolError> {
        if env.storage().instance().has(&DataKey::Token) {
            return Err(PoolError::AlreadyInitialized);
        }
        let genesis = BytesN::from_array(&env, &[0u8; 32]);
        env.storage().instance().set(&DataKey::Token, &token);
        env.storage().instance().set(&DataKey::Root, &genesis);
        let key = DataKey::KnownRoot(genesis);
        env.storage().persistent().set(&key, &true);
        bump_persistent(&env, &key);
        bump_instance(&env);
        Ok(())
    }

    pub fn deposit(
        env: Env,
        from: Address,
        amount: i128,
        commitment: BytesN<32>,
    ) -> Result<(), PoolError> {
        from.require_auth();
        if amount <= 0 {
            return Err(PoolError::InvalidAmount);
        }
        let ckey = DataKey::Commitment(commitment.clone());
        if env.storage().persistent().has(&ckey) {
            return Err(PoolError::DuplicateCommitment);
        }
        let token = token_client(&env)?;
        if fault(&env) != fault::NO_CUSTODY {
            token.transfer(&from, env.current_contract_address(), &amount);
        }

        let prev: BytesN<32> = env.storage().instance().get(&DataKey::Root).unwrap();
        let mut buf = Bytes::from_array(&env, &prev.to_array());
        buf.append(&Bytes::from_array(&env, &commitment.to_array()));
        let root: BytesN<32> = env.crypto().sha256(&buf).into();

        env.storage().instance().set(&DataKey::Root, &root);
        env.storage().persistent().set(&ckey, &true);
        bump_persistent(&env, &ckey);
        let rkey = DataKey::KnownRoot(root.clone());
        env.storage().persistent().set(&rkey, &true);
        bump_persistent(&env, &rkey);
        add_counter(&env, DataKey::Deposited, amount);
        bump_instance(&env);

        #[cfg(feature = "fault-injection")]
        if fault(&env) == fault::LEAKY_EVENT {
            LeakyDepositEvent {
                commitment,
                amount,
                root,
                viewkey: BytesN::from_array(&env, &[7u8; 32]),
            }
            .publish(&env);
            return Ok(());
        }
        #[cfg(feature = "fault-injection")]
        if fault(&env) == fault::LEAKY_TOPIC {
            LeakyTopicDepositEvent {
                from,
                commitment,
                amount,
                root,
            }
            .publish(&env);
            return Ok(());
        }
        DepositEvent {
            commitment,
            amount,
            root,
        }
        .publish(&env);
        Ok(())
    }

    pub fn withdraw(
        env: Env,
        to: Address,
        amount: i128,
        nullifier: BytesN<32>,
        root: BytesN<32>,
        proof: Bytes,
    ) -> Result<(), PoolError> {
        if amount <= 0 {
            return Err(PoolError::InvalidAmount);
        }
        let rkey = DataKey::KnownRoot(root.clone());
        if fault(&env) != fault::ANY_ROOT && !env.storage().persistent().has(&rkey) {
            return Err(PoolError::UnknownRoot);
        }
        let skey = DataKey::Spent(nullifier.clone());
        if fault(&env) != fault::DOUBLE_SPEND && is_marked_spent(&env, &skey) {
            return Err(PoolError::NullifierSpent);
        }
        let expected: Bytes = mock_proof(&env, &nullifier, &root, amount).into();
        if fault(&env) != fault::SKIP_PROOF && proof != expected {
            return Err(PoolError::InvalidProof);
        }
        let token = token_client(&env)?;
        let me = env.current_contract_address();
        if token.balance(&me) < amount {
            return Err(PoolError::InsufficientPool);
        }

        mark_spent(&env, &skey);
        // Under the `ANY_ROOT` fault the root may not exist; extending a missing entry would trap.
        if env.storage().persistent().has(&rkey) {
            bump_persistent(&env, &rkey);
        }
        add_counter(&env, DataKey::Withdrawn, amount);
        bump_instance(&env);
        token.transfer(&me, &to, &amount);

        WithdrawEvent {
            nullifier,
            to,
            amount,
        }
        .publish(&env);
        Ok(())
    }

    /// Test-only switch for mutation testing nullcheck. Not in production Wasm.
    #[cfg(feature = "fault-injection")]
    pub fn set_fault(env: Env, code: u32) {
        env.storage().instance().set(&DataKey::Fault, &code);
    }

    pub fn root(env: Env) -> BytesN<32> {
        env.storage().instance().get(&DataKey::Root).unwrap()
    }

    pub fn is_known_root(env: Env, root: BytesN<32>) -> bool {
        env.storage().persistent().has(&DataKey::KnownRoot(root))
    }

    pub fn is_spent(env: Env, nullifier: BytesN<32>) -> bool {
        is_marked_spent(&env, &DataKey::Spent(nullifier))
    }

    pub fn total_deposited(env: Env) -> i128 {
        env.storage()
            .instance()
            .get(&DataKey::Deposited)
            .unwrap_or(0)
    }

    pub fn total_withdrawn(env: Env) -> i128 {
        env.storage()
            .instance()
            .get(&DataKey::Withdrawn)
            .unwrap_or(0)
    }
}
