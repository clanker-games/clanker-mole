//! What stands about in the street to be thrown into, and what was torn out of a hand.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use super::{Event, Fight};
use crate::place::M;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Thing {
    pub at: Vec2,
    /// The height of the floor it stands on.
    pub on: f32,
    pub half: Vec2,
    pub high: f32,
    pub turn: f32,
    /// A barrel, and no crate.
    pub round: bool,
    pub broken: bool,
}

impl Thing {
    /// Where it begins to be in the way of what flies, which may be under its floor for a moment.
    pub fn rises(&self) -> f32 {
        self.on - 0.5
    }

    /// Whether it is in the way of one who is `thick` round.
    pub fn holds(&self, at: Vec2, thick: f32) -> bool {
        let off = at - self.at;
        !self.broken && off.x.abs() < self.half.x + thick && off.y.abs() < self.half.y + thick
    }
}

/// What a try begins with.
pub fn crates() -> Vec<Thing> {
    let thing = |x: f32, north: f32, wide: f32, deep: f32, high: f32, turn: f32, round: bool| Thing { at: vec2(x, -north), on: crate::place::Place::Street.floor(vec2(x, -north)), half: vec2(wide, deep) * 0.5, high, turn, round, broken: false };
    vec![
        thing(2.55, 7.6, 1.0, 1.0, 0.95, 0.1, false),
        thing(2.7, 6.45, 0.75, 0.75, 0.7, -0.2, false),
        thing(-2.9, 11.3, 1.05, 0.9, 0.9, 0.06, false),
        thing(-2.35, 5.3, 0.66, 0.66, 0.92, 0.0, true),
        thing(1.9, 12.4, 0.66, 0.66, 0.92, 0.0, true),
        thing(2.7, 12.7, 0.66, 0.66, 0.92, 0.0, true),
    ]
}

/// What stands about in the coal cellar. The first has the lantern on it.
pub fn in_cellar() -> Vec<Thing> {
    let on = crate::house::ground::CELLAR;
    let thing = |x: f32, north: f32, wide: f32, deep: f32, high: f32, turn: f32, round: bool| Thing { at: vec2(x, -north), on, half: vec2(wide, deep) * 0.5, high, turn, round, broken: false };
    vec![
        thing(-10.0, -7.75, 0.7, 0.7, 0.66, 0.12, false),
        thing(-9.55, -11.75, 0.66, 0.66, 0.92, 0.0, true),
        thing(-15.6, -11.85, 0.85, 0.8, 0.8, -0.1, false),
        thing(-6.85, -9.55, 0.66, 0.66, 0.92, 0.0, true),
    ]
}

/// A pipe or a baton on its way to the ground, or lying there.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Weapon {
    pub pipe: bool,
    pub at: Vec3,
    pub vel: Vec3,
    pub turn: f32,
    pub tips: f32,
    pub spins: f32,
}

impl Fight {
    pub fn weapons_step(&mut self, events: &mut Vec<Event>) {
        for k in 0..self.weapons.len() {
            let mut one = self.weapons[k];
            let floor = self.site.under(one.at) + 0.04;
            if one.vel == Vec3::ZERO {
                continue;
            }
            one.vel.z -= 9.8 * DT;
            let to = one.at + one.vel * DT;
            let to = if self.site.clear(to) { to } else { one.at.ground().at_height(to.z) };
            one.at = to;
            one.tips += one.spins * DT;
            one.turn += one.spins * 0.3 * DT;
            if one.at.z < floor {
                one.at.z = floor;
                if one.vel.z < -1.2 {
                    events.push(Event::Drops { at: self.heard(one.at.ground(), floor, 0.0) });
                    one.vel = vec3(one.vel.x * 0.45, one.vel.y * 0.45, -one.vel.z * 0.3);
                    one.spins *= 0.5;
                } else {
                    (one.vel, one.tips, one.spins) = (Vec3::ZERO, 0.0, 0.0);
                }
            }
            self.weapons[k] = one;
        }
    }
}

fn plank(d: &mut DrawList, at: Vec3, size: Vec3, turn: Turn3, color: Color) {
    d.block(at * M, size * M, color).orient(turn);
}

