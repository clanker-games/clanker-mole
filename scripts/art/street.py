"""The one street corner all three looks share: same plan, same way down, same cameras to look from."""
from kit import *
SIDE={'S':lambda r:(mv(r[0],r[1]),r[2]-r[0]),'E':lambda r:(mv(r[2],r[1])@rotz(math.pi/2),r[3]-r[1]),
      'N':lambda r:(mv(r[2],r[3])@rotz(math.pi),r[2]-r[0]),'W':lambda r:(mv(r[0],r[3])@rotz(-math.pi/2),r[3]-r[1])}
def grow(r,o,sides): return (r[0]-(o if 'W' in sides else 0),r[1]-(o if 'S' in sides else 0),r[2]+(o if 'E' in sides else 0),r[3]+(o if 'N' in sides else 0))
def window(s,x,z,w,h,st,lit,rng,y=.24):
    """A sunk window: pane, bars, sill. lit is None or a shining paint."""
    g=lit if lit else st['glass']
    s.quad((x,y,z),(x+w,y,z),(x+w,y,z+h),(x,y,z+h),g.w(shine=g.shine))
    f=st['frame'];b=st.get('bar',.05)
    for i in range(1,st.get('nx',2)): s.box(x+w*i/st.get('nx',2)-b/2,y-.05,z,x+w*i/st.get('nx',2)+b/2,y,z+h,f,ink=False)
    for i in range(1,st.get('nz',2)): s.box(x,y-.05,z+h*i/st.get('nz',2)-b/2,x+w,y,z+h*i/st.get('nz',2)+b/2,f,ink=False)
    s.box(x,y-.06,z+h-.07,x+w,y,z+h,f,ink=False);s.box(x,y-.06,z,x+.06,y,z+h,f,ink=False);s.box(x+w-.06,y-.06,z,x+w,y,z+h,f,ink=False)
    if st.get('sill') is not None: s.box(x-.08,-.12,z-.12,x+w+.08,y,z,nosh(st['sill']),ink=st.get('sillink',False))
    if lit and rng.random()<.45: # a blind half down
        d=rng.choice([.3,.45,.6]);c=lit.k(.55);s.quad((x,y-.02,z+h*(1-d)),(x+w,y-.02,z+h*(1-d)),(x+w,y-.02,z+h),(x,y-.02,z+h),c)
def storey(s,L,z,h,bays,st,rng,lit=None):
    """One floor of a wall in piers and spandrels, so the windows are truly sunk."""
    n=max(1,int(round(L/bays)));bw=L/n;ww=bw*st['ww'];wh=h*st['wh'];zs=z+h*st['sillh'];m=st['wall'];D=.3
    s.box(0,0,z,L,D,zs,m,ink=False);s.box(0,0,zs+wh,L,D,z+h,m,ink=False)
    e=0
    for i in range(n):
        x=i*bw+(bw-ww)/2;s.box(e,0,zs,x,D,zs+wh,m,ink=False);e=x+ww
        l=lit(i) if lit else None
        window(s,x,zs,ww,wh,st,l,rng)
        if st.get('lintel') is not None: s.box(x-.12,-.05,zs+wh,x+ww+.12,.02,zs+wh+.2,nosh(st['lintel']),ink=False)
        if s.inkon:
            for a,b in (((x,0,zs),(x,0,zs+wh)),((x+ww,0,zs),(x+ww,0,zs+wh)),((x,0,zs+wh),(x+ww,0,zs+wh)),((x,0,zs),(x+ww,0,zs))): s.line(a,b,s.inkon[1]*.7)
    s.box(e,0,zs,L,D,zs+wh,m,ink=False)
def door(s,x,z,w,h,m,frame,step=None,y=0,light=None):
    s.box(x-.14,y-.1,z,x,y+.1,z+h+.14,frame);s.box(x+w,y-.1,z,x+w+.14,y+.1,z+h+.14,frame);s.box(x-.14,y-.1,z+h,x+w+.14,y+.1,z+h+.14,frame)
    s.box(x,y-.03,z,x+w,y+.06,z+h,m)
    for a,b in ((.12,.45),(.52,.9)): s.box(x+.14,y-.06,z+h*a,x+w-.14,y-.02,z+h*b,(light if light and a>.5 else m.k(.7)),ink=False)
    s.box(x+w-.16,y-.1,z+h*.47,x+w-.1,y-.02,z+h*.52,frame.k(1.6),ink=False)
    if step: s.box(x-.3,y-.45,z-.02,x+w+.3,y+.05,z+.13,step)
