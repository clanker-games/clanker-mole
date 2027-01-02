//! Floors above floors: where a man can stand in Number 9, its cellar, the hole behind it, the den
//! and the street, and where there is nothing but air for the eye and for one who is thrown. Every
//! question takes the height it is asked at, since most places have a floor over another.
//!
//! A floor is a rectangle the middle of a man can be in, level or a slope, and the plan of them,
//! `plan.rs`, is written from the same numbers the house is drawn with. The street and the den
//! keep the maps of cells they have in the game.

use std::sync::OnceLock;

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use super::plan::{AIRS, BLOCKS, DEN_AT, FLOORS, HATCH, HOLE, SLABS};
use crate::art::{DEN_GROUND, STREET_GROUND};
use crate::place::{M, Place};

/// The parts of it, as a man would name them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Room {
    Street,
    Door,
    Hall,
    Stairs,
    Landing,
    Top,
    Edda,
    Down,
    Cellar,
    Hole,
    Den,
}

#[derive(Clone, Copy, Debug)]
pub struct Floor {
    pub room: Room,
    pub west: f32,
    pub north: f32,
    pub east: f32,
    pub south: f32,
    pub at_south: f32,
    pub at_north: f32,
    /// How many stairs its slope is, none for a level one or bare earth.
    pub stairs: u8,
}

/// A box of air.
#[derive(Clone, Copy, Debug)]
pub struct Air {
    pub west: f32,
    pub north: f32,
    pub east: f32,
    pub south: f32,
    pub low: f32,
    pub high: f32,
}

/// What is solid in that air: a flight of stairs, a landing.
#[derive(Clone, Copy, Debug)]
pub struct Slab {
    pub west: f32,
    pub north: f32,
    pub east: f32,
    pub south: f32,
    pub at_south: f32,
    pub at_north: f32,
    pub thick: f32,
}

/// What stands on a floor, in the way of a man, and `tall` in the way of the eye too.
#[derive(Clone, Copy, Debug)]
pub struct Block {
    pub west: f32,
    pub north: f32,
    pub east: f32,
    pub south: f32,
    pub low: f32,
    pub high: f32,
    pub tall: bool,
}

/// How much higher or lower the next floor may be for a foot to go on to it.
const STEP: f32 = 0.5;
/// How thick a man is, from his middle out.
const THICK: f32 = 0.3;
/// Half as wide as the hole in the pavement, and the height of the pavement round it.
const HATCH_HALF: f32 = 0.62;
pub const PAVED: f32 = 0.15;

fn holds(west: f32, north: f32, east: f32, south: f32, at: Vec2, more: f32) -> bool {
    at.x >= west - more && at.x <= east + more && at.y >= north - more && at.y <= south + more
}

fn slope(north: f32, south: f32, at_north: f32, at_south: f32, y: f32) -> f32 {
    at_north + (at_south - at_north) * ((y - north) / (south - north)).clamp(0.0, 1.0)
}

impl Floor {
    fn has(&self, at: Vec2, more: f32) -> bool {
        holds(self.west, self.north, self.east, self.south, at, more)
    }

    fn height(&self, at: Vec2) -> f32 {
        slope(self.north, self.south, self.at_north, self.at_south, at.y)
    }

    /// The height of the stair there, for a foot.
    fn tread(&self, at: Vec2) -> f32 {
        if self.stairs == 0 {
            return self.height(at);
        }
        let (low, high) = (self.at_south.min(self.at_north), self.at_south.max(self.at_north));
        let share = (self.height(at) - low) / (high - low);
        let n = f32::from(self.stairs);
        low + (high - low) * (((share * n).floor() + 1.0).min(n) / n)
    }
}

impl Slab {
    fn has(&self, at: Vec3) -> bool {
        let top = slope(self.north, self.south, self.at_north, self.at_south, at.y);
        holds(self.west, self.north, self.east, self.south, at.ground(), 0.0) && at.z < top && at.z > top - self.thick
    }
}

