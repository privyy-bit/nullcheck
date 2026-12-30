# Reviewers and auditors

- Each check has a stable id (`NC-XXX-NNN`) and an invariant sentence printed in the report.
- Each check runs on independent ledger state, so results do not depend on order.
- The report names the runtime and verifier backend. A mock verifier is never reported as real verification.
- `tests/mutations.rs` injects faults into the fixture through a test-only feature and asserts the matching check fails.
- If a check finds a defect in a pool, report it through that project's security channel with the check id and expected versus observed state.
