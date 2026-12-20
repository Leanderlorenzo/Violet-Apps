#!/bin/sh
# Build against the SDK and offline registry that ship with Violet Agent.
set -eu
cd "$(dirname "$0")/.."
res="${VIOLET_RESOURCES:-/Applications/Violet Agent.app/Contents/Resources}"
export VIOLET_TOOLCHAIN_DIR="$res/../Helpers/toolchain"
export PYTHONDONTWRITEBYTECODE=1
runtime="$res/violet-runtime"
if [ ! -d .cargo-home ]; then
  mkdir -p .cargo-home
  cp -R "$res/toolchain/cargo-home/registry" .cargo-home/
fi
cat > Cargo.toml <<END
[workspace]
members = ["apps/*"]
resolver = "2"
[workspace.dependencies]
violet = {path = "$runtime/apps/lib/violet", default-features = false}
[profile.release]
panic = "abort"
[profile.agent]
inherits = "release"
opt-level = 3
lto = "thin"
codegen-units = 1
strip = "symbols"
END
mkdir -p dist
"$VIOLET_TOOLCHAIN_DIR/bin/python3" "$runtime/tools/agent_build.py" build hurlink "$PWD"
# The installer reads the audio-out capability from the packaged build.
cp target/agent-out/hurlink dist/hurlink