/// A place in the den's own map.
fn in_den(at: Vec2) -> Vec2 {
    at - vec2(DEN_AT[0], DEN_AT[1])
}

/// How high the vault of the den is over its floor, at `x` from its middle.
fn vault(x: f32) -> f32 {
    1.4 + 2.3 * (1.0 - (x / 4.2) * (x / 4.2)).max(0.0).sqrt()
}

/// The floor for one who stands `near` a height: its height, and what it is a part of.
pub fn floor(at: Vec2, near: f32) -> Option<(f32, Room)> {
    let mut best: Option<(f32, Room)> = None;
    let mut takes = |z: f32, room: Room| {
        if (z - near).abs() <= STEP && best.is_none_or(|(was, _)| (z - near).abs() < (was - near).abs() - 0.001) {
            best = Some((z, room));
        }
    };
    for one in FLOORS {
        if one.has(at, 0.0) {
            takes(one.height(at), one.room);
        }
    }
    if near > -0.6 && at.x.abs() < 14.0 && at.y > -31.0 && STREET_GROUND.walks(at) {
        takes(Place::Street.floor(at), Room::Street);
    }
    let den = in_den(at);
    if den.y < -0.4 && DEN_GROUND.walks(den) {
        takes(DEN_AT[2], Room::Den);
    }
    best
}

/// Whether a man can stand there.
pub fn open(at: Vec2, near: f32) -> bool {
    floor(at, near).is_some_and(|(z, _)| !blocked(at, z, THICK))
}

fn blocked(at: Vec2, z: f32, more: f32) -> bool {
    BLOCKS.iter().any(|one| holds(one.west, one.north, one.east, one.south, at, more) && z + 0.3 < one.high && z + 1.6 > one.low)
}

/// Under a place at any height: the floor one who falls there comes down on.
pub fn under(at: Vec3) -> f32 {
    let on = at.ground();
    let mut best = f32::MIN;
    for one in FLOORS {
        // They end where the middle of a man can be, and the boards go on to the wall.
        if one.has(on, THICK + 0.02) {
            let z = one.height(on);
            if z <= at.z + 0.3 && z > best {
                best = z;
            }
        }
    }
    if at.z > -0.4 && (STREET_GROUND.walks(on) || STREET_GROUND.sees(on)) {
        best = best.max(Place::Street.floor(on));
    }
    let den = in_den(on);
    if den.y < 0.0 && den.y > -6.4 && den.x.abs() < 4.2 && at.z < DEN_AT[2] + 3.5 {
        best = best.max(DEN_AT[2]);
    }
    if best == f32::MIN { at.z } else { best }
}

/// The height for a foot there, near one that is at `near`: a stair, or the floor.
pub fn tread(at: Vec2, near: f32) -> Option<f32> {
    let one = FLOORS.iter().filter(|one| one.stairs > 0 && one.has(at, THICK)).map(|one| one.tread(at));
    let level = FLOORS.iter().filter(|one| one.stairs == 0 && one.has(at, 0.02)).map(|one| one.height(at));
    let best = one.chain(level).filter(|z| (z - near).abs() < 0.7).min_by(|a, b| (a - near).abs().total_cmp(&(b - near).abs()));
    best.or_else(|| {
        let z = under(at.at_height(near + 0.3));
        ((z - near).abs() < 0.9).then_some(z)
    })
}

/// The nearest place to `at` where a man can stand.
pub fn nearest(at: Vec2, near: f32) -> Vec2 {
    let ring = |k: i32| (0..k * 8).map(move |n| at + Vec2::from_angle(n as f32 / (k * 8) as f32 * std::f32::consts::TAU) * (k as f32 * 0.1));
    std::iter::once(at).chain((1..40).flat_map(ring)).find(|&to| open(to, near)).unwrap_or(at)
}

