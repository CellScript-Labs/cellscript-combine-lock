#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
# Apply to an extracted archive under target/port only.
set -euo pipefail
cd "$(dirname "$0")/../.."
pkg=target/port/contracts/ckb-combine-lock
cmp "$pkg/src/entry.rs" .deps/upstream/contracts/ckb-combine-lock/src/entry.rs
cp research/abi/spawn_v2.rs "$pkg/src/"
sed -i '/^mod entry;$/a mod spawn_v2;' "$pkg/src/main.rs"
sed -i 's/high_level::{load_script, spawn_cell}/high_level::load_script/; s/let spawn_ret = spawn_cell(/let spawn_ret = crate::spawn_v2::spawn_cell(/' "$pkg/src/entry.rs"
printf '\nckb_std_current = { package = "ckb-std", version = "=0.17.2", default-features = false }\n' >> "$pkg/Cargo.toml"
patch -s -p1 -d target/port < research/abi/dependencies.patch
