//! Mutation tests: each injected fault must be caught by the intended check.
//! Proves the suite fails when a pool is wrong, not only that it passes on a good one.

use nullcheck::adapter::SorobanAdapter;
use nullcheck::{CheckId, Outcome, Suite};
use nullcheck_reference_pool::fault;
use soroban_sdk::{Env, IntoVal, Symbol};

fn faulty(code: u32) -> SorobanAdapter {
    let a = nullcheck::adapter::reference_native();
    let env: &Env = a.env();
    let args: soroban_sdk::Vec<soroban_sdk::Val> = (code,).into_val(env);
    env.invoke_contract::<()>(a.pool_address(), &Symbol::new(env, "set_fault"), args);
    a
}

fn failed_ids(code: u32) -> Vec<&'static str> {
    let report = Suite::new().run(|| faulty(code));
    assert!(
        !report.is_success(),
        "fault {code} not detected:\n{}",
        report.render()
    );
    report
        .results
        .iter()
        .filter(|r| matches!(r.outcome, Outcome::Failed { .. }))
        .map(|r| r.id)
        .collect()
}

#[test]
fn no_fault_is_clean() {
    Suite::new().run(|| faulty(fault::NONE)).assert_success();
}

#[test]
fn accepting_any_proof_is_caught() {
    assert!(failed_ids(fault::SKIP_PROOF).contains(&CheckId::RejectedProof.id()));
}

#[test]
fn double_spend_is_caught() {
    assert!(failed_ids(fault::DOUBLE_SPEND).contains(&CheckId::NoteLifecycle.id()));
}

#[test]
fn leaky_event_is_caught() {
    assert!(failed_ids(fault::LEAKY_EVENT).contains(&CheckId::EventSchema.id()));
}

#[test]
fn missing_ttl_extension_is_caught() {
    assert!(failed_ids(fault::NO_TTL).contains(&CheckId::Ttl.id()));
}

#[test]
fn missing_custody_is_caught() {
    assert!(failed_ids(fault::NO_CUSTODY).contains(&CheckId::Accounting.id()));
}

#[test]
fn unknown_root_is_caught() {
    assert!(failed_ids(fault::ANY_ROOT).contains(&CheckId::NoteLifecycle.id()));
}

#[test]
fn failed_report_has_nonzero_exit_and_expected_vs_observed() {
    let report = Suite::new().run(|| faulty(fault::DOUBLE_SPEND));
    assert_eq!(report.exit_code(), 1);
    let text = report.render();
    assert!(text.contains("expected"));
    assert!(text.contains("observed"));
    assert!(text.contains("result  : FAIL"));
}

#[test]
fn temporary_spent_markers_are_caught_by_restoration() {
    assert_eq!(failed_ids(fault::TEMP_SPENT), [CheckId::Restoration.id()]);
}

#[test]
fn undocumented_event_topic_is_caught() {
    let failed = failed_ids(fault::LEAKY_TOPIC);
    assert!(failed.contains(&CheckId::EventSchema.id()));
    assert!(failed.contains(&CheckId::Deposit.id()));
}
