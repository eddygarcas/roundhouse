//! `ActionDispatch::RequestBody#read(length)` answers what `StringIO`
//! (Rack's input) answers, read for read, on ASCII, multibyte and empty
//! bodies. Run under CRuby against the runtime file itself, so the
//! contract is checked twice: once on `StringIO`, which proves the
//! expected values, and once on the runtime class. The native run is
//! `tests/request_body_read_length_spinel.rs`.

#[path = "support/request_body_read_length.rs"]
mod contract;

use std::path::Path;
use std::process::Command;

fn run(make: &str) -> std::process::Output {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = format!(
        "# encoding: utf-8\nrequire \"stringio\"\nrequire {:?}\n{}\n{}",
        root.join("runtime/ruby/action_dispatch/request.rb").display().to_string(),
        contract::SOURCE,
        contract::assertions(make)
    );
    Command::new("ruby").arg("-e").arg(script).output().expect("ruby is on PATH")
}

fn assert_contract(make: &str) {
    let out = run(make);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success() && stdout.contains("request body read contract passed"),
        "{make}:\n=== stdout ===\n{stdout}\n=== stderr ===\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn string_io_answers_the_expected_reads() {
    assert_contract("StringIO.new");
}

#[test]
fn the_runtime_request_body_reads_as_string_io_does() {
    assert_contract("ActionDispatch::RequestBody.new");
}
