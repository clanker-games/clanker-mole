//! The one who is played: where he is, how he is held, and the eye behind him.

use engine::people::{Hold, Person, Pose};
use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::moves::{Arm, Body, LODGER, Leg};
use crate::rules::{Place as Holds, Run, Slot, Vice};
use crate::place::{CM, M, Place};
use crate::steps::Feet;
use crate::{HURRY, Tuning};

pub fn body() -> Body {
    Body::new(&LODGER, CM)
}

/// What he is at, with the seconds since it began.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Doing {
    Walks,
    /// On a ladder, on his way `down` or up.
    Climbs { down: bool },
    Digs,
    /// In the chair: getting up from it when `up`.
    Sits { up: bool },
    Guards,
    Swipes { side: u8 },
    Shoves,
    Blocks { struck: f32 },
    /// Struck from his left, -1, ahead, 0, or his right, 1.
    Hurt { from: f32 },
    /// A hand on a lever, or a switch, before him.
    /// Something goes to his mouth.
    Takes { vice: Vice },
    /// A receiver at his ear.
    Listens,
    /// His right hand goes to where his left arm was.
    Feels,
    /// On the ground, limp.
    Down,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Man {
    pub place: Place,
    /// Between his feet, in meters, and how high they are over the ground there.
    pub at: Vec2,
    pub up: f32,
    /// The way he goes, in meters a second, and the way he faces.
    pub vel: Vec2,
    pub faces: f32,
    pub doing: Doing,
    pub time: f32,
    /// How far down he has sat, 0 to 1.
    pub sat: f32,
    /// How much of his wounds show in his walk, which comes after the wounds.
    pub limps: f32,
    /// What his left arm and his right leg are: 0 his own, 1 something worn or a stand-in, 2 nothing.
    pub arm: u8,
    pub leg: u8,
    pub person: Person,
    pub feet: Feet,
    /// Where the eye looks, and how far behind him it is.
    pub yaw: f32,
    pub pitch: f32,
    pub back: f32,
    /// The way that `up` is for the buttons.
    pub goes_by: f32,
    /// The height of the floor he is on, where there are floors over floors, and else none.
    #[serde(default)]
    pub on: Option<f32>,
}

/// How high the seat and the desk are, in centimeters.
pub const SEAT: f32 = 50.0;
pub const DESK: f32 = 82.0;
/// The seconds on a ladder, and the meters he goes on it.
pub const LADDER_TIME: f32 = 1.7;
pub const LADDER_HIGH: f32 = 2.35;

const PI: f32 = std::f32::consts::PI;
const NORTH: f32 = -std::f32::consts::FRAC_PI_2;
const SOUTH: f32 = std::f32::consts::FRAC_PI_2;
/// From here on he is in his tunnel.
const MOUTH: f32 = -1.35;
/// The middle of his den, and how far from it the eye goes round it.
const MIDDLE: Vec2 = vec2(0.0, -2.95);
const ROUND: Vec2 = vec2(2.2, 2.63);
/// How far the view is turned before the eye goes round.
const LEANS: f32 = 0.5;

/// How far down he looks as he sets out: his feet and the road before them are seen.
const PITCH: f32 = 0.2;

impl Man {
    pub fn new(place: Place, at: Vec2, faces: f32) -> Man {
        let man = body();
        let feet = (at * M).at_height(place.floor(at) * M);
        Man {
            place,
            at,
            up: 0.0,
            vel: Vec2::ZERO,
            faces,
            doing: Doing::Walks,
            time: 0.0,
            sat: 0.0,
            limps: 0.0,
            arm: 0,
            leg: 0,
            person: Person::new(&man.build, &man.walk(0.0), feet, faces),
            feet: Feet::default(),
            yaw: faces,
            pitch: PITCH,
            back: 2.4,
            goes_by: faces,
            on: None,
        }
    }

    /// His body as it is now, for the moves.
    pub fn body(&self) -> Body {
        let mut own = body();
        own.arm = [Arm::Whole, Arm::Worn, Arm::Gone][usize::from(self.arm)];
        own.leg = [Leg::Whole, Leg::Peg, Leg::Crutch][usize::from(self.leg)];
        own
    }

    /// Goes by what the rules say of his arm and his leg.
    pub fn is_made(&mut self, run: &Run) {
        self.arm = match run.place(Slot::Hand) {
            Holds::Own => 0,
            Holds::Bare => 2,
            _ => 1,
        };
        self.leg = match run.place(Slot::Legs) {
            Holds::Bare => 2,
            Holds::StandIn => 1,
            _ => 0,
        };
    }

