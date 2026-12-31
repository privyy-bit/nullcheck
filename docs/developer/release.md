# Release checklist

Nullcheck is pre-1.0 and has not been released to crates.io; consumers depend on it through git. This checklist is for cutting a tagged version. It lists every place where a version or a claim is repeated, because those places are edited by hand.

Releasing is done by a maintainer; contributors should not tag or publish.

## 1. Decide the version

The project follows [Semantic Versioning](https://semver.org/). While the version is `0.x`, treat a minor bump as the place for API changes and a patch bump as fixes only. Changes that alter report text, add a required check to `Suite::new()`, or change `PoolAdapter` count as breaking for CI users even when the Rust API still compiles, and belong in a minor bump with a clear changelog entry.

## 2. Update versions

| Where | What |
|---|---|
| `Cargo.toml`, `[workspace.package] version` | The new version. Both crates inherit it |
| `Cargo.toml`, `[package]` dependency `nullcheck-reference-pool = { path = ..., version = "0.1.0" }` | Keep the `version` equal to the workspace version |
| `Cargo.lock` | Run a build without `--locked`, then commit the lockfile so CI's `--locked` passes |
| `src/lib.rs`, `SOROBAN_SDK_VERSION` | Only when the SDK pin changes; it must equal the workspace pin of `soroban-sdk` (currently `=30.0.0`). Nothing checks this automatically |
| `.github/workflows/ci.yml`, `stellar/stellar-cli@v30.0.1` | Only when the SDK major changes: the CLI major must match the SDK major |
| README, docs: `Compatibility` | The SDK version, the Rust minimum, the CLI minimum |

The report prints the pool adapter version (`v0.1.0` for the bundled fixture) from `CARGO_PKG_VERSION`, so the quickstart sample in the README and in [Quick start](../quickstart.md) changes with the version.

## 3. Update the documents

- `CHANGELOG.md` and `docs/project/changelog.md` (keep them identical): move the `Unreleased` entries under the new version with the release date; keep the format of [Keep a Changelog](https://keepachangelog.com/).
- README: quickstart output, check table, limitations. Compare with `cargo run --locked --example quickstart`.
- `docs/`: [Compatibility](../compatibility.md), [Limitations](../limitations.md) and the [checks reference](../reference/checks.md) for anything the release adds or changes.
- `docs/wave-issues.md`: remove or reword tasks that the release completed. Keep the section format for `scripts/create-issues.sh`.

## 4. Verify from a clean checkout

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --locked
cargo run --locked --example quickstart
stellar contract build --package nullcheck-reference-pool
cargo test --locked --features wasm-tests --test reference_wasm -- --nocapture
cargo run --locked --example local_wasm -- target/wasm32v1-none/release/nullcheck_reference_pool.wasm 120000
```

All must pass, and the CI run for the release commit must be green on both jobs. Compare the two printed reports with the documentation samples.

## 5. Tag and publish

1. Create the annotated tag `vX.Y.Z` on the release commit.
2. Publish a GitHub release whose notes are the changelog section.
3. Confirm the README install snippet works with the tag (`nullcheck = { git = "https://github.com/privyy-bit/nullcheck", tag = "vX.Y.Z" }`).

## 6. crates.io

Not done yet. A publication needs a decision first: `nullcheck` has a normal dependency on `nullcheck-reference-pool` (path plus version), and that crate is marked `publish = false`, so the dependency cannot be resolved from the registry as the repository is laid out. Options include publishing the fixture crate, or moving `reference_native()` and the bundled fixture behind a feature or into a separate crate. Record the decision in the changelog when it is made.

## 7. After the release

- Move `Unreleased` back to the top of the changelog.
- Check that the GitBook site built from `docs/` renders the new pages and that links resolve.
- Update any tasks that referenced the previous version.
