"""Build the game's own one-bit bitmap alphabet. One row of cells per token.
The wordmark has 24-pixel masters. Body and label sizes have independent
hinting so that a one-cell crossbar or hairline never disappears.
"""
from pathlib import Path
alpha='ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789-/.* '
masters={}
def block(letter,width,rows):
    cells=[]
    for item in rows.split():
        bits=0
        token,_,num=item.partition(':')
        for span in token.split(','):
            bounds=[int(q) for q in span.split('-')]
            for pos in range(bounds[0],bounds[-1]+1):
                assert 0<=pos<width,(letter,pos)
                bits|=1<<pos
        cells += [bits]*int(num or 1)
    assert len(cells)==24,(letter,len(cells))
    masters[letter]=(width,cells)

# Wide counters, heavy shoulders, sheared terminals. The small notches
# in the long strokes are intentional. Each number is a column index.
block('D',24,'''
0-1,7-13 0-1,7-16 0-1,3-5,7-18 0-19 0-1,13-20 0-1,16-21 0-1,17-21 0-1,18-22
0,19-22 0,19-23:2 0,20-23:3 0,20-23 0,21-22
0,21-22 0,21-22 0,20-21 0,19-20 0,18-19 16-18 10-16 1-13
''')
block('U',24,'''
1,20-23:9 1,19-23:2 0-1,19-22:4 1-2,18-22 1-2,18-21:2
2-5,17-21 2-7,17-20 3-10,17-19 4-14,16-18 6-16 8-14
''')
block('N',24,'''
7-12 5-16 4-8,11-19 3-6,14-20 2-4,17-21 1-3,18-21 1-2,18-22 1-2,19-22
0-2,19-22 0-3,20-23:2 0-4,20-23 0-2,20-23:2 0-1,20-23:4
1,20-23:4 0-1,20-23:2
''')
block('E',24,'''
9-16 7-16 5-16 4-22 3-10 2-6 2-5 1-4
1-3,8-10 0-11 0-11 0-23 0-3:4
1-3 1-4 2-5 3-8 3-9 4-9 6-11,21-22 8-23
''')
block('A',24,'''
9-14 6-17 5-8,12-19 4-5,15-20 3-4,16-21 2-3,17-21 2,18-22 1-2,18-22
1-2,19-22 1-2,19-22 0-2,19-23 0-1,20-23 0-1,14-23 0-23 0-1,12-23 0-1,20-23
0,20-23:5 0-1,20-23:3
''')
block('S',23,'''
7-21 5-14 3-10 2-8 1-6 1-4 0-3 0-3
0-4 1-7 2-11 4-16 7-19 11-20 15-21 18-22
19-22 20-22 20-21 19-21 17-20 13-19 6-17 0-14
''')
block('W',30,'''
1,14-15,26-29:7 1,13-15,26-29:3 0-1,13-15,26-29:2 0-1,13-15,25-29
0-1,13-15,25-28:3 0-1,13-15,25-28 1-2,13-15,25-28
1-3,12-16,25-28 2-5,12-16,24-27 2-6,12-17,24-27 3-7,11-12,16-19,23-26 4-11,17-25 6-9,19-23
''')
block('K',23,'''
0-1,18-22 0-1,17-21 0-1,16-20 0-1,15-19 0-1,14-17 0-1,13-15 0-1,12-14 0-2,11-13
0-2,10-11 0-3,8-10 0-3,6-8 0-7 0-11 0-2,7-13 0-1,10-15 1,12-16
1,14-17 1,15-18 1,16-19 1,17-19 1,18-20 1,19-21 0-1,20-21 0-1,21-22
''')
block('P',23,'''
0-1,6-15 0-1,6-18 0-19 0-1,14-20 0-1,17-21 0-1,18-22 0-1,18-22 0,19-22
0,19-22 0,19-21 0,18-20 0,16-19 0,13-17 0-15 0-1,5-10 0-1:9
''')

