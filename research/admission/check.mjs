// SPDX-License-Identifier: MIT
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {createHash} from 'node:crypto'

const json = path => JSON.parse(readFileSync(path))
const sha = path => createHash('sha256').update(readFileSync(path)).digest('hex')
const base = 'target/admission-review'
const primary = json('docs/compiler.json')
const ledger = json(base + '/evidence.json')
const archived = json('docs/signed.json')
const ordinary = json(base + '/ordinary.json')
const independent = json(base + '/metadata.json')
assert.equal(primary.source_sha256, sha('combine/src/main.cell'))
assert.equal(ledger.source_sha256, '0x' + primary.source_sha256)
assert.equal(ledger.elf_sha256, '0x' + sha(base + '/combine.elf'))
assert.equal(ledger.signed_sha256, '0x' + sha('docs/signed.json'))
assert.equal(ledger.elf_sha256, '0x' + primary.elf_sha256)
assert.deepEqual(ledger.effects, primary.effects)
assert.deepEqual(ordinary.runtime.proof_plan, independent.runtime.proof_plan)
assert.equal(independent.metadata_schema_version, 81)
const plan = independent.runtime.proof_plan
assert.equal(ledger.proof_records, plan.length)
assert.equal(plan.filter(p => p.status === 'trusted-external').length, 1)
assert.equal(plan.filter(p => p.status === 'ckb-runtime').length, 45)
assert.equal(primary.proof_records, 46)
assert.ok(primary.covered_runtime_features.includes('spawn-wait-checked:CellDep#$adapter'))
for (const feature of [
  'source-cell-dep:CellDep#$adapter',
  'source-cell-dep:CellDep#$for_index',
  'spawn-wait-checked:CellDep#$adapter'
]) assert.ok(plan.some(p => p.feature === feature))
for (const p of plan) assert.ok(p.on_chain_checked && p.codegen_coverage_status === 'covered')

for (const mode of ['developer', 'architect']) {
  const sdk = await import('../../' + base + '/' + mode + '-sdk/src/index.ts')
  assert.deepEqual(sdk.entryWitnessContracts.entries, [{kind: 'lock', name: 'unlock', params: []}])
  assert.equal(sdk.encodeEntryWitness('lock', 'unlock', []).length, 0)
  assert.throws(() => sdk.encodeEntryWitness('action', 'unlock', []), /no declared entry/)
  for (const step of ledger.steps) {
    const name = step.transaction
    const manifest = json(base + '/' + name + '-' + mode + '.json')
    const tx = archived.run.trials[name].spend.tx
    const slots = manifest.transaction.witnesses
    assert.equal(slots.length, name === 'mixed' ? 2 : 1)
    assert.equal(slots.length, tx.witnesses.length)
    for (const [i, slot] of slots.entries()) {
      const raw = Buffer.from(tx.witnesses[i].slice(2), 'hex')
      assert.equal(raw.length, 222)
      assert.deepEqual(Object.keys(slot).sort(), ['lock', 'lock_bytes'])
      assert.equal(slot.lock_bytes, '0x' + raw.subarray(20).toString('hex'))
    }
    assert.equal(step[mode].admitted, name !== 'port')
    if (step[mode].admitted) {
      const group = step[mode].materialized_group
      const head = name === 'mixed' ? 1 : 0
      assert.equal(group.code_cell_dep_index, head)
      assert.deepEqual(group.input_indexes, [{global_index: head, group_index: 0}])
      assert.equal(group.execution, 'not-executed')
      assert.equal(step[mode].assurance, mode === 'developer' ? 'compiled-source' : 'independent')
      assert.equal(step[mode].fee_shannons, 100_000_000)
      assert.deepEqual(step.developer.materialized_group, step.architect.materialized_group)
    }
  }
}
console.log('Both SDKs encode zero entry arguments. The materialized lock fields match every nested witness.')
