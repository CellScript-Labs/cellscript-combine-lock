// SPDX-License-Identifier: MIT
//! Isolated local CKB transactions. Shared signing and node helpers adapted
//! from the MIT CellScript iCKB and Unique Cell research harness, see NOTICE.md.
use anyhow::{Context, Result, bail, ensure};
use cellscript_tools::ckb_devnet::*;
use ckb_types::{packed, prelude::*};
use secp256k1::{Message, Secp256k1, SecretKey};
use serde_json::{Value, json};
use std::{fs, path::Path, process::Command, thread, time::Duration};

#[path = "../../tests/support/policy.rs"]
mod policy;

const CODE: [&str; 5] = ["port", "native", "adapter", "example", "auth"];
const MODES: [(&str, &[usize]); 3] = [("port", &[0]), ("native", &[1]), ("mixed", &[0, 1])];
const FUND: u64 = 1001 * SHANNONS;
const SECP: &str = "0x709f3fda12f561cfacf92273c57a98fede188a3f1a59b1f888d113f9cce08649";
const SECP_DATA: &str = "0x9799bee251b975b82c45a02154ce28cec89c5853ecc14d12b7b8cccfc19e0af4";
const CONTROLS: [(&str, [i64; 2]); 4] = [
    ("wrong route", [83, 83]),
    ("changed configuration", [86, 86]),
    ("missing dependency", [1, 5]),
    ("zero signature", [84, 84]),
];

fn user() -> Result<(SecretKey, Value)> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes)?;
    let key = SecretKey::from_byte_array(&bytes)?;
    let pk = key.public_key(&Secp256k1::new()).serialize();
    let lock = json!({"code_hash":SECP,"hash_type":"data","args":hex0x(&ckb_hash(&pk)[..20])});
    Ok((key, lock))
}

fn output(capacity: u64, lock: &Value) -> Value {
    json!({"capacity":format!("0x{capacity:x}"), "lock":lock,"type":null})
}

fn input(tx: &Value, index: u64) -> Value {
    json!({"tx_hash":tx["tx_hash"],"index":index})
}

fn build(inputs: &[Value], outputs: Vec<Value>, deps: Vec<Value>) -> Result<Value> {
    let data = vec!["0x".into(); outputs.len()];
    transaction(inputs, outputs, data, deps, vec!["0x".into(); inputs.len()], vec![])
}

fn commit(net: &CkbDevnet, tx: &Value, label: &str) -> Result<Value> {
    let dry = net.dry_run(tx).with_context(|| format!("dry run {label}"))?;
    ensure!(dry["cycles"].is_string(), "missing cycles {dry}");
    net.wait_tx_pool_tip(label)?;
    let hash = net.rpc("send_transaction", vec![tx.clone()]).with_context(|| format!("submit {label}"))?;
    let rpc: ckb_jsonrpc_types::Transaction = serde_json::from_value(tx.clone())?;
    let packed: packed::Transaction = rpc.into();
    ensure!(hash == hex0x(packed.calc_tx_hash().as_slice()), "transaction hash mismatch");
    for _ in 0..80 {
        let status = net.rpc("get_transaction", vec![hash.clone()])?;
        let state = &status["tx_status"];
        ensure!(state["status"] != "rejected", "{label}: {state}");
        if state["status"] == "committed" {
            net.wait_tx_pool_tip(label)?;
            ensure!(status["transaction"]["witnesses"] == tx["witnesses"], "committed witnesses differ");
            let hash = hash.as_str().context("transaction hash")?;
            for (i, expected) in tx["outputs"].as_array().context("outputs")?.iter().enumerate() {
                let live = net.wait_live_cell(hash, i as u64)?;
                ensure!(live["cell"]["output"] == *expected);
                ensure!(live["cell"]["data"]["content"] == tx["outputs_data"][i]);
            }
            for inp in tx["inputs"].as_array().context("inputs")? {
                let prev = net.rpc("get_live_cell", vec![inp["previous_output"].clone(), json!(false)])?;
                ensure!(prev["status"] != "live");
            }
            eprintln!("{label}: {hash} {}", dry["cycles"]);
            let block = net.get_block(state["block_hash"].as_str().context("block hash")?)?;
            let txs = block["transactions"].as_array().context("transactions")?;
            ensure!(txs.len() == 2 && txs[1]["hash"] == hash);
            return Ok(json!({"tx_hash":hash, "status":state, "cycles":dry["cycles"], "tx":tx,
                "header":block["header"],"cellbase":txs[0]}));
        }
        net.rpc("generate_block", vec![])?;
        thread::sleep(Duration::from_millis(60));
    }
    bail!("{label} did not commit")
}

