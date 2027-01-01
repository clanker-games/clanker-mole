//! The mole men, as the mole man folder has them: how each is built and walks, and what
//! they do beside walking. Copied from its `mole_men.rs` and `moves.rs`, which say how to
//! use them; a change to a move is made there first.
#![allow(dead_code)]

/// What the fight adds to them: this game's own, and not the mole man folder's.
pub mod fight;

use engine::people::*;
use engine::{Turn3, Vec3, trig, vec3};

// The three mole men for the engine's people kit. Lengths in centimeters: times the
// game's units a centimeter, as clanker-assassins has CM.
pub struct Man { pub name: &'static str, pub build: Build, pub walk: Walk, pub speed: f32 }

/// Top heavy: the weight goes from foot to foot and the hands swing low and ahead.
pub const DIGGER: Man = Man {
    name: "digger",
    build: Build { thigh: 42.04, shin: 41.09, ankle: 9.0, toe: 13.0, heel: 6.5, upper_arm: 37.9, forearm: 33.0, spine: 57.2, head: 18.0, hip_out: 9.6, shoulder_out: 32.0, shoulder_down: 6.0 },
    walk: Walk {
        slow: Step { stride: 1.36, down: 0.66, wide: 0.15, turnout: 0.2, lift: 0.075, kick: 0.6, heel: -0.2, push: 0.5, knees_out: 0.18, low: 0.05, bounce: -0.022, sway: 0.085, drop: 0.07, hips_turn: 0.08, chest_turn: 0.17, lean: 0.08, nod: -0.05, arms: 0.13, arm_swing: 0.24, arm_out: 0.2, elbow: 0.24, elbow_swing: 0.08, hands_in: 0.12, ..Step::WALK },
        walks: 1.3, stand: Stand { wide: 0.15, apart: 0.1, turnout: 0.22, low: 0.02, lean: 0.06, nod: -0.05, arms: 0.12, arm_out: 0.2, elbow: 0.24, ..Stand::PLAIN }, ..Walk::PLAIN
    },
    speed: 108.0,
};
/// Careful and level, the steps narrow, one hand kept at his coat.
pub const LODGER: Man = Man {
    name: "lodger",
    build: Build { thigh: 42.04, shin: 41.09, ankle: 9.0, toe: 13.0, heel: 6.5, upper_arm: 31.9, forearm: 29.6, spine: 61.0, head: 16.0, hip_out: 8.6, shoulder_out: 17.5, shoulder_down: 6.0 },
    walk: Walk {
        slow: Step { stride: 1.5, down: 0.64, wide: 0.085, turnout: 0.08, lift: 0.06, kick: 0.65, heel: -0.22, push: 0.55, knees_out: 0.05, low: 0.03, bounce: -0.012, sway: 0.03, drop: 0.03, hips_turn: 0.08, chest_turn: 0.07, lean: 0.05, nod: 0.02, arms: 0.08, arm_swing: 0.24, arm_out: 0.12, elbow: 0.45, elbow_swing: 0.08, hands_in: 0.1, ..Step::WALK },
        walks: 1.4, stand: Stand { wide: 0.1, apart: 0.08, turnout: 0.12, low: 0.01, lean: 0.03, nod: 0.02, arms: 0.1, arm_out: 0.1, elbow: 0.4, ..Stand::PLAIN }, ..Walk::PLAIN
    },
    speed: 118.0,
};
/// Short legs under a barrel: quick stumping steps, feet wide and turned out.
pub const MINER: Man = Man {
    name: "miner",
    build: Build { thigh: 37.84, shin: 36.98, ankle: 8.1, toe: 11.7, heel: 5.9, upper_arm: 28.0, forearm: 27.2, spine: 49.0, head: 17.0, hip_out: 9.6, shoulder_out: 30.0, shoulder_down: 5.0 },
    walk: Walk {
        slow: Step { stride: 1.24, down: 0.63, wide: 0.19, turnout: 0.3, lift: 0.085, round: 0.03, kick: 0.5, heel: -0.15, push: 0.45, knees_out: 0.25, low: 0.05, bounce: -0.028, sway: 0.1, drop: 0.08, hips_turn: 0.13, chest_turn: 0.24, lean: 0.03, nod: 0.0, arms: 0.0, arm_swing: 0.32, arm_out: 0.34, elbow: 0.42, elbow_swing: 0.08, hands_in: 0.25, ..Step::WALK },
        walks: 1.4, stand: Stand { wide: 0.18, apart: 0.08, turnout: 0.3, low: 0.02, lean: 0.02, arms: 0.1, arm_out: 0.3, elbow: 0.5, ..Stand::PLAIN }, ..Walk::PLAIN
    },
    speed: 104.0,
};
pub const MEN: [Man; 3] = [DIGGER, LODGER, MINER];

/// The Lodger's right hand at his lapel, over what the walk does with it.
pub fn carry(man: &Man, person: &Person, pose: &mut Pose) {
    if man.name == "lodger" {
        let sways = trig::sin(person.phase * std::f32::consts::TAU);
        pose.reach(1, pose.neck + vec3(13.5 + sways, 1.0, -37.0), vec3(-0.5, 0.9, -0.7));
    }
}

/// A coat's skirt: how far ahead and behind of the hips it hangs, how far down it goes
/// from its hinge, which is 11 over the hips and 10 ahead of them or behind.
pub struct Skirt { pub ahead: f32, pub behind: f32, pub drop: f32 }
pub fn skirt(man: &Man) -> Option<Skirt> {
    match man.name {
        "digger" => Some(Skirt { ahead: 18.0, behind: 21.0, drop: 53.0 }),
        "lodger" => Some(Skirt { ahead: 17.0, behind: 19.0, drop: 70.0 }),
        _ => None,
    }
}
/// How far each of the skirt's four pieces is swung to clear the leg under it: front left,
/// front right, back left, back right, in radians, ahead more than 0. Turn each about the
/// hips' own y.
pub fn tails(build: &Build, j: &Joints, skirt: &Skirt) -> [f32; 4] { tails_at(build, j, skirt, 1.0) }
/// The same for a skirt and a body in the game's units, `cm` of them in a centimeter.
pub fn tails_at(_build: &Build, j: &Joints, skirt: &Skirt, cm: f32) -> [f32; 4] {
    let (up, right) = (j.neck - j.hips, j.hip_right);
    let frame = turn_of(up, right).inverse();
    // Cloth hangs down however he leans, until a leg is in its way.
    let way = frame.apply(vec3(0.0, 0.0, -1.0));
    let hangs = trig::atan2(way.x, -way.z).clamp(-0.4, 0.8);
    let mut turns = [0.0f32; 4];
    for side in 0..2 {
        let (hip, knee, ankle) = (j.hip_joints[side], j.knees[side], j.ankles[side]);
        let (mut front, mut back) = (hangs, -hangs);
        for (from, to, share, thick) in [(hip, knee, 0.45, 10.0), (hip, knee, 0.75, 9.0), (hip, knee, 1.0, 8.6), (knee, ankle, 0.3, 8.0), (knee, ankle, 0.55, 8.0), (knee, ankle, 0.8, 8.4)] {
            let p = frame.apply(from + (to - from) * share - j.hips);
            let down = 11.0 * cm - p.z;
            if down > skirt.drop + 4.0 * cm { continue; }
            front = front.max(trig::atan2(p.x + (thick + 1.0) * cm - skirt.ahead, down));
            back = back.max(trig::atan2(-p.x + (thick + 1.0) * cm - skirt.behind, down));
        }
        turns[side] = front;
        turns[2 + side] = -back;
    }
    turns
}

// What the three mole men do beside walking: dig, limp, sit at a camera, brawl. Each move
// is a pose a step for the engine's people kit, made of joint angles and shares of his own
// limbs, so the three do the same thing and none does it like the others. Goes with
// mole_men.rs. Times are seconds since the move began; places are in the game's units.

/// A man at the game's size: `Body::new(&LODGER, CM)`, CM the units in a centimeter. Set
/// `arm` and `leg` when he loses one or has another fitted: every move below goes by them.
#[derive(Clone)]
pub struct Body { pub man: &'static Man, pub build: Build, pub cm: f32, pub arm: Arm, pub leg: Leg }

// The numbers of the moves, for Hold::key.
pub const DIGS: u32 = 1;
pub const SITS: u32 = 2;
pub const GUARDS: u32 = 3;
pub const SWIPES: u32 = 4; // and 5 for the right hand
pub const BLOCKS: u32 = 6;
pub const SHOVES: u32 = 7;
pub const HURTS: u32 = 8;

/// A blow while it lasts: when it lands, when it is over, and how far he has gone ahead by
/// a time, less than 0 for back. The game moves him by it, and stops him at a wall.
#[derive(Clone, Copy)]
pub struct Blow { pub lands: f32, pub ends: f32, pub far: f32 }
impl Blow {
    pub fn gone(&self, time: f32) -> f32 {
        let early = self.lands * 0.35;
        self.far * soft((time - early) / (self.lands * 1.25 - early))
    }
}

/// How each of them fights: how slow his blows are, and how he stands on guard.
struct Style { slow: f32, guard: Angles, wide: f32, apart: f32 }

// A pose as numbers: hips ahead, to the right and down, in legs; the trunk's lean ahead and
// to the right; the turn of hips and chest, the left side ahead more than 0; the head down
// and to the right; then each arm, raised, out, bent and over, the left one first.
type Angles = [f32; 17];
const AHEAD: usize = 0; const LOW: usize = 2; const LEAN: usize = 3; const ASIDE: usize = 4;
const HIPS: usize = 5; const CHEST: usize = 6; const NOD: usize = 7; const TURN: usize = 8;
const LEFT: usize = 9; const RIGHT: usize = 13;

const DIGGER_FIGHTS: Style = Style { slow: 1.22, wide: 0.24, apart: 0.24, guard:
    [0.0, 0.0, 0.11, 0.24, 0.0, 0.16, 0.24, -0.02, -0.12, 0.82, 0.34, 1.0, 0.2, 0.7, 0.36, 1.12, 0.2] };
const LODGER_FIGHTS: Style = Style { slow: 0.92, wide: 0.15, apart: 0.24, guard:
    [0.0, 0.0, 0.07, 0.13, 0.0, 0.24, 0.42, 0.06, -0.25, 0.95, 0.12, 1.25, 0.2, 0.62, 0.16, 1.75, 0.3] };
const MINER_FIGHTS: Style = Style { slow: 1.05, wide: 0.27, apart: 0.2, guard:
    [0.0, 0.0, 0.13, 0.17, 0.0, 0.12, 0.2, 0.0, -0.1, 0.8, 0.5, 1.35, 0.3, 0.66, 0.5, 1.5, 0.3] };

/// What he stands on at his right: his own leg, a peg from the knee, or nothing but a crutch.
#[derive(Clone, Copy, PartialEq)]
pub enum Leg { Whole, Peg, Crutch }

/// His left arm: his own; one that bears a hook, claws or a metal hand, which works like his
/// own and is held a little out so that it shows from behind; or none under a pinned-up sleeve.
#[derive(Clone, Copy, PartialEq)]
pub enum Arm { Whole, Worn, Gone }

fn unit3(v: Vec3) -> Vec3 { v * (1.0 / v.length().max(1e-4)) }
fn soft(share: f32) -> f32 { let x = share.clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) }
/// How a crutch stands that is leant on a desk.
const LEANT: Vec3 = vec3(0.09, 0.02, 1.0);
fn blend3(a: Vec3, b: Vec3, share: f32) -> Vec3 { a + (b - a) * share }
fn blend(a: f32, b: f32, share: f32) -> f32 { a + (b - a) * share }
fn wave(turns: f32) -> f32 { trig::sin((turns - turns.floor()) * std::f32::consts::TAU) }
fn with(mut base: Angles, to: &[(usize, f32)]) -> Angles { for &(k, by) in to { base[k] += by; } base }
fn arm(base: Angles, at: usize, to: [f32; 4]) -> Angles { let mut a = base; a[at..at + 4].copy_from_slice(&to); a }

/// The numbers at a time, along a smooth line through the keys: it does not stop at each,
/// and goes past none.
fn along(keys: &[(f32, Angles)], at: f32) -> Angles {
    let n = keys.len();
    if at <= keys[0].0 { return keys[0].1; }
    if at >= keys[n - 1].0 { return keys[n - 1].1; }
    let k = keys.iter().rposition(|key| key.0 <= at).unwrap_or(0).min(n - 2);
    let (t0, t1) = (keys[k].0, keys[k + 1].0);
    let (h, x) = (t1 - t0, (at - t0) / (t1 - t0));
    std::array::from_fn(|c| {
        let rise = |i: usize| (keys[i + 1].1[c] - keys[i].1[c]) / (keys[i + 1].0 - keys[i].0);
        let tangent = |i: usize| {
            if i == 0 || i == n - 1 { return 0.0; }
            let (a, b) = (rise(i - 1), rise(i));
            if a * b <= 0.0 { 0.0 } else { 2.0 * a * b / (a + b) }
        };
        let (p, q, m, l) = (keys[k].1[c], keys[k + 1].1[c], tangent(k) * h, tangent(k + 1) * h);
        let (x2, x3) = (x * x, x * x * x);
        p * (2.0 * x3 - 3.0 * x2 + 1.0) + m * (x3 - 2.0 * x2 + x) + q * (3.0 * x2 - 2.0 * x3) + l * (x3 - x2)
    })
}

impl Body {
    pub fn new(man: &'static Man, cm: f32) -> Body {
        let b = &man.build;
        let build = Build {
            thigh: b.thigh * cm, shin: b.shin * cm, ankle: b.ankle * cm, toe: b.toe * cm, heel: b.heel * cm,
            upper_arm: b.upper_arm * cm, forearm: b.forearm * cm, spine: b.spine * cm, head: b.head * cm,
            hip_out: b.hip_out * cm, shoulder_out: b.shoulder_out * cm, shoulder_down: b.shoulder_down * cm,
        };
        Body { man, build, cm, arm: Arm::Whole, leg: Leg::Whole }
    }

