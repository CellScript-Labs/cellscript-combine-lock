# Signed spending and legacy interaction

[The archive](signed.json) contains public local transactions and node
receipts for the exact [artifact inventory](compiler.json). It uses CKB
0.207.0, [revision f7fa443](https://github.com/nervosnetwork/ckb/tree/f7fa4436737756f97a24e254f22c13a36316ecea),
on the disposable `ckb_integration_test` chain. The node binary digest
recorded in the archive identifies the local build. The version guard
checks its release and short revision.

## Spending sequence

At height 163 the integration faucet deployed the Rust ABI port, native
Lock, argv adapter, upstream example child and original auth ELF at
output indices 0 through 4. The locally deployed code Cells use
always-success Locks, each funded at ELF length plus 100 CKB. The
secp256k1 data dependency comes from genesis output 3. Its CKB data
hash matches the fixture data. The [ABI study](../research/abi/README.md)
documents why the Rust parent must use the current process call.

Deployment outputs 5 through 8 each hold 1,001 CKB. The two distinct
Data2 Lock programs consume their own funded Cells, with identical
configuration arguments and the same child key hash. Each spend returns
the funds under the standard secp Lock with a fee of 1 CKB. The
[runner](../node/src/main.rs) uses a new random key in memory and needs
no wallet credentials.

| Height | Inputs | Lock groups | Packed bytes | Group cycles | Total |
| ---: | --- | --- | ---: | ---: | ---: |
| 166 | 5 | Rust port | 599 | 3,391,339 | 3,391,339 |
| 169 | 6 | CellScript | 636 | 3,474,612 | 3,474,612 |
| 172 | 7 and 8 | Rust port, CellScript | 947 | 3,435,709 and 3,486,035 | 6,921,744 |

Each group contains one input and one 222-byte WitnessArgs. Its Lock
field holds a canonical CombineLockWitness with the selected route,
one 65-byte signature and the committed child configuration. The signer
zeros exactly the nested signature, then hashes the transaction hash,
little-endian u64 witness length and complete placeholder witness using
CKB BLAKE2b. These fixtures have no extra witnesses. The example child
computes its own message and invokes the PoC's auth ELF. The native
parent and port both use that same example child and data. Signatures
cover distinct input references. The native single-group transaction
adds one 37-byte code dependency. Absolute cycles can vary with signatures.

The runner uses dry-run verification before submission. It requires
commitment of the submitted witnesses and raw transaction hash, checks
each new live output against its exact data and verifies consumption
of the source Cells. Every mode also has four negative dry runs against
the last group before submission. Altered bodies are signed separately.
In the zero-signature control the target slot stays zeroed. Any preceding
group remains signed.

| Control | Port | Native | Mixed, input 1 |
| --- | ---: | ---: | ---: |
| Select route 1 in a one-route configuration | 83 | 5 | 5 |
| Sign an alternate configuration under the original Lock | 86 | 5 | 5 |
| Remove child from port, or adapter from native | 1 | 5 | 5 |
| Present a zeroed signature to the example child | 84 | 1 | 1 |

## Replay and fresh node

```sh
./scripts/replay-signed.sh
CKB_BIN=/absolute/path/to/ckb ./scripts/node.sh
```

The first command requires the [build tools](../README.md) and local
pinned source checkouts. The [offline verifier](../node/src/receipts.rs)
reconstructs the deployment bytes, genesis dependencies, input outpoints,
funding outputs, signature preimages and recovered public keys. It verifies
the header hashes and transaction roots with the archived cellbases.
Every accepted group's measured cycles must sum to the recorded dry-run
cost. Every rejection must fail in the expected Lock with the recorded
exit. Five altered-evidence controls cover deployment digests, headers,
the native witness, the second mixed witness and a negative exit code.
Reconstruction omits faucet ancestry, intermediate blocks and finality.

The second command runs a fresh isolated local chain and replays its
receipts. The [wrapper](../scripts/node.sh) can also build the upstream
node with Rust 1.95.0 and its host prerequisites if `CKB_BIN` is unset.
Allow the test host to bind its local ports. Each run writes a new
`target/devnet.*` directory and removes the node data on exit. Fresh
keys and block headers produce different hashes. No public network or
existing wallet is used.