def shop(s,L,z,h,st,x0,x1,glow,dx=None,n=4):
    """A shop front let into a ground floor from x0 to x1."""
    m=st['shop'];s.box(0,0,z,x0,.3,z+h,st['wall'],ink=False);s.box(x1,0,z,L,.3,z+h,st['wall'],ink=False)
    s.box(x0,-.06,z,x1,.3,z+.65,m);s.box(x0,-.16,z+h-.85,x1,.3,z+h,m)
    s.quad((x0,.12,z+.65),(x1,.12,z+.65),(x1,.12,z+h-.85),(x0,.12,z+h-.85),glow)
    for i in range(n+1):
        x=x0+(x1-x0)*i/n;s.box(x-.05,-.04,z+.65,x+.05,.14,z+h-.85,m,ink=False)
    s.box(x0,-.03,z+h-1.35,x1,.14,z+h-1.28,m,ink=False)
def side(s,r,k): m,L=SIDE[k](r);return s.at(m),L
NINE=False # the street with Number 9 open and the hatch a hole, for the house: see nine.py
def hatch(s,x,y,iron,dark,glow,rim):
    """His way down: an iron coal hatch standing open, warm from below."""
    z=.15
    s.box(x-.75,y-.75,z,x-.6,y+.75,z+.2,rim);s.box(x+.6,y-.75,z,x+.75,y+.75,z+.2,rim);s.box(x-.6,y-.75,z,x+.6,y-.6,z+.2,rim);s.box(x-.6,y+.6,z,x+.6,y+.75,z+.2,rim)
    if not NINE: s.quad((x-.6,y-.6,z+.03),(x+.6,y-.6,z+.03),(x+.6,y+.6,z+.03),(x-.6,y+.6,z+.03),glow)
    for i in range(0 if NINE else 3): s.box(x-.25,y+.1+i*.16,z+.04,x+.25,y+.15+i*.16,z+.06,dark,ink=False)
    with s.at(mv(x-.68,y,z+.2)@roty(-.32)):
        s.box(-.06,-.68,0,.02,.68,1.3,iron)
        for q in (.25,.62,1.0): s.box(-.0,-.6,q,.07,.6,q+.09,iron.k(1.25),ink=False)
def mirror(s,y0,y1,x0=-30,x1=30,lamps=()):
    """What still water shows: everything again, upside down under the ground. The engine can do this today."""
    out=[]
    for t in s.t:
        zs=(t[2],t[5],t[8]);ys=(t[1],t[4],t[7]);xs=(t[0],t[3],t[6])
        if min(zs)<-.001 or max(zs)<.17 or t[14]>0 and False: continue
        if t[15]>0 or max(ys)<y0 or min(ys)>y1 or max(xs)<x0 or min(xs)>x1: continue
        if max(zs)>13 and t[12]<1: continue
        e1=[t[i+3]-t[i] for i in range(3)];e2=[t[i+6]-t[i] for i in range(3)];area=.5*math.hypot(e1[1]*e2[2]-e1[2]*e2[1],e1[2]*e2[0]-e1[0]*e2[2],e1[0]*e2[1]-e1[1]*e2[0])
        if t[12]<1 and area<(.05 if max(zs)<3.6 else .3): continue
        q=list(t)
        for i in (2,5,8): q[i]=-q[i]-.02
        q[14]=1;q[13]=0;out.append(tuple(q))
    s.t+=out
    for i in lamps:
        l=list(s.lamps[i]);l[2]=-l[2];s.lamps.append(tuple(l))
def noise(x,y,seed=1):
    def h(a,b):
        return random.Random((a*73856093)^(b*19349663)^seed*83492791).random()
    def v(x,y):
        a,b=math.floor(x),math.floor(y);u,w=x-a,y-b;u=u*u*(3-2*u);w=w*w*(3-2*w)
        return (h(a,b)*(1-u)+h(a+1,b)*u)*(1-w)+(h(a,b+1)*(1-u)+h(a+1,b+1)*u)*w
    return .7*v(x,y)+.3*v(x*2.3+9,y*2.3)
