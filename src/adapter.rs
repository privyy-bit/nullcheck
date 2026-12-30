//! Adapter interface between nullcheck's checks and a pool under test, plus
//! the Soroban-backed adapter that drives a contract in a local `Env`.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::fmt;
use std::rc::Rc;

use soroban_sdk::testutils::{Address as _, EnvTestConfig, Events as _, Ledger as _};
use soroban_sdk::xdr::{
    ContractDataDurability, ContractEventBody, LedgerKey, Limits, ScAddress, ScVal, WriteXdr,
};
use soroban_sdk::{token, Address, Bytes, BytesN, Env, IntoVal, Symbol, TryFromVal, Val};

use crate::conformance::Conformance;

/// What an adapter can do. Checks declare which ones they need.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Capability {
    /// Can submit a deposit.
    Deposit,
    /// Can submit a withdrawal with a proof the contract accepts.
    Withdraw,
    /// Can build a standard invalid proof input and observe rejection.
    InvalidProof,
    /// Exposes spent-note and root-membership reads.
    NoteState,
    /// Exposes public events and a documented event schema.
    PublicEvents,
    /// Can advance ledgers, and documents a storage lifetime.
    TtlAdvance,
    /// Can read the remaining TTL of the pool's persistent state.
    StateTtl,
}

impl Capability {
    /// Name used in reports.
    pub fn label(self) -> &'static str {
        match self {
            Capability::Deposit => "deposit",
            Capability::Withdraw => "withdraw",
            Capability::InvalidProof => "invalid-proof",
            Capability::NoteState => "note-state",
            Capability::PublicEvents => "public-events",
            Capability::TtlAdvance => "ttl-advance",
            Capability::StateTtl => "state-ttl",
        }
    }

    /// Every capability.
    pub fn all() -> BTreeSet<Capability> {
        use Capability::*;
        [
            Deposit,
            Withdraw,
            InvalidProof,
            NoteState,
            PublicEvents,
            TtlAdvance,
            StateTtl,
        ]
        .into_iter()
        .collect()
    }
}

/// How the contract under test executes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Runtime {
    /// Rust code registered natively in the test host (skips VM and Wasm costs).
    Native,
    /// Compiled Wasm executed by the host VM.
    Wasm,
}

impl Runtime {
    /// Name used in reports.
    pub fn label(self) -> &'static str {
        match self {
            Runtime::Native => "native",
            Runtime::Wasm => "compiled-wasm",
        }
    }

    /// What a run on this runtime does and does not cover.
    pub fn coverage_note(self) -> &'static str {
        match self {
            Runtime::Native => "native Rust execution; the compiled Wasm is NOT exercised",
            Runtime::Wasm => "compiled Wasm executed by the local host VM",
        }
    }
}

/// Proof verification backend the adapter exercises.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VerifierBackend {
    /// A fixture-defined digest check. Shows lifecycle wiring only.
    Mock,
    /// A prover supplied by the adapter author with no conformance run.
    Unconfirmed,
    /// A verifier that agreed with every published vector. A [`Conformance`]
    /// value can only be obtained by running the vectors.
    Confirmed(Conformance),
}

impl VerifierBackend {
    /// Name used in reports.
    pub fn label(&self) -> String {
        match self {
            VerifierBackend::Mock => "mock verifier".to_string(),
            VerifierBackend::Unconfirmed => "adapter-supplied prover (unconfirmed)".to_string(),
            VerifierBackend::Confirmed(c) => format!(
                "conformance vectors from {} ({} accepted, {} rejected)",
                c.source(),
                c.accepted(),
                c.rejected()
            ),
        }
    }

    /// What proof checks with this backend do and do not cover.
    pub fn coverage_note(&self) -> &'static str {
        match self {
            VerifierBackend::Mock => {
                "proof checks use a mock verifier; real proof verification is NOT covered"
            }
            VerifierBackend::Unconfirmed => {
                "no conformance vectors were run; real proof verification is NOT claimed"
            }
            VerifierBackend::Confirmed(_) => {
                "the verifier function agreed with the listed vectors; soundness is NOT proven"
            }
        }
    }
}

