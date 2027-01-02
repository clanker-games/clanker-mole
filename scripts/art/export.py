"""Writes the game's art from these scripts: assets/*.mesh, palette.txt, surfaces.txt and src/art.rs, which says what goes together and where the lamps hang.
python3 scripts/art/export.py    (needs numpy and pillow; about a minute)"""
import os,sys,collections
HERE=os.path.dirname(os.path.abspath(__file__));sys.path.insert(0,HERE);ROOT=os.path.join(HERE,'..','..')
import numpy as np
import city,den,folk,props,nine,street as at_street
from kit import Scene
U=32.0   # units of the scene a meter
CELL=9.0
KEYS='abcdefghijklmnopqrstuvwxyzABCDEF'
# ---- colors: 32 keys, and a nudge of hue and lightness from the nearest does the rest
def hsl(c):
    c=np.asarray(c,float)/255;r,g,b=c[...,0],c[...,1],c[...,2];mx=c.max(-1);mn=c.min(-1);l=(mx+mn)/2;d=mx-mn;D=np.where(d==0,1,d)
    h=np.where(mx==r,((g-b)/D)%6,np.where(mx==g,(b-r)/D+2,(r-g)/D+4))*60;s=np.where(d==0,0,d/np.maximum(1e-9,1-np.abs(2*l-1)));return np.where(d==0,0,h),s,l
def rgb(h,s,l):
    c=(1-np.abs(2*l-1))*np.minimum(s,1);p=(h%360)/60;x=c*(1-np.abs(p%2-1));m=l-c/2;i=p.astype(int)
    z=np.zeros_like(c);T=[(c,x,z),(x,c,z),(z,c,x),(z,x,c),(x,z,c),(c,z,x)];o=np.zeros(c.shape+(3,))
    for k,t in enumerate(T):
        for j in range(3): o[...,j]=np.where(i==k,t[j],o[...,j])
    return np.round((o+m[...,None])*255).clip(0,255)
def match(cols,keys):
    """For each color and key, the nudge that comes nearest, and by how far it misses."""
    h,s,l=hsl(cols);H,S,L=hsl(keys);dh=np.round((h[:,None]-H[None]+180)%360-180);dl=np.round((l[:,None]-L[None])*100)
    dh=np.where((s[:,None]<.02)|(S[None]<.02),0,dh);got=rgb(H[None]+dh,np.broadcast_to(S[None],dh.shape),np.clip(L[None]+dl/100,0,1));miss=np.abs(got-np.asarray(cols,float)[:,None]).max(-1)
    return dh.astype(int),dl.astype(int),miss
