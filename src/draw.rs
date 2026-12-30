//! The picture of the world: the street or the den, everyone in it, the rain and the light.
//! What is written over it is `hud`'s.

use engine::people::{Joints, Part};
use engine::prelude::*;

use crate::World;
use crate::art::{DEN, DEN_LAMPS, GROUPS, STREET, STREET_LAMPS};
use crate::folk::Someone;
use crate::man::{Man, body};
use crate::place::{CM, M, Place};

/// A piece of what goes together: a solid of the meshes and where its origin is.
pub struct Piece {
    pub name: &'static str,
    pub at: [f32; 3],
    /// Its pattern, none for "".
    pub surface: &'static str,
    /// As glass, how much it covers; 0 for no glass.
    pub cover: f32,
    /// It is the street again upside down, for the puddles.
    pub under: bool,
}

/// A light that hangs there.
pub struct Bulb {
    pub at: [f32; 3],
    pub reach: f32,
    pub color: [u8; 3],
    pub strength: f32,
    pub way: [f32; 3],
    pub inner: f32,
    pub outer: f32,
}

/// How the bars change what he sees, each from 0 to 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mood {
    pub anger: f32,
    pub wounds: f32,
    pub fatigue: f32,
    pub gloom: f32,
}

/// The pieces of a thing that moves, or comes and goes.
pub fn group(name: &str) -> &'static [Piece] {
    match GROUPS.binary_search_by(|(own, _)| (*own).cmp(name)) {
        Ok(at) => GROUPS[at].1,
        Err(_) => panic!("no group of models is called {name}"),
    }
}

/// A thing at a place in the scene, turned.
pub fn put(d: &mut DrawList, name: &str, at: Vec3, turn: Turn3) {
    for piece in group(name) {
        let solid = d.solid(piece.name, at).orient(turn);
        if piece.cover > 0.0 {
            solid.glass(piece.cover);
        }
    }
}

/// A thing whose place is given in meters, turned about the way up.
pub fn stand(d: &mut DrawList, name: &str, at: Vec3, faces: f32) {
    put(d, name, at * M, Turn3::about_z(faces));
}

fn pieces(d: &mut DrawList, all: &[Piece]) {
    for piece in all {
        let mut solid = d.solid(piece.name, vec(piece.at));
        if !piece.surface.is_empty() {
            solid = solid.surface(piece.surface);
        }
        if piece.cover > 0.0 {
            solid.glass(piece.cover);
        }
    }
}

/// A color with some of its own gone, as gloom has it.
fn grayer(color: Color, gone: f32) -> Color {
    let gray = (u32::from(color.r) * 3 + u32::from(color.g) * 6 + u32::from(color.b)) as f32 / 10.0;
    let part = |c: u8| (f32::from(c) + (gray - f32::from(c)) * gone) as u8;
    Color::rgba(part(color.r), part(color.g), part(color.b), color.a)
}

const fn vec([x, y, z]: [f32; 3]) -> Vec3 {
    vec3(x, y, z)
}

fn lamps(d: &mut DrawList, all: &[Bulb], mood: Mood, tick: u32) {
    for (k, bulb) in all.iter().enumerate() {
        let color = Color::rgb(bulb.color[0], bulb.color[1], bulb.color[2]);
        // Some of them have a bad wire.
        let flickers = k % 7 == 3 && (tick / 4 + k as u32 * 37).wrapping_mul(2_654_435_761) >> 28 == 0;
        let strength = bulb.strength * if flickers { 0.45 } else { 1.0 };
        let lamp = d.lamp(vec(bulb.at), bulb.reach, grayer(color, mood.gloom * 0.85)).strength(strength);
        if bulb.outer > 0.0 {
            lamp.cone(vec(bulb.way), bulb.inner, bulb.outer);
        }
    }
}

fn light(d: &mut DrawList, camera: Camera3, place: Place, mood: Mood) {
    let red = |color: Color, by: f32| Color::rgba((f32::from(color.r) + 40.0 * by * mood.wounds) as u8, color.g, color.b, color.a);
    let gray = |color: Color| grayer(color, mood.gloom * 0.8);
    match place {
        Place::Street => d
            .scene(camera)
            .light(vec3(0.5, 0.8, 0.3))
            .soft()
            .tint(Color::rgba(56, 66, 58, 90), red(Color::rgba(25, 31, 28, 112), 0.6))
            .haze(gray(Color::rgba(48, 54, 47, 242)), 6.0 * M, 88.0 * M)
            .sky(gray(Color::rgb(24, 28, 26)), gray(Color::rgb(50, 56, 49))),
        Place::Den => d
            .scene(camera)
            .light(vec3(0.3, 0.8, 0.6))
            .soft()
            .tint(Color::rgba(30, 31, 28, 150), red(Color::rgba(15, 17, 15, 150), 0.6))
            .haze(gray(Color::rgba(26, 28, 23, 150)), 4.0 * M, 17.0 * M)
            .sky(Color::rgb(8, 9, 8), Color::rgb(8, 9, 8)),
    };
}

