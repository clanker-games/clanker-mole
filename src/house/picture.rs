//! The picture of the house: each part of it that can be seen from where the eye is, with the
//! lamps of that part, and light, mist and colors between those of the street and of the earth.

use engine::prelude::*;

use super::plan::{DEN_AT, EDDAS_DOOR, FRONT_DOOR, HATCH};
use super::{House, ground};
use crate::art::{CELLAR, CELLAR_LAMPS, DEN, DEN_OPEN, DEN_OPEN_LAMPS, HALL, HALL_LAMPS, HOLE, HOLE_LAMPS, ROOM, ROOM_LAMPS, SHAFT, SHAFT_LAMPS, STREET, STREET_OPEN, STREET_OPEN_LAMPS};
use crate::draw::{self, Bulb, Mood, Piece};
use crate::fight::him::Act;
use crate::fight::{picture, things};
use crate::place::M;

const DEN_MOVED: Vec3 = vec3(DEN_AT[0] * M, DEN_AT[1] * M, DEN_AT[2] * M);

fn mixed(a: Color, b: Color, by: f32) -> Color {
    let part = |a: u8, b: u8| (f32::from(a) + (f32::from(b) - f32::from(a)) * by.clamp(0.0, 1.0)) as u8;
    Color::rgba(part(a.r, b.r), part(a.g, b.g), part(a.b, b.b), part(a.a, b.a))
}

/// Pieces that were made round another place than the street's own.
fn moved(d: &mut DrawList, all: &[Piece], by: Vec3) {
    for piece in all {
        let mut solid = d.solid(piece.name, vec3(piece.at[0], piece.at[1], piece.at[2]) + by);
        if !piece.surface.is_empty() {
            solid = solid.surface(piece.surface);
        }
        if piece.cover > 0.0 {
            solid.glass(piece.cover);
        }
    }
}

/// The street with its mirror under it, or without where the earth is open under it.
fn street(d: &mut DrawList, mirror: bool) {
    for piece in STREET.iter().chain(STREET_OPEN).filter(|piece| mirror || !piece.under) {
        let mut solid = d.solid(piece.name, vec3(piece.at[0], piece.at[1], piece.at[2]));
        if !piece.surface.is_empty() {
            solid = solid.surface(piece.surface);
        }
        if piece.cover > 0.0 {
            solid.glass(piece.cover);
        }
    }
}

fn lamps(d: &mut DrawList, all: &[Bulb], by: Vec3, lit: f32, gray: f32, tick: u32, mirror: bool) {
    if lit <= 0.0 {
        return;
    }
    for (k, bulb) in all.iter().enumerate().filter(|(_, bulb)| mirror || bulb.at[2] + by.z > -5.0 * M && (by != Vec3::ZERO || bulb.at[2] > -M * 4.0)) {
        let [r, g, b] = bulb.color;
        let color = Color::rgb(r, g, b);
        let middle = ((u32::from(r) * 3 + u32::from(g) * 6 + u32::from(b)) / 10) as u8;
        let color = mixed(color, Color::rgb(middle, middle, middle), gray);
        // Some of them have a bad wire.
        let flickers = k % 7 == 3 && (tick / 4 + k as u32 * 37).wrapping_mul(2_654_435_761) >> 28 == 0;
        let strength = bulb.strength * lit * if flickers { 0.45 } else { 1.0 };
        let lamp = d.lamp(vec3(bulb.at[0], bulb.at[1], bulb.at[2]) + by, bulb.reach, color).strength(strength);
        if bulb.outer > 0.0 {
            lamp.cone(vec3(bulb.way[0], bulb.way[1], bulb.way[2]), bulb.inner, bulb.outer);
        }
    }
}

