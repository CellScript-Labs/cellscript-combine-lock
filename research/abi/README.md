# A 2023 oracle and a current process interface

The pinned [PoC source](https://github.com/cryptape/ckb-combine-lock-poc/blob/446fc2a3dc1d476b35fa47e44eae9ed92c0d6179/contracts/ckb-combine-lock/src/entry.rs)
uses ckb-std 0.14.3 with the experimental `ckb2023` feature. Its
`spawn_cell` calls syscall 2101, taking a memory limit and a returned
content buffer. The PoC supplies 8 and an empty buffer. It passes two
strings to every selected child in order.

[Build](../../scripts/build.sh) unpacks two archives from the exact same
commit. The unmodified source is the historical oracle. Its direct Lock
group under current CKB-VM reaches `InvalidEcall(2101)` on the single-child
fixture. This VM fault is kept separate from business rejection codes.
[The original test generators](../../scripts/historical.sh) instead run
with the debugger release specified by the PoC. The pinned download and
executable hashes protect the local comparison against accidental changes.
The historical debugger is a research dependency for x86-64 Linux.

[Stage](stage.sh) modifies only the second archive. It adds
[one module](spawn_v2.rs), redirects the parent call to that module
and resolves [one more ckb-std version](dependencies.patch). The module
keeps the original dependency lookup, hash mode and two argv values.
It translates the call to the 0.17.2 SPAWN and WAIT interface. There
are no inherited descriptors. Unsupported memory or content requests
and process syscall failures return an encoding error. Child exit codes
reach the original parent's existing check. No policy, message or
configuration rule is changed. The port and the native program use
Data2 on a current VM.

Both Rust parent programs and all child programs use Rust 1.97.1, the
upstream release profile, `riscv64imac-unknown-none-elf` and LLVM's
`lower-atomic` pass for single-threaded guest code. An ordinary build
without that pass produced `lr.d.aqrl` in logger initialization and stopped
in current CKB-VM before reaching 2101. The pass leaves the source
untouched. Zig 0.14.1 supplies a pinned Clang and archiver for the
ckb-std C dependency. [The wrapper](../../scripts/clang) selects a
freestanding LP64 target with the integer extensions requested by the
dependency. The harness normalizes Cargo paths and pins the resulting
ELF digests. The CKB-VM tests compare these exact builds.

The historical fixture generators use the unchanged upstream test lock
and Rust 1.76.0. Its wasm-bindgen version fails on the newer host compiler.
The test archive covers the Combine Lock targets of the original
[Makefile](https://github.com/cryptape/ckb-combine-lock-poc/blob/446fc2a3dc1d476b35fa47e44eae9ed92c0d6179/ckb-debugger-tests/Makefile),
including all three Lock groups for the multi-input case. The registry
and standalone child suites are separate upstream components. The
historical cycles are a baseline for that debugger only.
