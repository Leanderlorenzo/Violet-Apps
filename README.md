# Roadkill for standalone VioletOS

This directory contains editable source for the native Roadkill packaged with Violet Agent. The game and vector artwork are embedded in game.js. It runs through QuickJS and a Rust Canvas renderer using tiny-skia. Touch input and the framebuffer come from VioletOS.

This is the optimized native branch. game.js uses the original game rules and artwork with the updated frame scheduler. platform-render.js bridges Canvas operations to the renderer. target-loop.js handles the native frame loop. Audio is not implemented. Software rendering performance varies with the scene and emulator load. Physical handset performance has not been verified by this source preparation.

## Build

Install Rust with the aarch64-unknown-linux-musl target and make cargo available on PATH. Python 3 is required. Obtain the ARM64 toolchain from a Violet Agent distribution. Point VIOLET_TOOLCHAIN at its Contents/Helpers/toolchain directory, or the equivalent SDK root containing bin/clang and sysroot/aarch64-unknown-linux-musl.

Run from this directory.

~~~sh
export VIOLET_TOOLCHAIN="/path/to/Violet Agent.app/Contents/Helpers/toolchain"
python3 build.py
~~~

The build uses the pinned Cargo.lock and vendored QuickJS sources. Cargo downloads Rust dependencies on the first build. ROADKILL_BUILD_DIR can select an output directory. The default is build beneath this directory. The script prints the resulting roadkill-standalone executable. It does not install, flash or publish anything.

Keep the package identity roadkill for an upstream release. For a private mod, choose a new package and display name and audit storage before installation.

## Source provenance and notices

The game and artwork are Leander Lorenzo's original Roadkill. Their original ownership and repository terms continue to apply. This directory does not grant a new license to them.

The native QuickJS bridge and Rust renderer are Violet's porting work. QuickJS is distributed under its included MIT license in quickjs/LICENSE. The compatibility stdatomic.h carries its LLVM copyright and Apache license with LLVM exceptions. The full text is in notices/LLVM-LICENSE.txt. Rust dependency license files and package license declarations are in notices. These notices apply to those dependencies individually.

A clean ARM64 build from this directory passed Violet’s ELF validation, including PIE loading and RELRO sealing. It has not yet been launched in Preview or on a physical handset. The portable recipe explicitly links the SDK RELRO seal. The release binary used to identify this source was native Roadkill bundled with Violet Agent. Rebuilding may change binary bytes with compiler configuration or toolchain versions. Match behavior through Preview testing before publishing a new release.
