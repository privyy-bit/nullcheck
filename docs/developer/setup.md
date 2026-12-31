# Setup and environment

This page gets a development machine to a state where every command that CI runs also passes locally.

## Requirements

| Tool | Version | Why |
|---|---|---|
| Rust toolchain | 1.91 or later (`rust-version = "1.91"` in `Cargo.toml`) | compiles the crates |
| `wasm32v1-none` target | added automatically | `rust-toolchain.toml` requests it; the compiled-Wasm job needs it |
| `rustfmt`, `clippy` | components | also requested by `rust-toolchain.toml` |
| stellar-cli | 30.0.0 or later | only for `stellar contract build`; `soroban-sdk` 30 refuses to compile a contract with an older CLI |
| git | any recent | clone and commit |

`rust-toolchain.toml` contains:

```toml
[toolchain]
channel = "stable"
targets = ["wasm32v1-none"]
components = ["rustfmt", "clippy"]
```

so `rustup` installs what is needed the first time you run `cargo` inside the repository. The `wasm32v1-none` target requires Rust 1.84 or later; the crate itself requires 1.91.

No network access is needed once crates are downloaded, and no environment variable is required. No keys, accounts or `.env` file are used. `.env.example` lists the one optional variable, with an empty value:

| Variable | Purpose |
|---|---|
| `NULLCHECK_REFERENCE_WASM` | Path of the compiled reference pool for `tests/reference_wasm.rs` (the `wasm-tests` feature). When unset the test reads `<target dir>/wasm32v1-none/release/nullcheck_reference_pool.wasm`, where the target dir is `CARGO_TARGET_DIR` if set (joined to the manifest directory, so an absolute path works) or `target` |

## Clone and verify

```sh
git clone https://github.com/privyy-bit/nullcheck
cd nullcheck
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --locked
cargo run --locked --example quickstart
```

`--locked` makes cargo fail if `Cargo.lock` would change. Commit lockfile changes with the dependency change that causes them.

For the compiled-Wasm path:

```sh
stellar contract build --package nullcheck-reference-pool
cargo test --locked --features wasm-tests --test reference_wasm
cargo run --locked --example local_wasm -- target/wasm32v1-none/release/nullcheck_reference_pool.wasm 120000
```

## Repository layout

```text
nullcheck/
├── Cargo.toml                      workspace: nullcheck + fixtures/reference-pool; pins soroban-sdk =30.0.0
├── Cargo.lock                      committed; CI uses --locked
├── rust-toolchain.toml             stable + wasm32v1-none + rustfmt + clippy
├── .gitbook.yaml                   GitBook root ./docs/
├── .github/
│   ├── workflows/ci.yml            the two CI jobs
│   ├── ISSUE_TEMPLATE/             bug_report.md, feature_request.md
│   └── pull_request_template.md
├── src/
│   ├── lib.rs                      Suite, SOROBAN_SDK_VERSION, re-exports
│   ├── adapter.rs                  PoolAdapter, Capability, SorobanAdapter, helpers
│   ├── checks/                     mod.rs (CheckId, helpers) and one file per check
│   ├── conformance.rs              Vector, Conformance, ConformanceError
│   └── report.rs                   Outcome, CheckResult, Report
├── fixtures/reference-pool/        nullcheck-reference-pool (cdylib + rlib), fault-injection feature
├── tests/                          reference_native, reference_wasm, mutations, capabilities, conformance
├── examples/                       quickstart.rs, local_wasm.rs
├── docs/                           GitBook sources; SUMMARY.md is the table of contents
├── scripts/create-issues.sh        creates GitHub issues from docs/wave-issues.md
├── README.md  CONTRIBUTING.md  SECURITY.md  CHANGELOG.md  LICENSE
└── .env.example  .gitattributes  .gitignore
```

`.gitattributes` sets `* text=auto eol=lf`, so files are checked out with LF endings on every platform. This matters for `scripts/create-issues.sh`, which strips a trailing `\r` while parsing but should not need to.

## Workspace and features

The root `Cargo.toml` defines a workspace with two members, `.` (the `nullcheck` crate) and `fixtures/reference-pool`.

| Feature | Crate | Effect |
|---|---|---|
| `wasm-tests` | `nullcheck` | Compiles `tests/reference_wasm.rs` (the whole file is `#![cfg(feature = "wasm-tests")]`). Without it the file contains no tests |
| `fault-injection` | `nullcheck-reference-pool` | Adds `set_fault(code)` and the faulty branches to the contract. `nullcheck` enables it only through `[dev-dependencies]`, so mutation tests can use it, while library users and the Wasm build do not get it |

Because cargo unifies features within one build, `cargo test --workspace` and `cargo clippy --all-features` compile the fixture with `fault-injection` on. The Wasm built by `stellar contract build --package nullcheck-reference-pool` has it off, and `shipped_wasm_has_no_fault_switch` asserts that the string `set_fault` is not in the file.

The `[profile.release]` section is tuned for the fixture's Wasm size (`opt-level = "z"`, `overflow-checks = true`, `panic = "abort"`, `lto = true`, `codegen-units = 1`, `strip = "symbols"`, `debug = 0`).

## Editor and platform notes

- Any editor with rust-analyzer works. Enable `--all-features` for check-on-save if you edit `tests/reference_wasm.rs`, or the file will appear empty.
- On Windows, run the shell commands in Git Bash or PowerShell; the Rust commands are identical. Paths passed to `local_wasm` can use forward slashes.
- The first build compiles `soroban-sdk` with its test utilities and the Soroban host and takes several minutes. Set `CARGO_TARGET_DIR` to a shared location to reuse it across clones. If other builds share the machine, limit parallelism with `CARGO_BUILD_JOBS`.

## Troubleshooting setup

| Symptom | Cause | Fix |
|---|---|---|
| `error: soroban-sdk requires stellar-cli v30.0.0+ to build a contract` | `cargo build` for a contract, or `stellar contract build` with an older CLI | Upgrade stellar-cli to 30 or later and build with `stellar contract build` |
| `build the Wasm first (<path>): ...` panic in `reference_wasm` | The `.wasm` file does not exist at the expected path | Run `stellar contract build --package nullcheck-reference-pool`, or set `NULLCHECK_REFERENCE_WASM` |
| `error: the lock file needs to be updated but --locked was passed` | Dependencies changed without committing `Cargo.lock` | Run the command without `--locked` once and commit the lockfile |
| `reference_wasm` runs 0 tests | The feature is off | Add `--features wasm-tests` |
| rustup tries to install a toolchain | `rust-toolchain.toml` requests components or targets you lack | Let it finish, or run `rustup target add wasm32v1-none` |
