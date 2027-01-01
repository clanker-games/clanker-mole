//! The moves of a real fight: claws one after the other, a rip with both, a grab, a throw, a
//! hook thrown out and pulled back, a metal fist, going under and coming up; and what men with
//! a pipe or a baton do to him. Poses as `moves` has them, each by the seconds since it began.

use engine::people::*;
use engine::{Vec3, trig, vec3};

use super::*;

// The numbers of these moves, for `Hold::key`.
const CLAWS: u32 = 40; // and 41, 42, 43 for the rip
const SPRINGS: u32 = 44;
const GRABS: u32 = 45;
const HAS: u32 = 46;
const HURLS: u32 = 47;
const HOOKS: u32 = 48;
const YANKS: u32 = 49;
const FISTS: u32 = 50;
const SINKS: u32 = 51;
const BURSTS: u32 = 52;
const REBOUNDS: u32 = 53;
const BROKEN: u32 = 54;
const SWINGS: u32 = 60; // one for each blow of theirs
const OPENS: u32 = 70;
const STRUGGLES: u32 = 71;
const STUCK: u32 = 72;
const STUMBLES: u32 = 73;
const BARGES: u32 = 74;

/// What one of them does with what he has in his right hand, or without.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// From the side, with a pipe.
    Swing,
    /// Down from over his head, with both hands.
    Overhead,
    /// His shoulder first, from afar.
    Barge,
    /// A short chop, and the one that comes back after it.
    Chop,
    Back,
    /// A boot to the belly.
    Kick,
}

const SQUARE: [f32; 4] = [0.5, 0.25, 1.1, 0.2];

impl Body {
    fn moves(&self, key: u32, over: u16, keys: &[(f32, Angles)], blow: Blow, time: f32) -> Hold {
        let mut hold = self.blow(key, self.fights(&along(keys, time)), blow, time);
        hold.over = over;
        hold
    }

    /// Walking, his arms up and his back a little bent: how he goes about near one who means
    /// him harm. `wary` is how far he is from his plain walk to that, and `block` how far his
    /// forearms are up before his face, 0 to 1. `struck` is the seconds since a blow met them.
    pub fn stalks(&self, person: &Person, hurt: f32, wary: f32, block: f32, struck: f32) -> Hold {
        let mut hold = self.goes(person, hurt);
        let b = self.blocks(struck).pose;
        let at = self.fights(&self.guard());
        let pose = &mut hold.pose;
        let leg = self.build.leg();
        pose.shift(vec3(0.0, 0.0, -(0.035 + 0.02 * block) * leg * wary));
        pose.neck = pose.neck + vec3(0.07 + 0.03 * block, 0.0, -0.01) * (leg * wary);
        for side in 0..2 {
            let own = at.hands[side] - at.neck;
            let up = b.hands[side] - b.neck;
            let hand = pose.neck + own + (up - own) * block;
            let elbow = at.elbows[side] + (b.elbows[side] - at.elbows[side]) * block;
            let (was, pole) = (pose.hands[side], pose.elbows[side]);
            pose.reach(side, blend3(was, hand, wary), blend3(pole, elbow, wary));
        }
        pose.look((0.04 + 0.12 * block) * wary, 0.0);
        if self.leg == Leg::Crutch { self.leans(person, &mut hold, 0.0); }
        hold
    }

