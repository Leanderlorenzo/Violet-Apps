"""Rebuild bank.json from the CC BY notes, CC0 impacts and synthesis.
The game only needs the included bank.json. To edit the sounds, place source
files in raw/ or run with --fetch. Python 3, NumPy, SciPy and ffmpeg.
"""
import base64, json, subprocess, sys
from pathlib import Path
from math import pi
import numpy as np
from scipy import signal
from numpy import exp, sin, cos, clip, tanh
dir = Path('raw')
dir.mkdir(exist_ok=True)
guitar = 'E2 Fs2 A2 C3 A3 Ds4 Fs4 A4 C5 A5'.split()
bass = ['E1','E2']
metal = 'clank1 lightclunk1 lightclunk2 rattle1 mechanical1 mechanical2 squeakyclick1 bing1 bong1 clink1_0 clink2 clink3 thud2 thud3'.split()
if '--fetch' in sys.argv:
    for name in metal:
        subprocess.run(['curl','-fsSL','https://opengameart.org/sites/default/files/'+name+'.wav','-o',str(dir/(name+'.wav'))],check=True)
    for ins,prefix,notes in [('guitar','G',guitar),('bass','B',bass)]:
        for name in notes:
            subprocess.run(['curl','-fsSL','https://raw.githubusercontent.com/nbrosowsky/tonejs-instruments/master/samples/'+ins+'-electric/'+name+'.mp3','-o',str(dir/(prefix+name+'.mp3'))],check=True)
sr=48000
tau=2*pi
rng=np.random.default_rng(541723)
def times(seconds): return np.arange(round(sr*seconds))/sr
def norm(y):return y/max(.000001,np.max(np.abs(y)))
def unit(x):return clip(x,0,1)
def filt(x,lo=0,hi=0,n=2):
    if lo: x=signal.sosfilt(signal.butter(n,lo,fs=sr,btype='highpass',output='sos'),x)
    if hi: x=signal.sosfilt(signal.butter(n,hi,fs=sr,btype='lowpass',output='sos'),x)
    return x
def noise(t,lo=0,hi=0):
    a=filt(rng.standard_normal(len(t)),lo,hi)
    return a/np.std(a)
def bump(x,hz,q,db):
    A=10**(db/40)
    w=tau*hz/sr
    a=sin(w)/(2*q)
    return signal.lfilter([1+a*A,-2*cos(w),1-a*A],[1+a/A,-2*cos(w),1-a/A],x)
def smooth(t,r):
    return np.interp(t,np.linspace(0,t[-1],round(t[-1]*r)+2),rng.uniform(-1,1,round(t[-1]*r)+2))
def phase(hz):return tau*np.cumsum(hz)/sr
cache={}
def source(name):
    if name not in cache:
        path=dir/(name+('.wav' if name in metal else '.mp3'))
        a=np.frombuffer(subprocess.check_output(['ffmpeg','-v','error','-i',str(path),'-t','3.0','-ar',str(sr),'-ac','1','-f','f32le','-']),dtype='<f4').astype(float)
        start=max(0,np.argmax(abs(a)>.040*max(abs(a)))-120)
        cache[name]=norm(filt(a[start:],24))
    return cache[name]
def take(name,t,rate=1,offset=0):
    a=source(name)
    return np.interp(sr*(t*rate+offset),np.arange(len(a)),a,left=0,right=0)
