#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
rustc="${RUSTC:-/Applications/Violet Agent.app/Contents/Resources/toolchain/bin/rustc}"
# Sign outside iCloud Drive, which can add Finder metadata during linking.
build="$(mktemp -d "${TMPDIR:-/tmp}/hurl.XXXXXX")"
mkdir -p target outputs
"$rustc" --crate-type staticlib --edition=2021 -C opt-level=3 -C panic=abort tools/mac/core.rs -o target/libhurl.a
title="Dead Air"
bundle="$build/$title.app/Contents"
mkdir -p "$bundle/MacOS"
cp tools/mac/Info.plist "$bundle/Info.plist"
clang -O3 -fobjc-arc tools/mac/Hurl.m target/libhurl.a -framework Cocoa -framework QuartzCore -framework AudioToolbox -o "$bundle/MacOS/$title"
codesign --force --sign - "$build/$title.app"
codesign --verify --strict "$build/$title.app"
ditto "$build/$title.app" "$title.app"
codesign --verify "$title.app"
ditto -c -k --keepParent "$build/$title.app" "outputs/$title-Mac.zip"
