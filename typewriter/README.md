# Violet Typewriter

[Try Typewriter](https://violet-phone-studio.leanderlorenzo.chatgpt.site/typewriter/) or download [index.html](index.html) and open it offline in a WebGL 2 browser. The file includes the 3D machine, fonts and sound recordings.

Typewriter opens straight to the Studio keyboard. Tap the ivory keys or use a physical keyboard. Try typing `pocket` and choosing a completion. Tap Shift once for a capital, hold it while typing, or double-tap to lock it. Hold Space or Backspace to repeat. Return feeds the paper. You can also tap the left carriage handle or push it to the right. The plus starts a sheet. The three dots open saved sheets, PNG and text export, and the sound switch. Export pages you want to keep.

Sheets stay in browser storage on this device. Moving the file, changing browsers or clearing site data can make saved sheets unavailable. The grid opens Violet’s public app gallery.

## Building and testing

Run these commands from the typewriter directory using Node 22 and npm. The tests use installed Google Chrome.

```sh
npm ci
npm run build
npm test
```

With Playwright WebKit installed, run `KIT=1 npm test` to check the same keyboard layouts in WebKit.

[Machine](src/machine.js) builds the mechanism, key surfaces and shared touch regions. [Typewriter](src/type.js) handles input, key movement, paper, storage and exports.

## Credits

[Three.js](src/THREE-LICENSE.txt), [Inter](src/inter-license.txt) and [Courier Prime](src/OFL.txt) include their license notices.

The key, bell, carriage and paper recordings are CC0 Freesound samples distributed in [Appletrumpet's Typewriter audio collection](https://github.com/Appletrumpet/Typewriter/tree/main/public/sfx). The [original credits](https://github.com/Appletrumpet/Typewriter#credits) list BMacZero for `typewriter.wav`, yottasounds for “Typewriter – single key – type 2”, knufds for “Typewriter bell & carriage reset” and XTYL33 for `paper2.wav`. The bundled WAVs are mono 32 kHz PCM. The app varies timing, pitch, stereo placement and sample offsets at playback.