/// Identity and coverage of an adapter, printed at the top of every report.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdapterInfo {
    /// Pool or adapter name.
    pub name: String,
    /// Version of the pool build under test.
    pub version: String,
    /// Native or compiled Wasm.
    pub runtime: Runtime,
    /// Proof verification backend.
    pub verifier: VerifierBackend,
    /// Network the run used; bundled adapters never use a real one.
    pub network: String,
    /// `soroban-sdk` version of the harness.
    pub sdk_version: String,
}

/// Synthetic note material. `Debug` never prints the secret.
#[derive(Clone, PartialEq, Eq)]
pub struct Note {
    /// Private value that must never appear on chain.
    pub secret: [u8; 32],
    /// Value revealed on withdrawal.
    pub nullifier: [u8; 32],
    /// Value published on deposit.
    pub commitment: [u8; 32],
}

impl Note {
    /// Deterministic synthetic note derived from a seed. Not secure; test data only.
    pub fn synthetic(seed: u32) -> Note {
        let mut out = [[0u8; 32]; 3];
        for (k, arr) in out.iter_mut().enumerate() {
            for (i, b) in arr.iter_mut().enumerate() {
                *b = (seed as u8)
                    .wrapping_mul(31)
                    .wrapping_add((i as u8).wrapping_mul(7))
                    .wrapping_add(((k as u8) + 1).wrapping_mul(0x55))
                    ^ (seed >> 8) as u8;
            }
            arr[0] = (k as u8) + 1;
            arr[1..5].copy_from_slice(&seed.to_be_bytes());
        }
        Note {
            secret: out[0],
            nullifier: out[1],
            commitment: out[2],
        }
    }
}

impl fmt::Debug for Note {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Note { <redacted> }")
    }
}

/// Opaque proof bytes.
pub type Proof = Vec<u8>;

/// A pool operation was rejected by the contract under test.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rejection {
    /// Host or contract error, for diagnostics.
    pub reason: String,
}

/// A public event as seen by an outside observer. `raw` is never printed.
#[derive(Clone)]
pub struct PublicEvent {
    /// First topic symbol, e.g. `deposit`.
    pub kind: String,
    /// Number of topics after the first one.
    pub extra_topics: usize,
    /// Names of the data fields, sorted.
    pub fields: Vec<String>,
    /// XDR bytes of the whole event, used to scan for forbidden material.
    pub raw: Vec<u8>,
}

impl fmt::Debug for PublicEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "PublicEvent {{ kind: {}, extra_topics: {}, fields: {:?} }}",
            self.kind, self.extra_topics, self.fields
        )
    }
}

/// Documented public shape of one event kind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EventSchema {
    /// First topic symbol.
    pub kind: String,
    /// Number of topics the interface publishes after the first one.
    pub extra_topics: usize,
    /// Data field names the interface promises to publish.
    pub fields: Vec<String>,
}

impl EventSchema {
    /// Convenience constructor.
    pub fn new(kind: &str, extra_topics: usize, fields: &[&str]) -> EventSchema {
        EventSchema {
            kind: kind.to_string(),
            extra_topics,
            fields: fields.iter().map(|f| f.to_string()).collect(),
        }
    }
}

/// Operations a pool under test must support. Implement it for your own
/// contract when [`SorobanAdapter`] does not fit. The suite builds a new
/// adapter for every check.
pub trait PoolAdapter {
    /// Identity and coverage shown in the report.
    fn info(&self) -> AdapterInfo;
    /// Capabilities this adapter really implements.
    fn capabilities(&self) -> BTreeSet<Capability>;

    /// Create an account holding `amount` base units of the pool asset.
    fn new_funded_account(&self, amount: i128) -> Address;
    /// Independent read of an account's balance of the pool asset.
    fn balance_of(&self, who: &Address) -> i128;
    /// Independent read of the pool's custody of the asset.
    fn pool_balance(&self) -> i128;

