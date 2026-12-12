#!/usr/bin/env bash
# SPDX-License-Identifier: MIT
# Use the debugger release requested by the upstream Makefile for the 2023 syscall ABI.
set -euo pipefail
cd "$(dirname "$0")/.."
export CARGO_BUILD_JOBS=4 CARGO_PROFILE_DEV_DEBUG=0
unset CARGO_TARGET_DIR
[[ -f target/reference/oracle ]] || ./scripts/build.sh
cmp target/reference/oracle target/oracle/target/riscv64imac-unknown-none-elf/release/ckb-combine-lock
out=$PWD/target/historical
mkdir -p "$out"
archive="$out/debugger.tar.gz"
if [[ ! -f "$archive" ]]; then
  curl --fail --location --proto '=https' --proto-redir '=https' --max-time 120 \
    https://github.com/XuJiandong/ckb-standalone-debugger/releases/download/ckb2023-0621/ckb-debugger-linux-x64.tar.gz \
    -o "$archive"
fi
printf '%s  %s\n' 8505dac6bfeef7473603af854c7c9542bb1a65a291b8f9ee50116ab969e75547 "$archive" | sha256sum -c -
tar -xzf "$archive" -C "$out" ckb-debugger LICENSE
printf '%s  %s\n' 84c06e7282ebe6327601fb8f16e15a8fa1b08d08cf1f8a5cc3f2ccf155e05ec0 "$out/ckb-debugger" | sha256sum -c -
cd target/oracle/ckb-debugger-tests
cargo +1.76.0 build --locked --bin cl-always-success --bin cl-child-script --bin cl-always-success-3i3c --bin cl-cl-always-success --bin negative
printf 'generator\tlock_index\texit\tcycles\n' > "$out/rows.tsv"
run_fixture() {
  local name=$1 index=$2 expected=$3 log="$out/$1.$2.log"
  if [[ $expected == 0 ]]; then
    ./target/debug/"$name" > "$out/$name.json"
  else
    ./target/debug/negative "$name" > "$out/$name.json"
  fi
  "$out/ckb-debugger" --tx-file="$out/$name.json" -s lock --cell-index="$index" > "$log" 2>&1 || [[ $expected != 0 ]]
  grep -Fxq "Run result: $expected" "$log"
  local cycles
  cycles=$(sed -nE 's/^Total cycles consumed: ([0-9]+).*/\1/p' "$log")
  [[ $cycles =~ ^[1-9][0-9]*$ ]]
  printf '%s\t%s\t%s\t%s\n' "$name" "$index" "$expected" "$cycles" >> "$out/rows.tsv"
}
run_fixture cl-always-success 0 0
for i in 0 1 2; do run_fixture cl-always-success-3i3c "$i" 0; done
run_fixture cl-cl-always-success 0 0
run_fixture cl-child-script 0 0
run_fixture cl-always-failure 0 84
run_fixture cl-child-script-config-hash-error 0 86
run_fixture cl-child-script-sig-error 0 84
run_fixture cl-cl-always-failure 0 84
run_fixture cl-index-error 0 83
run_fixture cl-vec-index-error 0 82
run_fixture cl-witness-length-wrong 0 85
cat "$out/rows.tsv"
