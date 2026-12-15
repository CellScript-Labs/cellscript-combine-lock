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
Extra inner records are allowed. The native implementation checks selected child indices, inner witnesses and child exits in route order. Comparisons of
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
exercise its existing argv cursor path. The registry and wrapper have separate entries below.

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

## Registry and wrapper

The [Type](../registry/src/main.cell) binds the initial hash to the first
packed input and absolute output index. Its [shared range logic](../ranges/src/main.cell)
checks disjoint inputs, complete output coverage and ordered adjacency.
Insertion preserves the original head Lock, capacity and data after the
next hash. Each new owner Lock must occur exactly once among the inputs.
The implementation walks endpoints by scanning outputs, so large batches
can cost more than the original in-memory sort.

The [wrapper](../wrapper/src/main.cell) identifies registry inputs and
validates the same chain. An unchanged insertion head can finish locally.
When a dependency supplies the range, it checks the registry, wrapper code,
hash type, interval and the committed Script on the direct witness path.
The immutable original wrapper rechecks dynamic routes, interprets the
configuration or lazy witness and builds the variable arguments for EXEC.
A missing engine rejects. The [joint transaction](joint.json) combines
an insertion head, a spending asset and the registry Type. Its three
measured groups sum to 622,191 cycles and 860 transaction bytes upstream,
874,885 cycles and 897 bytes in the translation. These tests exercise
CKB-VM. [Signed node spends](SIGNED.md) cover the direct Lock.

## Cost of the paired groups

| Entry | Arm | Pairs | Cycles | Tx B | Packed witness B | Payload B | Instructions | ECALL | Peak stack B | Peak touched B |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Direct | reference | 33 | 7,950,459 / 989,995 | 27,850 / 4,610 | 17,635 / 4,302 | 17,223 / 4,290 | 2,195,277 / 460,319 | 414 / 28 | 2,912 | 634,880 |
| Direct | native | 33 | 8,389,674 / 770,428 | 29,145 / 4,647 | 17,635 / 4,302 | 17,223 / 4,290 | 1,048,343 / 204,061 | 1,304 / 86 | 5,328 | 634,880 |
| Registry | reference | 25 | 2,569,605 / 217,079 | 15,068 / 1,087 | 100 / 4 | 0 / 0 | 1,000,454 / 101,576 | 410 / 38 | 2,976 | 622,592 |
| Registry | native | 25 | 2,241,191 / 259,860 | 15,068 / 1,087 | 100 / 4 | 0 / 0 | 783,299 / 99,504 | 984 / 127 | 3,872 | 28,672 |
| Wrapper | reference | 18 | 2,491,407 / 261,764 | 12,862 / 1,135 | 2,052 / 114 | 1,836 / 102 | 782,316 / 84,704 | 305 / 28 | 3,232 | 663,552 |
| Wrapper | native | 18 | 2,481,525 / 458,268 | 13,454 / 1,172 | 2,052 / 114 | 1,836 / 102 | 597,262 / 118,620 | 694 / 67 | 4,560 | 663,552 |

Totals / maxima include rejected groups. Stack and touched pages use the
largest individual VM, including children. The [direct](results.json),
[registry](registry.json) and [wrapper](wrapper.json) groups agree on all
76 numeric exits. The missing-engine control is additional. All three
[checked builds](compiler.json) report zero strict issues.
The direct ELF is 17,008 B and its adapter is 9,368 B compared
with the 91,000 B port. The registry uses 20,272 B
versus 76,232 B. The wrapper adds 21,688 B to its
116,856 B external dependency when dynamic execution is required. These
are code lengths before deployment overhead. No production equivalence
is claimed.
