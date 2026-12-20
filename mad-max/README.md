# MAD MAX

[Play MAD MAX on Violet](https://violet-phone-studio.leanderlorenzo.chatgpt.site/?app=madmax&intro=0) or open `index.html` in a WebGL 2 browser. The game runs offline, with its models, typeface and audio embedded. Desktop starts in portrait. Click the moving phone inside the game’s top-right corner to open landscape across the window, then click again to turn back. On mobile, rotate the device. The War Rig is the starting vehicle.

The game draws the desktop turn control inside its own screen in both builds. The launcher calls `violet-turn.js` to rotate the handset around its screen centre and resize the existing game frame in place.

## How to play

Keep both passengers alive for as many kilometres as you can. The small light on the horizon gives you a heading across the dunes. Turn away and a white chevron points back toward it. You can drive in any direction and keep earning distance.

Break clear with a drift and a boost, or outlast the pack. Two notes signal a few seconds of open sand before a new convoy comes after you. There is no finish line or final wave. Older standalone links with `?mode=endless` still play with uninterrupted reinforcements.

- The hand-drawn speaker at the top left toggles all game audio. Sound starts on with your first game interaction. Press M or tap the icon to mute. The browser remembers your choice.

- Tap a pursuer to bring it to the front. The white chevrons or bracket keys cycle through all 34 vehicles. The first nine are War Rig, Jawbreaker, Bristleback, Doof Wagon, Gigahorse, Plymouth Rock, Nux Car, Bigfoot and Polecat.
- The white marks under the vehicle name compare **Speed** and **Armor**. More speed gives you quicker acceleration and a higher cruising speed. More armor reduces damage from direct hits. Try the Interceptor to outrun a pack, or the War Rig to absorb impacts. Both can stall when pinned.
- Tap **Day run** for **Night run** or tap again for daylight. The convoy starts close under a clear sky. Only the tyres kick up dust. The pale dunes gradually turn gold over the first eleven seconds. The first red front starts forming eight seconds into a run. Watch the low horizon for the advancing wall. The wind rises before the lightning and delayed thunder. Inside the storm, drifting banks of sand swallow the horizon and can hide even nearby vehicles. Use the next break in the dust to line up for the canyon. The red clears around 31 seconds, returning to blue on a night start. A second cell arrives around 79 seconds.
- Choose **Play** to launch straight toward the horizon. The opening line “Save the chicks” gives way to your distance travelled. Tap the lead vehicle or the open sand on either side to launch into a turn. You get two seconds of open dunes before the first pursuers start closing from behind. Tap for a small drift, hold to tighten the turn, slide across the middle to change sides and release to accelerate. Keyboard controls are Left and Right or A and D.
- Hold a drift for about half a second at speed. When **Release to boost** appears, let go. A short surge carries you past a flanker or adds force to a ram. A sharp countersteer cuts the boost short. Give the engine a few seconds between boosts.
- Distance in metres is your score. The garage shows your personal best. Progress is saved every 25 metres while setting a record and on pause or at the end of a run. Violet Arcade keeps its own record in this browser.
- The two rows of white vanes show the same health reading. They empty from the tips toward the skull. The skull kicks away from the side that took damage. A square hit on the cab costs more than one on the trailer. Boosting reduces the damage. Finish a boost at speed without taking damage to restore up to 3.5 points.
- Slide along a rival or ram a slower car from behind without spending health. Destroying a vehicle with a ram is safe even when the wreck bounces back. A head-on crash, a hard hit from behind, or a failed charge into a cutoff can still cost health.
- A horn warns that a heavy truck is about to cut in. If the convoy pins you, steer out quickly. The gauge drains toward a stall in just over two seconds. Getting free restores the temporary loss. A stall or an empty health bar ends the run.
- A white cross snaps inward with a short click on each hit. The small outer marks show how much armour remains. A gold cross closes on a second metallic click when you wreck a vehicle or knock out a roof rider. A truck that loses its rider can still ram you. Wrecks and trailers stay solid until you clear them.
- Look for spike tips in the sand. The surface gives way under a vehicle and tears open in its direction of travel. A full fall destroys the vehicle even at full armour. The same drop can take out a pursuing truck.
- Drive over a red can on the dunes or catch one tumbling from a wreck for four seconds of nitro. The camera drops and widens as flames burst from the exhausts. The convoy falls behind. Steering keeps the full burst. Another can refreshes it. There’s no fuel gauge or running out of gas.
- If the fire whirl catches you, expect a sideways throw. Steering returns as your wheels touch down.
- Look for a silver puff just before launch. Watch for a spear jumper on a pursuing truck. The leap and its sound are the warning. A drift or boost after takeoff can carry you clear. A hit makes the suspension compress and rebound on the struck side. On a long rig, the motion travels across the hitch. A direct hit costs about 6% of the strongest hull or 11% of the lightest.
- Watch the base of the fire whirl in the storm. It descends from the cloud bank, crosses the dunes and pulls the convoy sideways. Lighter vehicles caught inside tumble through the air and break apart on landing. In the sandstone pass, look for dust above the ledges. The rockfalls alternate sides and loose stones bounce across the gap. Hits push the vehicle sideways and compress the suspension. Trailer hits tug the hitch. Only larger chunks chip armour.
- The roof rider responds automatically. Pursuit intensity rises with distance. New pursuers enter from behind during each chase. In Day Run, the storm, night and dawn repeat.
- Tap the pause icon at the top right or press P. Tap the play icon or the game to resume. Switching vehicles starts a fresh run. Leaving the tab pauses play. After a wreck, distance freezes immediately. Tap either side to retry once the results appear, or choose **Change vehicle**.

Launch a specific vehicle with `?vehicle=doof` or `?vehicle=peace&night=1`. The names and URL keys are listed in `fleet.js`.

## Garage

The 34 vehicles are stylized models for this game, based on the reference images, the [Warner Bros. gallery published by CBS](https://www.cbsnews.com/pictures/the-cars-of-mad-max-fury-road/) and a [production vehicle index](https://furyroadvehicles.blogspot.com/p/vehicle-list.html). The gallery covers the principal convoy and a selection of support vehicles. The color treatment takes cues from [Eric Whipp's account of the grade](https://lowepost.com/casestudies/mad-max-fury-road-r9/). All scenes are original.

- **Heavy vehicles** include the War Rig, Doof Wagon, People Eater, Mack, Car Carrier, Buzzard Excavator, Jawbreaker, Bristleback, High King and Cathedral.
- **Racers and interceptors** include the Gigahorse, Peacemaker, Interceptor, Razor Cola, Buick, Prince Valiant, Cuda, Ploughboy and Firecar No 4.
- **Buggies, rods and pickups** include Plymouth Rock, Nux Car, Bigfoot, Polecat, Elvis, FDK, Cranky Frank, Dodge, Buggy 9, Tyre Medic, Bones, Rhino and Blitz Buggy.
- **Motorcycles** include The Scout and Jerry Can.

Jawbreaker (`jaw`) and Bristleback (`bristle`) are original trucks. The [film vehicle auction catalogue](https://www.lloydsauctions.com.au/madmax/) informed the towing gear, Doof Wagon resonators and road debris. Cathedral (`cathedral`) adds a fifth axle and tall banks of speakers and pipes around the guitar stage. High King (`royal`) has paired cylinder banks, high stacks and swept fins.

## Art and motion

`convoy.js` stages the tracking shot in a moving frame. Wheel travel, cab movement and dust follow the staggered formation. The first tap on another vehicle selects it using the visible 3D meshes. During play, gusts carry grit and dust across the dunes.

The chassis and running gear are 3D geometry. `hardware.js` supplies the shared body panels, axles, spiked wheels, chrome and glass. `rigs.js`, `pursuers.js` and `outriders.js` assemble them. `fleet.js` animates the crew, running gear, flags, tracks, swinging poles and fire jets. The Doof Wagon percussionists in `pit.js` and guitarist in `solo.js` follow the score. A swivel carries the guitarist around the speaker wall during the head start. Each chain follows a shoulder, and the hands follow the moving fretboard and strings.

The Nux Car, Bones, Dodge and Bigfoot have masked riders on the front grille. In `rack.js`, the bodies ride the suspension, the cuffs carry linked chains and the loose scarves follow speed and steering. A rear lookout on the War Rig and People Eater raises a salvaged wheel on four-beat phrases at the same tempo as the Doof Wagon.

The final ink pass reads the material at the exact pixel centre and smooths the boundary between distant sand and sky. `strobes.js` draws the hit markers with the world camera after the ink pass so their fine edges stay clear. Paint wear follows the part even when it breaks loose, and sand detail moves with the terrain. `sand.js` and `ink.js` shape the dunes, ramps, wind ripples, headlights and sky. `windtrail.js` places billows in world space so a drift leaves an arc. `game.js` handles a fixed 120 Hz driving simulation, pursuit paths and camera damping. The collision routine in `clash.js` tests oriented hulls, with separate bodies on each side of the trailer hitch.

`cels.js` builds twelve separate 3D poses for the torch flames and three five-pose flash cycles. The guitarist lifts the neck before alternating short and long bursts from the headstock. The truck jets and exhaust reuse those shapes at different phases. In `pyro.js`, a heavy wreck triggers a second bloom behind the first. Smoke drifts away from the player, and the pressure wave follows the sand. Four pooled bursts share two instanced draws. `pigment.js` shades the fire, steam and ash in three dimensions. `finale.js` animates a separate wreck sequence with a rising column, a rolling cap and a camera move that adjusts for the screen shape.

The forward-facing camera pulls back as the convoy approaches from behind and to the sides. Each live vehicle counts once, including articulated trucks. A damped spring eases the camera back in after a pass. The game calculates this movement at 120 Hz, independently of the screen refresh rate. Hard turns and boosts open gaps. The lead truck overtakes before committing to a physical turn, so a well-timed drift can leave it blocking the empty sand.

`rub.js` locates the outer wheel edge on either side of a scrape, including the trailer. A pool of 84 tapered chips sprays backward, falls and briefly skips off the sand.

Occasionally a low hit tears an exposed wheel from a pursuer. The bare hub scatters sparks and cuts a narrow furrow while the tyres on the other side dig into the sand. A heavy truck can straighten up with reduced grip. A lighter car that catches sideways at speed can roll, shed panels and explode. The loose wheel keeps its momentum and can bounce off other vehicles.

The collision solver locates the shared edge of two hulls, resolves normal and tangential impulses and applies torque about the contact. `scrap.js` buckles each vehicle's own metal, detaches indexed mesh sections and simulates bouncing wheels. A damaged wheel reduces grip. A rolling shell follows the ground under its changing support area. Wrecks can push the pack and start secondary crashes. The solver rechecks hulls after each hitch correction. A wreck can collide repeatedly, with damage applied once per pair. Up to 64 loose parts can spin, slide, skip off roofs and bounce off moving hulls. Each panel lands according to its orientation.

`gauge.js` builds the health meter as one mesh with a faceted white skull and two banks of eight slanted white vanes. The renderer draws it in the same ink pass as the vehicles. On damage the skull recoils for 0.42 seconds with a slight delay in the teeth. The vanes remain fixed. Reduced motion turns off the recoil.

## Sound and music

The main guitar performance is [The Wreck](https://opengameart.org/content/the-wreck) by [Zander Noriega](https://soundcloud.com/zander-noriega), used under [CC BY 3.0](https://creativecommons.org/licenses/by/3.0/). The Dunes mix edits the track into seven eight-bar phrases at 160 BPM, adds percussion that follows pursuit intensity, and briefly makes room for impacts and horns. The album render uses a scripted progression. The game reacts to the live chase.

The release includes the encoded performance. `python3 cut-track.py --fetch` rebuilds `riff.js` with NumPy, curl and FFmpeg. The title screen starts decoding locally. If MP3 decoding is unavailable, the game can fall back to the previous live arrangement, Redline, with two electric rhythm guitars, picked bass and a bending solo in `band.js`.

- `score.js` runs the audio clock, the stereo backing and the percussion. The Doof Wagon flames and drum animation follow the same beat.
- `foley.js` maps the 34 vehicle profiles to horn chords, tuning and phrasing. Approach speed changes the pitch and proximity controls level and direction. A vehicle cutting across the escape route has priority.
- Impacts layer plate resonance, a second metallic transient and loose parts. Side contact adds a grinding loop with short hub clicks. The sounds follow the collision normal, mass, closing velocity and relative wheel motion.
- A loaded turn produces tire slip, a spray of grit and a shorter sound as grip returns. Sand rumble follows slope and speed. The tracked car has a separate running-gear loop.
- The speaker truck and fire cars use the same timing function for flames and sound. A continuous fire layer follows the closest burning vehicle. The two rapid attack phrases, heavy arcing effect and replies use separate layers.
- `hit-cues.js` builds the short hit sounds from a [CC0 Freesound sample](https://freesound.org/people/aruscio28/sounds/322640/) and the mechanical recordings. The click and the inward motion share a timing function.
- `audio.js` controls the Web Audio graph, including the soft peak ceiling and the music level. `bank.js` decodes the 59 additional buffers on demand. `reports.js` layers the attack, body and metallic return for 42 variations. Two original confirmation sounds briefly lower the music, with a higher note for riders. No network access is needed during play.

The fallback guitar and bass notes come from [tonejs-instruments](https://github.com/nbrosowsky/tonejs-instruments) under [CC BY 3.0](https://creativecommons.org/licenses/by/3.0/). The metal Foley includes Brian MacIntosh's [Metal Impact Sounds](https://opengameart.org/content/metal-impact-sounds) and [Mechanical Sounds](https://opengameart.org/content/mechanical-sounds). See `NOTICES.txt` for source credits and modifications.

The preprocessed bank is included. To recreate it, install Python 3 with NumPy 1.26.4 and SciPy 1.13.1, FFmpeg and curl. Run `python3 pressings.py --fetch` once and then `python3 pressings.py` for subsequent edits. Add `--listen` to write individual previews in `raw/`.

Run `npm run music` with Chrome and FFmpeg installed to render the standalone stereo performance, `./dist/MAD MAX - The Wreck.m4a`. It uses the same sequencer and a scripted rise through all five levels.

Run `npm run effects` to audition the sound effects without music in `./dist/MAD MAX - Sound Check.m4a`. The sequence plays four vehicle calls, two impacts, left and right sideswipes, dune drifts, flame pulses and the chase combat sounds. The script schedules the same game sounds in a stereo OfflineAudioContext.

## Build and check

Use Node.js 22 and Python 3 with a virtual environment. Run commands from the folder containing this file.

```sh
python3 -m pip install -r requirements.txt
npm ci
npm run build
```

The build writes `index.html`. The checks below use local Google Chrome and Playwright WebKit. Install the latter with `npx playwright install webkit`.

```sh
npm test
npm run touch
npm run transport
node sound-check.cjs
npm run chase
npm run runs
npm run rescue
npm run convoy
npm run handling
npm run endless
npm run camera
npm run art
node demolition.cjs
node demolition.cjs wk
node health-check.cjs
npm run stills
```

Run `npm run mix` to render only the synchronized game audio as `take.f32` and its event counts as `mix-events.json`. The input and playback clock are identical to the preview recording.

The convoy test checks hill height, the nitro camera, exhaust placement, trailer impacts, the opening garage order, a clear run past a pit, a pursuer falling and exploding, and a fatal War Rig fall with delayed trailer motion. It also checks the fuel cans’ rotation and highlights, nitro, horn salute, airborne rotation and landing.

The handling test checks the garage ratings against acceleration and damage across all 34 vehicles in Chrome and WebKit. It also checks the flash, the motion of the cab and trailer, and the return to rest. The Rescue test uses touch input and a steering replay in Chromium and WebKit to verify the horizon guide, distance scoring past two kilometres, recurring waves, wheel loss and rollovers. The health check compares mirrored impacts, a T-bone, light and boosted impacts, a trailer hit, a scrape, a glancing blow, a separating pair, front and side rams, and the rebound from each wreck. The camera test measures framing during turns, checks the zoom rate and compares sparse and crowded stretches with three vehicle sizes. The endless test runs beyond the former finish, checks that the pursuit continues and verifies damage, restart and record persistence. The touch test measures frame intervals for up to one minute in Chrome. The transport test checks stereo decoding, pause, resume and a fresh start in both Chrome and WebKit. The chase test compares three steering patterns across seven vehicles. `npm run runs` simulates the recorded War Rig route and an alternating drift route for every vehicle. It checks where reinforcements enter, continuity of their motion, overtakes and distance travelled. The stills test replays a fixed input sequence. Run `npm run garage` to render and drive each vehicle. Run `node review.cjs sample wk 0 3 12 28 48` after `npm run fixture` to inspect WebKit frames. The debug build has its own filename, `crossfire-test.html`. Only the release HTML belongs on a website.

To record the 56-second preview, install FFmpeg and run the following commands. The movie script replays the steering inputs from `controls.cjs`, saves a still and renders a separate stereo audio track.

```sh
npm run record
ffmpeg -loglevel error -i take.mp4 -f f32le -ar 48000 -ac 2 -i take.f32 -filter:a 'afade=t=out:st=55.5:d=0.5' -c:v copy -c:a aac -b:a 224k -metadata 'comment=The Wreck by Zander Noriega (https://soundcloud.com/zander-noriega), https://opengameart.org/content/the-wreck . Edited, rearranged, filtered and mixed with original percussion. CC BY 3.0 https://creativecommons.org/licenses/by/3.0/ Edited excerpts from Gunshot Sounds by Tabasco (Vincent Sevedge) https://opengameart.org/content/gunshot-sounds CC BY 3.0 https://creativecommons.org/licenses/by/3.0/ . Mechanical and metal sounds from Brian MacIntosh (CC0).' -movflags +faststart -y './dist/MAD MAX.mp4'
```

## Credits

The models are original geometry. The surface detail comes from procedural material and lighting calculations. The supplied lettering sample provided the word and character contours. The Three.js license and audio credits appear in `NOTICES.txt` and in the applicable release HTML. The Crossfire mix includes edited excerpts of [Gunshot Sounds by Vincent Sevedge](https://opengameart.org/content/gunshot-sounds) and [Gun Reload Sound Effects by Brian MacIntosh](https://opengameart.org/content/gun-reload-sound-effects). The release includes every sound needed to play. To recut the source bank, install FFmpeg and run `python3 samples.py sounds.zip path/to/foley` with the original archive and the three individual Foley WAV files. Development references included the [Procedural 3D Cars](https://github.com/MengTo/Skills/blob/main/agent-skills/game-development/model-procedural-3d-cars/SKILL.md) and [Test Playable Web Games](https://github.com/MengTo/Skills/blob/main/agent-skills/game-development/test-playable-web-games/SKILL.md) skills.

## Contact sheet

Create the in-engine fleet photos with `npm run fixture` and `node lineup.cjs`. Use FFmpeg to assemble the rendered photographs.

```sh
ffmpeg -loglevel error -i plate-%d.png -vf 'tile=5x6:padding=6:margin=6:color=0x211b19' -q:v 2 -frames:v 1 -y './dist/MAD MAX - Fleet.jpg'
```