def holed(s,x0,y0,x1,y1,step,field,m,z=0,lip=None):
    """Ground with puddles cut out of it where field<0 (marching squares)."""
    nx=int(round((x1-x0)/step));ny=int(round((y1-y0)/step));F={}
    def f(i,j):
        if (i,j) not in F:F[i,j]=field(x0+(x1-x0)*i/nx,y0+(y1-y0)*j/ny)
        return F[i,j]
    for j in range(ny):
        run=None
        for i in range(nx+1):
            c=[f(i,j),f(i+1,j),f(i+1,j+1),f(i,j+1)] if i<nx else [-1]
            X=lambda a:x0+(x1-x0)*a/nx;Y=lambda b:y0+(y1-y0)*b/ny
            if min(c)>=0:
                if run is None: run=i
                continue
            if run is not None: s.quad((X(run),Y(j),z),(X(i),Y(j),z),(X(i),Y(j+1),z),(X(run),Y(j+1),z),m);run=None
            if max(c)<0:continue
            q=[(X(i),Y(j)),(X(i+1),Y(j)),(X(i+1),Y(j+1)),(X(i),Y(j+1))];o=[]
            for a in range(4):
                b=(a+1)%4
                if c[a]>=0:o.append(q[a])
                if (c[a]>=0)!=(c[b]>=0):
                    t=c[a]/(c[a]-c[b]);o.append((q[a][0]+(q[b][0]-q[a][0])*t,q[a][1]+(q[b][1]-q[a][1])*t))
            for a in range(2,len(o)): s.tri((*o[0],z),(*o[a-1],z),(*o[a],z),m)
def stones(s,x0,y0,x1,y1,field,m,band,seed=0,cw=.34,ch=.24,gap=.045):
    """Cobbles that still stand out of a puddle near its edge, on the road's own pattern, so it reads as shallow water."""
    q=random.Random(seed)
    for r in range(math.floor(y0/ch),math.ceil(y1/ch)):
        o=.5 if r&1 else 0
        for c in range(math.floor(x0/cw),math.ceil(x1/cw)+1):
            a=(c-o)*cw+gap;b=(c+1-o)*cw;u=r*ch+gap;v=(r+1)*ch
            if a<x0 or b>x1 or u<y0 or v>y1: continue
            f=field((a+b)/2,(u+v)/2)
            if f<0 and q.random()<1.15*(1+f/band): s.quad((a,u,.004),(b,u,.004),(b,v,.004),(a,v,.004),m.k(.86))
def rings(s,x0,y0,x1,y1,field,m,n,seed=0):
    """Rings where drops fall on standing water."""
    q=random.Random(seed);k=0
    for _ in range(n*40):
        x,y=q.uniform(x0,x1),q.uniform(y0,y1)
        if field(x,y)>-.035: continue
        r=q.uniform(.07,.24);w=.012+.0
        for i in range(10):
            a,b=2*math.pi*i/10,2*math.pi*(i+1)/10
            s.quad((x+r*math.cos(a),y+r*math.sin(a),.003),(x+r*math.cos(b),y+r*math.sin(b),.003),(x+(r+w)*math.cos(b),y+(r+w)*math.sin(b),.003),(x+(r+w)*math.cos(a),y+(r+w)*math.sin(a),.003),m)
        k+=1
        if k>=n: break
def hanging(s,x,y,z,t,m,back,px=.07,sgn=-1):
    """A board hung out over the pavement, square to the street, so it reads from along it."""
    w=s.wordw(t,px)+.3;h=7*px+.3;x0=x-w-.25 if sgn<0 else x+.25
    s.box(x0,y-.07,z,x0+w,y+.07,z+h,back,ink=False);s.box(min(x,x0),y-.04,z+h+.1,max(x,x0+w),y+.04,z+h+.17,back,ink=False)
    for q in (.2,w-.2): s.box(x0+q-.02,y-.02,z+h,x0+q+.02,y+.02,z+h+.12,back,ink=False)
    with s.at(mv(x0+.15,y-.07,0)): s.word(t,0,z+h-.15,px,m,dep=.04)
    with s.at(mv(x0+w-.15,y+.07,0)@rotz(math.pi)): s.word(t,0,z+h-.15,px,m,dep=.04)
