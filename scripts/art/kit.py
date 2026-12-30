"""Building kit for the city look test: everything is flat colored triangles, meters, z up, y north."""
import numpy as np, math, random, subprocess, os
from PIL import Image
DRAW=os.environ.get('DRAW','/home/user/city/draw')
TMP=os.environ.get('CITY_TMP','/home/user/city')
class M:
    """A paint: color, how much it shines, which surface pattern."""
    def __init__(s,r,g,b,shine=0,surf=0,cover=0,flag=0): s.c=(r,g,b);s.shine=shine;s.surf=surf;s.cover=cover;s.flag=flag
    def k(s,f): return M(*[max(0,min(255,v*f)) for v in s.c],s.shine,s.surf,s.cover,s.flag)
    def w(s,**k): n=M(*s.c,s.shine,s.surf,s.cover,s.flag);n.__dict__.update(k);return n
def rotz(a): c,s=math.cos(a),math.sin(a);return np.array([[c,-s,0,0],[s,c,0,0],[0,0,1,0],[0,0,0,1.]])
def rotx(a): c,s=math.cos(a),math.sin(a);return np.array([[1,0,0,0],[0,c,-s,0],[0,s,c,0],[0,0,0,1.]])
def roty(a): c,s=math.cos(a),math.sin(a);return np.array([[c,0,s,0],[0,1,0,0],[-s,0,c,0],[0,0,0,1.]])
def mv(x,y,z=0): m=np.eye(4);m[:3,3]=(x,y,z);return m
FONT={'A':"01110 10001 10001 11111 10001 10001 10001",'B':"11110 10001 10001 11110 10001 10001 11110",'C':"01111 10000 10000 10000 10000 10000 01111",'D':"11110 10001 10001 10001 10001 10001 11110",'E':"11111 10000 10000 11110 10000 10000 11111",'G':"01111 10000 10000 10011 10001 10001 01111",'H':"10001 10001 10001 11111 10001 10001 10001",'I':"111 010 010 010 010 010 111",'K':"10001 10010 10100 11000 10100 10010 10001",'L':"10000 10000 10000 10000 10000 10000 11111",'M':"10001 11011 10101 10101 10001 10001 10001",'N':"10001 11001 10101 10101 10011 10001 10001",'O':"01110 10001 10001 10001 10001 10001 01110",'P':"11110 10001 10001 11110 10000 10000 10000",'R':"11110 10001 10001 11110 10100 10010 10001",'S':"01111 10000 10000 01110 00001 00001 11110",'T':"11111 00100 00100 00100 00100 00100 00100",'U':"10001 10001 10001 10001 10001 10001 01110",'V':"10001 10001 10001 10001 10001 01010 00100",'W':"10001 10001 10001 10101 10101 11011 10001",'X':"10001 10001 01010 00100 01010 10001 10001",'Y':"10001 10001 01010 00100 00100 00100 00100",'6':"01110 10000 10000 11110 10001 10001 01110",' ':"00 00 00 00 00 00 00"}
class Scene:
    def __init__(s): s.t=[];s.ink=[];s.lamps=[];s.p={};s.surf=[];s.m=np.eye(4);s.inkon=None
    # transforms
    def at(s,m):
        class C:
            def __enter__(c): c.o=s.m;s.m=s.m@m
            def __exit__(c,*a): s.m=c.o
        return C()
    def P(s,p): q=s.m@np.array([p[0],p[1],p[2],1.]);return q[:3]
    def tri(s,a,b,c,m): s.t.append((*s.P(a),*s.P(b),*s.P(c),*m.c,m.shine,m.surf,m.flag,m.cover))
    def quad(s,a,b,c,d,m): s.tri(a,b,c,m);s.tri(a,c,d,m)
    def line(s,a,b,w,col=None):
        col=col or s.inkon[0];s.ink.append((*s.P(a),*s.P(b),*col,w))
    def hexa(s,p,m,ink=True):
        # p: 4 bottom corners counterclockwise, 4 top; faces wound outward
        for f in ((3,2,1,0),(4,5,6,7),(0,1,5,4),(1,2,6,5),(2,3,7,6),(3,0,4,7)): s.quad(*[p[i] for i in f],m)
        if s.inkon and ink and m.cover==0 and m.shine<1:
            for a,b in ((0,1),(1,2),(2,3),(3,0),(4,5),(5,6),(6,7),(7,4),(0,4),(1,5),(2,6),(3,7)): s.line(p[a],p[b],s.inkon[1])
    def box(s,x0,y0,z0,x1,y1,z1,m,ink=True):
        if x1<x0:x0,x1=x1,x0
        if y1<y0:y0,y1=y1,y0
        s.hexa([(x0,y0,z0),(x1,y0,z0),(x1,y1,z0),(x0,y1,z0),(x0,y0,z1),(x1,y0,z1),(x1,y1,z1),(x0,y1,z1)],m,ink)
    def taper(s,x0,y0,z0,x1,y1,z1,d,m,ink=True):
        s.hexa([(x0,y0,z0),(x1,y0,z0),(x1,y1,z0),(x0,y1,z0),(x0+d,y0+d,z1),(x1-d,y0+d,z1),(x1-d,y1-d,z1),(x0+d,y1-d,z1)],m,ink)
    def cyl(s,x,y,z0,z1,r,m,r2=None,n=8,caps=True,ink=True):
        r2=r if r2 is None else r2
        A=[(x+r*math.cos(2*math.pi*i/n),y+r*math.sin(2*math.pi*i/n),z0) for i in range(n)]
        B=[(x+r2*math.cos(2*math.pi*i/n),y+r2*math.sin(2*math.pi*i/n),z1) for i in range(n)]
        for i in range(n):
            j=(i+1)%n
            if r2<1e-6: s.tri(A[i],A[j],B[0],m)
            else: s.quad(A[i],A[j],B[j],B[i],m)
            if s.inkon and ink and m.cover==0 and r>.12 and m.shine<1: s.line(A[i],A[j],s.inkon[1]*.6);s.line(B[i],B[j],s.inkon[1]*.6)
            if caps:
                s.tri((x,y,z0),A[j],A[i],m)
                if r2>1e-6: s.tri((x,y,z1),B[i],B[j],m)
    def tube(s,a,b,r,m,n=5,ink=False):
        a=np.array(a,float);b=np.array(b,float);d=b-a;L=np.linalg.norm(d)
        if L<1e-6:return
        z=d/L;h=np.array([0,0,1.]) if abs(z[2])<.9 else np.array([1.,0,0]);x=np.cross(h,z);x/=np.linalg.norm(x);y=np.cross(z,x)
        T=np.eye(4);T[:3,0]=x;T[:3,1]=y;T[:3,2]=z;T[:3,3]=a
        with s.at(T): s.cyl(0,0,0,L,r,m,n=n,ink=ink)
    def cable(s,a,b,sag,r,m,k=8):
        a=np.array(a,float);b=np.array(b,float);pr=a
        for i in range(1,k+1):
            t=i/k;p=a+(b-a)*t;p[2]-=sag*4*t*(1-t);s.tube(pr,p,r,m,n=3);pr=p
    def ball(s,x,y,z,r,m,n=8,k=5,sz=1):
        def q(i,j): a=2*math.pi*i/n;b=math.pi*j/k;return (x+r*math.sin(b)*math.cos(a),y+r*math.sin(b)*math.sin(a),z-r*sz*math.cos(b))
        for j in range(k):
            for i in range(n):
                a,b,c,d=q(i,j),q(i+1,j),q(i+1,j+1),q(i,j+1)
                if j>0: s.tri(a,b,c,m)
                if j<k-1 or True: s.tri(a,c,d,m)
    def word(s,t,x,z,px,m,y=0,dep=.05,vert=False,back=None):
        """Letters as blocks, on a wall in the local frame (x along, outward -y)."""
        cx,cz=x,z
        for ch in t:
            g=FONT[ch].split();w=len(g[0])
            for j,row in enumerate(g):
                i=0
                while i<w:
                    if row[i]=='1':
                        k=i
                        while k<w and row[k]=='1':k+=1
                        s.box(cx+i*px,y-dep,cz-(j+1)*px,cx+k*px,y,cz-j*px,m,ink=False);i=k
                    else:i+=1
            if vert: cz-=8.5*px
            else: cx+=(w+1)*px
    def wordw(s,t,px): return (sum(len(FONT[c].split()[0])+1 for c in t)-1)*px
    def lamp(s,p,reach,col,k,way=(0,0,0),inn=0,out=0):
        assert k<=4.0001,k
        q=s.P(p);w=s.m[:3,:3]@np.array(way,float);n=np.linalg.norm(w);w=w/n if n else w
        s.lamps.append((*q,reach,*col,k,*w,inn,out))
    def surface(s,*a): s.surf.append(a);return len(s.surf)
    # output
    def write(s,name):
        np.array(s.t,np.float32).tofile(f'{TMP}/{name}.tri');np.array(s.ink,np.float32).tofile(f'{TMP}/{name}.ink')
    def draw(s,name,shot,cam,size=(640,360),ss=2,**over):
        p=dict(s.p);p.update(over);p['camera']=cam;p['size']=(*size,ss)
        with open(f'{TMP}/{name}.{shot}.txt','w') as f:
            for k,v in p.items():
                if v is not None: f.write(k+' '+' '.join(map(str,v))+'\n')
            for l in s.lamps:f.write('lamp '+' '.join(map(str,l))+'\n')
            for q in s.surf:f.write('surf '+' '.join(map(str,q))+'\n')
        o=f'{TMP}/{name}.{shot}.ppm'
        r=subprocess.run([DRAW,f'{TMP}/{name}',f'{TMP}/{name}.{shot}.txt',o],capture_output=True,text=True)
        print(name,shot,r.stderr.strip() or r.returncode);return Image.open(o).convert('RGB')
