import json,math,re,collections,os,shapely as sh
from shapely.geometry import LineString,box,Polygon
from shapely.ops import unary_union,linemerge
data=json.load(open('raw.json'))
# TIGER names often give two different route designations to the same street
def width(n,c):
 if c=='S1100':return 8.2
 if n in ('Windward Ave','Pacific Ave','Ocean Ave','Abbot Kinney Blvd','Main St','Lincoln Blvd','Venice Blvd','Rose Ave','Sunset Blvd','Santa Monica Blvd','Wilshire Blvd','Washington Blvd','Broadway','Ocean Park Blvd','Pico Blvd'):return 6.9
 if 'Blvd' in n or 'Hwy' in n or c=='S1200':return 6.4
 if n.endswith((' Ave',' Dr',' St',' Rd')):return 4.6
 return 3.8
names=[]; segments={}
for n,c,ps in data:
 if (c=='S1710' and 'Ocean Front' not in n) or (n.endswith((' Ct',' Pl')) and ps[0][0]<1200 and ps[0][1]>-1800) or n in ('Alley','Ramp'):continue
 if n not in names:names.append(n)
 wid=width(n,c)
 for a,b in zip(ps,ps[1:]):
  a=tuple(a);b=tuple(b)
  if a==b:continue
  k=tuple(sorted((a,b)))
  if k in segments and (segments[k][1]>=wid or c!='S1400'):continue
  segments[k]=(names.index(n),wid)
# retain nodes where streets meet, reduce oversampling between junctions
junc=collections.Counter(pt for k in segments for pt in k)
groups=collections.defaultdict(list)
for k,key in segments.items():groups[key].append(k)
roads=[];buffers=collections.defaultdict(list)
for (id,w),lines in groups.items():
 merged=linemerge(lines)
 for line in getattr(merged,'geoms',[merged]):
  pts=list(line.coords);first=0;ends=[]
  for i in range(1,len(pts)):
   if i==len(pts)-1 or junc[pts[i]]>2:
    seg=LineString(pts[first:i+1]).simplify(.62)
    first=i;ends.extend(list(seg.coords)[:-1])
  ends.append(pts[-1]);buffers[w].append(LineString(ends))
  for a,b in zip(ends,ends[1:]):
   if math.dist(a,b)>.05:roads.append([*(round(v*10) for v in a+b),round(w*10),id])
print('segments',len(roads),'km',round(sum(math.dist(r[:2],r[2:4]) for r in roads)/10000),flush=True)
u=unary_union([x.buffer(w,quad_segs=2,join_style=2,mitre_limit=1.35) for w,lines in buffers.items() for x in lines])
print('built union',flush=True)
edges=[]
def border(s,wide):
 points=list(s.simplify(.31).coords)
 if len(points)<4:return
 if s.is_ccw:points=points[::-1] # normal toward sidewalk = (dz,-dx) for CW. Revisit winding for exterior
 edges.append([wide,*[round(k*10) for pt in points[:-1] for k in pt]])
for poly in getattr(u,'geoms',[u]):
 outer=poly.exterior.simplify(.31)
 if not outer.is_ccw:outer=sh.reverse(outer)
 edges.append([1,*[round(k*10) for pt in list(outer.coords)[:-1] for k in pt]])
 for loop in poly.interiors:
  p=Polygon(loop)
  if p.area<5:continue
  border(loop,1 if p.area>170 and not p.buffer(-5).is_empty else 0)
print('loops',len(edges),sum(len(e)//2 for e in edges))
json.dump([names,roads,edges],open('city.json','w'),separators=(',',':'))