fn finish(d: &mut DrawList, place: Place, mood: Mood) {
    let mixed = |a: f32, b: f32, by: f32| a + (b - a) * by;
    let (contrast, light, dark) = match place {
        Place::Street => (1.09, Color::rgba(240, 214, 160, 24), Color::rgba(12, 22, 20, 44)),
        Place::Den => (1.1, Color::rgba(240, 214, 160, 20), Color::rgba(14, 18, 16, 46)),
    };
    let hurt = mood.wounds;
    let dark = Color::rgba(mixed(dark.r.into(), 66.0, hurt) as u8, mixed(dark.g.into(), 12.0, hurt) as u8, mixed(dark.b.into(), 13.0, hurt) as u8, mixed(dark.a.into(), 120.0, hurt) as u8);
    let glow = if place == Place::Street { 1.35 } else { 1.2 };
    let width = if mood.fatigue > 0.25 { 5 } else { 4 };
    d.finish()
        .glow(width, mixed(glow, 3.2, mood.fatigue))
        .tone(contrast, mixed(0.92, 0.11, mood.gloom) + 0.12 * hurt * (1.0 - mood.gloom))
        .wash(light, dark);
}

/// A number from 0 to 1 that is always the same for `n`.
pub fn hash(n: u32) -> f32 {
    let n = n.wrapping_mul(0x9E37_79B9) ^ 0x5bd1_e995;
    let n = (n ^ (n >> 15)).wrapping_mul(0x85eb_ca6b);
    ((n ^ (n >> 13)) & 0xffff) as f32 / 65536.0
}

/// Rain round the eye: each drop falls through a box that goes with it.
fn rain(d: &mut DrawList, camera: Camera3, tick: u32) {
    let ahead = (camera.at - camera.from).ground().normalized();
    let from = camera.from * (1.0 / M);
    let middle = from.ground() + ahead * 8.0;
    let time = (tick % 36_000) as f32 * DT;
    let slant = vec3(0.09, 0.02, -1.0);
    let turn = engine::people::turn_of(slant * -1.0, vec3(0.0, 1.0, 0.0));
    let (wide, high) = (22.0, 9.0);
    for k in 0..820 {
        let fast = 11.0 + 4.0 * hash(k * 4 + 1);
        let fell = hash(k * 4) * high + time * fast;
        let round = (fell / high).floor();
        let own = k * 4 + (round as u32 % 997) * 8191;
        let z = high - (fell - round * high);
        let wrap = |p: f32, middle: f32| (p - middle + wide / 2.0).rem_euclid(wide) + middle - wide / 2.0;
        let x = wrap(hash(own + 2) * wide, middle.x);
        let y = wrap(hash(own + 3) * wide, middle.y);
        let at = vec3(x, y, z) + vec3(slant.x, slant.y, 0.0) * (high - z);
        let far = (at - from).dot(ahead.at_height(0.0));
        if far < 0.9 || Place::Street.ground().built(at.ground()) {
            continue;
        }
        let thick = far * 0.0015;
        let long = 0.34 + 0.3 * hash(k * 4 + 1);
        d.block(at * M, vec3(thick, thick, long) * M, Color::rgb(84, 94, 90)).orient(turn).no_shadow();
    }
    // Where it lands.
    for k in 0..70 {
        let turn = tick / 9 + k * 5;
        let own = k * 3 + (turn / 6 % 911) * 7919;
        let at = middle + vec2(hash(own) - 0.5, hash(own + 1) - 0.5) * 15.0;
        if !Place::Street.clear(at, 0.0) {
            continue;
        }
        let up = Place::Street.floor(at);
        let grown = (turn % 6) as f32 / 6.0;
        let size = 0.015 + 0.05 * grown;
        for side in 0..3 {
            let (sin, cos) = trig::sin_cos(side as f32 * 2.1 + hash(own + 2) * 6.0);
            d.block(vec3(at.x + cos * size, at.y + sin * size, up + 0.03 + 0.05 * grown * (1.0 - grown) * 4.0) * M, vec3(0.014, 0.014, 0.02) * M, Color::rgb(92, 102, 98)).no_shadow();
        }
    }
}