bank={}
def store(name,x,loop=False,rate=24000,tail=.035):
    y=signal.resample_poly(x,rate,sr)
    if loop:
        k=min(int(rate*.095),len(y)//7)
        p=np.linspace(0,pi*.5,k)
        y[:k]=y[-k:]*cos(p)+y[:k]*sin(p)
        y=y[:-k]
    else:
        n=min(len(y)//3,int(rate*tail))
        y[-n:]*=np.linspace(1,0,n)
        y[:10]*=np.linspace(0,1,10)
    y=norm(y)*.989
    if '--listen' in sys.argv:
        from scipy.io.wavfile import write
        write(str(dir/(name+'.preview.wav')),rate,(32767*y).astype('int16'))
    packed=(np.rint(np.log1p(255*abs(y))*127/np.log(256))+(y<0)*128).astype('uint8')
    bank[name]=[rate,base64.b64encode(packed.tobytes()).decode('ascii')]
# Oversampled asymmetrical drive, simulated tone stack and enclosed cabinet.
def amp(y,style):
    y=filt(y,84 if style==0 else 112,8250)
    y=bump(y,[741,1070,1360,881][style],.8,[6,4,3,6][style])
    y=tanh(y*[4.55,5.81,4.68,6.2][style]+.084)-.0838
    y=tanh(filt(y,65,6880)*[1.73,1.46,1.843,2.12][style]-.039)
    y=bump(y,377,.93,[-4.2,-6.2,-2,-2][style])
    y=bump(y,[1731,2120,1690,2320][style],1.18,[1,2.76,2.74,2.81][style])
    y=bump(y,3440,1.98,-4.1)
    return filt(y,65,[4220,5530,4860,5970][style],4)
# Two separate performances. The guitar on the right sustains the fifth longer.
for j in range(2):
    for mute in (0,1):
        t=times(.218 if mute else 1.14)
        def picked(note,rate,when):
            bend=.00107*(1-exp(-28*t)) + (.00021 if j else .00013)*sin(24*t)
            z=take(note,t+bend,rate,-when)
            return z*exp(-t*(9.61 if mute else .54))
        if j==0:
            x=picked('GE2',.8919,0)+.708*picked('GA2',1.001,.006)+.36*picked('GC3',1.121,.012)
        else:
            x=picked('GFs2',.798,0)+.85*picked('GC3',.839,.009)+.29*picked('GA2',1.34,.017)
        x+=.148*noise(t,902,7652)*exp(-119*t)
        y=amp(x,j)
        if mute:
            y=y*exp(-t*6.3)*unit((.18-t)*18)+.511*sin(73.42*tau*t)*exp(-t*8)
        else:y*=exp(-t*.51)
        store(('chug' if mute else 'open')+str(j),y)
for i,(name,midi) in enumerate([('GA3',57),('GDs4',63),('GFs4',66),('GA4',69),('GC5',72),('GA5',81)]):
    t=times(1.85 if i in (1,3,4) else 1.21)
    x=take(name,t)+noise(t,1360,6600)*.037*exp(-99*t)
    hz=440*2**((midi-69)/12)
    # Feedback starts to sing after the pick releases.
    x+=.144*sin(t*tau*hz*2+.31*sin(32*t))*unit((t-.217)*2.35)
    y=amp(x,2+i%2)
    store('lead'+str(midi),y*exp(-.36*t))
for i in (0,1):
    t=times(1.065)
    x=take('BE1',t,.886 if i==0 else .893)
    finger=take('BE2',t,.892,.0004)
    stage=tanh(3.41*filt(x+.28*finger,74,2430))
    cab=filt(tanh(x*2.65+finger*(.4+.37*i)+stage*.44),29,1170)
    store('bass'+str(i), (cab+stage*(.19+i*.2)+.14*noise(t,800,3662)*exp(-55*t))*exp(-1.04*t),rate=16000)
# Plate strikes and loose hardware.
for name in metal:
    y=source(name)[:int(sr*(1.067 if name=='bong1' else .64))]
    if name in ('bing1','bong1'): y*=exp(-8.1*times(len(y)/sr))
    store(name,filt(tanh(y*1.481),62,9280))
for j in range(4):
    t=times(.664+j*.079)
    # Plate modes have independent, slightly detuned decay frequencies.
    modes=0
    for k,freq in enumerate((109,184,238,403,567,829,1171,1630,2278,3336,4430)):
        f=freq*rng.uniform(.86,1.2)*(.801+.171*j)
        modes+=sin(tau*f*t+rng.uniform(0,6.28))*exp(-(5.47+.689*k)*t)*rng.uniform(.1,.41)
    rumble=noise(t,64,394)*.91*exp(-14*t)
    attack=noise(t,419,6300)*.897*exp(-51*t)
    clang=take(['clank1','thud3','thud2','bing1'][j],t,.53+j*.051)*1.75
    dent=sin(tau*(51*t+.883*(1-exp(-51*t))))*exp(-10*t)
    # A buckle, then a second, lower slap as the loose sheet rebounds.
    recoil=take(['clank1','mechanical2','lightclunk2','clink1_0'][j],t,.58+.079*j,-.027-.011*j)*[.63,1.18,1.06,1.24][j]
    recoil+=take(['thud3','thud2','thud3','thud2'][j],t,.619+.073*j,-.018)*1.17
    crumple=take(['rattle1','clink3','mechanical1','rattle1'][j],t,.68+j*.084)*(.232+.574*exp(-5*t))
    clang*=exp(-(.38 if j==0 else 8.36)*t)*(.46 if j==3 else .97)
    modes*=exp(-[2.3,1.63,4.9,2.82][j]*t)
    store('panel'+str(j),tanh(1.34*(clang+modes+rumble+attack+dent+recoil+crumple))*.88+.185*attack)
def sparks(t,rate,lo,hi,duration):
    out=0*t
    for start in rng.uniform(0,t[-1],int(rate*t[-1])):
        i=int(sr*start)
        seg=t[:min(int(sr*duration),len(t)-i)]
        hz=rng.uniform(lo,hi)
        out[i:i+len(seg)]+=rng.uniform(.05,1)*exp(-5*seg/duration)*(sin(tau*hz*seg)+.9*rng.uniform(-1,1,len(seg)))
    return out
for j in range(3):
    t=times(.86+.12*j)
    a=(.47+.41*smooth(t,19))*(.89+.14*sin(102*t+1.08*sin(68*t)))
    f=(582+j*271)*(1+.087*smooth(t,26)+.131*smooth(t,5)+.03*sin(t*151))
    p=phase(f)
    excite=noise(t,919,5870)*(.28+.143*sin(116*t))+sparks(t,64,923,4341,.031)
    shriek=.26*sin(p)+.21*sin(p*2.387)+.135*sin(p*3.761)
    y=excite+shriek+noise(t,97,513)*.195
    for v in (599,1678,2982,4226):y=bump(y,v*(1+j*.108),9.72,7.92)
    store('spike'+str(j),filt(tanh(y*1.314)*a,202,6529),loop=True)
# Wind, slipping tyres, gravel scatter and tracks.
for j in range(3):
    t=times(1.06+.091*j)
    hz=(618+j*131)*(1+.025*smooth(t,44)+.099*smooth(t,5)+.014*sin(143*t))
    p=phase(hz)
    howl=sin(p+.264*sin(p*1.691))+.34*sin(p*2.018)+.42*sin(p*.943+2.12*sin(38*t))
    y=.689*howl+.349*noise(t,571,1954)+.156*noise(t,2249,4816)
    store('skid'+str(j),bump(tanh(y)*(.67+.316*smooth(t,16)),810+145*j,3.67,5),True)
t=times(1.998)
store('grit',tanh((noise(t,167,1581)*.45+.28*noise(t,2374,7100)+.34*sparks(t,817,1374,6521,.008))*(.64+.247*smooth(t,47))),True)
store('dune',filt(noise(t,58,314)*(.6+.31*smooth(t,17))+noise(t,469,1959)*(.196+.113*smooth(t,23)),54,1980),True,16000)
store('gust',noise(t,88,503)*(.58+.29*smooth(t,4))+.19*noise(t,663,2650)+.146*sin(phase(332+54*smooth(t,2))),True,16000)
for j in range(3):
    t=times(.52)
    scatter=noise(t,264,2157)+.61*noise(t,2891,7784)+2.7*sparks(t,221,517,7041,.014)
    store('spray'+str(j),tanh(scatter*.83)*unit(t*18)*(exp(-t*(5+j))+.331*exp(-((t-.184)**2)/.006)))
t=times(.924)
y=np.zeros(len(t))
for j in range(21):
    y+=take('lightclunk2',t-j*.043-.004*rng.random(),1.37+rng.random()*.13)*rng.uniform(.27,1.0)
store('track',tanh(y*1.5+.19*noise(t,212,1647)),True)
# Uneven exhaust pulses and engine growl with slow, crossfaded loop points.
for j in range(3):
    t=times(1.24)
    f0=[61,79,122][j]
    p=phase(f0*(1+.009*smooth(t,29)))
    f=sin(p)+.521*sin(p*1.5)+.422*sin(p*2.001)+.283*sin(3*p)+.187*sin(4.5*p)
    tick=(.5+.5*cos(p+.41*sin(p*.251)))**7
    y=tanh(.741*f+tick*(2.61+.91*noise(t,174,3187))+.118*noise(t,41,383))
    store('motor'+str(j),filt(y,39,946+j*619),True,16000)
# Flame front, ignition and burning wreck.
for j in range(3):
    t=times(.776-.092*j)
    pop=sparks(t,138,370,4781,.023)
    roar=noise(t,68,321)+noise(t,382,1165)*.428
    a=unit(t*21)*unit((t[-1]-t)*4.68)*(.76+.205*smooth(t,18))
    jet=.37*noise(t,1216,5923)*(.35+.65*exp(-6*t))
    store('jet'+str(j),tanh(.763*roar+jet+.43*pop)*a+sin(tau*(39*t+.794*(1-exp(-52*t))))*.57*exp(-11*t))
t=times(1.731)
store('burn',tanh(.491*noise(t,71,351)+.158*noise(t,479,2638)+.826*sparks(t,173,924,6631,.014))*(.61+.343*smooth(t,12)),True)
# Air bells from short bike chirps to low, staggered truck chords.
for j,chord in enumerate(([405,533],[349,438],[286,357],[221,277,336],[162,213,255],[119,149,179],[95,139,198],[78,118,158,234],[118,166,209,248])):
    hold=[.212,.332,.365,.456,.573,.701,.826,.933,.683][j]
    t=times(hold+.288)
    y=np.zeros(len(t))
    for i,hz in enumerate(chord):
        x=np.maximum(t-.014*i,0)
        fall=np.maximum(x-hold,0)
        f=hz*(1-.149*exp(-67*x)-.089*(1-exp(-29*fall))+.0041*sin(tau*(6.11+i*.59)*x)+.002*smooth(t,33))
        p=phase(f)
        body=0
        for k in range(1,1+min(32,int(6600/hz))):
            a=.24*exp(-k*.127)+.48*exp(-((hz*k-586)/441)**2)+.21*exp(-((hz*k-1317)/569)**2)
            body+=a*sin(k*p+.145*k*rng.random())/(k**.344)
        y+=body*unit(x*(49-j*3.2))*exp(-fall*(21+i*3))
    air=(.093*exp(-22*t)+.061*exp(-19*abs(t-hold)))*noise(t,512,3141)
    # A little turbulence at the mouth. Big air horns stutter at full pressure.
    pulse=.887+.091*sin(117*t+.78*sin(42*t))+.044*sin(164*t)
    y=tanh(.862*y)*(pulse if j>3 else 1)+air
    y=bump(y,1182-j*53,1.6,2.3)
    store('bell'+str(j),filt(y,55,4220),rate=16000)
Path('bank.json').write_text(json.dumps(bank,separators=(',',':')))
print(len(bank),'sounds',Path('bank.json').stat().st_size,'bytes')