    /// On guard. With one arm gone he keeps the other up before him.
    fn guard(&self) -> Angles {
        let g = self.style().guard;
        match (self.arm, self.leg) {
            (Arm::Gone, _) => { let mut a = arm(g, RIGHT, [0.92, 0.06, 1.4, 0.4]); (a[HIPS], a[CHEST], a[TURN]) = (g[HIPS] * 0.4, g[CHEST] * 0.1, g[TURN] * 0.3); a }
            (_, Leg::Crutch) => with(g, &[(AHEAD, 0.06), (LOW, -0.03), (LEAN, 0.04)]),
            _ => g,
        }
    }

    fn style(&self) -> &'static Style {
        match self.man.name { "digger" => &DIGGER_FIGHTS, "lodger" => &LODGER_FIGHTS, _ => &MINER_FIGHTS }
    }

    /// The pose of a line of numbers, over feet that are `wide` to their sides, in legs, the
    /// left one ahead by `apart` and the right behind by it.
    fn posed(&self, a: &Angles, wide: f32, apart: f32, out: [f32; 2]) -> Pose {
        let (b, leg) = (&self.build, self.build.leg());
        let mut a = *a;
        if self.arm == Arm::Gone {
            // What is left of the arm goes a little with what the whole one would do.
            let raised = 0.05 + 0.22 * a[LEFT];
            a[LEFT..LEFT + 4].copy_from_slice(&[raised, 0.36, 0.45, 0.1]);
        }
        let a = &a;
        let hips = vec3(a[AHEAD] * leg, a[1] * leg, b.stands() - a[LOW] * leg);
        let mut pose = Pose::trunk(b, hips, a[LEAN], a[ASIDE]);
        pose.twist(a[HIPS], a[CHEST]);
        pose.look(a[NOD], a[TURN]);
        for (side, &out) in out.iter().enumerate().take(2) {
            let sign = if side == 0 { -1.0 } else { 1.0 };
            let wood = side == 1 && self.leg != Leg::Whole;
            pose.step(b, side, self.foot_at(side, wide, apart), 0.0, if wood { 0.0 } else { out });
            pose.knees[side] = vec3(1.0, sign * (0.12 + 0.7 * out), 0.0);
            let k = LEFT + 4 * side;
            pose.arm(b, side, a[k], a[k + 1], a[k + 2], a[k + 3]);
        }
        pose
    }