fn binaries(root: &Path) -> Result<Vec<Vec<u8>>> {
    let inventory: Value = serde_json::from_slice(&fs::read(root.join("docs/compiler.json"))?)?;
    let mut result = vec![];
    for name in CODE {
        let bytes = if name == "native" {
            let file = "target/artifacts/combine.elf";
            fs::read(root.join(file))?
        } else {
            fs::read(root.join("target/reference").join(name))?
        };
        let digest = sha256_hex(&bytes);
        let expected = if name == "native" { &inventory["elf_sha256"] } else { &inventory["reference"][name]["sha256"] };
        ensure!(&digest[2..] == expected.as_str().context("artifact hash")?);
        result.push(bytes);
    }
    Ok(result)
}

fn owner_args(wallet: &Value) -> Result<Vec<u8>> {
    let mut args = vec![0u8];
    let pk = decode_hex(wallet["args"].as_str().context("key hash")?)?;
    ensure!(pk.len() == 20);
    args.extend(pk);
    Ok(args)
}
fn config(code: &[Vec<u8>], wallet: &Value, altered: bool) -> Result<Vec<u8>> {
    let mut routes = vec![vec![0]];
    if altered {
        routes.push(vec![0]);
    }
    Ok(policy::config(&[policy::child(&ckb_hash(&code[3]), 2, &owner_args(wallet)?)], &routes))
}

fn deployment_outputs(code: &[Vec<u8>], wallet: &Value) -> Result<(Vec<Value>, u64)> {
    let mut outputs = vec![];
    let mut need = 0;
    for program in code {
        let amount = (program.len() as u64 + 100) * SHANNONS;
        outputs.push(output(amount, &always_success_lock("0x")));
        need += amount;
    }
    let args = ckb_hash_hex(&config(code, wallet, false)?);
    for (_, programs) in MODES {
        for i in programs {
            let lock = json!({"code_hash":ckb_hash_hex(&code[*i]),"hash_type":"data2","args":args});
            outputs.push(output(FUND, &lock));
            need += FUND;
        }
    }
    Ok((outputs, need))
}
fn deploy(net: &mut CkbDevnet, base: &str, code: &[Vec<u8>], wallet: &Value) -> Result<Value> {
    let (mut outputs, need) = deployment_outputs(code, wallet)?;
    let funding = net.collect_spendable(need + 1000 * SHANNONS)?;
    outputs.push(output(funding["total_capacity"].as_u64().context("funding")? - need, &always_success_lock("0x")));
    let mut tx = build(funding_cells(&funding), outputs, vec![always_success_dep(base)])?;
    for (i, bytes) in code.iter().enumerate() {
        tx["outputs_data"][i] = json!(hex0x(bytes));
    }
    commit(net, &tx, "deploy and fund").context("deployment")
}

struct Spend<'a> {
    code: &'a [Vec<u8>],
    wallet: &'a Value,
    deployment: &'a Value,
    genesis: &'a str,
    slot: usize,
    programs: &'a [usize],
}
impl Spend<'_> {
    fn witness(&self, label: &str, i: usize, sig: &[u8]) -> Result<Vec<u8>> {
        let last = i + 1 == self.programs.len();
        let spec = config(self.code, self.wallet, last && label == "changed configuration")?;
        let index = u16::from(last && label == "wrong route");
        Ok(policy::witness(&policy::payload(&spec, index, &[sig.to_vec()])))
    }
    fn unsigned(&self, label: &str) -> Result<Value> {
        let mut deps = self.programs.to_vec();
        if self.programs.contains(&1) {
            deps.push(2);
        }
        deps.extend([3, 4]);
        if label == "missing dependency" {
            let absent = if self.programs.contains(&1) { 2 } else { 3 };
            deps.retain(|d| *d != absent);
        }
        let point = committed_transaction_hash(self.deployment)?;
        let mut cells: Vec<_> =
            deps.into_iter().map(|d| json!({"dep_type":"code","out_point":out_point(point,d as u64)})).collect();
        cells.push(json!({"dep_type":"code","out_point":out_point(self.genesis,3)}));
        let n = self.programs.len();
        let inputs: Vec<_> = (0..n).map(|i| input(self.deployment, (self.slot + i) as u64)).collect();
        let mut tx = build(&inputs, vec![output(FUND * n as u64 - SHANNONS, self.wallet)], cells)?;
        for i in 0..n {
            tx["witnesses"][i] = json!(hex0x(&self.witness(label, i, &[0; 65])?));
        }
        Ok(tx)
    }
    fn signed(&self, label: &str, key: &SecretKey) -> Result<Value> {
        let mut tx = self.unsigned(label)?;
        for i in 0..self.programs.len() {
            if label == "zero signature" && i + 1 == self.programs.len() {
                continue;
            }
            let message = signing_message(&tx, &self.witness(label, i, &[0; 65])?)?;
            let (id, bytes) = Secp256k1::new().sign_ecdsa_recoverable(&message, key).serialize_compact();
            let mut signature = bytes.to_vec();
            signature.push(i32::from(id) as u8);
            tx["witnesses"][i] = json!(hex0x(&self.witness(label, i, &signature)?));
        }
        Ok(tx)
    }
}
// Exactly one input per group and no extra witnesses in this signed suite.
// The nested child signature is zeroed in place. The configuration stays covered.
fn signing_message(tx: &Value, placeholder: &[u8]) -> Result<Message> {
    let rpc: ckb_jsonrpc_types::Transaction = serde_json::from_value(tx.clone())?;
    let packed: packed::Transaction = rpc.into();
    let mut data = packed.calc_tx_hash().as_slice().to_vec();
    data.extend((placeholder.len() as u64).to_le_bytes());
    data.extend(placeholder);
    Ok(Message::from_digest(ckb_hash(&data)))
}