# The 12-pixel and eight-pixel cuts have a single common baseline.
# Hex rows are left-to-right, with the first column in the high bit.
medium={}
small={}
def rows(bank,key,w,s):
    a=[int(r,16) for r in s.split()]
    assert len(a)==(12 if bank is medium else 8) and max(a)<1<<w,(key,w,s)
    bank[key]=(w,[int(format(r,'0%db'%w)[::-1],2) for r in a])
def m(key,w,s):rows(medium,key,w,s)
def b(key,w,s):rows(small,key,w,s)
m('A',12,'0f0 33c 20e 406 403 803 81f fff 803 803 803 803')
m('B',11,'7f0 61c 406 406 40c 7f8 60e 403 403 403 40e 7f8')
m('C',11,'07f 1fc 380 300 600 600 600 600 300 380 0c0 07f')
m('D',12,'9f0 ffc 00e 806 803 803 803 802 806 804 818 7e0')
m('E',12,'0fc 3fe 700 600 c00 fc0 fff c00 600 700 380 0ff')
m('F',11,'1ff 3f0 600 600 600 7e0 7ff 400 400 400 400 400')
m('G',12,'0fe 380 700 600 c00 c00 c3f c03 603 703 387 0fc')
m('H',12,'803 803 803 803 803 c1f fff 803 803 803 803 803')
m('I',2,'3 3 3 3 3 3 3 1 1 1 1 1')
m('J',9,'003 003 003 003 003 003 003 003 102 186 0ce 078')
m('K',11,'406 40c 418 430 460 7c0 7f0 41c 40c 406 403 401')
m('L',10,'300 300 300 300 300 300 300 300 180 1c0 0e0 03f')
m('M',14,'0e38 1b6c 21c6 2186 2183 2183 2183 2183 2183 2183 2183 2183')
m('N',12,'0f0 39c 206 403 c03 e03 c03 803 803 803 803 803')
m('O',12,'0f0 31c 606 403 c03 c03 c03 c03 602 604 38c 0f0')
m('P',11,'5f0 7fc 406 403 403 403 40e 7f8 400 400 400 400')
m('Q',12,'0f0 31c 606 403 c03 c03 c03 c03 622 614 39c 0f3')
m('R',11,'5f0 7fc 406 403 403 40e 7f8 438 41c 40e 406 401')
m('S',11,'0ff 3c0 700 600 700 3e0 0fc 00e 003 003 00e 7fc')
m('T',12,'fff 07f 060 060 060 060 060 060 020 020 020 020')
m('U',12,'803 803 803 803 803 803 803 406 406 60c 398 0f0')
m('V',12,'803 803 406 406 20c 20c 118 118 0b0 0b0 060 060')
m('W',14,'2183 2183 2183 2183 2183 2183 2183 2183 2183 13c6 1c6c 0e38')
m('X',12,'803 406 20c 118 0b0 060 0e0 190 308 604 c02 801')
m('Y',12,'803 803 403 406 20c 118 0f0 060 060 060 060 060')
m('Z',11,'7ff 00e 01c 038 070 0c0 180 300 600 400 600 7ff')
m(' ',6,'0 0 0 0 0 0 0 0 0 0 0 0')
m('*',9,'0 0 10 28 44 82 101 82 44 28 10 0')
b('A',7,'1c 26 43 43 7f 43 43 43')
b('B',7,'7c 46 46 7c 43 43 43 7e')
b('C',7,'1f 30 60 60 60 60 30 1f')
b('D',7,'7c 46 43 43 43 42 46 3c')
b('E',7,'1f 30 60 7f 60 60 30 1f')
b('F',7,'3f 60 60 7e 60 60 40 40')
b('G',7,'1f 30 60 60 67 63 33 1e')
b('H',7,'43 43 43 7f 43 43 43 43')
b('I',2,'3 3 3 3 1 1 1 1')
b('J',6,'03 03 03 03 03 23 36 1c')
b('K',7,'43 46 4c 78 4c 46 43 41')
b('L',6,'30 30 30 30 30 30 18 0f')
b('M',9,'0ee 1bb 113 113 113 113 113 113')
b('N',7,'1c 26 43 63 43 43 43 43')
b('O',8,'3c 46 c3 c3 c3 c3 62 3c')
b('P',7,'7e 43 43 46 7c 40 40 40')
b('Q',8,'3c 46 c3 c3 c3 cb 66 3d')
b('R',7,'7c 46 43 46 7c 4c 46 43')
b('S',7,'1f 30 60 38 0e 03 06 7c')
b('T',7,'7f 0c 0c 0c 0c 08 08 08')
b('U',7,'43 43 43 43 43 43 62 3c')
b('V',8,'83 83 46 46 2c 2c 18 18')
b('W',9,'113 113 113 113 113 113 19b 0ee')
b('X',7,'43 26 14 08 18 34 62 41')
b('Y',7,'43 43 26 14 08 08 08 08')
b('Z',7,'7f 06 0c 18 30 60 40 7f')
b('0',7,'1c 26 43 43 43 43 26 1c')
b('1',4,'3 7 b 3 3 3 3 3')
b('2',7,'7c 06 03 06 1c 30 60 7f')
b('3',7,'7c 06 03 1e 03 03 06 7c')
b('4',7,'06 0e 16 26 46 7f 06 06')
b('5',7,'7f 60 40 7c 06 03 06 7c')
b('6',7,'1e 30 60 7e 63 43 26 1c')
b('7',7,'7f 03 06 0c 18 30 30 20')
b('8',7,'1c 26 46 3c 63 43 26 1c')
b('9',7,'1c 26 43 43 3f 03 06 3c')
b('-',5,'0 0 0 1f 0 0 0 0')
b('/',5,'01 01 02 02 04 08 10 10')
b('.',2,'0 0 0 0 0 0 3 3')
b('*',7,'00 08 14 22 41 22 14 08')
b(' ',4,'0 0 0 0 0 0 0 0')
# Small labels have one-cell stems and open counters. Deliberately draw
# these separately to keep the letters legible at seven rows.
compact={}
def micro(c,w,rows):
    a=[int(r,16) for r in rows.split()]
    assert len(a)==7 and max(a)<1<<w
    compact[c]=(w,[int(format(r,'0%db'%w)[::-1],2) for r in a])