    /// Where a foot goes in a move that stands still. On a crutch the right one is its end, by
    /// his side and not behind him.
    fn foot_at(&self, side: usize, wide: f32, apart: f32) -> Vec3 {
        let sign = if side == 0 { -1.0 } else { 1.0 };
        let at = match self.leg {
            Leg::Crutch if side == 1 => vec3(0.03, 0.34, 0.0),
            Leg::Crutch => vec3(apart * 0.5, -0.09, 0.0),
            Leg::Peg if side == 1 => vec3(-apart * 0.8, wide + 0.03, 0.0),
            _ => vec3(-sign * apart, sign * wide, 0.0),
        };
        at * self.build.leg()
    }

    /// The hand that does what a move wants of the left one, 0, or the right: with the left arm
    /// gone it is always the right, and on a crutch always the left.
    fn hand(&self, side: usize) -> usize { if self.arm == Arm::Gone { 1 } else if self.leg == Leg::Crutch { 0 } else { side } }

    // ---- walking hurt

    /// How fast he goes with so many of his wounds, 0 to 1, in units a second.
    pub fn pace(&self, hurt: f32) -> f32 { self.pace_on(hurt, self.leg) }

    /// His walk with so many of his wounds: give this one to `Person::goes` too.
    pub fn walk(&self, hurt: f32) -> Walk { self.walk_on(hurt, self.leg) }

    fn walk_whole(&self, hurt: f32) -> Walk {
        let (w, s, t) = (self.man.walk, self.man.walk.slow, self.man.walk.stand);
        Walk {
            slow: Step {
                stride: s.stride * (1.0 - 0.3 * hurt), low: s.low + 0.03 * hurt, lean: s.lean + 0.1 * hurt,
                nod: s.nod + 0.12 * hurt, arm_swing: s.arm_swing * (1.0 - 0.4 * hurt), arm_out: s.arm_out + 0.08 * hurt, ..s
            },
            walks: w.walks * (1.0 - 0.45 * hurt),
            stand: Stand {
                low: t.low + 0.035 * hurt, lean: t.lean + 0.12 * hurt, nod: t.nod + 0.15 * hurt,
                breath: 1.0 + 2.0 * hurt, breaths: 18.0 + (14.0 * hurt).round(), shift: t.shift * (1.0 - hurt), ..t
            },
            ..w
        }
    }