def pavements(s,m,kerb,y1=75):
    K=.15
    for a,b,c,d in ((-6.5,-18,-4,18),(4,-18,6.5,18),(-6.5,24,-4,y1),(4,24,6.5,y1),(-45,16,-6.5,18),(6.5,16,45,18),(-45,24,-6.5,26),(6.5,24,45,26)):
        if NINE and (a,b)==(-6.5,-18): # a hole in it, .6 each way from the middle of the hatch
            for e,f,g,h in ((a,b,c,1.0),(a,2.2,c,d),(a,1.0,-5.95,2.2),(-4.75,1.0,c,2.2)): s.box(e,f,-.05,g,h,K,m,ink=False)
            continue
        s.box(a,b,-.05,c,d,K,m,ink=False)
    for a,b,c,d in ((-4.0,-18,-3.8,18),(3.8,-18,4,18),(-4,24,-3.8,y1),(3.8,24,4,y1),(-45,18,-3.8,18.2),(3.8,18,45,18.2),(-45,23.8,-3.8,24),(3.8,23.8,45,24)):
        s.box(a,b,-.05,c,d,K+.01,kerb,ink=False)
        if s.inkon:
            s.line((a if d-b>1 and a<0 and c<0 and False else a,b,K+.02),(c if d-b<1 else a,d if d-b>1 else b,K+.02),s.inkon[1])
EYE=(1.7,-5.2,2.15,-1.5,12,2.75,.98)
WIDE=(1.2,31.5,12.5,-3.6,9,1.2,1.0)
CCTV=(3.95,1.15,4.1,-5.6,4.4,.2,1.12)
def blot(s,x,y,r,z=.012,k=.5,ry=None):
    # the dark under a thing, since the engine's lamps throw no shadow
    for q,c in ((1,.5),(.62,.6)):
        P=[(x+r*q*math.cos(a*math.pi/5),y+(ry or r)*q*math.sin(a*math.pi/5),z+.003*(1-q)) for a in range(10)]
        for i in range(1,9): s.tri(P[0],P[i],P[i+1],M(6,8,10,cover=k*c))
def nosh(m): return m.w(flag=1)
def fall(s,cam,n,kind,m,seed=7,deep=16,q=None):
    """Rain, snow or ash round the eye, as a game would keep it, left out of the shadows."""
    q=random.Random(seed);a=np.array(cam[:3]);f=np.array(cam[3:6])-a;f[2]=0;f/=np.linalg.norm(f);r=np.array([f[1],-f[0],0]);keep=len(s.t);m=m.w(flag=1)
    for i in range(n):
        d=2.2+(deep-2.2)*q.random()**.75;p=a+f*d+r*q.uniform(-1,1)*(d*.95+.5);z=a[2]+q.uniform(-1,1)*(d*.62+.3)
        if z<.1: continue
        w=.0011*d
        if kind=='rain':
            l=q.uniform(.35,.7);u=np.array([0,0,l])+r*l*.13;P=np.array([p[0],p[1],z]);s.quad(P-r*w,P+r*w,P+r*w+u,P-r*w+u,m)
        else:
            k=(.0032 if kind=='snow' else .0024)*d*q.uniform(.6,1.2);P=np.array([p[0],p[1],z]);u=np.array([0,0,k]);b=q.uniform(-.6,.6);s.quad(P-r*k-u*b,P-u+r*k*b,P+r*k+u*b,P+u-r*k*b,m)
    return keep
def shoot(s,name,shot,cam,weather=None,**k):
    n=len(s.t)
    if weather: fall(s,cam,*weather)
    s.write(name);im=s.draw(name,shot,cam,**k);del s.t[n:];im.save(f'{TMP}/{name}_{shot}.png');return im
def view(names,out):
    a=[big(Image.open(f'{TMP}/{n}.png'),2) for n in names];o=Image.new('RGB',(a[0].width,sum(i.height for i in a)));y=0
    for i in a:o.paste(i,(0,y));y+=i.height
    o.save(f'{TMP}/{out}.png')
