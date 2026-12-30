# Architecture

```
Suite (select checks, required or optional)
  -> factory() builds a fresh adapter per check (independent ledger state)
  -> capabilities gate each check (unsupported if missing)
  -> check runs against PoolAdapter -> pass / fail with expected and observed
  -> Report (coverage notes, exit code)
```

`fixtures/reference-pool` is a synthetic pool with a mock verifier and a test-only `fault-injection` feature used by
`tests/mutations.rs`. `src/conformance.rs` records runs of verifier vectors.
