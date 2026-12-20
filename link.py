#!/usr/bin/env python3
import os, pathlib, sys
sdk = pathlib.Path(os.environ["VIOLET_TOOLCHAIN"]).resolve()
args = [a for a in sys.argv[1:] if a not in ["-no-pie", "-static", "-pie"]]
args = [a[:-6] + "rcrt1.o" if a.endswith("/crt1.o") else a for a in args]
exe = str(sdk / "bin/clang")
os.execv(exe, [exe, "--target=aarch64-linux-musl", "--sysroot=" + str(sdk / "sysroot/aarch64-unknown-linux-musl"), "-fuse-ld=lld", str(sdk / "sysroot/aarch64-unknown-linux-musl/relro-seal.o"), *args])