fn light(d: &mut DrawList, camera: Camera3, house: &House, mood: Mood) {
    let (out, deep, dim) = (house.out, house.deep, house.tuning.dim);
    let red = |color: Color| Color::rgba((f32::from(color.r) + 24.0 * mood.wounds) as u8, color.g, color.b, color.a);
    let three = |street: Color, house: Color, earth: Color| mixed(mixed(house, earth, deep), street, out);
    let lit = |color: Color| {
        let more = |c: u8| (f32::from(c) * dim).min(255.0) as u8;
        Color::rgba(more(color.r), more(color.g), more(color.b), color.a)
    };
    let way = vec3(0.4, 0.8, 0.45);
    let way = way + (vec3(0.5, 0.8, 0.3) - way) * out;
    let haze = three(Color::rgba(48, 54, 47, 242), Color::rgba(40, 36, 29, 110), Color::rgba(26, 28, 23, 150));
    let near = 5.0 + (6.0 - 5.0) * out;
    let far = 20.0 + (88.0 - 20.0) * out;
    d.scene(camera)
        .light(way)
        .soft()
        .tint(three(Color::rgba(80, 94, 84, 96), lit(Color::rgba(50, 47, 40, 140)), lit(Color::rgba(42, 42, 37, 150))), red(three(Color::rgba(42, 52, 47, 112), lit(Color::rgba(27, 26, 23, 140)), lit(Color::rgba(23, 24, 21, 150)))))
        .haze(haze, near * M, far * M)
        .sky(three(Color::rgb(24, 28, 26), Color::rgb(24, 28, 26), Color::rgb(8, 9, 8)), three(Color::rgb(50, 56, 49), Color::rgb(50, 56, 49), Color::rgb(8, 9, 8)));
}

/// The colors of the whole picture at its end, as the street has them and as the den has.
fn finish(d: &mut DrawList, house: &House, mood: Mood, gone: f32) {
    let by = |a: f32, b: f32, share: f32| a + (b - a) * share;
    let (out, hurt) = (house.out, mood.wounds);
    let light = Color::rgba(240, 214, 160, by(22.0, 24.0, out) as u8);
    let dark = mixed(mixed(Color::rgba(14, 18, 16, 46), Color::rgba(12, 22, 20, 44), out), Color::rgba(66, 12, 13, 120), hurt);
    d.finish()
        .glow(if mood.fatigue > 0.25 { 5 } else { 4 }, by(by(1.25, 1.35, out), 3.2, mood.fatigue))
        .tone(1.09, by(0.92, 0.92 * (1.0 - gone), mood.gloom) + 0.12 * hurt * (1.0 - mood.gloom))
        .wash(light, dark);
}

