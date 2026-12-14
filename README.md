# Combine Lock in CellScript

[Signed replay on 0.40](research/checked-v17/) covers 1 entry and 46 proof records in each admission mode. Both modes passed 3 generated SDK tests. The report identifies the programs exercised on a fresh local chain.

**[0.40 signed deployment](research/admission/)** — Both generated SDKs reconstruct the native spend and the mixed spend with their nested Lock witnesses intact. The port-only spend falls outside native admission. The child verifier remains a trusted dependency.

An independent MIT implementation of the direct Lock entry in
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
| [Current VM](docs/results.json) | 33 of 33 paired verdicts match the port, with 16 acceptances and 17 rejections |
| [Signed local CKB](docs/SIGNED.md) | Three committed spends and 12 rejected controls, including a mixed two-group spend |
| [Recipe and ProtocolBundle](research/admission/README.md) | Both modes restore the exact 636-byte native and 947-byte mixed transactions |
| [Compiler checks](docs/compiler.json) | Zero strict issues, 45 runtime records and one trusted-external record at the public compiler pin |

All 17 paired rejections have different numeric exits. Group execution
and witness content are the comparison criteria. The current Lock uses
a pinned [Rust adapter](adapter/src/main.rs) to format two C strings and
run the selected child. It adds one VM per selected child. Accepted cases
cost 11.14% more cycles in aggregate. Including the adapter, the two
programs use 26,520 bytes versus the port's 91,000 bytes.

## Run

Use x86-64 Linux with Bash, Git, GNU coreutils, curl, tar, xz, patch and
a Rust host build toolchain. The first run fetches pinned dependencies
and the [historical debugger](scripts/historical.sh). CI repeats the
archived checks. All generated binaries stay in ignored build directories.

```sh
rustup toolchain install 1.97.1 --profile minimal --component rustfmt,clippy --target riscv64imac-unknown-none-elf
rustup toolchain install 1.76.0 --profile minimal
./scripts/check.sh
# Both generated wallets, using Node.js 22.18.0
./research/admission/replay.sh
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
this implementation. The separate global registry, lock wrapper and child
cryptography remain external. The host tests use the original example
child, its pinned auth program and the integration chain's secp data.
