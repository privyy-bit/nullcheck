# Reports and exit codes

`Report::render()` prints the adapter (runtime and verifier backend), one line per check with its id, outcome and, on failure,
the invariant with expected and observed public values, then coverage lines.

| Method | Behaviour |
|---|---|
| `is_success()` | true if no required check failed or was unsupported |
| `exit_code()` | 0 on success, 1 otherwise |
| `assert_success()` | panics with the rendered report, for `cargo test` |

Failure text never includes note secrets or raw event bytes.
