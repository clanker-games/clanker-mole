"""His den, dirtied to match the city: wet brick, soot, spoil, a mattress on the floor and screens nobody has wiped."""
from street import *
from city import blob
def tunnel(k):
    """The metre of tunnel from k to k+1, south of the den's wall, and its floor, props and rails. No two alike, and each meets the next."""
    s=Scene();ea=s.surface(1,.35,0,0,.18,-.22);earth=M(48,42,34,surf=ea);floor=M(46,40,32,surf=ea);wood=M(52,43,33);iron=M(34,38,42)
    def ring(i):
        z=random.Random(900+i);n=9;g=[]
        for a in range(n+1):
            t=math.pi*a/n;w=1.62*(1+z.uniform(-.08,.08))*(1.12 if i==0 else 1);g.append((-math.cos(t)*w,-i*.5,max(0,math.sin(t))*w*1.42+(0 if a in (0,n) else z.uniform(-.05,.08))))
        return g
    for i in (2*k,2*k+1):
        A,B=ring(i),ring(i+1);z=random.Random(i)
        for a in range(9): j=z.uniform(.84,1.14);s.tri(A[a],B[a],B[a+1],earth.k(j));s.tri(A[a],B[a+1],A[a+1],earth.k(j*z.uniform(.92,1.08)))
        s.quad(A[0],B[0],B[9],A[9],floor)
    y=-k-.5;q=random.Random(k)
    if k%2==0:
        for x in (-1.38,1.38): s.box(x-.1,y-.1,0,x+.1,y+.1,2.12,wood)
        s.box(-1.62,y-.12,2.12,1.62,y+.12,2.32,wood.k(1.1))
    for x in (-.45,.45): s.box(x-.03,-k-1,0,x+.03,-k,.06,iron.k(1.7),ink=False)
    s.box(-.6,y-.08,0,.6,y+.08,.03,wood.k(.7),ink=False)
    for i in range(3): s.ball(q.choice([-1,1])*q.uniform(1.0,1.35),-k-q.random(),.05,q.uniform(.08,.2),earth.k(q.uniform(.8,1.2)),n=6,k=4)
    return s
def face(k):
    """The end he digs at, for a tunnel k metres long, at y=0 of its own."""
    s=Scene();ea=s.surface(1,.35,0,0,.18,-.22);earth=M(46,40,32,surf=ea);z=random.Random(900+2*k);n=9;g=[];q=random.Random(k)
    for a in range(n+1):
        t=math.pi*a/n;w=1.62*(1+z.uniform(-.08,.08));g.append((-math.cos(t)*w,0,max(0,math.sin(t))*w*1.42+(0 if a in (0,n) else z.uniform(-.05,.08))))
    m=[(g[a][0]*.55+q.uniform(-.1,.1),-q.uniform(.15,.4),g[a][2]*.55+.15+q.uniform(-.08,.1)) for a in range(n+1)];c=(0,-.42,1.05)
    for a in range(n): j=q.uniform(.78,1.12);s.tri(g[a],m[a],m[a+1],earth.k(j));s.tri(g[a],m[a+1],g[a+1],earth.k(j*.95));s.tri(m[a],c,m[a+1],earth.k(q.uniform(.75,1.0)))
    s.quad(g[0],m[0],m[9],g[9],earth.k(.9));s.tri(m[0],c,m[9],earth.k(.7))
    for i in range(9): s.ball(q.uniform(-1.2,1.2),q.uniform(.0,.55),.06,q.uniform(.1,.24),earth.k(q.uniform(.8,1.25)),n=6,k=4)
    for i in range(4): s.tube((q.uniform(-1,1),-.1,q.uniform(1.5,2.2)),(q.uniform(-1,1),.12,q.uniform(1.0,1.6)),.012,M(52,42,32),n=3)
    return s
