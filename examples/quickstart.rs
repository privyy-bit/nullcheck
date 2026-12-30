//! Run every check against the bundled fixture and exit non-zero on failure.
//!
//! cargo run --example quickstart

fn main() {
    let report = nullcheck::Suite::new().run(nullcheck::adapter::reference_native);
    print!("{}", report.render());
    std::process::exit(report.exit_code());
}
