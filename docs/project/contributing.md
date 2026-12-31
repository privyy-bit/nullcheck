# Contributing to Nullcheck

Thanks for helping. Nullcheck stays small, deterministic and offline. This page is the contribution policy; the step-by-step route from clone to pull request is in the [contributor guide](../guides/contributors.md), and the technical background is in the [developer guide](../developer/setup.md). The same rules are in [CONTRIBUTING.md](https://github.com/privyy-bit/nullcheck/blob/main/CONTRIBUTING.md) in the repository root.

## Setup

Rust 1.91 or later. `rust-toolchain.toml` selects stable with the `wasm32v1-none` target. Building the fixture Wasm also needs [stellar-cli](https://developers.stellar.org/docs/tools/cli) 30 or later.

```bash
cargo test --workspace
```

## Before opening a pull request

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --locked
# compiled-Wasm job
stellar contract build --package nullcheck-reference-pool
cargo test --locked --features wasm-tests --test reference_wasm
```

These are the commands the [CI jobs](../developer/ci.md) run. The pull request template in the repository asks you to tick formatting, lint and test, to confirm that a new check has a stable id, invariant, capabilities and a mutation test, and to update the changelog.

Open tasks are described in [Wave issues](../wave-issues.md).

## Guidelines

- Every new check needs: a stable id (`NC-XXX-NNN`), an invariant sentence, required capabilities, a pass test on the fixture, and a mutation test in `tests/mutations.rs` (add a fault code to the fixture's `fault-injection` feature if needed). See [Adding a check](../developer/adding-a-check.md).
- Checks must use fresh adapter state and must not print note secrets or raw event bytes.
- No network access, no secrets, no `.env` files. Testnet and local only.
- Use Conventional Commits (`feat:`, `fix:`, `test:`, `docs:`, `ci:`, `chore:`).
- Say `Closes #<issue>` in the pull request description.
- Pin versions you add by reading them from crates.io.
- Keep documentation factual: state limitations plainly, back every claim with code or a command you ran, and do not make comparisons with other projects. Links inside `docs/` are relative; links to files outside `docs/` are absolute GitHub URLs, because GitBook only publishes the `docs/` directory.
- Keep `docs/wave-issues.md` in the format that `scripts/create-issues.sh` parses (see [Contributors](../guides/contributors.md#writing-issues-for-the-wave)).

## Reviews and merging

A maintainer reviews each pull request against the guidelines above. Expect questions about: what the change proves, whether a failing case exists in the mutation suite, whether report text changed, and whether the documentation and README still match the code. Small, focused pull requests are reviewed fastest.

## Issues

Use the repository's issue templates: a bug report (a check gives a wrong result, or the adapter misbehaves) asks for the check id and adapter, the report, steps to reproduce and versions; a feature request describes a missing check, adapter capability or report feature.

## Security issues

See the [security policy](security.md). Do not open a public issue for an undisclosed vulnerability.