def build(nine=False):
    """`nine`: with the real way up to the street over the ladder, which nine.py makes."""
    s=Scene();q=random.Random(5)
    br=s.surface(3,.4,.16,.03,.35,-.7);ea=s.surface(1,.35,0,0,.18,-.22);pk=s.surface(3,1.8,.24,.03,.4,-.8)
    earth=M(48,42,34,surf=ea);brick=M(41,37,32,surf=br);floor=M(46,40,32,surf=ea);wood=M(52,43,33);woodd=M(36,30,25);iron=M(34,38,42);brass=M(84,68,42);cloth=M(50,44,38);teal=M(120,176,156,1);amber=M(240,180,92,1);valve=M(240,110,44,1);red=M(236,48,34,1);mould=M(24,28,22);paper=M(112,106,88)
    # the room: an old brick cistern he broke into
    W,D,H=4.2,6.5,1.5
    s.quad((-W,0,0),(W,0,0),(W,D,0),(-W,D,0),M(33,30,25,surf=pk))
    k=10
    arc=[(-W*math.cos(math.pi*a/k),H+2.3*math.sin(math.pi*a/k)) for a in range(k+1)]
    for x in (-W,W): s.quad((x,0,0),(x,D,0),(x,D,H),(x,0,H),brick)
    for a in range(k):
        A,B=arc[a],arc[a+1]
        if nine and B[0]>2.03 and A[0]<3.27: # open where the way up goes through it
            on=lambda x:A[1]+(B[1]-A[1])*(x-A[0])/(B[0]-A[0])
            for x0,x1,y0,y1 in ((A[0],B[0],0,4.94),(A[0],B[0],6.22,D),(A[0],max(A[0],2.03),4.94,6.22),(min(B[0],3.27),B[0],4.94,6.22)):
                if x1-x0>.01: s.quad((x0,y0,on(x0)),(x0,y1,on(x0)),(x1,y1,on(x1)),(x1,y0,on(x1)),brick.k(.92))
        else: s.quad((A[0],0,A[1]),(A[0],D,A[1]),(B[0],D,B[1]),(B[0],0,B[1]),brick.k(.92))
        for yy in (2.2,4.4): # ribs
            s.quad((A[0]*.95,yy,A[1]*.97),(A[0]*.95,yy+.35,A[1]*.97),(B[0]*.95,yy+.35,B[1]*.97),(B[0]*.95,yy,B[1]*.97),brick.k(1.05));s.quad((A[0]*.95,yy,A[1]*.97),(B[0]*.95,yy,B[1]*.97),(B[0],yy,B[1]),(A[0],yy,A[1]),brick.k(.8))
        for yy,o in ((D,1),(0,-1)):
            if yy==D: s.tri((0,yy,H),(A[0],yy,A[1]),(B[0],yy,B[1]),brick.k(.9))
    s.quad((-W,D,0),(W,D,0),(W,D,H),(-W,D,H),brick.k(.9))
    for x in (-1,1): # the broken wall round the tunnel's mouth
        s.box(x*1.7,-.06,0,x*W,.2,H+2.4,brick)
        # and what is left between it and the arch the claws made
        N=8;arch=[(x*math.cos(math.pi/2*i/N)*1.66,math.sin(math.pi/2*i/N)*2.32) for i in range(N+1)];edge=[(x*1.72,min(2.4,1.3*i)) if i<3 else (x*1.72*(N-i)/(N-3),2.4) for i in range(N+1)]
        for i in range(N): s.quad((*[arch[i][0]],.02,arch[i][1]),(edge[i][0],.02,edge[i][1]),(edge[i+1][0],.02,edge[i+1][1]),(arch[i+1][0],.02,arch[i+1][1]),brick.k(.8)) if x>0 else s.quad((arch[i+1][0],.02,arch[i+1][1]),(edge[i+1][0],.02,edge[i+1][1]),(edge[i][0],.02,edge[i][1]),(arch[i][0],.02,arch[i][1]),brick.k(.8))
    s.box(-1.7,-.06,2.38,1.7,.2,H+2.4,brick)
    # wall of cameras
    def screen(x,z,w,kind,y=5.72):
        h=w*.8;s.box(x,y,z,x+w,y+.7,z+h,iron.k(1.5));s.box(x+.05,y-.05,z+.05,x+w-.05,y,z+h-.05,iron)
        a,b,c,d=x+.09,x+w*.78,z+.11,z+h-.11;Y=y-.055
        g=lambda v:M(128*v,150*v,136*v,1)
        def r(u0,v0,u1,v1,v,e=.004): s.quad((a+(b-a)*u0,Y-e,c+(d-c)*v0),(a+(b-a)*u1,Y-e,c+(d-c)*v0),(a+(b-a)*u1,Y-e,c+(d-c)*v1),(a+(b-a)*u0,Y-e,c+(d-c)*v1),g(v))
        r(0,0,1,1,.62,0)
        if kind=='street': r(0,0,1,.42,.42);r(0,.42,.3,1,.25,.005);r(.72,.42,1,1,.3,.005);r(.47,.2,.55,.55,.08,.007);r(.1,.5,.18,.62,1.4,.007);r(.62,.42,.65,.85,.12,.007)
        if kind=='door': r(0,0,1,.25,.4);r(.35,.25,.62,.85,.12,.005);r(.7,.5,.9,.8,1.3,.006)
        if kind=='snow':
            for i in range(26): u,v=q.random()*.85,q.random()*.9;r(u,v,u+.14,v+.07,q.choice([.2,.95,1.3,.35]),.005)
        if kind=='line': r(0,.3,1,.42,1.4,.005);r(0,.42,1,1,.38,.004);r(.4,.1,.5,.7,.15,.006)
        if kind=='off': r(0,0,1,1,.12,.004)
        dust=M(34,33,26)
        s.quad((a,Y-.012,c),(b,Y-.012,c),(b,Y-.012,c+(d-c)*q.uniform(.08,.2)),(a,Y-.012,c+(d-c)*q.uniform(.12,.3)),dust);s.tri((a,Y-.012,d),(a+(b-a)*q.uniform(.15,.4),Y-.012,d),(a,Y-.012,d-(d-c)*q.uniform(.2,.5)),dust.k(.8))
        for i in range(2): u=a+(b-a)*q.uniform(.2,.8);s.quad((u,Y-.012,c+(d-c)*q.uniform(.3,.5)),(u+.014,Y-.012,c+(d-c)*.25),(u+.02,Y-.012,d),(u,Y-.012,d),dust.k(.45))
        if kind=='off':
            for u1,v1,u2,v2 in ((.45,.5,.05,.95),(.45,.5,.98,.8),(.45,.5,.6,.02),(.45,.5,.1,.2)): s.tube((a+(b-a)*u1,Y-.014,c+(d-c)*v1),(a+(b-a)*u2,Y-.014,c+(d-c)*v2),.006,M(104,112,104),n=3)
        for i in range(3): s.box(x+w*.84,y-.09,z+.14+i*.15,x+w*.92,y-.05,z+.21+i*.15,red if i==2 and kind!='off' else brass,ink=False)
    s.box(-3.5,5.1,.72,1.2,6.3,.82,wood);
    for x in (-3.4,1.0): s.box(x,5.2,0,x+.12,6.2,.72,woodd)
    s.box(-3.5,5.75,1.66,1.2,6.45,1.72,wood)
    for i,kd in enumerate(('door','street','snow','line')): screen(-3.42+i*1.15,.82,1.02,kd)
    for i,kd in enumerate(('line','off','door')): screen(-2.95+i*1.2,1.72,1.02,kd)
    s.lamp((-1.6,4.7,1.5),4.2,(136,182,160),3.6)
    q2=random.Random(1)
    for i in range(9): x=-3.2+i*.5;s.cable((x,6.4,2.55 if 0<i<8 else 1.6),(x*.6-.4,6.3,3.45),q2.uniform(-.1,.12),.022,M(20,20,22),k=5)
    # valves on the desk's end, a chair, a cup
    for i in range(3): s.cyl(1.45+.0*i,5.6+.2*i,.82,1.1,.07,valve,.05,n=6)
    s.box(1.3,5.4,.74,1.62,6.2,.83,iron);s.box(1.3,5.4,0,1.62,6.2,.74,woodd)
    s.lamp((1.45,5.5,1.25),2.2,(255,110,44),2.6)
    # the stove and its pipe
    s.cyl(3.1,3.4,.12,1.15,.42,iron.k(1.2),.38,n=10);s.cyl(3.1,3.4,1.15,1.22,.47,iron,n=10);s.box(2.62,3.18,.35,2.72,3.62,.75,valve,ink=False);s.box(2.6,3.37,.35,2.7,3.43,.75,iron,ink=False)
    s.tube((3.1,3.4,1.2),(3.1,3.4,2.9),.1,iron);s.cyl(3.05,3.35,1.22,1.42,.14,brass,n=8);s.lamp((2.3,3.3,.75),4.0,(240,112,46),2.6)
    # a mattress on the floor, a blanket gone stiff, and what is left of a carpet
    with s.at(mv(-2.55,3.0)@rotz(1.25)@mv(-3.05,-1.45)):
        s.hexa([(2.15,1.0,0),(3.95,.85,0),(4.05,1.85,0),(2.2,2.0,0),(2.18,1.03,.17),(3.92,.9,.2),(4.0,1.8,.2),(2.24,1.95,.15)],M(50,46,36));blob(s,2.9,1.4,.4,M(36,31,24),.21,3,ry=.25);blob(s,3.5,1.55,.22,M(44,36,26),.215,4)
        s.hexa([(2.3,.95,.17),(3.2,1.0,.18),(3.1,2.05,.02),(2.2,2.1,.02),(2.45,1.1,.36),(3.05,1.12,.32),(2.95,1.85,.26),(2.4,1.9,.22)],cloth);s.ball(3.75,1.35,.3,.2,M(48,44,36),n=7,k=4,sz=.5)
    blob(s,-.3,2.9,1.45,M(30,24,20),.012,8,ry=.95);blob(s,-.25,2.95,1.2,M(38,31,24),.016,8,ry=.75);blob(s,.35,2.75,.42,M(28,25,21),.02,9)
    with s.at(mv(0,1.75)): s.box(-3.9,2.5,0,-3.1,3.3,.7,wood);s.box(-3.85,2.6,.7,-3.2,3.2,1.2,M(58,38,28));s.box(-3.2,2.66,.78,-3.17,3.14,1.12,M(104,80,48));s.box(-3.18,2.8,.95,-3.15,3.0,1.05,amber,ink=False)
    # a shelf come down at one end, tins and bottles where they slid
    with s.at(mv(-3.98,1.4,1.45)@rotx(-.2)): s.box(-.17,-.8,0,.17,.8,.05,wood);[s.cyl(0,-.65+i*.24,.05,.24,.07,M(*q.choice([(70,82,66),(84,66,44),(60,62,58)])),n=7) for i in range(4)]
    # the hanging lamp
    s.tube((-.1,2.8,3.7),(-.06,2.8,2.7),.014,iron,n=3);s.cyl(-.06,2.8,2.58,2.7,.045,iron,n=6);s.ball(-.06,2.8,2.5,.085,amber,n=7,k=4);s.lamp((-.1,2.8,2.35),5.4,(236,172,96),2.9)
    # the ladder up to the street, blue light and rain coming down it
    X,Y=2.65,5.6
    if not nine: s.box(X-.62,Y-.62,2.55,X+.62,Y+.62,3.9,M(22,26,30));s.quad((X-.5,Y-.5,2.54),(X+.5,Y-.5,2.54),(X+.5,Y+.5,2.54),(X-.5,Y+.5,2.54),M(110,170,196,1))
    for x in (() if nine else (-.24,.24)): s.box(X+x-.04,Y+.3,0,X+x+.04,Y+.38,2.7,wood)
    for i in range(0 if nine else 8): s.box(X-.24,Y+.3,.3+i*.3,X+.24,Y+.36,.36+i*.3,wood.k(1.15),ink=False)
    for z0,z1,c in ((0,1.3,.05),(1.3,2.54,.11)):
        a0=.5+.22*(1-z0/2.54);a1=.5+.22*(1-z1/2.54);P=[(X+dx*a0,Y+dy*a0,z0+.02) for dx,dy in ((-1,-1),(1,-1),(1,1),(-1,1))]+[(X+dx*a1,Y+dy*a1,z1) for dx,dy in ((-1,-1),(1,-1),(1,1),(-1,1))]
        for i in range(4): j=(i+1)%4;s.quad(P[i],P[j],P[j+4],P[i+4],M(120,176,200,1,cover=c,flag=2))
    for i in range(26): q.uniform(0,1);q.uniform(0,1);q.uniform(0,1)   # the drops fall in the game: src/den.rs
    if not nine: s.lamp((X,Y-.1,2.3),3.2,(110,170,200),3.4,(0,0,-1),.5,.9)
    s.tube((-1.75,.55,0),(-1.95,.3,1.35),.03,wood);s.box(-1.96,.2,.0,-1.66,.5,.3,iron.k(1.6))
    # ---- filth. On the end wall (y=6.5) and the sides: damp, mould, streaks, soot over the stove
    W=4.2;end=6.46
    def run(x,z,w,h,m,y=end):
        a=x
        while a<x+w-.03: d=min(q.uniform(.05,.3),x+w-a);l=h*q.uniform(.1,1)**1.4;s.quad((a+d*.3,y,z-l),(a+d*.7,y,z-l*.93),(a+d,y,z),(a,y,z),m);a+=d*q.uniform(.8,1.5)
    for x,z,w,h in ((-3.9,2.5,1.4,1.1),(-1.8,3.2,1.6,.6),(.6,3.1,1.2,1.5),(1.5,2.4,.7,1.6),(3.0,2.3,1.0,1.5)): run(x,z,w,h,mould)
    def wallblot(x,y,z,r,m,sd,ax): # a stain on a side wall, or the end wall
        k=random.Random(sd);n=14;R=[r*k.uniform(.5,1.2) for _ in range(n)];R=[(R[i-1]+2*R[i]+R[(i+1)%n])/4 for i in range(n)]
        P=[((x,y+R[i]*math.cos(6.283*i/n),z+R[i]*1.2*math.sin(6.283*i/n)) if ax=='x' else (x+R[i]*math.cos(6.283*i/n),y,z+R[i]*1.2*math.sin(6.283*i/n))) for i in range(n)]
        for i in range(n): s.tri((x,y,z),P[i],P[(i+1)%n],m)
    [wallblot(W-.03-.004*i,3.4+q.uniform(-.5,.5),.5+.22*i,q.uniform(.25,.5),M(27,23,20).k(q.uniform(.75,1.1)),20+i,'x') for i in range(7)];wallblot(-W+.03,3.6,1.0,.7,mould,3,'x');wallblot(1.7,end,.55,.5,mould.k(1.2),4,'y');wallblot(2.9,end,.4,.55,mould,5,'y')
    x=-W
    while x<W: w=q.uniform(.3,.8);s.quad((x,end-.01,0),(min(W,x+w),end-.01,0),(min(W,x+w),end-.01,q.uniform(.25,.7)),(x,end-.01,q.uniform(.25,.7)),mould.k(.9));x+=w
    # claw marks he has cut in the brick, and cuttings from the paper stuck up beside the screens
    for i in range(4): s.tube((1.32+.075*i,end-.02,2.25-.03*i),(1.5+.075*i,end-.02,1.5+.05*i),.012,M(92,84,72),n=3)
    for x,z,w,h in ((.62,2.62,.36,.44),(1.0,2.74,.3,.34),(.5,2.2,.3,.36),(1.98,1.9,.32,.42)):
        s.quad((x,end-.03,z),(x+w,end-.03,z+.03),(x+w*.95,end-.03,z+h),(x+.02,end-.03,z+h-.02),paper.k(q.uniform(.6,.95)))
        for j in range(3): s.box(x+.04,end-.035,z+h*(.25+.2*j),x+w*q.uniform(.6,.9),end-.03,z+h*(.31+.2*j),M(34,32,28),ink=False)
    # the floor: mud walked in from the tunnel, standing water under the ladder, spoil against the walls
    for i in range(24): x=q.uniform(-1.5,1.6);y=q.uniform(-.4,4.6);blob(s,x*(.6+.12*y),y,q.uniform(.12,.5),M(34,29,23).k(q.uniform(.8,1.2)),.02+.0004*i,60+i,ry=q.uniform(.1,.4))
    blob(s,2.55,5.0,1.05,M(30,34,32),.03,40,ry=.75);blob(s,2.5,5.05,.8,M(40,50,50),.032,41,ry=.5)
    for X,Y,R in ((2.3,4.95,.12),(2.75,5.2,.17),(2.55,4.75,.09)):
        for i in range(10): A,B=.628*i,.628*(i+1);s.quad((X+R*math.cos(A),Y+R*math.sin(A),.036),(X+R*math.cos(B),Y+R*math.sin(B),.036),(X+(R+.014)*math.cos(B),Y+(R+.014)*math.sin(B),.036),(X+(R+.014)*math.cos(A),Y+(R+.014)*math.sin(A),.036),M(116,140,140,.5))
    def spoil(x,y,r,n,h):
        for i in range(n): a,b=q.uniform(0,6.28),r*q.random()**.6;s.ball(x+b*math.cos(a),y+b*math.sin(a),h*(1-b/r)*q.random()+.05,q.uniform(.1,.26),earth.k(q.uniform(.75,1.2)),n=6,k=4)
    spoil(-2.9,.7,.95,24,.7);spoil(1.5,.55,.55,10,.3);spoil(3.7,5.9,.5,8,.3)
    # rubbish round where he sits: bottles, tins, bones, paper; a bucket under a leak
    for i in range(16):
        x,y=q.uniform(-3.2,1.2),q.uniform(3.7,4.95)
        with s.at(mv(x,y,.05)@rotz(q.uniform(0,3))@rotx(1.5708)): s.cyl(0,0,0,q.uniform(.12,.26),.045,q.choice([M(40,56,44),M(74,66,48),M(66,62,56),M(58,40,30)]),.02 if i%2 else .045,n=7)
    for i in range(30):
        x,y=q.uniform(-3.3,2.0),q.uniform(1.2,5.0)
        with s.at(mv(x,y,.035)@rotz(q.uniform(0,3))): a,b=q.uniform(.05,.15),q.uniform(.04,.1);s.quad((-a,-b,0),(a,-b,.01),(a*.8,b,.02),(-a,b,0),paper.k(q.uniform(.45,.9)))
    for i in range(7): x,y=q.uniform(-.9,1.4),q.uniform(1.7,2.5);t2=q.uniform(0,3);s.tube((x,y,.04),(x+.17*math.cos(t2),y+.17*math.sin(t2),.04),.014,M(120,112,92),n=4)
    s.cyl(1.75,3.9,0,.3,.17,M(58,60,56),.2,n=9);s.cyl(1.75,3.9,.24,.25,.18,M(40,50,50),n=9)
    for i in range(3): s.quad((1.745,3.9,.7+.8*i),(1.757,3.9,.7+.8*i),(1.757,3.9,.82+.8*i),(1.745,3.9,.82+.8*i),M(120,140,140,1))
    def onvault(x,y,r,m,sd):
        k=random.Random(sd);n=13;R=[r*k.uniform(.5,1.25) for _ in range(n)];Z=lambda x:1.5+2.3*math.sqrt(max(0,1-(x/4.2)**2))-.075
        P=[(x+R[i]*math.cos(6.283*i/n),y+R[i]*math.sin(6.283*i/n)) for i in range(n)]
        for i in range(n): a,b=P[i],P[(i+1)%n];s.tri((x,y,Z(x)),(*a,Z(a[0])),(*b,Z(b[0])),m)
    for i in range(16): onvault(q.uniform(-3.2,3.2),q.choice([1.0,1.5,3.1,3.7,5.2,5.8])+q.uniform(-.2,.2),q.uniform(.2,.42),q.choice([mould,mould.k(.8),M(26,23,20)]),200+i)
    for x,y,n in ((-1.75,5.3,9),(-3.3,3.95,7),(1.95,5.95,6)): # old papers in stacks gone soft
        for i in range(n):
            with s.at(mv(x+q.uniform(-.03,.03),y,.05*i)@rotz(q.uniform(-.25,.25))): s.box(-.22,-.16,0,.22,.16,.048,paper.k(q.uniform(.4,.7)),ink=False)
    for x,y,r in ((-3.55,5.6,.36),(-3.2,5.25,.28),(1.0,5.6,.3)): s.ball(x,y,r*.7,r,M(40,36,28),n=8,k=5,sz=.8)
    # roots and lost bricks overhead, ash spilled from the stove, a coat dripping on a nail, two rats
    for i in range(15): x,y=q.uniform(-2.6,2.6),q.uniform(1.2,6.0);z=1.5+2.3*math.sqrt(max(0,1-(x/4.2)**2))-.03;p=(x,y,z);l=q.uniform(.2,.65);m=(x+q.uniform(-.12,.12),y,z-l*.6);s.tube(p,m,.014,M(40,33,26),n=3);s.tube(m,(m[0]+q.uniform(-.1,.1),y,z-l),.008,M(40,33,26),n=3)
    blob(s,2.45,3.4,.5,M(58,56,52),.034,70,ry=.35);[s.ball(2.45+q.uniform(-.25,.2),3.4+q.uniform(-.3,.3),.05,q.uniform(.04,.09),M(22,20,20),n=5,k=3) for _ in range(9)]
    s.hexa([(-4.12,4.0,.55),(-3.92,4.0,.5),(-3.92,4.6,.5),(-4.12,4.6,.55),(-4.16,4.2,1.75),(-4.02,4.2,1.72),(-4.02,4.4,1.72),(-4.16,4.4,1.75)],M(34,32,30))
    for x,y,a in ((-1.35,1.25,.9),(1.25,4.75,2.4)):
        with s.at(mv(x,y,.03)@rotz(a)): s.ball(0,0,.07,.075,M(24,21,20),n=6,k=4);s.ball(0,.1,.06,.045,M(26,23,21),n=6,k=4);s.tube((0,-.06,.04),(.05,-.27,.015),.009,M(74,52,48),n=3)
    if nine: s.t=[t for t in s.t if not any(2.05<t[i]<3.25 and 4.96<t[i+1]<6.2 and t[i+2]>2.5 for i in (0,3,6))]
    s.p=dict(light=(.3,-.8,.6),lit=(30,31,28,150),shade=(15,17,15,150),haze=(26,28,23,150,4,17),sky=(8,9,8,8,9,8),glow=(4,1.2),finish=(1.1,.92,240,214,160,20,14,18,16,46))
    return s
