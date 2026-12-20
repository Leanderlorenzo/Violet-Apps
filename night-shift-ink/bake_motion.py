import numpy as np,math,sys
def bvh(file):
    h,m=open(file).read().split('MOTION')
    frame=np.loadtxt(m.splitlines()[3:])[1:]
    names=[];par=[];offset=[];stack=[];cur=0
    for line in h.splitlines():
        s=line.strip().split()
        if not s:continue
        if s[0] in ('ROOT','JOINT','End'):
            cur=len(names);names.append(s[1] if s[0]!='End' else names[stack[-1]]+'End');par.append(stack[-1] if stack else -1)
        if s[0]=='{':stack.append(cur)
        if s[0]=='}':stack.pop()
        if s[0]=='OFFSET':offset.append(np.array([float(v) for v in s[1:4]]))
        if s[0]=='CHANNELS':assert s[-3:]==['Zrotation','Yrotation','Xrotation']
    joints={}; mats={};c=3
    def mat(a,b):return np.einsum('ijk,ikl->ijl',a,b)
    for i,n in enumerate(names):
        p=par[i]
        if p<0:joints[n]=frame[:,:3]
        else:joints[n]=joints[names[p]]+mats[names[p]]@offset[i]
        if n.endswith('End'):continue
        A=np.tile(np.eye(3),(len(frame),1,1)) if p<0 else mats[names[p]]
        for a,b in [(0,1),(2,0),(1,2)]:
            ang=np.deg2rad(frame[:,c]);c+=1
            R=np.tile(np.eye(3),(len(frame),1,1))
            R[:,a,a]=R[:,b,b]=np.cos(ang)
            R[:,a,b]=-np.sin(ang);R[:,b,a]=np.sin(ang)
            A=mat(A,R)
        mats[n]=A
    assert c==frame.shape[1]
    v=(joints['Hips'][-1]-joints['Hips'][0]);v[1]=0;v/=np.linalg.norm(v);u=np.cross([0.,1.,0.],v)
    r=np.array([u,[0,1,0],v]).T
    return {k:a@r*.05645 for k,a in joints.items()}
def unit(x):return x/np.linalg.norm(x)
def sample(path,start,length):
    j=bvh(path+'.bvh')
    def row(i):
        def V(a,b):return unit(j[b][i]-j[a][i])
        hip=V('RightUpLeg','LeftUpLeg')
        spine=V('Spine','Neck1')
        sh=V('RightArm','LeftArm')
        data=[hip,sh,spine]
        for prefix in ('Right','Left'):
            a,b,c,d,e,f,g=[prefix+s for s in ('UpLeg','Leg','Foot','ToeBase','Arm','ForeArm','Hand')]
            toe=V(c,d);phi=math.atan2(toe[1],toe[2])+.364
            data.extend([V(a,b),V(b,c),[toe[0],math.sin(phi),math.cos(phi)],V(e,f),V(f,g)])
        return np.array(data)
    def frame(f):
        lo=int(f);t=f-lo
        return row(lo)*(1-t)+row(lo+1)*t
    return [frame(start+length*i/32)+(frame(start)-frame(start+length))*(.5-.5*math.cos(math.pi*i/32)) for i in range(32)]
from pathlib import Path
if not all(Path(n+'.bvh').is_file() for n in ('07_01','09_01')):
    sys.exit('Run inside the source directory with 07_01.bvh and 09_01.bvh present. See README.md.')
with open('strides.h' ,'w') as out:
    out.write('// CMU locomotion, resampled to relative bone directions at 32 phases per cycle.\nstatic const int16_t motion[2][32][13][3]={\n')
    for path,start,count in [('07_01',56,130),('09_01',2,89)]:
        out.write('{\n')
        for frame in sample(path,start,count):
            out.write('{'+','.join('{%d,%d,%d}'%tuple(a*8192) for a in frame)+'},\n')
        out.write('},\n')
    out.write('};\n')
