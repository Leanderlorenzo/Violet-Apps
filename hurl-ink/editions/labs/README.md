# Hurl Ink for Violet

Open **Hurl Ink.app** on Mac or open **dist/Hurl-Ink.html** in a browser. The page runs offline. The Violet app uses its own ID, `hurlink`, so it can sit beside Hurl on the phone.

## Play

You start in Assay, the first of the three new laboratories. Tap a point on the floor to walk there or hold and drag to steer. Sound begins with the first gesture.

- **Tap the character** to switch between the runner and the creature.
- **Tap the dots** before moving to advance one room. Assay, Distillation and Containment lead into Corridor, Junction and Vault. On the web, append `#assay`, `#distillation`, `#containment`, `#corridor`, `#junction` or `#vault` to the URL before loading. Add `-creature` to start in creature form.
- **Tap the round vessel on the right** once to crack its casing. Tap it again to scatter the hardware. Benches and consoles also take two hits. One hit breaks a pane of glass in Containment. A nearby blast can take several stations apart at once.
- **Runner** — Move to sweep the white beam across the passage. Shots fire automatically. Tap the rounds at the bottom to reload early. A second finger can aim separately or tap to change equipment.
- **Creature** — Tap a reachable wall to leap onto it, then tap the floor, a guard, a scientist or another wall to direct the rebound. Tap the bottom center to pounce. In the Vault you can chain jumps between the first two pillars.

| Keyboard | Action |
| --- | --- |
| WASD or arrows | Move |
| C | Switch forms |
| Space | Fire or jump |
| R | Reload |
| E or 1–3 | Cycle or choose equipment |
| N | Next maze |
| L, I, U | Assay, Distillation, Containment |
| O, J, K | Corridor, Junction, Vault |
| Backspace | Restart |
| P or Escape | Pause or resume |

## Art and motion

All six stages open in darkness. In each of the three labs, striped thresholds lead from worn metal decking to two white tiled areas. Light catches the raised seams, ribs and curved casings. Red warning lights sweep the walls. The air stays clear even after equipment breaks.

The masked runner carries the flashlight with crossed wrists. Scientists have yellow protective suits with a pale stripe and goggles. They walk between stations and flee nearby impacts. They stay unarmed. Like the guards, they flinch twice before falling on the third hit with the starting equipment. Both forms can attack them. Blood spreads along the floor and loose limbs settle after a short skid.

Broken fixtures clear the way for movement and light. Hoses spring back, fragments spin and bounce, then settle on the floor. The simulation keeps the latest 400 fragments. Hinged doors swing and structural walls stay in place.

The 60 fps preview in `dist/Hurl-Ink.mp4` uses simulated touch input on all six maps and a sequence of creature rebounds in the Vault. It includes 48 kHz stereo game sound.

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
