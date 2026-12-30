//! Nullcheck: repeatable CI checks for Soroban privacy-pool contracts.
//!
//! See the README for a quick start. The bundled [`adapter::reference_native`]
//! adapter runs the suite against a synthetic fixture with no network access.
//!
//! ```
//! let report = nullcheck::Suite::new().run(nullcheck::adapter::reference_native);
//! assert!(report.is_success(), "{}", report.render());
//! ```

pub mod adapter;
pub mod checks;
pub mod conformance;
pub mod report;

pub use adapter::{PoolAdapter, SorobanAdapter};
pub use checks::CheckId;
pub use report::{CheckResult, Outcome, Report};

use std::collections::BTreeMap;
use std::panic::{catch_unwind, AssertUnwindSafe};

/// `soroban-sdk` version this harness is pinned to.
pub const SOROBAN_SDK_VERSION: &str = "30.0.0";

/// Which checks to run and which must not be skipped.
#[derive(Clone, Debug)]
pub struct Suite {
    checks: BTreeMap<CheckId, bool>,
}

impl Default for Suite {
    fn default() -> Self {
        Self::new()
    }
}

impl Suite {
    /// All checks, all required.
    pub fn new() -> Suite {
        Suite {
            checks: CheckId::ALL.iter().map(|c| (*c, true)).collect(),
        }
    }

    /// An empty suite; add checks with [`Suite::require`] / [`Suite::optional`].
    pub fn empty() -> Suite {
        Suite {
            checks: BTreeMap::new(),
        }
    }

    /// Run this check and fail CI if the adapter cannot run it.
    pub fn require(mut self, id: CheckId) -> Suite {
        self.checks.insert(id, true);
        self
    }

    /// Run this check if supported; report `unsupported` without failing CI otherwise.
    pub fn optional(mut self, id: CheckId) -> Suite {
        self.checks.insert(id, false);
        self
    }

    /// Run every selected check. `factory` is called once per check so each
    /// gets independent ledger state.
    pub fn run<A, F>(&self, factory: F) -> Report
    where
        A: PoolAdapter,
        F: Fn() -> A,
    {
        let info = factory().info();
        let mut results = Vec::new();
        for (id, required) in &self.checks {
            let adapter = factory();
            let have = adapter.capabilities();
            let missing: Vec<String> = id
                .required_capabilities()
                .difference(&have)
                .map(|c| c.label().to_string())
                .collect();
            let outcome = if !missing.is_empty() {
                Outcome::Unsupported { missing }
            } else {
                match catch_unwind(AssertUnwindSafe(|| id.run(&adapter))) {
                    Ok(Ok(())) => Outcome::Passed,
                    Ok(Err(m)) => Outcome::Failed {
                        expected: m.expected,
                        observed: m.observed,
                    },
                    Err(_) => Outcome::Failed {
                        expected: "check completes without an unexpected host panic".into(),
                        observed: "unexpected panic in adapter or contract".into(),
                    },
                }
            };
            results.push(CheckResult {
                id: id.id(),
                name: id.name(),
                invariant: id.invariant(),
                required: *required,
                outcome,
            });
        }
        Report {
            adapter: info,
            results,
        }
    }
}
