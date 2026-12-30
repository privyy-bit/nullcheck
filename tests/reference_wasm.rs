//! Compiled-Wasm run. Build the fixture first (needs stellar-cli 30 or later):
//!
//!   stellar contract build --package nullcheck-reference-pool
//!
//! Then: cargo test --features wasm-tests --test reference_wasm
//!
//! Set `NULLCHECK_REFERENCE_WASM` to load the file from somewhere else.
#![cfg(feature = "wasm-tests")]

use std::path::{Path, PathBuf};

use nullcheck::adapter::{wasm_adapter, Runtime};
use nullcheck::{Outcome, Suite};

fn wasm() -> Vec<u8> {
    let path = std::env::var_os("NULLCHECK_REFERENCE_WASM")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let root = Path::new(env!("CARGO_MANIFEST_DIR"));
            let target = std::env::var_os("CARGO_TARGET_DIR")
                .map(|d| root.join(d))
                .unwrap_or_else(|| root.join("target"));
            target.join("wasm32v1-none/release/nullcheck_reference_pool.wasm")
        });
    std::fs::read(&path)
        .unwrap_or_else(|e| panic!("build the Wasm first ({}): {e}", path.display()))
}

#[test]
fn compiled_wasm_fixture_passes_every_required_check() {
    let bytes = wasm();
    let report = Suite::new().run(|| {
        wasm_adapter(
            "reference-pool (compiled wasm)",
            env!("CARGO_PKG_VERSION"),
            &bytes,
            nullcheck_reference_pool::TTL_EXTEND_TO,
        )
    });
    println!("{}", report.render());
    assert_eq!(report.adapter.runtime, Runtime::Wasm);
    assert!(report.results.iter().all(|r| r.outcome == Outcome::Passed));
    report.assert_success();
}

#[test]
fn shipped_wasm_has_no_fault_switch() {
    let bytes = wasm();
    assert!(!bytes.windows(9).any(|w| w == b"set_fault"));
}
