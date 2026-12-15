// SPDX-License-Identifier: MIT
use super::*;
use ckb_testtool::builtin::ALWAYS_SUCCESS;

fn dep(op: &packed::OutPoint) -> packed::CellDep {
    packed::CellDep::new_builder().out_point(op.clone()).build()
}

fn cell(lock: &packed::Script, ty: Option<&packed::Script>, amount: u64) -> packed::CellOutput {
    packed::CellOutput::new_builder().lock(lock.clone()).type_(ty.cloned().pack()).capacity(amount * 100_000_000).build()
}

fn program(ctx: &mut Context, module: &str, native: bool) -> packed::OutPoint {
    let original = if module == "registry" { "global-registry" } else { "lock-wrapper" };
    let image = if native { fs::read(format!("target/artifacts/{module}.elf")).unwrap() } else { file(original) };
    ctx.deploy_cell(image.into())
}

fn observe(
    ctx: &Context,
    tx: TransactionView,
    script: &packed::Script,
    role: ScriptGroupType,
    case: &str,
    expected: i8,
) -> Value {
    let result = ctx.verify_tx(&tx, BUDGET);
    let t = cost_trace::measure(ctx, &tx, script, role, BUDGET);
    eprintln!("{case} observed {:?} expected {expected}: {result:?}", t.exit_code);
    assert_eq!(t.status, "measured", "{case}: {:?}", t.unavailable_reason);
    assert_eq!(t.exit_code, Some(expected), "{case} {result:?}");
    assert_eq!(result.is_ok(), expected == 0, "{case} {result:?}");
    assert_eq!(t.stepped_cycles, t.authoritative_cycles);
    let slots = tx.data().witnesses();
    let generations: Vec<_> = t
        .vms
        .iter()
        .map(|v| {
            json!({
                "sha256":v.program_sha256,"stack_bytes":v.observed_stack_bytes,
                "touched_bytes":v.touched_guest_page_bytes,"instructions":v.instructions.values().sum::<u64>(),
                "ecalls":v.syscalls.values().sum::<u64>()
            })
        })
        .collect();
    json!({"exit":expected,"cycles":t.authoritative_cycles,"tx_bytes":tx.data().as_slice().len(),
        "script_hash":hex::encode(script.calc_script_hash().as_slice()),"generations":generations,
        "witness_vector_bytes":slots.as_slice().len(),"witness_sha256":cellscript_combine_lock::sha(slots.as_slice()),
        "witness_payload_bytes":slots.into_iter().map(|w|w.raw_data().len()).sum::<usize>()})
}

