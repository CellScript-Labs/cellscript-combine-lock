# Developer and Architect admission

This experiment replays [the signed archive](../../docs/signed.json)
with frozen [CellScript](compiler.rev) and [Rust SDK](sdk.rev) Git
objects. Run from the repository root using [the baseline tools](../../README.md)
and Node.js with built-in TypeScript support, tested at v26.13.1.
Supply a local compiler checkout containing the research revision. A
second argument provides a local SDK checkout, otherwise the wrapper
fetches the pinned SDK. A research checkout may be needed for this
compiler revision. Public CI uses the independent baseline.

```sh
./research/admission/replay.sh /path/to/CellScript /path/to/ckb-sdk-rust
```

[Preparation](prepare.sh) extracts exact commits under the ignored
`target/admission-deps` and rejects changed prior extracts.
[The runner](src/main.rs) stages [the locked package](../../combine/Cell.lock)
and compiles ordinary and independently checked versions. Both ELF
outputs are byte-identical to the public compiler output. The code
deployment and signatures consequently stay unchanged. This check runs
before any claims about the archived transactions.

The [evidence ledger](evidence.json) retains both admission results,
the network and all transaction hashes. Each Recipe binds every physical
input and destination. Developer uses compiled-source assurance.
Architect binds the independent metadata, source map, lowering record
and executable. Both profiles select the native `unlock` Lock only.
The Rust port, adapter, example child and original auth are external
dependencies. Only the adapter has a static trusted-verifier declaration
in the native parent. The signed node replay separately checks all
transaction scripts.

| Transaction | Developer and Architect | Native script group |
| --- | --- | --- |
| Rust port only | Both decline a zero-artifact bundle | None |
| Native | Exact 636 signed bytes | Global input 0, group index 0 |
| Mixed | Exact 947 signed bytes | Global input 1, group index 0 |

All three transactions committed on local CKB. Only the last two have
native artifacts. Both admission modes enforce the nonempty-artifact
rule. The native code dependency occupies slot 0 or 1 respectively.
All input outpoints, dependencies, fee and original witness bytes are
preserved. Each builder encodes an empty parameter list for the native
entry. The application supplies the original Lock field containing the
child configuration and signature.

Controls alter a nested signature under a stale commitment for each
witness, swap dependencies, bind the Recipe to the port and mix assurance
modes. The commitment and artifact checks leave cryptographic verification
to CKB-VM. `execution: not-executed` describes the materializer. The
[SDK test](check.mjs) separately loads both generated TypeScript modules
and checks entry shape and every actual Lock field against the archive.
Full generated outputs stay in `target/admission-review`.

The public schema 79 reports 43 runtime obligations and one trusted
external. Research schema 80 reports 45 runtime obligations and one
trusted external. Two new records describe the dynamic dependency scan
and adapter. The effects and exact machine code agree. See
[CL-02](../../CELLSCRIPT_FEEDBACK.md) for the compatibility implications.
