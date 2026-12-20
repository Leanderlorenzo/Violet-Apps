# MAD MAX native VioletOS preview

This is the editable native C source for the published driving preview. The original geometry and vehicle data are included as C arrays. The renderer includes the lighting, shadows and performance work used in the native preview release.

The phone.c entry point includes the scene and traffic data and the handling and collision headers. Build it with Violet Agent native C app support in an apps/<package>/phone.c workspace. No JavaScript runtime or downloaded graphics assets are needed.

Controls use the left and right screen halves for steering, hold/release for the native driving effects, and the top-right pause control. Pursuits, collisions and armour damage are implemented. Audio, later modes and some original effects remain unfinished. There is no save file in this preview.

Original game and assets by Leander Lorenzo. Native adaptation uses the original vehicle geometry and translated handling and pursuit equations. The original source revision is recorded in source-revision.txt.

The corresponding published preview artifact has SHA-256 3b5258161123d7f4033cb059d79aa6858a6ff7384048929fc3be7373bc16bc0b. Rebuilding with a different toolchain can change the binary bytes.

The source is suitable for private Mod copies with independent package names.