    /// His claws: right, left, and both down from over his head; 3 is the rip that answers an
    /// opening.
    pub fn claws(&self, n: usize, blow: Blow, time: f32) -> Hold {
        let g = self.guard();
        let (lands, ends) = (blow.lands, blow.ends);
        let key = CLAWS + n as u32;
        if n < 2 {
            let (at, turn) = if n == 0 { (RIGHT, 1.0) } else { (LEFT, -1.0) };
            let back = with(arm(g, at, [0.8, 1.15, 1.25, 0.0]), &[(CHEST, 0.5 * turn), (HIPS, 0.16 * turn), (AHEAD, -0.05), (LOW, 0.05), (TURN, 0.3 * turn)]);
            // The left one goes from further back, since his left shoulder is before his right.
            let wide = if n == 0 { 0.18 } else { 1.05 };
            let on = with(arm(g, at, [1.32, wide, 0.15, 0.4]), &[(CHEST, -0.8 * turn), (HIPS, -0.3 * turn), (AHEAD, 0.09), (LOW, 0.08), (LEAN, 0.22), (TURN, -0.2 * turn)]);
            let past = with(arm(g, at, [0.95, wide - 0.53, 0.5, 0.6]), &[(CHEST, -1.05 * turn), (HIPS, -0.36 * turn), (AHEAD, 0.1), (LOW, 0.1), (LEAN, 0.26), (TURN, -0.1 * turn)]);
            return self.moves(key, 4, &[(0.0, g), (lands * 0.45, back), (lands, on), (lands * 1.45, past), (ends, g)], blow, time);
        }
        let both = |a: Angles, to: [f32; 4]| arm(arm(a, LEFT, to), RIGHT, to);
        let square = [(CHEST, -g[CHEST]), (HIPS, -g[HIPS] * 0.7), (TURN, -g[TURN])];
        if n == 2 {
            let up = with(with(both(g, [2.5, 0.3, 0.75, 0.0]), &square), &[(AHEAD, -0.05), (LOW, -0.05), (LEAN, -0.22), (NOD, -0.1)]);
            let down = with(with(both(g, [1.15, 0.05, 0.1, 0.1]), &square), &[(AHEAD, 0.12), (LOW, 0.16), (LEAN, 0.5), (NOD, 0.1)]);
            let low = with(with(both(g, [0.45, 0.1, 0.35, 0.1]), &square), &[(AHEAD, 0.12), (LOW, 0.24), (LEAN, 0.66), (NOD, 0.0)]);
            return self.moves(key, 4, &[(0.0, g), (lands * 0.6, up), (lands, down), (lands * 1.35, low), (ends, g)], blow, time);
        }
        // Both hands go in low and close, and tear out to his sides.
        let back = with(with(both(g, [0.25, 0.7, 1.7, 0.0]), &square), &[(AHEAD, -0.03), (LOW, 0.16), (LEAN, 0.22)]);
        let on = with(with(both(g, [1.4, -0.12, 0.15, 0.25]), &square), &[(AHEAD, 0.14), (LOW, 0.1), (LEAN, 0.34)]);
        let tears = with(with(both(g, [1.35, 1.25, 0.25, -0.2]), &square), &[(AHEAD, 0.1), (LOW, 0.03), (LEAN, -0.02), (NOD, -0.15)]);
        self.moves(key, 3, &[(0.0, g), (lands * 0.5, back), (lands, on), (lands * 1.6, tears), (lands * 2.1, tears), (ends, g)], blow, time)
    }

    /// A blow that met a raised guard: his arm is flung back.
    pub fn rebounds(&self, time: f32, ends: f32) -> Hold {
        let g = self.guard();
        let flung = with(arm(g, RIGHT, [1.5, 0.9, 0.9, 0.0]), &[(CHEST, 0.45), (LEAN, -0.2), (AHEAD, -0.06), (LOW, 0.05)]);
        self.moves(REBOUNDS, 3, &[(0.0, flung), (ends * 0.35, flung), (ends, g)], Blow { lands: 0.1, ends, far: -14.0 * self.cm }, time)
    }

    /// His guard is beaten down: he bends over what hit him, arms hanging.
    pub fn is_broken(&self, time: f32, ends: f32) -> Hold {
        let g = self.guard();
        let down = [0.2, 0.55, 0.5, 0.0];
        let flung = with(arm(arm(g, LEFT, [1.3, 1.1, 0.6, 0.0]), RIGHT, [1.3, 1.1, 0.6, 0.0]), &[(LEAN, -0.34), (AHEAD, -0.08), (NOD, -0.2)]);
        let bent = with(arm(arm(g, LEFT, down), RIGHT, down), &[(LEAN, 0.36), (LOW, 0.16), (NOD, 0.25), (ASIDE, 0.06 * wave(time * 1.3))]);
        self.moves(BROKEN, 3, &[(0.0, g), (0.1, flung), (0.4, bent), (ends * 0.8, bent), (ends, g)], Blow { lands: 0.16, ends, far: -30.0 * self.cm }, time)
    }