// Nonzero since and output offset prevent hashing just the funding OutPoint.
fn registry(case: &str, native: bool, expected: i8) -> Value {
    let mut ctx = Context::new_with_deterministic_rng();
    let code = program(&mut ctx, "registry", native);
    let yes = ctx.deploy_cell(ALWAYS_SUCCESS.clone());
    let ordinary = ctx.build_script_with_hash_type(&yes, ScriptHashType::Data2, Bytes::new()).unwrap();
    let point = packed::OutPoint::new([0x3a; 32].pack(), 7);
    let first = packed::CellInput::new_builder().since(9u64).previous_output(point.clone()).build();
    let offset = u64::from(case == "init-offset");
    let mut origin = ckb_hash::blake2b_256([first.as_slice(), &offset.to_le_bytes()].concat()).to_vec();
    if case == "init-wrong" {
        origin[0] ^= 1;
    }
    if case == "init-short" {
        origin.pop();
    }
    let ty = ctx.build_script_with_hash_type(&code, ScriptHashType::Data2, origin.into()).unwrap();
    let lock = |value: u8| {
        let args = [ty.calc_script_hash().as_slice(), &[value; 32]].concat();
        ordinary.clone().as_builder().args(Bytes::from(args).pack()).build()
    };
    let mut tx = TransactionBuilder::default().cell_dep(dep(&code)).cell_dep(dep(&yes)).input(first);
    let mut input_data = vec![240u8; 32];
    input_data.push(9);
    if case.starts_with("init") {
        ctx.create_cell_with_out_point(point, cell(&ordinary, None, 1000), Bytes::new());
        if offset == 1 {
            tx = tx.output(cell(&ordinary, None, 300)).output_data(Bytes::new().pack());
        }
        let mut next = vec![255u8; 32];
        if case == "init-next" {
            next[31] = 254;
        }
        if case == "init-data" {
            next.pop();
        }
        tx = tx.output(cell(&lock(u8::from(case == "init-start")), Some(&ty), 400)).output_data(Bytes::from(next).pack());
    } else {
        ctx.create_cell_with_out_point(point, cell(&lock(10), Some(&ty), 400), input_data.into());
        let mut more: Vec<(u8, u8, bool)> = vec![];
        let mut out = vec![(10u8, 240u8)];
        match case {
            "insert" | "insert-reversed" | "capacity" | "changed-tail" | "duplicate-owner" | "missing-owner" => {
                out = vec![(10, 100), (100, 240)];
                if case != "missing-owner" {
                    more.push((100, 0, false));
                }
                if case == "duplicate-owner" {
                    more.push((100, 0, false));
                }
                if case == "insert-reversed" {
                    out.reverse();
                }
            }
            "many" => {
                out = vec![(160, 240), (10, 70), (70, 160)];
                more.extend([(160, 0, false), (70, 0, false)]);
            }
            "two-intervals" => {
                more.push((240, 250, true));
                out.insert(0, (240, 250));
            }
            "overlap" => more.push((200, 250, true)),
            "gap" => out = vec![(10, 85), (90, 240)],
            "duplicate" => out.push((10, 240)),
            "dangling" => out.push((240, 250)),
            "reverse" => out = vec![(200, 100)],
            "shrink" => out = vec![(10, 200)],
            "burn" => out.clear(),
            "foreign" => {
                tx = tx.output(cell(&ordinary, Some(&ordinary), 300)).output_data(Bytes::new().pack());
            }
            _ => (),
        }
        for (start, end, config) in more {
            let point = ctx.create_cell(cell(&lock(start), config.then_some(&ty), 400), vec![end; 32].into());
            tx = tx.input(packed::CellInput::new_builder().previous_output(point).build());
        }
        for (start, end) in out {
            let mut data = vec![end; 32];
            data.push(if case == "changed-tail" || case == "update" { 8 } else { 9 });
            let mut owner = lock(start);
            if case == "changed-lock" {
                let mut args = owner.args().raw_data().to_vec();
                args[0] ^= 1;
                owner = owner.as_builder().args(Bytes::from(args).pack()).build();
            }
            tx = tx
                .output(cell(&owner, Some(&ty), if case == "capacity" || case == "update" { 390 } else { 400 }))
                .output_data(Bytes::from(data).pack());
        }
    }
    observe(&ctx, tx.build(), &ty, ScriptGroupType::Type, case, expected)
}

#[test]
fn registry_intervals() {
    let mut pairs = vec![];
    for (case, exit) in [
        ("init", 0),
        ("init-offset", 0),
        ("init-wrong", 50),
        ("init-short", 50),
        ("init-next", 57),
        ("init-data", 57),
        ("init-start", 57),
        ("update", 0),
        ("insert", 0),
        ("insert-reversed", 0),
        ("many", 0),
        ("two-intervals", 0),
        ("overlap", 51),
        ("dangling", 51),
        ("gap", 53),
        ("duplicate", 53),
        ("burn", 53),
        ("shrink", 53),
        ("foreign", 52),
        ("changed-lock", 54),
        ("capacity", 54),
        ("changed-tail", 54),
        ("missing-owner", 55),
        ("duplicate-owner", 56),
        ("reverse", -1),
    ] {
        let rust = registry(case, false, exit);
        let native = registry(case, true, exit);
        assert_eq!(rust["tx_bytes"], native["tx_bytes"]);
        assert_eq!(rust["witness_sha256"], native["witness_sha256"]);
        assert_eq!(native["generations"].as_array().unwrap().len(), 1);
        pairs.push(json!({"case":case,"reference":rust,"native":native}));
    }
    fs::write("target/registry.json", serde_json::to_string_pretty(&pairs).unwrap() + "\n").unwrap();
}

