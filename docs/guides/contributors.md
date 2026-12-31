# Contributors: from first clone to merged pull request

This guide is the route a contributor takes: set up, pick a task, make a change of one of the common kinds, verify it, and open the pull request. The technical detail for each kind of change lives in the [developer guide](../developer/setup.md); the rules for pull requests are repeated in [Contributing](../project/contributing.md).

## 1. Set up and get a green baseline

```sh
git clone https://github.com/privyy-bit/nullcheck
cd nullcheck
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --locked
cargo run --locked --example quickstart
```

All four must pass before you change anything. The first build compiles the Soroban host and takes several minutes; later builds are incremental. The compiled-Wasm job additionally needs stellar-cli 30 or later; see [Setup](../developer/setup.md).

## 2. Pick a task

Open tasks are written in [Wave issues](../wave-issues.md), each sized for one contributor in about a week, with context, affected files, acceptance criteria and a test command. They are mirrored as GitHub issues. Comment on the issue before you start so work is not duplicated. Pull request descriptions must say `Closes #<issue>` so the task is tracked.

You can also fix bugs or documentation errors without an issue. If you find a mismatch between the documentation and the code, correct whichever is wrong in the same pull request.

## 3. Know the repository

| Path | Contents |
|---|---|
| `src/lib.rs` | `Suite`, the runner that applies capability gating and builds a `Report` |
| `src/adapter.rs` | `PoolAdapter`, `Capability`, `Runtime`, `VerifierBackend`, `SorobanAdapter`, helpers `reference_native` and `wasm_adapter` |
| `src/checks/` | one file per check plus `mod.rs` with `CheckId` and shared helpers |
| `src/report.rs` | `Outcome`, `CheckResult`, `Report`, plain-text rendering and exit codes |
| `src/conformance.rs` | `Vector`, `Conformance`, `ConformanceError` |
| `fixtures/reference-pool/` | synthetic pool contract and its `fault-injection` feature |
| `tests/` | native, Wasm, capability, conformance and mutation tests |
| `examples/` | `quickstart` and `local_wasm` |
| `docs/` | this GitBook (`.gitbook.yaml` sets the root to `./docs/`) |
| `scripts/create-issues.sh` | creates GitHub issues from `docs/wave-issues.md` |

## 4. Common kinds of change

### Add a check

Follow [Adding a check](../developer/adding-a-check.md). In short, every check needs a stable id (`NC-XXX-NNN`), an invariant sentence, declared required capabilities, a pass test on the fixture, and a mutation test that shows a fault is caught. It must run on a fresh adapter and must never print note secrets or raw event bytes.

### Add a fault mode to the fixture

A fault is a `u32` constant in `fixtures/reference-pool/src/lib.rs` (`pub mod fault`), read by the contract through its private `fault(&env)` function, which only reads storage when the `fault-injection` feature is on. Add the constant, add the faulty branch, and write a test in `tests/mutations.rs` using the `faulty(code)` and `failed_ids(code)` helpers. The shipped Wasm must not gain a switch: `tests/reference_wasm.rs` fails if the string `set_fault` appears in it.

### Add or extend an adapter

If you add a new bundled adapter or a builder option, document the capabilities it declares and the verifier backend it reports. Never declare a capability the adapter does not implement. See [Writing an adapter](custom-adapter.md) and the [adapter reference](../reference/adapter.md). A new required method on `PoolAdapter` breaks every external adapter; prefer a provided method with a default implementation, as `make_note` has.

### Change the report

Report text is a public interface (people grep CI logs for it). Keep the line formats stable unless the change is the point of the pull request, update the sample in the README and in [Quick start](../quickstart.md), and describe the change in the changelog. A tracked task proposes a test that compares the README sample with the real output.

### Improve documentation

Every statement should be backed by code or by a command you ran. State limitations plainly and positively, do not compare with other projects, and keep relative links valid: GitBook builds from `docs/` only, so a link to a file outside `docs/` must be an absolute GitHub URL.

## 5. Verify

Before opening the pull request run the same commands as the CI jobs:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --locked
cargo run --locked --example quickstart
# only if you changed the fixture, adapter or Wasm-related code (needs stellar-cli 30+):
stellar contract build --package nullcheck-reference-pool
cargo test --locked --features wasm-tests --test reference_wasm
```

## 6. Open the pull request

- Use Conventional Commits for messages and titles: `feat:`, `fix:`, `test:`, `docs:`, `ci:`, `chore:`; the task titles in `docs/wave-issues.md` follow the same style, for example `feat(checks): ...`.
- Say `Closes #<issue>` in the description.
- Describe what you ran. For a check, include the report line before and after, and the mutation that proves it fails.
- Pin any dependency you add by reading its current version from crates.io; do not invent version numbers.
- No network access in tests, no secrets, no `.env` files, testnet and local only.

Security-relevant findings should go through [the security policy](../project/security.md) rather than a public issue.

## Writing issues for the Wave

Maintainers add tasks to `docs/wave-issues.md`, and `scripts/create-issues.sh` turns each `## ` section into a GitHub issue. The script is strict, so keep this layout for every section:

```text
## type(scope): imperative title

- Complexity: Trivial | Medium | High
- Type: feature | test | docs | ...

### Summary
...
### Acceptance Criteria
...
### Tech Stack
...
```

Rules enforced by the script: the `## ` line is the issue title and the de-duplication key (an issue with the same title, open or closed, is skipped); `Complexity` must be `trivial`, `medium` or `high` (case-insensitive); `Type` must be present and becomes a `type:<value>` label; the three `###` headings must each appear on a line of their own; `## ` lines inside code fences are ignored; `scripts/create-issues.sh --dry-run` lists what would be created without calling `gh`. Complexity maps to Wave points: Trivial 100, Medium 150, High 200.
