"""Build the embedded Mulholland face and a reduced outline for physical lettering.
Run from this directory with Python 3 and fontTools.
Coordinates in the specimen use 20 design units per source pixel.
"""
import json,random,math,string
from pathlib import Path
from fontTools.fontBuilder import FontBuilder
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.feaLib.builder import addOpenTypeFeaturesFromString

def area(path):
    return sum(x*v-u*y for (x,y),(u,v) in zip(path,path[1:]+path[:1]))/2

def reduce(line,eps):
    if len(line)<3:return line
    (x,y),(u,v)=line[0],line[-1]
    k=max(math.hypot(u-x,v-y),.01)
    def distance(a):
        p,q=a
        t=max(0,min(1,((p-x)*(u-x)+(q-y)*(v-y))/(k*k)))
        return math.hypot(p-x-t*(u-x),q-y-t*(v-y))
    d,i=max((distance(a),i) for i,a in enumerate(line[1:-1],1))
    if d<eps:return [line[0],line[-1]]
    return reduce(line[:i+1],eps)[:-1]+reduce(line[i:],eps)
def simplify(line,e):
    r=reduce(line+[line[0]],e)[:-1]
    return r if len(r)>2 else line

master=json.loads(Path('lettering.json').read_text())
def inside(x,y,line):
    return sum((a>y)!=(b>y) and x<(v-u)*(y-a)/(b-a)+u for (u,a),(v,b) in zip(line,line[1:]+line[:1]))%2
for curves in master.values():
    for line in curves:
        hole=sum(inside(*line[0],other) for other in curves if other!=line)%2
        if (area(line)>0)!=bool(hole):line.reverse()
# New glyphs are on the 42-pixel cap grid of the master outlines.
# Faceted bowls, a high crossbar, uneven ink edges, and clipped corners.
glyphs={};metrics={};mapping={}
face={'familyName':'Mulholland','resolution':840,'boundingBox':{'yMin':-122,'yMax':938},'underlineThickness':42,'glyphs':{}}
def add(name,lines,advance,ch=None):
    pen=TTGlyphPen(None)
    for line in lines:
        pen.moveTo(tuple(line[0]))
        for xy in line[1:]:pen.lineTo(tuple(xy))
        pen.closePath()
    glyphs[name]=pen.glyph()
    metrics[name]=(advance,min((a for line in lines for a,b in line),default=0))
    if ch:
        mapping[ord(ch)]=name
        if ch.isalpha():mapping[ord(ch.lower())]=name
        cmds=[]
        for line in lines:
            poly=simplify(line,18)
            cmds.append('m %d %d'%tuple(poly[0]))
            cmds.extend('l %d %d'%tuple(p) for p in poly[1:])
        face['glyphs'][ch]={'ha':advance,'o':' '.join(cmds)}

def hand(ch,*paths):
    rng=random.Random('venice'+ch)
    result=[]
    for idx,coords in enumerate(paths):
        a=list(map(float,coords.replace(',',' ').split()))
        line=[(x,42-y) for x,y in zip(a[::2],a[1::2])]
        if (area(line)>0)==(idx==0):line.reverse()
        edge=[]
        for i,q in enumerate(line):
            left,right=line[i-1],line[(i+1)%len(line)]
            d=rng.uniform(.55,1.1)
            for side in (left,right):
                h=min(.28,d/math.dist(q,side))
                edge.append(tuple(a+(b-a)*h for a,b in zip(q,side)))
        out=[]
        for p,q in zip(edge,edge[1:]+edge[:1]):
            n=math.ceil(math.dist(p,q)/1.75)
            for j in range(n):
                out.append([round((p[i]+(q[i]-p[i])*j/n+rng.uniform(-.245,.245))*20) for i in range(2)])
        result.append(out)
    master[ch]=result

