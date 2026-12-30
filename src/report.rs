//! Named outcomes and concise CI diagnostics.

use std::fmt::Write as _;

use crate::adapter::AdapterInfo;

/// Result of one check.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The invariant held.
    Passed,
    /// The invariant was violated. Carries expected vs observed public state.
    Failed { expected: String, observed: String },
    /// The adapter did not declare the capabilities the check needs.
    Unsupported { missing: Vec<String> },
}

impl Outcome {
    /// Short label used in reports: `passed`, `failed` or `unsupported`.
    pub fn label(&self) -> &'static str {
        match self {
            Outcome::Passed => "passed",
            Outcome::Failed { .. } => "failed",
            Outcome::Unsupported { .. } => "unsupported",
        }
    }
}

/// One line of the report.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckResult {
    /// Stable test identifier, for example `NC-ACC-001`.
    pub id: &'static str,
    /// Short human name.
    pub name: &'static str,
    /// The invariant the check asserts.
    pub invariant: &'static str,
    /// Whether the suite treats this check as required.
    pub required: bool,
    pub outcome: Outcome,
}

/// All results for one adapter run.
#[derive(Clone, Debug)]
pub struct Report {
    pub adapter: AdapterInfo,
    pub results: Vec<CheckResult>,
}

impl Report {
    /// Checks that failed (always a CI failure).
    pub fn failed(&self) -> Vec<&CheckResult> {
        self.results
            .iter()
            .filter(|r| matches!(r.outcome, Outcome::Failed { .. }))
            .collect()
    }

    /// Required checks that could not run (also a CI failure).
    pub fn required_unsupported(&self) -> Vec<&CheckResult> {
        self.results
            .iter()
            .filter(|r| r.required && matches!(r.outcome, Outcome::Unsupported { .. }))
            .collect()
    }

    /// True when nothing failed and every required check ran and passed.
    pub fn is_success(&self) -> bool {
        self.failed().is_empty() && self.required_unsupported().is_empty()
    }

    /// Process exit code for a CI runner: 0 on success, 1 otherwise.
    pub fn exit_code(&self) -> i32 {
        if self.is_success() {
            0
        } else {
            1
        }
    }

    /// Panic with the rendered report unless [`Report::is_success`]. Use from `cargo test`.
    pub fn assert_success(&self) {
        if !self.is_success() {
            panic!("nullcheck failed\n{}", self.render());
        }
    }

    /// Render a plain-text report with no private fixture data.
    pub fn render(&self) -> String {
        let mut out = String::new();
        let a = &self.adapter;
        let _ = writeln!(out, "nullcheck report");
        let prefix = if a.version.starts_with(|c: char| c.is_ascii_digit()) {
            "v"
        } else {
            ""
        };
        let _ = writeln!(out, "  adapter : {} {prefix}{}", a.name, a.version);
        let _ = writeln!(out, "  runtime : {}", a.runtime.label());
        let _ = writeln!(out, "  verifier: {}", a.verifier.label());
        let _ = writeln!(out, "  network : {}", a.network);
        let _ = writeln!(out, "  sdk     : soroban-sdk {}", a.sdk_version);
        for r in &self.results {
            let req = if r.required { "required" } else { "optional" };
            let _ = writeln!(
                out,
                "[{:<11}] {} {} ({})",
                r.outcome.label(),
                r.id,
                r.name,
                req
            );
            match &r.outcome {
                Outcome::Passed => {}
                Outcome::Failed { expected, observed } => {
                    let _ = writeln!(out, "    invariant: {}", r.invariant);
                    let _ = writeln!(out, "    expected : {expected}");
                    let _ = writeln!(out, "    observed : {observed}");
                }
                Outcome::Unsupported { missing } => {
                    let _ = writeln!(out, "    missing capabilities: {}", missing.join(", "));
                }
            }
        }
        let passed = self
            .results
            .iter()
            .filter(|r| r.outcome == Outcome::Passed)
            .count();
        let _ = writeln!(
            out,
            "summary: {} passed, {} failed, {} unsupported ({} required unsupported)",
            passed,
            self.failed().len(),
            self.results
                .iter()
                .filter(|r| matches!(r.outcome, Outcome::Unsupported { .. }))
                .count(),
            self.required_unsupported().len()
        );
        let _ = writeln!(out, "coverage: {}", self.adapter.verifier.coverage_note());
        let _ = writeln!(out, "coverage: {}", self.adapter.runtime.coverage_note());
        let _ = writeln!(
            out,
            "result  : {}",
            if self.is_success() { "OK" } else { "FAIL" }
        );
        out
    }
}