micro('A',6,'0c 12 21 21 3f 21 21')
micro('B',5,'1e 11 11 1e 11 11 1e')
micro('C',5,'07 08 10 10 10 08 07')
micro('D',6,'3c 22 21 21 21 22 3c')
micro('E',5,'07 08 10 1f 10 08 07')
micro('F',5,'0f 10 10 1e 10 10 10')
micro('G',6,'0f 10 20 27 21 11 0e')
micro('H',5,'11 11 11 1f 11 11 11')
micro('I',1,'1 1 1 1 1 1 1')
micro('J',4,'1 1 1 1 1 9 6')
micro('K',5,'11 12 14 18 14 12 11')
micro('L',5,'10 10 10 10 10 08 07')
micro('M',7,'36 49 49 49 49 49 49')
micro('N',6,'0c 12 21 21 21 21 21')
micro('O',6,'0c 12 21 21 21 12 0c')
micro('P',5,'1e 11 11 1e 10 10 10')
micro('Q',6,'0c 12 21 21 25 12 0d')
micro('R',5,'1e 11 11 1e 14 12 11')
micro('S',5,'0f 10 10 0e 01 01 1e')
micro('T',5,'1f 04 04 04 04 04 04')
micro('U',6,'21 21 21 21 21 12 0c')
micro('V',5,'11 11 11 0a 0a 04 04')
micro('W',7,'49 49 49 49 49 49 36')
micro('X',5,'11 11 0a 04 0a 11 11')
micro('Y',5,'11 11 0a 04 04 04 04')
micro('Z',5,'1f 01 02 04 08 10 1f')
micro('0',5,'0e 11 11 11 11 11 0e')
micro('1',3,'1 3 5 1 1 1 1')
micro('2',5,'1e 01 01 0e 10 10 1f')
micro('3',5,'1e 01 01 0e 01 01 1e')
micro('4',5,'02 06 0a 12 1f 02 02')
micro('5',5,'1f 10 10 1e 01 01 1e')
micro('6',5,'07 08 10 1e 11 11 0e')
micro('7',5,'1f 01 02 04 08 08 08')
micro('8',5,'0e 11 11 0e 11 11 0e')
micro('9',5,'0e 11 11 0f 01 02 1c')
micro('-',4,'0 0 0 f 0 0 0')
micro('/',4,'1 1 2 2 4 8 8')
micro('.',1,'0 0 0 0 0 0 1')
micro('*',5,'0 4 a 11 a 4 0')
micro(' ',3,'0 0 0 0 0 0 0')

