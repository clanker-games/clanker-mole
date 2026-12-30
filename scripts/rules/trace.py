"""Writes tests/data/nights.txt: nights that the plan's scripted runs played, for tests/rules.rs to play again.
python3 scripts/rules/trace.py FOLDER    (the folder with sim.py, cases.py and first_playable.py)
A run is a line `run UPGRADES`, then a line a night: what he did, the dice, and how he stood at dawn."""
import os,sys,random
sys.dont_write_bytecode=True;sys.path.insert(0,sys.argv[1])
import sim
from sim import *
from first_playable import ORDER,START,Seven
for n in ORDER: sim.CASES[n]=("tenements",sim.CASES[n][1])
UPS=["shovel","breath","lamp","face","stove","reel","sleeper","cool","start","papers","paper"]
class Dice:
    def __init__(s,r,out): s.r=r;s.out=out
    def random(s): v=round(s.r.random(),5);s.out.append(v);return v
class Traced(Seven):
    """Writes down what the player did and the dice of the fights and of what came of things."""
    def __init__(s,*a,**k): super().__init__(*a,**k);s.lines=[]
    def rolls(s,name,f,*a):
        own=s.r;out=[];s.r=Dice(own,out);f(*a);s.r=own;s.log.append(f"{name}:{','.join(map(str,out)) or '-'}")
    def fight(s,o): s.rolls('fight',super().fight,o)
    def after(s,w): s.log.append(f'watched:{int(w>0)}');s.rolls('after',super().after,w)
    def ask(s,opts):
        n=len(s.log);o=super().ask(opts);del s.log[n:]      # what he thought he read, after a drink, is not what it cost
        s.log.append(f"choose:{o['id']}:{o['anger']}:{o['hours']}:{o['fatigue']}:{o['sus']}");return o
    def indulge(s):
        was=dict(s.uses);super().indulge();s.log.append('vice:'+next((k for k in s.uses if s.uses[k]>was[k]),'-'))
    def dig(s,h,helped=False):
        if not helped: s.log.append(f'dig:{h}')
        super().dig(h,helped)
class Asked:
    """A player whose answers are written down."""
    def __init__(s,p): s.p=p
    def __getattr__(s,n):
        f=getattr(s.p,n)
        if not callable(f): return f
        def ask(g,*a):
            v=f(g,*a)
            if n=='choose': g.log.append(f"choose:{v['id']}:{v['anger']}:{v['hours']}:{v['fatigue']}:{v['sus']}")
            elif n in('repents','sleeps','stays_home','shows_face'): g.log.append(f'{n}:{int(bool(v))}')
            elif n=='rest': g.log.append(f'rest:{min(v,a[0])}')
            elif n in('wants_part','takes_free'): return None
            return v
        return ask
def state(g): return f"{g.anger} {g.wounds} {g.fatigue} {g.gloom} {g.sus} {g.scrap} {g.full} {sum(g.dug.values())} {int(g.wrath)} {int(g.exhausted)}{int(g.despair)}{int(g.crippled)}"
out=["# Written by scripts/rules/trace.py from the plan's scripted runs. Nobody edits it by hand."]
R=replace(man("Lodger",Rules(nights=7)),**START)
Traced.transform0=Traced.transform
P=[Ordinary,Careful,Kind,Ruthless,Repent,TwoFaced,Random_,Random_]
for i in range(240):
    pick=random.Random(i);ups=pick.sample(UPS,pick.choice((0,0,1,3)))
    g=Traced(5000+i,Asked(P[i%len(P)]()),R,None,ups,replace(HOME,use=('some','heavy','none','heavy')[i%4 if i%3 else 1]));g.log=[]
    out.append('run '+(','.join(ups) or '-'))
    # what he does goes to the night it is done in, and a night ends as the next one begins
    states={}
    class Log(list):
        def append(s,x): list.append(s,(g.night,x))
    g.log=Log()
    def setnight(self,k,v):
        if k=='night' and v>1: states[v-1]=state(self)
        object.__setattr__(self,k,v)
    T=type('T',(Traced,),{'__setattr__':setnight});g.__class__=T
    g.play()
    for n in range(1,g.night+1):
        if n>7: break
        did=' '.join(x for k,x in g.log if k==n);out.append(f"{n} {did} = {states.get(n) or 'end '+str(g.end)}")
    if g.end=='late': out[-1]+=' stands'
open(os.path.join(os.path.dirname(os.path.abspath(__file__)),'..','..','tests','data','nights.txt'),'w',newline='\n').write('\n'.join(out)+'\n')
print(len(out),'lines')
