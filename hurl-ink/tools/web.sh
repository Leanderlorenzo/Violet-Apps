#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
mkdir -p target dist
if [ -n "${WASM_SYSROOT:-}" ]; then
  bin="${VIOLET_RESOURCES:-/Applications/Violet Agent.app/Contents/Resources}/toolchain/bin"
  set -- "$bin/rustc" --sysroot "$WASM_SYSROOT" -C "linker=$bin/rust-lld"
else
  set -- rustc
fi
"$@" --edition=2021 --target wasm32-unknown-unknown --crate-type=cdylib -Copt-level=3 -Cstrip=symbols -Cpanic=abort -Clto=yes apps/hurlink/src/main.rs -o target/hurl.wasm
python3 - <<'PY'
from pathlib import Path
from base64 import b64encode
data=b64encode(Path("target/hurl.wasm").read_bytes()).decode("ascii")
html=Path("tools/play.html").read_text().replace("__WASM__",data)
# Older bookmarks and the Arcade catalog still use the original path.
for name in ("Dead-Air.html", "Hurl-Ink.html"):
    Path("dist", name).write_text(html)
PY
