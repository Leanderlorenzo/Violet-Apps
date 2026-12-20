# Sunslip

Fly as far as you can through the red canyons. The ship follows the surface. You choose the gaps. Every flight starts with the same approach so you can learn the first bends. The launch leaves space to steer. Obstacles build up under the pale arches and ease off at the mesas. Beyond the stepped cliffs and winding rift, natural bridges cast moving shadows across a deeper gorge. The profiles vary as the flight continues. The red number at the top shows your current place among five pilots. Wrecked rivals fall behind and can catch up after rejoining.

## Controls

- Open `index.html` or the self-contained `dist/Sunslip.html` build. Press Space or Enter, click, or tap to fly.
- Steer with A and D or the arrow keys. Hold W or Space to boost and S to brake.
- On touchscreens, press and drag to steer from launch. Small thumb movements make gentle corrections. Slide farther sideways for a hard turn. Slide up to boost or down to brake. Release to level out and cruise.
- Tap pause at the top right, or press P or Escape. M toggles sound.
- After a wreck, tap Fly Again or press Space.

Skim a tall spire for a short burst of speed. Follow another pilot closely to ride the slipstream. Low, pink shards shatter on impact. Light scrapes throw sparks and cost a little speed. An intact wing can absorb a glancing hit on a trunk and deflect the ship clear. A hard hit to an exposed side or a head-on collision still ends the flight.

The low fans and flowering reeds bend out of your way. Steer around the thick trunks of the orange bell trees and branching cacti. Golden seed pods burst into petals without costing speed. Turquoise crystals shatter and slow the ship, with less drag under boost. After the first arches, watch for dark boulders that roll across the route. All of these obstacles use existing spire positions.

Best distance and sound preferences save locally when available. The game retains the previous sound setting and starts a new distance record because earlier saves measured race time.

## Build and test

Run `python3 build.py web` with Clang and wasm-ld or use the toolchain in Violet Agent. Run `python3 build.py phone` with Violet Agent installed to build the native VioletOS bundle. Set VIOLET_AGENT_APP to its location if needed.

Run `bash checks.sh` with Clang, the sanitizers, and Node after the web build. It tests collisions, debris, touch and key controls, saves, the native framebuffer and the browser entry point. Run `bash film.sh` with FFmpeg to record the deterministic input demonstration in portrait.

The C renderer shares one terrain function and world coordinates with the 120 Hz simulation. The game draws the geometry, ink contours, exhaust and lettering directly into the framebuffer. No external art, font files or runtime downloads are needed.
