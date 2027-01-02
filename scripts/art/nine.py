"""Number 9, the house Edda lives in, open from the room upstairs to the coal cellar, and the hole from there to his den. All of it stands where it is in the street: meters, y to the north, the pavement at .15.

What is drawn, and the plan of it that the rules walk on, `FLOORS`, `AIRS`, `SLABS` and `BLOCKS`, are made from the same numbers here. export.py writes the plan to src/house/plan.rs."""
from street import *
from city import blob
# ---- the plan
G,UP,CE,DE=.15,3.6,-3.4,-4.2            # the heights of the hall, Edda's floor, the cellar and the den
UM,DM=(G+UP)/2,(G+CE)/2                 # and of the landings half way up and half way down
X0,X1=-16.4,-12.4                       # the stairs, from the back of the house to the hall
W1,E0=-14.5,-14.3                       # the two flights side by side, and the wall between them
S,A,B,N=-8.6,-7.0,-3.8,-2.2             # the landing, the flights, the landing half way
HX,HN=-6.8,-5.4                         # the hall goes to the front wall, and so far to the north
D0,D1=-7.75,-6.25                       # the front door
R0,RN=-12.2,-1.6                        # Edda's room
E0D,E1D=-8.45,-7.15                     # and its door
CX,CS,CT=-6.2,-14.6,-.35                # the cellar: its east wall, its south wall and its ceiling
TX=-8.0                                 # the hole, and the den behind it, whose own 0 is here
DN=-4.0
RISERS=10
HX0,HY0=-5.35,1.6                       # the hatch in the pavement, over his ladder
HOLE=.6
SHAFT=(HX0-.62,HY0-.66,HX0+.62,HY0+.62)
m3=.3
# Where the middle of a man can be: a piece of floor from (x0, y0) to (x1, y1), and its height at y0 and at y1. `steps` is how many stairs it has.
FLOORS=[('hall',X0+m3,S+m3,HX-m3,A,G,G,0),('hall',X1+m3,A,HX-m3,HN-m3,G,G,0),('door',HX-m3,D0+.28,-6.0,D1-.28,G,G,0),
 ('stairs',X0+m3,A,W1-m3,B,G,UM,RISERS),('landing',X0+m3,B,X1-m3,N-m3,UM,UM,0),('stairs',E0+m3,A,X1-m3,B,UP,UM,RISERS),
 ('top',X0+m3,S+m3,X1-m3,A-m3,UP,UP,0),('top',E0+m3,A-m3,X1-m3,A,UP,UP,0),('edda',X1-m3,E0D+.28,R0+m3,E1D-.28,UP,UP,0),('edda',R0+m3,S+m3,HX-m3,RN-m3,UP,UP,0),
 ('down',E0+m3,A,X1-m3,B,G,DM,RISERS),('down',X0+m3,B,X1-m3,N-m3,DM,DM,0),('down',X0+m3,A,W1-m3,B,CE,DM,RISERS),
 ('cellar',X0+m3,A-m3,W1-m3,A,CE,CE,0),('cellar',X0+m3,CS+m3,CX-m3,A-m3,CE,CE,0),
 ('hole',TX-.55,A-m3,TX+.55,A,CE,CE,0),('hole',TX-.55,A,TX+.55,DN,CE,DE,0),('hole',TX-.55,DN,TX+.55,DN+.56,DE,DE,0)]
# Where there is nothing but air, for the eye and for one who is thrown: from (x0, y0, z0) to (x1, y1, z1).
AIRS=[(X0,S,G,X1,N,6.25),(X0,A,CE,X1,N,G),(X1,S,G,HX,HN,3.3),(HX,D0,G,-6.1,D1,2.5),(X1,E0D,UP,R0,E1D,5.85),(R0,S,UP,HX,RN,6.25),
 (X0,CS,CE,CX,A,CT),(X0,A-.4,CE,W1,A+.1,CT)]
# The hole is an arch: where it begins and ends, half as wide at each end, and the height of its floor there.
ARCH=(A-.1,DN+.62,1.34,1.6)
# What is solid in that air: the top of it at y0 and at y1, and how thick it is.
SLABS=[(X0,A,W1,B,G,UM,.3),(E0,A,X1,B,UP,UM,.3),(X0,B,X1,N,UM,UM,.25),(X0,S,X1,A,UP,UP,.3),(X0,S,X1,A,G,G,.5),
 (W1,A,X1,B,G,DM,9),(X0,A,W1,B,CE,DM,9),(X0,B,X1,N,DM,DM,9)]
BLOCKS=[]  # what stands on a floor: (x0, y0, x1, y1, z0, z1, whether the eye is stopped by it)
def block(x0,y0,x1,y1,z0,z1,eye=False): BLOCKS.append((x0,y0,x1,y1,z0,z1,eye))
# ---- paints
def paints(s):
    br=s.surface(3,.4,.16,.03,.35,-.7);ea=s.surface(1,.35,0,0,.18,-.22);pk=s.surface(3,1.8,.24,.03,.4,-.8);tl=s.surface(3,.42,.42,.03,.35,-.8);st=s.surface(4,.34,2.6,0,.3,-.8);bd=s.surface(3,.9,.16,.02,.3,-.6)
    return dict(brick=M(41,37,32,surf=br),earth=M(48,42,34,surf=ea),boards=M(44,36,28,surf=pk),tiles=M(50,49,43,surf=tl),paper=M(70,58,42,surf=st),plaster=M(64,62,52,surf=st),green=M(36,44,37,surf=bd),
        floor=M(40,35,29,surf=pk),wood=M(52,43,33),dark=M(36,30,25),iron=M(34,38,42),brass=M(96,76,44),mould=M(24,28,22),soot=M(20,18,17),sheet=M(112,106,88),amber=M(240,180,92,1),coal=M(20,20,21),ceil=M(58,55,46,surf=st))
def flat(s,axis,at,a0,a1,z0,z1,m,holes=()):
    """An upright wall one triangle thick, along x at y=at or along y at x=at, with openings (a, b, from, to)."""
    P=(lambda a,z:(a,at,z)) if axis=='x' else (lambda a,z:(at,a,z))
    def q(a,b,c,d):
        if b-a>1e-4 and d-c>1e-4: s.quad(P(a,c),P(b,c),P(b,d),P(a,d),m)
    a=a0
    for h0,h1,c,d in sorted(holes): q(a,h0,z0,z1);q(h0,h1,z0,c);q(h0,h1,d,z1);a=h1
    q(a,a1,z0,z1)
def level(s,x0,y0,x1,y1,z,m): s.quad((x0,y0,z),(x1,y0,z),(x1,y1,z),(x0,y1,z),m)
def run(s,axis,at,a0,w,z,h,m,q):
    """Damp or soot running down a wall from z, over a width w."""
    P=(lambda a,z:(a,at,z)) if axis=='x' else (lambda a,z:(at,a,z));a=a0
    while a<a0+w-.03: d=min(q.uniform(.05,.28),a0+w-a);l=h*q.uniform(.1,1)**1.4;s.quad(P(a+d*.3,z-l),P(a+d*.7,z-l*.93),P(a+d,z),P(a,z),m);a+=d*q.uniform(.8,1.5)
def patch(s,axis,at,a,z,r,m,seed,ratio=1.1):
    """An uneven stain on a wall, or where its paper or its plaster came off."""
    k=random.Random(seed);n=13;R=[r*k.uniform(.55,1.25) for _ in range(n)];R=[(R[i-1]+2*R[i]+R[(i+1)%n])/4 for i in range(n)];P=(lambda a,z:(a,at,z)) if axis=='x' else (lambda a,z:(at,a,z))
    p=[P(a+R[i]*math.cos(6.283*i/n),z+R[i]*ratio*math.sin(6.283*i/n)) for i in range(n)]
    for i in range(n): s.tri(P(a,z),p[i],p[(i+1)%n],m)
