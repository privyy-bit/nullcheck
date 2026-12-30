//! Run the suite against a pool Wasm you built locally.
//!
//! cargo run --example local_wasm -- <pool.wasm> <documented-ttl-ledgers>
//!
//! The contract must expose the interface documented on `SorobanAdapter` and
//! accept the mock proof rule, i.e. a test build with the verifier swapped out.
//! For a real verifier, copy this file and add `.with_prover(..)`.

use nullcheck::adapter::wasm_adapter;
use nullcheck::Suite;

fn main() {
    let mut args = std::env::args().skip(1);
    let (Some(path), Some(ttl)) = (args.next(), args.next().and_then(|t| t.parse().ok())) else {
        eprintln!("usage: local_wasm <pool.wasm> <documented-ttl-ledgers>");
        std::process::exit(2);
    };
    let wasm = match std::fs::read(&path) {
        Ok(bytes) => bytes,
        Err(e) => {
            eprintln!("cannot read {path}: {e}");
            std::process::exit(2);
        }
    };
    let report = Suite::new().run(|| wasm_adapter("local pool", "unversioned", &wasm, ttl));
    print!("{}", report.render());
    std::process::exit(report.exit_code());
}