/// The crates, the barrels and what is left of them.
pub fn draw(d: &mut DrawList, fight: &Fight) {
    let (wood, dark, band) = (Color::rgb(54, 46, 38), Color::rgb(38, 32, 28), Color::rgb(46, 48, 54));
    for (k, thing) in fight.things.iter().enumerate() {
        let floor = thing.on;
        let on = |x: f32, y: f32, z: f32| {
            let (sin, cos) = trig::sin_cos(thing.turn);
            vec3(thing.at.x + x * cos - y * sin, thing.at.y + x * sin + y * cos, floor + z)
        };
        let turn = Turn3::about_z(thing.turn);
        let (w, h) = (thing.half * 2.0, thing.high);
        if thing.broken {
            // Boards every which way.
            for n in 0..9u32 {
                let own = |m: u32| crate::draw::hash(k as u32 * 97 + n * 13 + m);
                let at = on((own(0) - 0.5) * w.x * 1.9, (own(1) - 0.5) * w.y * 1.9, 0.03 + 0.07 * own(2));
                let lies = Turn3::about_z(own(3) * 6.0) * Turn3::about(vec3(0.0, 1.0, 0.0), (own(4) - 0.5) * 0.4);
                plank(d, at, vec3(0.45 + 0.4 * own(5), 0.11, 0.03), lies, if n % 3 == 0 { dark } else { wood });
            }
            continue;
        }
        if thing.round {
            for (n, by) in [0.0, std::f32::consts::FRAC_PI_4].into_iter().enumerate() {
                let s = w.x * 0.82;
                plank(d, on(0.0, 0.0, h * 0.5), vec3(s, s, h - 0.01 * n as f32), Turn3::about_z(by), wood);
                plank(d, on(0.0, 0.0, h * 0.5), vec3(s * 1.09, s * 1.09, h * 0.42), Turn3::about_z(by), dark);
                for up in [0.14, 0.86] {
                    plank(d, on(0.0, 0.0, h * up), vec3(s * 1.05, s * 1.05, 0.05), Turn3::about_z(by), band);
                }
            }
            plank(d, on(0.0, 0.0, h + 0.004), vec3(w.x * 0.66, w.x * 0.66, 0.02), turn, dark);
            continue;
        }
        plank(d, on(0.0, 0.0, h * 0.5), vec3(w.x - 0.06, w.y - 0.06, h - 0.05), turn, dark);
        // Boards on its four sides and its lid, with the dark of it between them.
        for n in 0..3 {
            let z = h * (0.19 + 0.31 * n as f32);
            plank(d, on(0.0, 0.0, z), vec3(w.x - 0.02, w.y - 0.02, h * 0.25), turn, wood);
            let y = w.y * (-0.32 + 0.32 * n as f32);
            plank(d, on(0.0, y, h - 0.02), vec3(w.x - 0.02, w.y * 0.29, 0.04), turn, wood);
        }
        for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            plank(d, on(x * (w.x * 0.5 - 0.05), y * (w.y * 0.5 - 0.05), h * 0.5), vec3(0.12, 0.12, h), turn, Color::rgb(64, 45, 30));
        }
    }
    for one in &fight.weapons {
        let turn = Turn3::about_z(one.turn) * Turn3::about(vec3(0.0, 1.0, 0.0), one.tips);
        weapon(d, one.pipe, one.at * M, turn);
    }
}

/// How long each is, from the hand to its end.
pub const fn long(pipe: bool) -> f32 {
    if pipe { 0.78 } else { 0.5 }
}

/// A pipe or a baton that points along x, held near its end at `at`.
pub fn weapon(d: &mut DrawList, pipe: bool, at: Vec3, turn: Turn3) {
    let on = |x: f32| at + turn.apply(vec3(x, 0.0, 0.0) * M);
    if pipe {
        let steel = Color::rgb(100, 96, 111);
        d.block(on(0.33), vec3(0.9, 0.05, 0.05) * M, steel).orient(turn);
        d.block(on(0.33), vec3(0.9, 0.05, 0.05) * M, steel).orient(turn * Turn3::about(vec3(1.0, 0.0, 0.0), std::f32::consts::FRAC_PI_4));
        d.block(on(0.74), vec3(0.11, 0.09, 0.09) * M, Color::rgb(120, 76, 60)).orient(turn);
        d.block(on(-0.08), vec3(0.16, 0.065, 0.065) * M, Color::rgb(56, 37, 33)).orient(turn);
    } else {
        d.block(on(0.22), vec3(0.6, 0.042, 0.042) * M, Color::rgb(66, 46, 34)).orient(turn);
        d.block(on(0.5), vec3(0.05, 0.05, 0.05) * M, Color::rgb(120, 91, 45)).orient(turn);
        d.block(on(-0.04), vec3(0.14, 0.052, 0.052) * M, Color::rgb(34, 30, 28)).orient(turn);
    }
}