def band(s,axis,at,a0,a1,z0,z1,m,out,holes=()):
    """A skirting, a rail or a panelled foot that stands out a little from a wall: `out` is the way and how far."""
    a=a0
    for h0,h1 in [*sorted(holes),(a1,a1)]:
        if h0-a>.01:
            if axis=='x': s.box(a,at,z0,h0,at+out,z1,m,ink=False)
            else: s.box(at,a,z0,at+out,h0,z1,m,ink=False)
        a=h1
def leaf(s,w,h,m,frame,pane=None):
    """A door by its hinge, along +x, thin along y: its two sides alike."""
    s.box(0,-.03,.02,w,.03,h,m)
    for y in (-.045,.03):
        for a,b in ((.1,.44),(.52,.92)):
            if pane and a>.5: s.box(.16,y,h*a,w-.16,y+.015,h*b,pane,ink=False)
            else: s.box(.14,y,h*a,w-.14,y+.015,h*b,m.k(.72),ink=False)
    for y in (-.09,.03): s.box(w-.14,y,h*.46,w-.07,y+.06,h*.5,frame,ink=False)
def frame(s,axis,at,a0,a1,z,h,m,thick=.12):
    for o in (-thick,thick):
        if axis=='y': s.box(at-.05+o,a0-.1,z,at+.05+o,a0,z+h+.1,m,ink=False);s.box(at-.05+o,a1,z,at+.05+o,a1+.1,z+h+.1,m,ink=False);s.box(at-.05+o,a0-.1,z+h,at+.05+o,a1+.1,z+h+.12,m,ink=False)
        else: s.box(a0-.1,at-.05+o,z,a0,at+.05+o,z+h+.1,m,ink=False);s.box(a1,at-.05+o,z,a1+.1,at+.05+o,z+h+.1,m,ink=False);s.box(a0-.1,at-.05+o,z+h,a1+.1,at+.05+o,z+h+.12,m,ink=False)
def shutdoor(s,axis,at,a,z,w,h,m,fr,out):
    """Somebody else's door, which stays shut. `out` is the way it faces."""
    o=.05*out
    if axis=='x':
        s.box(a,at,z,a+w,at+o,z+h,m,ink=False);[s.box(a+.14,at+o,z+h*c,a+w-.14,at+o*1.5,z+h*d,m.k(.7),ink=False) for c,d in ((.1,.44),(.52,.92))];s.box(a+w-.15,at+o,z+h*.46,a+w-.08,at+o*2.6,z+h*.5,fr.k(1.5),ink=False)
        s.box(a-.1,at,z,a,at+o*1.8,z+h+.1,fr,ink=False);s.box(a+w,at,z,a+w+.1,at+o*1.8,z+h+.1,fr,ink=False);s.box(a-.1,at,z+h,a+w+.1,at+o*1.8,z+h+.12,fr,ink=False)
    else:
        s.box(at,a,z,at+o,a+w,z+h,m,ink=False);[s.box(at+o,a+.14,z+h*c,at+o*1.5,a+w-.14,z+h*d,m.k(.7),ink=False) for c,d in ((.1,.44),(.52,.92))];s.box(at+o,a+w-.15,z+h*.46,at+o*2.6,a+w-.08,z+h*.5,fr.k(1.5),ink=False)
        s.box(at,a-.1,z,at+o*1.8,a,z+h+.1,fr,ink=False);s.box(at,a+w,z,at+o*1.8,a+w+.1,z+h+.1,fr,ink=False);s.box(at,a-.1,z+h,at+o*1.8,a+w+.1,z+h+.12,fr,ink=False)
def flight(s,x0,x1,y0,y1,z0,z1,m,under,runner=None):
    """Stairs along y from (y0, z0) to (y1, z1), whichever way they go up."""
    n=RISERS;r=abs(z1-z0)/n;up=z1>z0;lo=min(z0,z1);d=(y1-y0)/n
    for k in range(n):
        j=k if up else n-1-k;top=lo+r*(j+1);a=y0+d*k;b=a+d
        s.box(x0,a,top-.05,x1,b,top,m,ink=False)
        face=a if up else b;s.quad((x0,face,top-r),(x1,face,top-r),(x1,face,top-.05),(x0,face,top-.05),m.k(.62))
        nose=(a-.03,a) if up else (b,b+.03);s.box(x0,nose[0],top-.05,x1,nose[1],top,m.k(1.12),ink=False)
        if runner:
            w=(x1-x0)*.28;s.box(x0+w,a,top,x1-w,b,top+.008,runner.k(.8+.25*((k*7)%3)/2),ink=False);f2=face-.004 if up else face+.004;s.quad((x0+w,f2,top-r),(x1-w,f2,top-r),(x1-w,f2,top),(x0+w,f2,top),runner.k(.75))
    if under:
        s.quad((x0,y0,z0-.3+(0 if up else 0)),(x1,y0,z0-.3),(x1,y1,z1-.3),(x0,y1,z1-.3),under)
        for x in (x0,x1): s.quad((x,y0,z0-.3),(x,y1,z1-.3),(x,y1,z1+.02),(x,y0,z0+.02),under.k(.8))
def rail(s,a,b,m,every=.26,high=.95,posts=True):
    """A rail with its balusters from a to b, places on the floor."""
    a=np.array(a,float);b=np.array(b,float);n=max(1,int(round(np.linalg.norm((b-a)[:2])/every)));h=np.array([0,0,high])
    s.tube(a+h,b+h,.045,m.k(1.15),n=6)
    for k in range(n+1):
        p=a+(b-a)*k/n
        if posts and k in (0,n): s.box(p[0]-.06,p[1]-.06,p[2]-.1,p[0]+.06,p[1]+.06,p[2]+high+.14,m,ink=False);s.ball(p[0],p[1],p[2]+high+.2,.075,m.k(1.1),n=6,k=4)
        elif (k*5)%11!=3: s.box(p[0]-.018,p[1]-.018,p[2],p[0]+.018,p[1]+.018,p[2]+high,m.k(.85),ink=False)
def bulb(s,x,y,z,drop,reach,k,c=(236,172,96),cone=None):
    p=paints(s);s.tube((x,y,z),(x,y,z-drop),.012,p['iron'],n=3);s.cyl(x,y,z-drop-.1,z-drop,.04,p['iron'],n=6);s.ball(x,y,z-drop-.17,.075,p['amber'],n=7,k=4);s.cyl(x,y,z-drop-.06,z-drop-.02,.2,p['iron'].k(1.2),.06,n=9)
    if cone: s.lamp((x,y,z-drop-.1),reach,c,k,(0,0,-1),*cone)
    else: s.lamp((x,y,z-drop-.32),reach,c,k)
