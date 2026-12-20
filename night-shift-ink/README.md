# Night Shift · Ink

[Play the ink edition](https://violet-phone-studio.leanderlorenzo.chatgpt.site/?app=nightshiftgame&intro=0&edition=ink)

This edition keeps the original levels, agent, guards, camera, controls and action timing. The ink pass draws the architecture in dark washes with fine hatching and broken outlines. The character shading separates the folded fabric and hair into bands of light. Flashlight cones retain their original reach and occlusion. The visual cadence targets 20 fps while the game processes input, motion and sound independently.

A one-touch stealth game for VioletOS and browsers. Start on the roof, descend through Operations and Freight, then cross the underground pump hall to reach the director in Command.

## Play

The game opens upright on VioletOS. To play sideways, tap Pause and choose **Use Landscape**, then turn the handset with its top edge to the left. Choose **Use Portrait** to go back. The browser version follows your screen automatically. Each new floor gives you time to look around until the first tap.

- Tap the floor to walk. Two white rings spread out from your tap and fade. If the spot is blocked, you walk to the nearest reachable point. Hold and drag to steer. Tap near your feet to stop.
- Walk up to a guard to start a takedown automatically, even during an alert. This works if the guard walks up to you too. The nearest guard within 1.22 metres gets a brief white outline as you step in. Walls, closed doors and furniture block contact. A longer movement order resumes afterward.
- Tap anywhere on a guard once to give them priority over other guards. A white outline follows your selection. Your agent follows that guard around corners and through doors, then starts the takedown automatically at close range. You can lift your finger immediately. Tap another guard to switch targets or tap the floor to cancel and walk there. You can also tap the next guard during a takedown to queue the next approach.
- Your agent wears the brighter gray suit. The suit also picks up reflected light from nearby beams. Stay out of the bright part of each moving cone. A red beam signals an alert. Three hits end the attempt. You can retry at the beginning of that floor.
- Furniture and walls are fixed. Tap past an obstacle to route around it. Taps during the close-range action queue your next movement.
- The camera keeps the same scale during movement, takedowns and lift travel. A hit gives a brief pause, directional camera kick, stagger and a low thump. The red pulse is strongest on the side of the hit. A new tap during recoil sets the next destination. Other patrols keep moving.
- **KILLS** counts all kills in this run. The gold number beside **TO LIFT** counts down from two on each descent floor. When **LIFT READY** appears, follow the gold lift marker and walk up to the doors. Extra kills add to the total. The next lift still needs two new kills. Retrying a floor restores your total at the start of that floor.
- On the last floor the counter names the **DIRECTOR**. Find him in the map room. He wears a tan suit and carries a case. He is the only required target on this floor.
- Pause at the upper right to toggle sound or restart a floor or the whole contract.

Open **Night Shift Ink.html** in a browser with WebAssembly and pointer events. All content is embedded. On mobile, use a browser that can run local HTML or serve the file on a web server. Some file preview apps cannot execute scripts. Progress uses local storage when the browser permits it. Audio begins on your first interaction. On slower devices the browser lowers render resolution after a sustained period of slow frames. Touch coordinates, the view of the building and movement timing remain independent of render resolution.

Install **Night Shift Ink.vbdl** in Violet Agent. The technical identifier `sunfall` is retained so that this build updates the previous variant in place. The original game's `nightshift` app and its save remain separate. The browser uses `sunfall.v1`. The native build keeps its checkpoint in `/data/sunfall1`. The alternate executable lives in `dist/sunfall.violet`. Audio output is the only requested capability.

## Building

| Floor | Footprint in metres | Routes |
| --- | --- | --- |
| Roof | 26 × 18 | Parapet walk, generator bank and communications rooms |
| Operations | 32 × 16 | Long gallery with side routes through records and the offices |
| Freight | 28 × 22 | Dispatch office, storerooms and loading lanes |
| B1 Pump hall | 28 × 22 | Parallel service corridors with cross passages between the tanks |
| B2 Command | 30 × 18 | Server aisles and two entrances to the map room |

## Source

- `engine.c` contains the projection, depth rasterizer, static lighting bake and entry points.
- `building.h` builds shafts and props from individual solid pieces. `plans.h` contains the five floor plans and `patrols.h` defines 44 guard routes and the director’s movements. Dimensions are in metres with Y up.
- `play.h` contains tap routing, patrols, damage, animation clocks and the floor sequence.
- `action.h` chooses among ten paired animations using the approach angle, the guard’s alert state, movement, recent player damage and the moves already seen. Four are staged from behind, two from the side and four face-to-face. When a guard has spotted you, a bracing reaction carries through the start of the animation. The flashlight follows the moving hand and the alert colour fades. Nearby walls limit how far the pair can turn. Both performers share a clock, with a hold and pull before release. The animations last 1.28 to 1.50 seconds plus a brief pause at contact.
- `effects.h` handles droplets and pools.
- `cast.h` holds the vertex positions, normals, bone weights, garment pigments and occlusion used by the character renderer. `actors.h` skins the triangles to a 13-joint skeleton and computes the lighting on the 3D surfaces.
- `pose.h` drives the skeleton. It samples the retargeted walk and run cycles in `strides.h`, computes foot roll, and blends locomotion with paired actions, impacts and falls. Both poses are evaluated before lighting so each flashlight follows the moving hand. During a hit, only the player reacts. Each sleeve follows the orientation of its own elbow through the recovery. The feet, pelvis and shoulders contribute separate shadow samples.
- The desktop 1152 × 648 frame draws its world at 576 × 324 and expands each pixel to a 2 × 2 block. The text runs at the full display resolution. Violet uses a 360 × 764 portrait grid or 764 × 360 landscape grid. The camera uses a fixed 1.08× magnification, with less sideways pull toward the building centre in portrait. The printed color is calculated in the renderer. The static pass in `print.h` uses surface coordinates to keep hatching and stippling fixed during camera movement. The final pass in `impression.h` inks seams by comparing the materials, depths and silhouettes of the visible meshes.
- `render.h` draws shadows, swinging doors, sliding lift panels, volumetric flashlight samples, the moving elevator cage, dust, rain and color grading.
- `hud.h` and `letters.h` contain the game interface and original seven-row bitmap alphabet. The score uses hand-drawn nine-row capitals and fixed-width thirteen-row digits in `tally.h`. Both faces use integer pixel scaling.
- `acoustics.h` records water, rugs and metal thresholds as the building is constructed. The shoe position, foot, gait, surface and distance shape the heel and toe sounds. A lower, quieter sound carries through intervening walls.
- `foley.h` holds the ten sets of sound cues and nine material responses. `action.h` times the air movement, grip, contact and release to the paired animation. The contact sound layers a low transient, a rough scrape, a short metallic resonance and delayed droplets. The separate follow-through waits for the animation to resume after the impact pause.
- `audio.h` synthesizes the voices, room tone, door and lift movement, and short reflections on the device. The browser and VioletOS use the same mono mixer. All sounds use random streams independent of gameplay. No audio files need to load.
- `shell.html` contains the browser host. `phone.c` presents each frame at 2× on a 720 × 1600 VioletOS display, keeping the 72-pixel system area clear.

## Build

From this directory on a Mac with Python 3 and Violet Agent, run the following.

```sh
python3 build.py
```

The result appears in `dist/`. Set `VIOLET_AGENT_APP` to the app bundle path if it is outside /Applications. The browser-only build uses `python3 build.py web` and can alternatively use Clang with wasm32 support and wasm-ld on PATH. The VioletOS build uses `python3 build.py phone` with the Violet Agent toolchain and its executable and bundle checks.

## Tests

```sh
clang -O2 -fsanitize=address,undefined -fno-sanitize-recover=all checks.c -o build/checks
./build/checks
clang -O3 -ffast-math soundcheck.c -o build/soundcheck
./build/soundcheck build/reel.pcm
clang -O3 -ffast-math -DTEST_PHONE rehearsal.c -o build/handset
./build/handset
./build/handset wide
node touch.mjs
node rates.mjs
node timing.mjs
node verify.mjs
```

Run the build first. The audio check exercises all ten animation timelines at 44.1, 48 and 96 kHz, checks that the contact sounds trigger on the right frame and verifies peak levels, mute, pause and surface tags. With the optional filename, it records all ten moves in order followed by three footsteps on each surface. The raw file is mono signed 16-bit PCM at 48 kHz. The accompanying listening reel raises only the footstep section by 12 dB for comparison. The checks cover automatic contact at 20, 30, 60 and 120 Hz, open and closed passages, moving patrols, steering, priority, interruption during a hold, tap placement during camera kick and audio levels. They run each paired animation in four orientations. They check joint continuity, jacket contact, release timing and landing. They also test a live alert followed by a hit and a face-to-face encounter, and verify that consecutive takedowns vary. Other checks cover tap feedback, the top counter, lift requirements on all floors, checkpoint totals, the final objective, 16 hit directions, recovery and isolation of guard poses, nearest-surface drawing behind walls, distinct hand paths, timing, stance transitions, footstep levels, joint rotations, limb lengths, foot contact, movement continuity, beam contrast, guard detection, paired movement, stationary cover, recoil, retry, pathfinding, patrols and menus. The handset rehearsals exercise portrait and landscape input, screen mapping and the reserved system area. The touch tests run the HTML event handlers and WebAssembly in six simulated phone layouts. They check ground taps beside a guard, guard selection, finger movement, an extra contact, rotation in mid-approach, and pausing and resuming. The camera stays at a fixed scale throughout each five-floor run. The rates test repeats the opening encounter at seven simulated frame rates from 20 through 120 Hz. The timing test checks automatic browser resizing. The final test replays 56 screen taps against the WebAssembly in the HTML and verifies completion, sound, pause, replay and checkpoint restore. The browser replay finishes in 6,351 simulation steps and 2,117 rendered frames with 15 takedowns, four alerts and one hit. The portrait recording uses 6,353 simulation steps with 15 takedowns, three alerts and full health. The short video contains seven excerpts from a single portrait run across all five floors.

To reproduce the video, compile `rehearsal.c` with TEST_PHONE and pass a file path for the sound. Standard output contains 360 × 764 BGRA frames at 20 fps. The audio is mono signed 16-bit little-endian PCM at 48 kHz.

```sh
clang -O3 -ffast-math -DTEST_PHONE rehearsal.c -o build/rehearsal
./build/rehearsal build/audio.pcm | ffmpeg -f rawvideo -pix_fmt bgra -s 360x764 -r 20 -i - -vf scale=720:1528:flags=lanczos -c:v libx264 -preset veryfast -crf 14 -pix_fmt yuv420p build/silent.mp4
ffmpeg -i build/silent.mp4 -ar 48000 -ac 1 -f s16le -i build/audio.pcm -c:v copy -c:a aac -b:a 160k -movflags +faststart dist/playthrough.mp4
```

The playthrough is a deterministic capture of the game running on the host. Its frame rate describes the video. Hardware performance on a physical Violet handset remains unmeasured.

## Character source

The game and standard builds are self-contained. The credits and source links for the adapted MakeHuman models and CMU recordings are in `CREDITS.txt`.

The fitted and simplified meshes are in `sculpts.json`. Each entry contains three-dimensional positions in metres and an indexed list of triangles. They were fitted to the adult male base and reduced in Blender. The rest skeleton is in `joints.json`. To edit surface response, joint influences or local colouring, change `bake_mesh.py` and run it with Python 3 and NumPy to regenerate `cast.h`.

To regenerate `strides.h`, put [07_01.bvh](https://raw.githubusercontent.com/una-dinosauria/cmu-mocap/09a07f54f3bbb58797325f009282d0b2048a2871/data/007/07_01.bvh) and [09_01.bvh](https://raw.githubusercontent.com/una-dinosauria/cmu-mocap/09a07f54f3bbb58797325f009282d0b2048a2871/data/009/09_01.bvh) in this directory, then run `python3 bake_motion.py` with NumPy installed. The script resolves the BVH hierarchy, removes the global trajectory, samples a full gait cycle, and corrects the loop seam. The game uses distance traveled to advance the cycle, keeping stride timing independent of frame rate.

## Reference study

The supplied stills informed the line weight, material separation and use of warm light against cool shadows. The two GIFs both use 50 ms frames. No reference images are embedded. The rooftop, office suites, freight corridors, pump hall and command floor all use the original Night Shift geometry.
