#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_BUILD_JOBS=4 CARGO_PROFILE_DEV_DEBUG=0
unset CARGO_TARGET_DIR
./scripts/prepare.sh
target=riscv64imac-unknown-none-elf
mkdir -p target/reference
./scripts/zig.sh
export CLANG=$PWD/scripts/clang AR_riscv64imac_unknown_none_elf=$PWD/scripts/llvm-ar
flags="--remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo --remap-path-prefix=$PWD=/workspace"
for arm in oracle port; do
  dir=target/$arm
  mkdir -p "$dir"
  git -C .deps/upstream archive "$(cat upstream.rev)" | tar -C "$dir" -x
  if [[ $arm == port ]]; then ./research/abi/stage.sh; fi
  args=(-p ckb-combine-lock)
  if [[ $arm == oracle ]]; then args+=(-p child-script-always-success -p child-script-always-failure -p child-script-example -p global-registry -p lock-wrapper); fi
  RUSTFLAGS="$flags -Cpasses=lower-atomic" cargo build --locked --manifest-path "$dir/Cargo.toml" --target "$target" --release "${args[@]}"
  bin=$dir/target/$target/release
  cp "$bin/ckb-combine-lock" "target/reference/$arm"
  if [[ $arm == oracle ]]; then
    cp "$bin"/{global-registry,lock-wrapper} target/reference/
    for child in always-success always-failure example; do
      cp "$bin/child-script-$child" "target/reference/$child"
    done
  fi
done
RUSTFLAGS="$flags" cargo build --locked --manifest-path adapter/Cargo.toml --release --target "$target"
cp "adapter/target/$target/release/combine-argv" target/reference/adapter
cp .deps/upstream/ckb-debugger-tests/templates/bin/{auth,secp256k1_data} target/reference/
cargo run --locked