# ---- the hall and the stairs, from the cellar's floor to Edda's landing
def hall():
    s=Scene();p=paints(s);q=random.Random(9);pl,gr,tl,wood,dark,iron=p['plaster'],p['green'],p['tiles'],p['wood'],p['dark'],p['iron'];T=3.3
    worn=M(70,38,32);damp=M(44,43,34);rail_m=M(46,34,26)
    # floors: tiles in the hall, boards on the landings
    level(s,X1,S,HX,HN,G,tl);level(s,X0,S,X1,A,G,tl);level(s,X0,S,X1,A,UP,p['boards']);s.box(X0,B,UM-.25,X1,N,UM,p['boards'],ink=False);s.box(HX,D0,G-.1,-6.3,D1,G+.005,M(62,62,56),ink=False)
    for lo,hi in ((UP-.3,UP),): level(s,X0,S,X1,A,lo,p['ceil']);s.quad((X0,A,lo),(X1,A,lo),(X1,A,hi),(X0,A,hi),dark)
    level(s,X1,S,HX,HN,T,p['ceil'])
    # walls: the hall, then the stairs' own from bottom to top
    flat(s,'x',S,X1,HX,G,T,pl);flat(s,'x',HN,X1,HX,G,T,pl);flat(s,'y',HX,S,HN,G,T,pl,[(D0,D1,G,2.5+G)])
    flat(s,'x',S,X0,X1,G,6.25,pl);flat(s,'y',X0,S,N,G,6.25,pl,[(-3.45,-2.55,UM+1.15,UM+2.35)]);flat(s,'x',N,X0,X1,DM,6.25,pl);flat(s,'y',X1,HN,N,DM,6.25,pl);flat(s,'y',X1,S,HN,T,6.25,pl,[(E0D,E1D,UP,UP+2.25)])
    level(s,X0,S,X1,N,6.25,p['ceil'])
    # the front door's own depth, and the frame round both doors
    for y in (D0,D1): s.quad((HX,y,G),(-6.5,y,G),(-6.5,y,G+2.5),(HX,y,G+2.5),dark)
    level(s,HX,D0,-6.5,D1,G+2.5,dark);frame(s,'y',HX-.02,D0,D1,G,2.5,wood.k(1.1),.0)
    for y in (E0D,E1D): s.quad((X1,y,UP),(R0,y,UP),(R0,y,UP+2.25),(X1,y,UP+2.25),dark)
    level(s,X1,E0D,R0,E1D,UP+2.25,dark);level(s,X1,E0D,R0,E1D,UP+.004,p['boards'].k(.8));frame(s,'y',(X1+R0)/2,E0D,E1D,UP,2.25,wood)
    # green boards to the height of a hand, as in every stair of the city
    band(s,'x',S,X0,HX,G,G+1.15,gr,.03);band(s,'x',S,X0,HX,G+1.15,G+1.21,wood,.06);band(s,'x',HN,X1,HX,G,G+1.15,gr,-.03);band(s,'x',HN,X1,HX,G+1.15,G+1.21,wood,-.06)
    band(s,'y',HX,S,HN,G,G+1.15,gr,-.03,[(D0-.12,D1+.12)]);band(s,'x',S,X0,X1,UP,UP+1.15,gr,.03);band(s,'x',S,X0,X1,UP+1.15,UP+1.21,wood,.06);band(s,'y',X1,S,A,UP,UP+1.15,gr,-.03,[(E0D-.14,E1D+.14)]);band(s,'x',N,X0,X1,UM,UM+1.15,gr,-.03);band(s,'x',N,X0,X1,UM+1.15,UM+1.21,wood,-.06);band(s,'y',X0,S,A,G,G+1.15,gr,.03);band(s,'y',X0,S,A,UP,UP+1.15,gr,.03)
    for x,a,b,za,zb in ((X0+.03,A,B,G,UM),(X1-.03,A,B,UP,UM)): # and up beside the flights
        s.quad((x,a,za),(x,b,zb),(x,b,zb+1.15),(x,a,za+1.15),gr);s.quad((x,a,za+1.15),(x,b,zb+1.15),(x,b,zb+1.21),(x,a,za+1.21),wood)
    # the four flights
    flight(s,X0,W1,A,B,G,UM,wood,p['ceil'],worn);flight(s,E0,X1,A,B,UP,UM,wood,p['ceil'],worn)
    flight(s,E0,X1,A,B,G,DM,M(56,54,48),None);flight(s,X0,W1,A,B,CE,DM,M(54,52,47),None)
    # the wall between the flights down, and the rails over it
    for x in (W1,E0): s.quad((x,A,CE),(x,B,CE),(x,B,DM+.25),(x,A,G+.25),p['brick'])
    s.quad((W1,A,G+.25),(E0,A,G+.25),(E0,B,DM+.25),(W1,B,DM+.25),dark);s.quad((W1,A,CE),(E0,A,CE),(E0,A,G+.25),(W1,A,G+.25),p['brick']);s.quad((W1,B,DM),(E0,B,DM),(E0,B,DM+.25),(W1,B,DM+.25),p['brick'])
    level(s,X0,B,X1,N,DM,M(50,48,42,surf=tl.surf));flat(s,'y',X0,A,N,CE,G,p['brick']);flat(s,'y',X1,A,N,CE,G,p['brick']);flat(s,'x',B,X0,X1,CE,DM,p['brick']);flat(s,'x',N,X0,X1,DM,UM-.25,p['brick'].k(1.05))
    s.quad((E0,A,CE),(X1,A,CE),(X1,A,G-.02),(E0,A,G-.02),p['brick'])
    mid=(W1+E0)/2;rail(s,(W1+.02,A,G),(W1+.02,B,UM),rail_m);rail(s,(E0-.02,A,UP),(E0-.02,B,UM),rail_m);rail(s,(X0,A-.03,UP),(W1-.1,A-.03,UP),rail_m,posts=False);rail(s,(X1,A+.05,G),(X1,HN-.05,G),rail_m);rail(s,(mid,A,G+.1),(mid,B,DM+.1),M(40,42,44),.5,.8,posts=False)
    # the window half way up, with the rain's light in it
    s.quad((X0-.02,-3.45,UM+1.15),(X0-.02,-2.55,UM+1.15),(X0-.02,-2.55,UM+2.35),(X0-.02,-3.45,UM+2.35),M(58,84,92,1));[s.box(X0-.02,a,UM+1.15,X0+.04,a+.05,UM+2.35,wood,ink=False) for a in (-3.47,-3.02,-2.58)];[s.box(X0-.02,-3.5,z,X0+(.05 if z<3.5 else .12),-2.5,z+.05,wood,ink=False) for z in (UM+1.12,UM+1.75,UM+2.33)]
    s.lamp((X0+.5,-3.0,UM+1.9),3.6,(104,150,168),2.0)
    # dirt
    for x,z,w,h in ((-15.9,6.2,1.4,1.7),(-13.9,5.6,.9,1.1),(-11.8,3.2,1.2,1.3),(-9.0,3.2,1.5,.8)): run(s,'x',S+.008,x,w,z,h,damp,q)
    for x,z,w,h in ((-11.5,3.2,1.6,1.2),(-8.6,3.2,1.1,1.5)): run(s,'x',HN-.008,x,w,z,h,damp,q)
    for x,z,r,d in ((-10.2,2.2,.4,3),(-8.1,2.5,.32,5),(-15.3,4.9,.5,6)): patch(s,'x',S+.01,x,z,r,p['brick'].k(1.05),d)
    for y,z,r,d in ((-4.9,3.6,.45,8),(-6.2,5.2,.35,9),(-3.0,5.4,.5,12)): patch(s,'y',X1-.01,y,z,r,p['brick'].k(1.05),d)
    patch(s,'x',HN-.01,-9.9,2.3,.45,p['brick'].k(1.05),11);run(s,'x',N-.008,X0+.3,3.0,2.0,2.2,damp,q);run(s,'x',N-.009,-15.6,2.2,6.2,1.8,damp,q)
    for i in range(16): blob(s,q.uniform(-12.2,-7.3),q.uniform(-8.2,-5.8),q.uniform(.12,.4),M(36,33,28).k(q.uniform(.8,1.2)),G+.006+.0004*i,300+i,ry=q.uniform(.1,.3))
    blob(s,-7.6,-7.0,.75,M(34,37,36),G+.012,330,ry=.5)
    for i in range(9):
        with s.at(mv(q.uniform(-12,-7.4),q.choice([q.uniform(-8.4,-7.9),q.uniform(-6.1,-5.7)]),G+.015)@rotz(q.uniform(0,3))): a,b=q.uniform(.06,.16),q.uniform(.05,.11);s.quad((-a,-b,0),(a,-b,.01),(a*.8,b,.02),(-a,b,0),p['sheet'].k(q.uniform(.5,.9)))
    # other people's doors, the letter boxes, the board with the rules, a coat of somebody's, a broken pram
    shutdoor(s,'x',HN,-11.2,G,.95,2.15,M(44,36,30),wood,-1);shutdoor(s,'x',S,-11.3,G,.95,2.15,M(38,42,40),wood,1);shutdoor(s,'y',X0,-8.4,UP,.95,2.15,M(44,36,30),wood,1)
    for i in range(6): a=-9.7+.36*(i%3);z=G+1.35+.3*(i//3);s.box(a,S,z,a+.33,S+.12,z+.27,iron.k(1.3 if i!=4 else .9),ink=False);s.box(a+.06,S+.12,z+.17,a+.27,S+.128,z+.2,p['soot'],ink=False);i in (1,5) and s.box(a+.1,S+.1,z+.12,a+.22,S+.2,z+.19,p['sheet'],ink=False)
    s.box(-9.0,HN-.03,G+1.45,-8.3,HN,G+2.35,M(28,26,24),ink=False);s.box(-8.94,HN-.04,G+1.5,-8.36,HN-.03,G+2.3,p['sheet'].k(.8),ink=False);[s.box(-8.88,HN-.045,G+1.6+.1*i,-8.88+q.uniform(.25,.46),HN-.04,G+1.63+.1*i,M(40,36,32),ink=False) for i in range(6)]
    with s.at(mv(-7.45,-5.78,G)@rotz(.15)):
        s.hexa([(-.3,-.2,.35),(.3,-.2,.35),(.3,.2,.35),(-.3,.2,.35),(-.42,-.25,.75),(.42,-.25,.75),(.42,.25,.75),(-.42,.25,.75)],M(40,38,42));s.tube((.4,-.2,.7),(.75,-.2,1.0),.02,iron);s.tube((.4,.2,.7),(.75,.2,1.0),.02,iron);s.tube((.75,-.2,1.0),(.75,.2,1.0),.025,wood)
        for x,y in ((-.28,-.24),(.28,-.24),(-.28,.24)):
            with s.at(mv(x,y,.17)@rotx(math.pi/2)): s.cyl(0,0,-.02,.02,.17,iron.k(1.2),n=10)
    block(-7.95,-6.05,-6.85,-5.45,G,G+1.0)
    for i,(x,y) in enumerate(((-12.1,-8.3),(-11.75,-8.35))):
        for k in range(3-i): s.box(x-.16,y-.13,G+.16*k,x+.16,y+.13,G+.16*k+.15,M(58,46,34).k(.8+.12*k))
    block(-12.3,-8.55,-11.55,-8.15,G,G+.5)
    # lights: one bulb in the hall, one over the top landing, and a weak one on the way down
    bulb(s,-9.6,-7.0,T,.55,4.6,2.9);bulb(s,-14.4,-7.8,6.25,.3,5.4,2.6);bulb(s,-13.3,-2.75,UM-.25,.5,4.8,2.9,(226,160,84))
    return s
# ---- Edda's room: poor, warm, and the only tidy place in the street
def room():
    s=Scene();p=paints(s);q=random.Random(19);Z=UP;T=6.25;wood,dark,iron,brass=p['wood'],p['dark'],p['iron'],p['brass'];wp=p['paper'];warm=M(84,62,42);cloth=M(96,90,74);rug=M(68,37,33)
    wins=[-16+(i+.5)*19.2/11 for i in range(4,8)];ww=.37;z0,z1=4.349,5.704
    level(s,R0,S,HX,RN,Z,p['boards']);level(s,R0,S,HX,RN,T,p['ceil'])
    flat(s,'x',S,R0,HX,Z,T,wp);flat(s,'x',RN,R0,HX,Z,T,wp);flat(s,'y',R0,S,RN,Z,T,wp,[(E0D,E1D,Z,Z+2.25)]);flat(s,'y',HX,S,RN,Z,T,wp,[(w-ww,w+ww,z0,z1) for w in wins])
    for w in wins: # the depth of each window, its board, and curtains somebody sewed
        for y in (w-ww,w+ww): s.quad((HX,y,z0),(-6.5,y,z0),(-6.5,y,z1),(HX,y,z1),wood)
        level(s,HX,w-ww,-6.5,w+ww,z1,wood);s.box(HX-.16,w-ww-.08,z0-.05,-6.56,w+ww+.08,z0,wood.k(1.2),ink=False);s.tube((HX-.07,w-ww-.22,z1+.1),(HX-.07,w+ww+.22,z1+.1),.018,brass,n=5)
        for sg in (-1,1):
            e=w+sg*(ww+.2);f=w+sg*(ww-.12)
            for k in range(3): a=e+(f-e)*k/3;b=e+(f-e)*(k+1)/3;s.quad((HX-.05-.04*(k%2),a,z0-.35),(HX-.09+.04*(k%2),b,z0-.33),(HX-.09+.04*(k%2),b,z1+.1),(HX-.05-.04*(k%2),a,z1+.1),M(92,52,40).k(.85+.15*(k%2)))
    band(s,'x',S,R0,HX,Z,Z+.16,dark,.03);band(s,'x',RN,R0,HX,Z,Z+.16,dark,-.03);band(s,'y',R0,S,RN,Z,Z+.16,dark,.03,[(E0D-.12,E1D+.12)]);band(s,'y',HX,S,RN,Z,Z+.16,dark,-.03)
    for y in (S,RN): s.box(R0,y-.02,T-.3,HX,y+.02,T-.26,warm,ink=False)
    for x in (-10.6,-8.7): s.box(x-.08,S,T-.16,x+.08,RN,T,dark,ink=False)
    # the rug, and the table set for two
    s.box(-10.6,-6.3,Z,-8.4,-3.9,Z+.012,rug,ink=False);s.box(-10.5,-6.2,Z+.012,-8.5,-4.0,Z+.016,rug.k(1.3),ink=False);s.box(-10.35,-6.05,Z+.016,-8.65,-4.15,Z+.02,rug,ink=False)
    tx,ty=-9.5,-5.1
    with s.at(mv(tx,ty,Z)):
        s.box(-.62,-.45,.74,.62,.45,.79,wood.k(1.25));[s.box(x-.035,y-.035,0,x+.035,y+.035,.74,wood) for x in (-.54,.54) for y in (-.37,.37)];s.box(-.5,-.34,.79,.5,.34,.797,cloth,ink=False)
        for y in (-.2,.2): s.cyl(0 if y<0 else .05,y,.797,.85,.07,M(150,144,126),.12,n=10);s.cyl(0 if y<0 else .05,y,.83,.84,.1,M(132,76,34),n=10);s.box(.19,y-.01,.797,.37,y+.012,.803,M(140,140,136),ink=False)
        s.cyl(-.36,.02,.797,.98,.11,iron.k(1.5),n=9);s.cyl(-.36,.02,.98,1.0,.12,iron.k(1.2),n=9);s.tube((-.36,.02,1.0),(-.36,.02,1.04),.025,brass)
        with s.at(mv(.42,-.24,.8)@rotz(.3)): s.box(-.09,-.065,0,.09,.065,.022,M(112,34,28));s.box(-.082,-.06,.004,.086,.06,.018,p['sheet'],ink=False)   # the little book of numbers
        s.box(.28,-.38,.8,.43,-.368,.812,M(196,150,60),ink=False);s.box(-.12,-.06,.797,.1,.07,.87,M(140,98,56),ink=False)
    block(tx-.62,ty-.45,tx+.62,ty+.45,Z,Z+.8)
    block(tx-.28,ty-.28,tx+.28,ty+.28,Z+1.68,Z+1.98,True)   # the lamp's shade, for the eye
    def seat(x,y,a,m):
        with s.at(mv(x,y,Z)@rotz(a)):
            s.box(-.21,-.2,.42,.21,.22,.47,m);[s.box(u-.02,v-.02,0,u+.02,v+.02,.42,m.k(.8)) for u in (-.18,.18) for v in (-.17,.19)];[s.box(u-.02,-.2,.47,u+.02,-.16,.98,m.k(.9)) for u in (-.18,0,.18)];s.box(-.2,-.21,.9,.2,-.15,1.02,m)
    seat(-9.5,-5.95,0,wood.k(1.1));seat(-9.45,-4.22,math.pi+.25,wood.k(1.1));block(-9.75,-6.2,-9.25,-5.6,Z,Z+.9);block(-9.72,-4.5,-9.2,-3.98,Z,Z+.9)
    # the lamp over it, low, with a green shade
    s.tube((tx,ty,T),(tx,ty,Z+1.92),.01,iron,n=3);s.cyl(tx,ty,Z+1.76,Z+1.93,.27,M(40,82,62),.07,n=12,caps=False);s.ball(tx,ty,Z+1.77,.07,p['amber'],n=7,k=4);s.lamp((tx,ty,Z+1.66),4.9,(246,186,104),3.3)
    # the stove on the back wall, its pipe and the kettle; coal in the bucket, nearly none
    x,y=-11.55,-3.1
    s.box(x-.45,y-.5,Z,x+.5,y+.5,Z+.03,iron.k(1.1),ink=False);s.box(x-.3,y-.36,Z+.18,x+.3,y+.36,Z+.82,iron.k(.9));s.box(x-.35,y-.41,Z+.82,x+.35,y+.41,Z+.88,iron.k(1.2));[s.box(x+u-.03,y+v-.03,Z+.03,x+u+.03,y+v+.03,Z+.18,iron,ink=False) for u in (-.24,.24) for v in (-.3,.3)]
    s.box(x+.3,y-.18,Z+.32,x+.31,y+.18,Z+.6,M(240,110,44,1),ink=False);[s.box(x+.305,y-.2,Z+.34+.08*i,x+.33,y+.2,Z+.365+.08*i,iron,ink=False) for i in range(4)];s.tube((x-.1,y,Z+.88),(x-.1,y,T),.08,iron.k(1.1),n=8)
    s.cyl(x+.1,y+.18,Z+.88,Z+1.06,.12,brass.k(1.1),.09,n=9);s.tube((x+.2,y+.2,Z+.95),(x+.33,y+.24,Z+1.06),.022,brass);s.lamp((x+.9,y,Z+.55),3.2,(244,116,48),2.4);block(x-.55,y-.45,x+.36,y+.45,Z,Z+.9);block(x-.2,y-.1,x,y+.1,Z+.88,T,True)
    s.cyl(x+.15,y-.75,Z,Z+.3,.13,iron.k(1.6),.17,n=10);s.ball(x+.15,y-.75,Z+.2,.1,p['coal'],n=6,k=4);block(x-.05,y-.95,x+.35,y-.55,Z,Z+.34)
    # a dresser with plates
    x,y=-11.0,RN-.24
    s.box(x-.7,y-.22,Z,x+.7,y+.24,Z+.86,warm);[s.box(x+a+.04,y-.235,Z+.1,x+a+.62,y-.22,Z+.56,warm.k(.75),ink=False) for a in (-.68,.02)];[s.box(x+a+.28,y-.26,Z+.68,x+a+.38,y-.22,Z+.71,brass,ink=False) for a in (-.68,.02)];s.box(x-.72,y-.25,Z+.86,x+.72,y+.24,Z+.9,warm.k(1.2))
    for z in (1.3,1.66,2.02): s.box(x-.66,y+.03,Z+z,x+.66,y+.24,Z+z+.03,warm)
    for u in (-.68,.65): s.box(x+u,y+.03,Z+.9,x+u+.03,y+.24,Z+2.1,warm.k(.9),ink=False)
    for i,z in enumerate((1.33,1.33,1.33,1.69,1.69,1.69,1.69)):
        u=-.45+.4*(i%3) if i<3 else -.5+.32*(i-3)
        with s.at(mv(x+u,y+.2,Z+z+.12)@rotx(math.pi/2-.2)): s.cyl(0,0,0,.014,.12 if i!=5 else .1,M(150,148,134) if i%2 else M(104,124,128),n=10)
    for i in range(4): s.cyl(x-.45+.28*i,y+.12,Z+2.05,Z+2.05+.1+.05*(i%2),.06,M(*[(110,70,44),(70,86,70),(120,110,86),(96,60,52)][i]),n=8)
    s.cyl(x+.4,y-.05,Z+.9,Z+1.12,.07,M(60,90,104),.1,n=9);[s.tube((x+.4,y-.05,Z+1.1),(x+.4+.12*math.cos(a),y-.05+.1*math.sin(a),Z+1.34),.008,M(58,74,44),n=3) for a in (0,1.3,2.6,4,5.2)];[s.ball(x+.4+.12*math.cos(a),y-.05+.1*math.sin(a),Z+1.36,.035,M(150,60,48),n=5,k=3) for a in (0,1.3,2.6,4,5.2)]
    block(x-.72,y-.25,x+.72,y+.24,Z,Z+2.1,True)
    # the bed along the front wall, made, with a knitted cover
    x0,x1,y0,y1=-7.95,-6.88,-3.75,-1.72
    s.box(x0,y0,Z+.22,x1,y1,Z+.34,wood);[s.box(x-.04,y-.04,Z,x+.04,y+.04,Z+(.95 if y>-2 else .7),iron.k(1.4),ink=False) for x in (x0,x1) for y in (y0,y1)];[s.tube((x0,y1,Z+z),(x1,y1,Z+z),.022,iron.k(1.4)) for z in (.6,.93)];s.tube((x0,y0,Z+.68),(x1,y0,Z+.68),.022,iron.k(1.4))
    s.box(x0+.03,y0+.05,Z+.34,x1-.03,y1-.04,Z+.5,M(104,98,82))
    c=[M(104,52,42),M(120,96,58),M(62,80,76),M(112,104,86)]
    for i in range(6):
        for j in range(7): a,b=x0-.03+(x1-x0+.02)*i/6,y0+.03+1.5*j/7;s.box(a,b,Z+.5,a+(x1-x0+.02)/6,b+1.5/7,Z+.54+.01*((i+j)%2),c[(i*3+j*2)%4].k(.9+.1*((i*j)%3)),ink=False)
    s.box(x0-.045,y0+.03,Z+.26,x0-.03,y0+1.53,Z+.53,c[0].k(.8),ink=False);s.hexa([(x0+.16,y1-.5,Z+.5),(x1-.16,y1-.5,Z+.5),(x1-.16,y1-.08,Z+.5),(x0+.16,y1-.08,Z+.5),(x0+.24,y1-.42,Z+.66),(x1-.24,y1-.42,Z+.66),(x1-.24,y1-.14,Z+.68),(x0+.24,y1-.14,Z+.68)],M(132,126,108))
    block(x0,y0,x1,y1,Z,Z+.7)
    # a chair by the window with a cushion gone flat, a box with a wireless on it, and slippers
    with s.at(mv(-7.45,-5.0,Z)@rotz(1.35)):
        s.box(-.36,-.34,.16,.36,.36,.44,M(70,62,48));s.box(-.36,-.42,.16,.36,-.24,1.06,M(70,62,48).k(.92));[s.box(u,-.34,.16,u+.12,.34,.62,M(70,62,48).k(.85)) for u in (-.44,.32)];s.box(-.28,-.22,.44,.28,.32,.52,M(106,60,46));[s.box(u-.03,v-.03,0,u+.03,v+.03,.16,dark,ink=False) for u in (-.36,.36) for v in (-.34,.3)]
    block(-7.9,-5.4,-6.95,-4.55,Z,Z+.9)
    s.box(-7.5,-6.35,Z,-6.92,-5.85,Z+.55,M(60,46,34));s.box(-7.44,-6.32,Z+.55,-6.98,-5.9,Z+.9,M(78,50,32));s.box(-7.45,-6.25,Z+.62,-7.44,-5.97,Z+.84,M(112,90,56),ink=False);s.box(-7.455,-6.16,Z+.58,-7.44,-6.06,Z+.61,p['amber'],ink=False);block(-7.5,-6.38,-6.88,-5.82,Z,Z+.9)
    [s.box(-8.35+u,-3.0,Z,-8.25+u,-2.74,Z+.06,M(110,64,48),ink=False) for u in (0,.15)]
    # by the door: the watchman's coat and cap on their nails, boots on a newspaper
    hx=R0+.02;y=-6.35
    s.box(hx,-6.9,Z+1.72,hx+.03,-5.5,Z+1.82,wood,ink=False);[s.tube((hx+.03,b,Z+1.76),(hx+.11,b,Z+1.8),.012,brass,n=4) for b in (-6.75,-6.35,-5.95,-5.6)]
    s.hexa([(hx,y-.3,Z+.62),(hx+.2,y-.3,Z+.6),(hx+.22,y+.3,Z+.6),(hx,y+.3,Z+.62),(hx,y-.16,Z+1.72),(hx+.12,y-.14,Z+1.7),(hx+.12,y+.14,Z+1.7),(hx,y+.16,Z+1.72)],M(44,50,62));[s.box(hx+.17,y-.02,Z+.85+.2*i,hx+.2,y+.02,Z+.89+.2*i,brass,ink=False) for i in range(4)];[s.tube((hx+.09,y+u*.2,Z+1.6),(hx+.12,y+u*.33,Z+.95),.055,M(40,46,58),n=6) for u in (-1,1)]
    s.cyl(hx+.13,-5.95,Z+1.74,Z+1.86,.13,M(40,46,58),.14,n=10);s.box(hx+.2,-6.05,Z+1.73,hx+.32,-5.85,Z+1.75,p['soot'],ink=False);s.hexa([(hx,-5.72,Z+1.2),(hx+.05,-5.72,Z+1.18),(hx+.05,-5.48,Z+1.18),(hx,-5.48,Z+1.2),(hx,-5.63,Z+1.78),(hx+.04,-5.63,Z+1.78),(hx+.04,-5.57,Z+1.78),(hx,-5.57,Z+1.78)],M(112,58,46))
    s.box(R0+.05,-6.7,Z,R0+.45,-6.05,Z+.008,p['sheet'].k(.75),ink=False)
    for y in (-6.52,-6.28): s.box(R0+.1,y-.05,Z+.008,R0+.38,y+.05,Z+.1,p['soot'].k(1.5));s.box(R0+.1,y-.05,Z+.1,R0+.22,y+.05,Z+.34,p['soot'].k(1.5))
    # the south wall: a shelf of books and tins, a clock, two pictures, and all the numbers Edda ever liked
    Y=S+.01
    s.box(-10.9,S,Z+1.45,-9.3,S+.24,Z+1.49,wood);x=-10.85
    while x<-10.0: w=q.uniform(.03,.07);h=q.uniform(.17,.27);s.box(x,S+.03,Z+1.49,x+w,S+.2,Z+1.49+h,M(*q.choice([(92,46,38),(54,66,60),(104,88,58),(60,52,70),(82,74,60)])),ink=False);x+=w+.004
    for i in range(3): s.cyl(-9.85+.2*i,S+.12,Z+1.49,Z+1.66,.07,M(*[(120,52,40),(66,92,84),(128,100,56)][i]),n=9)
    with s.at(mv(-8.6,Y,Z+1.95)@rotx(math.pi/2)): s.cyl(0,0,-.07,0,.2,wood.k(1.2),n=14);s.cyl(0,0,-.085,-.07,.165,M(150,142,118),n=14)
    s.box(-8.607,Y+.085,Z+1.95,-8.593,Y+.09,Z+2.07,p['soot'],ink=False);s.box(-8.6,Y+.085,Z+1.943,-8.51,Y+.09,Z+1.957,p['soot'],ink=False)
    for x,z,w,h,m in ((-7.75,1.5,.5,.38,M(86,92,76)),(-11.75,1.5,.36,.46,M(96,80,62))): s.box(x,S,Z+z,x+w,S+.03,Z+z+h,brass.k(.7),ink=False);s.box(x+.04,S+.03,Z+z+.04,x+w-.04,S+.035,Z+z+h-.04,m,ink=False);s.tri((x+.06,S+.037,Z+z+.05),(x+w-.06,S+.037,Z+z+.05),(x+w*.5,S+.037,Z+z+h*.6),m.k(.6))
    for i in range(7): a=-8.05+.19*(i%4)+q.uniform(-.02,.02);z=Z+(1.02 if i<4 else 1.27);s.box(a,S,z,a+.15,S+.006,z+.2,p['sheet'].k(q.uniform(.8,1.1)),ink=False);[s.box(a+.02,S+.006,z+.03+.045*j,a+q.uniform(.08,.13),S+.008,z+.045+.045*j,M(52,48,58),ink=False) for j in range(4)]
    # a line with two socks and a cloth over the stove, a crack in the ceiling, a leak with its pan, paper come off
    s.tube((-11.9,-2.1,Z+2.12),(-11.9,-4.6,Z+2.16),.006,p['sheet'],n=3);[s.box(-11.93,y,Z+2.13-h,-11.87,y+w,Z+2.14,m,ink=False) for y,w,h,m in ((-4.3,.1,.3,M(90,88,80)),(-4.14,.1,.28,M(90,88,80)),(-2.9,.42,.4,M(112,104,88)),(-2.4,.09,.26,M(104,60,48)))]
    for a,b,r,d in (('x',-11.6,.3,41),('x',-7.2,.25,42)): patch(s,'x',S+.006,b,Z+2.35,r,p['plaster'],d)
    patch(s,'x',RN-.006,-8.4,Z+2.3,.42,p['plaster'],43);run(s,'x',RN-.008,-9.2,1.5,T-.02,.8,M(50,42,30),q);run(s,'y',R0+.006,-5.3,1.2,T-.02,.7,M(50,42,30),q)
    s.cyl(-8.9,-2.35,Z,Z+.1,.15,M(90,92,88),.19,n=11);s.cyl(-8.9,-2.35,Z+.07,Z+.075,.17,M(70,86,88),n=11);block(-9.08,-2.53,-8.72,-2.17,Z,Z+.34)
    return s
# ---- the coal cellar
def cellar():
    s=Scene();p=paints(s);q=random.Random(29);Z=CE;T=CT;brick,floor,wood,dark,iron,mould,earth,coal=p['brick'],p['floor'],p['wood'],p['dark'],p['iron'],p['mould'],p['earth'],p['coal'];fl=M(44,41,36,surf=p['tiles'].surf)
    level(s,X0,CS,CX,A,Z,fl);level(s,X0,CS,CX,A,T,dark.k(.8))
    flat(s,'x',CS,X0,CX,Z,T,brick);flat(s,'y',X0,CS,A,Z,T,brick);hole=[(TX-1.55,TX+1.55,Z,Z+2.1)]
    flat(s,'x',A,X0,CX,Z,T,brick,[(X0,W1,Z,T),*hole]);flat(s,'y',CX,CS,A,Z,T,brick,[(-13.3,-12.1,-1.55,-.55)])
    for x in np.arange(X0+.55,CX,.95): s.box(x-.07,CS,T-.24,x+.07,A,T,wood.k(.85+.1*((int(x*10))%3)),ink=False)
    s.box(X0,-10.95,T-.52,CX,-10.67,T-.22,wood.k(.9))
    for x in (X0,CX): s.box(x-.02,-11.1,Z,x+(.34 if x==X0 else -.34),-10.52,T-.5,brick.k(1.12))   # piers that carry the beam
    block(X0,-11.1,X0+.34,-10.52,Z,T,True);block(CX-.34,-11.1,CX,-10.52,Z,T,True)
    # the hole he dug from the other side: what is left of the wall round it, and its bricks on the floor
    N=9;arch=[(math.cos(math.pi*i/(2*N))*1.28,math.sin(math.pi*i/(2*N))*1.98) for i in range(N+1)]
    for sg in (-1,1):
        edge=[(1.55,min(2.1,1.05*i)) if i<3 else (1.55*(N-i)/(N-2),2.1) for i in range(N+1)]
        for i in range(N): j=q.uniform(-.07,.07);s.quad((TX+sg*arch[i][0],A+.01,Z+arch[i][1]),(TX+sg*edge[i][0],A+.01,Z+edge[i][1]),(TX+sg*edge[i+1][0],A+.01,Z+edge[i+1][1]),(TX+sg*arch[i+1][0],A+.01,Z+arch[i+1][1]),brick.k(.82+j))
    for i in range(38):
        a=q.choice([-1,1])*q.uniform(.9,2.2) if i<28 else q.uniform(-.9,.9);b=q.uniform(-.75,-.03) if i<28 else q.uniform(-.5,-.1)
        with s.at(mv(min(CX-.2,TX+a),A+b,Z+(.05 if i>=28 else q.uniform(.04,.28)*(1 if b>-.35 else .4)))@rotz(q.uniform(0,3))@rotx(q.uniform(-.4,.4) if i<28 else 0)): s.box(-.12,-.06,-.04,.12,.06,.04,brick.k(q.uniform(.9,1.4)).w(surf=0))
    for i in range(16): a=q.choice([-1,1])*q.uniform(1.15,1.9);s.ball(min(CX-.2,TX+a),A+q.uniform(-.45,0),Z+.06,q.uniform(.1,.24),earth.k(q.uniform(.8,1.2)),n=6,k=4)
    blob(s,TX,A-.55,1.3,M(42,36,28),Z+.008,50,ry=.7)
    # the coal: a pen of boards in the corner under the chute
    bx,by=-8.5,-12.35
    for z in (.02,.3,.58,.86): s.box(bx,by-.05,Z+z,CX-.95,by,Z+z+.25,wood.k(q.uniform(.75,1.1)));s.box(bx-.05,CS,Z+z,bx,by,Z+z+.25,wood.k(q.uniform(.75,1.1)))
    for x,y in ((bx-.02,by-.02),(CX-.95,by-.02)): s.box(x-.06,y-.06,Z,x+.06,y+.06,Z+1.25,wood)
    hq=random.Random(4)
    for i in range(150):
        a=hq.uniform(bx+.15,CX-.15);b=hq.uniform(CS+.12,by-.15);h=max(0,1.15-.5*abs(a-(CX-.5))-.42*abs(b+13.4));r=hq.uniform(.09,.2);s.ball(a,b,Z+h*hq.uniform(.75,1)+.04,r,coal.k(hq.uniform(.8,1.7)),n=5,k=4)
    for i in range(22): a=hq.uniform(CX-1.3,CX-.3);b=hq.uniform(by-.1,by+.75);s.ball(a,b,Z+.05,hq.uniform(.05,.12),coal.k(hq.uniform(.9,1.6)),n=5,k=3)
    block(bx-.05,CS,CX,by,Z,Z+1.15)
    # the chute up to the pavement: the only light from outside
    y0,y1=-13.3,-12.1
    s.quad((CX,y0,-1.55),(CX,y1,-1.55),(-5.1,y1,.1),(-5.1,y0,.1),iron.k(.45));s.quad((CX,y0,-.55),(CX,y1,-.55),(-5.1,y1,.12),(-5.1,y0,.12),brick.k(.45))
    for y in (y0,y1): s.tri((CX,y,-1.55),(-5.1,y,.1),(CX,y,-.55),brick.k(.4))
    s.quad((-5.45,y0,-.55),(-5.45,y1,-.55),(-5.45,y1,.1),(-5.45,y0,.1),M(34,44,48));[s.box(-5.55,y0+.2*i,-.6,-5.5,y0+.03+.2*i,.1,iron,ink=False) for i in range(1,6)]
    s.lamp((CX-.9,-12.7,-.95),5.4,(118,164,180),2.6);s.lamp((CX-1.5,-12.0,-.9),4.4,(118,164,180),1.9)
    # the copper where the house does its washing, still warm
    x,y=-15.35,-13.5
    s.box(x-.75,y-.75,Z,x+.75,y+.75,Z+.95,brick.k(1.15));s.cyl(x,y,Z+.95,Z+1.05,.55,M(112,70,44),.58,n=12);s.cyl(x,y,Z+1.0,Z+1.02,.5,M(60,70,70),n=12);s.box(x+.75,y-.22,Z+.16,x+.77,y+.22,Z+.5,M(240,104,42,1),ink=False);[s.box(x+.77,y-.24,Z+.18+.09*i,x+.79,y+.24,Z+.2+.09*i,iron,ink=False) for i in range(4)]
    s.tube((x-.3,y-.3,Z+.95),(x-.3,y-.3,T),.1,iron.k(1.1),n=8);s.lamp((x+1.5,y,Z+.6),3.9,(244,112,46),2.4);block(x-.8,y-.8,x+.8,y+.8,Z,Z+1.05);block(x-.4,y-.4,x-.2,y-.2,Z+1.0,T,True)
    with s.at(mv(-14.05,-14.25,Z)): s.cyl(0,0,0,.5,.3,wood.k(1.1),.34,n=10);s.cyl(0,0,.1,.14,.325,iron,n=10);s.cyl(0,0,.36,.4,.345,iron,n=10);s.cyl(0,0,.44,.45,.31,M(56,64,62),n=10)
    block(-14.4,-14.6,-13.7,-13.9,Z,Z+.55)
    # shelves along the south wall, jars and tins; a bench with a vice
    for z in (.5,1.0,1.5): s.box(-13.2,CS,Z+z,-10.9,CS+.34,Z+z+.04,wood)
    for x in (-13.2,-12.05,-10.95): s.box(x,CS,Z,x+.05,CS+.34,Z+1.9,wood.k(.8))
    for z in (.54,1.04,1.54):
        x=-13.05
        while x<-11.1:
            w=q.uniform(.05,.1);h=q.uniform(.12,.3)
            if q.random()<.72: s.cyl(x,CS+.17,Z+z,Z+z+h,w,M(*q.choice([(60,76,60),(84,66,44),(60,62,58),(96,92,78),(70,40,32)])),w*q.uniform(.6,1),n=7)
            x+=q.uniform(.2,.34)
    block(-13.25,CS,-10.85,CS+.36,Z,Z+1.9)
    # pipes, a tap that drips, wet, mould, soot over the copper
    for y,z in ((-14.3,T-.3),(-14.05,T-.34)): s.tube((X0,y,z),(CX,y,z),.055,M(62,46,36),n=6)
    s.tube((X0+.12,-9.3,T),(X0+.12,-9.3,Z+.2),.06,M(62,46,36),n=6);s.tube((X0+.12,-9.3,Z+.75),(X0+.34,-9.3,Z+.75),.03,p['brass'],n=5);s.cyl(X0+.38,-9.3,Z,Z+.3,.15,M(58,60,56),.18,n=9);block(X0,-9.55,X0+.6,-9.05,Z,Z+.34)
    blob(s,-15.5,-9.2,.95,M(32,36,34),Z+.012,61,ry=.7);blob(s,-15.55,-9.25,.6,M(44,54,54),Z+.014,62,ry=.45);blob(s,-10.4,-13.2,.8,M(32,36,34),Z+.012,63,ry=.45);blob(s,-7.7,-11.5,1.0,M(26,26,26),Z+.011,64,ry=.55)
    for x,w,h in ((-15.9,2.0,1.6),(-10.6,1.8,1.9),(-8.4,1.5,1.2)): run(s,'x',CS+.01,x,w,T-.05,h,mould,q)
    for y,w,h in ((-13.9,1.1,1.0),(-10.2,1.9,1.8),(-8.9,.9,1.3)): run(s,'y',X0+.01,y,w,T-.05,h,mould,q)
    for y,w,h in ((-11.9,.7,1.5),(-10.4,2.1,1.7),(-8.2,1.0,1.1)): run(s,'y',CX-.01,y,w,T-.05,h,mould,q)
    run(s,'x',A-.01,-14.2,2.2,T-.05,1.6,mould,q);run(s,'x',A-.01,-11.4,1.5,T-.05,1.1,mould,q)
    for i in range(6): patch(s,'x',CS+.012+.002*i,-15.4+q.uniform(-.5,.5),Z+1.5+.2*i,q.uniform(.3,.5),p['soot'].k(q.uniform(.9,1.3)),80+i)
    for axis,at,a,z,r,d in (('x',A-.012,-12.8,Z+1.5,.4,90),('y',CX-.012,-9.4,Z+1.6,.42,91),('y',X0+.012,-11.9,Z+1.4,.45,92)): patch(s,axis,at,a,z,r,M(58,46,36),d)
    def foot(axis,at,a0,a1,out):
        a=a0
        while a<a1: w=min(q.uniform(.3,.8),a1-a);h0,h1=q.uniform(.2,.6),q.uniform(.2,.6);P=(lambda a,z:(a,at+out,z)) if axis=='x' else (lambda a,z:(at+out,a,z));s.quad(P(a,Z),P(a+w,Z),P(a+w,Z+h1),P(a,Z+h0),mould.k(.9));a+=w
    foot('x',CS,X0,CX,.008);foot('y',X0,CS,A,.008);foot('y',CX,CS,A,-.008);foot('x',A,W1,TX-1.6,-.008)
    for i in range(30): blob(s,q.uniform(-16,-6.6),q.uniform(-13.8,-7.3),q.uniform(.1,.45),M(34,31,27).k(q.uniform(.75,1.2)),Z+.003+.0002*i,400+i,ry=q.uniform(.08,.3))
    # the broken things of six floors: a bicycle frame, a bedstead, a chair on its side
    with s.at(mv(-13.3,-7.12,Z)):
        for x in (-.55,.55):
            with s.at(mv(x,-.05,.34)@rotx(1.45)): s.cyl(0,0,-.012,.012,.33,iron.k(1.3),n=14);s.cyl(0,0,-.014,.014,.29,brick.k(.8).w(surf=0),n=14)
        for a,b in (((-.55,-.08,.34),(-.2,-.1,.82)),((-.2,-.1,.82),(.4,-.1,.84)),((.4,-.1,.84),(.55,-.08,.34)),((-.05,-.1,.36),(-.2,-.1,.82)),((-.05,-.1,.36),(.4,-.1,.84)),((-.55,-.08,.34),(-.05,-.1,.36)),((.4,-.1,.84),(.38,-.1,1.0)),((.3,-.3,1.0),(.45,.05,1.0))): s.tube(a,b,.02,M(86,40,34),n=5)
    block(-14.25,-7.4,-12.4,A,Z,Z+.9)
    with s.at(mv(-11.3,-7.08,Z)@rotx(-.12)):
        for x in (-.6,.6): s.tube((x,-.12,0),(x,-.02,1.25),.03,iron.k(1.2))
        for i in range(6): s.tube((-.6+.24*i,-.1,.25),(-.6+.24*i,-.04,1.1),.014,iron.k(1.2),n=4)
        for z in (.25,1.1): s.tube((-.6,-.12+.07*z,z),(.6,-.12+.07*z,z),.024,iron.k(1.2))
    block(-12.0,-7.35,-10.6,A,Z,Z+1.2)
    bulb(s,-14.9,-8.0,T,.45,5.0,2.8,(226,160,84))
    return s
# ---- from the cellar down to the den
def hole():
    s=Scene();p=paints(s);earth=p['earth'];fl=M(46,40,32,surf=earth.surf);wood=p['wood'];n=9;K=8;q=random.Random(7)
    def ring(i):
        z=random.Random(700+i);t=i/K;y=A+(DN-A)*t;base=CE+(DE-CE)*t;g=[]
        for a in range(n+1):
            th=math.pi*a/n;w=(1.36+.26*t)*(1+z.uniform(-.07,.07));g.append((TX-math.cos(th)*w,y,base+max(0,math.sin(th))*w*1.46+(0 if a in (0,n) else z.uniform(-.06,.06))))
        return g
    for i in range(K):
        P,Q=ring(i),ring(i+1);z=random.Random(i)
        for a in range(n): j=z.uniform(.84,1.14);s.tri(P[a],Q[a],Q[a+1],earth.k(j));s.tri(P[a],Q[a+1],P[a+1],earth.k(j*z.uniform(.92,1.08)))
        s.quad(P[0],Q[0],Q[n],P[n],fl)
    for t in (.18,.72): # props he set, and a board over them
        y=A+(DN-A)*t;b=CE+(DE-CE)*t
        for sg in (-1,1): s.box(TX+sg*1.14-.08,y-.09,b-.05,TX+sg*1.14+.08,y+.09,b+1.72,wood)
        s.box(TX-1.3,y-.11,b+1.72,TX+1.3,y+.11,b+1.9,wood.k(1.1))
    for i in range(14): t=q.random();s.ball(TX+q.choice([-1,1])*q.uniform(.95,1.2),A+(DN-A)*t,CE+(DE-CE)*t+.05,q.uniform(.07,.17),earth.k(q.uniform(.8,1.2)),n=6,k=4)
    for i in range(7): t=q.uniform(.1,.95);x=TX+q.uniform(-.8,.8);z=CE+(DE-CE)*t+1.95;y=A+(DN-A)*t;s.tube((x,y,z),(x+q.uniform(-.1,.1),y,z-q.uniform(.15,.4)),.01,M(40,33,26),n=3)
    # an oil lamp on the second prop
    y=A+(DN-A)*.72;b=CE+(DE-CE)*.72;x=TX+1.0
    s.box(x-.06,y-.06,b+1.2,x+.06,y+.06,b+1.36,p['amber'],ink=False);s.box(x-.08,y-.08,b+1.36,x+.08,y+.08,b+1.41,p['iron'],ink=False);s.box(x-.08,y-.08,b+1.15,x+.08,y+.08,b+1.2,p['iron'],ink=False);s.tube((x,y,b+1.41),(x+.1,y,b+1.62),.01,p['iron'],n=3);s.lamp((x-.25,y,b+1.25),3.8,(244,164,80),2.6)
    return s
# ---- from the den up to the pavement: the ladder's own shaft, open to the rain
def shaft():
    s=Scene();p=paints(s);x0,y0,x1,y1=SHAFT;z0,z1=DE+2.4,G;br=M(36,36,36,surf=p['brick'].surf);wood=p['wood'];rust=M(50,37,29)
    for axis,at,a,b in (('x',y0,x0,x1),('x',y1,x0,x1),('y',x0,y0,y1),('y',x1,y0,y1)): flat(s,axis,at,a,b,z0,z1,br)
    for a,b,c,d in ((x0-.1,y0-.1,x0,y1+.1),(x1,y0-.1,x1+.1,y1+.1),(x0-.1,y0-.1,x1+.1,y0),(x0-.1,y1,x1+.1,y1+.1)): s.box(a,b,z0-.08,c,d,z0+.12,rust,ink=False)
    q=random.Random(3);run(s,'x',y0+.006,x0+.1,1.0,G-.1,1.2,p['mould'],q);run(s,'y',x0+.006,y0+.1,1.0,G-.1,1.0,p['mould'],q);run(s,'y',x1-.006,y0+.1,1.0,G-.1,1.3,p['mould'],q)
    for x in (-.24,.24): s.box(HX0+x-.04,HY0+.3,DE,HX0+x+.04,HY0+.38,G+.02,wood)
    k=0
    while DE+.3+.34*k<G: s.box(HX0-.24,HY0+.3,DE+.3+.34*k,HX0+.24,HY0+.36,DE+.36+.34*k,wood.k(1.15),ink=False);k+=1
    s.lamp((HX0,HY0-.1,-.9),4.4,(110,170,200),3.2,(0,0,-1),.5,1.0);s.lamp((HX0,HY0-.1,-3.0),2.6,(110,170,200),1.5)
    return s
def patch_of_den(s): # what is seen of his floor from over the hatch
    s.quad((HX0-1.3,HY0-1.3,DE),(HX0+1.3,HY0-1.3,DE),(HX0+1.3,HY0+1.3,DE),(HX0-1.3,HY0+1.3,DE),M(62,50,36))
def front(s): leaf(s,1.5,2.48,M(40,50,42),M(96,76,44),M(96,82,50))
def eddas(s): leaf(s,1.3,2.23,M(64,46,34),M(110,86,48))
def lantern(s): # stands on a crate beside the man in the cellar
    i=M(34,38,42);s.box(-.08,-.08,0,.08,.08,.04,i,ink=False);s.box(-.06,-.06,.04,.06,.06,.2,M(255,208,124,1),ink=False);[s.box(x-.01,y-.01,.04,x+.01,y+.01,.2,i,ink=False) for x in (-.07,.07) for y in (-.07,.07)];s.hexa([(-.085,-.085,.2),(.085,-.085,.2),(.085,.085,.2),(-.085,.085,.2),(-.03,-.03,.28),(.03,-.03,.28),(.03,.03,.28),(-.03,.03,.28)],i);s.tube((-.06,0,.26),(0,0,.38),.008,i,n=3);s.tube((.06,0,.26),(0,0,.38),.008,i,n=3)
PROPS=dict(door_front=front,door_edda=eddas,lantern=lantern,den_patch=patch_of_den)
