"""Prepare the embedded mono audio bank. Only needed to recut the masters.
Pass the downloaded OpenGameArt archive and the folder of Foley WAVs.
See NOTICES.txt for source URLs, licensing and credits.
"""
import base64, math, json, subprocess, sys, zipfile
from array import array
from pathlib import Path

def mono(data):
    pcm=array('f')
    pcm.frombytes(subprocess.run(['ffmpeg','-loglevel','error','-i','pipe:0','-ac','1',
        '-ar','32000','-f','f32le','pipe:1'],input=data,check=True,stdout=subprocess.PIPE).stdout)
    return pcm

def cut(data, start, duration):
    source=data[start:start+round(duration*32000)]
    # 8 bit signed logarithmic quantisation to reduce mobile transfer.
    def quant(x):
        return round(127 * math.log1p(255*min(1,abs(x)))/math.log(256)) + (128 if x<0 else 0)
    return base64.b64encode(bytes(quant(x) for x in source)).decode()

out=[]
with zipfile.ZipFile(sys.argv[1]) as files:
    for take,marks,duration in [
        (2,[8794,90280,129701,177303],.33),
        (3,[14060,114058,191445,283052,389712],.59),
        (5,[11106,73393,192078,246592,310989,366575],.48),
        (4,[4424],.48)
    ]:
        data=mono(files.read(files.namelist()[take]))
        out.append([cut(data,p-25,duration) for p in marks])
foley=[]
for name,start in [('clipload1',1728),('clipload2',1750),('singlebullet1',3400)]:
    foley.append(cut(mono((Path(sys.argv[2])/(name+'.wav')).read_bytes()),start,.18))
out.append(foley)
Path('cuts.json').write_text(json.dumps(out,separators=(',',':')))