/// Whether there is nothing but air at a place.
pub fn air(at: Vec3) -> bool {
    let on = at.ground();
    if BLOCKS.iter().any(|one| one.tall && holds(one.west, one.north, one.east, one.south, on, 0.0) && at.z > one.low && at.z < one.high) {
        return false;
    }
    if AIRS.iter().any(|one| holds(one.west, one.north, one.east, one.south, on, 0.0) && at.z >= one.low && at.z <= one.high) && !SLABS.iter().any(|one| one.has(at)) {
        return true;
    }
    let over_hatch = (on.x - HATCH[0]).abs() < HATCH_HALF && (on.y - HATCH[1]).abs() < HATCH_HALF;
    if over_hatch && at.z > DEN_AT[2] && at.z < 3.0 {
        return true;
    }
    if at.z > PAVED && at.x > -6.5 || at.z > PAVED && on.y < 0.0 {
        // Beside his hatch nobody walks, and the eye can well be there.
        let by_hatch = at.x > -6.3 && at.x < -4.0 && on.y > -2.9 && on.y < -0.3;
        if STREET_GROUND.sees(on) || by_hatch && at.z > 0.4 && (at.x > -5.95 || at.z > 1.8) {
            return true;
        }
    }
    let den = in_den(on);
    if at.z > DEN_AT[2] && at.z < DEN_AT[2] + vault(den.x) && den.y < -0.5 && DEN_GROUND.sees(den) {
        return true;
    }
    // The hole is an arch over a floor that goes down.
    let [south, north, wide_south, wide_north] = HOLE;
    if on.y <= south && on.y >= north && at.z < 0.0 {
        let wide = slope(north, south, wide_north, wide_south, on.y);
        let up = at.z - slope(4.0, 7.0, DEN_AT[2], -3.4, on.y);
        let x = (on.x - DEN_AT[0]) / wide;
        let z = up / (wide * 1.46);
        return up > 0.0 && x * x + z * z < 0.94;
    }
    false
}

/// Whether there is air at a place and for `round` about it.
pub fn clear(at: Vec3, round: f32) -> bool {
    let sides = [vec3(round, 0.0, 0.0), vec3(-round, 0.0, 0.0), vec3(0.0, round, 0.0), vec3(0.0, -round, 0.0), vec3(0.0, 0.0, round), vec3(0.0, 0.0, -round)];
    air(at) && sides.into_iter().all(|by| air(at + by))
}

/// How far one can go from a place along `way`, which is of length 1, with `round` of air about it.
pub fn sight(from: Vec3, way: Vec3, far: f32, round: f32) -> f32 {
    let mut gone = 0.0;
    while gone < far {
        let next = (gone + 0.06_f32).min(far);
        if !clear(from + way * next, round) {
            return gone;
        }
        gone = next;
    }
    far
}

/// What stops a limp body: floors, stairs, walls. In the scene's units, as the engine asks.
pub fn meets(from: Vec3, to: Vec3, thick: f32) -> Option<(Vec3, Vec3)> {
    let (a, b) = (from * (1.0 / M), to * (1.0 / M));
    // A wall is asked for a hand over the floor, or a stair would be one.
    let free = |at: Vec2, z: f32| air(at.at_height(z.max(under(at.at_height(z)) + 0.12)));
    if !free(b.ground(), b.z) && free(a.ground(), a.z) {
        let (along, across) = (free(vec2(b.x, a.y), b.z), free(vec2(a.x, b.y), b.z));
        let by = b.ground() - a.ground();
        let (at, out) = if along {
            (vec2(b.x, a.y), vec2(0.0, -by.y.signum()))
        } else if across {
            (vec2(a.x, b.y), vec2(-by.x.signum(), 0.0))
        } else {
            (a.ground(), by.normalized() * -1.0)
        };
        let ground = under(at.at_height(a.z)) + thick / M;
        return Some((at.at_height(b.z.max(ground)) * M, out.at_height(0.0)));
    }
    let ground = under(b.ground().at_height(a.z.max(b.z))) + thick / M;
    (b.z < ground).then(|| (b.ground().at_height(ground) * M, vec3(0.0, 0.0, 1.0)))
}

/// Where the earth is under the floor, so he can go down into it.
pub fn is_earth(at: Vec2, near: f32) -> bool {
    matches!(floor(at, near), Some((_, Room::Cellar | Room::Hole | Room::Den | Room::Street)))
}

