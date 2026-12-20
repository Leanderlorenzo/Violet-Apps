# Violet Apps

[Download the full collection](https://github.com/Leanderlorenzo/Violet-Apps/releases/latest/download/Violet-Games.zip) · [File checksums](https://github.com/Leanderlorenzo/Violet-Apps/releases/latest/download/SHA256SUMS.txt)

Unzip the collection and open **Violet Games/index.html** in a WebGL 2 browser. Pick a title and use Back to return to the launcher. Each file in [Titles](Titles) also runs on its own.

Scanner includes an offline sample. Live camera scans need HTTPS or localhost. Product lookup needs internet access.

## Apps

| Title | Source | Download |
| --- | --- | --- |
| Typewriter | [Project](typewriter/) | [HTML](https://github.com/Leanderlorenzo/Violet-Apps/releases/latest/download/Typewriter.html) |
| Scanner | [Project](scanner/) | [HTML](https://github.com/Leanderlorenzo/Violet-Apps/releases/latest/download/Scanner.html) |
| Synth | [Project](synth/) | [HTML](https://github.com/Leanderlorenzo/Violet-Apps/releases/latest/download/Synth.html) |
| Sketch | [Project](sketch/) | [HTML](https://github.com/Leanderlorenzo/Violet-Apps/releases/latest/download/Sketch.html) |

## Games

| Title | Source | Download |
| --- | --- | --- |
| Arrakis · Ink | [Project](arrakis-ink/) | [HTML](https://github.com/Leanderlorenzo/Violet-Apps/releases/latest/download/Arrakis.html) |
| Sunslip | [Project](sunslip/) | [HTML](https://github.com/Leanderlorenzo/Violet-Apps/releases/latest/download/Sunslip.html) |
| Night Shift · Ink | [Project](night-shift-ink/) | [HTML](https://github.com/Leanderlorenzo/Violet-Apps/releases/latest/download/Night-Shift.html) |
| Sandwake · Ink | [Project](sandwake-ink/) | [HTML](https://github.com/Leanderlorenzo/Violet-Apps/releases/latest/download/Sandwake.html) |
| Dead Air | [Project](hurl-ink/) | [HTML](https://github.com/Leanderlorenzo/Violet-Apps/releases/latest/download/Dead-Air.html) |
| Dead West | [Project](dead-west/) | [HTML](https://github.com/Leanderlorenzo/Violet-Apps/releases/latest/download/Dead-West.html) |
| MAD MAX | [Project](mad-max/) | [HTML](https://github.com/Leanderlorenzo/Violet-Apps/releases/latest/download/MAD-MAX.html) |
| Mulholland Drive · Crossfire | [Project](mulholland-drive/) | [HTML](https://github.com/Leanderlorenzo/Violet-Apps/releases/latest/download/Mulholland-Drive.html) |
| Out of Office | [Project](out-of-office/) | [HTML](https://github.com/Leanderlorenzo/Violet-Apps/releases/latest/download/Out-of-Office.html) |
| Roadkill | [Project](roadkill/) | [HTML](https://github.com/Leanderlorenzo/Violet-Apps/releases/latest/download/Roadkill.html) |

## Source and builds

All 14 titles and the offline launcher come from the [original Violet collection](https://github.com/Leanderlorenzo/Violet-Games-Leander-Lorenzo/tree/7fd046398623c7f090586a19f7a64ec59065c679). The source folders preserve the original files, including the native projects for Arrakis, Sunslip, Night Shift, Sandwake, Dead Air and Dead West. The downloadable collection runs in a browser.

Run `python3 package-collection.py` with Python 3.9 or later to package the standalone builds into `release/`. Credits and license notices are included in the project folders and [Notices](Notices).
