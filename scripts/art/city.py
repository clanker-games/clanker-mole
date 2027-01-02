"""Black rain, second pass: the same corner gone foul. Matthew, 2026-12-30: "it should be more dirty and less picturesc"."""
from street import *
import street as at_street
def shaft(s,x,y,m):
    P=[(x-.6,y-.6,.2),(x+.6,y-.6,.2),(x+.6,y+.6,.2),(x-.6,y+.6,.2),(x-.95,y-.95,2.6),(x+.95,y-.95,2.6),(x+.95,y+.95,2.6),(x-.95,y+.95,2.6)]
    m=m.w(flag=2)
    for z0,z1,c in ((0,.45,1),(.45,.75,.6),(.75,1,.3)):
        q=lambda i,t:tuple(P[i][k]*(1-t)+P[i+4][k]*t for k in range(3))
        for i in range(4): j=(i+1)%4;s.quad(q(i,z0),q(j,z0),q(j,z1),q(i,z1),m.w(cover=m.cover*c))
def blob(s,x,y,r,m,z,seed,ry=None,n=17,jag=.5):
    """An uneven patch lying on the ground."""
    q=random.Random(seed);k=[q.uniform(1-jag,1+jag*.6) for i in range(n)];k=[(k[i-1]+2*k[i]+k[(i+1)%n])/4 for i in range(n)]
    P=[(x+r*k[i]*math.cos(2*math.pi*i/n),y+(ry or r)*k[i]*math.sin(2*math.pi*i/n),z) for i in range(n)]
    for i in range(n): s.tri((x,y,z),P[i],P[(i+1)%n],m)
FACE=0 # 0 whole, 1 going, 2 gone: what anger leaves of a face
def folk(s,x,y,yaw,coat,trouser,skin,hat=None,stoop=.0,scarf=None,bag=None,smoke=False,cap=True):
    """Someone who lives here: face, collar, hands and boots enough to read at 640 by 360. Not a design of anyone. Faces -y before the turn is +y."""
    dk=coat.k(.62);lt=coat.k(1.3);shoe=M(20,18,18);hair=M(34,28,26)
    with s.at(mv(x,y,0)@rotz(yaw)):
        for sx,f in ((-.11,.09),(.11,-.07)):
            s.hexa([(sx-.075,f-.09,.1),(sx+.075,f-.09,.1),(sx+.075,f+.08,.1),(sx-.075,f+.08,.1),(sx-.085,-.09,.5),(sx+.085,-.09,.5),(sx+.085,.09,.5),(sx-.085,.09,.5)],trouser)
            s.hexa([(sx-.085,-.09,.5),(sx+.085,-.09,.5),(sx+.085,.09,.5),(sx-.085,.09,.5),(sx-.1,-.1,.9),(sx+.1,-.1,.9),(sx+.1,.1,.9),(sx-.1,.1,.9)],trouser.k(1.08))
            s.box(sx-.085,f-.13,.0,sx+.085,f+.2,.1,shoe);s.box(sx-.08,f-.11,.1,sx+.08,f+.08,.24,shoe.k(1.4)) # boots
        # coat: skirts parted in front, belt, chest, shoulders
        for sg in (-1,1):
            a,b=(sg*.02,sg*.31);s.hexa([(min(a,b),-.2,.42),(max(a,b),-.2,.42),(max(a,b),.21,.42),(min(a,b),.21,.42),(min(sg*.0,sg*.21),-.14,.98),(max(sg*.0,sg*.21),-.14,.98),(max(sg*.0,sg*.21),.15,.98),(min(sg*.0,sg*.21),.15,.98)],coat if sg>0 else coat.k(.9))
        s.box(-.222,-.152,.95,.222,.162,1.02,dk,ink=False);s.box(-.035,.155,.94,.035,.18,1.03,M(110,92,60),ink=False)
        with s.at(mv(0,0,1.0)@rotx(-stoop)@mv(0,0,-1.0)):
            s.hexa([(-.215,-.145,1.0),(.215,-.145,1.0),(.215,.15,1.0),(-.215,.15,1.0),(-.26,-.15,1.36),(.26,-.15,1.36),(.26,.13,1.36),(-.26,.13,1.36)],coat)
            s.hexa([(-.26,-.15,1.36),(.26,-.15,1.36),(.26,.13,1.36),(-.26,.13,1.36),(-.12,-.1,1.5),(.12,-.1,1.5),(.12,.08,1.5),(-.12,.08,1.5)],coat.k(1.08))
            for sg in (-1,1): # lapels, collar, buttons, pockets
                s.tri((sg*.02,.158,1.08),(sg*.14,.145,1.4),(sg*.035,.15,1.44),lt);s.hexa([(min(sg*.03,sg*.13),-.12,1.44),(max(sg*.03,sg*.13),-.12,1.44),(max(sg*.03,sg*.13),.13,1.42),(min(sg*.03,sg*.13),.13,1.42),(min(sg*.05,sg*.13),-.12,1.55),(max(sg*.05,sg*.13),-.12,1.55),(max(sg*.05,sg*.13),.1,1.5),(min(sg*.05,sg*.13),.1,1.5)],lt)
                s.box(sg*.13-.05,.15,1.06,sg*.13+.05,.165,1.09,dk,ink=False)
            s.tri((-.035,.156,1.44),(.035,.156,1.44),(0,.16,1.24),M(118,112,98))
            for z in (1.06,1.16): s.box(.02,.16,z,.045,.175,z+.025,M(120,104,74),ink=False)
            for sg in (-1,1): # arms with an elbow, cuffs, a hand with a thumb
                sh=(sg*.29,-.01,1.38);el=(sg*.36,-.05,1.12);wr=(sg*.33,.1,.9) 
                if smoke and sg>0: el=(.38,.06,1.14);wr=(.16,.26,1.36)
                s.tube(sh,el,.078,coat.k(.92),n=6);s.tube(el,wr,.066,coat.k(.86),n=6);d=np.array(wr)-np.array(el);d=d/np.linalg.norm(d);w=np.array(wr)
                s.tube(w-d*.02,w+d*.03,.072,dk,n=6);s.tube(w+d*.03,w+d*.11,.043,skin.k(.92),n=5);s.tube(w+d*.10,w+d*.17,.03,skin.k(.8),n=4);s.tube(w+d*.05,w+d*.1+np.array([-sg*.045,.02,0]),.016,skin,n=4)
            # head: jaw, cheeks, brow, nose, ears, sockets, mouth
            if scarf: s.cyl(0,.0,1.45,1.55,.115,scarf,.1,n=8);s.box(.02,.1,1.2,.1,.18,1.47,scarf.k(.9))
            s.cyl(0,-.01,1.46,1.56,.055,skin.k(.8),n=6)
            if FACE==2: # smooth all round, no features at all
                s.hexa([(-.055,-.07,1.55),(.055,-.07,1.55),(.05,.085,1.55),(-.05,.085,1.55),(-.088,-.1,1.65),(.088,-.1,1.65),(.076,.108,1.65),(-.076,.108,1.65)],skin.k(1.02));s.hexa([(-.088,-.1,1.65),(.088,-.1,1.65),(.076,.108,1.65),(-.076,.108,1.65),(-.08,-.1,1.79),(.08,-.1,1.79),(.066,.09,1.79),(-.066,.09,1.79)],skin.k(1.02))
            elif FACE==1: # the shape of a face, and only smudges where the eyes were
                s.hexa([(-.05,-.06,1.545),(.05,-.06,1.545),(.045,.1,1.53),(-.045,.1,1.53),(-.088,-.1,1.64),(.088,-.1,1.64),(.076,.105,1.64),(-.076,.105,1.64)],skin.k(.92))
                s.hexa([(-.088,-.1,1.64),(.088,-.1,1.64),(.076,.105,1.64),(-.076,.105,1.64),(-.08,-.1,1.78),(.08,-.1,1.78),(.068,.09,1.78),(-.068,.09,1.78)],skin)
                s.hexa([(-.018,.1,1.63),(.018,.1,1.63),(.016,.125,1.635),(-.016,.125,1.635),(-.012,.09,1.7),(.012,.09,1.7),(.01,.1,1.7),(-.01,.1,1.7)],skin.k(1.04))
                for sg in (-1,1): s.box(sg*.04-.024,.09,1.672,sg*.04+.024,.106,1.702,skin.k(.7),ink=False)
            else:
                s.hexa([(-.05,-.06,1.545),(.05,-.06,1.545),(.045,.1,1.53),(-.045,.1,1.53),(-.088,-.1,1.64),(.088,-.1,1.64),(.076,.105,1.64),(-.076,.105,1.64)],skin.k(.92))
                s.hexa([(-.088,-.1,1.64),(.088,-.1,1.64),(.076,.105,1.64),(-.076,.105,1.64),(-.08,-.1,1.78),(.08,-.1,1.78),(.068,.09,1.78),(-.068,.09,1.78)],skin)
                s.hexa([(-.018,.1,1.615),(.018,.1,1.615),(.02,.155,1.62),(-.02,.155,1.62),(-.012,.09,1.7),(.012,.09,1.7),(.01,.11,1.7),(-.01,.11,1.7)],skin.k(1.12))
                for sg in (-1,1):
                    s.box(sg*.04-.022,.094,1.675,sg*.04+.022,.108,1.7,M(26,20,20),ink=False);s.box(sg*.04-.03,.09,1.7,sg*.04+.03,.12,1.718,hair,ink=False);s.box(sg*.092-.012,-.02,1.63,sg*.092+.012,.03,1.7,skin.k(.85),ink=False);s.box(sg*.055-.015,.1,1.6,sg*.055+.015,.108,1.655,skin.k(.72),ink=False)
                s.box(-.032,.1,1.578,.032,.11,1.59,M(70,34,32),ink=False)
            s.box(-.092,-.11,1.6,.092,-.03,1.8,hair,ink=False)
            if hat and cap: s.hexa([(-.11,-.13,1.755),(.11,-.13,1.755),(.1,.1,1.745),(-.1,.1,1.745),(-.09,-.13,1.86),(.09,-.13,1.86),(.08,.06,1.82),(-.08,.06,1.82)],hat);s.box(-.085,.08,1.735,.085,.2,1.755,hat.k(.7),ink=False)
            elif hat: s.cyl(0,.0,1.755,1.775,.2,hat,ink=False,n=10);s.cyl(0,-.01,1.775,1.9,.115,hat,.1,n=9);s.cyl(0,-.01,1.775,1.805,.12,hat.k(.5),n=9,ink=False)
            if smoke and FACE<2: s.tube((.03,.11,1.585),(.075,.2,1.58),.009,M(190,184,170),n=4);s.box(.066,.195,1.57,.088,.215,1.592,M(255,110,40,1),ink=False)
        if bag: s.hexa([(.36,-.16,.38),(.52,-.16,.38),(.52,.2,.38),(.36,.2,.38),(.38,-.1,.72),(.48,-.1,.72),(.48,.14,.72),(.38,.14,.72)],bag)
