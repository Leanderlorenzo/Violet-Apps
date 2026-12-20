"""Package the standalone browser builds. Run with Python 3.9 or newer."""
from datetime import datetime, timezone
from hashlib import sha256
from html import escape
from itertools import chain
import os
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ROOT = Path(__file__).resolve().parent
OUTPUT = ROOT / "release"
TITLES = [
    ("Arrakis", "arrakis-ink", "Ink"),
    ("Sunslip", "sunslip", ""),
    ("Night Shift", "night-shift-ink", "Ink"),
    ("Sandwake", "sandwake-ink", "Ink"),
    ("Dead Air", "hurl-ink", ""),
    ("Dead West", "dead-west/standalone", ""),
    ("Typewriter", "typewriter", "App"),
    ("Scanner", "scanner", "App"),
    ("MAD MAX", "mad-max", ""),
    ("Mulholland Drive", "mulholland-drive", "Crossfire"),
    ("Out of Office", "out-of-office", ""),
    ("Synth", "synth", "App"),
    ("Sketch", "sketch", "App"),
    ("Roadkill", "roadkill/standalone", ""),
]


def collect():
    links = []
    builds = {}
    for name, folder, label in TITLES:
        filename = name.replace(" ", "-") + ".html"
        data = (ROOT / folder / "index.html").read_bytes()
        if filename in builds or name.encode() not in data[:4096] or len(data) < 30000:
            raise ValueError(f"Check standalone build for {name} in {folder}")
        builds[filename] = data
        links.append(
            f'<li><a href="Titles/{filename}"><span>{escape(name)}</span>'
            f'<small>{escape(label)}</small></a></li>'
        )
    template = (ROOT / "launcher.html.in").read_text(encoding="utf-8")
    launcher = template.replace("<!-- titles -->", "\n".join(links))
    if launcher.count('href="Titles/') != len(builds):
        raise ValueError("Missing launcher links")
    return builds, launcher.encode("utf-8")


def main():
    builds, launcher = collect()
    OUTPUT.mkdir(exist_ok=True)
    bundle = OUTPUT / "Violet-Games.zip"
    contents = {"index.html": launcher}
    contents.update({"Titles/" + name: data for name, data in builds.items()})
    # Include project notices even when an export already embeds them.
    for _, folder, _ in TITLES:
        source = ROOT / folder
        patterns = ("*OFL.txt", "CREDITS.txt", "src/*license.txt", "src/*LICENSE.txt",
                    "src/OFL.txt", "src/CREDITS.txt", "licenses/*.txt", "licenses/*.md")
        for path in chain.from_iterable(source.glob(p) for p in patterns):
            if path.is_file() and not path.is_symlink():
                contents["Notices/" + path.relative_to(ROOT).as_posix()] = path.read_bytes()
    # Set SOURCE_DATE_EPOCH to the release commit time for reproducible archives.
    epoch = int(os.environ.get("SOURCE_DATE_EPOCH", datetime.now(timezone.utc).timestamp()))
    stamp = datetime.fromtimestamp(epoch, timezone.utc).timetuple()[:6]
    with ZipFile(bundle, "w") as archive:
        for name, data in sorted(contents.items()):
            entry = ZipInfo("Violet Games/" + name, stamp)
            entry.create_system = 3
            entry.external_attr = 0o100644 << 16
            archive.writestr(entry, data, compress_type=ZIP_DEFLATED, compresslevel=9)
    for name, data in builds.items():
        (OUTPUT / name).write_bytes(data)
    builds[bundle.name] = bundle.read_bytes()
    checksums = "".join(f"{sha256(data).hexdigest()}  {name}\n" for name, data in sorted(builds.items()))
    (OUTPUT / "SHA256SUMS.txt").write_text(checksums, encoding="utf-8")
    print(f"Packaged {len(TITLES)} titles in {bundle}")


if __name__ == "__main__":
    main()
