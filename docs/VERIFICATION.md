# Contract and execution evidence

## Direct Lock contract

The [native parent](../combine/src/main.cell) reads the first group
WitnessArgs. Its Lock field contains the original CombineLockWitness
table with a little-endian u16 route, inner witness vector and child
configuration. The first 32 bytes of the Lock arguments commit to the exact
configuration with CKB BLAKE2b. A trailing suffix remains permitted.
The Lock does not interpret input or output Cell data.

The parent checks the configuration's complete array and route encoding
before selecting a route. A route is an ordered list of child indices.
An unused reference can point outside the child array. A selected
reference must resolve. An empty route permits unlocking when explicitly
committed by the owner. Repeated child indices invoke the child repeatedly.
Extra inner records are allowed. The native implementation validates
the whole inner byte vector, including unused entries. Comparisons of
witness compatibility assume canonical Molecule encoding. Malformed
unselected bytes can meet different checks in the original lazy reader.

The selected child uses hash types 0 for Data, 1 for Type or 2 for Data1,
matching the upstream parser. The parent checks the selected child hash
against resolved dependencies. The native parent itself is Data2.
The [pinned shim](../adapter/src/main.rs) receives the dependency index,
the child argument range and a witness range as fixed-width hexadecimal
parameters. It reads the original child arguments and formats the lowercase
hex string and the `offset:size` cursor. It passes those strings to the
child and rejects all syscall failures and nonzero exits. Its child
argument length limit is 65,536 bytes. The tests exercise 4,097-byte child
arguments and inner witnesses. A successful child still depends on its
own memory, input and signature rules.

The parent chooses the route. The shim forwards the selected child's
exit status and remains a trusted dependency. Review its exact program
as well as the child code. The native parent cannot receive the PoC's
separate two- or three-argument invocation from another process. The
nested tests call an external Rust port as the nested program. They
exercise its existing argv cursor path. The registry configuration path
and the separate wrapper are outside the direct Lock study.

## Reproduction and test scope

[Build inputs and syscall adaptation](../research/abi/README.md)
explain why the historical and current comparisons run separately.
The [13 original runs](historical.tsv) exercise positive, repeated, nested,
signed and failing groups under the upstream debugger. The harness uses
the original test generators without modification. Historical debugger
results and modern scheduler costs use separate totals.

The [33-case current suite](../tests/pair.rs) compares the ABI port and
the native Lock with a 100 million cycle ceiling per group. It builds
canonical [Molecule tables](../tests/support/policy.rs) independently,
deploys the exact code bytes into deterministic ckb-testtool contexts
and checks equal hashes of the entire witness vector and Lock arguments.
The primary code, outpoint and extra shim dependency change by design.
Every input has 1,000 CKB. The single output pays a fee of 100,000
shannons. The test replays the current programs under CKB-VM v2. It
requires the aggregate stepped trace to match the authoritative Lock
group result including scheduler cost. Each accepted whole transaction
also passes transaction script verification. Negative cases have a
group measurement and a null whole-transaction total.

The [rows](results.json) cover selector 256 among 257 choices, an
out-of-range u16 selector, empty and unused routes, extra and insufficient
inner witnesses, 4,097-byte inputs, corrupt digests, a malformed committed
table, all three child hash modes, unsupported hash type, absent and
permuted dependencies, two inputs in one group, another Lock group,
ordering of child failures and nested calls. Two additional native controls
omit or alter the pinned adapter and require rejection before any child
starts. One VM-fault control preserves the 2023 syscall result.

| Current Data2 group | Accepted cycles | Rejected cycles | Total cycles | Parent stack | Parent touched | Largest sum of VM touched bytes |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Rust ABI port | 5,005,003 | 2,945,456 | 7,950,459 | 2,912 | 634,880 | 2,330,624 |
| CellScript with adapter | 5,562,397 | 2,143,773 | 7,706,170 | 5,152 | 32,768 | 3,399,680 |

All 16 successful and 17 rejected cases agree on the verdict. The
33-case sum falls 3.07%. Successful paths cost 11.14% more in aggregate
and rejected paths cost 27.22% less. The case mix is deliberately skewed
toward boundaries. The three-invocation route costs 556,384 versus
776,574 cycles. One invocation costs 234,623 versus 282,353. An explicitly
empty route costs 74,144 versus 23,873. A 4,097-byte child argument costs
989,995 versus 618,041. The PoC retains its original logging.
All failure exits differ. Multiple-failure cases can also differ in when
they stop. For example, the native parent validates the inner vector count
before it starts any child.

Stack measures maximum observed guest stack-pointer displacement from
entry after argv. The highest per-VM displacement across these cases
equals the respective parent maxima. Touched bytes count guest pages,
including loaded programs and VM accesses. The last column sums those
bytes separately per VM and takes the largest case. Sequentially executed
children make that sum different from peak live memory. These observations
provide no host RSS or universal memory bound.

## Size, maintenance and verification

| Program | ELF bytes | Occupied CKB at 41 bytes overhead per code Cell |
| --- | ---: | ---: |
| Historical parent | 91,160 | 91,201 |
| Current Rust port | 91,000 | 91,041 |
| Native parent | 17,152 | 17,193 |
| Adapter | 9,368 | 9,409 |
| Native parent and adapter | 26,520 | 26,602 |

This assumes an empty-args code Lock, no Type, an 8-byte capacity and
33 bytes of Lock fields. The [local node](SIGNED.md) funds each code Cell
with an extra 100 CKB above ELF length. Shared child and auth binaries
are excluded from both sides. The native and adapter binaries together
are 70.86% smaller than the port. The historical parent's three Rust
modules span 248 lines. The CellScript parent uses 134 lines and the
adapter uses 69, counting blank lines and comments. Generated Molecule
code and support libraries are outside this measure. The native author
still maintains the table bounds, byte offsets, shim and deployment pin.

The [public compiler report](compiler.json) binds exact source and
binary digests, checker evidence, ProofPlan and effects. The independent
checker verifies structural and typed lowering claims. The 46 covered
records include one trusted-external claim. The checker has no internal
proof of shim, child or signature semantics. Five contextual reads
cover dependency cardinality, data, Type, group Lock and witness. Process
effects are SPAWN and WAIT. Lifecycle effects are empty. The
[separate admission replay](../research/admission/README.md) checks the
same ELF in both assurance modes at schema 81. Script executions remain finite
observations with no production equivalence claim.