fn reject(net: &CkbDevnet, tx: &Value, label: &str, source: &str, code: &str, exit: i64) -> Result<Value> {
    let mut record = net.dry_run_rejects(tx, label, Some(source), Some(code), Some(exit))?;
    record["tx"] = tx.clone();
    record["expected_exit"] = json!(exit);
    Ok(record)
}

fn run(net: &mut CkbDevnet, genesis: &Value, code: &[Vec<u8>]) -> Result<Value> {
    let base = &genesis["transactions"][0];
    let cellbase = base["hash"].as_str().context("cellbase")?;
    ensure!(ckb_hash_hex(&decode_hex(base["outputs_data"][3].as_str().context("secp data")?)?) == SECP_DATA);
    let (key, wallet) = user()?;
    let mut deployment = deploy(net, cellbase, code, &wallet)?;
    let mut trials = json!({});
    let mut slot = CODE.len();
    for (name, programs) in MODES {
        let spend = Spend { code, wallet: &wallet, deployment: &deployment, genesis: cellbase, slot, programs };
        let mut denied = vec![];
        let last = programs.len() - 1;
        let which = programs[last];
        let source = format!("Inputs[{last}].Lock");
        let hash = ckb_hash_hex(&code[which]);
        let signed = spend.signed("", &key)?;
        net.dry_run(&signed).with_context(|| format!("check signed {name}"))?;
        for (label, errors) in CONTROLS {
            let bad = spend.signed(label, &key)?;
            denied.push(reject(net, &bad, label, &source, &hash, errors[which]).with_context(|| format!("{name} {label}"))?);
        }
        let receipt = commit(net, &signed, name)?;
        trials[name] = json!({"spend":receipt,"rejections":denied});
        slot += programs.len();
    }
    for (i, elf) in code.iter().enumerate() {
        deployment["tx"]["outputs_data"][i] = json!({"sha256":sha256_hex(elf)});
    }
    Ok(json!({"deployment":deployment,"genesis_cellbase":cellbase,"trials":trials,"wallet":wallet}))
}

fn main() -> Result<()> {
    let repo = Path::new(".deps/ckb").canonicalize()?;
    let binary = Path::new(&std::env::var("CKB_BIN")?).canonicalize()?;
    let version = String::from_utf8(Command::new(&binary).arg("--version").output()?.stdout)?;
    let pin = include_str!("../ckb.rev").trim();
    ensure!(version.starts_with(&format!("ckb 0.207.0 ({} ", &pin[..7])), "wrong version");
    let dir = fs::canonicalize(std::env::var("RUN_DIR")?)?;
    let code = binaries(Path::new("."))?;
    let mut net = CkbDevnet::new(repo, binary.clone(), dir.clone())?;
    net.start()?;
    let genesis = net.get_block_by_number(0)?;
    let info = net.rpc("get_blockchain_info", vec![])?;
    ensure!(info["chain"] == "ckb_integration_test");
    let network = json!({"chain_id":info["chain"],"genesis_hash":genesis["header"]["hash"]});
    let run = run(&mut net, &genesis, &code)?;
    let report = json!({"ckb":version.trim(),"revision":pin,"binary_sha256":sha256_hex(&fs::read(binary)?),"network":network,"run":run});
    fs::write(dir.join("signed.json"), serde_json::to_string_pretty(&report)? + "\n")?;
    Ok(())
}

#[cfg(test)]
mod receipts;
