// SPDX-License-Identifier: MIT
//! Recover nested signatures, rebuild commitments and replay every signed path.
//! Adapted from the MIT iCKB and Unique Cell local replay utilities, see NOTICE.md.
use super::*;
use cost_measurement::{CycleObservation, measure_group};
#[allow(dead_code)]
#[rustfmt::skip]
#[path = "../../.deps/cellscript/tests/support/cost_measurement.rs"]
mod cost_measurement;
use secp256k1::ecdsa::{RecoverableSignature, RecoveryId};

pub(super) fn unpack(raw: &Value) -> Result<packed::Transaction> {
    Ok(serde_json::from_value::<ckb_jsonrpc_types::Transaction>(raw.clone())?.into())
}

pub(super) fn insert(vm: &mut Vm, raw: &Value, receipt: &Value) -> Result<packed::Transaction> {
    let tx = unpack(raw)?;
    let hash = tx.calc_tx_hash();
    ensure!(receipt["tx_hash"] == hex0x(hash.as_slice()));
    for (i, cell) in tx.raw().outputs().into_iter().enumerate() {
        let out = packed::OutPoint::new(hash.clone(), u32::try_from(i)?);
        ensure!(vm.get_cell(&out).is_none());
        let data = tx.raw().outputs_data().get(i).context("output data")?.raw_data();
        vm.create_cell_with_out_point(out, cell, data);
    }
    Ok(tx)
}

use ckb_testtool::{ckb_chain_spec::ChainSpec, ckb_script::ScriptGroupType, context::Context as Vm};
use ckb_types::core::{BlockBuilder, HeaderView, TransactionView};

const LIMIT: u64 = 100_000_000;

fn genesis(root: &Path, network: &Value, run: &Value) -> Result<Vm> {
    let path = root.join(".deps/ckb/test/template/specs/integration.toml");
    let resource = serde_json::from_value(json!({"file":path}))?;
    let genesis =
        ChainSpec::load_from(&resource).and_then(|spec| spec.build_genesis()).map_err(|e| anyhow::anyhow!(e.to_string()))?;
    ensure!(network == &json!({"chain_id":"ckb_integration_test","genesis_hash":hex0x(genesis.hash().as_slice())}));
    let mut vm = Vm::new_with_deterministic_rng();
    let transactions = genesis.transactions();
    ensure!(transactions.len() == 2);
    for (i, tx) in transactions.iter().enumerate() {
        let hash = hex0x(tx.hash().as_slice());
        if i == 0 {
            ensure!(run["genesis_cellbase"] == hash);
            let bytes = tx.outputs_data().get(3).context("secp data")?.raw_data();
            ensure!(ckb_hash_hex(&bytes) == SECP_DATA);
        }
        for (index, (cell, bytes)) in tx.outputs_with_data_iter().enumerate() {
            vm.create_cell_with_out_point(packed::OutPoint::new(tx.hash(), index as u32), cell, bytes);
        }
    }
    Ok(vm)
}

fn block(receipt: &Value, tx: &TransactionView) -> Result<HeaderView> {
    let status = &receipt["status"];
    let raw = &receipt["header"];
    let header: HeaderView = serde_json::from_value::<ckb_jsonrpc_types::HeaderView>(raw.clone())?.into();
    ensure!(raw["hash"] == hex0x(header.hash().as_slice()));
    ensure!(status["block_hash"] == raw["hash"] && status["block_number"] == raw["number"]);
    ensure!(status["status"] == "committed" && status["tx_index"] == "0x1");
    let rpc: ckb_jsonrpc_types::TransactionView = serde_json::from_value(receipt["cellbase"].clone())?;
    let cellbase: packed::Transaction = rpc.inner.into();
    ensure!(receipt["cellbase"]["hash"] == hex0x(cellbase.calc_tx_hash().as_slice()));
    let cellbase = cellbase.into_view();
    ensure!(cellbase.is_cellbase() && receipt["cellbase"]["inputs"][0]["since"] == raw["number"]);
    let block = BlockBuilder::default().transaction(cellbase).transaction(tx.clone()).build();
    ensure!(block.transactions_root() == header.transactions_root());
    Ok(header)
}

