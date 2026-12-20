#!/bin/sh
set -eu
root="$PWD"
cd rust
RES="/Applications/Violet Agent.app/Contents/Resources"
mkdir -p .build
test -e .build/violet || ln -s "$RES/violet-runtime/apps/lib/violet" .build/violet
export CARGO_HOME="$root/rust/.build/cargo" CARGO_TARGET_DIR="$root/rust/.build/target" RUSTC="$RES/toolchain/bin/rustc"
if [ ! -e "$CARGO_HOME/registry" ];then mkdir -p "$CARGO_HOME"; cp -R "$RES/toolchain/cargo-home/registry" "$CARGO_HOME/";fi
f=apps/highmoon/src/proof.rs
cp "$f" .build/proof-original.rs
trap 'cp .build/proof-original.rs "$f"' EXIT
if ! grep -q 'fn nightwire' "$f";then
sed -i '' '/^pub fn preview() {/a\
    if std::env::var_os("NW").is_some(){ return nightwire(); }
' "$f"
cat ../tools/samples.rs >>"$f"
fi
"$RES/toolchain/bin/cargo" build --features proof --offline --locked -p highmoon
NW=yes .build/target/debug/highmoon --proof > sounds
node ../tools/mix.mjs
