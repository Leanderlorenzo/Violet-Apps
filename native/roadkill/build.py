#!/usr/bin/env python3
"""Build the editable native Roadkill application with Violet's ARM64 SDK."""
import os, pathlib, subprocess, sys
root = pathlib.Path(__file__).resolve().parent
sdk = pathlib.Path(os.environ["VIOLET_TOOLCHAIN"]).resolve()
out = pathlib.Path(os.environ.get("ROADKILL_BUILD_DIR", root / "build")).resolve()
out.mkdir(parents=True, exist_ok=True)
q = root / "quickjs"
payload = b"".join((root / n).read_bytes() for n in ["platform-render.js", "game.js", "target-loop.js"])
(out / "embedded-target.h").write_text("static const unsigned char embedded[]={" + ",".join(map(str, payload)) + ",0};\nstatic const unsigned int embedded_len=" + str(len(payload)) + ";\n")
flags = ["--target=aarch64-linux-musl", "--sysroot=" + str(sdk / "sysroot/aarch64-unknown-linux-musl"), "-O2", "-ffreestanding", "-fPIE", "-funsigned-char", "-fwrapv", "-D_GNU_SOURCE", '-DCONFIG_VERSION="2026-06-04"', "-I" + str(root / "compat"), "-I" + str(q), "-I" + str(out), "-ffile-prefix-map=" + str(root) + "=/src/roadkill"]
objects = []
for source in [q / (n + ".c") for n in ["quickjs", "dtoa", "libregexp", "libunicode", "cutils"]] + [root / "embed-target.c"]:
    obj = out / (source.stem + ".o")
    subprocess.run([str(sdk / "bin/clang"), *flags, "-c", str(source), "-o", str(obj)], check=True)
    objects.append(str(obj))
subprocess.run([str(sdk / "bin/llvm-ar"), "crs", str(out / "libengine.a"), *objects], check=True)
env = dict(os.environ, ENGINE_LIB_DIR=str(out), CARGO_TARGET_DIR=str(out / "target"), CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=str(root / "link.py"))
env["RUSTFLAGS"] = "--remap-path-prefix=" + str(root) + "=/src/roadkill -C linker-flavor=gcc -C relocation-model=pic -C link-arg=-static-pie"
subprocess.run(["cargo", "build", "--locked", "--release", "--target", "aarch64-unknown-linux-musl", "--manifest-path", str(root / "renderer/Cargo.toml")], env=env, check=True)
print(out / "target/aarch64-unknown-linux-musl/release/roadkill-standalone")
