# Security policy

Nullcheck is a defensive test crate. It runs only in Soroban's local test
environment against fixtures you own, with synthetic notes and accounts. It
makes no network calls and handles no real keys.

## Reporting a vulnerability in nullcheck

Please use GitHub private vulnerability reporting for this repository
("Security" tab, "Report a vulnerability"). Include the affected version, an
impact summary, reproduction steps and any remediation ideas. Do not open a
public issue for an undisclosed problem. We aim to acknowledge reports within
7 days.

## If nullcheck reports a defect in a pool you maintain

Report it through that project's own security channel, with the check id,
the expected vs observed public state, and remediation context. Do not run
nullcheck against deployments you do not own, and never put real keys, seed
phrases, or real note secrets into fixtures or CI logs.

## Scope and limits

- The bundled verifier is a mock. A green run does not show that any real
  proof system is sound.
- The bundled fixture has no cryptographic privacy and must never hold real funds.
- Testnet and local use only.