    /// Standing or walking, with so many of his wounds from 0 to 1. The right leg is the bad
    /// one: he is off it as soon as he can be, dips and leans over it, and drags its foot.
    /// Bring `hurt` up over half a second when a wound is new, and not at once.
    pub fn goes(&self, person: &Person, hurt: f32) -> Hold {
        let mut hold = if self.leg == Leg::Whole { self.goes_whole(person, hurt) } else { self.goes_on(person, hurt, self.leg) };
        match self.arm { Arm::Whole => {} Arm::Worn => self.bears(person, &mut hold.pose, 0.44), Arm::Gone => self.bears(person, &mut hold.pose, 0.36) }
        hold
    }

    fn goes_whole(&self, person: &Person, hurt: f32) -> Hold {
        let (b, leg) = (&self.build, self.build.leg());
        let walk = self.walk(hurt);
        let speed = person.speed() / leg;
        let mut seen = person.clone();
        // The time on the bad leg is short and on the good one long.
        const QUICK: f32 = 0.8;
        let turns = person.phase - QUICK;
        seen.phase = (person.phase + 0.42 * hurt / std::f32::consts::TAU * wave(turns)).rem_euclid(1.0);
        let mut hold = walk.hold(b, &seen);
        let pose = &mut hold.pose;
        if self.man.name == "lodger" {
            let sways = wave(seen.phase) * self.cm;
            pose.reach(1, pose.neck + vec3(13.5 * self.cm + sways, self.cm, -37.0 * self.cm), vec3(-0.5, 0.9, -0.7));
        }
        if hurt <= 0.0 { return hold; }
        let down = walk.step_at(speed).down;
        let going = speed >= walk.still;
        let on_bad = if going { (wave(seen.phase - 0.5 - down * 0.5 + 0.25)).max(0.0) } else { 0.0 };
        let dip = 0.055 * leg * hurt * on_bad * on_bad;
        pose.shift(vec3(0.0, if going { 0.0 } else { -0.07 * leg * hurt }, -dip));
        let falls = vec3(0.05, 0.15, 0.0) * (b.spine * hurt * on_bad) + vec3(0.0, if going { 0.0 } else { -0.03 * b.spine * hurt }, 0.0);
        pose.neck = pose.neck + falls;
        pose.hands = pose.hands.map(|hand| hand + falls);
        pose.look(0.12 * hurt * on_bad, 0.0);
        // The bad foot is turned out and hardly lifted.
        let out = Turn3::about_z(0.3 * hurt);
        pose.feet[1] = out.apply(pose.feet[1]);
        if let Foot::Up { over, .. } = &mut hold.feet[1] { over.z *= 1.0 - 0.5 * hurt; }
        // Badly hurt, his right hand holds his side.
        let holds = soft((hurt - 0.4) / 0.25);
        if holds > 0.0 {
            let side = pose.hips + pose.chest_right * (b.hip_out + (12.0 + 12.0 * trig::sin(holds * std::f32::consts::PI)) * self.cm) + vec3(9.0, 0.0, 9.0) * self.cm;
            let pole = vec3(-0.55, 1.0, -0.1);
            let hand = pose.hands[1] + (side - pose.hands[1]) * holds;
            let elbow = pose.elbows[1] + (pole - pose.elbows[1]) * holds;
            pose.reach(1, hand, elbow);
        }
        hold
    }

    // ---- digging

    /// How far before his feet the face of the tunnel is, for his claws to go 8 cm in.
    pub fn digs_from(&self) -> f32 { self.cm * match self.man.name { "digger" => 118.0, "lodger" => 98.0, _ => 88.0 } }

    /// The seconds of one rake with each hand.
    pub fn digs_in(&self) -> f32 { match self.man.name { "digger" => 1.04, "lodger" => 0.84, _ => 0.94 } }