fn wrapper(case: &str, native: bool, expected: i8) -> Value {
    let mut ctx = Context::new_with_deterministic_rng();
    let code = program(&mut ctx, "wrapper", native);
    let child = if case == "child-denied" { "always-failure" } else { "always-success" };
    let program = ctx.deploy_cell(file(child).into());
    let yes = ctx.deploy_cell(ALWAYS_SUCCESS.clone());
    let registry = ctx.build_script_with_hash_type(&yes, ScriptHashType::Data2, Bytes::from_static(b"registry")).unwrap();
    let id = registry.calc_script_hash();
    let wrapped = ctx.build_script_with_hash_type(&program, ScriptHashType::Data1, Bytes::from_static(b"delegate")).unwrap();
    let mut key = wrapped.calc_script_hash().as_slice().to_vec();
    if case == "wrong-script" {
        key[0] ^= 1;
    }
    let mut args = [id.as_slice(), &key].concat();
    if case == "short-args" {
        args.pop();
    }
    let lock = ctx.build_script_with_hash_type(&code, ScriptHashType::Data2, args.into()).unwrap();
    let config = table(&[wrapped.as_slice().to_vec(), bytes(b"cfg")]);
    let payload = witness(&table(&[wrapped.as_slice().to_vec(), bytes(b"proof")]));
    let mut tx = TransactionBuilder::default().cell_dep(dep(&code)).cell_dep(dep(&yes)).cell_dep(dep(&program));
    if native && !matches!(case, "missing-engine" | "insert" | "reverse-insert") {
        let engine = ctx.deploy_cell(file("lock-wrapper").into());
        tx = tx.cell_dep(dep(&engine));
    }
    let split = matches!(
        case,
        "insert" | "reverse-insert" | "gap" | "changed" | "extra-type" | "bad-limits" | "overlap" | "dangling"
    );
    let mut old_data = vec![255u8; 32];
    old_data.extend(&config);
    let typed = split || case == "update";
    let old = ctx.create_cell(cell(&lock, typed.then_some(&registry), 700), old_data.clone().into());
    tx = tx.input(packed::CellInput::new_builder().previous_output(old).build()).witness(Bytes::from(payload).pack());
    let ordinary = registry.clone();
    if split {
        let mut middle = key.clone();
        middle[0] += 1;
        let mid = lock.clone().as_builder().args(Bytes::from([id.as_slice(), &middle].concat()).pack()).build();
        let mut first = middle.clone();
        if case == "gap" {
            first[0] -= 1;
            first[31] = 255;
        }
        if case == "bad-limits" {
            first = key.clone();
        }
        if case == "dangling" {
            middle[0] = 0;
        }
        first.extend(&config);
        let mut entries = vec![(lock.clone(), first, if case == "changed" { 690 } else { 700 }), (mid, old_data, 700)];
        if case == "reverse-insert" {
            entries.reverse();
        }
        if case == "extra-type" {
            tx = tx
                .output(cell(&ordinary, Some(&ordinary.clone().as_builder().args(Bytes::new().pack()).build()), 400))
                .output_data(Bytes::new().pack());
        }
        if case == "overlap" {
            let added = ctx.create_cell(cell(&lock, Some(&registry), 700), vec![255; 32].into());
            tx = tx.input(packed::CellInput::new_builder().previous_output(added).build());
        }
        if case == "dangling" {
            entries[1].0 = lock.clone().as_builder().args(Bytes::from([id.as_slice(), &middle].concat()).pack()).build();
        }
        for (owner, data, cap) in entries {
            tx = tx.output(cell(&owner, Some(&registry), cap)).output_data(Bytes::from(data).pack());
        }
    } else if typed {
        tx = tx.output(cell(&lock, Some(&registry), 650)).output_data(Bytes::from(old_data).pack());
    } else {
        tx = tx.output(cell(&ordinary, None, 650)).output_data(Bytes::new().pack());
        if !matches!(case, "no-range" | "short-args") {
            let start = if matches!(case, "configured" | "invalid-config") { key } else { vec![0; 32] };
            let anchor = lock.clone().as_builder().args(Bytes::from([id.as_slice(), &start].concat()).pack()).build();
            let mut data = vec![255u8; 32];
            match case {
                "outside" => data = vec![1u8; 32],
                "short-data" => {
                    data.pop();
                }
                "configured" => data.extend(config),
                "invalid-config" => data.push(0),
                _ => (),
            }
            let proof = ctx.create_cell(cell(&anchor, Some(&registry), 500), data.into());
            tx = tx.cell_dep(dep(&proof));
        }
    }
    observe(&ctx, tx.build(), &lock, ScriptGroupType::Lock, case, expected)
}

