"""Reproduce the stereo cue from the artist's CC BY recording."""
import subprocess as sp,sys
from pathlib import Path
from base64 import b64encode
import numpy as np
source=Path('raw/The%20Wreck_0.mp3')
if '--fetch' in sys.argv:
    source.parent.mkdir(exist_ok=True)
    sp.run(['curl','-fsSL','https://opengameart.org/sites/default/files/Zander%20Noriega%20-%20The%20Wreck_0.mp3','-o',str(source)],check=True)
sr=32000
full=np.frombuffer(sp.check_output(['ffmpeg','-v','error','-i',str(source),'-ar',str(sr),'-ac','2','-f','f32le','-']),dtype='f4').reshape(-1,2)
# Seven eight-bar phrases. Crossfade the previous cymbal tail and pickup
# just before each first beat so the transient is only played once.
rows=[0,36,72,24,48,60,84]
n=12*sr
loop=np.empty((n*len(rows),2),np.float32)
k=int(.021*sr)
w=np.linspace(0,1,k)[:,None]
for i,j in enumerate(rows):
    a=round(sr*(.741+j))
    b=round(sr*(.741+rows[(i+1)%len(rows)]))
    section=full[a:a+n].copy()
    section[-k:]=section[-k:]*(1-w)+full[b-k:b]*w
    loop[i*n:i*n+n]=section
data=sp.check_output(['ffmpeg','-loglevel','error','-f','f32le','-ar',str(sr),'-ac','2','-i','-','-af','highpass=f=39,equalizer=f=218:width_type=q:w=1.07:g=-1.40,equalizer=f=2910:width_type=q:w=0.8:g=-1.14,volume=0.89','-c:a','libmp3lame','-b:a','136k','-f','mp3','-'],input=loop.tobytes())
Path('riff.js').write_text('// The Wreck by Zander Noriega. CC BY 3.0. See NOTICES.txt.\nexport default "'+b64encode(data).decode()+'"\n')
Path('raw/cue.mp3').write_bytes(data)
print('Encoded',len(data),'bytes')
