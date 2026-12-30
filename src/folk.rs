//! The people of the street: who they are, how they are built and where they stand. They
//! are drawn from `assets/folk.mesh`, a solid a bone, with three heads for each: a whole
//! face, one that is going, and none, which is what his anger leaves of it.

use engine::people::{Build, Hold, Person, Stand, Walk};
use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::man::toward;
use crate::place::{CM, M, Place};

macro_rules! names {
    ($who:literal) => {
        [
            concat!($who, "_chest"),
            concat!($who, "_hips"),
            concat!($who, "_upper"),
            concat!($who, "_fore"),
            concat!($who, "_hand_l"),
            concat!($who, "_hand_r"),
            concat!($who, "_thigh"),
            concat!($who, "_shin"),
            concat!($who, "_foot"),
            concat!($who, "_head0"),
            concat!($who, "_head1"),
            concat!($who, "_head2"),
        ]
    };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Who {
    Docker,
    Smoker,
    Clerk,
    Foreman,
    Woman,
    Boy,
    Guard,
    Baker,
    Edda,
    Prisoner,
    Thug,
}

impl Who {
    pub const ALL: [(Who, [&'static str; 12]); 11] = [
        (Who::Docker, names!("docker")),
        (Who::Smoker, names!("smoker")),
        (Who::Clerk, names!("clerk")),
        (Who::Foreman, names!("foreman")),
        (Who::Woman, names!("woman")),
        (Who::Boy, names!("boy")),
        (Who::Guard, names!("guard")),
        (Who::Baker, names!("baker")),
        (Who::Edda, names!("edda")),
        (Who::Prisoner, names!("prisoner")),
        (Who::Thug, names!("thug")),
    ];

    /// The names of the pieces: chest, hips, upper arm, forearm, left hand, right hand,
    /// thigh, shin, foot and the three heads.
    pub fn pieces(self) -> &'static [&'static str; 12] {
        &Who::ALL[self as usize].1
    }

    /// How tall next to a grown man.
    pub fn size(self) -> f32 {
        match self {
            Who::Boy => 0.72,
            Who::Woman => 0.94,
            Who::Edda => 0.95,
            Who::Thug => 1.05,
            _ => 1.0,
        }
    }

    /// The bones `scripts/art/folk.py` drew them on.
    pub fn build(self) -> Build {
        let k = CM * self.size();
        Build {
            thigh: 41.0 * k,
            shin: 40.0 * k,
            ankle: 9.0 * k,
            toe: 13.0 * k,
            heel: 6.5 * k,
            upper_arm: 30.0 * k,
            forearm: 26.0 * k,
            spine: 54.0 * k,
            head: 16.0 * k,
            hip_out: 9.5 * k,
            shoulder_out: 19.5 * k,
            shoulder_down: 6.0 * k,
        }
    }

    /// Everyone here is tired, and it rains.
    pub fn walk(self) -> Walk {
        let mut walk = Walk::PLAIN;
        walk.slow.lean = 0.07;
        walk.slow.nod = 0.12;
        walk.slow.arm_swing *= 0.8;
        walk.stand = Stand { nod: 0.1, lean: 0.03, arms: 0.05, elbow: 0.35, ..Stand::PLAIN };
        walk
    }
}

/// What one of them does with the arms and the head while they stand or go.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Way {
    Plain,
    /// A hand goes to the mouth now and then.
    Smokes,
    /// To someone beside them, with the hands.
    Talks,
    /// The arms crossed.
    Waits,
    /// The hands behind the back.
    Bound,
    Sits,
    /// On the ground, the back to a wall and the knees up.
    Slumps,
    /// Bent to something before them, with both hands.
    Works,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Someone {
    pub who: Who,
    pub at: Vec2,
    pub faces: f32,
    pub way: Way,
    /// Where they are on their way to, if anywhere, in meters.
    pub to: Option<Vec2>,
    pub pace: f32,
    /// How far the head is turned to look at someone, and how far down it nods.
    pub looks: f32,
    pub nods: f32,
    /// How high what they stand on is.
    pub up: f32,
    /// They have stopped talking.
    pub hushed: bool,
    /// The way they face when nobody bothers them.
    pub home: f32,
    pub person: Person,
}

impl Someone {
    pub fn new(who: Who, at: Vec2, faces: f32, way: Way) -> Someone {
        let feet = (at * M).at_height(Place::Street.floor(at) * M);
        Someone { who, at, faces, way, to: None, pace: 1.1, looks: 0.0, nods: 0.0, up: 0.0, hushed: false, home: faces, person: Person::new(&who.build(), &who.walk(), feet, faces) }
    }

    /// Stands `up` meters over the street, on what is built there.
    pub fn raised(mut self, up: f32) -> Someone {
        self.up = up;
        let feet = (self.at * M).at_height((Place::Street.floor(self.at) + up) * M);
        self.person = Person::new(&self.who.build(), &self.who.walk(), feet, self.faces);
        self
    }

    /// Goes on by a step. `eyes` is where they look, if at anyone.
    pub fn steps(&mut self, place: Place, eyes: Option<Vec2>, tick: u32) {
        let mut faces = self.faces;
        if let Some(to) = self.to {
            let way = to - self.at;
            if way.length() < 0.12 {
                self.to = None;
            } else {
                let step = way.normalized() * (self.pace * DT);
                self.at += step;
                faces = toward(faces, step.angle(), 0.1);
            }
        }
        if self.to.is_none() && !matches!(self.way, Way::Slumps | Way::Sits | Way::Bound | Way::Works) {
            // Who has stopped talking turns all the way round to him, and back when he is gone.
            let to = eyes.filter(|_| self.hushed).map_or(self.home, |eyes| (eyes - self.at).angle());
            faces = toward(faces, to, 0.045);
        }
        self.faces = faces;
        let turn = eyes.map_or(0.0, |eyes| crate::man::wrapped((eyes - self.at).angle() - self.faces));
        // One who would have to look over the shoulder lets it be.
        let turn = if turn.abs() < 1.5 { turn.clamp(-1.05, 1.05) } else { 0.0 };
        self.looks += (turn - self.looks) * 0.07;
        let (build, walk) = (self.who.build(), self.who.walk());
        let up = place.floor(self.at) + self.up;
        self.person.goes(&build, &walk, (self.at * M).at_height(up * M), self.faces);
        let mut hold = walk.hold(&build, &self.person);
        self.arms(&build, &mut hold, (tick % 36_000) as f32 * DT);
        hold.pose.look(self.nods * 0.45, self.looks);
        self.person.hold(&build, &hold, |at| Some((place.floor(at.ground() * (1.0 / M)) + if self.up > 0.0 { self.up } else { 0.0 }) * M));
    }

    fn arms(&self, b: &Build, hold: &mut Hold, clock: f32) {
        let pose = &mut hold.pose;
        let own = clock + self.who as u32 as f32 * 1.7;
        let wave = |turns: f32| trig::sin(turns.fract() * std::f32::consts::TAU);
        let cm = CM * self.who.size();
        match self.way {
            Way::Talks | Way::Smokes if self.hushed => {}
            Way::Plain => {}
            Way::Smokes => {
                let up = (wave(own / 7.0) * 1.8 - 0.5).clamp(0.0, 1.0);
                let mouth = pose.neck + vec3(15.0, 5.0, 9.0) * cm;
                let low = pose.neck + vec3(20.0, 16.0, -24.0) * cm;
                pose.reach(1, low + (mouth - low) * up, vec3(-0.3, 1.0, -0.8));
                pose.arm(b, 0, 0.25, 0.1, 1.3, 0.9);
            }
            Way::Talks => {
                let beat = wave(own / 1.9) * (wave(own / 5.3) * 0.5 + 0.5);
                pose.arm(b, 1, 0.45 + 0.2 * beat, 0.2, 1.2 + 0.25 * beat, 0.25);
                pose.arm(b, 0, 0.2, 0.12, 0.5, 0.2);
                pose.look(0.05 + 0.05 * beat, 0.1 * wave(own / 3.1));
            }
            Way::Waits => {
                pose.arm(b, 0, 0.55, 0.1, 1.55, 1.15);
                pose.arm(b, 1, 0.5, 0.1, 1.6, 1.2);
            }
            Way::Bound => {
                for side in 0..2 {
                    let sign = if side == 0 { -1.0 } else { 1.0 };
                    pose.reach(side, pose.hips + vec3(-16.0, sign * 5.0, 4.0) * cm, vec3(-0.6, sign, 0.0));
                }
                pose.look(0.4, 0.0);
            }
            Way::Works => {
                let pull = wave(own / 2.6);
                pose.look(0.3, 0.0);
                for side in 0..2 {
                    let sign = if side == 0 { -1.0 } else { 1.0 };
                    pose.reach(side, pose.neck + vec3(42.0 + 5.0 * pull, sign * 9.0, -28.0 + 4.0 * pull) * cm, vec3(-0.4, sign, -0.6));
                }
            }
            Way::Slumps => {
                let breath = wave(own / 5.0) * 0.8;
                pose.shift(vec3(-30.0 * cm, 0.0, 15.0 * cm - pose.hips.z));
                pose.look(0.45, 0.0);
                for side in 0..2 {
                    let sign = if side == 0 { -1.0 } else { 1.0 };
                    pose.step(b, side, vec3(24.0 * cm, sign * 13.0 * cm, 0.0), 0.0, 0.3);
                    pose.knees[side] = vec3(0.6, sign * 0.3, 1.0);
                    pose.reach(side, vec3(12.0, sign * 9.0, 42.0 + breath) * cm, vec3(-0.2, sign, -0.4));
                }
            }
            Way::Sits => {
                let low = b.shin + b.ankle;
                pose.shift(vec3(-b.thigh * 0.85, 0.0, low - pose.hips.z + 6.0 * cm));
                for side in 0..2 {
                    let sign = if side == 0 { -1.0 } else { 1.0 };
                    pose.reach(side, vec3(-4.0 * cm, sign * 13.0 * cm, low + 14.0 * cm), vec3(-0.5, sign, -0.2));
                    pose.knees[side] = vec3(1.0, sign * 0.25, 0.2);
                }
            }
        }
    }
}
