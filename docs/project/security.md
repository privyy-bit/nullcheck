# Security policy

Nullcheck is a defensive test crate. It runs only in Soroban's local test environment against fixtures you own, with synthetic notes and accounts. It makes no network calls and handles no real keys. The repository's own policy file is [SECURITY.md](https://github.com/privyy-bit/nullcheck/blob/main/SECURITY.md); this page mirrors it with pointers to the rest of the documentation.

## Reporting a vulnerability in Nullcheck

Please use GitHub private vulnerability reporting for this repository (the "Security" tab, "Report a vulnerability"). Include:

- the affected version or commit,
- an impact summary,
- reproduction steps (a failing `cargo test` or a small adapter is ideal),
- any remediation ideas.

Do not open a public issue for an undisclosed problem. The target for acknowledging a report is 7 days.

Examples of what is in scope: a check that reports `passed` when the property it names is violated, a code path that prints a note secret or raw event bytes, a way for a fixture's fault switch to reach the shipped Wasm, a report that overstates the verifier backend or coverage.

## If Nullcheck reports a defect in a pool you maintain

Report it through that project's own security channel, with the check id, the expected and observed public state, and remediation context. Do not run Nullcheck against deployments you do not own, and never put real keys, seed phrases or real note secrets into fixtures or CI logs.

## Scope and limits

- The bundled verifier is a mock. A green run does not show that any real proof system is sound.
- The bundled fixture has no cryptographic privacy and must never hold real funds.
- Testnet and local use only.

The full discussion of what a result does and does not establish is in [Security and scope](../security-and-scope.md), and the list of known gaps is in [Limitations](../limitations.md).

## Handling of secrets

The repository holds no secrets. `.env.example` lists one optional variable name (`NULLCHECK_REFERENCE_WASM`, a file path) with an empty value. CI jobs run with `contents: read` permission and need no tokens.
