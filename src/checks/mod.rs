//! The check catalogue. Each check gets a fresh adapter and returns
//! `Ok(())` or a [`Mismatch`] with expected vs observed public state.

use std::collections::BTreeSet;

use crate::adapter::{Capability, EventSchema, PoolAdapter, PublicEvent};

mod accounting;
mod deposit;
mod events;
mod lifecycle;
mod rejected_proof;
mod restoration;
mod ttl;
mod withdrawal;

/// Expected vs observed public state for a violated invariant.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mismatch {
    /// What the invariant requires.
    pub expected: String,
    /// What was seen.
    pub observed: String,
}

/// Outcome of one check body.
pub type CheckResult = Result<(), Mismatch>;

pub(crate) fn mismatch(expected: impl Into<String>, observed: impl Into<String>) -> Mismatch {
    Mismatch {
        expected: expected.into(),
        observed: observed.into(),
    }
}

/// Fail unless `expected == observed`, labelling the value.
pub(crate) fn eq<T: PartialEq + std::fmt::Debug>(
    what: &str,
    expected: T,
    observed: T,
) -> CheckResult {
    if expected == observed {
        Ok(())
    } else {
        Err(mismatch(
            format!("{what} = {expected:?}"),
            format!("{what} = {observed:?}"),
        ))
    }
}

/// Stable identifiers of the bundled checks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CheckId {
    Accounting,
    Deposit,
    Withdrawal,
    RejectedProof,
    NoteLifecycle,
    EventSchema,
    Ttl,
    Restoration,
}

impl CheckId {
    /// Every bundled check.
    pub const ALL: [CheckId; 8] = [
        CheckId::Accounting,
        CheckId::Deposit,
        CheckId::Withdrawal,
        CheckId::RejectedProof,
        CheckId::NoteLifecycle,
        CheckId::EventSchema,
        CheckId::Ttl,
        CheckId::Restoration,
    ];

    /// Stable test identifier.
    pub fn id(self) -> &'static str {
        match self {
            CheckId::Accounting => "NC-ACC-001",
            CheckId::Deposit => "NC-DEP-001",
            CheckId::Withdrawal => "NC-WDR-001",
            CheckId::RejectedProof => "NC-PRF-001",
            CheckId::NoteLifecycle => "NC-LIF-001",
            CheckId::EventSchema => "NC-EVT-001",
            CheckId::Ttl => "NC-TTL-001",
            CheckId::Restoration => "NC-RST-001",
        }
    }

    /// Short human name.
    pub fn name(self) -> &'static str {
        match self {
            CheckId::Accounting => "accounting conservation",
            CheckId::Deposit => "deposit behavior",
            CheckId::Withdrawal => "withdrawal behavior",
            CheckId::RejectedProof => "rejected proof input",
            CheckId::NoteLifecycle => "note and root lifecycle",
            CheckId::EventSchema => "public event schema",
            CheckId::Ttl => "storage TTL lifetime",
            CheckId::Restoration => "archived state restoration",
        }
    }

    /// The property the check asserts.
    pub fn invariant(self) -> &'static str {
        match self {
            CheckId::Accounting => {
                "starting balances + deposits - withdrawals == pool custody, in integer base units"
            }
            CheckId::Deposit => "a valid deposit raises custody by exactly the amount and changes the root",
            CheckId::Withdrawal => "a valid withdrawal pays exactly the amount and marks the note used",
            CheckId::RejectedProof => "an invalid proof is rejected and leaves balances and pool state unchanged",
            CheckId::NoteLifecycle => {
                "a used note stays used, double spends and unknown roots are rejected, rejection changes nothing"
            }
            CheckId::EventSchema => {
                "events publish exactly the documented public fields and no note secret material"
            }
            CheckId::Ttl => "state needed for normal operation stays live for the documented storage lifetime",
            CheckId::Restoration => {
                "after archival and restoration, used notes stay used, known roots stay known and unspent notes can be withdrawn"
            }
        }
    }

    /// Capabilities an adapter must declare to run the check.
    pub fn required_capabilities(self) -> BTreeSet<Capability> {
        use Capability::*;
        let v: &[Capability] = match self {
            CheckId::Accounting => &[Deposit, Withdraw],
            CheckId::Deposit => &[Deposit, NoteState],
            CheckId::Withdrawal => &[Deposit, Withdraw, NoteState],
            CheckId::RejectedProof => &[Deposit, Withdraw, InvalidProof, NoteState],
            CheckId::NoteLifecycle => &[Deposit, Withdraw, NoteState],
            CheckId::EventSchema => &[Deposit, Withdraw, PublicEvents],
            CheckId::Ttl => &[Deposit, Withdraw, NoteState, TtlAdvance, StateTtl],
            CheckId::Restoration => &[Deposit, Withdraw, NoteState, TtlAdvance],
        };
        v.iter().copied().collect()
    }

    pub(crate) fn run(self, a: &dyn PoolAdapter) -> CheckResult {
        match self {
            CheckId::Accounting => accounting::run(a),
            CheckId::Deposit => deposit::run(a),
            CheckId::Withdrawal => withdrawal::run(a),
            CheckId::RejectedProof => rejected_proof::run(a),
            CheckId::NoteLifecycle => lifecycle::run(a),
            CheckId::EventSchema => events::run(a),
            CheckId::Ttl => ttl::run(a),
            CheckId::Restoration => restoration::run(a),
        }
    }
}

