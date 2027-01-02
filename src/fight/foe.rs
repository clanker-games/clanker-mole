//! Those who mean him harm: a big one with a pipe, whom nothing light stops, and a quick one with
//! a baton, who covers and answers. One of them strikes at a time, and shows it first. The other
//! keeps where he can be seen.

use engine::people::{Build, Fall, Lies, Person, Walk, rising};
use engine::prelude::*;
use serde::{Deserialize, Serialize};

use super::him::Act;
use super::numbers::{self, Tuning, Who};
use super::site::Site;
use super::things::Weapon;
use super::{Event, Fight, Phase, PuffKind, turned};
use crate::man::wrapped;
use crate::moves::fight::Kind;
use crate::moves::{Blow, Body, Man};
use crate::place::{CM, M, Place};
use crate::steps::{Feet, Tread};

/// The bones their solids were drawn on, `folk::Who::build`, in centimeters.
const fn build(k: f32) -> Build {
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
static THUG: Man = Man { name: "thug", build: build(1.05), walk: Walk::PLAIN, speed: 110.0 };
static GUARD: Man = Man { name: "guard", build: build(1.0), walk: Walk::PLAIN, speed: 120.0 };

/// What one of them is at.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Does {
    /// Goes round him and waits for his turn.
    Waits,
    /// It is his turn, and he comes near enough.
    Comes { blow: usize },
    Winds { blow: usize },
    Swings { blow: usize, landed: bool },
    Covers,
    Reels,
    /// Thrown open: every blow counts double.
    Opens,
    Held,
    /// On his feet, and not where he means to go; then open, or not.
    Stumbles { open: f32 },
    /// Steps back out of a hand's way.
    Slips,
    Flies { down: bool },
    Rises,
    Stuck,
    Climbs,
    Out,
}

