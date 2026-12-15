# Combine Lock in CellScript

[Earlier signed replay on 0.40](research/checked-v17/) covers 1 entry and 46 proof records in each admission mode. Both modes passed 3 generated SDK tests. The report identifies the programs exercised on a fresh local chain.

**[0.40 signed deployment](research/admission/)** — Both generated SDKs reconstruct the native spend and the mixed spend with their nested Lock witnesses intact. The port-only spend falls outside native admission. The child verifier remains a trusted dependency.

An independent MIT implementation of the Combine Lock, global registry and wrapper in
[Cryptape's 2023 Combine Lock PoC](https://github.com/cryptape/ckb-combine-lock-poc/tree/446fc2a3dc1d476b35fa47e44eae9ed92c0d6179).
The [CellScript source](combine/src/main.cell) authenticates the child
configuration, selects a branch and requires every child in that branch
to succeed. It preserves the original witness, supports multiple Lock
groups and selects code dependencies by data or Type hash.

**Research status.** The original source calls a 2023 draft syscall.
A [small, explicit port](research/abi/README.md) adapts only the process
interface for comparisons under today's CKB-VM. The original implementation
and tests remain available separately at their upstream revision.

## Maintainer Invitation

This work is part of the CellScript Grand Translation Programme.
We invite Cryptape and the original authors to review, contribute to,
adopt or take over this implementation. We can provide maintainer access,
hand over the complete history or transfer the repository to your preferred
GitHub organisation by mutual agreement. We remain available for compiler
and tooling support. This independent research carries no implied upstream
endorsement, audit or production approval.

## Evidence

| Evidence | Result |
| --- | --- |
| [Historical debugger](docs/historical.tsv) | 13 of 13 upstream Combine Lock group executions produce the expected result |
| [Current VM](docs/results.json) | 33 of 33 numeric exits match the port, with 16 acceptances and 17 rejections |
| [Registry](docs/registry.json) | 25 matching exits for initialization, updates and interval splitting |
| [Wrapper](docs/wrapper.json) | 18 matching exits including configured and witness-supplied execution |
| [Joint insertion](docs/joint.json) | Both Locks and the Type validate one transaction on each arm in CKB-VM |
| [Signed local CKB](docs/SIGNED.md) | Three committed spends and 12 rejected controls, including a mixed two-group spend |
| [Earlier Recipe and ProtocolBundle study](research/admission/README.md) | Both modes restore the exact 636-byte native and 947-byte mixed transactions |
| [Compiler checks](docs/compiler.json) | Zero strict issues in the three new builds |

The direct Lock propagates all 17 rejection codes, including an earlier
child failure before a later missing witness. Its [adapter](adapter/src/main.rs)
formats the child arguments. The [registry](registry/src/main.cell) runs
entirely in CellScript. The [wrapper](wrapper/src/main.cell) validates
configuration chains and registry membership. Dynamic calls use a pinned
copy of the original wrapper. See [costs and boundaries](docs/VERIFICATION.md).

## Run

Use x86-64 Linux with Bash, Git, GNU coreutils, curl, tar, xz, patch and
a Rust host build toolchain. The first run fetches pinned dependencies
and the [historical debugger](scripts/historical.sh). CI repeats the
archived checks. All generated binaries stay in ignored build directories.

```sh
rustup toolchain install 1.97.1 --profile minimal --component rustfmt,clippy --target riscv64imac-unknown-none-elf
rustup toolchain install 1.76.0 --profile minimal
./scripts/check.sh

```

The [earlier deployment](research/current/) uses a separate checkout with its original compiler and signed transactions.

See [verification and limitations](docs/VERIFICATION.md), the
[feedback register](CELLSCRIPT_FEEDBACK.md) and [attribution](NOTICE.md).
The signed archive and mixed transaction use the current Rust port for
external interoperability. No claim is made about spending a deployed
2023 program on a public chain.

## Scope

The native parent accepts the direct witness configuration. A deployed
port may act as a nested child. Invoking the native program itself through
an upstream argv cursor or registry-provided configuration remains outside
this implementation. The wrapper selects the original child ABI. Child cryptography remains external. The host tests use the original example
child, its pinned auth program and the integration chain's secp data.