    /// Off to a side, ahead or back, low over the ground: `way` is where to, ahead and right.
    pub fn springs(&self, way: (f32, f32), time: f32, ends: f32) -> Hold {
        let g = self.guard();
        let share = time / ends;
        let bow = trig::sin(share.clamp(0.0, 1.0) * std::f32::consts::PI);
        let (x, y) = way;
        let mut a = with(g, &[(LOW, 0.2 * bow), (LEAN, 0.36 * x * bow + 0.1 * bow), (ASIDE, 0.42 * y * bow), (NOD, 0.1 * bow)]);
        for at in [LEFT, RIGHT] { a[at] += 0.25 * bow; a[at + 1] += 0.3 * bow; }
        let mut pose = self.fights(&a);
        let leg = self.build.leg();
        let flies = (0.06..0.72).contains(&share);
        if flies {
            // The leg on that side goes first and the other trails.
            for side in 0..2 {
                let sign = if side == 0 { -1.0 } else { 1.0 };
                let first = if y.abs() > 0.5 { y * sign } else { x * if side == 0 { 1.0 } else { -1.0 } };
                let spread = (0.16 + 0.22 * first) * bow;
                let base = self.foot_at(side, 0.14, 0.12);
                let at = base + vec3(x * spread, y * spread, 0.0) * leg + vec3(0.0, 0.0, (0.07 + 0.05 * first.max(0.0)) * leg * bow);
                pose.step(&self.build, side, at, 0.35 * bow, 0.1);
                pose.knees[side] = vec3(1.0, sign * 0.2, 0.2);
            }
        }
        let hold = Hold::new(SPRINGS, pose).over(3);
        if flies { hold } else { hold.on_feet() }
    }

    /// His left hand goes out for a collar.
    pub fn grabs(&self, blow: Blow, time: f32) -> Hold {
        let g = self.guard();
        let back = with(arm(g, LEFT, [0.7, 0.5, 1.5, 0.0]), &[(CHEST, -0.5), (LOW, 0.05), (AHEAD, -0.03)]);
        let on = with(arm(g, LEFT, [1.5, 0.62, 0.05, 0.1]), &[(CHEST, 0.6), (HIPS, 0.15), (AHEAD, 0.12), (LOW, 0.1), (LEAN, 0.28)]);
        self.moves(GRABS, 4, &[(0.0, g), (blow.lands * 0.5, back), (blow.lands, on), (blow.lands * 1.5, on), (blow.ends, g)], blow, time)
    }

    /// He has one by the collar. `rips` is the seconds since his other hand began to go for him,
    /// if it does.
    pub fn has(&self, person: &Person, hurt: f32, rips: Option<f32>, time: f32) -> Hold {
        let mut hold = self.stalks(person, hurt, 1.0, 0.0, 9.0);
        let (cm, b) = (self.cm, &self.build);
        let pose = &mut hold.pose;
        pose.twist(0.0, 0.3);
        let shakes = wave(time * 2.3) * 1.5;
        let from = pose.shoulder(b, 0);
        pose.reach(0, from + vec3(0.9 * b.arm(), (9.0 + shakes) * cm, 2.0 * cm), vec3(-0.2, -1.0, -0.5));
        let k = |raised: f32, out: f32, bent: f32, over: f32| { let mut a = [0.0; 17]; a[..4].copy_from_slice(&[raised, out, bent, over]); a };
        let rest = k(0.35, 0.75, 1.9, 0.0);
        let a = match rips { Some(t) => along(&[(0.0, rest), (0.12, k(0.2, 1.1, 1.7, 0.0)), (0.22, k(1.15, 0.15, 0.2, 0.3)), (0.32, k(1.2, -0.2, 0.5, 0.5)), (0.46, rest)], t), None => rest };
        pose.arm(b, 1, a[0], a[1], a[2], a[3]);
        hold.key = HAS;
        hold.over = 6;
        hold
    }

    /// Swings him round and lets go.
    pub fn hurls(&self, blow: Blow, time: f32) -> Hold {
        let g = self.guard();
        let back = with(arm(arm(g, LEFT, [1.1, 0.7, 0.7, 0.0]), RIGHT, [0.9, 0.3, 1.2, 0.4]), &[(CHEST, -0.95), (HIPS, -0.35), (LOW, 0.16), (LEAN, 0.1), (AHEAD, -0.05)]);
        let on = with(arm(arm(g, LEFT, [1.6, 0.6, 0.05, 0.1]), RIGHT, [0.5, 0.9, 0.9, 0.0]), &[(CHEST, 0.75), (HIPS, 0.3), (LOW, 0.1), (LEAN, 0.4), (AHEAD, 0.14)]);
        self.moves(HURLS, 4, &[(0.0, back), (blow.lands * 0.45, back), (blow.lands, on), (blow.lands * 1.6, on), (blow.ends, g)], blow, time)
    }