PITS=((1.55,.55,.95,.75),(-2.3,1.6,.75,.6),(.75,6.6,1.25,.8),(-2.3,8.4,.7,.5),(2.7,3.6,.6,.45),(-.4,13.4,1.1,.7),(1.9,20.6,1.3,.8),(-2.2,19.6,.9,.7),(-7.5,21.2,1.2,.7),(.3,26.5,1.0,.8))
def pit(x,y):
    """Under 0 inside a pothole, under .35 on the bare earth round it."""
    b=9
    for i,(a,c,r,q) in enumerate(PITS): b=min(b,math.hypot((x-a)/r,(y-c)/q)-1+.45*(noise(x*2.1+i,y*2.1,31)-.5))
    return b
# Where the street's cameras hang: a wall's x, y and height, and the way out from it.
CAMERAS=((6.35,1.0,4.3,-math.pi/2),(-6.4,15.0,4.6,math.pi/2))
def more_street(s,house,wood,iron,rust,amber,brick,plas,trim,kerb):
    """What the game needs of the street that the picture did not: ends to it, the Works' gate, a tenement door, the switch box and the tram's rails."""
    house((-6.7,-24,6.7,-11.2),5,'N',brick[1],seed=71,lit=.06,lean=0,bay=2.0)
    house((-46,14,-33,28),5,'E',plas[1],seed=72,lit=.08,lean=0,bay=2.2,plaster=True);house((33,14,46,28),5,'W',brick[0],seed=73,lit=.08,lean=0,bay=2.2)
    # the Works' fence and gate across the road
    Y=33.4;q=random.Random(5);old=iron.k(.9)
    for z in (.45,2.35): s.box(-6.5,Y-.03,z,6.5,Y+.03,z+.07,old,ink=False)
    x=-6.45
    while x<6.5: s.box(x-.02,Y-.02,.05,x+.02,Y+.02,2.75+q.uniform(-.04,.04),old,ink=False);x+=.2
    for x in (-6.4,-2.0,2.0,6.4): s.box(x-.16,Y-.16,0,x+.16,Y+.16,3.2,brick[1].k(.8));s.box(x-.2,Y-.2,3.2,x+.2,Y+.2,3.32,trim.k(.7))
    s.box(-2.2,Y-.08,3.3,2.2,Y+.08,4.25,M(20,20,19));px=.1;w=s.wordw('WORKS',px)
    with s.at(mv(-w/2,Y-.08,0)): s.word('WORKS',0,4.13,px,M(210,150,76,1),dep=.04)
    s.lamp((0,Y-1.2,3.6),6.0,(236,150,74),2.2)
    # the tenement's door, chained, and a caged lamp over it: x to the west of the wall
    with s.at(mv(6.5,-4.6,.15)@rotz(-math.pi/2)):
        door(s,0,0,1.15,2.25,M(46,40,34),trim.k(.7),kerb.k(.8));s.box(.35,-.05,1.5,.8,-.02,1.9,M(14,14,14),ink=False)
        for i in range(4): s.box(.4+.11*i,-.08,1.48,.43+.11*i,-.05,1.92,iron.k(1.5),ink=False)
        for i in range(12): s.box(.02+.095*i,-.14,1.02+.04*math.sin(i*1.9),.09+.095*i,-.09,1.09+.04*math.sin(i*1.9),iron.k(1.9),ink=False)
        s.box(.48,-.2,.86,.7,-.1,1.1,M(120,96,54),ink=False);s.box(.4,-.3,2.55,.72,-.05,2.72,amber,ink=False)
    s.lamp((5.9,-5.15,2.45),4.6,(240,166,86),2.4)
    # the Works' switch box on the wall, with one big handle
    with s.at(mv(6.42,-8.9,1.35)@rotz(-math.pi/2)):
        s.box(-.6,-.35,-.7,.6,0,.9,M(52,58,54));s.box(-.66,-.4,.9,.66,0,.98,iron);s.box(-.45,-.38,.1,.45,-.35,.7,M(18,20,19),ink=False)
        for i in range(3): s.cyl(-.3+.3*i,-.42,.2,.5,.075,M(132,190,168,1),.05,n=6,ink=False)
        s.tube((-.35,-.1,.95),(-.35,-.06,3.0),.05,iron);s.tube((.35,-.1,.95),(.35,-.06,3.0),.05,iron);s.box(-.5,-.37,-.62,-.1,-.35,-.2,M(170,140,60),ink=False)
    s.lamp((5.5,-8.9,1.9),4.0,(130,190,166),2.4)
    # BREAD, over a shop that is mostly shut
    bread=3.6 if at_street.NINE else 0
    with s.at(mv(-6.42,-8.6+bread,3.0)@rotz(math.pi/2)):
        s.box(-.1,-.1,0,s.wordw('BREAD',.075)+.2,0,.75,M(24,22,20));s.word('BREAD',.05,.64,.075,M(228,170,90,1),y=-.1,dep=.04)
    s.lamp((-5.6,-7.6+bread,2.7),4.2,(236,160,84),2.2)
    # tram rails along the cross street, and the branch up to the Works
    r=M(74,70,62)
    for y in (20.3,21.7): s.box(-46,y-.04,0,46,y+.04,.03,r,ink=False)
    for R in (6.3,7.7):
        for i in range(12):
            a,b=math.pi/2*i/12,math.pi/2*(i+1)/12;P=lambda t,e:(-7+(R+e)*math.sin(t),28-(R+e)*math.cos(t),.034);s.quad(P(a,-.04),P(b,-.04),P(b,.04),P(a,.04),r)
    for x in (-.7,.7): s.box(x-.04,28,0,x+.04,60,.034,r,ink=False)
