//! Runs the full suite against the bundled fixture, natively. No network.

use nullcheck::adapter::{reference_native, Runtime};
use nullcheck::{Outcome, Suite};

#[test]
fn bundled_fixture_passes_every_required_check() {
    let report = Suite::new().run(reference_native);
    println!("{}", report.render());
    report.assert_success();
    assert_eq!(report.results.len(), 8);
    assert!(report.results.iter().all(|r| r.outcome == Outcome::Passed));
    assert_eq!(report.adapter.runtime, Runtime::Native);
}

#[test]
fn report_names_backend_and_coverage_limits() {
    let text = Suite::new().run(reference_native).render();
    assert!(text.contains("mock verifier"));
    assert!(text.contains("real proof verification is NOT covered"));
    assert!(text.contains("compiled-wasm") || text.contains("native"));
    assert!(text.contains("NC-ACC-001"));
}

#[test]
fn checks_are_independent_of_order() {
    use nullcheck::CheckId;
    let mut ids = CheckId::ALL.to_vec();
    ids.reverse();
    let mut suite = Suite::empty();
    for id in ids {
        suite = suite.require(id);
    }
    suite.run(reference_native).assert_success();
}