    /// The hook goes out, round and long.
    pub fn hooks(&self, blow: Blow, time: f32) -> Hold {
        let g = self.guard();
        let back = with(arm(g, LEFT, [0.9, 1.35, 0.9, 0.0]), &[(CHEST, -0.75), (HIPS, -0.25), (LOW, 0.08), (AHEAD, -0.05), (TURN, 0.25)]);
        let on = with(arm(g, LEFT, [1.5, 1.1, 0.03, 0.25]), &[(CHEST, 0.85), (HIPS, 0.35), (AHEAD, 0.2), (LOW, 0.16), (LEAN, 0.46)]);
        let past = with(on, &[(LEFT + 2, 0.5), (CHEST, 0.1)]);
        self.moves(HOOKS, 4, &[(0.0, g), (blow.lands * 0.5, back), (blow.lands, on), (blow.lands * 1.5, past), (blow.ends, g)], blow, time)
    }

    /// It has caught, and he tears it back.
    pub fn yanks(&self, blow: Blow, time: f32) -> Hold {
        let g = self.guard();
        let out = with(arm(g, LEFT, [1.5, 1.05, 0.05, 0.2]), &[(CHEST, 0.8), (HIPS, 0.3), (AHEAD, 0.14), (LOW, 0.14), (LEAN, 0.36)]);
        let back = with(arm(g, LEFT, [0.35, 0.75, 1.7, 0.0]), &[(CHEST, -1.0), (HIPS, -0.4), (AHEAD, -0.12), (LOW, 0.16), (LEAN, -0.22)]);
        self.moves(YANKS, 2, &[(0.0, out), (blow.lands, back), (blow.lands * 1.8, back), (blow.ends, g)], blow, time)
    }

    /// The metal hand: drawn back for as long as he likes, `hit` the seconds since he let it go.
    pub fn fists(&self, blow: Blow, held: f32, hit: Option<f32>) -> Hold {
        let g = self.guard();
        let trembles = 0.02 * wave(held * 9.0) * (held * 1.2).min(1.0);
        let back = with(arm(g, LEFT, [-0.75, 0.5, 1.25, 0.0]), &[(CHEST, -1.15 + trembles), (HIPS, -0.4), (LOW, 0.2), (AHEAD, -0.1), (LEAN, 0.1), (TURN, 0.5), (RIGHT, 0.25)]);
        let Some(time) = hit else {
            return self.moves(FISTS, 7, &[(0.0, g), (0.26, back)], Blow { lands: 0.3, ends: 9.0, far: 0.0 }, held);
        };
        let on = with(arm(g, LEFT, [1.5, 1.2, 0.03, 0.08]), &[(CHEST, 1.0), (HIPS, 0.45), (LOW, 0.16), (AHEAD, 0.24), (LEAN, 0.42), (TURN, -0.1), (RIGHT, -0.9)]);
        let past = with(on, &[(AHEAD, 0.03), (LEFT, -0.2), (LOW, 0.03)]);
        self.moves(FISTS + 100, 2, &[(0.0, back), (blow.lands, on), (blow.lands * 2.4, past), (blow.ends, g)], blow, time)
    }

    /// Into the street head first: `share` of the way under it. He is brought down by the game.
    pub fn sinks(&self, share: f32, time: f32) -> Hold {
        let (b, leg) = (&self.build, self.build.leg());
        let bows = soft(share / 0.45);
        let mut pose = Pose::trunk(b, vec3(-0.1 * leg * bows, 0.0, b.stands() - 0.42 * leg * bows), 0.2 + 1.25 * bows, 0.0);
        pose.look(0.2, 0.0);
        for side in 0..2 {
            let sign = if side == 0 { -1.0 } else { 1.0 };
            let digs = wave(time * 4.5 + 0.5 * side as f32);
            pose.step(b, side, vec3(-sign * 0.18, sign * 0.16, 0.0) * leg, 0.5 * bows, 0.2);
            pose.knees[side] = vec3(1.0, sign * 0.3, 0.0);
            pose.arm(b, side, 1.25 + 0.5 * digs, 0.3 - 0.25 * digs, 0.35 - 0.3 * digs, 0.1);
        }
        Hold::new(SINKS, pose).over(5)
    }