    /// How far his crutch leans beside him, 0 to 1: it does while he has both hands to use.
    pub fn leans(&self) -> f32 {
        if matches!(self.doing, Doing::Takes { .. } | Doing::Listens | Doing::Climbs { .. }) { 1.0 } else { self.sat }
    }

    /// Puts him somewhere at once.
    pub fn put(&mut self, place: Place, at: Vec2, faces: f32) {
        (self.place, self.at, self.faces, self.yaw, self.up, self.vel) = (place, at, faces, faces, 0.0, Vec2::ZERO);
        self.goes_by = faces;
        self.pitch = PITCH;
        if place == Place::Den {
            self.yaw = if self.in_tunnel() { SOUTH } else { NORTH };
        }
        if self.person.limp.is_some() {
            return self.stands_up(at, faces);
        }
        self.person.put(self.feet(), faces);
    }

    /// Gets up from the ground at once: the picture is dark, or has been cut.
    pub fn stands_up(&mut self, at: Vec2, faces: f32) {
        let man = self.body();
        self.at = at;
        self.person = Person::new(&man.build, &man.walk(self.limps), self.feet(), faces);
        self.begins(Doing::Walks);
    }

    pub fn begins(&mut self, doing: Doing) {
        (self.doing, self.time) = (doing, 0.0);
    }

    pub fn ahead(&self) -> Vec2 {
        Vec2::from_angle(self.faces)
    }

    /// Between his feet, in the scene.
    pub fn feet(&self) -> Vec3 {
        (self.at * M).at_height((self.on.unwrap_or_else(|| self.place.floor(self.at)) + self.up) * M)
    }

    /// Puts his feet on a floor of that height, at once.
    pub fn stands_on(&mut self, on: f32) {
        self.on = Some(on);
        let man = self.body();
        self.person = Person::new(&man.build, &man.walk(self.limps), self.feet(), self.faces);
    }

    pub fn turns_view(&mut self, input: &Input, tuning: &Tuning) {
        let by = vec2(f32::from(input.look.0), f32::from(input.look.1)) * tuning.look_speed;
        self.yaw = wrapped(self.yaw + by.x);
        self.pitch = (self.pitch + by.y).clamp(-0.5, 0.85);
    }

    /// The view of his den, turned to his tunnel by a share of the way, 0 to 1.
    pub fn turns_to(&mut self, tunnel: f32) {
        (self.yaw, self.pitch) = (wrapped(NORTH + PI * tunnel), PITCH);
        self.goes_by = NORTH;
    }

    /// Goes the way the buttons say, as the eye sees it.
    pub fn walks(&mut self, input: &Input, tuning: &Tuning, dug: f32) {
        // Where the picture cuts to another side of him, he goes on as he went until the
        // buttons are let go.
        if input.axis_x() == 0.0 && input.axis_y() == 0.0 || self.place == Place::Street {
            let view = self.camera(tuning);
            self.goes_by = if self.place == Place::Street { self.yaw } else { (view.at - view.from).ground().angle() };
        }
        let ahead = Vec2::from_angle(self.goes_by);
        let to = ahead * -input.axis_y() + ahead.perpendicular() * input.axis_x();
        let slow = self.body().pace(self.limps) / body().pace(0.0);
        let pace = if input.held(HURRY) { tuning.hurry } else { tuning.pace } * slow;
        let to = if to.length() > 0.0 { to.normalized() * pace } else { to };
        self.heads(to, dug);
    }

    /// Goes round one who stands in his way.
    pub fn gives_way(&mut self, to: Vec2, dug: f32) {
        let off = self.at - to;
        let far = off.length();
        if (0.01..0.6).contains(&far) {
            // Past them a little to the side, so he is not held up by one right before him.
            let away = off * (1.0 / far) + self.vel.perpendicular() * 0.12;
            self.at = self.place.go(self.at, away * ((0.6 - far) * 0.35), dug);
        }
    }

