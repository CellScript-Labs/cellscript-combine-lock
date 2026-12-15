// SPDX-License-Identifier: MIT
#[allow(dead_code)]
#[rustfmt::skip]
#[path = "../.deps/cellscript/tests/support/cost_measurement.rs"]
mod cost_measurement;
#[rustfmt::skip]
#[path = "../.deps/cellscript/tests/support/cost_trace.rs"]
mod cost_trace;
#[path = "support/policy.rs"]
mod policy;

use ckb_testtool::{
    ckb_script::ScriptGroupType,
    ckb_types::{
        bytes::Bytes,
        core::{ScriptHashType, TransactionBuilder, TransactionView},
        packed,
        prelude::*,
    },
    context::Context,
};
use policy::*;
use serde_json::{Value, json};
use std::fs;

const BUDGET: u64 = 100_000_000;

fn file(name: &str) -> Vec<u8> {
    fs::read(if name == "native" { "target/artifacts/combine.elf".into() } else { format!("target/reference/{name}") })
        .unwrap()
}
fn hash(name: &str) -> [u8; 32] {
    ckb_hash::blake2b_256(file(name))
}

#[derive(Default, Clone)]
struct Case {
    choices: Vec<Vec<u8>>,
    tokens: Vec<Vec<u8>>,
    route: u16,
    suffix: Vec<u8>,
    short: bool,
    bad_config: bool,
    corrupt: bool,
    nested: bool,
    type_hash: bool,
    kind: u8,
    arg_len: usize,
    tamper_adapter: bool,
    omit: &'static str,
    reverse: bool,
    second: bool,
    group_two: bool,
}
fn cases() -> Vec<(&'static str, Case, i8)> {
    let a = Case { choices: vec![vec![0]], tokens: vec![vec![]], kind: 2, ..Default::default() };
    let b = Case { choices: vec![vec![0, 0, 0]], tokens: vec![vec![]; 3], ..a.clone() };
    vec![
        ("single", a.clone(), 0),
        ("repeated", b.clone(), 0),
        ("failing-child", Case { choices: vec![vec![1]], ..a.clone() }, 84),
        ("late-failure", Case { choices: vec![vec![0, 0, 1]], ..b.clone() }, 84),
        ("first-failure", Case { choices: vec![vec![1, 0, 0]], ..b.clone() }, 84),
        ("second-route", Case { choices: vec![vec![1], vec![0]], route: 1, ..a.clone() }, 0),
        ("unused-invalid-reference", Case { choices: vec![vec![0], vec![3]], ..a.clone() }, 0),
        ("empty-route", Case { choices: vec![vec![]], tokens: vec![], ..a.clone() }, 0),
        ("no-routes", Case { choices: vec![], ..a.clone() }, 83),
        ("wrong-config-digest", Case { corrupt: true, ..a.clone() }, 86),
        ("malformed-committed-config", Case { bad_config: true, ..a.clone() }, 80),
        ("short-lock-args", Case { short: true, ..a.clone() }, -1),
        ("suffix", Case { suffix: vec![4, 2, 8], ..a.clone() }, 0),
        ("route-outside", Case { route: 1, ..a.clone() }, 83),
        ("route-max", Case { route: u16::MAX, ..a.clone() }, 83),
        ("child-outside", Case { choices: vec![vec![2]], ..a.clone() }, 82),
        ("absent-inner", Case { tokens: vec![], ..a.clone() }, 85),
        ("short-inner-vector", Case { tokens: vec![vec![], vec![]], ..b.clone() }, 85),
        ("extra-inner", Case { tokens: vec![vec![], vec![9, 10]], ..a.clone() }, 0),
        ("long-inner", Case { tokens: vec![vec![7; 4097]], ..a.clone() }, 0),
        ("missing-child", Case { omit: "always-success", ..a.clone() }, 1),
        ("long-child-args", Case { arg_len: 4097, ..a.clone() }, 0),
        ("nonzero-route-high-byte", Case { choices: vec![vec![0]; 257], route: 256, ..a.clone() }, 0),
        ("invalid-first-reference-and-missing-inner", Case { choices: vec![vec![3]], tokens: vec![], ..a.clone() }, 82),
        ("fail-before-late-missing-inner", Case { choices: vec![vec![1, 0]], ..a.clone() }, 84),
        ("data", Case { kind: 0, ..a.clone() }, 0),
        ("type", Case { type_hash: true, kind: 1, ..a.clone() }, 0),
        ("wrong-hash-type", Case { kind: 4, ..a.clone() }, 81),
        ("permuted-dependencies", Case { reverse: true, ..a.clone() }, 0),
        ("second-lock-group", Case { second: true, ..a.clone() }, 0),
        ("two-inputs", Case { group_two: true, ..a.clone() }, 0),
        ("nested", Case { nested: true, ..a.clone() }, 0),
        ("nested-failure", Case { nested: true, choices: vec![vec![1]], ..a.clone() }, 84),
    ]
}
fn fixture(case: &Case, mode: &str) -> (Context, TransactionView, packed::Script) {
    let mut ctx = Context::new_with_deterministic_rng();
    let deploy = |c: &mut Context, n: &str| c.deploy_cell(file(n).into());
    let parent = deploy(&mut ctx, mode);
    let yes = deploy(&mut ctx, "always-success");
    let code = if case.type_hash {
        ctx.build_script_with_hash_type(&yes, ScriptHashType::Type, Bytes::new()).unwrap().code_hash().as_slice().to_vec()
    } else {
        hash("always-success").to_vec()
    };
    let nodes = [child(&code, case.kind, &vec![0x2a; case.arg_len]), child(&hash("always-failure"), 2, &[])];
    let mut spec = config(&nodes, &case.choices);
    let mut raw = payload(&spec, case.route, &case.tokens);
    if case.nested {
        spec = config(&[child(&hash("port"), 2, &ckb_hash::blake2b_256(&spec))], &[vec![0]]);
        raw = payload(&spec, 0, &[raw]);
    }
    if case.bad_config {
        spec[0] ^= 1;
        raw = payload(&spec, case.route, &case.tokens);
    }
    let mut args = ckb_hash::blake2b_256(&spec).to_vec();
    if case.corrupt {
        args[0] ^= 1;
    }
    if case.short {
        args.pop();
    }
    args.extend_from_slice(&case.suffix);
    let lock = ctx.build_script_with_hash_type(&parent, ScriptHashType::Data2, args.into()).unwrap();
    let harmless = ctx.build_script_with_hash_type(&yes, ScriptHashType::Data2, Bytes::new()).unwrap();
    let mut names = vec![mode, "always-success", "always-failure"];
    if case.nested && mode != "port" {
        names.push("port");
    }
    if mode == "native" {
        names.push("adapter");
    }
    if case.reverse {
        names.reverse();
    }
    let mut tx = TransactionBuilder::default();
    for n in names.into_iter().filter(|n| *n != case.omit) {
        let op = if n == "adapter" && case.tamper_adapter {
            let mut data = file("adapter");
            data[8] ^= 1;
            ctx.deploy_cell(data.into())
        } else {
            deploy(&mut ctx, n)
        };
        tx = tx.cell_dep(packed::CellDep::new_builder().out_point(op).build());
    }
    let mut locks = vec![(lock.clone(), witness(&raw))];
    if case.second {
        locks.insert(0, (harmless.clone(), vec![]));
    }
    if case.group_two {
        locks.push((lock.clone(), vec![10]));
    }
    const FUND: u64 = 1000 * 100_000_000;
    let total = locks.len() as u64 * FUND;
    for (i, (actor, raw)) in locks.into_iter().enumerate() {
        let op = packed::OutPoint::new([42; 32].pack(), i as u32);
        let source = packed::CellOutput::new_builder().capacity(FUND).lock(actor).build();
        ctx.create_cell_with_out_point(op.clone(), source, Bytes::new());
        tx = tx.input(packed::CellInput::new_builder().previous_output(op).build()).witness(Bytes::from(raw).pack());
    }
    let dest = packed::CellOutput::new_builder().capacity(total - 100_000).lock(harmless).build();
    (ctx, tx.output(dest).output_data(Bytes::new().pack()).build(), lock)
}
fn execute(case: &Case, mode: &str) -> Value {
    let (ctx, tx, lock) = fixture(case, mode);
    let r = ctx.verify_tx(&tx, BUDGET);
    let trace = cost_trace::measure(&ctx, &tx, &lock, ScriptGroupType::Lock, BUDGET);
    assert_eq!(trace.status, "measured", "{mode} {:?} {r:?}", trace.unavailable_reason);
    assert_eq!(trace.stepped_cycles, trace.authoritative_cycles);
    let exit = trace.exit_code.unwrap();
    assert_eq!(trace.vms[0].vm_version, 2);
    assert_eq!(exit == 0, r.is_ok());
    let v = &trace.vms[0];
    assert_eq!(v.program_sha256, cellscript_combine_lock::sha(&file(mode)));
    let stack = trace.vms.iter().map(|v| v.observed_stack_bytes).max().unwrap();
    let touched = trace.vms.iter().map(|v| v.touched_guest_page_bytes).sum::<u64>();
    json!({"exit":exit,"cycles":trace.authoritative_cycles,"total":r.ok(),"vms":trace.vms.len(),"bytes":tx.data().as_slice().len(),
           "witness_vector_bytes":tx.data().witnesses().as_slice().len(),
           "witness_payload_bytes":tx.data().witnesses().into_iter().map(|w| w.raw_data().len()).sum::<usize>(),
           "instructions":trace.vms.iter().map(|v|v.instructions.values().sum::<u64>()).sum::<u64>(),
           "ecalls":trace.vms.iter().map(|v|v.syscalls.values().sum::<u64>()).sum::<u64>(),
           "max_vm_touched":trace.vms.iter().map(|v|v.touched_guest_page_bytes).max().unwrap(),
           "parent_stack":v.observed_stack_bytes,"parent_touched":v.touched_guest_page_bytes,"max_vm_stack":stack,"sum_vm_touched":touched,
           "args_sha256":cellscript_combine_lock::sha(&lock.args().raw_data()), "witness_sha256":cellscript_combine_lock::sha(tx.data().witnesses().as_slice())})
}
#[test]
fn paired() {
    let mut rows = vec![];
    for (name, c, expected) in cases() {
        let reference = execute(&c, "port");
        let native = execute(&c, "native");
        eprintln!(
            "{name} {} vs {} [wanted {expected}] cycles {} vs {}",
            reference["exit"], native["exit"], reference["cycles"], native["cycles"]
        );
        assert_eq!(reference["witness_sha256"], native["witness_sha256"]);
        assert_eq!(reference["args_sha256"], native["args_sha256"]);
        assert_eq!(reference["exit"], expected, "{name}");
        assert_eq!(native["exit"], expected, "{name}");
        rows.push(json!({"name":name,"reference":reference,"native":native}));
    }
    fs::write("target/results.json", serde_json::to_string_pretty(&rows).unwrap() + "\n").unwrap();
}
#[test]
fn old_runtime() {
    let (_, c, _) = cases().remove(0);
    let (ctx, tx, _) = fixture(&c, "oracle");
    let reason = ctx.verify_tx(&tx, BUDGET).unwrap_err();
    assert!(format!("{reason:?}").contains("InvalidEcall(2101)"), "{reason:?}");
}

#[test]
fn exact_shim_identity() {
    let (_, base, _) = cases().remove(0);
    for case in [Case { omit: "adapter", ..base.clone() }, Case { tamper_adapter: true, ..base.clone() }] {
        let result = execute(&case, "native");
        assert_eq!(result["exit"], 5);
        assert_eq!(result["vms"], 1);
    }
}

#[path = "support/registry.rs"]
mod registry;