/// The parts of the Lodger, in the order of [`Part`].
const LODGER: [&[&str]; 15] = [
    &["lodger_hips"],
    &["lodger_chest", "lodger_chest2"],
    &["lodger_head", "lodger_head2", "lodger_hat"],
    &["lodger_arm_l"],
    &["lodger_arm_r"],
    &["lodger_fore_l"],
    &["lodger_fore_r"],
    &["lodger_hand_l"],
    &["lodger_hand_r"],
    &["lodger_thigh_l"],
    &["lodger_thigh_r"],
    &["lodger_shin_l"],
    &["lodger_shin_r"],
    &["lodger_foot_l"],
    &["lodger_foot_r"],
];

fn blot(d: &mut DrawList, feet: Vec3) {
    put(d, "blot", feet, Turn3::NONE);
}

pub fn lodger(d: &mut DrawList, man: &Man, gauge: bool) {
    let own = body();
    let joints = man.person.joints(&own.build);
    if man.up.abs() < 0.05 {
        let middle = (joints.ankles[0] + joints.ankles[1]) * 0.5;
        blot(d, middle.ground().at_height(man.feet().z));
    }
    for (bone, solids) in joints.bones(&own.build).iter().zip(LODGER) {
        for solid in solids {
            d.solid(solid, bone.at).orient(bone.turn);
        }
        if bone.part == Part::Head && gauge {
            d.solid("lodger_gauge", bone.at).orient(bone.turn);
        }
    }
    if let Some(turns) = own.coat(&joints, man.sat) {
        let hips = joints.bones(&own.build)[0];
        let tails = ["lodger_tail_fl", "lodger_tail_fr", "lodger_tail_bl", "lodger_tail_br"];
        for (k, (name, turn)) in tails.into_iter().zip(turns).enumerate() {
            let ahead = if k < 2 { 10.0 } else { -10.0 };
            let at = hips.at + hips.turn.apply(vec3(ahead * CM, 0.0, 11.0 * CM));
            // Turned about the hips' own way to the right.
            d.solid(name, at).orient(Turn3::about(hips.turn.apply(vec3(0.0, 1.0, 0.0)), -turn) * hips.turn);
        }
    }
}

/// One of the street, with as much of a face as his anger leaves them.
pub fn someone(d: &mut DrawList, someone: &Someone, anger: f32) {
    let build = someone.who.build();
    let joints = someone.person.joints(&build);
    let middle = (joints.ankles[0] + joints.ankles[1]) * 0.5;
    blot(d, middle.ground().at_height(someone.person.feet.z));
    folk(d, someone.who, &joints, anger);
}

pub fn folk(d: &mut DrawList, who: crate::folk::Who, joints: &Joints, anger: f32) {
    let names = who.pieces();
    let head = if anger < 0.75 { 9 } else if anger < 1.0 { 10 } else { 11 };
    // By the order of `Part`.
    const PIECES: [usize; 15] = [1, 0, 9, 2, 2, 3, 3, 4, 5, 6, 6, 7, 7, 8, 8];
    for (k, bone) in joints.bones(&who.build()).iter().enumerate() {
        let name = names[if k == 2 { head } else { PIECES[k] }];
        for piece in group(name) {
            d.solid(piece.name, bone.at).orient(bone.turn).scale(who.size());
        }
    }
}

pub fn world(d: &mut DrawList, world: &World) {
    seen(d, world, world.camera());
}

/// The same from any place: a camera on a wall sees what he does.
pub fn seen(d: &mut DrawList, world: &World, camera: Camera3) {
    let man = &world.man;
    let mood = world.mood();
    let tube = world.on_tube();
    let place = if tube { Place::Street } else { man.place };
    light(d, camera, place, mood);
    match place {
        Place::Street => {
            pieces(d, STREET);
            lamps(d, STREET_LAMPS, mood, world.tick);
            crate::street::draw(d, world, mood);
            rain(d, camera, world.tick);
        }
        Place::Den => {
            pieces(d, DEN);
            lamps(d, DEN_LAMPS, mood, world.tick);
            crate::den::draw(d, world, mood);
        }
    }
    let near = (camera.from - (man.at * M).at_height(camera.from.z)).length() < 0.55 * M;
    if !near && !tube && world.scene != crate::night::Scene::Pick {
        lodger(d, man, world.gauged());
    }
    d.end_scene();
    if tube {
        // A bad camera has no color, and burns out what is bright.
        d.finish().glow(4, 1.6).tone(1.32, 0.0).wash(Color::rgba(200, 224, 208, 34), Color::rgba(16, 24, 20, 60));
    } else {
        finish(d, place, mood);
    }
}
