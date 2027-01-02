//! Floors above floors: where a man can stand in Number 9, its cellar, the hole behind it, the den
//! and the street, and where there is nothing but air for the eye and for one who is thrown. Every
//! question takes the height it is asked at, since most places have a floor over another.
//!
//! A floor is a rectangle the middle of a man can be in, level or a slope, and the plan of them,
//! `plan.rs`, is written from the same numbers the house is drawn with. The street and the den
//! keep the maps of cells they have in the game.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap};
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
/// The height of the cellar's floor.
pub const CELLAR: f32 = -3.4;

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
    if den.y < -0.4 && (den.y < -0.8 || den.x.abs() < 0.56) && DEN_GROUND.walks(den) {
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
    // Before his ladder and over the pail, where the map has the man alone or nobody.
    let by_ladder = (0.9..3.3).contains(&den.x) && (-5.5..-4.15).contains(&den.y) || (0.9..2.3).contains(&den.x) && (-4.2..-3.0).contains(&den.y);
    if by_ladder && at.z > DEN_AT[2] + 0.5 && at.z < DEN_AT[2] + vault(den.x) - 0.15 {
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
        if b.z > a.z && free(b.ground(), a.z) {
            // The ceiling, or the underside of the stairs.
            return Some((b.ground().at_height(a.z) * M, vec3(0.0, 0.0, -1.0)));
        }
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
    if !free(b.ground(), b.z) && !free(a.ground(), a.z) {
        // It has got into something: out of it again by the shortest way.
        let out = (1..6).flat_map(|far| (0..8).map(move |k| Vec2::from_angle(k as f32 * std::f32::consts::FRAC_PI_4) * (far as f32 * 0.1)));
        if let Some(by) = out.into_iter().find(|by| free(b.ground() + *by, b.z)) {
            let at = b.ground() + by;
            let ground = under(at.at_height(b.z)) + thick / M;
            return Some((at.at_height(b.z.max(ground)) * M, by.normalized().at_height(0.0)));
        }
    }
    let ground = under(b.ground().at_height(a.z.max(b.z))) + thick / M;
    (b.z < ground).then(|| (b.ground().at_height(ground) * M, vec3(0.0, 0.0, 1.0)))
}

/// Whether a wall is there from a hand over the floor to his chest, and not only a ceiling.
pub fn is_wall(at: Vec3) -> bool {
    let floor = under(at);
    !air(at.ground().at_height(at.z.clamp(floor + 0.12, floor + 1.2)))
}

/// Where the earth is under the floor, so he can go down into it.
pub fn is_earth(at: Vec2, near: f32) -> bool {
    matches!(floor(at, near), Some((_, Room::Cellar | Room::Hole | Room::Den | Room::Street)))
}

// ---- the way from one floor to another

const STREET: usize = FLOORS.len();
const DEN: usize = FLOORS.len() + 1;

/// How steep the stairs are he goes along, `way` being where he looks: up is more than 0.
pub fn slope_of_stairs(at: Vec2, near: f32, way: Vec2) -> f32 {
    let on = FLOORS.iter().find(|one| one.stairs > 0 && one.has(at, 0.3) && (one.height(at) - near).abs() < STEP);
    on.map_or(0.0, |one| (one.at_south - one.at_north) / (one.south - one.north) * way.y)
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

/// Whether one can go straight from `at` to `to`, and is then at the height `to_near`. `holds` says
/// what else is in the way at a place and a height: the crates.
pub fn straight(at: Vec2, near: f32, to: Vec2, to_near: f32, holds: impl Fn(Vec2, f32) -> bool) -> bool {
    let (mut z, by) = (near, to - at);
    let steps = (by.length() / 0.15).ceil().max(1.0);
    for k in 1..=steps as u32 {
        let on = at + by * (k as f32 / steps);
        match floor(on, z) {
            Some((next, _)) if !blocked(on, next, THICK) && !holds(on, next) => z = next,
            _ => return false,
        }
    }
    (z - to_near).abs() < 0.3
}

/// How far apart the places are that a way is looked for over, in meters.
const CELL: f32 = 0.25;
/// The eight ways from one to the next.
const WAYS: [(i32, i32); 8] = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)];

/// Every place one can walk to from the cellar without the ladder, and from each the next ones.
struct Ways {
    places: Vec<(Vec2, f32)>,
    next: Vec<Vec<u32>>,
    by_cell: BTreeMap<(i32, i32), Vec<u32>>,
}