// ---- the way from one floor to another

struct Ways {
    /// The floors, then the street and the den, and of each the ones it meets and where.
    next: Vec<Vec<(usize, (Vec2, f32))>>,
}

const STREET: usize = FLOORS.len();
const DEN: usize = FLOORS.len() + 1;

fn ways() -> &'static Ways {
    static WAYS: OnceLock<Ways> = OnceLock::new();
    WAYS.get_or_init(|| {
        let mut next = vec![Vec::new(); FLOORS.len() + 2];
        for (k, one) in FLOORS.iter().enumerate() {
            for (j, other) in FLOORS.iter().enumerate() {
                if k == j {
                    continue;
                }
                let (west, east) = (one.west.max(other.west), one.east.min(other.east));
                let (north, south) = (one.north.max(other.north), one.south.min(other.south));
                let at = vec2((west + east) * 0.5, (north + south) * 0.5);
                if west <= east && north <= south && (one.height(at) - other.height(at)).abs() < 0.2 {
                    next[k].push((j, (at, one.height(at))));
                }
            }
        }
        let mut joins = |a: usize, b: usize, at: (Vec2, f32)| {
            next[a].push((b, at));
            next[b].push((a, at));
        };
        for (k, one) in FLOORS.iter().enumerate() {
            let middle = vec2((one.west + one.east) * 0.5, (one.north + one.south) * 0.5);
            if one.room == Room::Door {
                joins(k, STREET, (vec2(one.east - 0.05, middle.y), one.at_north));
            }
            if one.room == Room::Hole && one.north < 3.9 {
                joins(k, DEN, (vec2(middle.x, one.north + 0.02), one.at_north));
            }
        }
        Ways { next }
    })
}

/// Which floor one is on.
fn part(at: Vec2, near: f32) -> Option<usize> {
    let (z, room) = floor(at, near)?;
    match room {
        Room::Street => Some(STREET),
        Room::Den => Some(DEN),
        _ => FLOORS.iter().position(|one| one.room == room && one.has(at, 0.0) && (one.height(at) - z).abs() < 0.01),
    }
}

/// Whether one can go straight from `at` to `to`, and is then at the height `to_near`.
pub fn straight(at: Vec2, near: f32, to: Vec2, to_near: f32) -> bool {
    let (mut z, by) = (near, to - at);
    let steps = (by.length() / 0.15).ceil().max(1.0);
    for k in 1..=steps as u32 {
        let on = at + by * (k as f32 / steps);
        match floor(on, z) {
            Some((next, _)) if !blocked(on, next, THICK) => z = next,
            _ => return false,
        }
    }
    (z - to_near).abs() < 0.3
}

/// Where to go next, straight, for one who wants to get from `at` to `to` on foot. None when there
/// is no way.
pub fn leads(at: Vec2, near: f32, to: Vec2, to_near: f32) -> Option<Vec2> {
    if straight(at, near, to, to_near) {
        return Some(to);
    }
    let (from, goal) = (part(at, near)?, part(to, to_near)?);
    let all = &ways().next;
    let mut came: Vec<Option<(usize, (Vec2, f32))>> = vec![None; all.len()];
    let mut todo = std::collections::VecDeque::from([from]);
    while let Some(k) = todo.pop_front() {
        if k == goal {
            break;
        }
        for &(j, on) in &all[k] {
            if j != from && came[j].is_none() {
                came[j] = Some((k, on));
                todo.push_back(j);
            }
        }
    }
    let mut turns = vec![(to, to_near)];
    let mut k = goal;
    while k != from {
        let (was, on) = came[k]?;
        turns.push(on);
        k = was;
    }
    // The furthest of them he can go straight to, and else the first.
    let far = |on: &&(Vec2, f32)| on.0.distance(at) > 0.2;
    let next = turns.iter().filter(far).find(|(on, z)| straight(at, near, *on, *z));
    Some(next.or(turns.iter().rev().find(far)).map_or(to, |(on, _)| *on))
}
