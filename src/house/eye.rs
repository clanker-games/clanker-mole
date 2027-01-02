//! The eye behind him where there are walls and ceilings. It never goes into one: each step it
//! looks how much air there is from his head to where it would like to be, and stays this side of
//! what it meets. What it meets a little to the left and the right of that way it makes room for
//! before it is there, so that it does not jump as he goes past a post or through a door.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use super::Tuning;
use super::ground::{self, Room};
use crate::fight::him::Act;
use crate::fight::{Fight, Seen};
use crate::man::wrapped;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Eye {
    /// The height of his feet, smoothed, since he goes up by stairs.
    pub high: f32,
    /// How far it is behind him, to his right, and over his shoulder for want of room.
    pub back: f32,
    pub aside: f32,
    pub lifts: f32,
    /// How far back it would like to be, and how far it tips with the stairs.
    pub wants: f32,
    pub tips: f32,
    /// How far it has gone round to a side of him, in radians, where a wall is at his back.
    pub swings: f32,
    pub angle: f32,
    pub seen: Seen,
}

/// How much air there always is about it.
const ROUND: f32 = 0.16;
/// The height of his head, which is seen over his shoulder.
const HEAD: f32 = 1.55;

/// How far behind him, to his right and over his feet the eye is in a room, and how wide it sees.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stand {
    pub back: f32,
    pub aside: f32,
    pub high: f32,
    pub angle: f32,
}

pub fn stand(t: &Tuning, room: Room, fights: bool) -> Stand {
    match room {
        Room::Street => t.eye.street,
        Room::Cellar if fights => t.eye.fight,
        Room::Cellar | Room::Den => t.eye.cellar,
        Room::Hole => t.eye.hole,
        Room::Stairs | Room::Landing | Room::Down | Room::Top => t.eye.stairs,
        _ => t.eye.room,
    }
}

impl Eye {
    pub fn new(fight: &Fight, t: &Tuning, room: Room) -> Eye {
        let own = stand(t, room, false);
        let high = fight.him.on + fight.him.man.up;
        let mut eye = Eye { high, back: own.back, aside: own.aside, lifts: 0.0, wants: own.back, tips: 0.0, swings: 0.0, angle: own.angle, seen: Seen::default() };
        eye.looks(fight, own);
        eye.back = eye.room(fight, eye.pitch(fight), 0.0).min(eye.wants);
        eye.looks(fight, own);
        eye
    }

    /// How far down it looks: where his hand turned it, and a little along the stairs.
    fn pitch(&self, fight: &Fight) -> f32 {
        (fight.him.man.pitch + self.tips).clamp(-0.6, 0.9)
    }

    /// The place over his shoulder it looks past.
    fn shoulder(&self, fight: &Fight, high: f32) -> Vec3 {
        let man = &fight.him.man;
        let right = Vec2::from_angle(man.yaw).perpendicular();
        (man.at + right * self.aside).at_height(self.high + high + self.lifts)
    }

    fn room(&self, fight: &Fight, pitch: f32, turned: f32) -> f32 {
        let back = way_back(fight.him.man.yaw + self.swings + turned, pitch);
        ground::sight(self.shoulder(fight, HEAD), back, self.wants + 0.3, ROUND)
    }

