#!/bin/sh
# 在仓库根目录运行。清除工具链 panic 位置可能含有的本机目录。
set -eu
cd "$(dirname "$0")/.."
sysroot=$(rustc --print sysroot)
export RUSTFLAGS="${RUSTFLAGS:-} --remap-path-prefix=$HOME=/home --remap-path-prefix=$sysroot/lib/rustlib/src/rust=/rustc"
cargo build --locked --offline --release --lib --target wasm32-unknown-unknown
cargo run --locked --offline --example reader
