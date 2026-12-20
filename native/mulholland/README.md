# Experimental Mulholland Drive CPU port

This native C preview includes the original city geometry, vehicle data and translated driving, pursuit and collision logic. The C rasterizer draws inside VioletOS. QuickJS runs the included city generator, and zlib expands the scene data. Third-party source and notices are included under vendor.

This is an experimental CPU port. City updates can still pause rendering and full lighting, audio and game fidelity are unfinished. It must not replace the current stable Mac game automatically. Original game and assets by Leander Lorenzo. Three.js code embedded in city-generator.h carries its MIT notice. QuickJS and zlib notices are in their vendor directories.

Build with Python 3 using build.py --toolchain /path/to/Violet/Contents/Helpers/toolchain --seal-source /path/to/violet-runtime/tools/relro_seal.rs --output /path/to/output. No existing binaries or external source downloads are needed. The build compiles the fixed source list with the selected Violet toolchain.

The phone.c entry point has additional QuickJS and zlib dependencies. A generic single-file C Mod build cannot build this experimental port yet.
