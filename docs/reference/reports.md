# Reports and exit codes

A run produces a `Report`. `Report::render()` turns it into plain text; `is_success()`, `exit_code()` and `assert_success()` decide what the CI job does. There is no JSON or other structured output in 0.1.0; adding one is a tracked [Wave issue](../wave-issues.md). The `adapter` and `results` fields of `Report` are public, so a program can format its own output without parsing text.

## Text format

```text
nullcheck report
  adapter : <name> <v><version>
  runtime : <native | compiled-wasm>
  verifier: <verifier label>
  network : <network string>
  sdk     : soroban-sdk <sdk version>
[<outcome padded to 11>] <id> <name> (<required | optional>)
    <detail lines, only for failed and unsupported checks>
...
summary: <P> passed, <F> failed, <U> unsupported (<R> required unsupported)
coverage: <verifier coverage note>
coverage: <runtime coverage note>
result  : <OK | FAIL>
```

Details of each part:

| Part | Rule |
|---|---|
| `adapter` line | `<name>` and `<version>` are the strings in `AdapterInfo`. A `v` is inserted before the version only when the version starts with an ASCII digit, so `0.1.0` prints as `v0.1.0` and `unversioned` prints unchanged |
| `runtime`, `verifier`, `network`, `sdk` | `Runtime::label()`, `VerifierBackend::label()`, `AdapterInfo::network` and `AdapterInfo::sdk_version` |
| Check lines | One per result, in run order. The outcome label (`passed`, `failed`, `unsupported`) is left-aligned in an 11-character field inside square brackets. `required` or `optional` is the suite's setting |
| Failed detail | Three lines indented by four spaces: `invariant: <sentence>`, `expected : <text>`, `observed : <text>` |
| Unsupported detail | One line: `missing capabilities: <labels joined by ", ">` |
| `summary` | Counts of passed, failed and unsupported results. The parenthesized number counts unsupported results whose check was required |
| `coverage` lines | The verifier note, then the runtime note ([texts](../concepts.md#verifier-backends-and-coverage-lines)) |
| `result` | `OK` iff `is_success()`, otherwise `FAIL` |

The text ends with a newline. Passed checks print only their line, not their invariant.

### A passing report

See the [Quick start](../quickstart.md#3-run-the-quickstart-example) for the full bundled-fixture output.

### A failing report

Captured from the fixture with the `NO_CUSTODY` fault enabled (all eight checks fail because no custody is ever held, abbreviated here to three checks):

```text
nullcheck report
  adapter : reference-pool (bundled fixture) v0.1.0
  runtime : native
  verifier: mock verifier
  network : local soroban test env (no network access)
  sdk     : soroban-sdk 30.0.0
[failed     ] NC-ACC-001 accounting conservation (required)
    invariant: starting balances + deposits - withdrawals == pool custody, in integer base units
    expected : pool custody after deposit = 1
    observed : pool custody after deposit = 0
[failed     ] NC-DEP-001 deposit behavior (required)
    invariant: a valid deposit raises custody by exactly the amount and changes the root
    expected : pool custody = 400
    observed : pool custody = 0
[failed     ] NC-WDR-001 withdrawal behavior (required)
    invariant: a valid withdrawal pays exactly the amount and marks the note used
    expected : withdraw succeeds
    observed : withdraw rejected: contract error: Error(Contract, #7)
...
summary: 0 passed, 8 failed, 0 unsupported (0 required unsupported)
coverage: proof checks use a mock verifier; real proof verification is NOT covered
coverage: native Rust execution; the compiled Wasm is NOT exercised
result  : FAIL
```

`Error(Contract, #7)` is the fixture's `InsufficientPool` error: the withdrawal could not be paid because custody was never funded. Error numbers are the contract's own; map them through your contract's error enum.

### An unsupported report

```text
[unsupported] NC-TTL-001 storage TTL lifetime (required)
    missing capabilities: ttl-advance
...
summary: 6 passed, 0 failed, 2 unsupported (2 required unsupported)
result  : FAIL
```

## Success and exit status

| Method | Behavior |
|---|---|
| `failed()` | All results with outcome `Failed`: always a CI failure |
| `required_unsupported()` | Results that are `Unsupported` and required: also a CI failure |
| `is_success()` | `failed()` and `required_unsupported()` are both empty |
| `exit_code()` | `0` when `is_success()`, else `1` |
| `assert_success()` | Panics with `nullcheck failed` and the rendered report when not successful |

| Situation | `is_success()` | `exit_code()` |
|---|---|---|
| All selected checks passed | true | 0 |
| An optional check is `unsupported`, everything else passed | true | 0 |
| A required check is `unsupported` | false | 1 |
| Any check `failed`, required or optional | false | 1 |
| Suite with no checks | true | 0 |

The example binaries add their own statuses: `local_wasm` exits `2` for a missing or unparseable argument (`usage: local_wasm <pool.wasm> <documented-ttl-ledgers>`) and for a Wasm file it cannot read (`cannot read <path>: <error>`).

## What is, and is not, in the output

In the output: adapter name and version, runtime, verifier backend, network string, SDK version, check ids, names, invariants, `expected` and `observed` strings built from public values (balances, counts, flags, event field names, TTL numbers, the first four bytes of a root), the `Rejection` text from the contract (host and contract error codes).

Never in the output: note secrets, nullifiers or commitments, raw event bytes. `Note`'s `Debug` prints `Note { <redacted> }` and `PublicEvent`'s `Debug` omits `raw`. Failure text for an event that contained a secret says `(value withheld)`.

Not under Nullcheck's control: anything your adapter or contract prints, and the standard panic message of an unexpected panic (the report only carries a generic sentence, but the panic hook writes the detailed message to standard error).

## Parsing the text

The format is stable by convention and used in documentation samples, but it is not a versioned schema. If you must parse it, key off the prefix of check lines (`[passed`, `[failed`, `[unsupported`) and the final `result  :` line, or better, read the exit status. For anything richer, call the library and inspect `Report::results`:

```rust
let report = nullcheck::Suite::new().run(my_pool);
for r in &report.results {
    if let nullcheck::Outcome::Failed { expected, observed } = &r.outcome {
        eprintln!("{} {} expected={expected} observed={observed}", r.id, r.name);
    }
}
std::process::exit(report.exit_code());
```
