#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_BUILD_JOBS=4 CARGO_PROFILE_DEV_DEBUG=0
unset CARGO_TARGET_DIR
./scripts/replay-signed.sh
cargo fmt --check
cargo fmt --check --manifest-path adapter/Cargo.toml
rustfmt --edition 2021 --check research/abi/spawn_v2.rs
cargo test --locked --test pair -- --test-threads=1
cmp docs/results.json target/results.json
cmp docs/registry.json target/registry.json
cmp docs/wrapper.json target/wrapper.json
cmp docs/joint.json target/joint.json
./scripts/historical.sh
cmp docs/historical.tsv target/historical/rows.tsv
