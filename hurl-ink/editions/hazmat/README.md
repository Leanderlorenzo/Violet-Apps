# Hurl Ink for Violet

Open **Hurl Ink.app** on Mac or open **dist/Hurl-Ink.html** in a browser. The page runs offline. The Violet app uses its own ID, `hurlink`, so it can sit beside Hurl on the phone.

## Play

You start in the Corridor just as in Hurl. Tap a point on the floor to walk there or hold and drag to steer. Sound begins with the first gesture.

- **Tap the character** to switch between the runner and the creature.
- **Tap the three dots** before moving to cycle from Corridor to Junction to Vault. In the browser, add `#vault` or `#vault-creature` to the address to start in the Vault.
- **Runner** — Move to sweep the white beam across the passage. Shots fire automatically. Tap the rounds at the bottom to reload early. A second finger can aim separately or tap to change equipment.
- **Creature** — Tap a reachable wall to leap onto it, then tap the floor, a guard, or another wall to direct the rebound. Tap the bottom center to pounce. In the Vault you can chain jumps between the first two pillars.

| Keyboard | Action |
| --- | --- |
| WASD or arrows | Move |
| C | Switch forms |
| Space | Fire or jump |
| R | Reload |
| E or 1–3 | Cycle or choose equipment |
| N | Next maze |
| O, J, K | Corridor, Junction, Vault |
| Backspace | Restart |
| P or Escape | Pause or resume |

## Art and motion

Hurl Ink uses the original overhead projection, three map layouts, camera motion, light occlusion, character movement, sound and 120 Hz simulation. The runner wears a twin-filter respirator and walks 20% slower than in the previous color edition. All guards wear yellow sealed suits. Rotating red beacons sweep over blue-gray passages and backlight curls of sulfur-colored vapor. The smoke and beacons are visual effects. They leave the map and the creature’s movement unchanged. Flashes briefly warm nearby surfaces to amber. The unlit floor stays black. Splashes use Hurl’s original grain, red pigment and light response. The outer drops remain visible briefly when they cross the edge of a beam. Settled stains reappear when the beam returns.

The floor has short cuts, clusters of stone and fine halftone shading. The grain moves with each surface. Puckered seams follow the shoulders and elbows, and each character casts a hatched shadow from the articulated pose. Snow catches on the projected wall edges. The runner and creature leave different prints at the same stride phases used for their footfalls. Footprints, snowflakes and ice fragments belong to the renderer and cannot move actors or change collisions.

The 60 fps preview in `dist/Hurl-Ink.mp4` uses simulated touch input on all three maps and a sequence of creature rebounds in the Vault. It includes 48 kHz stereo game sound.

## Rebuild

Run these from this folder. The Violet and Mac builds use the local Violet Agent installation. The Mac build also needs Apple's command line tools.

- `./tools/check.sh` runs projection, touch, animation and rebound tests and plays through each maze using both forms and both input methods. Add `--video` to regenerate the preview and cover with FFmpeg. Set `RUSTC` to override the compiler.
- `./tools/web.sh` builds the offline HTML with Python 3 and Rust targeting wasm32-unknown-unknown. Set `WASM_SYSROOT` to a matching WebAssembly standard library root to use Violet's bundled compiler.
- `./tools/mac.sh` builds and locally signs the Mac app and archive.
- `./tools/violet.sh` builds the phone executable at `dist/hurlink`.

To install in a running Violet emulator, use the Violet Agent tools on Mac.

```sh
python3 -B "/Applications/Violet Agent.app/Contents/Resources/violet-runtime/tools/violet_emu.py" ctl apps install hurlink "$PWD/dist/hurlink" --title "Hurl Ink" --launch
```