#[test]
fn wrapper_routes() {
    let mut pairs = vec![];
    for (case, exit) in [
        ("insert", 0),
        ("reverse-insert", 0),
        ("changed", 113),
        ("gap", 114),
        ("extra-type", 115),
        ("overlap", 110),
        ("dangling", 110),
        ("bad-limits", -1),
        ("short-args", -1),
        ("no-range", 116),
        ("outside", 116),
        ("short-data", 112),
        ("wrong-script", 111),
        ("unconfigured", 0),
        ("configured", 0),
        ("update", 0),
        ("invalid-config", 117),
        ("child-denied", 5),
    ] {
        let rust = wrapper(case, false, exit);
        let native = wrapper(case, true, exit);
        assert_eq!(rust["witness_sha256"], native["witness_sha256"]);
        if case == "insert" || case == "reverse-insert" {
            assert_eq!(native["generations"].as_array().unwrap().len(), 1);
        }
        pairs.push(json!({"case":case,"reference":rust,"native":native}));
    }
    let missing = wrapper("missing-engine", true, 5);
    let data = json!({"pairs":pairs,"missing_engine":missing});
    fs::write("target/wrapper.json", serde_json::to_string_pretty(&data).unwrap() + "\n").unwrap();
}

// In a real insertion the old config Lock bypasses, the asset Lock delegates
// and the registry Type verifies both outputs. All three share one transaction.
#[test]
fn joint_insertion() {
    let mut runs = vec![];
    for native in [false, true] {
        let mut ctx = Context::new_with_deterministic_rng();
        let reg = program(&mut ctx, "registry", native);
        let wrap = program(&mut ctx, "wrapper", native);
        let child = ctx.deploy_cell(file("always-success").into());
        let registry = ctx.build_script_with_hash_type(&reg, ScriptHashType::Data2, Bytes::new()).unwrap();
        let script = ctx.build_script_with_hash_type(&child, ScriptHashType::Data1, Bytes::from_static(b"joint")).unwrap();
        let key = script.calc_script_hash();
        let mut owner = |current: &[u8]| {
            let args = [registry.calc_script_hash().as_slice(), current].concat();
            ctx.build_script_with_hash_type(&wrap, ScriptHashType::Data2, args.into()).unwrap()
        };
        let anchor = owner(&[0; 32]);
        let asset = owner(key.as_slice());
        let head = cell(&anchor, Some(&registry), 500);
        let prev = ctx.create_cell(head.clone(), vec![255; 32].into());
        let funding = ctx.create_cell(cell(&asset, None, 600), Bytes::new());
        let mut tx = TransactionBuilder::default().cell_dep(dep(&reg)).cell_dep(dep(&wrap)).cell_dep(dep(&child));
        if native {
            let engine = ctx.deploy_cell(file("lock-wrapper").into());
            tx = tx.cell_dep(dep(&engine));
        }
        let proof = witness(&table(&[script.as_slice().to_vec(), bytes(b"wrapped")]));
        let tx = tx
            .input(packed::CellInput::new_builder().previous_output(prev).build())
            .input(packed::CellInput::new_builder().previous_output(funding).build())
            .witness(Bytes::new().pack())
            .witness(Bytes::from(proof).pack())
            .output(cell(&asset, Some(&registry), 500))
            .output_data(Bytes::from(vec![255; 32]).pack())
            .output(head)
            .output_data(key.as_bytes().pack())
            .build();
        let total = ctx.verify_tx(&tx, BUDGET).unwrap();
        let groups = [
            observe(&ctx, tx.clone(), &anchor, ScriptGroupType::Lock, "anchor", 0),
            observe(&ctx, tx.clone(), &asset, ScriptGroupType::Lock, "asset", 0),
            observe(&ctx, tx, &registry, ScriptGroupType::Type, "type", 0),
        ];
        assert_eq!(groups[0]["generations"].as_array().unwrap().len(), 1);
        assert_eq!(groups[1]["generations"].as_array().unwrap().len(), if native { 3 } else { 2 });
        assert_eq!(groups.iter().map(|g| g["cycles"].as_u64().unwrap()).sum::<u64>(), total);
        runs.push(json!({"native":native,"tx_bytes":groups[0]["tx_bytes"],"cycles":total,"groups":groups}));
    }
    assert_eq!(runs[0]["groups"][0]["witness_sha256"], runs[1]["groups"][0]["witness_sha256"]);
    fs::write("target/joint.json", serde_json::to_string_pretty(&runs).unwrap() + "\n").unwrap();
}
