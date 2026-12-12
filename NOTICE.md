# Attribution and handover

The [original repository](https://github.com/cryptape/ckb-combine-lock-poc/tree/446fc2a3dc1d476b35fa47e44eae9ed92c0d6179)
is copyright (c) 2023 Cryptape and distributed under the
[MIT license](licenses/ckb-combine-lock-poc-MIT.txt). Git history credits
xjd, Mohanson and Quake Wang on the parent entry. Preserve attribution to all
upstream contributors for the original design, [Molecule schema](https://github.com/cryptape/ckb-combine-lock-poc/blob/446fc2a3dc1d476b35fa47e44eae9ed92c0d6179/crates/types/combine_lock.mol),
reference programs, tests and demonstration child.

New implementation, adapter and tooling are copyright (c) 2026 CellScript
Grand Translation Programme contributors, [MIT](LICENSE). The local node
utilities, comparison infrastructure and admission scripts adapt MIT work
from the same contributors in [Unique Cell](https://github.com/CellScript-Labs/cellscript-unique-cell/tree/62eddd717f1a508eed06a35c812624902dd43669),
[iCKB](https://github.com/CellScript-Labs/cellscript-ickb/tree/0e3752b427ab0ba7dfaaf666e76940922efb5813)
and the [ML-DSA and Falcon Zig bootstrap](https://github.com/CellScript-Labs/cellscript-mldsa-falcon/tree/7e1d23eb76261b3787336237e066132739df7171).
Keep the MIT notice with derivatives.

External programs and tools retain their respective upstream licenses.
The runners load sources or binaries from pinned checkouts and downloads.
The original auth ELF and secp data come from the PoC test templates.
The signed archive stores digests for deployed program bytes. No bundled
copy of the upstream tools or chain data is required.

Keep [upstream.rev](upstream.rev), [compiler.rev](compiler.rev),
[node/ckb.rev](node/ckb.rev), the research [compiler](research/admission/compiler.rev)
and [SDK](research/admission/sdk.rev) pins with the evidence and lockfiles.
Any change to a code identity requires fresh verification of its dependency
claims. Preserve the older receipts and record the exact scope of each
new result in the [feedback register](CELLSCRIPT_FEEDBACK.md).
