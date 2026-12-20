# Hurl Ink for Violet

Open **Hurl Ink.app** on Mac or open **dist/Hurl-Ink.html** in a browser. The page runs offline. The Violet app uses its own ID, `hurlink`, so it can sit beside Hurl on the phone.

## Play

Start in the Vault, facing the two stone spires. Tap the sand to walk to a point. Hold or drag to steer continuously. Sound starts with the first gesture. Tap your character to change between the suited runner and the white creature without restarting.

- As the runner, walk to bring guards into the beam. Shots are automatic. Tap a red barrel in range to target it. The nine rounds at the bottom show your magazine. Tap them to reload early.
- As the creature, tap a spire or cliff to jump onto it. Tap the ground, another wall, or a guard while airborne or clinging to set the next landing. Try the left spire, the open sand between the two spires, then the right spire. Tap the bottom center to pounce.
- Tap the three dots near the sun before moving to change mazes. The coral Vault leads to the blue Corridor, then the lilac Junction. Each exit takes you to the next maze.

In a browser you can start with `#creature`, `#corridor`, `#junction` or `#junction-creature` at the end of the address.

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

A perspective camera follows the original maze and eases wider as you start moving. Rock faces and touch targets use the same height calculation. The renderer shades articulated figures and rock geometry with depth-tested ink contours, colored washes and cast shadows. The simulation still advances at 120 Hz. Dust and explosion poses step at 20 frames per second to match the timing of the supplied GIFs. The included video captures gameplay at 60 frames per second with stereo sound.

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