hand('B','0 0 16 0 21 3 23 7 23 16 20 20 24 24 24 35 21 40 17 42 0 42','7.6 7.6 14 7.6 16 10 16 15 14 16.8 7.6 16.8','7.6 24.4 14 24.4 16.4 26 16.4 32.8 14 34.6 7.6 34.6')
hand('C','6 0 17 0 23.5 6 23.5 14 16 14 16 9 14 7 10 7 7.6 9 7.6 33 10 35 14 35 16 33 16 27 23.5 27 23.5 36 17 42 6.2 42 0 36 0 6')
hand('E','0 0 21 0 21 7.7 7.4 7.7 7.4 16.2 18.7 16.2 18.7 24 7.5 24 7.5 34.5 21 34.5 21 42 0 42')
hand('F','0 0 21 0 21 7.6 7.4 7.6 7.4 16.3 19.2 16.3 19.2 24 7.4 24 7.4 42 0 42')
hand('G','6 0 17.5 0 23.5 6 23.5 13.2 16 13.2 16 9 14 7.2 10 7.2 7.5 9.4 7.5 32.8 10 34.9 14 34.9 16.2 32.8 16.2 25 11 25 11 18 23.8 18 23.8 36 17 42 6 42 0 36 0 6')
hand('I','0 0 7.6 0 7.6 42 0 42')
hand('J','15 0 22.6 0 22.6 36 16 42 6 42 0 36 0 26 7.5 26 7.5 33 9.6 35 13 35 15.1 32.7')
hand('K','0 0 7.3 0 7.3 15.6 16.5 0 24.8 0 14 18.8 25.2 42 16.6 42 9.2 26.6 7.5 29.2 7.5 42 0 42')
hand('P','0 0 16 0 21 3 23.6 8 23.6 18 20 23 16.5 25 7.6 25 7.6 42 0 42','7.6 7.6 14 7.6 16 10 16 15.6 14.1 17.5 7.6 17.5')
hand('Q','6 0 17 0 23.6 6 23.6 34 22 36.8 26.2 41.4 21.5 45.4 17.3 41.4 6 42 0 36 0 6','7.5 9 9.5 7.2 14.1 7.2 16.2 9.4 16.2 28.3 14.2 26 9.7 30.1 13.7 34.6 9.6 34.6 7.5 32.6')
hand('S','6 0 17.7 0 23.1 5.8 23.1 13.6 15.8 13.6 15.8 9 14.2 7.3 9 7.3 7.3 9.2 7.3 13.9 9.4 16 18 19.6 23.5 25 23.5 36 17.5 42 5.7 42 0 36.6 0 28 7.4 28 7.4 32.7 9.3 34.6 14 34.6 16.2 32.4 16.2 27.9 14.2 25.9 5.3 22.1 0 16.9 0 5.6')
hand('T','0 0 23 0 23 7.7 15.3 7.7 15.3 42 7.6 42 7.6 7.7 0 7.7')
hand('V','0 0 7.7 0 12.7 26.5 17.9 0 25.3 0 16 42 9.1 42')
hand('W','0 0 7.4 0 10 22.4 14.2 4 19.8 4 23.9 22.1 26.8 0 34.1 0 28.3 42 21.1 42 17 23.6 12.6 42 5.8 42')
hand('X','0 0 8.2 0 12.7 12.4 17.5 0 25.4 0 16.9 20 26.2 42 17.8 42 12.5 28.3 7.7 42 0 42 8.6 20.2')
hand('Y','0 0 7.9 0 12.5 15.8 17.5 0 25.6 0 16.1 24.1 16.1 42 8.5 42 8.5 24')
hand('Z','0 0 22.5 0 22.5 7 8.8 34.7 22.7 34.7 22.7 42 0 42 0 35.1 13.4 7.2 0 7.2')
master['0']=master['O']
hand('1','1 7.5 10.4 0 16 0 16 34.8 22 34.8 22 42 1 42 1 34.8 8.4 34.8 8.4 11.5 1 16.2')
hand('2','0 6 6 0 17.6 0 23.6 6 23.6 16 21.4 20.9 7.7 32.3 7.7 34.5 23.8 34.5 23.8 42 0 42 0 29.1 2.4 25.3 15.8 14.6 15.8 9.2 14 7.2 9.3 7.2 7.4 9.2 7.4 14 0 14')
hand('3','0 6 6 0 17.7 0 23.2 6 23.2 16 19.7 20.2 23.6 24.2 23.6 36 17.4 42 6 42 0 36 0 28 7.3 28 7.3 33 9.3 34.8 14.4 34.8 16.2 32.7 16.2 26 14 24 8.6 24 8.6 17 14 17 16 15 16 9 14 7.2 9.2 7.2 7.5 9 7.5 13 0 13')
hand('4','10.5 0 19.8 0 19.8 25.6 23.2 25.6 23.2 33.2 19.8 33.2 19.8 42 12.6 42 12.6 33.2 0 33.2 0 26','6.5 26 12.9 10.5 12.9 26')
hand('5','0 0 23 0 23 7.5 7.3 7.5 7.3 15.3 17.6 15.3 23.5 21.4 23.5 36 17.2 42 6 42 0 36 0 28 7.3 28 7.3 33 9.3 34.7 14 34.7 16 32.7 16 24.8 13.9 22.5 0 22.5')
hand('6','6 0 17.5 0 23 5.5 23 12 15.7 12 15.7 9 14 7 9.5 7 7.5 9.2 7.5 16.3 17.8 16.3 23.6 22 23.6 36 17.5 42 6 42 0 36 0 6','7.5 23.3 14 23.3 16.2 25.3 16.2 33 14 35 9.5 35 7.5 33')
hand('7','0 0 23.6 0 23.6 7.5 11.2 42 3 42 15.4 7.6 0 7.6')
hand('8','6 0 17.3 0 23.3 6 23.3 16.5 19.6 20 23.7 24.6 23.7 36 17.5 42 6 42 0 36 0 24.6 4 20 .3 16.5 .3 6','7.5 9.1 9.3 7.2 14 7.2 16 9 16 15 14 17 9.5 17 7.5 15','7.5 26 9.4 24 14.2 24 16.2 26 16.2 33 14 35 9.5 35 7.5 33')
master['9']=[[(470-x,840-y) for x,y in path] for path in master['6']]
hand('-','0 18 15.5 18 15.5 25 0 25')
hand('/', '0 44 15 -1 21 -1 6 44')
hand("'",'0 0 7 0 4.5 12 0 12')
hand('&','7 0 16 0 21 5 21 12 15 20 19 26 22 20 28 23 23 32 29 42 21 42 18 38 13 42 5 42 0 36 0 27 6 19 2 13 2 5','8.5 7 14.4 7 14.4 11 11 15.4 8.5 11.3','7 29 10.5 24.6 15 32.3 11 35.2 7 35.2')
hand('?','0 6 6 0 17 0 23 6 23 17 15 25 15 29 8 29 8 22 15.5 14 15.5 9 14 7 9 7 7.5 9 7.5 13 0 13')
master['?']+= [[(x+148,y) for x,y in master['.'][0]]]
for x,y,name in [(0,0,'.notdef'),(0,0,'space')]: add(name,[],340,' ' if name=='space' else None)
for ch in string.ascii_uppercase+string.digits+".-/'&?":
    contours=master[ch]
    xmin=min(x for line in contours for x,y in line)
    width=max(x for line in contours for x,y in line)-xmin
    advance=522 if ch.isnumeric() else width+47
    lines=[[(x-xmin+(advance-width)//2,y) for x,y in simplify(line,2.6)] for line in contours]
    add('uni%04X'%ord(ch),lines,advance,ch)
# Five separate impressions of a single heavy, clipped star. In the TTF only.
# Reuse the headline's cap grid and edge treatment, leaving 3D street type alone.
stamp=[(17,0),(20,0),(24,13),(36,13),(37,16),(27,25),(31,39),
       (29,42),(18,33),(7,42),(5,40),(9,25),(0,16),(0,13),(13,13)]
for number in range(5):
    rng=random.Random('pacific'+str(number))
    name='stamp'+str(number)
    edge=[]
    for j,((x,y),(u,v)) in enumerate(zip(stamp,stamp[1:]+stamp[:1])):
        edge.append((x+rng.uniform(-.84,.84),y+rng.uniform(-.84,.84)))
        # Irregular bites along the outline stay visible when downsampled.
        if j in [(number+k)%len(stamp) for k in (1,5,8,12)] and math.dist((x,y),(u,v))>9:
            t=rng.uniform(.34,.68)
            a,b=x+(u-x)*t,y+(v-y)*t
            dx,dy=18-a,22-b
            edge.extend([(a-(u-x)*.125,b-(v-y)*.125),(a+dx*.28-.85,b+dy*.29-1.15),(a+(u-x)*.06,b+(v-y)*.06)])
    # Keep the negative space off-centre, like a pull of dry ink.
    x,y=[(12,18),(18,10),(11,16),(24,26),(14,26)][number]
    hand(name,' '.join(f'{a} {b}' for a,b in edge),
         f'{x+1} {y} {x+3.15} {y+.1} {x+2} {y+5.1} {x-.5} {y+8.1} {x+.5} {y+4.4} {x-1.3} {y+4.2}')
    rng=random.Random('ragged'+str(number))
    for k,p in enumerate(master[name][0]):
        if k%2==0:
            p[0]+=rng.randint(-10,10)
            p[1]+=rng.randint(-13,13)
    lines=[[(x+34,y) for x,y in simplify(line,2)] for line in master[name]]
    add(name,lines,812)
    mapping[0xe000+number]=name
mapping[0x2605]='stamp0'
# The two original word contours preserve the distinctive ink bridges, repeats and baseline drift.
for word,width in [('Mulholland',5072),('Dr',1194)]:
    add(word,[simplify(line,2.15) for line in master[word]],width)
fb=FontBuilder(1000,isTTF=True)
fb.setupGlyphOrder(list(glyphs))
fb.setupCharacterMap(mapping);fb.setupGlyf(glyphs);fb.setupHorizontalMetrics(metrics)
fb.setupHorizontalHeader(ascent=932,descent=-92)
fb.setupNameTable({'familyName':'Mulholland','styleName':'Regular','uniqueFontIdentifier':'Mulholland for Violet 1.0','fullName':'Mulholland','psName':'Mulholland-Regular'})
fb.setupOS2(sTypoAscender=932,sTypoDescender=-92,usWinAscent=948,usWinDescent=100,sCapHeight=840)
fb.setupPost();fb.setupMaxp()
feature='feature ss01 { '
for text,glyph in [('MULHOLLAND','Mulholland'),('DR.','Dr')]:
    feature+='sub '+' '.join(mapping[ord(c)] for c in text)+' by '+glyph+'; '
addOpenTypeFeaturesFromString(fb.font,feature+'} ss01;')
fb.font.recalcTimestamp=False
fb.font['head'].created=fb.font['head'].modified=3880224000
fb.save('Mulholland.ttf')
Path('signs.json').write_text(json.dumps(face,separators=(',',':')) + '\n')
