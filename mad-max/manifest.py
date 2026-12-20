"""Create and verify a portable source archive for MAD MAX."""
from pathlib import Path
from zipfile import ZipFile, ZIP_DEFLATED

files = '''
    game.js convoy.js finale.js pigment.js core.js ink.js sand.js windtrail.js fleet.js hardware.js rigs.js pursuers.js outriders.js pit.js solo.js
    clash.js scrap.js effects.js embers.js firebrand.js strobes.js pyro.js audio.js hit-cues.js tick.json bank.js foley.js band.js bank.json pressings.py score.js reports.js riff.js cut-track.py
    shell.html cels.js turn.js violet-turn.js gauge.js camera.cjs art-check.cjs demolition.cjs health-check.cjs endless.cjs build.cjs movie.cjs album.cjs audition.cjs review.cjs playtime.cjs transport.cjs
    release.cjs mix-check.cjs sound-check.cjs cadence.cjs runs.cjs garage.cjs lineup.cjs controls.cjs package.json package-lock.json
    requirements.txt cuts.json samples.py Mulholland.ttf lettering.json typeface.py NOTICES.txt README.md manifest.py
'''.split()
target = Path('./dist/MAD MAX Source.zip')
target.parent.mkdir(parents=True, exist_ok=True)
with ZipFile(target, 'w', compression=ZIP_DEFLATED, compresslevel=8) as z:
    for name in files:
        z.write(name, 'MAD MAX/' + name)
with ZipFile(target) as z:
    assert z.testzip() is None
    z.extractall('./dist/rebuild')
    print('Archive verified with', len(z.namelist()), 'files')
