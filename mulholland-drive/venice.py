"""Produce the original Venice FM session. Run with --fetch for the individual
CC BY electric string notes, or pass --raw <folder> to use local copies.
Requires numpy, scipy and ffmpeg. The game includes the finished master.
"""
import argparse, subprocess, base64
from pathlib import Path
import numpy as np
from scipy import signal
from numpy import exp, cos, sin, pi, clip, tanh

args=argparse.ArgumentParser()
args.add_argument('--raw',type=Path,default=Path('raw'))
args.add_argument('--fetch',action='store_true')
args.add_argument('--wav',type=Path)
opt=args.parse_args()
R=32000
tau=2*pi
beat=.75
samples=R*120
rng=np.random.default_rng(8557)
def filt(x,hz,mode='lowpass',n=2):
    return signal.sosfilt(signal.butter(n,hz,mode,fs=R,output='sos'),x)
def norm(x):
    return x/(abs(x).max()+1e-8)
def at(length):
    return np.arange(int(length*R))/R
def hz(key):
    return 440.*2**((key-69)/12)
def noise(t,lo,hi):
    return norm(filt(rng.standard_normal(len(t)),[lo,hi],'bandpass'))
def edge(t,lead=.005,release=.14):
    return clip(t/lead,0,1)*clip((t[-1]-t)/release,0,1)**1.5
def record(name,key):
    folder='guitar' if name[0]=='G' else 'bass'
    f=opt.raw/(name+'.mp3')
    if opt.fetch and not f.exists():
        opt.raw.mkdir(exist_ok=True)
        u='https://raw.githubusercontent.com/nbrosowsky/tonejs-instruments/master/samples/'+folder+'-electric/'+name[1:]+'.mp3'
        subprocess.run(['curl','-fsSL','--retry','2',u,'-o',str(f)],check=True)
    buf=subprocess.check_output(['ffmpeg','-loglevel','error','-i',str(f),'-ar',str(R),'-ac','1','-f','f32le','-'])
    x=norm(filt(np.frombuffer(buf,dtype='<f4'),28,'highpass'))
    start=max(0,np.argmax(abs(x)>.032)-133)
    return key,x[start:start+R*7]
guitar=dict(record(n,k) for n,k in zip(['GE2','GA2','GC3','GA3','GDs4','GFs4','GA4','GC5'],[40,45,48,57,63,66,69,72]))
bass=dict(record(n,k) for n,k in [('BE1',28),('BE2',40)])
dry=np.zeros((2,samples))
wet=np.zeros_like(dry)
def mix(pos,x,amp,pan=0,room=.18):
    start=round(pos*beat*R)%samples
    n=min(len(x),samples-start)
    for i,g in enumerate([1-pan,1+pan]):
        v=x*(amp*np.sqrt(g))
        for bus,send in [(dry,1),(wet,room)]:
            bus[i,start:start+n]+=v[:n]*send
            if len(x)>n:bus[i,:len(x)-n]+=v[n:]*send
def strings(start,key,length,amp,pan,low=False,slide=0):
    bank=bass if low else guitar
    note=min(bank,key=lambda n:abs(key-n))
    x=bank[note]
    t=at(length*beat+.16)
    vibrato=.006 if low else .033
    tune=key-note+slide*exp(-t*15)+vibrato*sin(tau*4.56*t)*clip((t-.14)*1.8,0,1)
    index=np.cumsum(2**(tune/12))
    wave=np.interp(index,np.arange(len(x)),x,right=0)
    if low:
        phase=np.cumsum(hz(note)*np.diff(index,prepend=0)/R*tau)
        sound=.54*tanh(2.4*filt(wave,720))+.42*sin(phase)*exp(-t*.71)
        mix(start,sound*edge(t,.011,.2),amp,pan,.024)
    else:
        tube=tanh(1.86*(wave+.082*wave**2))
        tone=filt(tube,2810)+.32*filt(tube,[1010,2210],'bandpass')
        tone*=edge(t,.006,.23)*(.82+.18*cos(tau*4.12*t))
        mix(start,tone,amp,pan,.74)
        for j in range(1,4):
            mix(start+j*.743,filt(tone,1590),amp*.382**j,-pan if j%2 else pan,.54)
def rhodes(start,key,amp,pan):
    t=at(3.7)
    a=tau*hz(key)*t+.012*sin(tau*4.5*t)
    x=sin(a+(.082+1.06*exp(-t*9))*sin(2.007*a))+.159*sin(a*2.002)+.106*sin(3.983*a)*exp(-t*6)
    mix(start,x*exp(-t*1.21)*edge(t,.012,.35),amp,pan,.66)
def veil(start,notes,duration,amp):
    t=at(duration*beat+1.45)
    env=(.5-.5*cos(pi*clip(t/1.1,0,1)))*clip((t[-1]-t)/1.65,0,1)
    for i,k in enumerate(notes):
        a=tau*t*hz(k)
        for side in (-1,1):
            phi=rng.uniform(0,tau)
            voice=a*(1+.0021*side)+.18*sin(tau*(.16+i*.017)*t+phi)+phi
            x=sin(voice)+.342*sin(2*voice)+.189*sin(3*voice)+.114*sin(4*voice)+.053*sin(6*voice)
            mix(start-.68,x*env*(.89+.11*sin(3.1*t+phi)),amp,side*.69,.63)

# A restrained half-time kit with a brush sweep before the backbeat.
def kick(s,g):
    t=at(.51)
    p=tau*(47*t+1.88*(1-exp(-t*49)))
    x=sin(p)*exp(-t*8.5)+.27*noise(t,651,2500)*exp(-t*131)
    mix(s,x*edge(t,.001),g,0,.08)
