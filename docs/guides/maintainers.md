# Pool maintainers: add Nullcheck to CI

1. Add `nullcheck` as a dev-dependency and write an adapter for your pool, or use `SorobanAdapter` with the entry points
   `init`, `deposit`, `withdraw`, `root`, `is_known_root` and `is_spent`.
2. Give the adapter a prover that builds a valid proof for your test notes, and declare its capabilities.
3. Run the suite from `cargo test`:

   ```rust
   let report = nullcheck::Suite::new().run(my_adapter);
   report.assert_success();
   ```

4. For compiled-Wasm coverage, build your contract with `stellar contract build` and register the Wasm in the adapter.
   See `examples/local_wasm.rs`.

Use synthetic notes and accounts only. Reports never print note secrets or raw event bytes.