    /// Up out of it, claws first.
    pub fn bursts(&self, share: f32) -> Hold {
        let (b, leg) = (&self.build, self.build.leg());
        let settles = soft((share - 0.55) / 0.45);
        let mut pose = Pose::trunk(b, vec3(0.0, 0.0, b.stands() - 0.06 * leg), 0.02 + 0.15 * settles, 0.0);
        pose.look(-0.3 * (1.0 - settles), 0.0);
        for side in 0..2 {
            let sign = if side == 0 { -1.0 } else { 1.0 };
            pose.step(b, side, vec3(-sign * 0.16, sign * 0.15, 0.0) * leg, 0.6 * (1.0 - settles), 0.2);
            pose.knees[side] = vec3(1.0, sign * 0.25, 0.0);
            pose.arm(b, side, blend(2.55, 0.8, settles), blend(0.35, 0.15, settles), blend(0.35, 1.4, settles), 0.1);
        }
        let hold = Hold::new(BURSTS, pose).over(3);
        if share > 0.6 { hold.on_feet() } else { hold }
    }

    // ---- those who fight him

    /// How one of them stands and goes with what he holds: the right hand up beside his head, or
    /// both fists. `up` is how far his guard is up.
    pub fn threatens(&self, person: &Person, armed: bool, high: f32, up: f32, struck: f32) -> Hold {
        let mut hold = self.stalks(person, 0.0, 1.0, up, struck);
        if armed && up < 0.5 {
            let pose = &mut hold.pose;
            pose.arm(&self.build, 1, 0.55 + 0.55 * high, 0.5, 1.75, 0.0);
            pose.arm(&self.build, 0, 0.75, 0.2, 1.05, 0.35);
        }
        hold
    }

    /// Drawing back for a blow, `share` of the way: a third of a second is enough to be there,
    /// and there he stays, for all to see.
    pub fn draws_back(&self, kind: Kind, share: f32, time: f32) -> Hold {
        let g = self.guard();
        let at = with(self.drawn(kind), &[(ASIDE, 0.012 * wave(time * 7.0) * share), (LOW, 0.03 * share)]);
        let a = along(&[(0.0, g), (0.55, at), (1.0, at)], share);
        let pose = self.fights(&a);
        let mut hold = Hold::new(SWINGS + kind as u32, pose).on_feet().over(7);
        if kind == Kind::Kick { self.lifts(&mut hold, soft((share - 0.25) / 0.5), 0.0); }
        hold
    }

    fn drawn(&self, kind: Kind) -> Angles {
        let g = self.guard();
        match kind {
            Kind::Swing => with(arm(g, RIGHT, [0.85, 1.4, 0.85, 0.0]), &[(CHEST, 0.85), (HIPS, 0.3), (LOW, 0.07), (AHEAD, -0.06), (TURN, -0.6)]),
            Kind::Overhead => with(arm(arm(g, RIGHT, [2.75, 0.12, 0.6, 0.1]), LEFT, [2.55, 0.0, 0.75, 0.45]), &[(CHEST, 0.0), (LOW, -0.07), (LEAN, -0.3), (AHEAD, -0.07), (NOD, -0.05)]),
            Kind::Barge => with(arm(arm(g, LEFT, [0.75, 0.15, 1.9, 0.5]), RIGHT, [0.1, 0.5, 1.5, 0.0]), &[(CHEST, 0.75), (HIPS, 0.3), (LOW, 0.26), (LEAN, 0.5), (TURN, -0.55), (NOD, -0.1)]),
            Kind::Chop => with(arm(g, RIGHT, [1.9, 0.5, 1.35, 0.0]), &[(CHEST, 0.5), (HIPS, 0.1), (LEAN, -0.06), (AHEAD, -0.03)]),
            Kind::Back => with(arm(g, RIGHT, [1.2, -0.55, 1.1, 0.6]), &[(CHEST, -0.95), (HIPS, -0.3), (LOW, 0.06), (TURN, 0.5)]),
            Kind::Kick => with(arm(arm(g, LEFT, SQUARE), RIGHT, [0.7, 0.9, 1.0, 0.0]), &[(CHEST, -0.1), (LEAN, -0.24), (AHEAD, -0.05), (LOW, 0.02)]),
        }
    }