def build(seed=4,near=False,more=False):
    s=Scene();rng=random.Random(seed)
    br=s.surface(3,.42,.17,.03,.3,-.75);co=s.surface(3,.34,.24,.05,.5,-1.0);stk=s.surface(4,.34,2.6,0,.35,-1.0);fl=s.surface(3,.9,.9,.05,.45,-1.0);bd=s.surface(3,3,.24,.03,.5,-.8);gr=s.surface(1,.5,0,0,.5,-.8);tin=s.surface(2,.2,50,.08,0,-1.0)
    brick=[M(44,38,34,surf=br),M(38,40,38,surf=br),M(50,38,32,surf=br)];plas=[M(58,57,48,surf=stk),M(54,48,40,surf=stk),M(46,50,46,surf=stk)]
    soot=M(15,15,15);damp=M(27,31,25);wood=M(33,28,25);trim=M(44,44,40);slate=M(30,32,33,surf=bd);iron=M(32,32,31);rust=M(62,46,36);tinm=M(60,58,52,surf=tin)
    amber=M(240,180,92,1);dim=M(150,102,50,1);teal=M(132,190,168,1);red=M(236,48,34,1);valve=M(240,110,44,1);dead=M(58,52,42)
    glass=M(17,21,21);road=M(40,40,36,surf=co);pave=M(48,48,43,surf=fl);kerb=M(62,62,56);mud=M(33,30,24);mudd=M(28,23,18);paper=[M(116,112,98),M(98,92,76),M(84,84,76)]
    st0=dict(ww=.42,wh=.5,sillh=.28,frame=wood.k(.8),glass=glass,sill=trim.k(.8),lintel=trim.k(.7),nx=2,nz=2)
    wet0=lambda x,y:noise(x*.40,y*.24,3)-.435
    wet=(lambda x,y:min(wet0(x,y),.35*pit(x,y))) if more else wet0
    step=.25 if more else .5
    holed(s,-4,-18,4,-5,.5,wet,road);holed(s,-4,-5,4,29,step,wet,road);holed(s,-4,29,4,60,.5,wet,road);holed(s,-45,18,-4,24,.75 if not more else .375,wet,road);holed(s,4,18,45,24,.75,wet,road)
    for a,b,c,d in ((-4,-18,4,60),(-30,18,-4,24),(4,18,30,24)): stones(s,a,b,c,d,wet,road,.055);rings(s,a,max(b,-8),c,min(d,34),wet,M(104,112,98,.25),40)
    pavements(s,pave,kerb)
    # --- what the walls have been through, drawn on the wall's own frame
    def drip(x,z,w,h,m,q,y=-.012):
        a=x
        while a<x+w-.03:
            d=min(q.uniform(.05,.34),x+w-a);l=h*q.uniform(.08,1)**1.5;s.quad((a+d*q.uniform(0,.35),y,z-l),(a+d*q.uniform(.4,.8),y,z-l*q.uniform(.8,1)),(a+d,y,z),(a,y,z),m);a+=d*q.uniform(.8,1.5)
    def lost(x,z,r,q,y=-.014): # plaster gone, the brick showing
        n=13;a0=q.uniform(.7,1.5);P=[(x+r*a0*q.uniform(.55,1.25)*math.cos(2*math.pi*i/n),z+r*q.uniform(.4,1.2)*math.sin(2*math.pi*i/n)) for i in range(n)]
        for k,m,yy in ((1.07,M(66,64,55),y+.004),(1,brick[2].k(.82),y)):
            for i in range(n):
                a,b=P[i],P[(i+1)%n];s.tri((x,yy,z),(x+(a[0]-x)*k,yy,z+(a[1]-z)*k),(x+(b[0]-x)*k,yy,z+(b[1]-z)*k),m)
    def tide(L,q,z=.15,h=1.0,skip=()): # damp and splashed dirt at the foot
        x=0
        while x<L:
            w=q.uniform(.25,.7);t=h*q.uniform(.55,1.2)
            if not any(a-.1<x+w and x<b+.1 for a,b in skip):
                s.quad((x,-.016,z),(min(L,x+w),-.016,z),(min(L,x+w),-.016,z+t*q.uniform(.8,1.1)),(x,-.016,z+t),damp);s.quad((x,-.02,z),(min(L,x+w),-.02,z),(min(L,x+w),-.02,z+t*.42),(x,-.02,z+t*.35),mudd)
            x+=w
    def board(x,z,w,h,q):
        for i in range(3):
            zz=z+h*(.12+.3*i)+q.uniform(-.05,.05);t=q.uniform(-.09,.09);b=.17
            s.hexa([(x-.12,-.07,zz-t),(x+w+.12,-.07,zz+t),(x+w+.12,-.02,zz+t),(x-.12,-.02,zz-t),(x-.12,-.07,zz+b-t),(x+w+.12,-.07,zz+b+t),(x+w+.12,-.02,zz+b+t),(x-.12,-.02,zz+b-t)],M(64,54,42).k(q.uniform(.7,1.1)),ink=False)
    def bill(x,z,q,w=.55,h=.8): # torn bills, one over another
        for k in range(q.choice([1,2,3])):
            a=x+q.uniform(-.25,.25);b=z+q.uniform(-.2,.2);m=q.choice(paper).k(q.uniform(.7,1.05));y=-.026-.004*k;c=q.uniform(.1,.3)
            s.quad((a,y,b),(a+w,y,b+.02),(a+w,y,b+h-c),(a,y,b+h),m);s.tri((a+w,y,b+h-c),(a+w*.45,y,b+h-.03),(a,y,b+h),m)
            for j in range(2): s.box(a+.07,y-.003,b+h*(.55-.2*j),a+w*q.uniform(.6,.88),y,b+h*(.62-.2*j),soot.k(2),ink=False)
    def wall_dirt(L,z,h,bay,st,q,plaster,top=False,clear=()):
        n=max(1,int(round(L/bay)));bw=L/n;ww=bw*st['ww'];zs=z+h*st['sillh'];wh=h*st['wh']
        for i in range(n):
            x=i*bw+(bw-ww)/2
            if q.random()<.8: drip(x-.04,zs-.12,ww+.08,q.uniform(.3,.8),st['wall'].k(.6).w(surf=0),q)
            v=q.random() if i not in clear else 1
            if v<.13: board(x,zs,ww,wh,q)
            elif v<.22: s.quad((x+ww*.08,.225,zs+.08),(x+ww*.44,.225,zs+.1),(x+ww*.38,.225,zs+wh*.42),(x+ww*.12,.225,zs+wh*.3),soot.k(.4))  # a broken pane
            elif v<.30: s.quad((x+.05,.18,zs+.05),(x+ww-.05,.18,zs+.05),(x+ww-.05,.18,zs+wh*.7),(x+.05,.18,zs+wh*.75),q.choice(paper).k(.55)) # papered over
            if plaster and q.random()<.3: lost(i*bw+q.uniform(-.1,.12)+.25,z+h*q.uniform(.3,.8),q.uniform(.28,.55),q)
        if q.random()<.75: x=q.uniform(.2,.8)*L;drip(x,z+h-.06,q.uniform(.5,1.4),q.uniform(.9,1.8),soot.k(1.6),q,-.01)
    def wall_worse(L,z,h,bay,st,seed):
        q=random.Random(seed);n=max(1,int(round(L/bay)));bw=L/n;zs=z+h*st['sillh']
        for i in range(n):
            if q.random()<.45: drip(i*bw+q.uniform(.0,.25),z+h-.05,q.uniform(.3,.7),q.uniform(.6,1.7),st['wall'].k(.45).w(surf=0),q,-.019)
            if q.random()<.16: lost(i*bw+q.uniform(0,.2),z+h*q.uniform(.25,.8),q.uniform(.22,.5),q,-.017)
    def pipe(x,z0,z1,q): # a down pipe that leaks
        s.tube((x,-.1,z0),(x,-.1,z1),.065,rust.k(.8),n=6);drip(x-.22,z0+(z1-z0)*.45,.44,min(2.6,(z1-z0)*.4),M(30,36,26),q,-.018)
        for z in np.arange(z0+.6,z1,1.7): s.box(x-.1,-.18,z,x+.1,0,z+.07,rust.k(.6),ink=False)
    EDDA=(4,5,6,7)
    def house(r,floors,sides,wall,lit=.07,gr=None,lean=0,bay=1.75,first=3.4,h=2.75,seed=0,plaster=False,flat=False):
        q=random.Random(seed);st=dict(st0,wall=wall,shop=wood);cx,cy=(r[0]+r[2])/2,(r[1]+r[3])/2
        with s.at(mv(cx,cy)@roty(lean)@mv(-cx,-cy)):
            z=.15;nine=at_street.NINE and r[:2]==(-17,-16)
            if not nine: s.box(r[0]+.3,r[1]+.3,0,r[2]-.3,r[3]-.3,z+first,wall.k(.5))
            for k in SIDE:
                c,L=side(s,r,k)
                with c:
                    if gr and k in gr: gr[k](L,z,first,st,q)
                    elif k in sides: storey(s,L,z,first,bay,dict(st,sillh=.36,wh=.4),q);wall_dirt(L,z,first,bay,dict(st,sillh=.36,wh=.4),q,plaster);tide(L,q)
                    else: s.box(0,0,z,L,.3,z+first,wall)
            z+=first
            for f in range(floors):
                o=.05*(f+1);R=grow(r,o,sides)
                if not (nine and f==0): s.box(R[0]+.3,R[1]+.3,z-.01,R[2]-.3,R[3]-.3,z+h,wall.k(.5))
                if nine and f<2: s.box(-6.75,R[1]-.03,z-.1,R[2]+.03,R[3]+.03,z+.04,nosh(wall.k(.6).w(surf=0)))
                else: s.box(R[0]-.03,R[1]-.03,z-.1,R[2]+.03,R[3]+.03,z+.04,nosh(wall.k(.6).w(surf=0)))
                for k in SIDE:
                    c,L=side(s,R,k)
                    with c:
                        if k in sides and nine and f==0: # Edda's four windows are glass, with her lamp behind them
                            storey(s,L,z+.04,h-.04,bay,st,random.Random(2),lambda i:M(232,186,112,0,cover=.12) if i in EDDA else None);wall_dirt(L,z+.04,h-.04,bay,st,q,plaster,clear=EDDA)
                        elif k in sides: storey(s,L,z+.04,h-.04,bay,st,q,lambda i:(dim if q.random()<.75 else amber.k(.85)) if q.random()<lit else None);wall_dirt(L,z+.04,h-.04,bay,st,q,plaster);more and wall_worse(L,z+.04,h-.04,bay,st,seed*100+f)
                        else: s.box(0,0,z,L,.3,z+h,wall)
                z+=h
            R=grow(r,.05*floors+.12,sides)
            for k in sides:
                c,L=side(s,grow(r,.05*floors,sides),k)
                with c:
                    pipe(.35,.2 if not gr or k not in gr else 3.6,z,q);drip(0.2,z,L-.4,1.3,soot,q,-.02)
                    s.hexa([(0,-.2,z-.1),(L,-.2,z-.2),(L,0,z-.2),(0,0,z-.1),(0,-.22,z+.02),(L,-.22,z-.08),(L,0,z-.08),(0,0,z+.02)],rust.k(.55)) # a sagging gutter
            x0,y0,x1,y1=R
            if flat: s.box(x0,y0,z,x1,y1,z+.5,wall.k(.7))
            else:
                ht=2.4;m=(x0+x1)/2;A=[(x0,y0,z),(x1,y0,z),(m,y0,z+ht)];B=[(x0,y1,z),(x1,y1,z),(m,y1,z+ht)]
                s.quad(A[0],B[0],B[2],A[2],slate);s.quad(A[1],B[1],B[2],A[2],slate);s.tri(*A,wall);s.tri(*B,wall)
                for i in range(3): # patched with tin
                    v=q.uniform(.1,.7);t=q.uniform(y0+1,y1-3);sg=q.choice([0,1]);P=lambda a,b:((x0 if sg==0 else x1)+(m-(x0 if sg==0 else x1))*a,b,z+ht*a+.05);s.quad(P(v,t),P(v,t+1.6),P(v+.25,t+1.7),P(v+.25,t),tinm.k(q.uniform(.7,1.1)))
            for i in range(3):
                X=x0+(x1-x0)*q.uniform(.2,.8);Y=y0+(y1-y0)*(.2+.3*i);a=q.uniform(1.6,3.2);s.box(X-.45,Y-.35,z,X+.45,Y+.35,z+a,brick[1].k(.7));s.box(X-.5,Y-.4,z+a-.5,X+.5,Y+.4,z+a,soot);s.cyl(X,Y,z+a,z+a+.7,.15,rust.k(.5),n=6)
        return z
    # --- the gin house: one filthy lit front
    def shop2(L,z,h,st,x0,x1,glow,n,dirt,q):
        shop(s,L,z,h,st,x0,x1,glow,n=n);w=(x1-x0)/n
        for i in range(n): # grease and grime on the glass, thickest low down and in the corners
            a=x0+i*w+.05;b=a+w-.1;t=z+.65;H=h-1.5
            s.quad((a,.108,t),(b,.108,t),(b,.108,t+H*q.uniform(.2,.5)),(a,.108,t+H*q.uniform(.25,.55)),dirt.k(.62));s.tri((a,.104,t+H),(a+w*q.uniform(.3,.6),.104,t+H),(a,.104,t+H*.45),dirt.k(.45));s.tri((b,.104,t),(b,.104,t+H*q.uniform(.4,.8)),(b-w*.4,.104,t),dirt.k(.4))
        tide(L,q,h=.8)
    def bar_e(L,z,h,st,q):
        shop2(L,z,h,st,4.4,L-.6,M(208,138,66,1),5,M(208,138,66,1),q)
        for x in (5.4,7.6,9.9): s.box(x,.05,z+.65,x+.42,.1,z+1.35,soot,ink=False);s.box(x+.1,.05,z+1.35,x+.32,.1,z+1.62,soot,ink=False)
        board(10.05,z+.7,1.5,1.7,q);door(s,1.6,z,1.05,2.2,M(48,34,28),trim.k(.8),kerb.k(.8));s.box(1.75,-.075,z+.1,2.4,-.055,z+.6,rust.k(.8),ink=False)
        bill(3.1,z+1.2,q);bill(.45,z+1.0,q);s.box(1.35,-.4,z+2.62,1.7,-.12,z+2.75,amber,ink=False)
        lost(3.6,z+2.9,.45,q);drip(1.0,z+h,2.6,1.1,soot.k(1.5),q)
    def bar_n(L,z,h,st,q): shop2(L,z,h,st,.6,6.5,M(190,122,56,1),4,M(190,122,56,1),q);bill(8,z+1.1,q)
    house((-17,3.4,-6.5,16),5,'EN',plas[0],gr={'E':bar_e,'N':bar_n},seed=12,lit=.09,lean=.012,plaster=True)
    def shut(L,z,h,st,q):
        shop(s,L,z,h,st,10.5,17.5,M(20,24,22),n=4)
        for i in range(4): s.box(10.6+1.75*i,-.1,z+.7,12.2+1.75*i,-.03,z+h-.95,tinm.k(.62+.1*(i%2)),ink=False) # shut up with tin
        for x in (11.0,13.4,15.6): bill(x,z+1.0,q)
        tide(L,q)
    def number9(L,z,h,st,q): # the shut shop where it was, and a front door that opens, x from 8.25 to 9.75 along the wall
        w=st['wall'];s.box(0,0,z,8.25,.3,z+h,w,ink=False);s.box(9.75,0,z,10.5,.3,z+h,w,ink=False);s.box(8.25,0,z+2.5,9.75,.3,z+h,w,ink=False)
        with s.at(mv(10.5,0)): shop(s,8.7,z,h,st,0,7,M(20,24,22),n=4)
        for i in range(4): s.box(10.6+1.75*i,-.1,z+.7,12.2+1.75*i,-.03,z+h-.95,tinm.k(.62+.1*(i%2)),ink=False)
        for x in (11.0,13.4,15.6,6.6,3.1): bill(x,z+1.0,q)
        for x in (1.0,3.9): # two windows of the ground floor, boarded up
            s.box(x,-.03,z+.95,x+1.0,0,z+2.35,wood.k(.6),ink=False);s.box(x-.1,-.1,z+.83,x+1.1,0,z+.95,trim.k(.8),ink=False);board(x,z+.95,1.0,1.4,q)
        tide(L,q,skip=((8.1,9.9),));fr=trim.k(.9)
        for a,b in ((8.07,8.25),(9.75,9.93)): s.box(a,-.14,z,b,.02,z+2.66,fr)
        s.box(8.0,-.2,z+2.5,10.0,.02,z+2.72,fr);s.box(8.05,-.34,z-.02,9.95,.0,z+.02,kerb.k(.9),ink=False)
        s.box(8.72,-.1,z+2.76,9.28,-.02,z+3.28,M(22,26,30),ink=False);n9=M(226,206,160,1) # a 9 is a 6 the other way up
        for j,row in enumerate(reversed(FONT['6'].split())):
            for i,c in enumerate(reversed(row)):
                if c=='1': s.box(8.84+.064*i,-.12,z+3.22-.06*(j+1),8.84+.064*(i+1),-.1,z+3.22-.06*j,n9,ink=False)
        s.box(9.98,-.34,z+2.35,10.22,-.1,z+2.6,amber,ink=False);s.box(9.94,-.38,z+2.6,10.26,-.06,z+2.66,iron,ink=False);s.box(10.07,-.1,z+2.45,10.13,0,z+2.5,iron,ink=False)
    if at_street.NINE: house((-17,-16,-6.5,3.2),6,'E',brick[2],seed=5,lit=.06,lean=0,gr={'E':number9});s.lamp((-5.9,-6.0,2.35),4.2,(240,172,90),2.5)
    else: house((-17,-16,-6.5,3.2),6,'E',brick[2],seed=5,lit=.06,lean=.02,gr={'E':shut})
    def valves(L,z,h,st,q):
        shop2(L,z,h,st,2.2,9.2,M(76,112,98,1).k(.72),4,M(76,112,98,1).k(.72),q)
        for i in range(6): x=2.6+i*1.1;s.cyl(x,.0,z+.7,z+1.0,.09,valve if i not in (1,4) else dead,n=6,ink=False);s.box(x-.14,-.02,z+.62,x+.14,.1,z+.72,wood,ink=False)
        door(s,10.6,z,1.05,2.2,M(34,44,40),trim.k(.8),kerb.k(.8));bill(9.6,z+1.1,q);bill(12.3,z+1.0,q);board(10.65,z+.5,.95,1.3,q)
    house((6.5,2.2,18,16),5,'WN',brick[1],gr={'W':valves},seed=21,lit=.08,lean=-.016)
    house((6.5,-16,18,2),6,'W',plas[2],seed=8,lit=.06,lean=-.02,plaster=True)
    for i,(r,f,sd,w,l,p) in enumerate([((-16,26,-6.5,37),6,'SE',brick[1],0,0),((6.5,26,17,36),5,'SW',plas[1],0,1),((-16,37.3,-6.5,50),5,'E',plas[1],.02,1),((6.5,36.3,17,49),6,'W',brick[2],-.02,0),((-16,50.3,-6.2,64),6,'E',brick[0],.02,0),((6.0,49.3,17,64),5,'W',plas[0],-.02,1),((-30,4,-17.3,16),4,'N',brick[0],0,0),((-29,26,-16.3,37),5,'S',plas[2],0,1),((18.3,4,31,16),5,'N',plas[1],0,1),((17.3,26,30,37),4,'S',brick[0],0,0)]):
        house(r,f,sd,w,seed=40+i,lit=.06,lean=l,bay=2.2,plaster=bool(p),flat=i%3==0)
    # the Works, nearer and heavier, pouring smoke over everything
    far=M(38,42,38);s.box(-14,96,0,14,112,26,far);s.taper(-9,98,26,9,110,40,3,far);s.taper(-3.2,100,40,3.2,107,64,1.6,far)
    for x,h in ((-20,52),(-27,44),(19,58),(27,46)):
        s.cyl(x,104,0,h,3,far,2,n=10);s.box(x-.8,100.8,h-3,x+.8,101,h-1.6,red);X,Z=x,h+2
        for i in range(8): s.ball(X,103,Z,2.6+1.3*i,M(*(np.array([34,37,34])+i*2)),n=8,k=5,sz=.75);X+=3+1.1*i;Z+=2.2
    for x in (-6,-2,2,6): s.box(x-.7,95.8,9,x+.7,96,17,M(176,104,50,1),ink=False)
    s.ball(0,99.6,50,2.1,red)
    # lamps: fewer that work, weaker, dirty glass
    def post(x,y,d,k=3.2,on=True,t=0):
        with s.at(mv(x,y)@roty(t)@mv(-x,-y)):
            s.cyl(x,y,.15,.7,.17,iron,.1,n=8);s.cyl(x,y,.7,4.6,.07,iron,n=6);s.tube((x,y,4.5),(x+d*1.15,y,4.75),.05,iron);X=x+d*1.15
            s.cyl(X,y,4.5,4.72,.32,iron,.1,n=8);s.cyl(X,y,4.05,4.5,.2,amber if on else glass,.24,n=8);s.cyl(X,y,3.95,4.06,.12,iron,n=8)
            if on: s.box(X-.13,y-.26,4.05,X+.1,y-.19,4.22,M(120,80,38,1),ink=False);s.lamp((X,y,3.9),10.5,(244,176,92),k)
    post(-4.35,8.4,1,t=.03);post(4.35,17.1,-1,2.6,t=-.05);post(-4.35,25.6,1,3.0,t=.06);post(4.35,42,-1,2.6);post(-4.35,56,1,2.4);post(4.35,-3.5,-1,on=False)
    hatch(s,-5.35,1.6,rust.k(.8),wood,M(236,146,66,1),trim.k(.8));shaft(s,-5.35,1.6,M(236,160,84,1,cover=.2))
    s.lamp((-5.3,1.6,.9),3.4,(240,150,72),3.0);s.lamp((-5.6,10.6,2.0),6.0,(236,154,78),2.1);s.lamp((-5.2,5.2,2.5),3.6,(240,170,92),2.2);s.lamp((5.4,8.2,2.0),5.6,(118,176,152),1.9);s.lamp((-10,17.3,2.1),5.5,(236,146,70),2.0);s.lamp((-15,21.5,5),12,(240,170,88),2.8);s.lamp((16,21,5),12,(240,170,88),2.8)
    # signs with dead letters
    def tall(x,y,z,t,off,px):
        h=len(t)*8.5*px+.25;w=7.2*px
        with s.at(mv(x+.35,y,z)@roty(.05)):
            s.box(0,-.09,0,w,.09,h,soot.k(1.5));s.box(.04,-.1,.05,w-.04,-.088,h*.3,rust.k(.6),ink=False);s.box(-.35,-.03,.3,0,.03,.38,iron,ink=False);s.box(-.35,-.03,h-.4,0,.03,h-.32,iron,ink=False);z0=h-.15
            for i,ch in enumerate(t): g=len(FONT[ch].split()[0]);s.word(ch,(w-g*px)/2,z0,px,dead if i in off else amber,y=-.1,dep=.04);z0-=8.5*px
    tall(-6.45,7.4,4.2,'GIN',(1,),.13)
    px=.07;w=s.wordw('VALVES',px)+.3;x0=6.5-w-.25
    with s.at(mv(x0,6.3,3.3)@roty(.07)):
        s.box(0,-.07,-.55,w,.07,.25,soot.k(1.6));s.box(-.02,-.05,.33,w+.3,.05,.4,iron,ink=False)
        for q in (.2,w-.2): s.box(q-.02,-.02,.25,q+.02,.02,.36,iron,ink=False)
        c=.15
        for i,ch in enumerate('VALVES'): s.word(ch,c,.1,px,dead if i==3 else teal,y=-.07,dep=.04);c+=6*px
    def vbox(x,y,z,k):
        with s.at(mv(x,y,z)@rotz(k*math.pi/2)):
            s.box(-.55,-.35,-.5,.55,0,.6,rust.k(.75));s.box(-.62,-.42,.6,.62,0,.68,iron,ink=False);s.box(-.42,-.37,-.05,.42,-.34,.42,soot,ink=False)
            for i in range(3): s.cyl(-.27+.27*i,-.4,.0,.27,.075,valve if i!=1 else dead,.05,n=6,ink=False)
            s.tube((-.3,-.1,.6),(-.3,-.06,2.6),.045,iron);s.tube((.3,-.1,-.5),(.3,-.08,-2.2),.045,iron);drip(-.5,-.5,1.0,1.7,rust.k(.5),random.Random(int(y)),-.02)
        s.lamp((x+(.9 if k==1 else -.9),y,z+.3),3.0,(240,104,44),2.0)
    vbox(-6.5,4.35,2.7,1);vbox(6.5,14.6,2.7,-1)
    wire=M(14,15,15);q=random.Random(3)
    for y in (0.5,9,13.6,41,54):
        for k in range(q.choice([1,2])): a=q.uniform(5.4,9.5);s.cable((-6.2,y+q.uniform(-1,1),a),(6.2,y+q.uniform(-1.5,1.5),a+q.uniform(-1.5,2)),q.uniform(.5,1.3),.028,wire)
    lens=M(50,64,62);case=M(82,82,74)
    for x,y,z,a in CAMERAS:
        with s.at(mv(x,y,z)@rotz(a)): s.box(-.07,-.1,-.3,.07,0,.3,iron);s.tube((0,-.05,-.1),(0,-.8,0),.05,iron);s.tube((0,-.05,-.28),(0,-.7,-.02),.034,iron)
    # beams wedged across the street to keep the houses up, and one against the wall
    for y,z in ((12.8,8.2),(38,9.0)): s.box(-6.3,y-.16,z,6.3,y+.16,z+.34,M(56,46,36));s.tube((-6.3,y,z-1.6),(-3.9,y,z+.05),.11,M(50,42,33),n=5);s.tube((6.3,y,z-1.6),(3.9,y,z+.05),.11,M(50,42,33),n=5)
    for y in (-3.4,-1.2): s.tube((6.45,y,4.6),(4.7,y-.1,.15),.12,M(60,50,38),n=5)
    s.box(4.5,-3.8,.15,5.0,-.8,.3,M(54,44,34))
    # --- the ground: muck in the gutters, mud, heaps, paper
    for a in (-1,1):
        for lo,hi in ((-18,17.6),(24.4,60)):
            q=random.Random(a*7+int(lo));y=lo
            while y<hi:
                l=q.uniform(.6,2.2);w=q.uniform(.25,.95);h=q.uniform(.015,.05);x1=a*3.82;x0=a*(3.82-w)
                p=[(x0,y,0),(x1,y-.1,0),(x1,y+l,0),(x0+a*q.uniform(0,.3),y+l,0)];c=((x0+x1)/2+a*.12,y+l/2,h)
                for i in range(4): s.tri(p[i],p[(i+1)%4],c,mud.k(q.uniform(1.05,1.35)).w(surf=0))
                y+=l*q.uniform(.85,1.5)
    q=random.Random(21)
    # mud lies in the joints first, then over the stones, so its edge is broken and its face lumpy: a flat dark patch reads as a hole
    def sludge(x0,y0,x1,y1,z,f,m,seed,cw=.34,ch=.24):
        q=random.Random(seed)
        for r in range(math.floor(y0/ch),math.ceil(y1/ch)):
            o=.5 if r&1 else 0
            for c in range(math.floor(x0/cw),math.ceil(x1/cw)+1):
                a=(c-o)*cw;b=a+cw;u=r*ch;v=u+ch
                if a<x0 or b>x1 or u<y0 or v>y1: continue
                d=f((a+b)/2,(u+v)/2)
                if d<-.03 or more and pit((a+b)/2,(u+v)/2)<.3: continue
                g=.045;k=m.k(q.uniform(.85,1.12)*(1+.5*max(0,min(d,.18))))
                if d<.03 or q.random()<.12: s.quad((a,u,z),(b,u,z),(b,u+g,z),(a,u+g,z),k);s.quad((a,u+g,z),(a+g,u+g,z),(a+g,v,z),(a,v,z),k)
                else:
                    h=min(.05,.25*(d-.03))*q.uniform(.5,1.3);e=q.uniform(-.06,.06);C=((a+b)/2+e,(u+v)/2,z+.004+h);P=[(a,u,z),(b,u,z),(b,v,z),(a,v,z)]
                    for i in range(4): s.tri(P[i],P[(i+1)%4],C,k)
    mf=lambda x,y:noise(x*.55+3,y*.34+7,11)-.615+.08*(abs(x)>2.6)
    sludge(-3.8,-6,3.8,36,.006,mf,M(43,39,32),1);sludge(-26,18.3,-4,23.7,.006,mf,M(43,39,32),2);sludge(4,18.3,26,23.7,.006,mf,M(43,39,32),3)
    pf=lambda x,y:noise(x*.8+1,y*.6,17)-.62
    sludge(-6.45,-6,-4.0,17.8,.157,pf,M(42,38,31),4);sludge(4.0,-6,6.45,17.8,.157,pf,M(42,38,31),5)
    for x in (-1.15,.95): # wheel ruts pressed through the muck
        y=-6
        while y<34: l=q.uniform(1.2,3.5);s.box(x-.07+q.uniform(-.05,.05),y,0,x+.07,y+l,.012,M(35,31,25),ink=False);y+=l+q.uniform(.4,2.5)
    for i in range(95): # paper trodden flat
        x,y=q.uniform(-6.1,6.1),q.uniform(-4,26)
        if q.random()<.6: x=math.copysign(q.uniform(3.0,6.2),x)
        z=.165 if abs(x)>4 else .022
        if abs(x+5.35)<.9 and abs(y-1.6)<.9: continue
        with s.at(mv(x,y,z)@rotz(q.uniform(0,3))): a,b=q.uniform(.06,.2),q.uniform(.05,.14);s.quad((-a,-b,0),(a,-b,.01),(a*.8,b,.03*q.random()),(-a,b*.9,0),q.choice(paper).k(q.uniform(.5,.95)))
    def heap(x,y,n,r,seed,h=.5):
        q=random.Random(seed)
        for i in range(n):
            a,b=q.uniform(0,6.28),r*q.random()**.6;X,Y=x+b*math.cos(a),y+b*math.sin(a);z=.15+h*(1-b/r)*q.random();k=q.random()
            if k<.4: s.ball(X,Y,z+.12,q.uniform(.16,.34),q.choice([M(30,30,27),M(40,36,29),M(26,28,26)]),n=7,k=5,sz=.75)
            elif k<.75:
                with s.at(mv(X,Y,z)@rotz(q.uniform(0,3))@rotx(q.uniform(-.5,.5))): s.box(-q.uniform(.1,.35),-.03,0,q.uniform(.1,.4),.1,.05,M(62,50,37).k(q.uniform(.7,1.1)))
            else:
                with s.at(mv(X,Y,z+.1)@rotz(q.uniform(0,3))@rotx(1.4)): s.cyl(0,0,0,.24,.045,M(44,62,48),.02,n=6)
    heap(-5.75,-1.3,30,1.0,3,.7);heap(5.75,3.4,26,.9,4,.6);heap(5.9,12.6,18,.7,5,.5);heap(-5.9,14.6,20,.8,6,.55);heap(-5.2,27.4,16,.8,8)
    for x,y,t in ((-6.0,-1.9,.0),(-5.0,-.35,1.45)): # one bin stands, one lies in the way
        with s.at(mv(x,y,.15+(.33 if t else 0))@rotz(.6)@rotx(t)): s.cyl(0,0,0,.9,.33,iron.k(1.35),n=9);s.cyl(0,0,.4,.46,.35,rust.k(.7),n=9)
    for x,y,z,a in ((5.95,2.5,.15,.2),(5.85,4.6,.15,-.3)):
        with s.at(mv(x,y,z)@rotz(a)@rotx(.12)): 
            for i in range(4): s.box(-.33,-.33,.02+.15*i,.33,.33,.13+.15*i,M(52,42,33).k(.8+.1*(i%2)))
    if more:
        heap(-5.9,6.0,14,.55,31,.4);heap(5.55,8.6,24,.95,32,.75);heap(-5.6,17.1,18,.8,33,.5);heap(5.3,-.6,12,.6,34,.4);heap(5.3,16.9,16,.8,35,.5);heap(3.3,11.8,8,.45,37,.12)
        q=random.Random(77)
        for i in range(120): # more trodden paper, and rags
            x=q.uniform(-6.1,6.1);y=q.uniform(-4,30);z=.166 if abs(x)>4 else .024
            if abs(x+5.35)<.95 and abs(y-1.6)<.95 or pit(x,y)<.1: continue
            with s.at(mv(x,y,z)@rotz(q.uniform(0,3))): a,b=q.uniform(.05,.17),q.uniform(.04,.12);s.quad((-a,-b,0),(a,-b,.01),(a*.8,b,.03*q.random()),(-a,b*.9,0),q.choice(paper+[M(60,40,34),M(44,48,46)]).k(q.uniform(.45,.85)))
        for x,y,w,l in ((-5.0,9.6,.9,1.0),(5.1,10.9,1.0,.9),(-4.75,-.2,.8,.9),(4.6,1.4,.7,1.1)): # paving slabs gone
            s.box(x-w/2,y-l/2,.15,x+w/2,y+l/2,.162,M(31,28,23),ink=False);[s.ball(x+q.uniform(-w,w)*.4,y+q.uniform(-l,l)*.4,.165,q.uniform(.05,.12),M(48,45,38),n=5,k=3,sz=.6) for _ in range(9)]
            with s.at(mv(x+w*.5,y+l*.3,.17)@rotz(q.uniform(-.4,.4))@roty(-.16)): s.box(-.38,-.4,0,.38,.4,.07,M(50,50,45),ink=False)
        # an overflowing drain: a slick from the wall to the gutter
        blob(s,4.9,7.0,1.0,M(24,26,18),.167,91,ry=.45);blob(s,3.4,6.8,.9,M(24,26,18),.03,92,ry=.5)
    # rats, since somebody has to eat it
    for x,y,a in ((-4.6,-.9,.6),(-3.3,-.2,2.2),(4.7,4.1,-1.2)):
        with s.at(mv(x,y,.15 if abs(x)>4 else .0)@rotz(a)): s.ball(0,0,.07,.075,M(24,21,20),n=6,k=4);s.ball(0,.1,.06,.045,M(26,23,21),n=6,k=4);s.tube((0,-.06,.04),(.05,-.27,.015),.009,M(74,52,48),n=3)
    # steam out of a broken drain
    s.box(2.2,6.3,.0,3.0,7.0,.02,soot,ink=False);[s.box(2.25+.13*i,6.35,.02,2.3+.13*i,6.95,.03,iron.k(1.4),ink=False) for i in range(6)]
    # people who live here
    coats=(M(42,37,32),M(50,44,34),M(34,36,34));skin=M(142,112,94);sk2=M(124,104,92)
    # where one sits who has nowhere to go: the game has the one
    with s.at(mv(-6.05,3.1,.15)): s.box(-.4,-.5,0,.5,.55,.06,paper[1].k(.6))
    more_street(s,house,wood,iron,rust,amber,brick,plas,trim,kerb)
    mirror(s,-9,36,lamps=(0,1))
    if at_street.NINE:
        for a,b,c,d in ((-4,-18,46,75),(-46,18,-4,75)): s.quad((a,b,-.012),(c,b,-.012),(c,d,-.012),(a,d,-.012),M(47,47,36,cover=.52))
        # and nothing lies over the hole, or hangs upside down in it
        over=lambda t:all(-5.98<t[i]<-4.72 and .97<t[i+1]<2.23 for i in (0,3,6)) and (max(t[2],t[5],t[8])<-.02 or .149<min(t[2],t[5],t[8]) and max(t[2],t[5],t[8])<.2)
        s.t=[t for t in s.t if not over(t)]
    else: s.quad((-46,-18,-.012 if not more else -.045),(46,-18,-.012 if not more else -.045),(46,75,-.012 if not more else -.045),(-46,75,-.012 if not more else -.045),M(47,47,36,cover=.52))
    if more: worse(s)
    s.p=dict(light=(.5,-.8,.3),lit=(56,66,58,90),shade=(25,31,28,112),haze=(48,54,47,242,6,88),sky=(24,28,26,50,56,49),glow=(4,1.35),finish=(1.09,.92,240,214,160,24,12,22,20,44))
    return s
