"""What moves, or stands there one night only: each around its own origin, y to the north, in meters."""
from street import *
from city import shaft
wood=M(52,43,33);iron=M(32,32,31);rust=M(62,46,36);soot=M(15,15,15);brick=M(44,38,34);earth=M(44,38,30);amber=M(240,180,92,1);red=M(236,48,34,1);glass=M(17,21,21)
def scene(f):
    s=Scene();f(s);return s
def cam_head(s): # hung at its neck, looking along -y
    case=M(82,82,74);s.box(-.23,-.58,-.04,.23,.52,.4,case);s.box(-.28,-.78,.4,.28,.35,.45,case.k(.8));s.box(-.17,.52,.03,.17,.63,.33,iron);s.box(-.235,-.3,-.03,-.231,.25,.3,rust.k(.8))
    with s.at(mv(0,-.58,.17)@rotx(math.pi/2)): s.cyl(0,0,0,.22,.15,iron,n=10);s.cyl(0,0,.22,.23,.115,M(50,64,62),n=10)
def cam_eye(on):
    return lambda s:s.box(.12,-.62,.28,.19,-.58,.35,red if on else M(70,24,20))
def hut(s): # a watchman's hut, lit, open to the west
    w=M(60,50,38)
    s.box(-1.1,-1.1,0,1.1,1.1,.12,wood);s.box(1.0,-1.1,.12,1.1,1.1,2.3,w);s.box(-1.1,1.0,.12,1.1,1.1,2.3,w);s.box(-1.1,-1.1,.12,1.1,-1.0,2.3,w.k(.9))
    s.hexa([(-1.35,-1.35,2.25),(1.35,-1.35,2.25),(1.35,1.35,2.25),(-1.35,1.35,2.25),(-.2,-.2,2.95),(.2,-.2,2.95),(.2,.2,2.95),(-.2,.2,2.95)],M(40,38,36))
    s.box(.1,-.4,.12,.8,.4,.62,wood);s.box(-.05,-.05,2.0,.1,.1,2.2,amber);s.cyl(-.6,.7,.12,.7,.22,iron,n=8);s.box(-.72,.58,.3,-.55,.78,.5,M(240,110,44,1))
    for z in (.6,1.2,1.8): s.box(1.08,-1.12,z,1.13,1.12,z+.05,w.k(.6))
def rocks(s,q,n,w,d,h,at=(0,0)): # a heap, highest in the middle
    for i in range(n):
        a=q.uniform(0,6.283);r=math.sqrt(q.random());x,y=math.cos(a)*r*w,math.sin(a)*r*d;k=q.uniform(.22,.52)
        with s.at(mv(at[0]+x,at[1]+y,max(.08,h*(1-r**1.6)*q.uniform(.55,1)))@rotz(q.uniform(0,3))@rotx(q.uniform(-.7,.7))@roty(q.uniform(-.6,.6))): s.box(-k,-k*.75,-k*.6,k,k*.75,k*.6,(earth if i%3 else brick).k(q.uniform(.7,1.2)))
def propped(s): # the mouth of a dig at the gate, its roof on props, open to the south
    q=random.Random(11)
    for x in (-1.75,1.75): rocks(s,q,26,.75,1.5,1.9,(x,.4))
    rocks(s,q,30,2.0,.7,2.3,(0,1.9))
    with s.at(mv(0,.6,2.35)): s.box(-2.2,-1.5,0,2.2,1.6,.3,earth.k(.8))
    for i in range(26):
        k=q.uniform(.2,.42)
        with s.at(mv(q.uniform(-2.0,2.0),q.uniform(-1.2,1.6),2.75+q.uniform(-.05,.3))@rotz(q.uniform(0,3))@rotx(q.uniform(-.5,.5))): s.box(-k,-k*.8,-k*.5,k,k*.8,k*.5,(earth if i%3 else brick).k(q.uniform(.7,1.2)))
    for x in (-1.15,1.15):
        for y in (-.75,.6): s.box(x-.09,y-.09,0,x+.09,y+.09,2.2,wood)
    for y in (-.75,.6): s.box(-1.5,y-.1,2.18,1.5,y+.1,2.38,wood.k(1.1))
def rockfall(s): # the same, come down
    q=random.Random(12);rocks(s,q,95,2.5,1.75,1.75,(0,.4))
    for x,y,z,a,b in ((-1.3,-.7,.5,.5,-.6),(1.0,-.9,.45,2.5,-.5),(.1,-.4,1.2,1.3,-.9),(-.4,.3,1.5,3.6,-.5)):
        with s.at(mv(x,y,z)@rotz(a)@roty(b)): s.box(-1.0,-.08,-.08,1.0,.08,.08,wood)
