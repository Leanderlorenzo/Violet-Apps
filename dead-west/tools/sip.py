"""Add the two prop poses to the browser copy of the rider only."""
import sys
from pathlib import Path
src=Path(sys.argv[1])
def amend(path, edits):
    s=path.read_text()
    for a,b in edits:
        assert s.count(a)==1,a
        s=s.replace(a,b)
    path.write_text(s)
amend(src/'action.rs',[
 ('pub(crate) fn hero(p: &mut Pen, f: &Fight) {','''pub(crate) fn hero(p: &mut Pen, f: &Fight) { trail_hero(p,f,0.,0.) }
pub(crate) fn trail_hero(p:&mut Pen,f:&Fight,sip:f32,rush:f32){'''),
 ('    actor(\n        &mut q,\n        &Actor {\n            time: f.time,','''    actor_find(
        &mut q,sip,rush,
        &Actor {
            time: f.time,''')
])
amend(src/'cast.rs',[
 ('pub fn actor(p: &mut Pen, a: &Actor) {','''pub fn actor(p: &mut Pen, a: &Actor) { actor_find(p,0.,0.,a) }
pub fn actor_find(p:&mut Pen,sip:f32,rush:f32,a:&Actor){'''),
 ('    if gunner {\n        let elbow = (','''    let drinking=sip>0.&&gunner;
    let age=1.08-sip;
    let raise=ease(age/0.32)*ease(sip/0.28);
    let tip=ease((age-0.22)/0.22)*ease((sip-0.18)/0.19);
    if drinking{
        // Carry the other prop low, with the elbow clear of the hip.
        q.ink("0 0 -14 9 -16 22",2.4);
        gun(&mut q.pose(-15.,21.,-0.88,0.88,-0.86+s*0.073),a.weapon,0.,a.mods);
    }else if gunner {
        let elbow = ('''),
 ('    let head = (\n        tilt * 9.', '''    if drinking{acting.rear=false;}
    let head = (
        -tip*3.4+tilt * 9.'''),
 ('-14. - kick * 1.5 - snap,','-14. - kick * 1.5 - snap - 2.1*tip,'),
 ('            tilt * 0.61 + run * s * 0.07','            -tip*0.44+tilt * 0.61 + run * s * 0.07'),
 ('    };\n    // On the far three exposures','''        if rush>0. && !drinking && hurt<0.2 {
            let stub=5.+rush*1.28;
            let mut cig=h.pose(if acting.rear{10.}else{4.},6.,1.,1.,0.19+0.12*s*run);
            cig.l(0.,0.,stub,0.,4.4,W);
            cig.l(0.,0.,stub,0.,3.32,K);
            cig.l(stub-2.,-1.6,stub-2.,1.7,0.93,W);
            cig.dot(stub,0.,1.32,W);
            for j in 0..2{
                let mut last=(stub,-1.);
                for i in 1..10 {
                    let u=i as f32;
                    let point=(stub+1.6*((u*0.8-t*6.+j as f32*1.7).sin())+u*0.31,-u*1.67);
                    cig.line(last,point,1.09-u*0.093,if j==0{W}else{G});
                    last=point;
                }
            }
        }
    };
    // On the far three exposures'''),
 ('    if gunner {\n        q.cel', '''    if drinking {
        // Keep the neck at the lips as the bottle pivots. The forearm follows its centre.
        let toss=ease((age-0.92)/0.16);
        let rotation= -0.23-0.35*toss-1.77*tip-0.085*(age*22.).sin()*tip;
        let (sn,cs)=rotation.sin_cos();
        let x=19.+(head.0+5.-19.)*raise+12.*toss;
        let y=7.+(head.1+5.-tip*2.-7.)*raise-9.*toss;
        let wrist=(x-sn*14.,y+cs*14.);
        let elbow=(13.+12.*raise+3.*(age*7.).sin(),14.-tip*14.);
        for (weight,col) in [(3.9,W),(2.55,K)]{
            q.line((0.,0.),elbow,weight,col);q.line(elbow,wrist,weight,col);
        }
        let mut bottle=q.pose(x,y,1.,1.,rotation);
        let path="-2 0 2 0 2 7 6 10 6 21 5 23 -6 22 -6 11 -2 7 Z";
        bottle.stroke(path,3.82,W);bottle.shape(path,K,1.56);
        bottle.solid("-5 12 5 11 5 18 -5 19 Z",W);
        bottle.ink("-3 13 -1 17 0 14 2 17 3 13",1.);
        bottle.stroke("-1 1 -1 7 -4 10 M -4 20 1 21",0.94,W);
    }else if gunner {
        q.cel''')
])