    /// Synthetic note for a seed. Override if your commitments need a real scheme.
    fn make_note(&self, seed: u32) -> Note {
        Note::synthetic(seed)
    }
    /// Latest root.
    fn current_root(&self) -> [u8; 32];
    /// Deposit `amount` against the note's commitment.
    fn deposit(&self, from: &Address, amount: i128, note: &Note) -> Result<(), Rejection>;
    /// Withdraw `amount` to `to`, spending the note.
    fn withdraw(
        &self,
        to: &Address,
        amount: i128,
        note: &Note,
        root: [u8; 32],
        proof: Proof,
    ) -> Result<(), Rejection>;
    /// A proof the verifier must accept for these inputs.
    fn valid_proof(&self, note: &Note, root: [u8; 32], amount: i128) -> Proof;
    /// The adapter's standard invalid proof for these inputs.
    fn invalid_proof(&self, note: &Note, root: [u8; 32], amount: i128) -> Proof;

    /// Whether the note is marked used.
    fn is_spent(&self, note: &Note) -> bool;
    /// Whether the pool accepts this root.
    fn is_known_root(&self, root: [u8; 32]) -> bool;

    /// Events the pool published since the adapter was created.
    fn public_events(&self) -> Vec<PublicEvent>;
    /// Documented public event shapes.
    fn event_schema(&self) -> Vec<EventSchema>;

    /// Advance the ledger sequence by `ledgers`.
    fn advance_ledgers(&self, ledgers: u32);
    /// Advance far enough that every persistent entry written so far is archived.
    fn archive_all_state(&self);
    /// Ledgers that state needed for normal operation is documented to stay live.
    fn documented_ttl_ledgers(&self) -> u32;
    /// Smallest remaining TTL over the pool's instance and persistent entries,
    /// or 0 if any of them has expired.
    fn min_state_ttl(&self) -> u32;
}

/// Builds a proof from the harness env, note, root and amount.
type Prover = Rc<dyn Fn(&Env, &Note, [u8; 32], i128) -> Proof>;

/// Adapter for a contract with the pool interface below, run in a local `Env`.
///
/// ```text
/// init(token: Address)
/// deposit(from: Address, amount: i128, commitment: BytesN<32>)
/// withdraw(to: Address, amount: i128, nullifier: BytesN<32>, root: BytesN<32>, proof: Bytes)
/// root() -> BytesN<32>
/// is_known_root(root: BytesN<32>) -> bool
/// is_spent(nullifier: BytesN<32>) -> bool
/// ```
///
/// By default proofs follow the reference fixture's mock rule. Use
/// [`SorobanAdapter::with_prover`] for any other verifier.
pub struct SorobanAdapter {
    env: Env,
    pool: Address,
    token: Address,
    info: AdapterInfo,
    ttl: u32,
    capabilities: BTreeSet<Capability>,
    schema: Vec<EventSchema>,
    prover: Prover,
    events: RefCell<Vec<PublicEvent>>,
}

impl SorobanAdapter {
    /// Build an adapter around a contract registered in a fresh `Env`. The
    /// asset is a Stellar Asset Contract created in that env.
    ///
    /// `register` must register the pool and return its address **without**
    /// calling `init`; the adapter does that.
    pub fn build(
        name: &str,
        version: &str,
        runtime: Runtime,
        documented_ttl_ledgers: u32,
        register: impl FnOnce(&Env) -> Address,
    ) -> SorobanAdapter {
        let env = Self::fresh_env();
        let admin = Address::generate(&env);
        let token = env.register_stellar_asset_contract_v2(admin).address();
        let pool = register(&env);
        let args: soroban_sdk::Vec<Val> = (token.clone(),).into_val(&env);
        env.invoke_contract::<()>(&pool, &Symbol::new(&env, "init"), args);
        SorobanAdapter {
            env,
            pool,
            token,
            info: AdapterInfo {
                name: name.to_string(),
                version: version.to_string(),
                runtime,
                verifier: VerifierBackend::Mock,
                network: "local soroban test env (no network access)".to_string(),
                sdk_version: crate::SOROBAN_SDK_VERSION.to_string(),
            },
            ttl: documented_ttl_ledgers,
            capabilities: Capability::all(),
            schema: vec![
                EventSchema::new("deposit", 0, &["amount", "commitment", "root"]),
                EventSchema::new("withdraw", 0, &["amount", "nullifier", "to"]),
            ],
            prover: Rc::new(mock_prover),
            events: RefCell::new(Vec::new()),
        }
    }