fn verify_spend(vm: &Vm, receipt: &Value, spend: &Spend<'_>, control: Option<(&str, [i64; 2])>) -> Result<()> {
    let label = control.map_or("", |c| c.0);
    let mut expected = spend.unsigned(label)?;
    let raw = &receipt["tx"];
    let tx = unpack(raw)?.into_view();
    let last = spend.programs.len() - 1;
    let mut costs = vec![];
    for (i, program) in spend.programs.iter().copied().enumerate() {
        let w = tx.witnesses().get(i).context("witness")?.raw_data();
        let lock = packed::WitnessArgs::from_slice(&w)?.lock().to_opt().context("Combine Lock")?.raw_data();
        // Lock body, 16-byte header, u16, single-entry DynVec header and Bytes length.
        let sig = lock.get(30..95).context("inner signature")?;
        let placeholder = spend.witness(label, i, &[0; 65])?;
        ensure!(w.as_ref() == spend.witness(label, i, sig)?);
        if i == last && label == "zero signature" {
            ensure!(sig == [0; 65]);
        } else {
            let signature = RecoverableSignature::from_compact(&sig[..64], RecoveryId::try_from(i32::from(sig[64]))?)?;
            let key = Secp256k1::new().recover_ecdsa(&signing_message(raw, &placeholder)?, &signature)?;
            ensure!(spend.wallet["args"] == hex0x(&ckb_hash(&key.serialize())[..20]));
        }
        expected["witnesses"][i] = json!(hex0x(&w));
        let previous = tx.inputs().get(i).context("input")?.previous_output();
        let script = vm.get_cell(&previous).context("resolved parent")?.0.lock();
        let hash = ckb_hash_hex(&spend.code[program]);
        ensure!(hex0x(script.code_hash().as_slice()) == hash);
        let result = measure_group(vm, &tx, &script, ScriptGroupType::Lock, LIMIT);
        let CycleObservation::Measured { cycles, exit_code } = result.observation else { bail!("no script result") };
        if let Some((_, codes)) = control
            && i == last
        {
            let exit = codes[program];
            let source = format!("Inputs[{i}].Lock");
            ensure!(receipt["label"] == label && receipt["status"] == "rejected" && receipt["matched_expected"] == true);
            ensure!(receipt["expected"] == json!({"data_hash":hash,"source":source,"error_code":exit}));
            ensure!(receipt["expected_exit"] == exit && i64::from(exit_code) == exit);
            let reason = receipt["reason"].as_str().context("reason")?;
            ensure!(
                reason.contains(&source) && reason.contains(&hash[2..]) && reason.contains(&format!("error code {exit} "))
            );
        } else {
            ensure!(exit_code == 0);
        }
        costs.push(cycles);
    }
    ensure!(expected == *raw);
    let checked = vm.verify_tx(&tx, LIMIT);
    if control.is_some() {
        ensure!(checked.is_err());
    } else {
        let total = checked?;
        ensure!(costs.iter().sum::<u64>() == total);
        ensure!(receipt["cycles"] == format!("0x{total:x}"));
        eprintln!("{} {costs:?} total {total} bytes {}", receipt["tx_hash"], tx.data().as_slice().len());
    }
    Ok(())
}
fn replay(report: &Value) -> Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let run = &report["run"];
    let pin = include_str!("../ckb.rev").trim();
    ensure!(
        report["revision"] == pin
            && report["ckb"].as_str().context("version")?.starts_with(&format!("ckb 0.207.0 ({} ", &pin[..7]))
    );
    ensure!(decode_hex(report["binary_sha256"].as_str().context("binary hash")?)?.len() == 32);
    let mut vm = genesis(root, &report["network"], run)?;
    let code = binaries(root)?;
    let wallet = &run["wallet"];
    ensure!(wallet["code_hash"] == SECP && wallet["hash_type"] == "data");
    let deployment = &run["deployment"];
    let mut raw = deployment["tx"].clone();
    let (outputs, _) = deployment_outputs(&code, wallet)?;
    ensure!(raw["outputs"].as_array().context("funding outputs")?.len() == outputs.len() + 1);
    for (i, out) in outputs.iter().enumerate() {
        ensure!(raw["outputs"][i] == *out);
        if i < code.len() {
            ensure!(raw["outputs_data"][i] == json!({"sha256":sha256_hex(&code[i])}));
            raw["outputs_data"][i] = json!(hex0x(&code[i]));
        } else {
            ensure!(raw["outputs_data"][i] == "0x");
        }
    }
    let mut height = block(deployment, &insert(&mut vm, &raw, deployment)?.into_view())?.number();
    let base = run["genesis_cellbase"].as_str().context("genesis")?;
    let mut slot = CODE.len();
    ensure!(run["trials"].as_object().context("trials")?.len() == MODES.len());
    for (name, programs) in MODES {
        let spend = Spend { code: &code, wallet, deployment, genesis: base, slot, programs };
        let trial = &run["trials"][name];
        let receipt = &trial["spend"];
        verify_spend(&vm, receipt, &spend, None)?;
        let confirmed = insert(&mut vm, &receipt["tx"], receipt)?.into_view();
        let header = block(receipt, &confirmed)?;
        ensure!(header.number() > height);
        height = header.number();
        let denied = trial["rejections"].as_array().context("controls")?;
        ensure!(denied.len() == CONTROLS.len());
        for (rejected, control) in denied.iter().zip(CONTROLS) {
            verify_spend(&vm, rejected, &spend, Some(control))?;
        }
        slot += programs.len();
    }
    Ok(())
}

fn archived() -> Result<Value> {
    Ok(serde_json::from_slice(&fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/signed.json"))?)?)
}

#[test]
fn published_receipts() -> Result<()> {
    replay(&archived()?)
}

#[test]
fn reject_changed_evidence() -> Result<()> {
    let saved = archived()?;
    for path in [
        "/run/deployment/tx/outputs_data/0/sha256",
        "/run/trials/port/spend/header/hash",
        "/run/trials/native/spend/tx/witnesses/0",
        "/run/trials/mixed/spend/tx/witnesses/1",
        "/run/trials/port/rejections/3/expected/error_code",
    ] {
        let mut altered = saved.clone();
        *altered.pointer_mut(path).context("expected receipt field")? = json!("0x00");
        ensure!(replay(&altered).is_err(), "accepted altered field {path}");
    }
    Ok(())
}

#[test]
#[ignore = "local node run"]
fn replay_fresh_chain() -> Result<()> {
    let run = std::env::var("RUN_DIR")?;
    replay(&serde_json::from_slice(&fs::read(Path::new(&run).join("signed.json"))?)?)
}
