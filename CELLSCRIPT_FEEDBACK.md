# CellScript feedback register

## Authoring v16 · Migration evidence

All 1 selected entries retained their ELF and EffectFacts digests. Rebuild the package interface, typed evidence and scheduling sidecars together. See the [pinned comparison and reproduction](research/authoring-v16/README.md). The scheduler now requires instance binding. Preserve the historical compiler pin when replaying earlier evidence.

Baseline [1f465296](compiler.rev) and research [c4a998a8](research/admission/compiler.rev)
share the same 17,232-byte native ELF. Reproduce the VM and signed cases
with `./scripts/check.sh`. The two assurance profiles have a
[separate replay](research/admission/README.md). All findings refer
to these exact versions.

## CL-01 · P1 · Dynamic child selection and argv layout

The [parent](combine/src/main.cell) resolves each child by a data or Type
hash from a committed configuration. The selected child requires two
arguments, a lowercase hex payload and an ASCII hexadecimal cursor with
a colon separator. The trusted hex4 call validates one constant data
hash and emits hexadecimal strings. The cursor and runtime-selected
child do not fit that interface. The current implementation pins a
[9,368-byte adapter](adapter/src/main.rs) for all selected children.

Compare `single` and `repeated` in [the VM rows](docs/results.json).
The direct port uses two VMs and 234,623 cycles for one child. The
native implementation uses three and 282,596 cycles. Three child calls
raise the count from four to seven VMs and cycles from 556,384 to 777,263.
The adapter caps each raw argument at 65,536 bytes and adds one 37-byte
dependency to the single-group signed transaction. Its extra process
also matters for deep nesting.

This is an issue candidate for bounded argument formatting and reviewed
dynamic dispatch. Consider an explicit checked child identity derived
from a policy commitment, bounded string views and a verifiable syscall
argument layout. A dynamically selected program must remain external
unless its trust has actually been established. Keep the exact data hash
check for the fixed adapter. The `exact_shim_identity` controls require
missing and modified adapters to reject before dispatch.

## CL-02 · P1 · Dynamic dependency provenance

Run `permuted-dependencies` and inspect the public [proof inventory](docs/compiler.json).
The adapter can occur after multiple dependencies, yet schema 79 records
`spawn-wait-checked:CellDep#0`. This is wrong as a precise dependency
label. The executable still selects and checks the right hash. In
schema 80 the [SDK replay](research/admission/check.mjs) requires
`spawn-wait-checked:CellDep#$adapter` and the two source records
`source-cell-dep:CellDep#$for_index` and `source-cell-dep:CellDep#$adapter`.
The plan grows from 44 to 46 records while ELF bytes and EffectFacts
stay fixed. Keep both pins for regression coverage, including #85
effect inference. The evidence confirms the newer metadata behavior
for this case.

## CL-03 · P1 · Child and business failure identities

Compare `failing-child` (84 and 1), `wrong-config-digest` (86 and 5)
and `route-max` (83 and 5). All 17 rejections in the paired suite agree
on rejection and differ in numeric exit. The Boolean Lock retains its
authorization meaning. The typed rejection and external error concerns
overlap [CellScript #143](https://github.com/CellScript-Labs/CellScript/issues/143).
Preserve native defaults and permit explicit rejection identities where
a client needs them. Preserve failure on child and syscall errors.
The native parent also validates inner count up front. A missing late
witness can therefore reject before an earlier child executes. Supporting
strict error priority would require reviewing both source order and
compiler behavior.

## CL-04 · P1 · Entry context and witness ownership

The direct signed example fits the original 222-byte WitnessArgs with
a parameterless native Lock. Both generated SDKs accept zero entry bytes.
The [signed trials](docs/SIGNED.md) supply the exact nested payload.
The external-only transaction commits but fails admission because it
contains no native artifact. Keep the external validation path separate
and preserve the zero business-entry case in
[CellScript #144](https://github.com/CellScript-Labs/CellScript/issues/144).

In `nested` the parent invokes the external Rust port. That child can
receive an argv cursor and an optional third-party configuration.
The native implementation only consumes the direct group witness. A
reusable checked process-argument view would help entry interoperability.
An independent signature transcript test should verify the exact nested
range cleared by the child, as contemplated by
[CellScript #145](https://github.com/CellScript-Labs/CellScript/issues/145).

## CL-05 · P2 · Stack and view costs

The current native parent reaches 7,280 stack bytes versus 2,912 in
the ABI port. Its parent touched bytes are much smaller. The maximum
sum across VM generations goes up for repeated children. See
[the measurement definitions](docs/VERIFICATION.md). Investigate
scratch lifetimes, repeated helper reads and the cost of materializing
the argument vector. Typed views over canonical dynamic Molecule tables
could also reduce the explicit offset and length checks in the source.
These cross-language measurements establish a cost difference. They
do not establish a compiler-version regression.

## CL-06 · P3 · CLI and dependency diagnostics

At the public pin, a private helper containing `require` produces a
verifier-boundary diagnostic. With several such sites the example CLI
driver used here printed an aggregate diagnostic count. The library
error's related records exposed the precise source positions and the
guidance to use ordinary Boolean expressions in private helpers. Show
related records in multi-error output. The checked-in source uses
explicit invalid results and enforces them at the Lock boundary.

The node build also reports deprecated `GenericArray::as_slice` at
`src/cli/commands.rs:1402` from the pinned compiler against
generic-array 0.14.9. This warning matches the Unique Cell study. Verify
the digest comparison when updating borrowed byte access.

## Upstream boundaries

The original PoC predates final SPAWN/WAIT. The current VM's
`InvalidEcall(2101)` with the original parent, the logging initialization
atomics and the host fixture dependency on an old wasm-bindgen are
[upstream build and runtime differences](research/abi/README.md). They
are tracked separately from compiler behavior.

## 0.40 deployment identity · high migration impact

Run [the signed replay](research/current/) on `b52e7e278` and compare with `c4a998a8`. The original signed archive binds a different executable. Keeping that check requires deploying the changed code and signing again. The ELF length stays at 17,232 bytes while its digest changes. The replay copies the verified executable to the relative path referenced by the bundle. Previously the isolated run could fail with a missing `combine.elf` file. Both generated SDKs reconstruct the native spend and the mixed spend with their nested Lock witnesses intact. The port-only spend falls outside native admission. The child verifier remains a trusted dependency. Retain the original code references for existing Cells and compare hashes during deployment review.

## Frozen source and SDK replay at 48f9aa41b

The [dual-mode replay](research/dual-sdk/) fixes each package to
the same source closure as the signed artifact. A lock for the earlier
source failed with E2610. Regenerating the dependency-free locks once
and verifying the resulting ELF and metadata in both modes allows
reproduction without changing the earlier evidence.