    /// A fresh, isolated env with a deterministic ledger and all auths mocked.
    /// Ledger snapshots are not written to disk.
    pub fn fresh_env() -> Env {
        let env = Env::new_with_config(EnvTestConfig {
            capture_snapshot_at_drop: false,
        });
        env.mock_all_auths();
        env.ledger().with_mut(|li| {
            li.sequence_number = 1_000;
            li.timestamp = 1_700_000_000;
            li.min_persistent_entry_ttl = 4_096;
            li.max_entry_ttl = 6_312_000;
        });
        env
    }

    /// Use your own prover. The report then says the backend is unconfirmed
    /// unless you also call [`SorobanAdapter::with_verifier`].
    pub fn with_prover(
        mut self,
        prover: impl Fn(&Env, &Note, [u8; 32], i128) -> Proof + 'static,
    ) -> Self {
        self.prover = Rc::new(prover);
        self.info.verifier = VerifierBackend::Unconfirmed;
        self
    }

    /// Set the verification backend shown in reports.
    pub fn with_verifier(mut self, verifier: VerifierBackend) -> Self {
        self.info.verifier = verifier;
        self
    }

    /// Replace the documented public event shapes.
    pub fn with_event_schema(mut self, schema: Vec<EventSchema>) -> Self {
        self.schema = schema;
        self
    }

    /// Declare which capabilities your contract really supports.
    pub fn with_capabilities(mut self, capabilities: BTreeSet<Capability>) -> Self {
        self.capabilities = capabilities;
        self
    }

    /// The test env.
    pub fn env(&self) -> &Env {
        &self.env
    }

    /// Address of the pool under test.
    pub fn pool_address(&self) -> &Address {
        &self.pool
    }

    fn call(&self, func: &str, args: soroban_sdk::Vec<Val>) -> Result<(), Rejection> {
        let r = self.env.try_invoke_contract::<(), soroban_sdk::Error>(
            &self.pool,
            &Symbol::new(&self.env, func),
            args,
        );
        match r {
            Ok(Ok(())) => {
                // The host keeps only the last invocation's events.
                self.collect_events();
                Ok(())
            }
            Ok(Err(e)) => Err(Rejection {
                reason: format!("conversion error: {e:?}"),
            }),
            Err(Ok(e)) => Err(Rejection {
                reason: format!("contract error: {e:?}"),
            }),
            Err(Err(e)) => Err(Rejection {
                reason: format!("host error: {e:?}"),
            }),
        }
    }

    fn collect_events(&self) {
        let all = self.env.events().all().filter_by_contract(&self.pool);
        for e in all.events() {
            let ContractEventBody::V0(body) = &e.body;
            let kind = match body.topics.first() {
                Some(ScVal::Symbol(s)) => s.to_utf8_string_lossy(),
                _ => String::new(),
            };
            let mut fields: Vec<String> = match &body.data {
                ScVal::Map(Some(m)) => m
                    .iter()
                    .filter_map(|entry| match &entry.key {
                        ScVal::Symbol(s) => Some(s.to_utf8_string_lossy()),
                        _ => None,
                    })
                    .collect(),
                _ => Vec::new(),
            };
            fields.sort();
            let raw = e
                .to_xdr(Limits::none())
                .expect("a host event always encodes to XDR");
            self.events.borrow_mut().push(PublicEvent {
                kind,
                extra_topics: body.topics.len().saturating_sub(1),
                fields,
                raw,
            });
        }
    }