def hatch_open(s): hatch(s,0,0,rust.k(.8),wood,M(236,146,66,1),M(44,44,40).k(.8));shaft(s,0,0,M(236,160,84,1,cover=.2))
def fallen(s): # the pavement gone in, and the oven's glow under it
    q=random.Random(8)
    for i in range(14):
        a=6.283*i/14;b=6.283*(i+1)/14;R=lambda t:1.35+.25*math.sin(t*3+1)+.12*math.sin(t*7);r=.62
        A=(R(a)*math.cos(a),R(a)*.95*math.sin(a),.012);C=(R(b)*math.cos(b),R(b)*.95*math.sin(b),.012);D=(r*R(b)*math.cos(b),r*R(b)*math.sin(b),.006);E=(r*R(a)*math.cos(a),r*R(a)*math.sin(a),.006);s.quad(A,C,D,E,earth.k(q.uniform(.6,.9)));s.tri(E,D,(0,0,.004),M(150,66,26,1) if i%3 else M(90,42,22,1))
    for i in range(34):
        a=q.uniform(0,6.283);r=q.uniform(.95,1.7)
        with s.at(mv(r*math.cos(a),r*math.sin(a),.05)@rotz(q.uniform(0,3))@rotx(q.uniform(-.6,.6))@roty(q.uniform(-.5,.5))): k=q.uniform(.6,1.2);s.box(-.2*k,-.14*k,-.04,.2*k,.14*k,.05,M(52,50,45).k(q.uniform(.7,1.1)) if i%3 else brick.k(1.3))
    for a,h in ((.3,1.1),(2.5,.9),(4.2,1.3)): s.tube((math.cos(a)*1.2,math.sin(a)*1.2,.0),(math.cos(a)*.5,math.sin(a)*.5,h),.05,wood)
def scaffold(s): # a platform before the Works, two posts and a beam
    for x in (-1.6,1.6):
        for y in (-1.2,1.2): s.box(x-.09,y-.09,0,x+.09,y+.09,1.2,wood)
    s.box(-1.8,-1.4,1.2,1.8,1.4,1.32,wood.k(1.1))
    for i in range(5): s.box(-.45,-1.4-.28*(5-i),.0,.45,-1.4-.28*(4-i),.24*i+.12,wood.k(.9))
    for x in (-1.5,1.5): s.box(x-.1,.9,1.32,x+.1,1.1,4.0,wood.k(.8));s.tube((x,1.0,3.3),(x*.55,1.0,4.0),.06,wood.k(.8))
    s.box(-1.9,.88,4.0,1.9,1.12,4.24,wood.k(.8))
    for x in (-1.75,1.75): s.box(x-.03,-1.4,1.32,x+.03,1.2,1.38,wood.k(.7));s.box(x-.03,-1.4,2.2,x+.03,1.2,2.27,wood.k(.7))
def chair(s): # his at the screens, the back to +y... he sits facing north
    s.box(-.27,-.27,.42,.27,.27,.5,wood);s.box(-.27,-.33,.5,.27,-.27,1.1,wood.k(.9))
    for x in (-.22,.22):
        for y in (-.24,.22): s.box(x-.03,y-.03,0,x+.03,y+.03,.42,wood.k(.7))
def stool(s): s.box(-.25,-.25,.38,.25,.25,.45,wood);[s.box(x-.03,y-.03,0,x+.03,y+.03,.38,wood.k(.7)) for x in (-.2,.2) for y in (-.2,.2)]
def smoke(s): # a puff, laid as glass
    s.ball(0,0,0,.5,M(70,70,64,0,cover=.3),n=7,k=5)
def clod(s): s.ball(0,0,0,.09,earth.k(1.2),n=5,k=4)
def spill(s): s.tri((-.1,0,0),(.1,.02,0),(0,.1,.01),M(98,92,76))
def blot(s): # the soft dark under one who stands, as glass
    for r,c in ((.42,.26),(.28,.3)):
        for i in range(12): a=6.2832*i/12;b=6.2832*(i+1)/12;s.tri((0,0,.012+.01*(r<.3)),(r*math.cos(a),r*math.sin(a),.012+.01*(r<.3)),(r*math.cos(b),r*math.sin(b),.012+.01*(r<.3)),M(8,10,9,0,cover=c))
PROPS={f.__name__:f for f in (cam_head,hut,propped,rockfall,hatch_open,fallen,scaffold,chair,stool,smoke,clod,blot)}
PROPS['cam_on']=cam_eye(True);PROPS['cam_off']=cam_eye(False)
