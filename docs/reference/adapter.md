# Adapter and capabilities

The `PoolAdapter` trait is implemented by `SorobanAdapter`, which wraps a contract registered in a fresh `Env`
(`Runtime::Native` or `Runtime::Wasm`). It exposes `info()`, `capabilities()`, and the operations the checks use.

`SorobanAdapter` calls `init`, `deposit`, `withdraw`, `root`, `is_known_root` and `is_spent`. Pools with other entry points
implement `PoolAdapter` directly (configurable names are a [Wave issue](wave-issues.md)).

Verifier backends: the mock verifier of the fixture, or a confirmed backend, which a report may name only after `Conformance`
has run the vectors. See `src/conformance.rs`.
