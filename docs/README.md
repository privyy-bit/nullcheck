# Nullcheck

Nullcheck is a Rust test crate that gives Soroban privacy-pool maintainers a repeatable CI suite. It runs in Soroban's local
test environment, against a bundled reference fixture or against your own contract, and checks accounting, rejected proof
input, note and root lifecycle, public event shape and storage lifetime.

It makes no network calls and needs no credentials. A required check that the adapter cannot run fails the CI job.

## What is verified

- Eight checks pass against the bundled synthetic fixture, natively and as compiled Wasm.
- Mutation tests inject faults into the fixture and confirm the matching check fails.
- Reports say which verifier backend ran. The bundled verifier is a mock, so reports state that real proof verification is not covered.

Nullcheck complements a project's own tests. Not audited; the fixture has no cryptographic privacy and must never hold real funds.