    /// The boot: up before him, and out.
    fn lifts(&self, hold: &mut Hold, up: f32, out: f32) {
        let leg = self.build.leg();
        if up <= 0.0 { return; }
        let from = hold.pose.ankles[1];
        let knee = vec3(0.34, 0.09, 0.62) * leg;
        let hit = vec3(0.98, 0.04, 0.8) * leg;
        let to = blend3(knee, hit, out);
        hold.pose.ankles[1] = blend3(from, to, up);
        hold.pose.feet[1] = unit3(blend3(vec3(1.0, 0.0, 0.0), vec3(0.45, 0.0, 0.9), up));
        hold.pose.knees[1] = vec3(1.0, 0.15, 0.6);
        hold.feet[1] = Foot::Free;
    }

    /// The blow itself, from where it was drawn back to.
    pub fn lets_go(&self, kind: Kind, blow: Blow, time: f32) -> Hold {
        let g = self.guard();
        let (lands, ends) = (blow.lands, blow.ends);
        let from = self.drawn(kind);
        let (on, past) = match kind {
            Kind::Swing => (
                with(arm(g, RIGHT, [1.35, 0.2, 0.1, 0.35]), &[(CHEST, -0.75), (HIPS, -0.25), (LOW, 0.1), (LEAN, 0.2), (AHEAD, 0.08), (TURN, 0.1)]),
                with(arm(g, RIGHT, [1.0, -0.45, 0.5, 0.65]), &[(CHEST, -1.1), (HIPS, -0.35), (LOW, 0.13), (LEAN, 0.25), (AHEAD, 0.1), (TURN, 0.3)]),
            ),
            Kind::Overhead => (
                with(arm(arm(g, RIGHT, [1.1, 0.02, 0.1, 0.15]), LEFT, [1.05, 0.0, 0.35, 0.55]), &[(CHEST, -0.2), (LOW, 0.2), (LEAN, 0.55), (AHEAD, 0.1)]),
                with(arm(arm(g, RIGHT, [0.55, 0.02, 0.1, 0.15]), LEFT, [0.5, 0.0, 0.35, 0.55]), &[(CHEST, -0.2), (LOW, 0.32), (LEAN, 0.8), (AHEAD, 0.1), (NOD, 0.1)]),
            ),
            Kind::Barge => (with(from, &[(LEAN, 0.12)]), with(from, &[(LEAN, 0.2), (LOW, 0.05)])),
            Kind::Chop => (
                with(arm(g, RIGHT, [1.3, 0.05, 0.1, 0.15]), &[(CHEST, -0.5), (LEAN, 0.22), (AHEAD, 0.09), (LOW, 0.08)]),
                with(arm(g, RIGHT, [0.8, -0.2, 0.4, 0.4]), &[(CHEST, -0.7), (LEAN, 0.28), (AHEAD, 0.1), (LOW, 0.1)]),
            ),
            Kind::Back => (
                with(arm(g, RIGHT, [1.4, -0.55, 0.05, 0.0]), &[(CHEST, 0.15), (LEAN, 0.16), (AHEAD, 0.08), (LOW, 0.07)]),
                with(arm(g, RIGHT, [1.2, 1.2, 0.3, 0.0]), &[(CHEST, 0.6), (LEAN, 0.12), (AHEAD, 0.07), (LOW, 0.08)]),
            ),
            Kind::Kick => (with(from, &[(LEAN, -0.16), (AHEAD, 0.06)]), with(from, &[(LEAN, -0.02)])),
        };
        let keys = [(0.0, from), (lands, on), (lands * 1.0 + (ends - lands) * 0.25, past), (lands + (ends - lands) * 0.6, past), (ends, g)];
        let mut hold = self.blow(SWINGS + kind as u32, self.fights(&along(&keys, time)), blow, time);
        hold.over = 7;
        if kind == Kind::Kick {
            let down = lands + (ends - lands) * 0.4;
            if time < down { self.lifts(&mut hold, 1.0 - soft((time - lands - 0.08) / (down - lands - 0.08)), soft(time / lands)); }
        }
        hold
    }

