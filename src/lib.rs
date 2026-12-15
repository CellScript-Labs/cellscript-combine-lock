// SPDX-License-Identifier: MIT
use camino::Utf8Path;
use cellscript::{CompileEntryScope, CompileOptions, CompilerDiagnostics, ExecutableSurfacePolicy};
use cellscript_artifact_checker::{CheckerBudgets, check_bundle};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::fs;

pub fn sha(data: &[u8]) -> String {
    hex::encode(Sha256::digest(data))
}

pub fn compile(src: &str, dir: &Utf8Path, diagnostics: CompilerDiagnostics) -> Value {
    fs::create_dir_all(dir).unwrap();
    let elf = dir.join(format!("{src}.elf"));
    let program = cellscript::compile_path_with_executable_surface_policy(
        src,
        CompileOptions {
            diagnostics,
            target: Some("riscv64-elf".into()),
            target_profile: Some("ckb".into()),
            ..Default::default()
        },
        Some(if src == "registry" {
            CompileEntryScope::Action("verify".into())
        } else {
            CompileEntryScope::Lock("unlock".into())
        }),
        ExecutableSurfacePolicy::DenyFailClosed,
    )
    .unwrap_or_else(|e| panic!("{e:?}"));
    program.validate().unwrap();
    program.write_to_path(&elf).unwrap();
    let meta = program.default_metadata_path(&elf);
    program.write_metadata_to_path(&meta).unwrap();
    let (record, map) = program.write_verified_artifact_sidecars(&elf).unwrap().unwrap();
    let checked = check_bundle(
        &fs::read(&elf).unwrap(),
        &fs::read(&meta).unwrap(),
        &fs::read(record).unwrap(),
        &fs::read(map).unwrap(),
        &CheckerBudgets::default(),
    )
    .unwrap();
    assert!(!checked.semantic_equivalence_claimed);
    let strict = cellscript::proof_plan::soundness::check_metadata(&program.metadata, true);
    assert_eq!(strict.issue_count, 0, "{:?}", strict.issues);
    let plan = &program.metadata.runtime.proof_plan;
    if src != "combine" {
        let meta = serde_json::to_value(&program.metadata).unwrap();
        let external = meta["runtime"]["trusted_external_verifiers"].as_array().map_or(&[][..], Vec::as_slice);
        assert_eq!(external.len(), usize::from(src == "wrapper"));
        assert_eq!(plan.iter().filter(|p| p.status == "trusted-external").count(), external.len());
        for proof in plan {
            assert_eq!(proof.codegen_coverage_status, "covered");
            assert!(proof.on_chain_checked);
        }
        if src == "wrapper" {
            assert_eq!(external[0]["compiler_proves_internal_semantics"], false);
            assert_eq!(
                external[0]["code_hash"],
                hex::encode(ckb_hash::blake2b_256(fs::read("target/reference/lock-wrapper").unwrap()))
            );
        }
        return json!({"elf_sha256":sha(&program.artifact_bytes),"elf_bytes":program.artifact_bytes.len(),
            "proof_records":plan.len(),"strict_issues":strict.issue_count,"trusted_verifiers":external,
            "semantic_equivalence_claimed":checked.semantic_equivalence_claimed});
    }
    assert!(plan.iter().any(|p| p.feature == "combine::policy::CombineError::UnlockFailed"));
    for feature in
        ["source-cell-dep:CellDep#$for_index", "source-cell-dep:CellDep#$adapter", "spawn-wait-checked:CellDep#$adapter"]
    {
        assert!(plan.iter().any(|p| p.feature == feature), "missing {feature}");
    }
    assert_eq!(plan.iter().filter(|p| p.status == "trusted-external").count(), 1);
    for p in plan {
        assert_eq!(p.codegen_coverage_status, "covered");
        if p.category == "failure-abi" {
            assert!(p.feature.starts_with("combine::policy::CombineError::"));
            assert_eq!(p.status, "checked");
            assert!(p.on_chain_checked);
        } else {
            assert!(p.status == "trusted-external" || (p.status == "ckb-runtime" && p.on_chain_checked));
        }
    }
    let metadata = serde_json::to_value(&program.metadata).unwrap();
    let [verifier] = metadata["runtime"]["trusted_external_verifiers"].as_array().unwrap().as_slice() else {
        panic!("one adapter")
    };
    assert_eq!(verifier["scope"], "helper:run");
    assert_eq!(verifier["compiler_proves_internal_semantics"], false);
    assert_eq!(verifier["operation"], "spawn-wait");
    assert_eq!(metadata["locks"][0]["effects"]["process_ops"], json!(["spawn", "wait"]));
    assert_eq!(metadata["locks"][0]["ckb_script_group"]["group_kind"], "lock");
    let [action] = program.metadata.locks.as_slice() else { panic!("expected one Lock") };
    assert_eq!(action.name, "unlock");
    json!({
        "compiler": include_str!("../compiler.rev").trim(),
        "upstream": include_str!("../upstream.rev").trim(),
        "source_sha256":sha(&fs::read("combine/src/main.cell").unwrap()),
        "elf_sha256":sha(&program.artifact_bytes), "elf_bytes":program.artifact_bytes.len(),
        "strict_issues":strict.issue_count,
        "proof_records":plan.len(),
        "covered_runtime_features": plan.iter().map(|p| &p.feature).collect::<Vec<_>>(),
        "checker": {
            "version":checked.checker_version,
            "binding":checked.binding_verification,
            "structural":checked.structural_verification,
            "lowering_record":checked.lowering_record_verification,
            "typed_semantics":checked.typed_semantics_verification,
            "ckb_vm_evidence":checked.ckb_vm_evidence,
            "chain_evidence":checked.chain_evidence,
        },
        "proof_plan_sha256":sha(&serde_json::to_vec(plan).unwrap()),
        "effects":action.effects,
        "trusted_verifier":verifier,
        "semantic_equivalence_claimed":checked.semantic_equivalence_claimed,
    })
}