/// If the adapter exposes events, the newest one must be `kind` with the
/// documented shape.
pub(crate) fn last_event_matches(a: &dyn PoolAdapter, kind: &str) -> CheckResult {
    if !a.capabilities().contains(&Capability::PublicEvents) {
        return Ok(());
    }
    let events = a.public_events();
    let Some(last) = events.last() else {
        return Err(mismatch(format!("a `{kind}` event"), "no pool event"));
    };
    eq("event kind", kind, last.kind.as_str())?;
    matches_schema(&a.event_schema(), last)
}

/// The event's kind, topic count and field names must be the documented ones.
pub(crate) fn matches_schema(schema: &[EventSchema], event: &PublicEvent) -> CheckResult {
    let Some(doc) = schema.iter().find(|s| s.kind == event.kind) else {
        return Err(mismatch(
            format!(
                "event kind in documented schema {:?}",
                schema.iter().map(|s| &s.kind).collect::<Vec<_>>()
            ),
            format!("undocumented event kind {:?}", event.kind),
        ));
    };
    eq(
        &format!("extra topics of `{}` event", event.kind),
        doc.extra_topics,
        event.extra_topics,
    )?;
    let mut want = doc.fields.clone();
    want.sort();
    eq(
        &format!("fields of `{}` event", event.kind),
        want,
        event.fields.clone(),
    )
}

/// Operation that must succeed for the check to be meaningful.
pub(crate) fn must<T>(what: &str, r: Result<T, crate::adapter::Rejection>) -> Result<T, Mismatch> {
    r.map_err(|e| {
        mismatch(
            format!("{what} succeeds"),
            format!("{what} rejected: {}", e.reason),
        )
    })
}

/// Operation that must be rejected.
pub(crate) fn must_reject(what: &str, r: Result<(), crate::adapter::Rejection>) -> CheckResult {
    match r {
        Err(_) => Ok(()),
        Ok(()) => Err(mismatch(
            format!("{what} rejected"),
            format!("{what} accepted"),
        )),
    }
}

/// Observable public state used for before/after comparisons.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Snapshot {
    pool_balance: i128,
    root: [u8; 32],
    spent: Vec<bool>,
    balances: Vec<i128>,
}

pub(crate) fn snapshot(
    a: &dyn PoolAdapter,
    notes: &[&crate::adapter::Note],
    accounts: &[&soroban_sdk::Address],
) -> Snapshot {
    Snapshot {
        pool_balance: a.pool_balance(),
        root: a.current_root(),
        spent: notes.iter().map(|n| a.is_spent(n)).collect(),
        balances: accounts.iter().map(|w| a.balance_of(w)).collect(),
    }
}

pub(crate) fn same_state(what: &str, before: &Snapshot, after: &Snapshot) -> CheckResult {
    if before == after {
        Ok(())
    } else {
        Err(mismatch(
            format!("{what}: state unchanged ({})", fmt_snap(before)),
            format!("{what}: state changed ({})", fmt_snap(after)),
        ))
    }
}

fn fmt_snap(s: &Snapshot) -> String {
    format!(
        "pool={}, root={}.., spent={:?}, balances={:?}",
        s.pool_balance,
        s.root[..4]
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>(),
        s.spent,
        s.balances
    )
}