    /// Goes on at `to`, in meters a second, with a little weight.
    pub fn heads(&mut self, to: Vec2, dug: f32) {
        self.vel += (to - self.vel) * 0.16;
        if self.vel.length() < 0.03 {
            self.vel = Vec2::ZERO;
        }
        let (was, tunnel) = (self.at, self.in_tunnel());
        // A case can have him stand where he could not walk: he comes out of there.
        let near = self.place.nearest(self.at, dug);
        self.at = if near == self.at { self.place.go(self.at, self.vel * DT, dug) } else { self.at + (near - self.at) * 0.15 + (near - self.at).normalized() * 0.01 };
        if to.length() > 0.1 {
            self.faces = toward(self.faces, to.angle(), 0.13);
        }
        self.vel = (self.at - was) * (1.0 / DT);
        if self.in_tunnel() != tunnel {
            // The view goes with him, into the tunnel and out of it.
            (self.yaw, self.pitch) = (if tunnel { NORTH } else { SOUTH }, PITCH);
        }
    }

    /// Turns to `faces` by himself.
    pub fn turns(&mut self, faces: f32) {
        self.vel = Vec2::ZERO;
        self.faces = toward(self.faces, faces, 0.12);
    }

    /// How he is held now, after the rules have moved him.
    pub fn is_held(&mut self, dug: f32, hurt: f32, tick: u32) {
        let man = self.body();
        self.time += DT;
        self.limps += (hurt - self.limps).clamp(-0.03, 0.03);
        let feet = self.feet();
        self.person.goes(&man.build, &man.walk(self.limps), feet, self.faces);
        let clock = (tick % 36_000) as f32 * DT;
        let hold = match self.doing {
            Doing::Walks => man.goes(&self.person, self.limps),
            Doing::Climbs { down } => climbs(&man, self.up, down),
            Doing::Digs => man.digs(self.time),
            Doing::Sits { .. } => man.sits(SEAT * CM, DESK * CM, self.sat, clock),
            Doing::Guards => man.guards(clock, self.limps),
            Doing::Swipes { side } => man.swipes(side.into(), self.time),
            Doing::Shoves => man.shoves(self.time),
            Doing::Blocks { struck } => man.blocks(struck),
            Doing::Hurt { from } => man.hurts(from, self.time),
            Doing::Takes { vice } => takes(&man, self.time, Some(vice)),
            Doing::Listens => takes(&man, self.time.min(1.9), None),
            Doing::Feels => feels(&man, self.time),
            Doing::Down => man.goes(&self.person, self.limps),
        };
        let mut hold = hold;
        if man.leg == Leg::Crutch && !matches!(self.doing, Doing::Walks | Doing::Takes { .. } | Doing::Listens | Doing::Climbs { .. } | Doing::Down) {
            man.leans(&self.person, &mut hold, self.sat);
        }
        let place = self.place;
        let on_ladder = matches!(self.doing, Doing::Climbs { .. });
        let _ = dug;
        self.person.hold(&man.build, &hold, |at| (!on_ladder).then(|| place.floor(at.ground() * (1.0 / M)) * M));
    }

    /// The eye goes nearer when a wall is behind him, at once, and back again slowly.
    pub fn eye_follows(&mut self, tuning: &Tuning, dug: f32) {
        let (shoulder, way) = self.eye_line();
        let room = self.place.sees(shoulder, way, tuning.back, dug).max(0.35);
        self.back = if room < self.back { room } else { self.back + (room - self.back) * 0.06 };
    }

    /// Where the eye's line begins, over his shoulder, and the way it goes back.
    fn eye_line(&self) -> (Vec2, Vec2) {
        let ahead = Vec2::from_angle(self.yaw);
        let aside = ahead.perpendicular() * 0.42;
        let open = self.place.clear(self.at + aside, 100.0);
        (if open { self.at + aside } else { self.at }, ahead * -1.0)
    }

    /// Whether he is in the tunnel, or at its mouth, and is seen from behind.
    pub fn in_tunnel(&self) -> bool {
        self.place == Place::Den && self.at.y > MOUTH
    }

