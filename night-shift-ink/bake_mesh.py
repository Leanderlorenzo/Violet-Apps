import numpy as np,math
from pathlib import Path
import os
os.chdir(Path(__file__).resolve().parent)
import json,random
def components(n,f):
    m=[set() for _ in range(n)]
    for j in f:
        for i in j:m[i].update(j)
    done=set();parts=[]
    for i in range(n):
        if i in done:continue
        todo=set([i]);p=set()
        while todo:
            k=todo.pop();p.add(k);todo.update(m[k]-p)
        done.update(p);parts.append(list(p))
    return sorted(parts,key=len,reverse=True)

J={k:np.array(a) for k,a in json.load(open("joints.json")).items()}
raw=json.load(open("sculpts.json"))
out=open('cast.h','w')
out.write('// Model-space skin and pigment data. See CREDITS.txt for sources.\n')
def unit(a):return a/max(np.linalg.norm(a),1e-8)
def soft(x):
    a=min(1,max(0,x));return a*a*(3-2*a)
def frame(a,b):
    u=unit(a-b);s=np.cross(u,[1,0,0]);return np.array([unit(np.cross(s,u)),u,-unit(s)]).T
j=J
A=np.eye(3)
bones=[(j['pelvis'],A),(j['spine-2'],A),(j['neck'],A)]
for side in ('r-','l-'):
    hip,knee,ankle,sh,el,wr=[j[side+k] for k in ('upper-leg','knee','ankle','shoulder','elbow','hand')]
    bones.extend([(hip,frame(hip,knee)),(knee,frame(knee,ankle)),(ankle,A),(sh,frame(sh,el)),(el,frame(el,wr))])
def skin(key,p,part):
    x,y,z=p
    b=8 if x>0 else 3
    a=abs(x)
    if key in ('face','hair'):return 2,1,soft((y-1.519)/.071)
    if key=='hands':return b+4,b+4,1
    if key=='shoes':return b+2,b+2,1
    if part==1:
        if y>.69:return 0,b,soft((y-.863)/.158)
        if y<.24:return b+2,b+1,soft((.145-y)/.106)*.33
        return b,b+1,soft((y-.43)/.18)
    if a>.185 and y>1.027:
        # sleeve and high armhole
        if a>.323 or (a>.254 and z>.1 and y<1.22):
            el=bones[b+4][0]
            return b+4,b+3,soft((np.dot(p-el,unit(bones[b+4][1][:,1]+bones[b+3][1][:,1]))*-.99+.063)/.142)
        return b+3,1,soft((a-.185+(.05 if y<1.377 else 0))/.105)
    return 1,0,soft((y-1.048)/.245)
def colour(key,p,part,n):
    x,y,z=p;a=abs(x)
    m=0;s=1
    if key=='face':
        m=1
        s*=.65+.35*soft((y-1.572)/.085)
        if z>.113:
            s*=1-.67*soft(1-abs(y-1.698)/.022)*soft(1-abs(a-.033)/.03)
            if y<1.635:s*=.79
            if abs(y-1.628)<.006 and a<.03:s*=.49
        if (z<.028 and y>1.649) or y>1.76 or (a>.063 and z<.105 and y>1.702):m=2
    elif key=='hair':m=2;s*=.75+.54*random.random()
    elif key=='hands':m=3
    elif key=='shoes':m=4;s*=.6 if y<.027 else 1.09
    elif part==1:
        m=5
        if abs(y-.523)<.064:s*=.87
        s*=1-.48*soft((.066-a)/.066)
    elif a>.194:
        m=0
        if a>.46 and z>.176:m=6
        s*=.75+.25*soft((a-.2)/.07)
    elif y>1.536 and a<.099:m=6
    elif z>.073 and y>1.21 and a<.012+(y-1.21)*.36:
        m=(6 if a>.024 or y>1.511 else 7) if a<.004+(y-1.21)*.248 else 8
    else:
        if y<.925:s*=.67
        if z<-.05 and a<.006:s*=.78
        if y>1.43 and z<0:s*=.85
        if z>0 and y>1.377 and a>.114:s*=.92
    if key in ('jacket','uniform'):
        s*=1+.085*math.sin(48*x+41*y+31*z)+.056*math.sin(55*y-12*z)
        if y<1.12 and part==0 and abs(x)<.19:s*=.86
    return m,s
random.seed(2121)
for key,(pp,ff) in raw.items():
    v=np.array(pp);f=np.array(ff)
    parts=components(len(v),ff)
    ids=np.zeros(len(pp),int)
    for i,q in enumerate(parts):ids[q]=i
    print(key,len(pp),[len(a) for a in parts][:6])
    if key=='hands':
        for a in v:
            s=1 if a[0]>0 else -1
            wr=J[('l-' if s==1 else 'r-')+'hand']
            d=a-wr
            a[:]=wr+d*(1-.45*soft((np.linalg.norm(d)-.028)/.14))
    if key=='hair':
        v[:]=(v-[0,1.69,.052])*[1.079,1.09,1.06]+[.003,1.695,.058]
    if key=='face':
        v[:,0]*=1.02
    if key in ('jacket','uniform'):
        # Slightly fuller cloth around the break at the ankle
        for i,a in enumerate(v):
            x,y,z=a
            if ids[i]==1:
                a[1]-=.024*soft((.28-y)/.21)
            elif abs(x)<.201 and y<1.1:
                t=soft((1.1-y)/.23)
                a[1]-=.047*t;a[0]*=1+.067*t;a[2]*=1+.12*t
    n=np.zeros_like(v)
    a,b,c=v[f[:,0]],v[f[:,1]],v[f[:,2]]
    normals=np.cross(b-a,c-a)
    normals/=np.maximum(1.e-10,np.linalg.norm(normals,axis=1,keepdims=True))
    for i in range(3):np.add.at(n,f[:,i],normals)
    n/=np.maximum(1.e-10,np.linalg.norm(n,axis=1,keepdims=True))
    ao=np.zeros(len(n));hits=np.zeros(len(n))
    for u in range(3):
        h=f[:,u];k=f[:,(u+1)%3]
        d=v[k]-v[h];d/=np.maximum(1e-9,np.linalg.norm(d,axis=1,keepdims=True))
        np.add.at(ao,h,np.sum(n[h]*d,axis=1));np.add.at(hits,h,1)
    ao=np.clip(1-ao/np.maximum(hits,1)*1.85,.4,1.24)
    out.write('static const Bind '+key+'Points[]={\n')
    for i,p in enumerate(v):
        m,s=colour(key,p,ids[i],n[i]);ix,iy,t=skin(key,p,ids[i])
        w=int(round(t*255))
        def fmt(k):
            pt=(p-bones[k][0])@bones[k][1];normal=n[i]@bones[k][1]
            return '{'+','.join(map(str,np.rint(np.r_[pt*10000,normal*126]).astype(int)))+'}'
        out.write('{%s,%s,%d,%d,%d,%d,%d},\n'%(fmt(ix),fmt(iy),ix,iy,w,m,min(255,max(1,round(154*s*ao[i]*random.uniform(.89,1.1))))))
    out.write('};\nstatic const uint16_t '+key+'Faces[]={\n')
    for i in range(0,len(f),8):out.write(','.join(map(str,f[i:i+8].flatten()))+',\n')
    out.write('};\n')
