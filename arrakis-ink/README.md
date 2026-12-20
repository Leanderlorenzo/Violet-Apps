# Arrakis · Ink

Ink is the default edition of Arrakis in Violet Phone Studio. Pale Sand is the daytime palette. The dunes, sky, dust and creatures shift into Amber Haze at dusk and return to Pale Sand at dawn. Saved hunts keep the time of day.

[Open Ink in Violet](https://violet-phone-studio.leanderlorenzo.chatgpt.site/?app=arrakis&intro=0)

Select **Begin** to play. It opens your saved hunt automatically if you have one. **Resume** appears only on the pause menu. The standalone HTML file uses local browser storage.

## Controls

On a keyboard, A and D steer. W and S adjust speed. Hold Space to burrow and release it to breach. On touchscreens, drag from anywhere on the sand. Slide sideways to steer, push up to surge or pull down and release to breach. The white thumb control demonstrates left, right and down at the start of a hunt. Drag to take over at any time. Keep steering while you dive. A white ring fills as you charge a breach. Short motions make fine corrections. The display keeps text and touch controls sharp even when the world adapts to a slower device.

Tap the pause mark in the upper right or press Escape or P. **Resume** returns you to the same moment. **Controls** shows the moves for your device. **Settings** lets you change sound, motion and sky. Escape goes back one level or resumes from the main pause screen. **New Hunt** asks for confirmation before replacing your progress.

A new hunt starts at 20 m. Stay on the surface to catch the Harkonnen escort and its small spice truck straight ahead. The first two spice trucks in a hunt trigger the full breach sequence. The camera follows the worm back under the dunes as you regain control. Later trucks go straight into the mouth. Both types of harvester always trigger the full sequence. Larger harvesters still need 68 m and heavy harvesters need 116 m. Nearby troops stumble when the worm passes, even underground.

## Thumpers and riders

Thumpers sound at every size. Fremen can ride a worm from 20 m. On a straight surface run, the first rider now arrives about 27 seconds into a new hunt. The camera pulls back on younger worms to show more of the crest. Listen for the steady beat and approach a THUMPER on the surface. Some thumpers are unguarded. Steering clear or diving deep before you reach one evades a rider.

A Fremen who catches the worm holds the plates open. Hold Space or keep your thumb pulled down to buck. Alternate A and D or sweep your thumb from side to side while still pulling down for a quicker escape. The twelve marks show how much grip the rider has left. Letting up gives the rider time to recover. Keep holding through the throw to go under, then release to breach.

## Growing beyond elder

Every catch adds length. Elder begins at 195 m. Growth celebrations continue at 250 m, 500 m, 1,000 m and each doubling after that. There is no final size or final level. Beyond 550 m the body widens more gradually to keep steering and visibility manageable. Both editions read earlier checkpoints and save growth and a mounted rider's remaining grip. When hosted on the same origin, they share your hunt.

## Dropships and footsteps

The transport flies only in full Amber Haze, including a lunar eclipse. Press T three times from daylight to see it early in a new hunt. On a touchscreen open Settings from pause and select Sky. A solar eclipse darkens Pale Sand and leaves the sky clear of transports.

Three to five Harkonnen descend over an open dune if there is room. Each slows above the surface, lands and runs. Only landed troopers can be caught. Switching to dawn clears the ship and any airborne troops. Patrols already on foot stay in the desert.

You can hear the transport engines, the hatch opening and the impact of boots on sand. Within 14 metres, footsteps follow the nearest running patrol member in stereo.

## Following the harvesters

Watch the small waveform next to the bearing. It moves to the side the machinery is on, appears on both sides when you line up and gives a rear bearing when you pass it. A single impact marks a harvester. Two impacts, 204 ms apart, mark a heavy harvester. The sound comes from that direction in stereo. A pursuing worm takes priority while you are near the surface.

On open sand you can hear a normal rig from 282 m and a heavy from 436 m. Diving increases both ranges by 56 percent. Beyond the reach of the engines, follow the Spice Scent bearing. It carries from a work site up to 738 m away on the surface and 843 m away underground.

Up close, look for scattered gold and ivory glints on the ripples. The spice beds stay in the sand as harvesters move or disappear. Each grain follows displaced sand as the worm passes.

On a touchscreen, a nearby rig can also trigger a short vibration if the browser supports it. Set Motion to Reduced in Settings to turn off the vibration and camera shake. The visual cue remains. Keyboard play uses the visual and audio signals.

Ten rivals roam the desert. To keep saves compatible with Classic, the game stores the main hunter and the six closest other worms. It spawns three distant roamers when you continue.

## Art and motion

The provided 640 by 640 GIF supplies the ridge profile and indexed paint colours. Ink draws bare dunes in perspective. Wind ripples follow the sand in world coordinates. The relief fades into the distance as the ridges get smaller than a screen pixel. Moving silhouettes, breaks in the terrain and individual shell folds guide the pen. The wind changes at ten drawings per second. The simulation advances in steps of 1/120 second.

The clothing folds in loom.h follow the moving skeletons in pilgrims.h. The day and night colours are in palette.h. The material tables in pigments.h are ready to use. To rebuild those tables with the original GIF in place, run the following commands. This step is optional.

```sh
ffmpeg -i 18eb9fdddc08bbdd6074e772edc53426.gif -f rawvideo -pix_fmt rgb24 ref42.raw
node pigments.cjs
```

## Build and check

The web build uses Python 3, clang with a WebAssembly target and wasm-ld. On macOS the build script also detects the local Violet toolchain. No npm packages are required. The lettering is drawn at runtime from the pressure samples in inscription.h.

```sh
python3 build.py web
node launch-check.mjs
node menu-check.mjs
node controls.mjs
node web-rider.mjs
node stereo.mjs
node verify.mjs
node tap-check.mjs
clang -O2 -ffast-math -fwrapv -fsanitize=address,undefined flight-tests.c -o flight-tests
./flight-tests
clang -O2 -ffast-math -fwrapv -fsanitize=address,undefined sun-tests.c -o sun-tests
./sun-tests
clang -O2 -ffast-math -fwrapv -fsanitize=address,undefined sense-tests.c -o senses
./senses
clang -O2 -ffast-math -fwrapv -fsanitize=address,undefined rider-tests.c -o riders
./riders
clang -O2 -ffast-math -fwrapv -fsanitize=address,undefined tests.c -o checked
./checked
```

Open dist/Arrakis.html to play. The optional Mac launcher supports the simplified turn-based browser on VioletOS via a local server. The real-time browser game in Phone Studio uses the same engine.

To reproduce the gameplay video on a Mac with FFmpeg, run `bash film.sh` from the source directory. It records real-time keyboard and touch runs with the stereo mix, using a 70 m test worm at the first thumper. Normal hunts start at 20 m.


## Lettering

The inscription.h file contains the alphabet, numerals and punctuation. Each stroke records the pressure and direction of the pen. The game computes a wider version for small labels and a higher contrast version for headings. The animation follows the stroke order, while numbers keep their spacing as values change. Reduced motion also settles the letter shapes. The script-free browser renders the final strokes when each new frame is requested.

To record the lettering test for one edition, run these commands in the source folder.

```sh
clang -O3 -ffast-math -fwrapv typography.c -o typography
./typography | ffmpeg -f rawvideo -s:v 432x960 -r 20 -pixel_format bgra -i pipe:0 -c:v libx264 -pix_fmt yuv420p preview.mp4
```