    /// His den is seen from its walls, as a room in a play is, since he knows it and it is
    /// too small to walk behind him in: from the mouth of his tunnel at first, and the eye goes
    /// round the walls as the view is turned, so all of it can be seen. In the tunnel it is
    /// behind him.
    fn room(&self, tuning: &Tuning) -> Camera3 {
        let (from, at) = if self.in_tunnel() {
            // The mouse leans the view a little.
            let lean = wrapped(self.yaw - SOUTH).clamp(-0.5, 0.5) * 0.6;
            let y = (self.at.y - 2.6).max(-4.2);
            let (sin, cos) = trig::sin_cos(lean);
            (vec3(0.45, y, 1.75), vec3(0.45 - 0.45 * cos - 4.0 * sin, y - 0.45 * sin + 4.0 * cos, 0.95))
        } else {
            // A little of it leans the view, and more of it goes round.
            let off = wrapped(self.yaw - NORTH);
            let turned = if off.abs() < LEANS { off * 0.6 } else { (0.6 * LEANS + (off.abs() - LEANS) * (PI - 0.6 * LEANS) / (PI - LEANS)).copysign(off) };
            let way = Vec2::from_angle(NORTH + turned);
            let aside = way.perpendicular();
            let his = aside * (self.at - MIDDLE).dot(aside);
            let from = MIDDLE - vec2(way.x * ROUND.x, way.y * ROUND.y) + his * 0.12;
            (from.at_height(1.85), (MIDDLE + way * 2.05 + his * 0.42).at_height(1.12))
        };
        let at = at + vec3(0.0, 0.0, 0.12 - self.pitch.clamp(-0.3, 0.3) * 2.0);
        Camera3::look(from * M, at * M).angle(tuning.view_angle + 0.05).near(0.05 * M)
    }

    pub fn camera(&self, tuning: &Tuning) -> Camera3 {
        if self.place == Place::Den {
            return self.room(tuning);
        }
        let (shoulder, back) = self.eye_line();
        let (sin, cos) = trig::sin_cos(self.pitch);
        // With a wall close behind him the eye goes up over his hat instead.
        let over = (1.5 - self.back).max(0.0) * 0.55;
        let high = self.place.floor(self.at) + self.up + 1.58 + over;
        let near = (shoulder * M).at_height(high * M);
        let from = near + (back * (self.back * cos * M)).at_height((self.back * sin + 0.12) * M);
        let from = vec3(from.x, from.y, from.z.clamp(0.3 * M, 4.6 * M));
        let ahead = back * -cos;
        let at = near + vec3(ahead.x, ahead.y, -sin - over * 0.22) * (6.0 * M);
        Camera3::look(from, at).angle(tuning.view_angle).near(0.05 * M)
    }
}

/// An angle, turned toward another by a share of what is between them.
pub fn toward(from: f32, to: f32, share: f32) -> f32 {
    wrapped(from + wrapped(to - from) * share)
}

pub fn wrapped(angle: f32) -> f32 {
    let turn = std::f32::consts::TAU;
    let angle = angle.rem_euclid(turn);
    if angle > turn / 2.0 { angle - turn } else { angle }
}

/// The numbers of the moves that are this game's own: the mole men's go up to 8.
const CLIMBS: u32 = 20;
const TAKES: u32 = 22;
const FEELS: u32 = 23;

/// On a ladder, `up` meters over its foot: hand after hand on rungs 34 cm apart.
pub fn climbs(man: &Body, up: f32, down: bool) -> Hold {
    let (b, cm) = (&man.build, man.cm);
    let rung = 34.0 * cm;
    let at = up * M / rung;
    let mut pose = Pose::trunk(b, vec3(-24.0 * cm, 0.0, b.stands() - 16.0 * cm), 0.12, 0.0);
    pose.look(if down { 0.5 } else { -0.45 }, 0.15);
    for side in 0..2 {
        let sign = if side == 0 { -1.0 } else { 1.0 };
        // Each hand and foot holds a rung while he goes by it, and then takes the next.
        let hold = |at: f32| {
            let whole = at.floor();
            let part = at - whole;
            let goes = ((part - 0.6) / 0.4).clamp(0.0, 1.0);
            (whole + goes * goes * (3.0 - 2.0 * goes) - at) * rung
        };
        let other = if side == 0 { 0.0 } else { 0.5 };
        let hand = hold(at + other) + 138.0 * cm;
        let foot = hold(at + 0.5 - other) + 10.0 * cm;
        pose.reach(side, vec3(17.0 * cm, sign * 17.0 * cm, hand), vec3(-0.6, sign, -0.6));
        pose.step(b, side, vec3(8.0 * cm, sign * 11.0 * cm, foot), 0.1, 0.1);
        pose.knees[side] = vec3(1.0, sign * 0.5, 0.0);
    }
    Hold::new(CLIMBS, pose).over(14)
}