def optical(data,h):
    # Area vote for the large cut when the handset has fewer columns.
    # A narrow diagonal needs only one third of a cell to carry through.
    w,a=data
    n=len(a)
    if n==h:return w,a
    dst=round(w*h/n)
    out=[]
    for y in range(h):
        mask=0
        for x in range(dst):
            votes=0
            for i in range(6):
                for j in range(6):
                    pos=int((x+(i+.5)/6)*w/dst)
                    k=int((y+(j+.5)/6)*n/h)
                    votes+=(a[k]>>pos)&1
            if votes>=12:mask|=1<<x
        out.append(mask)
    return dst,out

def hairline(a):
    # Topology-preserving thinning gives each piece of moving ink
    # a permanent centre. The counters stay open as strokes develop.
    s={(x,y) for y,r in enumerate(a) for x in range(r.bit_length()) if r>>x&1}
    while True:
        count=0
        for parity in (0,1):
            drop=[]
            for x,y in s:
                q=[(x+u,y+v) in s for u,v in ((0,-1),(1,-1),(1,0),(1,1),(0,1),(-1,1),(-1,0),(-1,-1))]
                if not 2<=sum(q)<=6:continue
                if sum(q[i] and not q[i-1] for i in range(8))!=1:continue
                t,r,b,l=q[::2]
                if (t and l and (r or b)) if parity else (r and b and (t or l)):continue
                drop.append((x,y))
            count+=len(drop)
            s.difference_update(drop)
        if not count:break
    # A 2x2 full stop has no thinner centre. Keep the mark intact.
    if not s:return a
    return [sum(1<<x for x,j in s if j==i) for i in range(len(a))]

def encode():
    rows=[]
    indexes=[]
    sizes=[7,8,12,14,16,18,20,22,24]
    for h in sizes:
        hdr=[]
        for c in alpha:
            if h==7:data=compact[c]
            elif h>=14 and c in masters:data=masters[c]
            elif h>=12 and c in medium:data=medium[c]
            else:data=small[c]
            w,cell=optical(data,h)
            hdr.append('{%d,%d}'%(len(rows),w))
            for full,core in zip(cell,hairline(cell)):
                assert full<1<<32
                rows.append('{0x%x,0x%x}'%(full,core))
        indexes.append('{'+','.join(hdr)+'}')
    Path('letters.h').write_text('// Generated by glyphs.py. Bit 0 is the leftmost pixel.\n'
        'typedef struct {unsigned short at;B width;} Glyph;\n'
        'typedef struct {U full,core;} Stroke;\n'
        'static const Glyph alphabet[][41]={\n'+',\n'.join(indexes)+'};\n'
        'static const Stroke inkRows[]={\n'+',\n'.join(rows)+'};\n')
if __name__=='__main__':encode()
