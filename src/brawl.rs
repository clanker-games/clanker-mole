//! The short brawl: swipe, block and shove against one man. He shows each blow before it
//! comes, so one who watches him wins, and one who only swings does not always.

use engine::people::{Build, Fall, Person, Walk};
use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::man::{Doing, body};
use crate::moves::{Body, Man as Mole};
use crate::place::{CM, M, Place};

/// How the other one is built and goes about it: the miner's way, which is any man's.
static THUG: Mole = Mole {
    name: "thug",
    build: Build {
        thigh: 43.05,
        shin: 42.0,
        ankle: 9.45,
        toe: 13.65,
        heel: 6.8,
        upper_arm: 31.5,
        forearm: 27.3,
        spine: 56.7,
        head: 16.8,
        hip_out: 10.0,
        shoulder_out: 20.5,
        shoulder_down: 6.3,
    },
    walk: Walk::PLAIN,
    speed: 110.0,
};

pub fn thug() -> Body {
    Body::new(&THUG, CM)
}

/// How near they stand, in meters.
const NEAR: f32 = 0.98;
/// The seconds he winds up before a blow, for all to see.
const WINDS: f32 = 0.55;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum His {
    Waits,
    Winds,
    Swings,
    Covers,
    Reels,
    Falls,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Brawl {
    pub at: Vec2,
    pub faces: f32,
    pub person: Person,
    pub does: His,
    pub time: f32,
    /// How long he waits before he thinks of the next thing.
    pub waits: f32,
    /// What each of the two can still take.
    pub his: i32,
    pub mine: i32,
    /// Whether the blow that is on its way has landed.
    pub landed: bool,
    /// The seconds since it was decided, and who won.
    pub over: Option<(bool, f32)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hit {
    None,
    Him,
    Me,
    Blocked,
    Missed,
}

impl Brawl {
    /// He comes at one who stands at `at` and faces `faces`. `weak` is one who is
    /// exhausted, and `wrath` one who can't lose.
    pub fn new(at: Vec2, faces: f32, weak: bool, wrath: bool) -> Brawl {
        let his = at + Vec2::from_angle(faces) * 2.2;
        let build = thug().build;
        let faces = crate::man::wrapped(faces + std::f32::consts::PI);
        Brawl {
            at: his,
            faces,
            person: Person::new(&build, &THUG.walk, (his * M).at_height(Place::Street.floor(his) * M), faces),
            does: His::Waits,
            time: 0.0,
            waits: 1.1,
            his: if wrath { 2 } else { 4 },
            mine: if wrath { 99 } else if weak { 2 } else { 3 },
            landed: false,
            over: None,
        }
    }

    fn begins(&mut self, does: His) {
        (self.does, self.time, self.landed) = (does, 0.0, false);
    }

    /// A step of him. `doing` and `time` are what the other one does.
    pub fn steps(&mut self, doing: &mut Doing, time: &mut f32, me: Vec2, rng: &mut Rng) -> Hit {
        let mut hit = Hit::None;
        self.time += DT;
        if let Some((_, since)) = &mut self.over {
            *since += DT;
        }
        // What I do to him.
        let own = body();
        if self.over.is_none() {
            match *doing {
                Doing::Swipes { side } => {
                    let blow = own.swipe(side.into());
                    if *time >= blow.lands && *time - DT < blow.lands {
                        hit = if self.does == His::Covers { Hit::Missed } else { Hit::Him };
                        if hit == Hit::Him {
                            self.his -= 1;
                            // One who is winding up takes it and goes on.
                            if self.does != His::Winds && self.does != His::Swings || self.his <= 0 {
                                self.begins(His::Reels);
                                self.waits = 0.62;
                            }
                        }
                    }
                }
                Doing::Shoves => {
                    let blow = own.shove();
                    if *time >= blow.lands && *time - DT < blow.lands {
                        hit = Hit::Him;
                        self.begins(His::Reels);
                        self.waits = 1.15;
                    }
                }
                _ => {}
            }
            if self.his <= 0 {
                self.begins(His::Falls);
                self.over = Some((true, 0.0));
            }
        }
        // What he does to me.
        match self.does {
            His::Waits => {
                if self.time > self.waits && self.over.is_none() {
                    let covers = rng.chance(0.36);
                    self.begins(if covers { His::Covers } else { His::Winds });
                    self.waits = if covers { 0.9 + 0.5 * rng.f32() } else { WINDS };
                }
            }
            His::Covers | His::Reels if self.time > self.waits => {
                self.begins(His::Waits);
                self.waits = 0.25 + 0.55 * rng.f32();
            }
            His::Winds if self.time > self.waits => self.begins(His::Swings),
            His::Swings => {
                let blow = thug().swipe(1);
                if !self.landed && self.time >= blow.lands * 0.6 {
                    self.landed = true;
                    if let Doing::Blocks { struck } = doing {
                        *struck = 0.0;
                        hit = Hit::Blocked;
                    } else if self.over.is_none() {
                        self.mine -= 1;
                        hit = Hit::Me;
                        (*doing, *time) = (Doing::Hurt { from: 1.0 }, 0.0);
                        if self.mine <= 0 {
                            self.over = Some((false, 0.0));
                        }
                    }
                }
                if self.time > blow.ends {
                    self.begins(His::Waits);
                    self.waits = 0.5 + 0.7 * rng.f32();
                }
            }
            _ => {}
        }
        // He keeps his distance, and goes back from a shove.
        let way = self.at - me;
        let far = if self.does == His::Reels { NEAR + 0.35 } else { NEAR };
        let to = me + way.normalized() * far;
        self.at += (to - self.at) * if way.length() > 1.4 { 0.05 } else { 0.14 };
        self.faces = (me - self.at).angle();
        self.is_held();
        hit
    }

    fn is_held(&mut self) {
        let man = thug();
        let feet = (self.at * M).at_height(Place::Street.floor(self.at) * M);
        if self.does == His::Falls {
            self.falls(&man, feet);
            return;
        }
        self.person.goes(&man.build, &THUG.walk, feet, self.faces);
        let hold = match self.does {
            His::Waits | His::Falls => man.guards(self.time, 0.0),
            // The hand goes back, and stays there a moment.
            His::Winds => man.swipes(1, man.swipe(1).lands * 0.5 * (self.time / 0.3).min(1.0)),
            His::Swings => man.swipes(1, man.swipe(1).lands * 0.5 + self.time),
            His::Covers => man.blocks(9.0),
            His::Reels => man.hurts(-0.4, self.time * 0.62),
        };
        self.person.hold(&man.build, &hold, |at| Some(Place::Street.floor(at.ground() * (1.0 / M)) * M));
    }

    fn falls(&mut self, man: &Body, feet: Vec3) {
        lies(&mut self.person, &man.build, Vec2::from_angle(self.faces) * -1.6, feet.z);
    }
}

/// One goes down limp, thrown `away` in meters a second, on ground that is `ground` high.
pub fn lies(person: &mut Person, build: &Build, away: Vec2, ground: f32) {
    if person.limp.is_none() {
        person.falls(build, &Fall::over((away * M).at_height(0.5 * M), 1.5));
    }
    person.lies(build, 9.8 * M, |_, to, thick| (to.z < ground + thick).then(|| (vec3(to.x, to.y, ground + thick), vec3(0.0, 0.0, 1.0))));
}