    fn bytes32(&self, b: &[u8; 32]) -> BytesN<32> {
        BytesN::from_array(&self.env, b)
    }

    fn read<T: TryFromVal<Env, Val>>(&self, func: &str, args: soroban_sdk::Vec<Val>) -> T {
        self.env
            .invoke_contract(&self.pool, &Symbol::new(&self.env, func), args)
    }

    fn sc_address(&self, address: &Address) -> ScAddress {
        ScAddress::from(address)
    }
}

/// The reference fixture's mock proof rule.
fn mock_prover(env: &Env, note: &Note, root: [u8; 32], amount: i128) -> Proof {
    nullcheck_reference_pool::mock_proof(
        env,
        &BytesN::from_array(env, &note.nullifier),
        &BytesN::from_array(env, &root),
        amount,
    )
    .to_array()
    .to_vec()
}

impl PoolAdapter for SorobanAdapter {
    fn info(&self) -> AdapterInfo {
        self.info.clone()
    }

    fn capabilities(&self) -> BTreeSet<Capability> {
        self.capabilities.clone()
    }

    fn new_funded_account(&self, amount: i128) -> Address {
        let who = Address::generate(&self.env);
        token::StellarAssetClient::new(&self.env, &self.token).mint(&who, &amount);
        who
    }

    fn balance_of(&self, who: &Address) -> i128 {
        token::Client::new(&self.env, &self.token).balance(who)
    }

    fn pool_balance(&self) -> i128 {
        self.balance_of(&self.pool)
    }

    fn current_root(&self) -> [u8; 32] {
        let r: BytesN<32> = self.read("root", ().into_val(&self.env));
        r.to_array()
    }

    fn deposit(&self, from: &Address, amount: i128, note: &Note) -> Result<(), Rejection> {
        let args: soroban_sdk::Vec<Val> =
            (from.clone(), amount, self.bytes32(&note.commitment)).into_val(&self.env);
        self.call("deposit", args)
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
            self.bytes32(&note.nullifier),
            self.bytes32(&root),
            Bytes::from_slice(&self.env, &proof),
        )
            .into_val(&self.env);
        self.call("withdraw", args)
    }

    fn valid_proof(&self, note: &Note, root: [u8; 32], amount: i128) -> Proof {
        (self.prover)(&self.env, note, root, amount)
    }

    /// The valid proof with its first byte inverted.
    fn invalid_proof(&self, note: &Note, root: [u8; 32], amount: i128) -> Proof {
        let mut p = self.valid_proof(note, root, amount);
        match p.first_mut() {
            Some(b) => *b ^= 0xff,
            None => p.push(0),
        }
        p
    }

    fn is_spent(&self, note: &Note) -> bool {
        self.read(
            "is_spent",
            (self.bytes32(&note.nullifier),).into_val(&self.env),
        )
    }

    fn is_known_root(&self, root: [u8; 32]) -> bool {
        self.read("is_known_root", (self.bytes32(&root),).into_val(&self.env))
    }

    fn public_events(&self) -> Vec<PublicEvent> {
        self.events.borrow().clone()
    }

    fn event_schema(&self) -> Vec<EventSchema> {
        self.schema.clone()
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
        self.ttl
    }

    fn min_state_ttl(&self) -> u32 {
        let pool = self.sc_address(&self.pool);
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

/// Registers the bundled reference pool natively.
pub fn reference_native() -> SorobanAdapter {
    SorobanAdapter::build(
        "reference-pool (bundled fixture)",
        env!("CARGO_PKG_VERSION"),
        Runtime::Native,
        nullcheck_reference_pool::TTL_EXTEND_TO,
        |env| env.register(nullcheck_reference_pool::ReferencePool, ()),
    )
}

/// Registers any compiled Wasm that implements the pool interface.
pub fn wasm_adapter(name: &str, version: &str, wasm: &[u8], ttl: u32) -> SorobanAdapter {
    SorobanAdapter::build(name, version, Runtime::Wasm, ttl, |env| {
        env.register(wasm, ())
    })
}
