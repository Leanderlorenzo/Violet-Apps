import shapefile, json, os, math, re
from shapely.geometry import LineString,box,shape
r=shapefile.Reader('roads.zip')
lo,la=-118.4728,33.9875
bb=(-118.522,33.955,-118.232,34.124)
clip=box(*bb)
out=[]
for s in r.iterShapeRecords(bbox=bb):
 n=s.record.FULLNAME;cat=s.record.MTFCC
 if cat not in ('S1100','S1200','S1400','S1630','S1710') or not n: continue
 g=shape(s.shape.__geo_interface__).intersection(clip)
 if g.is_empty:continue
 for road in (g.geoms if g.geom_type=='MultiLineString' else [g]):
  if road.geom_type!='LineString':continue
  points=[(round((x-lo)*92397,2),round((la-y)*110922,2)) for x,y in road.coords]
  out.append([n,cat,points])
  if n in ('Pacific Ave','Windward Ave','Main St','Ocean Front Walk','Venice Blvd','Santa Monica Blvd','Abbot Kinney Blvd') and min(math.hypot(x,y) for x,y in points)<1500:print(n,cat,len(points),[(x,y) for x,y in points if abs(x)<230 and abs(y)<250])
json.dump(out,open('raw.json','w'));print(len(out))
