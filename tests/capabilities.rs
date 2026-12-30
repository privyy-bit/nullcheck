//! Unsupported / required semantics and note redaction.

use std::collections::BTreeSet;

use nullcheck::adapter::{
    reference_native, AdapterInfo, Capability, EventSchema, Note, PoolAdapter, Proof, PublicEvent,
    Rejection,
};
use nullcheck::{CheckId, Outcome, Suite};
use soroban_sdk::Address;

/// Wraps the reference adapter but hides TTL support.
struct NoTtl(nullcheck::SorobanAdapter);

impl PoolAdapter for NoTtl {
    fn info(&self) -> AdapterInfo {
        self.0.info()
    }
    fn capabilities(&self) -> BTreeSet<Capability> {
        let mut c = self.0.capabilities();
        c.remove(&Capability::TtlAdvance);
        c
    }
    fn new_funded_account(&self, a: i128) -> Address {
        self.0.new_funded_account(a)
    }
    fn balance_of(&self, w: &Address) -> i128 {
        self.0.balance_of(w)
    }
    fn pool_balance(&self) -> i128 {
        self.0.pool_balance()
    }
    fn current_root(&self) -> [u8; 32] {
        self.0.current_root()
    }
    fn deposit(&self, f: &Address, a: i128, n: &Note) -> Result<(), Rejection> {
        self.0.deposit(f, a, n)
    }
    fn withdraw(
        &self,
        t: &Address,
        a: i128,
        n: &Note,
        r: [u8; 32],
        p: Proof,
    ) -> Result<(), Rejection> {
        self.0.withdraw(t, a, n, r, p)
    }
    fn valid_proof(&self, n: &Note, r: [u8; 32], a: i128) -> Proof {
        self.0.valid_proof(n, r, a)
    }
    fn invalid_proof(&self, n: &Note, r: [u8; 32], a: i128) -> Proof {
        self.0.invalid_proof(n, r, a)
    }
    fn is_spent(&self, n: &Note) -> bool {
        self.0.is_spent(n)
    }
    fn is_known_root(&self, r: [u8; 32]) -> bool {
        self.0.is_known_root(r)
    }
    fn public_events(&self) -> Vec<PublicEvent> {
        self.0.public_events()
    }
    fn event_schema(&self) -> Vec<EventSchema> {
        self.0.event_schema()
    }
    fn advance_ledgers(&self, l: u32) {
        self.0.advance_ledgers(l)
    }
    fn archive_all_state(&self) {
        self.0.archive_all_state()
    }
    fn documented_ttl_ledgers(&self) -> u32 {
        self.0.documented_ttl_ledgers()
    }
    fn min_state_ttl(&self) -> u32 {
        self.0.min_state_ttl()
    }
}

#[test]
fn required_check_that_cannot_run_fails_ci() {
    let report = Suite::new().run(|| NoTtl(reference_native()));
    assert!(matches!(
        report
            .results
            .iter()
            .find(|r| r.id == CheckId::Ttl.id())
            .unwrap()
            .outcome,
        Outcome::Unsupported { .. }
    ));
    assert!(!report.is_success());
    assert_eq!(report.exit_code(), 1);
}

#[test]
fn optional_unsupported_check_does_not_fail_ci() {
    let report = Suite::new()
        .optional(CheckId::Ttl)
        .optional(CheckId::Restoration)
        .run(|| NoTtl(reference_native()));
    assert!(report.is_success(), "{}", report.render());
    assert!(report.render().contains("[unsupported]"));
}

#[test]
fn note_debug_never_prints_secret() {
    let n = Note::synthetic(5);
    let s = format!("{n:?}");
    assert!(s.contains("redacted"));
    assert!(!s.contains(&format!("{:?}", n.secret)));
}

#[test]
fn synthetic_notes_are_distinct_and_deterministic() {
    assert_eq!(Note::synthetic(1), Note::synthetic(1));
    assert_ne!(Note::synthetic(1).commitment, Note::synthetic(2).commitment);
    assert_ne!(Note::synthetic(1).secret, Note::synthetic(1).nullifier);
}