    /// On his way, the shoulder first.
    pub fn barges(&self, person: &Person) -> Hold {
        let mut hold = self.goes(person, 0.0);
        let leg = self.build.leg();
        let pose = &mut hold.pose;
        pose.shift(vec3(0.0, 0.0, -0.12 * leg));
        pose.neck = pose.neck + vec3(0.3, 0.0, -0.12) * leg;
        pose.twist(0.0, 0.75);
        pose.arm(&self.build, 0, 0.9, 0.15, 1.95, 0.5);
        pose.arm(&self.build, 1, 0.1, 0.5, 1.5, 0.0);
        hold.key = BARGES;
        hold.over = 5;
        hold
    }

    /// Thrown open: arms wide, and no way to cover for as long as it lasts.
    pub fn is_open(&self, time: f32, ends: f32) -> Hold {
        let g = self.guard();
        let sways = wave(time * 1.1);
        let wide = with(arm(arm(g, LEFT, [0.9, 1.15, 0.7, 0.0]), RIGHT, [1.15, 1.35, 0.8, 0.0]), &[(LEAN, -0.34), (AHEAD, -0.08), (LOW, 0.06), (NOD, -0.25), (CHEST, 0.3)]);
        let reels = with(arm(arm(g, LEFT, [0.35, 0.8, 0.8, 0.0]), RIGHT, [0.3, 0.7, 0.6, 0.0]), &[(LEAN, 0.1 + 0.05 * sways), (ASIDE, 0.12 * sways), (LOW, 0.12), (NOD, 0.3), (CHEST, 0.15 * sways)]);
        self.moves(OPENS, 3, &[(0.0, g), (0.1, wide), (0.3, wide), (0.55, reels), (ends * 0.85, reels), (ends, g)], Blow { lands: 0.16, ends, far: -24.0 * self.cm }, time)
    }

    /// Pulled or pushed along on his own feet, which he can hardly keep under him.
    pub fn stumbles(&self, person: &Person, time: f32) -> Hold {
        let mut hold = self.goes(person, 0.0);
        let leg = self.build.leg();
        let way = person.go.normalized();
        let pose = &mut hold.pose;
        pose.shift(vec3(0.0, 0.0, -0.08 * leg));
        pose.neck = pose.neck + vec3(way.x * 0.36, way.y * 0.3, -0.1) * leg;
        for side in 0..2 {
            pose.arm(&self.build, side, 0.9 + 0.5 * wave(time * 2.1 + 0.4 * side as f32), 0.8, 0.5, 0.0);
        }
        hold.key = STUMBLES;
        hold.over = 3;
        hold
    }

    /// Held by the collar: up on his toes, both hands at the arm that has him.
    pub fn struggles(&self, time: f32) -> Hold {
        let g = self.guard();
        let (one, two) = (wave(time * 1.7), wave(time * 2.3));
        let a = with(arm(arm(g, LEFT, [1.25, 0.05, 1.0, 0.25]), RIGHT, [1.3 + 0.1 * two, 0.1, 0.95, 0.3]), &[(CHEST, -g[CHEST] + 0.16 * one), (HIPS, 0.1 * two), (LEAN, -0.2 + 0.05 * two), (LOW, -0.04), (ASIDE, 0.06 * one), (NOD, -0.2)]);
        Hold::new(STRUGGLES, self.fights(&a)).on_feet().over(5)
    }

    /// Down in the street to his belt, both hands on the ground before him. The game has him low.
    pub fn is_stuck(&self, deep: f32, time: f32) -> Hold {
        let (b, cm) = (&self.build, self.cm);
        let pulls = wave(time * 1.3);
        let mut pose = Pose::trunk(b, vec3(0.0, 0.0, b.stands()), 0.3 + 0.1 * pulls, 0.06 * wave(time * 0.8));
        pose.look(-0.1, 0.25 * wave(time * 0.7));
        for side in 0..2 {
            let sign = if side == 0 { -1.0 } else { 1.0 };
            pose.reach(side, vec3((34.0 + 3.0 * pulls) * cm, sign * 30.0 * cm, deep + 3.0 * cm), vec3(-0.6, sign, 0.5));
        }
        Hold::new(STUCK, pose).over(5)
    }

    /// From before his feet to the end of his longest reach, for a man like him.
    pub fn tall(&self) -> f32 {
        let b = &self.build;
        b.stands() + b.spine + b.head * 1.5
    }
}

/// Where the thing in a right hand points: from the turn of that hand.
pub fn points(turn: engine::Turn3, lies: f32) -> Vec3 {
    let (sin, cos) = trig::sin_cos(lies);
    turn.apply(vec3(cos, 0.0, -sin))
}
