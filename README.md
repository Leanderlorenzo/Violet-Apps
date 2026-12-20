# Violet Apps

[Standalone VioletOS sources](native/) for MAD MAX, Dead West, Roadkill and the experimental Mulholland Drive port.

## On VioletOS

[Download Violet Apps 2.0 for Mac and VioletOS](https://github.com/Leanderlorenzo/Violet-Apps/releases/download/violetos-v2.0.0/Violet-Apps-2.0.0.zip) · [Installation and pairing](violet/README.md)

Scanner, Synth, Sketch, MAD MAX and Mulholland Drive use the original browser builds. A Mac with Chrome runs the app while a native VioletOS client handles the screen, touch and audio. Keep both devices on the same Wi-Fi.

## In a browser

[Download the full collection](https://github.com/Leanderlorenzo/Violet-Apps/releases/download/v2026.12.20/Violet-Games.zip) · [File checksums](https://github.com/Leanderlorenzo/Violet-Apps/releases/download/v2026.12.20/SHA256SUMS.txt)

Unzip the collection and open **Violet Games/index.html** in a WebGL 2 browser. Pick a title and use Back to return to the launcher. Each file in [Titles](Titles) also runs on its own.

Scanner includes an offline sample. Live camera scans need HTTPS or localhost. Product lookup needs internet access.

## Apps

| Title | Source | Download |
| --- | --- | --- |
| Typewriter | [Project](typewriter/) | [HTML](https://github.com/Leanderlorenzo/Violet-Apps/releases/download/v2026.12.20/Typewriter.html) |
| Scanner | [Project](scanner/) | [HTML](https://github.com/Leanderlorenzo/Violet-Apps/releases/download/v2026.12.20/Scanner.html) |
| Synth | [Project](synth/) | [HTML](https://github.com/Leanderlorenzo/Violet-Apps/releases/download/v2026.12.20/Synth.html) |
| Sketch | [Project](sketch/) | [HTML](https://github.com/Leanderlorenzo/Violet-Apps/releases/download/v2026.12.20/Sketch.html) |

## Games

| Title | Source | Download |
| --- | --- | --- |
| Arrakis · Ink | [Project](arrakis-ink/) | [HTML](https://github.com/Leanderlorenzo/Violet-Apps/releases/download/v2026.12.20/Arrakis.html) |
| Sunslip | [Project](sunslip/) | [HTML](https://github.com/Leanderlorenzo/Violet-Apps/releases/download/v2026.12.20/Sunslip.html) |
| Night Shift · Ink | [Project](night-shift-ink/) | [HTML](https://github.com/Leanderlorenzo/Violet-Apps/releases/download/v2026.12.20/Night-Shift.html) |
| Sandwake · Ink | [Project](sandwake-ink/) | [HTML](https://github.com/Leanderlorenzo/Violet-Apps/releases/download/v2026.12.20/Sandwake.html) |
| Dead Air | [Project](hurl-ink/) | [HTML](https://github.com/Leanderlorenzo/Violet-Apps/releases/download/v2026.12.20/Dead-Air.html) |
| Dead West | [Project](dead-west/) | [HTML](https://github.com/Leanderlorenzo/Violet-Apps/releases/download/v2026.12.20/Dead-West.html) |
| MAD MAX | [Project](mad-max/) | [HTML](https://github.com/Leanderlorenzo/Violet-Apps/releases/download/v2026.12.20/MAD-MAX.html) |
| Mulholland Drive · Crossfire | [Project](mulholland-drive/) | [HTML](https://github.com/Leanderlorenzo/Violet-Apps/releases/download/v2026.12.20/Mulholland-Drive.html) |
| Out of Office | [Project](out-of-office/) | [HTML](https://github.com/Leanderlorenzo/Violet-Apps/releases/download/v2026.12.20/Out-of-Office.html) |
| Roadkill | [Project](roadkill/) | [HTML](https://github.com/Leanderlorenzo/Violet-Apps/releases/download/v2026.12.20/Roadkill.html) |

## Source and builds

All 14 titles and the offline launcher come from the [original Violet collection](https://github.com/Leanderlorenzo/Violet-Games-Leander-Lorenzo/tree/7fd046398623c7f090586a19f7a64ec59065c679). The source folders preserve the original files, including the native projects for Arrakis, Sunslip, Night Shift, Sandwake, Dead Air and Dead West. The downloadable collection runs in a browser.

Run `python3 package-collection.py` with Python 3.9 or later to package the standalone builds into `release/`. Credits and license notices are included in the project folders and [Notices](Notices).
