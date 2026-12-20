# Mulholland Drive for Violet

[Play Mulholland Drive](https://violet-phone-studio.leanderlorenzo.chatgpt.site/?app=mulholland&intro=0) or open `index.html` offline. This is the night chase with the Crossfire passenger and police pursuit. [MAD MAX](../mad-max/) is the separate desert game.

## Playing on Violet Phone

Open [Arcade](https://violet-phone-studio.leanderlorenzo.chatgpt.site/?app=arcade&intro=0) and choose **Mulholland Drive**. The [direct phone link](https://violet-phone-studio.leanderlorenzo.chatgpt.site/?app=mulholland&intro=0) launches the game inside the handset. The [standalone link](https://violet-phone-studio.leanderlorenzo.chatgpt.site/mulholland/) centres a portrait game on desktop and fills the screen on mobile. On the Violet site the Home control or Escape returns to the launcher.

The phone requests the game only when opened. Its sandbox permits scripts. The site keeps the best distance locally across visits when storage is available. The game pauses when the phone leaves view. Rotate between portrait and landscape during a chase or while paused. Steering follows the newest touch, then returns to the previous thumb if it is still down.

## Crossfire

Crossfire is the default Arcade game. [Mulholland · Classic](https://violet-phone-studio.leanderlorenzo.chatgpt.site/?app=mdclassic&intro=0) preserves the original driving game and its separate best score.

[Launch Crossfire in Arcade](https://violet-phone-studio.leanderlorenzo.chatgpt.site/?app=crossfire&intro=0) or [open the standalone game](https://violet-phone-studio.leanderlorenzo.chatgpt.site/crossfire/). The two editions share the same driving controls, map and stall rule. They store best distances separately.

The passenger turns and fires in short automatic bursts when patrol cars are in view behind the convertible. She starts with a compact automatic, ducks down to reload, then occasionally changes to a slower, heavier alternate. The hands, sound cues and flashes follow the same animation clock. She switches back on her own. A white marker contracts at each impact. Its four small outer ticks disappear as the cruiser loses health. When the passenger disables a police vehicle, the marker snaps red and a short metallic double strike cuts through the radio. A crash alone leaves this cue silent. Watch for dents, failing lights and smoke. Badly damaged cruisers catch fire, skid and roll. The flames cast light on the street and trail sparks and smoke as the car moves. Individual units join from behind while the chase continues. Police officers lean out of the cruisers and return fire. A hit rocks the car and throws sparks. There is no health bar for the player. This edition includes repeated flashes, explosions and brief blood effects when the car hits a pedestrian.

Wrecks keep moving, transfer momentum and can block a lane. Watch for spinning wheels, torn doors and hoods, bouncing light bars and broken glass. The direction and speed of an impact determine how droplets travel and settle on the road or curb. Tires can lift them again.

Venice FM tunes in on the first tap. Its two-minute original track *After Windward* pairs electric guitar and bass with soft keys, brushed drums and strings. It loops locally and follows the game’s pause and resume controls.

Watch the direction in the roadblock warning and take the clear side. An impact at speed can break a barricade and slow the car. A well-timed drift through a junction onto a different street can lose the pursuit. The stars dim and the sirens recede. Watch for a parked cruiser that switches on its lights as you pass. The next pursuit continues at the distance you earned.

### Wanted levels

A row of five white stars tracks your distance in the current run. Losing a pursuer or changing streets preserves the stars. Restarting resets them.

| Distance | Stars | Pursuit |
| --- | --- | --- |
| Start | 1 | Two patrol cars followed by a third |
| 100 m | 2 | Up to four vehicles, including a faster police SUV |
| 250 m | 3 | Up to five vehicles and a police helicopter with a moving searchlight |
| 450 m | 4 | Up to six vehicles, including an armored military truck |
| 750 m | 5 | Up to seven vehicles, including two armored trucks, with one helicopter at a time |

The vehicles need time to catch up after dispatch. A turn, traffic or a wreck can hold them back. The searchlight and rotor noise signal air support. The passenger automatically turns toward a passing helicopter. It smokes, loses its light and tumbles after enough hits. A replacement can arrive after a break. To escape a closing car, tap into the open lane as DODGE appears.

Both editions have animated hair that responds to speed and cornering. Traffic reacts to a close pass or cutoff with a directional horn. Different vehicles have different voices and each driver has a cooldown.

## Night driving

The title, prompts, street names, distance and alerts use white lettering directly over the game. Streetlights and shop windows illuminate the streets, with faint blue city spill in the spaces between them. The convertible’s lights follow its nose through a slide. A depth pass lets cars, poles and people block its beams. Brake lights illuminate the road behind you. Patrol lights sweep over paint and pavement in time with each light bar. Broken streetlights go dark.

## Driving

Tap the left or right half to drift toward the next lane. For the turn onto Pacific Avenue, hold one side for about half a second as you start. Hold longer to tighten the arc. Slide your finger across the middle to countersteer. Release to regain grip and accelerate.

On desktop, the handset stays upright. The standalone game uses a centred 9∶16 view. The portrait camera looks farther down the road. Turning a phone sideways moves the camera slightly off the rear quarter. The lens stays fixed while driving. The lower display shows the current street and distance in metres.

A two-note siren and DODGE signal a charge or a cruiser about to brake across your lane. You can keep driving after an impact. A hard shove moves the car and rocks its suspension. A glancing scrape sounds different from a direct hit. Phones with vibration support may also give a short pulse.

If the police pin the car, STEER OUT appears as the engine begins to sputter. Tap or hold toward a gap. The engine stalls only after roughly 2.1 seconds of near-zero forward movement while blocked by the police. Breaking free clears the stall timer. Neither hitting traffic nor running into a wall alone ends a run. In the original chase, losing the patrol buys time before another pair arrives. After a stall, tap to try again.

Arrow keys or A and D mirror the two touch zones. P or Escape pauses. Losing focus pauses automatically. Tap to resume.

## Starting streets

The first run begins on Windward Avenue approaching Pacific Avenue. Retries rotate among Windward Avenue, Ocean Avenue in Santa Monica and Main Street in Venice. To practice one area repeatedly, append one of these fragments to the game URL.

| Fragment | Start |
| --- | --- |
| `#venice` | Windward Avenue |
| `#santa-monica` | Ocean Avenue |
| `#hollywood` | Hollywood Boulevard |
| `#downtown` | West 5th Street |
| `#main-street` | Main Street, Venice |
| `#sunset` | West Sunset Boulevard |

## Build

Use Node.js 22 and Python 3 with a virtual environment. From this directory run

```sh
python3 -m pip install -r requirements.txt
npm ci
npm run build
```

The build updates `index.html` with Crossfire and writes both editions into `dist/`. The street data and sounds are included.

- `game.js` implements the 120 Hz simulation, touch gestures, suspension response, road alignment, traffic, pursuit, collisions, pedestrian reactions, camera and run state.
- `actors.js` constructs the cars, wheel rims, panel seams, upholstery, plate lettering and damage variants.
- `letters.js` builds solid lettering for shopfronts, street signs and plates from the simplified glyphs in `signs.json`.
- `people.js` models the driver, passenger, 18 civilian outfits, officer, and café attendant. Walkers use a two-link leg solver, heel and toe pivots, counter-rotation at the shoulders and hips, resting gestures, and a transition into a run. The eyes, hair, clothing, and hands are geometry with per-vertex shading.
- `core.js` contains the mesh builder, material shaders, depth shadows, contact shading, lighting and resolution controls. The foreground pass blends the nearest visible surface against a snapshot of the street. Buildings keep blocking the headlights while the camera fades them. Only visible light sources contribute to the soft glow.
- `city.js` streams the local road graph, sidewalks, shopfronts, signs and breakable objects.
- `effects.js` simulates debris, toppled props, tire marks, smoke, loose wheels and water.
- `wind.js` animates the tips of the passengers’ hair in local space. `passenger.js` adds an articulated torso, arms, hands and prop for Crossfire.
- `crossfire.js` handles arcade encounters, damage stages, cooldowns and rollovers. `strobes.js` animates the flash geometry, lighting, trail and hit markers. `embers.js` animates the fire, flying debris, glowing embers, smoke and light spill.
- `dispatch.js` manages wanted levels and a pool of replacement vehicles. `stars.css` styles the wanted display. `armor.js` builds interceptor and armored vehicle bodywork. `air.js` models the helicopter, flight paths, moving lights and rotors.
- `breakaway.js` manages completed turns, idle cruisers and roadblocks. `officer.js` animates police passengers. `pyro.js` handles explosions and impact particles.
- `audio.js` mixes the engine, tires, horns, sirens, helicopter, impacts and dispatch cues. `reports.js` layers field recordings, Foley and synthesized tones. Four firing voices and three transition cues each have six variations. Each shuffles independently. Position, distance and the spacing of each burst affect the mix. The game decodes `cuts.json` locally.
- `debris.js` releases the deformed body panels tagged in `actors.js` and simulates up to 52 loose parts. `spray.js` uses one instanced mesh for up to 192 droplets.
- `radio.js` handles tuning, looping and the takedown cue. The finished recording in `venice.js` is bundled in the game. To render it again, install NumPy, SciPy and FFmpeg and run `python3 venice.py --fetch`. Supply `--raw <directory>` for cached samples or `--wav session.wav` for a stereo master. Sample credits are in `NOTICES.txt`.
- `shell.html` provides the viewport, title and in-game text. `build.cjs` bundles the release.

## Mobile build and Arcade integration

- `pack.cjs` delta-encodes the original street coordinates and curbs. The runtime uses integer arrays for the whole city. It constructs detailed intersections near the car, preserving the road IDs that seed street details.
- On touch displays the 3D render targets start at a maximum of 615,000 pixels. Sustained slow frames reduce the resolution. Consistent fast frames gradually restore it. The text renders at the native screen density.
- Run `npm run fixture` then `node fingers.cjs` to check touch handoff, cancellation, rotation and restart.

## Lettering

The title preserves the two word outlines from the supplied MULHOLLAND DR. sample. The letter shapes, spacing and small baseline differences are part of the embedded font. Its first stylistic set (`ss01`) enables those words. The rest of the game uses the individual glyphs. Missing capitals, numerals and punctuation were drawn for this game and lowercase maps to capitals. The typeface is a reconstruction for Violet. The original type foundry and font family are unknown.

The wanted meter uses five individually distressed star glyphs in the Mulholland typeface. They are mapped to U+E000 through U+E004. U+2605 also maps to the first stamp. The extracted outlines live in `lettering.json`. To regenerate `Mulholland.ttf` and `signs.json`, run `python3 typeface.py` with FontTools 4.60.2. The standard build works without Python.

## Browser checks

The tests use Google Chrome and Playwright WebKit. Run `npx playwright install webkit` if that browser is missing.

- `npm test` builds the release, blocks external web requests and checks the title, transparent backgrounds, white lettering, launch, steering, pause and resume in both engines.
- `npm run touch` checks portrait, rotation, a restart and a touch reversal in Chrome, then repeats the tap and rotation checks in WebKit.
- `npm run routes` runs simulated drives from all six starts. For the timed turn sweep, run `npm run fixture` and `node qa.cjs`. For a live mouse drive with frame timing, run `node run.cjs` after building the fixture.
- `npm run handling` checks left and right steering, collisions, and a 45-second run without police. `npm run dodges` compares lane changes on three routes and checks that the first impact leaves the car drivable.
- `npm run pursuit` compares being pinned with tapping free, tests natural police encounters and measures forward progress. `node rollout.cjs` runs a longer chase from each start after the fixture is built.

- `npm run crossfire` runs eight chases across the six starting areas. `node fire-check.cjs` checks damage, ignition, rollover and restart in Chrome. Use `node fire-check.cjs wk` for WebKit. `node chase.cjs` samples the impact and rollover poses. `node detail.cjs` inspects the interior animation at close range.

- `node mix-check.cjs` checks all 42 sounds and playback order across 1,260 triggers. Run `node cadence.cjs crossfire` with the test fixture to check interruptions, animation timing, return to the starting pose, and vehicle positions. `node poses.cjs` captures the passenger close up.
- `node pursuit-check.cjs` drives through the five levels, checks the number of stars, the single helicopter and its damage, vehicle types and restart in Chrome. Add `wk` to run it in WebKit. `node route-find.cjs` compares steering sequences. `node playtime.cjs` sends touch events and logs frame intervals in real time.

- `node impact-check.cjs` tests momentum transfer, loose panels, droplet movement, red confirmations, stereo playback and a clean restart in Chrome and WebKit.
- `node event-check.cjs` checks the parked patrol response, roadblocks, officer animation, explosions, and a staged pedestrian collision. `node corner.cjs` compares exits from three starts.

Only the fixtures expose simulation controls.

## Streets and modeling limits

[U.S. Census Bureau TIGER/Line, 2025 Los Angeles County All Roads](https://catalog.data.gov/dataset/tiger-line-shapefile-current-county-los-angeles-county-ca-all-roads) supplied the centerlines and names. The local projection covers 118.522° W to 118.232° W, 33.955° N to 34.124° N. Coordinates in `city.json` are decimeters relative to 118.4728° W, 33.9875° N. Positive X points east and positive Z points south. The packaged data contains 91,868 line segments before runtime filtering.

The game simplifies centerlines between junctions, omits some small lanes, models streets at one level, and approximates widths and sidewalks. Buildings, storefronts, furnishings, traffic rules and terrain are constructed for play. Overpasses, the shoreline and complex junctions can differ from the real streets. The [Venice Chamber of Commerce](https://venicechamber.net/venice-sign/) describes the hanging sign at Windward and Pacific.

To reproduce the dataset, download [the county archive](https://www2.census.gov/geo/tiger/TIGER2025/ROADS/tl_2025_06037_roads.zip) as `roads.zip`. In a Python environment with pyshp 3.1.10, Shapely 2.0.7 and NumPy 1.26.4, run `python3 extract.py` and `python3 streets.py` in sequence, then rebuild. The raw county archive and intermediate files are unnecessary for the game.

The models are original geometry. The surface detail comes from procedural material and lighting calculations. The supplied lettering sample provided the word and character contours. The Three.js license and audio credits appear in `NOTICES.txt` and in the applicable release HTML. The Crossfire mix includes edited excerpts of [Gunshot Sounds by Vincent Sevedge](https://opengameart.org/content/gunshot-sounds) and [Gun Reload Sound Effects by Brian MacIntosh](https://opengameart.org/content/gun-reload-sound-effects). The release includes every sound needed to play. To recut the source bank, install FFmpeg and run `python3 samples.py sounds.zip path/to/foley` with the original archive and the three individual Foley WAV files. Development references included the [Procedural 3D Cars](https://github.com/MengTo/Skills/blob/main/agent-skills/game-development/model-procedural-3d-cars/SKILL.md) and [Test Playable Web Games](https://github.com/MengTo/Skills/blob/main/agent-skills/game-development/test-playable-web-games/SKILL.md) skills.