fn cell(at: Vec2) -> (i32, i32) {
    ((at.x / CELL).round() as i32, (at.y / CELL).round() as i32)
}

fn ways() -> &'static Ways {
    static ALL: OnceLock<Ways> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut all = Ways { places: vec![(vec2(-12.0, 9.0), CELLAR)], next: vec![Vec::new()], by_cell: BTreeMap::new() };
        all.by_cell.insert(cell(vec2(-12.0, 9.0)), vec![0]);
        let mut seen: BTreeMap<(i32, i32, usize), u32> = BTreeMap::new();
        let mut k = 0;
        while k < all.places.len() {
            let (at, z) = all.places[k];
            for (x, y) in WAYS {
                let to = at + vec2(x as f32, y as f32) * CELL;
                // Both half and all of the way there, so nobody cuts a corner of a wall.
                let Some(half) = Some(at + (to - at) * 0.5).filter(|&half| open(half, z)).and_then(|half| floor(half, z)) else { continue };
                let Some((up, _)) = floor(to, half.0).filter(|_| open(to, half.0)) else { continue };
                let Some(part) = part(to, up) else { continue };
                let (i, j) = cell(to);
                let id = *seen.entry((i, j, part)).or_insert_with(|| {
                    all.places.push((to, up));
                    all.next.push(Vec::new());
                    let id = all.places.len() as u32 - 1;
                    all.by_cell.entry((i, j)).or_default().push(id);
                    id
                });
                all.next[k].push(id);
            }
            k += 1;
        }
        all
    })
}

/// The place of the ways that is nearest to one, on the same floor.
fn place(at: Vec2, near: f32) -> Option<u32> {
    let all = ways();
    let (i, j) = cell(at);
    let round = (-2..=2).flat_map(|x| (-2..=2).map(move |y| (i + x, j + y)));
    let ids = round.filter_map(|cell| all.by_cell.get(&cell)).flatten().copied();
    let far = |id: u32| all.places[id as usize].0.distance(at) + (all.places[id as usize].1 - near).abs() * 2.0;
    ids.filter(|&id| (all.places[id as usize].1 - near).abs() < 0.6).min_by(|&a, &b| far(a).total_cmp(&far(b)))
}

/// Where to go next, straight, for one who wants to get from `at` to `to` on foot. None when there
/// is no way.
pub fn leads(at: Vec2, near: f32, to: Vec2, to_near: f32, holds: impl Fn(Vec2, f32) -> bool) -> Option<Vec2> {
    if straight(at, near, to, to_near, &holds) {
        return Some(to);
    }
    let all = ways();
    let (from, goal) = (place(at, near)?, place(to, to_near)?);
    // The shortest way, looked for from its end, so each place knows the next one on it. Hundredths
    // of a meter, as whole numbers, so that it is the same way on every computer.
    let left = |id: u32| {
        let (on, z) = all.places[id as usize];
        ((on.distance(at) + (z - near).abs() * 0.5) * 100.0) as u32
    };
    let mut best: BTreeMap<u32, (u32, u32)> = BTreeMap::from([(goal, (0, goal))]);
    let mut todo = BinaryHeap::from([(Reverse(left(goal)), goal)]);
    while let Some((_, id)) = todo.pop() {
        if id == from {
            break;
        }
        let gone = best[&id].0;
        for &next in &all.next[id as usize] {
            let (on, z) = all.places[next as usize];
            if next != from && holds(on, z) {
                continue;
            }
            let by = (all.places[id as usize].0.distance(all.places[next as usize].0) * 100.0) as u32;
            if best.get(&next).is_none_or(|(was, _)| gone + by < *was) {
                best.insert(next, (gone + by, id));
                todo.push((Reverse(gone + by + left(next)), next));
            }
        }
    }
    best.get(&from)?;
    // The furthest place on it he can go straight to.
    let (mut id, mut next) = (from, None);
    for _ in 0..24 {
        let (on, z) = all.places[id as usize];
        if on.distance(at) > 0.15 && straight(at, near, on, z, &holds) {
            next = Some(on);
        }
        if id == goal {
            break;
        }
        id = best[&id].1;
    }
    // At a corner that is in the way of all of it: to the middle of the place he is at, and on.
    let (here, after) = (all.places[from as usize].0, all.places[best[&from].1 as usize].0);
    Some(next.unwrap_or(if here.distance(at) > 0.1 { here } else { after }))
}