/// He lifts what is left of his arm, looks at it, and feels for the rest.
fn feels(man: &Body, time: f32) -> Hold {
    let (b, cm) = (&man.build, man.cm);
    let x = ((time - 0.3) / 1.1).clamp(0.0, 1.0);
    let share = x * x * (3.0 - 2.0 * x);
    let mut pose = Pose::trunk(b, vec3(0.0, 0.0, b.stands() - 1.5 * cm), 0.1, 0.0);
    pose.look(0.42 * share, -0.75 * share);
    for side in 0..2 {
        let sign = if side == 0 { -1.0 } else { 1.0 };
        pose.step(b, side, vec3(-sign * 4.0 * cm, sign * 11.0 * cm, 0.0), 0.0, 0.15);
        pose.knees[side] = vec3(1.0, sign * 0.15, 0.0);
        pose.arm(b, side, 0.1, 0.12, 0.4, 0.1);
    }
    let (left, right) = (pose.hands[0], pose.hands[1]);
    pose.reach(0, left + (vec3(34.0, -46.0, 112.0) * cm - left) * share, vec3(0.2, -1.0, -0.6));
    let trembles = trig::sin(time * 9.0) * 0.6 * share;
    pose.reach(1, right + (vec3(30.0, -20.0, 101.0 + trembles) * cm - right) * share, vec3(-0.2, 1.0, -0.9));
    Hold::new(FEELS, pose).on_feet().over(12)
}

/// His lips at the right side of his jaw, from the joint of his head: ahead, to his right and
/// up, in meters.
pub const LIPS: Vec3 = vec3(0.187, 0.028, 0.008);

/// The right hand goes to the table, then to his mouth, and then down in front of him.
/// To his ear, with nothing to take, it stays.
fn takes(man: &Body, time: f32, vice: Option<Vice>) -> Hold {
    let (b, cm) = (&man.build, man.cm);
    let share = |from: f32, to: f32| {
        let x = ((time - from) / (to - from)).clamp(0.0, 1.0);
        x * x * (3.0 - 2.0 * x)
    };
    let (reaches, lifts, leaves) = (share(0.1, 0.55), share(0.75, 1.35), share(2.9, 3.4));
    let mut pose = Pose::trunk(b, vec3(0.0, 0.0, b.stands() - 1.5 * cm), 0.1 + 0.16 * reaches * (1.0 - lifts), 0.0);
    // To drink he puts his head back, and his snout goes up out of the way.
    let back = match vice {
        Some(Vice::Drink) => 0.62,
        Some(Vice::Coffee) => 0.36,
        _ => 0.0,
    } * lifts * (1.0 - share(1.9, 2.35));
    pose.look(0.3 - 0.55 * lifts * (1.0 - leaves) - back, 0.0);
    for side in 0..2 {
        let sign = if side == 0 { -1.0 } else { 1.0 };
        pose.step(b, side, vec3(-sign * 4.0 * cm, sign * 11.0 * cm, 0.0), 0.0, 0.15);
        pose.knees[side] = vec3(1.0, sign * 0.15, 0.0);
        pose.arm(b, side, 0.1, 0.12, 0.4, 0.1);
    }
    let rest = pose.hands[1];
    let table = if vice.is_none() { vec3(-8.0, 34.0, 128.0) } else { vec3(46.0, 12.0, 72.0) } * cm;
    // His wrist, by how what he holds is held: beside his lips, since his snout goes on over them.
    let lips = pose.neck + (pose.face * LIPS.x + vec3(0.0, LIPS.y, 0.0) + pose.crown * LIPS.z) * M;
    let mouth = match vice {
        None => pose.neck + vec3(6.0, 19.0, -3.0) * cm,
        Some(Vice::Smoke) => lips + vec3(0.0, 16.0, -11.0) * cm,
        Some(Vice::Drink) => lips + vec3(5.0, 13.0, -7.0) * cm,
        Some(Vice::Coffee) => lips + vec3(0.0, 12.0, -14.0) * cm,
        Some(Vice::Worms) => lips + vec3(0.0, 16.0, -11.0) * cm,
    };
    let at = rest + (table - rest) * reaches;
    let at = at + (mouth - at) * lifts;
    let at = at + (pose.neck + vec3(36.0, 17.0, -24.0) * cm - at) * share(1.9, 2.35);
    pose.reach(1, at + (rest - at) * leaves, match vice {
        None => vec3(-0.3, 1.0, -0.8),
        Some(Vice::Drink | Vice::Coffee) => vec3(0.4, 1.0, -1.1),
        Some(_) => vec3(0.2, 1.0, -0.5),
    });
    Hold::new(TAKES, pose).on_feet().over(10)
}