pub fn draw(d: &mut DrawList, house: &House) {
    let fight = &house.fight;
    let camera = fight.camera();
    let mood = fight.mood();
    let gone = 1.0 - fight.tuning.gloom_color.clamp(0.0, 1.0);
    let gray = mood.gloom * gone;
    let eye = house.eye.seen.from;
    light(d, camera, house, mood);

    let out = eye.x > -6.55 && eye.z > 0.1;
    let over_hatch = (eye.ground() - vec2(HATCH[0], HATCH[1])).length();
    let den = eye.z < 0.1 && eye.y < 7.2 && eye.x > -12.5;
    street(d, out);
    if out || eye.y > 1.5 || eye.z > 0.0 {
        draw::pieces(d, HALL);
        draw::pieces(d, ROOM);
        doors(d, house);
    }
    if eye.z < 0.6 && !out {
        draw::pieces(d, CELLAR);
        draw::pieces(d, HOLE);
    }
    if den || house.lit[5] > 0.0 && !out || house.lit[4] > 0.0 {
        draw::pieces(d, HOLE);
        moved(d, DEN, DEN_MOVED);
        moved(d, DEN_OPEN, DEN_MOVED);
    }
    if den || out && over_hatch < 9.0 {
        draw::pieces(d, SHAFT);
    }
    if out && over_hatch < 9.0 {
        draw::put(d, "den_patch", Vec3::ZERO, Turn3::NONE);
    }

    let tick = fight.tick;
    let own = house.tuning.lamps;
    let all: [(&[Bulb], Vec3, f32); 7] = [
        (STREET_OPEN_LAMPS, Vec3::ZERO, house.lit[0]),
        (HALL_LAMPS, Vec3::ZERO, house.lit[1] * own),
        (ROOM_LAMPS, Vec3::ZERO, house.lit[2] * own),
        (CELLAR_LAMPS, Vec3::ZERO, house.lit[3] * own),
        (HOLE_LAMPS, Vec3::ZERO, house.lit[4] * own),
        (DEN_OPEN_LAMPS, DEN_MOVED, house.lit[5]),
        (SHAFT_LAMPS, Vec3::ZERO, house.lit[5]),
    ];
    for (bulbs, by, lit) in all {
        lamps(d, bulbs, by, lit, gray, tick, out);
    }
    lantern(d, house);
    things(d, house);
    let man = &fight.him.man;
    if house.fights() {
        // The lamp that goes with the fight, as in the street, and lower, under this ceiling.
        let near: Vec<Vec2> = fight.foes.iter().filter(|foe| foe.lives() && foe.at.distance(man.at) < 7.0).map(|foe| foe.at).collect();
        let middle = near.iter().fold(man.at, |sum, at| sum + *at) * (1.0 / (near.len() as f32 + 1.0));
        let back = Vec2::from_angle(man.yaw) * -0.9;
        d.lamp((middle + back).at_height(fight.him.on + 2.5) * M, 6.0 * M, Color::rgb(236, 196, 138)).strength(1.5);
    }
    for (k, foe) in fight.foes.iter().enumerate() {
        picture::one(d, fight, k, foe, mood.anger);
    }
    if out || house.doors[0].open > 0.05 && eye.z > 0.0 && eye.z < 3.3 && eye.x > -13.0 {
        draw::rain(d, camera, tick);
    }
    for puff in &fight.puffs {
        picture::puffs(d, fight.site, puff);
    }
    if fight.him.act == Act::Under {
        picture::heap(d, fight);
    }
    let near = if matches!(fight.him.act, Act::Climbs { .. }) { 0.4 } else { 0.62 };
    if house.eye.near(fight) > near && fight.him.act != Act::Under {
        draw::lodger(d, man, true, &fight.him.run);
    }
    d.end_scene();
    finish(d, house, mood, gone);
}

fn doors(d: &mut DrawList, house: &House) {
    for ((name, [x, y, _, z]), door) in [("door_front", FRONT_DOOR), ("door_edda", EDDAS_DOOR)].into_iter().zip(&house.doors) {
        let turn = -std::f32::consts::FRAC_PI_2 + door.open * door.way * 1.5;
        draw::stand(d, name, vec3(x, y, z), turn);
    }
}

/// The crates, where they can be seen.
fn things(d: &mut DrawList, house: &House) {
    if house.lit[3] > 0.0 || house.lit[4] > 0.0 {
        things::draw(d, &house.fight);
    }
}

/// His lantern, on the first of the crates, or on the floor once that is gone.
fn lantern(d: &mut DrawList, house: &House) {
    let lit = house.lit[3].max(house.lit[4]);
    let Some(thing) = house.fight.things.first().filter(|_| lit > 0.0) else { return };
    let up = if thing.broken { 0.0 } else { thing.high };
    let at = thing.at.at_height(ground::CELLAR + up);
    let lies = if thing.broken { Turn3::about(vec3(1.0, 0.0, 0.0), 1.5) } else { Turn3::NONE };
    draw::put(d, "lantern", (at + vec3(0.0, 0.0, if thing.broken { 0.09 } else { 0.0 })) * M, lies);
    let wave = 0.94 + 0.06 * trig::sin((house.fight.tick % 36_000) as f32 * 0.21) * trig::sin((house.fight.tick % 36_000) as f32 * 0.083);
    d.lamp((at + vec3(0.0, 0.0, 0.42)) * M, 6.4 * M, Color::rgb(255, 190, 104)).strength(3.0 * lit * wave);
}