    /// Digging at a tunnel's face with one hand after the other, for as long as he does.
    /// `goes_in` is when a hand goes into the earth: throw some then.
    pub fn digs(&self, time: f32) -> Hold {
        let at = time / self.digs_in();
        let hand = |at: f32| {
            let at = at - at.floor();
            let k = |raised: f32, out: f32, bent: f32, over: f32| { let mut a = [0.0; 17]; a[..4].copy_from_slice(&[raised, out, bent, over]); a };
            // Into the earth high up, down through it, by the hip, and up again by the ear.
            let round = [(0.0, k(1.78, 0.16, 0.5, 0.18)), (0.3, k(1.0, 0.1, 0.62, 0.12)), (0.47, k(0.22, 0.24, 0.72, 0.0)), (0.68, k(0.5, 0.52, 1.75, 0.1)), (0.86, k(1.45, 0.36, 1.35, 0.2))];
            let mut keys = [(0.0, [0.0; 17]); 9];
            for (i, key) in keys.iter_mut().enumerate() { let j = i + 3; *key = (round[j % 5].0 + (j / 5) as f32 - 1.0, round[j % 5].1); }
            along(&keys, at)
        };
        let (l, r) = (hand(at), hand(at + 0.5));
        let turn = wave(at + 0.17) * if self.leg == Leg::Crutch { 0.75 } else { 1.0 }; // the shoulder of the hand that is ahead goes with it
        let pulls = wave(2.0 * at - 0.1);
        let lean = match self.man.name { "digger" => 0.42, "lodger" => 0.36, _ => 0.3 };
        let mut a: Angles = [0.02 + 0.02 * pulls, -0.035 * turn, 0.15 - 0.02 * pulls, lean + 0.05 * pulls, 0.05 * turn, 0.1 * turn, 0.36 * turn, 0.05 + 0.05 * pulls, -0.1 * turn, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
        a[LEFT..LEFT + 4].copy_from_slice(&l[..4]);
        a[RIGHT..RIGHT + 4].copy_from_slice(&r[..4]);
        Hold::new(DIGS, self.posed(&a, 0.25, 0.22, [0.2, 0.45])).on_feet().over(16)
    }

    /// Whether a hand goes into the earth between the step before and this time: the left
    /// one, 0, or the right.
    pub fn goes_in(&self, time: f32, step: f32) -> Option<usize> {
        let beats = |t: f32| (t / self.digs_in() * 2.0 - 0.1).floor();
        let side = (beats(time) as i32).rem_euclid(2) as usize;
        (beats(time) > beats(time - step) && self.hand(side) == side).then_some(side)
    }

    // ---- at the camera

    /// How far behind his feet the middle of the seat is: he stands before the chair and
    /// sits back, and his feet stay.
    pub fn seat_behind(&self, seat: f32) -> f32 {
        let (b, up) = (&self.build, self.build.shin + self.build.ankle - seat - 11.0 * self.cm);
        (b.thigh * b.thigh - up * up).max(0.0).sqrt() - 2.0 * self.cm
    }

    /// Sitting on a seat `seat` high at a desk `desk` high whose edge is 18 cm ahead of the
    /// middle of his feet:
    /// `share` is how far he has sat down, 0 to 1, which the game brings up over about 1.1
    /// seconds and down again for him to stand. `time` goes on all the while.
    pub fn sits(&self, seat: f32, desk: f32, share: f32, time: f32) -> Hold {
        let (b, cm) = (&self.build, self.cm);
        let stands = self.man.walk.stand.pose(b, 0.0);
        let leg = b.leg();
        let breath = wave(time * 0.27);
        // Now and then he bends to the glass, and turns the dial.
        let near = soft((wave(time / 9.0) - 0.1) / 0.6);
        let (back, down) = (soft(share / 0.75), soft((share - 0.08) / 0.92));
        let hips = vec3(-self.seat_behind(seat) * back, 0.0, blend(b.stands(), seat + 11.0 * cm, down));
        let bows = trig::sin(share.clamp(0.0, 1.0) * std::f32::consts::PI);
        let lean = blend(0.04, 0.2 + 0.1 * near + 0.012 * breath, down) + if self.man.name == "digger" { 0.4 } else { 0.58 } * bows;
        let mut pose = Pose::trunk(b, hips, lean, 0.0);
        pose.twist(0.0, 0.1 * near * down);
        pose.look(blend(0.0, -0.1, down) + 0.25 * bows, 0.12 * wave(time / 7.0) * down);
        for side in 0..2 {
            let sign = if side == 0 { -1.0 } else { 1.0 };
            let wood = side == 1 && self.leg != Leg::Whole;
            pose.step(b, side, if wood && self.leg == Leg::Crutch { self.foot_at(1, 0.0, 0.0) } else { vec3(0.0, sign * 0.17, 0.0) * leg }, 0.0, if wood { 0.0 } else { 0.18 });
            pose.knees[side] = vec3(1.0, sign * 0.2, 0.3);
            if side == 0 && self.arm == Arm::Gone { pose.arm(b, 0, lean * 0.5 + 0.1, 0.36, 0.45, 0.1); continue; }
            pose.arm(b, side, lean + 0.25, 0.2, 0.5, 0.1);
            // From his knees up past the desk's edge and out on it; the left one goes on to the
            // dial. His arms are nearly long there, so the elbows are over the desk.
            let knee = vec3(-6.0 * cm, sign * (0.17 * leg + 4.0 * cm), b.shin + b.ankle + 11.0 * cm);
            let from = pose.shoulder(b, side);
            let (high, across) = (desk + 15.0 * cm, sign * 17.0 * cm);
            let far = 0.92 * b.arm();
            let ahead = (far * far - (from.z - high) * (from.z - high) - (from.y - across) * (from.y - across)).max(0.0).sqrt();
            let mut to = vec3(from.x + ahead, across, high);
            if side == self.hand(0) { to = to + vec3(1.0, -6.0 * sign, 10.0 + 1.2 * wave(time * 0.9)) * cm * near; }
            let hand = pose.hands[side] + (knee - pose.hands[side]) * soft(share / 0.4);
            let (lifts, goes) = (soft((share - 0.36) / 0.44), soft((share - 0.54) / 0.46));
            let hand = vec3(blend(blend(hand.x, 11.0 * cm, lifts), to.x, goes), blend(blend(hand.y, sign * (b.shoulder_out + 8.0 * cm), lifts), to.y, goes), blend(hand.z, to.z + 3.0 * cm * (1.0 - goes), lifts));
            let pole = pose.elbows[side] + (vec3(-0.3, sign, -0.25) - pose.elbows[side]) * lifts;
            pose.reach(side, hand, pole);
        }
        pose = stands.toward(&pose, soft(share / 0.2));
        Hold::new(SITS, pose).on_feet().over(14)
    }

    // ---- the brawl

    fn blow(&self, key: u32, pose: Pose, blow: Blow, time: f32) -> Hold {
        let style = self.style();
        let leg = self.build.leg();
        let mut hold = Hold::new(key, pose).on_feet().over(5);
        // One foot goes with the blow and the other comes after: the left one first going
        // ahead, and the right one first going back.
        let first = if blow.far >= 0.0 { 0 } else { 1 };
        let (from, to) = (blow.lands * 0.35, blow.lands * 1.05);
        let (after, done) = (blow.lands * 1.35, (blow.lands * 1.35 + 0.24).min(blow.ends));
        for (side, (from, to)) in [(first, (from, to)), (1 - first, (after, done))] {
            if time > from && time < to {
                let share = (time - from) / (to - from);
                let still = blow.gone(to) - blow.gone(time);
                let at = self.foot_at(side, style.wide, style.apart) + vec3(still, 0.0, 0.0);
                let high = trig::sin(share * std::f32::consts::PI) * 0.06 * leg;
                hold.feet[side] = Foot::Up { share, to: at, over: vec3(0.0, 0.0, high) };
            }
        }
        hold
    }

    fn fights(&self, a: &Angles) -> Pose { let s = self.style(); self.posed(a, s.wide, s.apart, [0.12, 0.5]) }

    /// On guard, between blows. `hurt` has him sink.
    pub fn guards(&self, time: f32, hurt: f32) -> Hold {
        let sway = wave(time * 0.8 / self.style().slow);
        let a = with(self.guard(), &[(AHEAD, 0.012 * sway), (LOW, 0.012 * wave(time * 1.6) + 0.05 * hurt), (LEAN, 0.1 * hurt), (LEFT, 0.05 * sway), (RIGHT, -0.05 * sway), (NOD, 0.1 * hurt)]);
        Hold::new(GUARDS, self.fights(&a)).on_feet().over(12)
    }

    /// A swipe with the claws: the left hand, 0, is quick and the right one hard.
    pub fn swipe(&self, side: usize) -> Blow {
        let slow = self.style().slow;
        if side == 1 && self.leg == Leg::Crutch { return Blow { lands: 0.4 * slow, ends: 0.95 * slow, far: 0.0 }; }
        if side == 0 { Blow { lands: 0.25 * slow, ends: 0.58 * slow, far: 16.0 * self.cm } } else { Blow { lands: 0.33 * slow, ends: 0.74 * slow, far: 24.0 * self.cm } }
    }
    pub fn swipes(&self, side: usize, time: f32) -> Hold {
        if side == 1 && self.leg == Leg::Crutch { return self.jabs(time); }
        let g = self.guard();
        let blow = self.swipe(side);
        let hand = self.hand(side);
        // The Digger's comes down from over his head, the Miner's up from his belt and the
        // Lodger's straight across.
        let (wind, hit, past) = match self.man.name {
            "digger" => ([1.75, 0.6, 1.15, 0.0], [1.42, 0.12, 0.3, 0.42], [0.62, -0.12, 0.5, 0.45]),
            "miner" => ([-0.3, 0.75, 0.95, 0.0], [1.15, 0.2, 0.35, 0.5], [1.85, -0.1, 0.55, 0.45]),
            _ => ([0.95, 0.95, 1.35, 0.0], [1.3, 0.16, 0.18, 0.45], [1.15, -0.3, 0.55, 0.6]),
        };
        let (at, turn) = if hand == 0 { (LEFT, -1.0) } else { (RIGHT, 1.0) };
        let hard = if side == 0 { 0.8 } else { 1.0 };
        let back = with(arm(g, at, wind), &[(CHEST, 0.42 * turn * hard), (HIPS, 0.12 * turn), (AHEAD, -0.04), (LOW, 0.03), (TURN, 0.3 * turn * hard)]);
        let on = with(arm(g, at, hit), &[(CHEST, -0.72 * turn * hard), (HIPS, -0.28 * turn * hard), (AHEAD, 0.05), (LOW, 0.04), (LEAN, 0.14), (TURN, -0.2 * turn * hard)]);
        let over = with(arm(g, at, past), &[(CHEST, -0.95 * turn * hard), (HIPS, -0.32 * turn * hard), (AHEAD, 0.06), (LOW, 0.05), (LEAN, 0.17), (TURN, -0.1 * turn * hard)]);
        let keys = [(0.0, g), (blow.lands * 0.5, back), (blow.lands, on), (blow.lands * 1.3, over), (blow.ends, g)];
        self.blow(SWIPES + side as u32, self.fights(&along(&keys, time)), blow, time)
    }

    /// The hard blow of one on a crutch: up on his good leg, he drives the end of it out from his
    /// hip. The kit has it as a foot in the air.
    fn jabs(&self, time: f32) -> Hold {
        let (b, cm, leg) = (&self.build, self.cm, self.build.leg());
        let g = self.guard();
        let blow = self.swipe(1);
        let (lands, ends) = (blow.lands, blow.ends);
        let back = with(g, &[(CHEST, -0.5), (HIPS, -0.12), (1, -0.075), (AHEAD, -0.03), (LOW, 0.05), (LEAN, 0.02), (ASIDE, -0.07)]);
        let on = with(g, &[(CHEST, 0.3), (HIPS, 0.2), (1, -0.075), (AHEAD, 0.03), (LOW, 0.06), (LEAN, 0.1), (ASIDE, -0.1)]);
        let keys = [(0.0, g), (lands * 0.6, back), (lands, on), (lands * 1.3, on), (ends, g)];
        let mut pose = self.fights(&along(&keys, time));
        // Where the bar is, from his right hip, and how the crutch lies: a turn down from level.
        let line = |at: f32| {
            let k = |x: f32, y: f32, z: f32, down: f32| { let mut a = [0.0; 17]; a[..4].copy_from_slice(&[x, y, z, down]); a };
            along(&[(0.0, k(3.0, 16.0, 0.0, 1.5)), (lands * 0.6, k(-17.0, 15.0, 15.0, 0.5)), (lands, k(-1.0, 13.0, 21.0, 0.1)), (lands * 1.25, k(0.0, 13.0, 20.0, 0.12)), (ends * 0.8, k(6.0, 17.0, 2.0, 1.2)), (ends, k(6.0, 17.0, -2.0, 1.45))], at)
        };
        let l = line(time);
        let hip = pose.hips + pose.hip_right * b.hip_out;
        let bar = hip + vec3(l[0], l[1], l[2]) * cm;
        let way = vec3(trig::cos(l[3]), -0.05, -trig::sin(l[3]));
        let tip = bar + unit3(way) * (self.bar());
        let up = time > lands * 0.22 && time < ends * 0.8;
        if up {
            pose.ankles[1] = tip + vec3(0.0, 0.0, b.ankle);
            pose.feet[1] = vec3(1.0, 0.0, 0.0);
            pose.reach(1, bar + vec3(-6.5, 0.5, 2.5) * cm, vec3(-0.8, 0.5, 0.1));
        }
        let mut hold = Hold::new(SWIPES + 1, pose).on_feet().over(7);
        if up { hold.feet[1] = Foot::Free; }
        let _ = leg;
        hold
    }

    /// Both hands to the chest and out: it does little harm and makes room.
    pub fn shove(&self) -> Blow { let slow = self.style().slow; Blow { lands: 0.27 * slow, ends: 0.66 * slow, far: 30.0 * self.cm } }
    pub fn shoves(&self, time: f32) -> Hold {
        let g = self.guard();
        let blow = self.shove();
        let both = |to: [f32; 4]| arm(arm(g, LEFT, to), RIGHT, to);
        // With one hand, its shoulder goes in behind it.
        let one = if self.hand(0) != self.hand(1) { 0.0 } else if self.hand(0) == 0 { 0.4 } else { -0.4 };
        let square = [(CHEST, -g[CHEST] - 0.6 * one), (HIPS, -g[HIPS] * 0.6), (TURN, -g[TURN])];
        let back = with(with(both([0.42, 0.42, 1.95, 0.3]), &square), &[(AHEAD, -0.07), (LOW, 0.06), (LEAN, -0.04)]);
        let on = with(with(both([1.42, 0.12, 0.22, 0.1]), &square), &[(AHEAD, 0.1), (LOW, 0.08), (LEAN, 0.2), (NOD, 0.06), (CHEST, 1.7 * one)]);
        let held = with(on, &[(AHEAD, 0.02), (LEAN, 0.05), (LEFT, 0.06), (RIGHT, 0.06)]);
        let keys = [(0.0, g), (blow.lands * 0.55, back), (blow.lands, on), (blow.lands * 1.35, held), (blow.ends, g)];
        self.blow(SHOVES, self.fights(&along(&keys, time)), blow, time)
    }

    /// Both forearms up before his face, for as long as he likes. `struck` is the seconds
    /// since a blow landed on them, more than 1 for none.
    pub fn blocks(&self, struck: f32) -> Hold {
        let g = self.guard();
        let jolt = if (0.0..0.45).contains(&struck) { soft(struck / 0.05) * soft((0.45 - struck) / 0.4) } else { 0.0 };
        let (up, bent) = match self.man.name { "digger" => (1.15, 1.35), "lodger" => (1.0, 1.55), _ => (1.12, 1.5) };
        let a = if self.arm == Arm::Gone { arm(g, RIGHT, [up + 0.05, 0.0, bent - 0.05, 0.62]) } else { arm(arm(g, LEFT, [up, 0.0, bent, if self.leg == Leg::Crutch { 0.62 } else { 0.42 }]), RIGHT, [up - 0.18, 0.0, bent + 0.05, 0.42]) };
        let a = with(a, &[(LOW, 0.05 + 0.05 * jolt), (LEAN, 0.04 - 0.16 * jolt), (NOD, 0.2 + 0.1 * jolt), (CHEST, -g[CHEST] * 0.6), (TURN, -g[TURN] * 0.6), (AHEAD, -0.07 * jolt), (LEFT, -0.12 * jolt), (RIGHT, -0.12 * jolt), (LEFT + 2, 0.12 * jolt), (RIGHT + 2, 0.12 * jolt)]);
        Hold::new(BLOCKS, self.fights(&a)).on_feet().over(6)
    }

    /// Struck: from his left, -1, his right, 1, or from ahead, 0. It throws him back a step.
    pub fn hurt(&self) -> Blow { let slow = 0.5 + 0.5 * self.style().slow; Blow { lands: 0.16 * slow, ends: 0.72 * slow, far: -26.0 * self.cm } }
    pub fn hurts(&self, from: f32, time: f32) -> Hold {
        let g = self.guard();
        let blow = self.hurt();
        let flung = [0.5, 0.55, 0.75, 0.0];
        let snap = with(arm(arm(g, LEFT, flung), RIGHT, flung), &[(LEAN, -0.32), (LOW, 0.02), (AHEAD, -0.05), (NOD, if from == 0.0 { -0.4 } else { -0.05 }), (TURN, -g[TURN] - 0.62 * from), (CHEST, 0.42 * from - 0.1), (HIPS, 0.14 * from), (ASIDE, -0.16 * from)]);
        let gut = [0.62, 0.22, 1.35, 0.75];
        let fold = with(arm(arm(g, LEFT, [0.7, 0.3, 1.1, 0.5]), RIGHT, gut), &[(LEAN, 0.2), (LOW, 0.12), (AHEAD, -0.03), (NOD, 0.32), (TURN, -g[TURN] - 0.2 * from), (CHEST, 0.1 * from)]);
        let keys = [(0.0, g), (blow.lands * 0.55, snap), (blow.lands * 2.1, fold), (blow.ends, g)];
        let mut hold = self.blow(HURTS, self.fights(&along(&keys, time)), blow, time);
        hold.over = 3;
        hold
    }

    // ---- with a leg gone: the right one

    /// How fast he goes on that leg, in units a second.
    pub fn pace_on(&self, hurt: f32, leg: Leg) -> f32 { self.man.speed * self.cm * (1.0 - 0.45 * hurt) * match leg { Leg::Whole => 1.0, Leg::Peg => 0.8, Leg::Crutch => 0.62 } }

    /// `walk` for that leg: give this one to `Person::goes` too.
    pub fn walk_on(&self, hurt: f32, leg: Leg) -> Walk {
        let w = self.walk_whole(hurt);
        let (s, t) = (w.slow, w.stand);
        match leg {
            Leg::Whole => w,
            Leg::Peg => Walk { slow: Step { stride: s.stride * 0.82, sway: s.sway + 0.035, drop: 0.0, wide: s.wide + 0.02, hips_turn: s.hips_turn + 0.05, arm_out: s.arm_out + 0.06, bounce: -0.02, ..s }, walks: w.walks * 0.8, stand: Stand { shift: 0.0, ..t }, ..w },
            Leg::Crutch => Walk { slow: Step { stride: s.stride * 0.66, down: 0.66, sway: s.sway + 0.02, drop: 0.0, lean: s.lean + 0.08, nod: s.nod + 0.05, hips_turn: 0.03, arm_out: s.arm_out + 0.08, arm_swing: s.arm_swing * 0.7, bounce: -0.03, push: 0.4, ..s }, walks: w.walks * 0.62, stand: Stand { shift: 0.0, lean: t.lean + 0.05, ..t }, ..w },
        }
    }

    /// Standing or walking on a peg or a crutch in place of his right leg. The kit still
    /// walks on two feet: the right one is the end of the peg, or of the crutch.
    pub fn goes_on(&self, person: &Person, hurt: f32, on: Leg) -> Hold {
        if on == Leg::Whole { return self.goes_whole(person, hurt); }
        let (b, leg, cm) = (&self.build, self.build.leg(), self.cm);
        let walk = self.walk_on(hurt, on);
        let going = person.speed() / leg >= walk.still;
        // Off the wood sooner than off the foot.
        let mut seen = person.clone();
        seen.phase = (person.phase + (0.2 + 0.12 * hurt) / std::f32::consts::TAU * wave(person.phase - 0.8)).rem_euclid(1.0);
        let mut hold = walk.hold(b, &seen);
        let down = walk.step_at(person.speed() / leg).down;
        let on_it = if going { wave(seen.phase - 0.5 - down * 0.5 + 0.25).max(0.0) } else { 0.0 };
        let pose = &mut hold.pose;
        // The end of it is a point: it does not roll from heel to toe.
        let flat = unit3(vec3(pose.feet[1].x, pose.feet[1].y, 0.0));
        let aside = match on { Leg::Peg => vec3(0.0, 0.05, 0.0), _ => vec3(if going { 0.06 } else { 0.1 }, 0.24, 0.0) } * leg;
        let mut lifted = 0.0;
        if let Foot::Up { share, to, over } = &mut hold.feet[1] {
            // Swung round from the hip, since no knee and no ankle lets it by.
            lifted = trig::sin(share.clamp(0.0, 1.0) * std::f32::consts::PI);
            let high = if on == Leg::Peg { 0.045 } else { 0.07 };
            (*over, *to) = (vec3(0.0, if on == Leg::Peg { 0.09 } else { 0.03 }, high) * (leg * lifted), *to + aside);
            pose.ankles[1] = *to + *over + vec3(0.0, 0.0, b.ankle);
        } else {
            pose.ankles[1] = vec3(pose.ankles[1].x, pose.ankles[1].y, b.ankle) + aside;
        }
        pose.feet[1] = flat;
        let falls = if on == Leg::Peg {
            // The hip goes up to let the peg by, and he drops onto it.
            pose.hip_right.z += 0.16 * lifted;
            pose.shift(vec3(0.0, 0.0, -0.02 * leg * on_it));
            vec3(0.02, 0.1 * on_it - 0.09 * lifted, 0.0) * b.spine
        } else {
            // His weight hangs from the crutch while the good leg goes by.
            pose.shift(vec3(0.0, if going { 0.03 * leg * on_it } else { 0.02 * leg }, 0.0));
            vec3(0.05 * lifted, 0.05 + 0.04 * on_it, 0.0) * b.spine
        };
        pose.neck = pose.neck + falls;
        pose.hands = pose.hands.map(|hand| hand + falls);
        if on == Leg::Crutch {
            self.leans(person, &mut hold, 0.0);
            return hold;
        } else if self.man.name == "lodger" {
            pose.reach(1, pose.neck + vec3(13.5, 1.0, -37.0) * cm, vec3(-0.5, 0.9, -0.7));
        }
        hold
    }

    /// How high the crutch's bar is over its end: his own crutch is cut to him.
    fn bar(&self) -> f32 { 84.0 * self.build.leg() / 83.13 }

    /// Puts his right hand on the crutch's bar, wherever the crutch stands. `goes` does it by
    /// itself; call this after every other move of one who is on a crutch, and before
    /// `Person::hold`. `sat` is how far he has sat down: he then leans it on the desk and lets go.
    pub fn leans(&self, person: &Person, hold: &mut Hold, sat: f32) {
        if hold.feet[1] == Foot::Free { return; }
        let cm = self.cm;
        let tip = Frame::level(person.feet, person.heading).place_in(person.sole(1));
        let under = hold.pose.shoulder(&self.build, 1) + vec3(1.0, 5.0, -10.0) * cm;
        let way = unit3(blend3(unit3(under - tip), LEANT, soft(sat / 0.4)));
        let hand = tip + way * (self.bar()) + vec3(-3.0, 0.5, 7.0) * cm;
        let lets = soft((sat - 0.45) / 0.4);
        let (to, pole) = (hold.pose.hands[1], hold.pose.elbows[1]);
        let mut at = blend3(hand, to, lets);
        at.z += 5.0 * cm * trig::sin(lets * std::f32::consts::PI);
        hold.pose.reach(1, at, blend3(vec3(-1.0, 0.55, 0.1), pole, lets));
    }

    /// Has him hold the left arm out from his side, over what a walk or a stand does with it: a
    /// hook, claws or a metal hand (`out` 0.44) then shows from behind him; a pinned-up sleeve hangs
    /// limp from what is left of the arm (0.36).
    pub fn bears(&self, person: &Person, pose: &mut Pose, out: f32) {
        let going = person.speed() / self.build.leg() >= self.man.walk.still;
        let swing = if going { wave(person.phase + 0.29) } else { 0.0 };
        pose.arm(&self.build, 0, 0.06 + 0.13 * swing, out, 0.42 + 0.05 * swing, 0.12);
    }

    /// Where to draw what he stands on in place of the right leg, and the stump over it. The
    /// peg hangs from the knee and the crutch stands on its end; both reach the ground where
    /// the kit has the foot. `sat` is how far he has sat down, 0 for any other move.
    pub fn prop(&self, person: &Person, joints: &Joints, on: Leg, sat: f32) -> Option<[(Vec3, Turn3); 2]> {
        let (b, cm) = (&self.build, self.cm);
        let tip = if person.stands_on(1) { person.sole(1) } else { joints.ankles[1] - vec3(0.0, 0.0, b.ankle) };
        let (hip, knee, right) = (joints.hip_joints[1], joints.knees[1], joints.hip_right);
        let up = unit3(joints.neck - joints.hips);
        // A stump hangs, and goes a little with the leg that would be there.
        let thigh = unit3(hip - knee);
        let hangs = unit3(up * 0.35 + thigh * 0.3 + vec3(0.0, 0.0, 0.5));
        let stump = (hip, turn_of(blend3(hangs, thigh, soft(sat / 0.8)), right));
        match on {
            Leg::Whole => None,
            Leg::Peg => Some([(knee, turn_of(knee - tip, right)), stump]),
            Leg::Crutch => {
                let palm = joints.wrists[1] + unit3(joints.wrists[1] - joints.elbows[1]) * (7.5 * cm);
                let way = blend3(unit3(palm - tip), LEANT, soft(sat / 0.4));
                Some([(tip, turn_of(way, right)), stump])
            }
        }
    }

    /// The joints for `coat` when the leg is gone: nothing under the stump lifts the cloth.
    pub fn without(&self, joints: &Joints, on: Leg, sat: f32) -> Joints {
        let mut joints = *joints;
        if on == Leg::Crutch {
            let hip = joints.hip_joints[1];
            let gone = 1.0 - soft(sat / 0.8);
            let knee = hip + (joints.knees[1] - hip) * 0.2 - vec3(0.0, 0.0, self.build.thigh * 0.8);
            joints.ankles[1] = blend3(joints.ankles[1], knee - vec3(0.0, 0.0, self.build.shin), gone);
            joints.knees[1] = blend3(joints.knees[1], knee, gone);
        }
        joints
    }

    /// How far to turn the four pieces of his coat's skirt, as `tails` has them. `sat` is how
    /// far he has sat down: the two at the back then go under his legs with the front ones.
    pub fn coat(&self, joints: &Joints, sat: f32) -> Option<[f32; 4]> {
        let s = skirt(self.man)?;
        let s = Skirt { ahead: s.ahead * self.cm, behind: s.behind * self.cm, drop: s.drop * self.cm };
        let mut turns = tails_at(&self.build, joints, &s, self.cm);
        let under = soft((sat - 0.3) / 0.7);
        for side in 0..2 { turns[2 + side] = blend(turns[2 + side], turns[side], under); }
        Some(turns)
    }
}