def worse(s):
    """The potholes: a bowl of earth with standing water in it, bare ground round the rim, and the stones thrown out of it."""
    q=random.Random(9);E=M(40,33,25);cw,ch=.17,.17
    for a,c,r,k in PITS:
        for i in range(int(-1.9*r/cw),int(1.9*r/cw)+1):
            for j in range(int(-1.9*k/ch),int(1.9*k/ch)+1):
                x,y=a+i*cw,c+j*ch;P=[(x,y),(x+cw,y),(x+cw,y+ch),(x,y+ch)];d=[pit(*p) for p in P];m=sum(d)/4
                if m>.3+q.uniform(-.1,.08): continue
                z=lambda v:.012 if v>.12 else max(-.26,.012+(v-.12)*.5)
                f=E.k(q.uniform(.8,1.15)*(1.05 if m>.1 else .7 if m>-.15 else .5));s.quad(*[(p[0],p[1],z(v)) for p,v in zip(P,d)],f)
        for _ in range(3):
            X,Y=a+q.uniform(-.45,.45)*r,c+q.uniform(-.45,.45)*k
            if pit(X,Y)>-.35: continue
            R=q.uniform(.06,.15)
            for i in range(10): A,B=.628*i,.628*(i+1);s.quad((X+R*math.cos(A),Y+R*math.sin(A),-.04),(X+R*math.cos(B),Y+R*math.sin(B),-.04),(X+(R+.013)*math.cos(B),Y+(R+.013)*math.sin(B),-.04),(X+(R+.013)*math.cos(A),Y+(R+.013)*math.sin(A),-.04),M(112,120,104,.3))
        n=int(5*r)+2
        for i in range(n): # stones loose at the edge
            t=q.uniform(0,6.28);e=q.uniform(1.05,1.5);X,Y=a+r*e*math.cos(t),c+k*e*math.sin(t)
            if abs(X)>3.7 and 17.9>Y or pit(X,Y)<-.05: continue
            with s.at(mv(X,Y,.01)@rotz(q.uniform(0,3))@rotx(q.uniform(-.5,.5))@roty(q.uniform(-.4,.4))): s.box(-.12,-.08,-.03,.12,.08,q.uniform(.04,.08),M(50,50,45).k(q.uniform(.8,1.15)),ink=False)
