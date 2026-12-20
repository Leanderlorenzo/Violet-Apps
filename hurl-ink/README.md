# Dead Air for Violet

Open [Dead Air](index.html) in a browser to play offline. The game starts in Passage as the masked runner. The build scripts also produce a Mac app and a Violet executable. Dead Air was previously called Hurl Ink. The Violet app ID stays `hurlink` so existing installs update in place.

## Play

You start in Passage, a narrow hallway leading into a dark square. Tap a point on the floor to walk there or hold and drag to steer. Sound begins with the first gesture.

- **Tap the character** to switch between the runner and the creature.
- **Tap the dots** before moving to advance one room. Passage, Annex and Atrium lead into Corridor, Junction and Vault. On the web, append `#passage`, `#annex`, `#atrium`, `#corridor`, `#junction` or `#vault` to the URL before loading. Add `-creature` to start in creature form.
- **Tap an exposed barrel** to detonate it. Nearby doors swing with the blast.
- **Runner** — Move to sweep the white beam across the passage. Shots fire automatically. Tap the rounds at the bottom to reload early. A second finger can aim separately or tap to change equipment.
- **Creature** — Tap a reachable wall to leap onto it, then tap the floor, a guard or another wall to direct the rebound. Tap the bottom center to pounce. In the Vault you can chain jumps between the first two pillars.

| Keyboard | Action |
| --- | --- |
| WASD or arrows | Move |
| C | Switch forms |
| Space | Fire or jump |
| R | Reload |
| E or 1–3 | Cycle or choose equipment |
| N | Next maze |
| L, I, U | Passage, Annex, Atrium |
| O, J, K | Corridor, Junction, Vault |
| Backspace | Restart |
| P or Escape | Pause or resume |

## Health

The runner and creature share five health points. Four hits leave you standing. The fifth ends the run if you have not healed. Each hit stains the struck shoulder and leaves blood on the floor. While hurt, you leave a trail as you move. After 5.25 seconds without damage, you recover one point, then another every 2.5 seconds until you are back to full health.

## Rooms and light

The masked runner faces guards in yellow protective suits. The light at the crossed wrists moves with the character. Follow the other flashlights to find guards around corners. All six maps are dark with occasional white rooms. Those rooms reflect the light from the beams and go dark when you turn away.

Passage alternates narrow halls and offset doorways with open chambers. In Annex, choose a route around the central block. Atrium opens around four columns and closes down into a single narrow lane. The original Corridor, Junction and Vault follow.

Watch for a guard’s light to tighten and brighten. The guard can still fire back between flinches. Once the beam narrows, the volley follows that line. Step out of it or move behind cover. A hit throws off the guard’s aim briefly. Both sides cast a quick amber flash on nearby surfaces, with walls and doors cutting off the light.

Damage stays visible on the yellow suit as the guard turns. The struck shoulder recoils first. One boot plants as the other steps back. Repeated hits carry the turn through the shoulders and hips until a knee buckles and the guard rolls back. The first spray is small and follows the impact by two frames at 60 fps. On the third hit the guard folds into the splash and stops firing immediately. Each impact leaves a larger splash on the floor. The ten rounds at the bottom refill on an automatic reload. The creature keeps its short, timed attacks and barrels still detonate in a single hit.

The camera follows movement and manual aim. Shots, hits, explosions and landings leave the frame steady.

## Rebuild

Run these from this folder. The Violet and Mac builds use the local Violet Agent installation. The Mac build also needs Apple's command line tools.

- `./tools/check.sh` runs projection, touch, animation and rebound tests and plays through each maze using both forms and both input methods. Add `--video` to regenerate the preview and cover with FFmpeg. Set `RUSTC` to override the compiler.
- `./tools/web.sh` builds the offline HTML with Python 3 and Rust targeting wasm32-unknown-unknown. Set `WASM_SYSROOT` to a matching WebAssembly standard library root to use Violet's bundled compiler.
- `./tools/mac.sh` builds and locally signs the Mac app and archive.
- `./tools/violet.sh` builds the phone executable at `dist/hurlink`.

To install in a running Violet emulator, use the Violet Agent tools on Mac.

```sh
python3 -B "/Applications/Violet Agent.app/Contents/Resources/violet-runtime/tools/violet_emu.py" ctl apps install hurlink "$PWD/dist/hurlink" --title "Dead Air" --launch
```
