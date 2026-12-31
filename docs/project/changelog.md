# Changelog

All notable changes are documented here. Format follows
[Keep a Changelog](https://keepachangelog.com/) and the project uses
[Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added
- `PoolAdapter` trait, capability declarations, and `SorobanAdapter` for native
  and compiled-Wasm pools, with a pluggable prover, event schema and capabilities.
- Eight checks: accounting conservation, deposit, withdrawal, rejected proof
  input, note and root lifecycle, public event schema, storage TTL lifetime and
  archived state restoration.
- Report with passed / failed / unsupported outcomes, required-check semantics,
  coverage notes and a CI exit code.
- `Conformance` gate: a report can name verifier vectors only after running them.
- Synthetic reference pool with a mock verifier, and mutation tests that inject
  faults behind a test-only feature.
- `quickstart` and `local_wasm` examples; native and compiled-Wasm CI jobs.
- Documentation site (GitBook, `docs/`): quick start, concepts and glossary, guides for pool
  maintainers, CI engineers, security reviewers and contributors, a full adapter walkthrough,
  API, check, adapter, report, fixture and configuration references, security and scope,
  compatibility, limitations, FAQ, troubleshooting and a developer guide.

### Fixed
- `CONTRIBUTING.md` linked to a non-existent `docs/ISSUES.md`; it now links to
  `docs/wave-issues.md`.
