//! A report may only name conformance vectors after they have been run.

use nullcheck::adapter::{reference_native, VerifierBackend};
use nullcheck::conformance::{Conformance, ConformanceError, Vector};
use nullcheck::Suite;

/// Toy vectors that test the gate itself. They are not upstream proof vectors.
fn toy_vectors() -> [Vector; 2] {
    [
        Vector {
            proof: vec![1],
            public_inputs: vec![1],
            valid: true,
        },
        Vector {
            proof: vec![2],
            public_inputs: vec![1],
            valid: false,
        },
    ]
}

#[test]
fn agreeing_verifier_is_recorded_in_the_report() {
    let c = Conformance::run("toy@test", &toy_vectors(), |p, i| p == i).unwrap();
    assert_eq!((c.accepted(), c.rejected()), (1, 1));
    let text = Suite::new()
        .run(|| reference_native().with_verifier(VerifierBackend::Confirmed(c.clone())))
        .render();
    assert!(text.contains("conformance vectors from toy@test (1 accepted, 1 rejected)"));
}

#[test]
fn constant_verifiers_are_refused() {
    assert_eq!(
        Conformance::run("toy@test", &toy_vectors(), |_, _| true),
        Err(ConformanceError::Disagreed { index: 1 })
    );
    assert_eq!(
        Conformance::run("toy@test", &toy_vectors(), |_, _| false),
        Err(ConformanceError::Disagreed { index: 0 })
    );
}

#[test]
fn one_sided_vector_sets_are_refused() {
    assert_eq!(
        Conformance::run("toy@test", &toy_vectors()[..1], |_, _| true),
        Err(ConformanceError::Incomplete)
    );
}

#[test]
fn custom_prover_is_reported_as_unconfirmed() {
    let text = Suite::empty()
        .run(|| reference_native().with_prover(|_, _, _, _| vec![0; 32]))
        .render();
    assert!(text.contains("real proof verification is NOT claimed"));
}

#[test]
fn wrong_prover_fails_the_withdrawal_checks() {
    let report = Suite::new().run(|| reference_native().with_prover(|_, _, _, _| vec![0; 32]));
    assert_eq!(report.exit_code(), 1);
}