def big(im,k=3): return im.resize((im.width*k,im.height*k),Image.NEAREST)

# ---------------------------------------------------------------- parts used by all three
def person(s,x,y,yaw,coat,trouser,skin,hat=None,z=0,h=1.0):
    """A plain figure for size only, not a design of anyone."""
    with s.at(mv(x,y,z)@rotz(yaw)):
        for sx,fy in ((-.11,.12),(.11,-.12)):
            s.hexa([(sx-.09,fy-.1,0.08),(sx+.09,fy-.1,.08),(sx+.09,fy+.1,.08),(sx-.09,fy+.1,.08),(sx-.1,-.11,.86),(sx+.1,-.11,.86),(sx+.1,.11,.86),(sx-.1,.11,.86)],trouser)
            s.box(sx-.09,fy-.14,0,sx+.09,fy+.2,.1,trouser.k(.5))
        s.hexa([(-.3,-.2,.5),(.3,-.2,.5),(.3,.2,.5),(-.3,.2,.5),(-.21,-.14,1.02),(.21,-.14,1.02),(.21,.14,1.02),(-.21,.14,1.02)],coat)
        s.hexa([(-.21,-.14,1.02),(.21,-.14,1.02),(.21,.14,1.02),(-.21,.14,1.02),(-.27,-.13,1.46),(.27,-.13,1.46),(.27,.13,1.46),(-.27,.13,1.46)],coat)
        for sx in (-1,1):
            s.hexa([(sx*.33-.06,.0,.78),(sx*.33+.06,.0,.78),(sx*.33+.06,.13,.78),(sx*.33-.06,.13,.78),(sx*.3-.07,-.08,1.44),(sx*.3+.07,-.08,1.44),(sx*.3+.07,.08,1.44),(sx*.3-.07,.08,1.44)],coat.k(.85))
            s.box(sx*.33-.05,.02,.68,sx*.33+.05,.12,.8,skin)
        s.box(-.1,-.11,1.46,.1,.13,1.76,skin)
        if hat: s.cyl(0,.01,1.7,1.73,.22,hat,ink=False);s.cyl(0,.01,1.73,1.88,.14,hat,.12)
def camera_box(s,m,dark,red,glass,yaw=0,pitch=-.35,k=1.0):
    """An early security camera: a big riveted case with a hood, one lens and a red lamp. Local: wall at y=0, looks -y."""
    s.box(-.06*k,-.1,-.3,.06*k,0,.3,dark);s.tube((0,-.05,-.1),(0,-.7*k,.0),.045*k,dark);s.tube((0,-.05,-.28),(0,-.6*k,-.02),.03*k,dark)
    with s.at(mv(0,-.75*k,.02)@rotz(yaw)@rotx(-pitch)):
        s.box(-.2*k,-.5*k,0,.2*k,.45*k,.38*k,m);s.box(-.24*k,-.68*k,.38*k,.24*k,.3*k,.42*k,m.k(.8))
        s.box(-.15*k,.45*k,.06*k,.15*k,.55*k,.32*k,dark)
        with s.at(mv(0,-.5*k,.18*k)@rotx(math.pi/2)):
            s.cyl(0,0,0,.2*k,.13*k,dark,n=10);s.cyl(0,0,.2*k,.21*k,.1*k,glass,n=10,ink=False)
        s.box(.1*k,-.53*k,.28*k,.16*k,-.5*k,.34*k,red,ink=False)