/// How a blow of his is given.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum How {
    Claw { last: bool },
    Rip,
    Held,
    Hook,
    Fist,
    Pulled,
    /// Meant for the one who holds him.
    Shield,
    /// A wall, the street, a crate.
    Falls,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Met {
    Nothing,
    Guard,
    Hit,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Foe {
    pub who: Who,
    pub at: Vec2,
    /// The height of the ground he is on.
    pub on: f32,
    pub vel: Vec2,
    pub faces: f32,
    /// How high his feet are over the street: under it for one who is stuck.
    pub up: f32,
    pub person: Person,
    pub does: Does,
    pub time: f32,
    pub ends: f32,
    pub health: f32,
    pub armed: bool,
    /// The blows he took in a row, and the seconds since the last.
    pub hits: u8,
    pub since: f32,
    /// He answers the blow that met his guard.
    pub answers: bool,
    /// How long he still looks out for hands.
    pub wise: f32,
    /// How far his guard is up, and the seconds since it was met.
    pub guard: f32,
    pub struck: f32,
    /// How long he has waited, and out of the picture.
    pub waited: f32,
    pub unseen: f32,
    /// The side of the picture he keeps to.
    pub side: f32,
    pub lies: Option<Lies>,
    /// He has met a wall on this way down.
    pub slammed: bool,
    pub feet: Feet,
}

impl Foe {
    pub fn new(who: Who, at: Vec2, t: &Tuning) -> Foe {
        Foe::placed(who, at.at_height(Place::Street.floor(at)), std::f32::consts::FRAC_PI_2, t)
    }

    pub fn placed(who: Who, place: Vec3, faces: f32, t: &Tuning) -> Foe {
        let (at, on) = (place.ground(), place.z);
        let man = if who == Who::Thug { &THUG } else { &GUARD };
        let body = Body::new(man, CM);
        let feet = place * M;
        Foe {
            who,
            at,
            on,
            vel: Vec2::ZERO,
            faces,
            up: 0.0,
            person: Person::new(&body.build, &man.walk, feet, faces),
            does: Does::Waits,
            time: 0.0,
            ends: 0.0,
            health: if who == Who::Thug { t.thug.health } else { t.guard.health },
            armed: true,
            hits: 0,
            since: 9.0,
            answers: false,
            wise: 0.0,
            guard: 0.0,
            struck: 9.0,
            waited: 0.0,
            unseen: 0.0,
            side: if who == Who::Thug { -1.0 } else { 1.0 },
            lies: None,
            slammed: false,
            feet: Feet::default(),
        }
    }

    pub fn body(&self) -> Body {
        Body::new(if self.who == Who::Thug { &THUG } else { &GUARD }, CM)
    }

    pub fn lives(&self) -> bool {
        self.does != Does::Out
    }

    /// Whether he is on his feet, or stuck in the street, and can be struck.
    pub fn stands(&self) -> bool {
        !matches!(self.does, Does::Out | Does::Flies { .. } | Does::Rises | Does::Climbs)
    }

    /// Whether a blow of his is on its way.
    pub fn strikes(&self) -> bool {
        matches!(self.does, Does::Winds { .. }) || matches!(self.does, Does::Swings { landed: false, .. })
    }

    pub fn begins(&mut self, does: Does, ends: f32) {
        (self.does, self.time, self.ends) = (does, 0.0, ends);
    }
}

impl Fight {
    pub fn kind(&self, k: usize) -> &numbers::Man {
        if self.foes[k].who == Who::Thug { &self.tuning.thug } else { &self.tuning.guard }
    }

    /// The blow he has drawn back or let go, if he has.
    pub fn blow_of(&self, k: usize) -> Option<&numbers::Blow> {
        match self.foes[k].does {
            Does::Winds { blow } | Does::Swings { blow, .. } => self.kind(k).blows.get(blow),
            _ => None,
        }
    }

    // ---- what is done to one of them

    /// He sees claws come, and may cover.
    pub fn sees_claws(&mut self, k: usize, _events: &mut Vec<Event>) {
        let kind = self.kind(k);
        let (covers, long) = (kind.covers, kind.covers_time);
        let foe = &self.foes[k];
        let off = wrapped((self.him.man.at - foe.at).angle() - foe.faces).abs();
        let can = matches!(foe.does, Does::Waits | Does::Comes { .. }) && off < 1.2 && foe.at.distance(self.him.man.at) < 2.7;
        if can && self.rng.chance(covers) {
            self.foes[k].begins(Does::Covers, long);
        } else if foe.does == Does::Covers {
            self.foes[k].time = self.foes[k].time.min(0.2);
        }
    }

    /// He knows a hand that comes for his collar, and steps back.
    pub fn slips_off(&mut self, k: usize, _events: &mut Vec<Event>) {
        let way = (self.foes[k].at - self.him.man.at).normalized();
        self.foes[k].vel = way * 3.4;
        self.foes[k].begins(Does::Slips, 0.42);
    }

    /// His weapon goes `way`, in meters a second.
    pub fn disarms(&mut self, k: usize, way: Vec2) {
        let foe = &mut self.foes[k];
        if !foe.armed {
            return;
        }
        foe.armed = false;
        let at = foe.at.at_height(foe.on + 1.4);
        let turn = foe.faces;
        self.weapons.push(Weapon { pipe: foe.who == Who::Thug, at, vel: way.at_height(3.2), turn, tips: 0.3, spins: 13.0 });
    }

    pub fn hurts_foe(&mut self, k: usize, harm: f32, how: How, events: &mut Vec<Event>) -> Met {
        let kind = self.kind(k).clone();
        let me = self.him.man.at;
        let fell = how == How::Falls;
        let foe = &mut self.foes[k];
        if !foe.lives() || !foe.stands() && !fell {
            return Met::Nothing;
        }
        let way = (foe.at - me).normalized();
        let off = wrapped((me - foe.at).angle() - foe.faces).abs();
        let claw = matches!(how, How::Claw { .. });
        if claw && foe.does == Does::Covers && off < 1.3 {
            foe.struck = 0.0;
            if self.rng.chance(kind.answers) {
                foe.answers = true;
            }
            let at = (foe.at - way * 0.3).at_height(foe.on + 1.35);
            self.puffs(PuffKind::Sparks, at, way * -1.0);
            return Met::Guard;
        }
        let double = if matches!(foe.does, Does::Opens | Does::Stuck) && !fell && how != How::Pulled { 2.0 } else { 1.0 };
        let behind = if claw && off > 2.0 { 1.3 } else { 1.0 };
        foe.health -= harm * double * behind;
        foe.hits = if foe.since < 1.7 { foe.hits + 1 } else { 1 };
        foe.since = 0.0;
        let at = (foe.at - way * 0.12).at_height(foe.on + foe.up + 1.25);
        self.puffs(PuffKind::Blood, at, way);
        let foe = &mut self.foes[k];
        if foe.health <= 0.0 {
            foe.health = 0.0;
            let pushed = match how {
                How::Fist => 5.0,
                How::Rip => 2.6,
                How::Falls => 0.0,
                _ => 1.7,
            };
            self.goes_down(k, way * pushed, events);
            return Met::Hit;
        }
        match how {
            How::Falls | How::Fist | How::Pulled | How::Hook | How::Held | How::Shield => {}
            How::Rip => {
                if foe.does != Does::Stuck {
                    foe.vel = way * 3.6;
                    foe.begins(Does::Reels, 0.85);
                }
            }
            How::Claw { last } => match foe.does {
                Does::Held | Does::Stuck | Does::Stumbles { .. } => {}
                // The last of a row ends it.
                Does::Opens if !last => {}
                Does::Winds { .. } | Does::Swings { landed: false, .. } if kind.tough => {}
                _ if foe.hits >= kind.patience && !last => foe.begins(Does::Covers, kind.covers_time),
                _ => {
                    foe.vel = way * if last { 3.4 } else { 1.0 };
                    foe.begins(Does::Reels, if last { kind.reels + 0.25 } else { kind.reels });
                }
            },
        }
        Met::Hit
    }

    /// He is out of it, and lies where he falls.
    fn goes_down(&mut self, k: usize, vel: Vec2, events: &mut Vec<Event>) {
        if let Act::Has { who, .. } = self.him.act
            && who == k
        {
            self.him.begins(Act::Free);
        }
        let way = Vec2::from_angle(self.foes[k].faces) * -1.0;
        self.disarms(k, way);
        let foe = &mut self.foes[k];
        let build = foe.body().build;
        if foe.person.limp.is_none() {
            foe.person.falls(&build, &Fall::over(vel.at_height(0.5) * M, 1.6));
        }
        foe.up = 0.0;
        foe.begins(Does::Out, 0.0);
        let (at, on) = (foe.at, foe.on);
        events.push(Event::Falls { at: self.heard(at, on, 0.5) });
        self.jolts(9.0, 0.6);
    }

    /// Off his feet, at `vel` in meters a second and `up`.
    pub fn is_thrown(&mut self, k: usize, vel: Vec2, up: f32, _events: &mut Vec<Event>) {
        let foe = &mut self.foes[k];
        if !foe.lives() {
            return;
        }
        let build = foe.body().build;
        foe.person.falls(&build, &Fall::over(vel.at_height(up) * M, 2.4));
        (foe.vel, foe.slammed, foe.up) = (vel, false, 0.0);
        foe.begins(Does::Flies { down: false }, 0.0);
    }

    /// Along on his feet at `vel` for so long, and then open for as long as `open` says.
    pub fn stumbles(&mut self, k: usize, vel: Vec2, ends: f32, open: Option<f32>) {
        let foe = &mut self.foes[k];
        foe.vel = vel;
        foe.slammed = false;
        foe.begins(Does::Stumbles { open: open.unwrap_or(0.0) }, ends);
    }

    // ---- what they do

    /// The one in the cellar stands at his post until somebody comes that he can see, or comes
    /// running. Behind his back one has to be near.
    fn wakes(&mut self) {
        let (me, on) = (self.him.man.at, self.him.on);
        let hurt = |k: usize| self.foes[k].health < self.kind(k).health || self.foes[k].does != Does::Waits;
        let sees = |foe: &Foe| {
            let far = foe.at.distance(me);
            let off = wrapped((me - foe.at).angle() - foe.faces).abs();
            (foe.on - on).abs() < 1.2 && far < if off < 1.4 || self.him.man.vel.length() > 3.0 { self.inside.wakes } else { self.inside.wakes * 0.45 } && self.site.sees(foe.at, foe.on, me, on)
        };
        if (0..self.foes.len()).any(|k| hurt(k) || sees(&self.foes[k])) {
            self.inside.calm = false;
            self.gap = self.tuning.turns.first;
            self.tells_once("wakes", "Yellow can be blocked. Red has to be dodged.");
        }
    }

    /// The next place on his way to him, when he can't go there straight.
    fn way_round(&self, k: usize) -> Option<Vec2> {
        let foe = &self.foes[k];
        let (me, on) = (self.him.man.at, self.him.on);
        let near = self.site == Site::Street || self.level(k) && self.straight(foe.at, foe.on, me, on);
        (!near).then(|| self.leads(foe.at, foe.on, me, on))
    }

    pub fn foes_step(&mut self, events: &mut Vec<Event>) {
        if self.inside.calm {
            self.wakes();
        }
        for k in 0..self.foes.len() {
            let foe = &mut self.foes[k];
            foe.time += DT;
            foe.since += DT;
            foe.struck += DT;
            foe.wise = (foe.wise - DT).max(0.0);
            let seen = self.sees(self.foes[k].at);
            let foe = &mut self.foes[k];
            foe.unseen = if seen { 0.0 } else { foe.unseen + DT };
            foe.waited = if foe.does == Does::Waits { foe.waited + DT } else { 0.0 };
            let up = if foe.does == Does::Covers { 1.0 } else { 0.0 };
            foe.guard += (up - foe.guard) * 0.3;
            self.foe_goes_on(k, events);
        }
        self.whose_turn(events);
    }

    /// One strikes at a time, and not at once after the other.
    fn whose_turn(&mut self, _events: &mut [Event]) {
        let busy = self.foes.iter().any(|foe| matches!(foe.does, Does::Comes { .. } | Does::Winds { .. } | Does::Swings { .. }));
        if busy || self.phase != Phase::Fights || self.inside.calm {
            return;
        }
        let deep = matches!(self.him.act, Act::Sinks | Act::Under);
        self.gap = if deep { self.gap.max(0.45) } else { self.gap - DT };
        if self.gap > 0.0 {
            return;
        }
        let waits = self.tuning.turns.unseen;
        let can = |foe: &Foe| foe.does == Does::Waits && foe.waited > 0.15 && (foe.unseen <= 0.0 || foe.unseen > waits);
        let all: Vec<usize> = (0..self.foes.len()).filter(|&k| can(&self.foes[k]) && self.way_round(k).is_none()).collect();
        let Some(&k) = all.iter().find(|&&k| k != self.last).or(all.first()) else { return };
        // The same one again only while the other can't.
        self.last = k;
        let far = self.foes[k].at.distance(self.him.man.at);
        let hides = self.him.blocks && self.him.raised > 0.7;
        let armed = self.foes[k].armed;
        let worth = |blow: &numbers::Blow| {
            let fits = match blow.kind {
                Kind::Barge => f32::from(u8::from((2.4..6.5).contains(&far))),
                Kind::Overhead => f32::from(u8::from(armed)),
                _ => 1.0,
            };
            blow.often * fits * if hides && blow.red { 2.6 } else { 1.0 }
        };
        let blows = &self.kind(k).blows;
        let whole: f32 = blows.iter().map(worth).sum();
        let mut at = self.rng.f32() * whole;
        let blows = &self.kind(k).blows;
        let blow = blows.iter().position(|blow| {
            at -= worth(blow);
            at < 0.0
        });
        self.foes[k].begins(Does::Comes { blow: blow.unwrap_or(0) }, 2.6);
    }

    fn winds(&mut self, k: usize, blow: usize, share: f32, events: &mut Vec<Event>) {
        let own = self.kind(k).blows[blow];
        let slow = if self.foes[k].unseen > 0.0 { self.tuning.turns.unseen_slow } else { 1.0 };
        // One at a time: whoever else was on his way waits.
        for (j, foe) in self.foes.iter_mut().enumerate() {
            if j != k && matches!(foe.does, Does::Comes { .. }) {
                foe.begins(Does::Waits, 0.0);
            }
        }
        let foe = &mut self.foes[k];
        foe.begins(Does::Winds { blow }, own.winds * share * slow);
        foe.answers = false;
        let (at, on) = (foe.at, foe.on);
        events.push(Event::Winds { at: self.heard(at, on, 1.5), red: own.red });
    }

    /// How far one of them reaches with a blow: less with nothing in his hand.
    fn reach(&self, k: usize, blow: &numbers::Blow) -> f32 {
        let with = !matches!(blow.kind, Kind::Barge | Kind::Kick);
        blow.reach - if with && !self.foes[k].armed { 0.35 } else { 0.0 }
    }

    fn foe_goes_on(&mut self, k: usize, events: &mut Vec<Event>) {
        let t = self.tuning.turns;
        let me = self.him.man.at;
        let (at, time, ends) = (self.foes[k].at, self.foes[k].time, self.foes[k].ends);
        let to = me - at;
        let fights = self.phase == Phase::Fights;
        match self.foes[k].does {
            Does::Waits => self.goes_round(k),
            Does::Comes { blow } => {
                let own = self.kind(k).blows[blow];
                let reach = self.reach(k, &own);
                let near = match own.kind {
                    Kind::Barge => 4.4,
                    _ => reach + own.far * 0.6 - 0.1,
                };
                if matches!(self.him.act, Act::Sinks | Act::Under) || !fights || time > ends {
                    self.foes[k].begins(Does::Waits, 0.0);
                    self.gap = self.gap.max(0.3);
                } else if let Some(next) = self.way_round(k) {
                    self.goes_by_way(k, next);
                } else if to.length() < near {
                    self.winds(k, blow, 1.0, events);
                } else {
                    let fast = if to.length() > 3.4 { self.kind(k).chase } else { self.kind(k).pace * 1.5 };
                    self.foe_heads(k, to.normalized() * fast, 0.14);
                    self.foe_faces(k, to.angle(), 0.2);
                }
            }
            Does::Winds { blow } => {
                self.foe_heads(k, Vec2::ZERO, 0.2);
                // He goes with one who walks about, and not with one who springs aside at the end.
                if time < ends * 0.8 && !matches!(self.him.act, Act::Sinks | Act::Under) {
                    self.foe_faces(k, to.angle(), 0.16);
                }
                if time > ends {
                    let long = self.kind(k).blows[blow].ends;
                    self.foes[k].begins(Does::Swings { blow, landed: false }, long);
                    events.push(Event::Comes { at: self.heard(at, self.foes[k].on, 1.3) });
                }
            }
            Does::Swings { blow, landed } => self.swings(k, blow, landed, events),
            Does::Covers => {
                self.foe_faces(k, to.angle(), 0.2);
                self.foe_heads(k, Vec2::ZERO, 0.2);
                // Not while the other one is at it.
                let free = fights && !self.foes.iter().enumerate().any(|(j, foe)| j != k && foe.strikes());
                if self.foes[k].answers && self.foes[k].struck > 0.14 && free {
                    self.winds(k, 0, 0.82, events);
                } else if time > ends {
                    // One who has had enough of it strikes back.
                    let enough = self.foes[k].hits >= self.kind(k).patience && self.foes[k].since < 1.4 && to.length() < 2.4 && free;
                    self.foes[k].hits = 0;
                    if enough { self.winds(k, 0, 1.0, events) } else { self.foes[k].begins(Does::Waits, 0.0) }
                }
            }
            Does::Reels | Does::Slips => {
                let vel = self.foes[k].vel * 0.9;
                self.foe_slides(k, vel);
                if time > ends {
                    self.foes[k].begins(Does::Waits, 0.0);
                }
            }
            Does::Opens => {
                if time < 0.2 {
                    let back = (at - me).normalized() * 1.3;
                    self.foe_slides(k, back);
                } else {
                    self.foes[k].vel = Vec2::ZERO;
                }
                if time > ends {
                    self.foes[k].begins(Does::Waits, 0.0);
                }
            }
            Does::Held => self.foes[k].vel = Vec2::ZERO,
            Does::Stumbles { open } => {
                let vel = self.foes[k].vel;
                let was = at;
                self.foe_slides(k, vel);
                let gone = self.foes[k].at.distance(was);
                let fast = vel.length() * DT;
                // Toward him he stops before him.
                let met = open > 0.0 && self.foes[k].at.distance(me) < 1.02;
                if gone < fast * 0.5 && fast > 0.03 {
                    self.slams(k, vel, events);
                    self.foes[k].begins(Does::Opens, t.slam_open);
                } else if let Some(j) = (0..self.foes.len()).find(|&j| j != k && self.foes[j].stands() && self.foes[j].at.distance(self.foes[k].at) < 0.86) {
                    // Into the other one: both go down.
                    self.hurts_foe(k, t.falls, How::Falls, events);
                    self.hurts_foe(j, t.falls, How::Falls, events);
                    events.push(Event::Slams { at: self.heard(at, self.foes[k].on, 1.0) });
                    self.is_thrown(j, vel * 0.6, 1.0, events);
                    self.is_thrown(k, vel * 0.4, 0.8, events);
                } else if time > ends || met {
                    if open > 0.0 { self.foes[k].begins(Does::Opens, open) } else { self.is_thrown(k, vel * 0.7, 0.6, events) }
                }
                self.foe_faces(k, (me - at).angle(), 0.1);
            }
            Does::Flies { down } => self.flies(k, down, events),
            Does::Rises => {
                if time > ends {
                    self.foes[k].begins(Does::Waits, 0.0);
                    self.foes[k].hits = 0;
                }
            }
            Does::Stuck => {
                self.foes[k].vel = Vec2::ZERO;
                self.foes[k].up = -0.86 * (time / 0.16).clamp(0.0, 1.0);
                self.foe_faces(k, to.angle(), 0.03);
                if time > ends {
                    self.foes[k].begins(Does::Climbs, 0.75);
                }
            }
            Does::Climbs => {
                self.foes[k].up = -0.86 * (1.0 - (time / ends).clamp(0.0, 1.0).powi(2));
                if time > ends {
                    self.foes[k].up = 0.0;
                    self.foes[k].begins(Does::Waits, 0.0);
                }
            }
            Does::Out => {
                let (build, site) = (self.foes[k].body().build, self.site);
                if time < 4.0 {
                    self.foes[k].person.lies(&build, 9.8 * M, |from, to, thick| site.meets(from, to, thick));
                }
            }
        }
    }

    /// Along the stairs and through the doors after him.
    fn goes_by_way(&mut self, k: usize, next: Vec2) {
        let (to, chase) = (next - self.foes[k].at, self.kind(k).chase);
        self.foe_heads(k, to.normalized() * chase, 0.12);
        if to.length() > 0.1 {
            self.foe_faces(k, to.angle(), 0.16);
        }
    }

    /// Before him, to his own side of the picture, and a little further off than he can reach.
    fn goes_round(&mut self, k: usize) {
        if self.inside.calm {
            return self.foe_heads(k, Vec2::ZERO, 0.1);
        }
        if self.phase == Phase::Fights
            && !matches!(self.him.act, Act::Sinks | Act::Under)
            && let Some(next) = self.way_round(k)
        {
            return self.goes_by_way(k, next);
        }
        let man = &self.him.man;
        let me = man.at;
        let kind = self.kind(k);
        let (ring, pace, chase) = (kind.ring, kind.pace, kind.chase);
        let foe = &self.foes[k];
        let to = me - foe.at;
        let deep = matches!(self.him.act, Act::Sinks | Act::Under);
        let fights = self.phase == Phase::Fights;
        let wave = trig::sin((self.tick % 36_000) as f32 * DT * 0.7 + k as f32 * 2.0);
        let alone = self.left() < 2;
        let bearing = man.yaw + if alone { 0.26 } else { foe.side * 0.56 } + 0.12 * wave;
        let goal = me + Vec2::from_angle(bearing) * (ring + 0.25 * wave);
        let goal = if self.open(goal, foe.on) { goal } else { me + (foe.at - me).normalized() * ring };
        let way = goal - foe.at;
        let (vel, share) = if !fights {
            (Vec2::ZERO, 0.1)
        } else if deep {
            // He goes from where the street heaves, once he has seen it.
            let flees = to.length() < 2.6 && self.him.time > 0.5;
            (if flees { to.normalized() * (-pace * 0.9) } else { Vec2::ZERO }, 0.08)
        } else if to.length() > 5.0 {
            (way.normalized() * chase, 0.1)
        } else if way.length() > 0.35 {
            // Round him, and not through him.
            let straight = way.normalized();
            let out = (foe.at - me).normalized();
            let near = ((ring - 0.5 - to.length()) / 0.8).clamp(0.0, 1.0);
            let round = if to.length() < ring + 0.6 { straight - out * straight.dot(out).min(0.0) } else { straight };
            ((round.normalized() + out * near).normalized() * pace, 0.08)
        } else {
            (Vec2::ZERO, 0.08)
        };
        self.foe_heads(k, vel, share);
        self.foe_faces(k, to.angle(), 0.14);
        // The two of them change sides when they cross.
        if self.foes.len() == 2 && self.foes[0].does == Does::Waits && self.foes[1].does == Does::Waits {
            let off = |k: usize| wrapped((self.foes[k].at - me).angle() - self.him.man.yaw);
            let first = if off(0) < off(1) { -1.0 } else { 1.0 };
            (self.foes[0].side, self.foes[1].side) = (first, -first);
        }
    }

    fn foe_heads(&mut self, k: usize, to: Vec2, share: f32) {
        let vel = self.foes[k].vel + (to - self.foes[k].vel) * share;
        self.foe_slides(k, if vel.length() < 0.03 { Vec2::ZERO } else { vel });
    }

    fn foe_slides(&mut self, k: usize, vel: Vec2) {
        self.foes[k].vel = vel;
        self.foes[k].at = self.go(self.foes[k].at, self.foes[k].on, vel * DT);
    }

    fn foe_faces(&mut self, k: usize, to: f32, share: f32) {
        self.foes[k].faces = turned(self.foes[k].faces, to, share, 0.16);
    }

    fn swings(&mut self, k: usize, blow: usize, landed: bool, events: &mut Vec<Event>) {
        let own = self.kind(k).blows[blow];
        let t = self.tuning.turns;
        let time = self.foes[k].time;
        let me = self.him.man.at;
        let ahead = Vec2::from_angle(self.foes[k].faces);
        let harm = own.harm * if self.foes[k].armed || matches!(own.kind, Kind::Barge | Kind::Kick) { 1.0 } else { 0.55 } * self.set.hard;
        if own.kind == Kind::Barge {
            if time < own.lands {
                let was = self.foes[k].at;
                let fast = own.far / own.lands;
                self.foe_slides(k, ahead * fast);
                let gone = self.foes[k].at.distance(was);
                let near = self.foes[k].at.distance(me) < own.reach && self.level(k);
                if near && !landed {
                    self.foes[k].does = Does::Swings { blow, landed: true };
                    self.is_struck(k, harm, own.red, events);
                } else if gone < fast * DT * 0.5 && time > 0.08 {
                    // Into a wall, head first.
                    self.slams(k, ahead * fast, events);
                    if self.foes[k].lives() {
                        self.foes[k].begins(Does::Opens, t.slam_open);
                    }
                    self.next_in();
                    return;
                }
            } else {
                self.foe_heads(k, Vec2::ZERO, 0.16);
                if !landed {
                    self.foes[k].does = Does::Swings { blow, landed: true };
                }
            }
        } else {
            let path = Blow { lands: own.lands, ends: own.ends, far: own.far };
            let by = path.gone(time) - path.gone(time - DT);
            let at = self.foes[k].at;
            let to = self.go(at, self.foes[k].on, ahead * by);
            if to.distance(me) > 0.8 || to.distance(me) > at.distance(me) {
                self.foes[k].at = to;
            }
            self.foes[k].vel = Vec2::ZERO;
            if !landed && time >= own.lands {
                self.foes[k].does = Does::Swings { blow, landed: true };
                let to = me - self.foes[k].at;
                let off = wrapped(to.angle() - self.foes[k].faces).abs();
                let reach = self.reach(k, &own);
                // One who has just sprung out of the way of it has slipped it.
                let slips = matches!(self.him.act, Act::Springs { .. }) && self.him.safe(&self.tuning) && to.length() < reach + 1.1;
                let wide = if matches!(own.kind, Kind::Swing | Kind::Back) { 0.95 } else { 0.62 };
                if self.level(k) && (slips || to.length() < reach && off < wide) {
                    self.is_struck(k, harm, own.red, events);
                }
                if own.kind == Kind::Overhead {
                    let on = self.foes[k].at + ahead * 1.35;
                    let floor = self.site.floor(on, self.foes[k].on);
                    self.puffs(PuffKind::Dirt, on.at_height(floor), ahead);
                    self.puffs(PuffKind::Sparks, on.at_height(floor + 0.05), ahead * -0.5);
                    events.push(Event::Slams { at: self.heard(on, self.foes[k].on, 0.0) });
                    self.shakes = self.shakes.max(0.35 * self.tuning.shake);
                }
            }
        }
        if matches!(self.foes[k].does, Does::Swings { .. }) && time > own.ends {
            let free = !self.foes.iter().enumerate().any(|(j, foe)| j != k && foe.strikes());
            match own.then {
                Some(next) if self.phase == Phase::Fights && free => self.winds(k, next, 1.0, events),
                _ => {
                    self.foes[k].begins(Does::Waits, 0.0);
                    self.next_in();
                }
            }
        }
    }

    /// When the next blow comes.
    fn next_in(&mut self) {
        let t = self.tuning.turns;
        let gap = t.least + (t.most - t.least) * self.rng.f32();
        self.gap = self.gap.max(gap * if self.left() < 2 { t.alone } else { 1.0 });
    }

    /// The next blow is put off a moment, since one of them stands open.
    pub fn holds_back(&mut self) {
        self.gap = self.gap.max(self.tuning.turns.rests);
        for foe in &mut self.foes {
            if let Does::Comes { .. } = foe.does {
                foe.begins(Does::Waits, 0.0);
            }
        }
    }

    /// Into something that does not give: a wall, or a crate, which does.
    fn slams(&mut self, k: usize, vel: Vec2, events: &mut Vec<Event>) {
        let t = self.tuning.turns;
        let at = self.foes[k].at;
        let on = at + vel.normalized() * 0.4;
        let hit = self.things.iter().position(|thing| thing.holds(on, 0.25));
        let harm = if hit.is_some() { t.crash } else { t.slam };
        self.hurts_foe(k, harm * self.him.weight(&self.tuning), How::Falls, events);
        if let Some(which) = hit {
            self.breaks(which, vel, events);
        } else {
            events.push(Event::Slams { at: self.heard(at, self.foes[k].on, 1.0) });
            self.puffs(PuffKind::Dirt, on.at_height(self.heights(at.at_height(self.foes[k].on)) + 1.3), vel.normalized() * -1.0);
        }
        self.score.broke += 1;
        self.jolts(7.0, 0.7);
    }

    fn breaks(&mut self, which: usize, vel: Vec2, events: &mut Vec<Event>) {
        let thing = &mut self.things[which];
        thing.broken = true;
        let (at, on) = (thing.at, thing.on);
        let floor = if self.site == Site::House { on } else { 0.0 };
        for n in 0..3 {
            self.puffs(PuffKind::Splinters, at.at_height(floor + 0.35 + 0.25 * n as f32), vel.normalized() * 1.4);
        }
        events.push(Event::Crate { at: self.heard(at, on, 0.5) });
    }

    /// Through the air and along the street, limp, until he lies still.
    fn flies(&mut self, k: usize, down: bool, events: &mut Vec<Event>) {
        let t = self.tuning.turns;
        let site = self.site;
        // A wall, and not the floor: a hand over what is under it there is none any more.
        let is_wall = |at: Vec3| site.is_wall(at);
        let build = self.foes[k].body().build;
        let hips = |foe: &Foe| foe.person.limp.as_ref().map_or(foe.at.at_height(0.5), |limp| limp.middle() * (1.0 / M));
        let was = hips(&self.foes[k]);
        let (mut wall, mut thing) = (false, None);
        let things = std::mem::take(&mut self.things);
        self.foes[k].person.lies(&build, 9.8 * M, |from, to, thick| {
            let (a, b) = (from * (1.0 / M), to * (1.0 / M));
            if is_wall(b) && !is_wall(a) {
                wall = true;
            }
            let on = things.iter().position(|one| one.holds(b.ground(), 0.02) && (one.rises()..one.on + one.high).contains(&b.z));
            if let Some(on) = on
                && !things[on].holds(a.ground(), 0.02)
            {
                thing = Some(on);
                let out = (a.ground() - b.ground()).normalized();
                return Some((from.ground().at_height(to.z.max(things[on].on * M + thick)), out.at_height(0.0)));
            }
            site.meets(from, to, thick)
        });
        self.things = things;
        let now = hips(&self.foes[k]);
        let vel = (now - was) * (1.0 / DT);
        let fast = self.foes[k].vel.length();
        self.foes[k].at = now.ground();
        self.foes[k].on = site.under(now);
        let time = self.foes[k].time;
        if let Some(on) = thing.filter(|_| fast > 2.0) {
            self.breaks(on, self.foes[k].vel, events);
            self.hurts_foe(k, t.crash * self.him.weight(&self.tuning), How::Falls, events);
            self.score.broke += 1;
            self.foes[k].slammed = true;
            self.jolts(7.0, 0.7);
        } else if wall && fast > 2.0 && !self.foes[k].slammed {
            self.foes[k].slammed = true;
            self.hurts_foe(k, t.slam * self.him.weight(&self.tuning), How::Falls, events);
            events.push(Event::Slams { at: self.heard(now.ground(), site.under(now), 1.0) });
            self.puffs(PuffKind::Dirt, now.ground().at_height(self.heights(now) + 1.2), self.foes[k].vel.normalized() * -1.0);
            self.score.broke += 1;
            self.jolts(8.0, 0.8);
        }
        if !self.foes[k].lives() {
            return;
        }
        if !down && now.z < site.under(now) + 0.34 && time > 0.12 {
            self.foes[k].does = Does::Flies { down: true };
            self.hurts_foe(k, t.falls, How::Falls, events);
            events.push(Event::Falls { at: self.heard(now.ground(), site.under(now), 0.2) });
            self.shakes = self.shakes.max(0.3 * self.tuning.shake);
            if !self.foes[k].lives() {
                return;
            }
        }
        // Whoever he is thrown at goes down with him.
        let speed = vel.ground().length();
        if speed > 2.2
            && let Some(j) = (0..self.foes.len()).find(|&j| j != k && self.foes[j].stands() && self.foes[j].at.distance(now.ground()) < 0.8)
        {
            let on = vel.ground() * 0.6;
            self.hurts_foe(j, t.falls * 1.6, How::Falls, events);
            if self.foes[j].does == Does::Held {
                self.him.begins(Act::Free);
            }
            self.is_thrown(j, on, 1.2, events);
            events.push(Event::Slams { at: self.heard(now.ground(), site.under(now), 1.0) });
            self.jolts(6.0, 0.6);
        }
        let still = self.foes[k].person.limp.as_ref().is_none_or(|limp| limp.is_still(&build));
        if down && time > 0.5 && (still && time > 0.5 + t.lies || time > 1.5 + t.lies) {
            let (lies, feet, heading) = self.foes[k].person.gets_up(&build);
            let on = site.under(now);
            let to = site.nearest(feet * (1.0 / M), on);
            let foe = &mut self.foes[k];
            (foe.at, foe.on, foe.faces, foe.lies, foe.vel) = (to, site.floor(to, on), heading, Some(lies), Vec2::ZERO);
            foe.begins(Does::Rises, 0.95);
        }
    }

    // ---- how they are held

    pub fn foes_are_held(&mut self, events: &mut Vec<Event>) {
        for k in 0..self.foes.len() {
            if matches!(self.foes[k].does, Does::Flies { .. } | Does::Out) {
                continue;
            }
            let high = match self.foes[k].does {
                Does::Comes { .. } => 1.0,
                _ => 0.0,
            };
            let kind = self.blow_of(k).copied();
            let site = self.site;
            self.foes[k].on = site.floor(self.foes[k].at, self.foes[k].on);
            let foe = &self.foes[k];
            let on = foe.on;
            let own = foe.body();
            let (build, cm, time, ends) = (own.build, own.cm, foe.time, foe.ends);
            let mut person = foe.person.clone();
            let feet = (foe.at * M).at_height((site.floor(foe.at, foe.on) + foe.up) * M);
            person.goes(&build, &own.man.walk, feet, foe.faces);
            let hold = match foe.does {
                Does::Waits if self.inside.calm => own.goes(&person, 0.0),
                Does::Waits | Does::Comes { .. } | Does::Covers => own.threatens(&person, foe.armed, high, foe.guard, foe.struck),
                Does::Winds { .. } => {
                    let blow = kind.expect("a blow is drawn back");
                    own.draws_back(blow.kind, (time / (ends * 0.55).min(0.42)).min(1.0), time)
                }
                Does::Swings { .. } => {
                    let blow = kind.expect("a blow is on its way");
                    if blow.kind == Kind::Barge && time < blow.lands {
                        own.barges(&person)
                    } else if blow.kind == Kind::Barge {
                        own.threatens(&person, false, 0.0, 0.0, 9.0)
                    } else {
                        own.lets_go(blow.kind, Blow { lands: blow.lands, ends: blow.ends, far: blow.far * 100.0 * cm }, time)
                    }
                }
                Does::Reels => own.hurts(if k % 2 == 0 { -0.5 } else { 0.5 }, time * own.hurt().ends / ends.max(0.1)),
                Does::Slips => own.springs((-1.0, 0.0), time, ends),
                Does::Opens => own.is_open(time, ends),
                Does::Held => own.struggles(time),
                Does::Stumbles { .. } => own.stumbles(&person, time),
                Does::Rises => rising(&build, &own.man.walk, foe.lies.unwrap_or(Lies::OnBack), (time / ends).min(1.0)),
                Does::Stuck | Does::Climbs => own.is_stuck(-foe.up * M, time),
                Does::Flies { .. } | Does::Out => unreachable!("they are limp"),
            };
            let deep = foe.up < -0.02;
            person.hold(&build, &hold, |at| if deep { None } else { site.tread(at.ground() * (1.0 / M), on).map(|z| z * M) });
            // They go round him all the time: a whole step of theirs is heard, and no scuff.
            let speed = self.foes[k].vel.length();
            let lands = self.foes[k].feet.land(&person, speed);
            for (side, tread) in lands.into_iter().enumerate() {
                if !deep && tread.is_some_and(|tread| tread != Tread::Scuffs) {
                    events.push(Event::TheirStep { at: self.heard(person.sole(side).ground() * (1.0 / M), on, 0.0) });
                }
            }
            self.foes[k].person = person;
        }
    }
}