def brush(s,g):
    t=at(.704)
    body=sin(tau*(169*t+.61*(1-exp(-t*139))))*exp(-t*26)
    air=noise(t,830,7310)*exp(-t*7.8)
    x=.27*body+air+.85*noise(t,1430,4040)*exp(-t*38)
    mix(s,x*edge(t,.002),g,.11,.56)
    mix(s-.172,noise(t,660,6150)*exp(-((t-.09)*24)**2),g*.22,-.34,.49)
def hat(s,g,openHat):
    t=at(.54)
    x=noise(t,4980,11840)+.42*noise(t,7460,9740)
    mix(s,x*edge(t,.0014)*exp(-t*(9 if openHat else 31)),g,-.39,.25)

# Five eight-bar passages. Low bass movement counterbalances the upper
# voicings and lets the guitar enter across the changes.
chords=[
 (30,[49,52,57,61,68]), (26,[49,54,57,61,64]), (33,[49,52,56,59,64]),
 (28,[47,52,56,59,66]), (35,[50,54,57,61,66]), (37,[47,53,56,62,65]),
 (31,[50,54,57,59,66]), (32,[47,51,54,59,63]), (30,[49,53,57,61,65]),
 (26,[45,52,54,57,61]), (28,[49,52,56,59,64])]
form=[[0,0,1,1,4,4,5,5],[0,8,1,9,4,3,2,5],[1,3,0,0,1,3,4,5],[4,4,0,8,1,7,5,5],[0,0,1,9,4,10,5,5]]
motif=[(.25,61,2.55,-.44),(3.4,59,.43,0),(4,57,2.92,.15),(7.53,56,.39,0),
 (8,54,3.48,-.27),(12.43,52,1.26,0),(14,49,1.93,0),(16.17,54,1.53,-.5),
 (18,57,1.4,0),(19.53,61,3.37,-.32),(23.36,62,.62,0),(24.16,61,2.13,0),(26.61,56,1.08,.42),(28.1,53,3.6,-.12)]
bridge=[(.5,69,2.77,-.33),(3.52,68,.41,0),(4,66,1.47,0),(5.59,64,2.66,0),
 (8.53,61,3.33,-.47),(13.55,59,2.19,0),(16.32,57,2.84,-.45),(19.6,56,.37,0),
 (20,52,2.53,0),(22.64,54,1.18,0),(24,57,2.29,0),(26.64,56,1.12,.15),(28.1,53,3.65,-.17)]
for p,phrase in enumerate(form):
    for j,code in enumerate(phrase):
        bar=p*32+j*4
        root,notes=chords[code]
        veil(bar,notes[1:],4,.027 if p!=2 else .04)
        for n,k in enumerate(notes):
            rhodes(bar+.066*n,k,.106 if n<3 else .068,(n-2)*.21)
        if p!=2:
            for n,k in enumerate(notes[1:4]):
                rhodes(bar+2.58+.034*n,k,.039,.31)
        strings(bar+.005,root,2.69,.346,0,True,-.13)
        if p!=2 or j>3:
            strings(bar+2.73,root+(7 if j%2 else 12),.61,.193,0,True)
            if j%2:strings(bar+3.52,root+1,.45,.16,0,True,-1)
        if p!=2 or j>=4:
            kick(bar,.371)
            kick(bar+2.56,.243)
            if j%2: kick(bar+1.58,.203)
            brush(bar+2.03,.245)
            if p==1 or p==3:
                brush(bar+3.76,.078)
                strings(bar+1.565,notes[0],1.16,.157,-.52)
            for i in range(8):
                hat(bar+i*.5+.036*(i%2)+rng.uniform(-.009,.009),(.103 if i%2==0 else .057)*rng.uniform(.78,1.23),i==7)
        else:
            kick(bar,.194)
            brush(bar+2.03,.088)
    for i,(pos,key,length,bend) in enumerate(bridge if p==2 else motif):
        if p==3 and i%3==0:continue
        if p==1 and pos>=8 and pos<16:key+=12
        if p==4 and pos>24:continue
        if p==3 and pos<8:key-=12
        strings(p*32+pos,key,length,.425 if i%2==0 else .363,.175,False,bend)
        if p in (1,4) and i%2==0:
            strings(p*32+pos+.053,key-12,length,.127,-.39)
# Stereo plate, print-through and wow. Wrap the tail over the downbeat.
t=at(4.7)
for side in range(2):
    ir=noise(t,121,5100)*exp(-t*1.63)*clip((t-.022)*37,0,1)
    ir/=np.linalg.norm(ir)
    v=signal.fftconvolve(wet[side]*.84+wet[1-side]*.21,ir)
    dry[side]+=v[:samples]*.83
    dry[side,:len(v)-samples]+=v[samples:]*.83
    dry[side]=filt(filt(dry[side],38,'highpass'),10600)
    x=np.arange(samples)
    dry[side]=np.interp(x+6*sin(tau*.45*x/R)+.33*sin(tau*4.41*x/R),x,dry[side])
    dry[side]+=.005*noise(x,370,9532)
a=tanh(dry*1.21)
a=norm(a)*.945
wav=(a.T*32767).astype('<i2').tobytes()
def output(params):
    return subprocess.check_output(['ffmpeg','-loglevel','error','-y','-f','s16le','-ar',str(R),'-ac','2','-i','-']+params,input=wav)
if opt.wav:output([str(opt.wav)])
mp3=output(['-codec:a','libmp3lame','-b:a','96k','-write_xing','0','-f','mp3','-'])
Path('venice.js').write_text('// Original Venice FM master. See venice.py and NOTICES.txt.\nexport default "'+base64.b64encode(mp3).decode()+'"\n')
print('Venice FM, 120 seconds,',len(mp3),'bytes. RMS',20*np.log10(np.sqrt(np.mean(a*a))))