    pub fn goes(&mut self, fight: &Fight, t: &Tuning, room: Room, fights: bool) {
        let him = &fight.him;
        let man = &him.man;
        let own = stand(t, room, fights);
        let high = him.on + man.up.max(-0.5);
        self.high = if (high - self.high).abs() > 2.5 { high } else { self.high + (high - self.high) * 0.2 };
        self.wants += (own.back - self.wants) * 0.05;
        self.angle += (own.angle - self.angle) * 0.04;
        // On stairs it looks along them.
        let ahead = Vec2::from_angle(man.yaw);
        let slope = ground::slope_of_stairs(man.at, him.on, ahead);
        // On the ladder, up into the light or down into the dark.
        let tips = match him.act {
            Act::Climbs { down: true } => 0.5,
            Act::Climbs { .. } => -0.45,
            _ => -slope.clamp(-0.6, 0.6) * t.eye.tips,
        };
        self.tips += (tips - self.tips) * 0.06;

        // Over his shoulder where there is room for it, and through a door or a hole in the wall
        // nearer to the middle of him and lower, wherever it gets furthest behind him.
        let pitch = self.pitch(fight);
        let head = man.at.at_height(self.high + HEAD);
        let right = ahead.perpendicular();
        let side = ground::sight(head, right.at_height(0.0), own.aside, ROUND).min(own.aside);
        let climbs = matches!(him.act, Act::Climbs { .. });
        let (mut to, mut best) = ((0.0, 0.0), f32::MIN);
        for (share, drops) in [(1.0, 0.0), (0.5, 0.0), (0.0, 0.0), (0.5, 0.25), (0.0, 0.25)] {
            let from = (man.at + right * (side * share)).at_height(self.high + own.high - drops);
            let far = if ground::clear(from, ROUND) { ground::sight(from, way_back(man.yaw, pitch), self.wants, ROUND) } else { -1.0 };
            let worth = far - 0.35 * (1.0 - share) - drops * 1.4;
            if worth > best {
                (to, best) = ((side * share, drops), worth);
            }
        }
        self.aside += (to.0 - self.aside) * if to.0 < self.aside { 0.16 } else { 0.06 };
        self.aside = self.aside.min(side.max(0.0));
        // With a wall close behind, it goes up over his hat and looks down.
        let short = ((1.5 - self.back) / 1.1).clamp(0.0, 1.0);
        let over = ground::sight(self.shoulder(fight, HEAD - self.lifts), vec3(0.0, 0.0, 1.0), 0.5, ROUND);
        self.lifts += (own.high - HEAD - to.1 + if own.high > 1.5 && !climbs { 0.3 * short } else { 0.0 } - self.lifts) * 0.12;
        self.lifts = self.lifts.min(over);

        let (mut to, mut best) = (0.0, f32::MIN);
        for swings in [0.0, 0.5, -0.5, 0.95, -0.95] {
            let far = self.room(fight, pitch, swings - self.swings).min(1.7);
            let same: f32 = if swings * self.swings > 0.0 { 0.2 } else { 0.0 };
            let worth = far - swings.abs() * 0.75 + same;
            if worth > best && !climbs {
                (to, best) = (swings, worth);
            }
        }
        self.swings += (to - self.swings) * 0.07;
        let room = self.room(fight, pitch, 0.0);
        let mut soft = room;
        for (turned, lets) in [(-0.3, 0.5), (0.3, 0.5), (-0.15, 0.2), (0.15, 0.2), (-0.07, 0.08), (0.07, 0.08)] {
            soft = soft.min(self.room(fight, pitch, turned) + lets);
        }
        soft = soft.min(self.room(fight, pitch + 0.2, 0.0) + 0.45);
        // Where he will be in a moment: past the post of a door the wall comes between them.
        for (time, lets) in [(0.1, 0.1), (0.2, 0.25), (0.35, 0.45)] {
            let by = man.vel * time;
            let to = self.shoulder(fight, HEAD) + by.at_height(0.0);
            if ground::clear(to, 0.05) {
                soft = soft.min(ground::sight(to, way_back(man.yaw + self.swings, pitch), self.wants + 0.3, ROUND) + lets);
            }
        }
        let to = soft.min(self.wants);
        self.back += (to - self.back) * if to < self.back { 0.13 } else { 0.045 };
        self.back = self.back.min(room.max(0.0));
        self.looks(fight, own);
    }

    fn looks(&mut self, fight: &Fight, own: Stand) {
        let pitch = self.pitch(fight);
        let shoulder = self.shoulder(fight, HEAD);
        let back = way_back(fight.him.man.yaw + self.swings, pitch);
        let from = shoulder + back * self.back;
        // Close in under something low, it goes as low as it has to.
        let drop = [0.0, 0.2, 0.4, 0.6, 0.8].into_iter().find(|&drop| ground::air(from - vec3(0.0, 0.0, drop))).unwrap_or(0.0);
        let (from, shoulder) = (from - vec3(0.0, 0.0, drop), shoulder - vec3(0.0, 0.0, drop));
        let short = ((1.5 - self.back) / 1.1).clamp(0.0, 1.0);
        let at = shoulder - way_back(fight.him.man.yaw, pitch + 0.02 + 0.16 * short) * 3.5;
        self.seen = Seen { from, at, angle: self.angle.max(own.angle.min(self.angle)) };
    }

    /// How near it is to his own head, in meters.
    pub fn near(&self, fight: &Fight) -> f32 {
        (self.seen.from - fight.him.man.at.at_height(self.high + 1.4)).length()
    }
}

/// The way from his shoulder to the eye, which looks `pitch` down, of length 1.
fn way_back(yaw: f32, pitch: f32) -> Vec3 {
    let (sin, cos) = trig::sin_cos(pitch);
    (Vec2::from_angle(wrapped(yaw)) * -cos).at_height(sin)
}
