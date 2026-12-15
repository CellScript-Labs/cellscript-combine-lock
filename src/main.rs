// SPDX-License-Identifier: MIT
use camino::Utf8Path;
use cellscript_combine_lock::{compile, sha};
use serde_json::json;
use std::fs;

fn main() {
    let mut report = compile("combine", Utf8Path::new("target/artifacts"), Default::default());
    for entry in ["registry", "wrapper"] {
        report[entry] = compile(entry, Utf8Path::new("target/artifacts"), Default::default());
    }
    for name in [
        "global-registry",
        "lock-wrapper",
        "oracle",
        "port",
        "adapter",
        "example",
        "auth",
        "secp256k1_data",
        "always-success",
        "always-failure",
    ] {
        let program = fs::read(format!("target/reference/{name}")).unwrap();
        report["reference"][name] = json!({
            "bytes":program.len(), "sha256":sha(&program), "data_hash":hex::encode(ckb_hash::blake2b_256(&program))
        });
    }
    assert_eq!(report["reference"]["adapter"]["data_hash"], report["trusted_verifier"]["code_hash"]);
    assert_eq!(report["reference"]["auth"]["data_hash"], "d40cce7fdff824f6317b310994f5887369d7ea49934d3d7ad7a227c4e54fdced");
    fs::write("target/compiler.json", serde_json::to_string_pretty(&report).unwrap() + "\n").unwrap();
}