def palette(cols,weight):
    """32 of the colors that leave the rest the least to miss."""
    q,inv=np.unique((cols//3).astype(int),axis=0,return_inverse=True);w=np.bincount(inv.ravel(),weight);rep=np.array([cols[np.flatnonzero(inv.ravel()==k)[0]] for k in range(len(q))]) if len(q)<4000 else q*3+1
    top=np.argsort(-w)[:900];rep=rep[top].astype(float);w=np.sqrt(w[top]);dh,dl,miss=match(rep,rep);cost=(miss**1.5+.12*np.abs(dl))*w[:,None]
    pick=[];best=np.full(len(rep),1e18)
    for _ in range(32): k=int(np.argmin(np.minimum(best[:,None],cost).sum(0)));pick.append(k);best=np.minimum(best,cost[:,k])
    for _ in range(3): # change one for a better one while that helps
        for i in range(32):
            rest=np.min(cost[:,[p for j,p in enumerate(pick) if j!=i]],1);pick[i]=int(np.argmin(np.minimum(rest[:,None],cost).sum(0)))
    return np.unique(rep[pick].astype(int),axis=0)
def kept():
    """The palette as it is in the assets."""
    w=[l.split() for l in open(os.path.join(ROOT,'assets','palette.txt'))];return np.array([[int(l[2][i:i+2],16) for i in (1,3,5)] for l in w if len(l)==3 and l[2][0]=='#'])
# ---- the pieces
def cut(ts,most=12.):
    """No triangle longer than a solid can be: a long one in halves."""
    todo=[tuple(map(float,t)) for t in ts];out=[]
    while todo:
        t=todo.pop();P=[np.array(t[i:i+3]) for i in (0,3,6)];L=[np.linalg.norm(P[(i+1)%3]-P[i]) for i in range(3)];k=int(np.argmax(L))
        if L[k]<=most: out.append(t);continue
        a,b,c=P[k],P[(k+1)%3],P[(k+2)%3];m=(a+b)/2;todo+=[(*a,*m,*c,*t[9:]),(*m,*b,*c,*t[9:])]
    return out[::-1]
class Out:
    def __init__(s): s.groups=[];s.surf={}
    def surface(s,t):
        kind,a,b,c,up,down=t;u=lambda v:max(1,round(v*U));st=lambda v:0 if abs(v)<.45 else int(np.sign(v))
        if kind==1: line=f'noise {u(a)}  steps {st(down)} 0 0 {st(up)}' if st(up) or st(down) else None
        elif kind==4: line=f'streaks {u(a)} {u(b)} 0  steps {st(down)} 0 0'
        else: line=f"{'grid' if kind==2 else 'planks'} {max(2,round(a*U))} {min(256,round(b*U))} {max(1,round(c*U))}  steps 0 {st(down)}"
        if line is None: return ''
        return s.surf.setdefault(line,f'wall_{len(s.surf)}')
    def add(s,file,name,sc,cells=False):
        """A scene cut into solids: by its surface and its cover, and a big one by where it stands."""
        T=np.array(cut(sc.t) if cells else sc.t,float);names=['']+[s.surface(t) for t in sc.surf];by=collections.OrderedDict()
        for t in T:
            c=(t[0]+t[3]+t[6])/3,(t[1]+t[4]+t[7])/3;cell=(int(c[0]//CELL),int(c[1]//CELL),int((t[2]+t[5]+t[8])/3//24)) if cells else (0,0,0);under=cells and min(t[2],t[5],t[8])<-.02
            by.setdefault((under,cell,names[int(t[13])] if t[15]==0 else '',round(t[15],2)),[]).append(t)
        s.groups.append((file,name,by,cells))
def run():
    # The street and the den twice: as they were, and with Number 9 open and a real way up. What both have is written once, and what each has alone in groups of its own.
    at_street.NINE=True;open_street=city.build();at_street.NINE=False;street=city.build();room=den.build();open_den=den.build(nine=True);print('street',len(street.t))
    o=Out();both,only,added=apart(street,open_street);print('the same of it',len(both.t),'only as it was',len(only.t),'only with the house',len(added.t))
    dboth,donly,dadded=apart(room,open_den);rooms={n:getattr(nine,n)() for n in ('hall','room','cellar','hole','shaft')}
    o.add('street','street',both,True);o.add('street','street_shut',only,True);o.add('den','den',dboth);o.add('den','den_shut',donly)
    for k in range(14): o.add('tunnel',f'bore_{k}',den.tunnel(k))
    for k in range(15): o.add('tunnel',f'face_{k}',den.face(k))
    for n,f in props.PROPS.items(): o.add('props',n,props.scene(f))
    for n,p in folk.FOLK.items():
        for k,sc in p.items(): o.add('folk',f'{n}_{k}',sc)
    old=len(o.groups);o.add('house','street_open',added,True);o.add('house','den_open',dadded)
    for n,sc in rooms.items(): o.add('house',n,sc)
    for n,f in nine.PROPS.items(): o.add('house',n,props.scene(f))
    lodger=read_lodger();cols=[];w=[]
    for _,_,by,_ in o.groups[:old]: # the palette stays as it is, so nothing that was there changes its color: `export.py palette` works out a new one
        for ts in by.values(): a=np.array(ts);cols.append(a[:,9:12]);w.append(np.full(len(a),1.0))
    cols.append(np.array([c for _,_,fs in lodger for *_,c,_ in fs],float));w.append(np.full(len(cols[-1]),12.0))
    allc=np.concatenate(cols).round().clip(0,255);keys=palette(allc,np.concatenate(w)) if 'palette' in sys.argv else kept();print('keys',len(keys))
    allc=np.concatenate([allc]+[np.array(ts)[:,9:12] for _,_,by,_ in o.groups[old:] for ts in by.values()]).round().clip(0,255)
    uniq,inv=np.unique(allc,axis=0,return_inverse=True);inv=inv.ravel();dh,dl,miss=match(uniq,keys);near=(miss+.05*np.abs(dl)).argmin(1);print('colors miss by at most',miss[np.arange(len(uniq)),near].max(),'of 255, by',round(miss[np.arange(len(uniq)),near][inv].mean(),2),'on average')
    paint={}
    for i,c in enumerate(uniq):
        k=near[i];a,b=dh[i,k],dl[i,k];paint[tuple(c)]=KEYS[k]+(f' nudge {a} {b}' if a or b else '')
    look=lambda c:paint[tuple(np.round(np.asarray(c,float)).clip(0,255))]
    A=lambda f:open(os.path.join(ROOT,'assets',f),'w',newline='\n')
    with A('palette.txt') as f:
        f.write("# Every color of the game's models, written by scripts/art/export.py: KEY NAME #rrggbb.\n# A triangle's nudge in the meshes does the shades between.\n");f.writelines(f'{KEYS[i]} paint_{i} #{int(c[0]):02x}{int(c[1]):02x}{int(c[2]):02x}\n' for i,c in enumerate(keys))
    files={};table=[]
    for file,name,by,cells in o.groups:
        f=files.setdefault(file,[f'# written by scripts/art/export.py: nobody edits it by hand. {U:g} units a meter, y to the south.']);pieces=[]
        for (under,cell,surf,cover),ts in by.items():
            org=np.array([(cell[0]+.5)*CELL,(cell[1]+.5)*CELL,cell[2]*24+12.]) if cells else np.zeros(3);at=(org[0]*U,-org[1]*U,org[2]*U);corners={};tris=[]
            def flush():
                nonlocal corners,tris
                if not tris: return
                n=f'{name}_{len(pieces)}';f.append(f'\nsolid {n}');f.extend(f'corner c{i} {x:g} {y:g} {z:g}' for (x,y,z),i in corners.items());f.extend(tris);pieces.append((n,at,surf,cover,under));corners,tris={},[]
            for t in ts:
                P=[]
                for i in (0,3,6): p=(t[i:i+3]-org)*U;P.append((round(p[0],2)+0.0,round(-p[1],2)+0.0,round(p[2],2)+0.0))
                if len(set(P))<3: continue
                e=np.cross(np.subtract(P[1],P[0]),np.subtract(P[2],P[0]))
                if np.abs(e).max()<1e-3: continue
                if len(corners)+sum(p not in corners for p in set(P))>256 or len(tris)>=512: flush()
                ids=[corners.setdefault(p,len(corners)) for p in P];tris.append(f"triangle c{ids[0]} c{ids[1]} c{ids[2]} {look(t[9:12])}"+(' shine' if t[12]>=.99 else ''))
            flush()
        table.append((name,pieces))
    f=files.setdefault('lodger',['# The Lodger, from the mole man folder, painted in the game\'s palette by scripts/art/export.py.'])
    for name,cs,fs in lodger:
        f.append(f'\nsolid {name}');f.extend(f'corner {n} {x*U/8:g} {y*U/8:g} {z*U/8:g}' for n,(x,y,z) in cs.items());f.extend(f'triangle {a} {b} {c} {look(col)}'+(' shine' if g else '') for a,b,c,col,g in fs)
    for n,l in files.items():
        with A(n+'.mesh') as f: f.write('\n'.join(l)+'\n')
        print(n,os.path.getsize(os.path.join(ROOT,'assets',n+'.mesh'))//1024,'KB')
    with A('surfaces.txt') as f: f.write('# The patterns of walls and floors, written by scripts/art/export.py.\n');f.writelines(f'surface {n}  {l}\n' for l,n in o.surf.items())
    with open(os.path.join(ROOT,'src','art.rs'),'w',newline='\n') as f:
        f.write('//! What goes together of the meshes, and where the lamps hang: written by\n//! `scripts/art/export.py`, and nobody edits it by hand.\n\nuse crate::draw::{Bulb, Piece};\nuse crate::place::Ground;\n')
        P=lambda p:f'    Piece {{ name: "{p[0]}", at: [{p[1][0]:.1f}, {p[1][1]:.1f}, {p[1][2]:.1f}], surface: "{p[2]}", cover: {p[3]:.2f}, under: {str(bool(p[4])).lower()} }},\n'
        whole=('street','street_shut','den','den_shut','street_open','den_open',*rooms)
        for n,ps in table:
            if n in whole: f.write(f'\npub const {n.upper()}: &[Piece] = &[\n'+''.join(map(P,ps))+'];\n')
        f.write('\n/// The pieces of a thing that moves or comes and goes, by its name, in the order of their names.\npub const GROUPS: &[(&str, &[Piece])] = &[\n'+''.join(f'    ("{n}", &[\n'+''.join('    '+P(p) for p in ps)+'    ]),\n' for n,ps in sorted(table) if n not in whole)+'];\n')
        for n,sc in (('STREET',street),('DEN',room),('STREET_OPEN',open_street),('DEN_OPEN',open_den),*((k.upper(),v) for k,v in rooms.items())):
            f.write(f'\npub const {n}_LAMPS: &[Bulb] = &[\n')
            for l in sc.lamps: x,y,z,r,a,b,c,k,wx,wy,wz,i,e=l;f.write(f'    Bulb {{ at: [{x*U:.1f}, {-y*U:.1f}, {z*U:.1f}], reach: {r*U:.1f}, color: [{int(a)}, {int(b)}, {int(c)}], strength: {k:.2f}, way: [{wx:.3f}, {-wy:.3f}, {wz:.3f}], inner: {i:.2f}, outer: {e:.2f} }},\n')
            f.write('];\n')
        f.write(grids('STREET',street,-20,-11,20,33,(0,0)).replace('/// STREET','/// Where one can stand in the street: see `Ground`.'));f.write(grids('DEN',room,-4.4,0,4.4,6.8,(0,2)).replace('/// DEN','/// And in his den.'))
    plan()
    print('solids',sum(len(p) for _,p in table),'of the street',len(table[0][1]))
def apart(a,b):
    """Two builds of one place: what both have, what only the first has and what only the second has."""
    def of(ts,sc): s=Scene();s.t=ts;s.surf=sc.surf;return s
    A,B=set(a.t),set(b.t);assert a.surf==b.surf
    return of([t for t in a.t if t in B],a),of([t for t in a.t if t not in B],a),of([t for t in b.t if t not in A],b)
def plan():
    """The floors, the air and what stands in it, as src/house/plan.rs: y to the south there."""
    v=lambda x:f'{round(x,3)+0.0:.3f}'.rstrip('0')+('0' if f'{round(x,3)+0.0:.3f}'.rstrip('0')[-1]=='.' else '');box=lambda x0,y0,x1,y1:f'west: {v(x0)}, north: {v(-y1)}, east: {v(x1)}, south: {v(-y0)}'
    os.makedirs(os.path.join(ROOT,'src','house'),exist_ok=True)
    with open(os.path.join(ROOT,'src','house','plan.rs'),'w',newline='\n') as f:
        f.write('//! The floors of Number 9, the air in it and what stands there, in meters, y to the south: written\n//! by `scripts/art/export.py` from `nine.py`, which draws them, and nobody edits it by hand.\n\nuse super::ground::{Air, Block, Floor, Room, Slab};\n\n')
        f.write('pub const FLOORS: &[Floor] = &[\n'+''.join(f'    Floor {{ room: Room::{n.capitalize()}, {box(a,b,c,d)}, at_south: {v(z0)}, at_north: {v(z1)}, stairs: {k} }},\n' for n,a,b,c,d,z0,z1,k in nine.FLOORS)+'];\n\n')
        f.write('pub const AIRS: &[Air] = &[\n'+''.join(f'    Air {{ {box(a,b,d,e)}, low: {v(c)}, high: {v(g)} }},\n' for a,b,c,d,e,g in nine.AIRS)+'];\n\n')
        f.write('pub const SLABS: &[Slab] = &[\n'+''.join(f'    Slab {{ {box(a,b,c,d)}, at_south: {v(z0)}, at_north: {v(z1)}, thick: {v(k)} }},\n' for a,b,c,d,z0,z1,k in nine.SLABS)+'];\n\n')
        f.write('pub const BLOCKS: &[Block] = &[\n'+''.join(f'    Block {{ {box(a,b,c,d)}, low: {v(z0)}, high: {v(z1)}, tall: {str(bool(t)).lower()} }},\n' for a,b,c,d,z0,z1,t in nine.BLOCKS)+'];\n\n')
        f.write(f'/// The middle of the hatch, where he hangs on the ladder under it, and the den\'s own 0 and floor.\npub const HATCH: [f32; 2] = [{v(nine.HX0)}, {v(-nine.HY0)}];\npub const DEN_AT: [f32; 3] = [{v(nine.TX)}, {v(-nine.DN)}, {v(nine.DE)}];\n')
        f.write(f'/// The arch of the hole to the den: its south end, its north end, and half as wide at each.\npub const HOLE: [f32; 4] = [{v(-nine.ARCH[0])}, {v(-nine.ARCH[1])}, {v(nine.ARCH[2])}, {v(nine.ARCH[3])}];\n/// Each door: its hinge, how wide it is, the height of its floor.\npub const FRONT_DOOR: [f32; 4] = [{v(nine.HX-.05)}, {v(-nine.D0)}, {v(nine.D1-nine.D0)}, {v(nine.G)}];\npub const EDDAS_DOOR: [f32; 4] = [{v((nine.X1+nine.R0)/2)}, {v(-nine.E0D)}, {v(nine.E1D-nine.E0D)}, {v(nine.UP)}];\n')
def grids(name,sc,x0,n0,x1,n1,start,cell=.2):
    """Where a man can stand and where the eye can be, a letter a cell of `cell` meters from the north west: `.` for both, `o` the eye alone, `x` the man alone, `#` neither."""
    T=np.array([t[:9] for t in sc.t if t[15]<.25 or t[15]>.4],float).reshape(-1,3,3);w,h=round((x1-x0)/cell),round((n1-n0)/cell)
    def solid(lo,hi,grow):
        g=np.zeros((h,w),bool);t=T[(T[:,:,2].max(1)>lo)&(T[:,:,2].min(1)<hi)&(T[:,:,0].max(1)>x0-1)&(T[:,:,0].min(1)<x1+1)&(T[:,:,1].max(1)>n0-1)&(T[:,:,1].min(1)<n1+1)]
        for a,b,c in t:
            n=min(400,int(max(np.linalg.norm(b-a),np.linalg.norm(c-a),np.linalg.norm(c-b))/.09)+1);u,v=np.meshgrid(np.arange(n+1)/n,np.arange(n+1)/n);k=u+v<=1.0001;P=a+u[k][:,None]*(b-a)+v[k][:,None]*(c-a);P=P[(P[:,2]>lo)&(P[:,2]<hi)]
            i=((P[:,0]-x0)/cell).astype(int);j=((n1-P[:,1])/cell).astype(int);k=(i>=0)&(i<w)&(j>=0)&(j<h)&(P[:,0]>=x0)&(P[:,1]<=n1);g[j[k],i[k]]=True
        r=int(np.ceil(grow/cell));o=g.copy()
        for dj in range(-r,r+1):
            for di in range(-r,r+1):
                if (di*di+dj*dj)*cell*cell<=grow*grow+1e-9: q=np.zeros_like(g);q[max(0,dj):h+min(0,dj),max(0,di):w+min(0,di)]=g[max(0,-dj):h+min(0,-dj),max(0,-di):w+min(0,-di)];o|=q
        return o
    def reached(g,x,n):
        seen=np.zeros_like(g);todo=[(int((n1-n)/cell),int((x-x0)/cell))]
        while todo:
            j,i=todo.pop()
            if 0<=j<h and 0<=i<w and not g[j,i] and not seen[j,i]: seen[j,i]=True;todo+=[(j+1,i),(j-1,i),(j,i+1),(j,i-1)]
        return seen
    man=reached(solid(.32,1.7,.3),*start);eye=reached(solid(1.25,2.1,.2),*start);print(name,'ground',man.sum()*cell*cell,'square meters')
    rows=[''.join('.' if m and e else 'x' if m else 'o' if e else '#' for m,e in zip(a,b)) for a,b in zip(man,eye)]
    return f'\n/// {name}\npub const {name}_GROUND: Ground = Ground {{\n    west: {x0:.1f},\n    north: {-n1:.1f},\n    cell: {cell},\n    rows: &[\n'+''.join(f'        "{r}",\n' for r in rows)+'    ],\n};\n'
def read_lodger():
    """The Lodger's mesh and its own palette, each triangle with the color it had."""
    pal={}
    for l in open(os.path.join(HERE,'lodger_palette.txt')):
        w=l.split()
        if len(w)==3 and w[2][0]=='#': pal[w[0]]=[int(w[2][i:i+2],16) for i in (1,3,5)]
    out=[]
    for l in [*open(os.path.join(HERE,'lodger.mesh')),*open(os.path.join(HERE,'lodger_parts.mesh'))]:
        w=l.split()
        if not w or w[0]=='#': continue
        if w[0]=='solid': out.append((w[1],{},[]))
        elif w[0]=='corner': out[-1][1][w[1]]=tuple(map(float,w[2:5]))
        elif w[0]=='triangle':
            c=np.array([pal[w[4]]],float)
            if 'nudge' in w: i=w.index('nudge');h,s,L=hsl(c);c=rgb(h+int(w[i+1]),s,np.clip(L+int(w[i+2])/100,0,1))
            # The game's lamps are stronger than those he was painted under.
            n=out[-1][0];k=np.array([1,1,1]) if 'shine' in w else np.array([.86,.84,.84]) if any(q in n for q in ('head','hand','gauge')) or n.startswith('part_') and not any(q in n for q in ('tail','empty')) else np.array([.6,.64,.68])
            out[-1][2].append((w[1],w[2],w[3],np.round(c[0]*k),'shine' in w))
    return out
if __name__=='__main__': run()
