//! His den: the chair at the screens, the stove, the ladder, and the tunnel he digs.

use engine::prelude::*;

use crate::World;
use crate::draw::{Mood, hash, stand};
use crate::night::{Passes, STOOL, Scene};
use crate::place::M;

const BORES: [&str; 14] = ["bore_0", "bore_1", "bore_2", "bore_3", "bore_4", "bore_5", "bore_6", "bore_7", "bore_8", "bore_9", "bore_10", "bore_11", "bore_12", "bore_13"];
const FACES: [&str; 15] = ["face_0", "face_1", "face_2", "face_3", "face_4", "face_5", "face_6", "face_7", "face_8", "face_9", "face_10", "face_11", "face_12", "face_13", "face_14"];
/// Where the chair stands, before the desk.
pub const CHAIR: Vec2 = vec2(-1.0, -4.25);

pub fn draw(d: &mut DrawList, world: &World, _mood: Mood) {
    let dug = (world.dug() as usize).min(14);
    for bore in &BORES[..dug] {
        stand(d, bore, Vec3::ZERO, 0.0);
    }
    stand(d, FACES[dug], vec3(0.0, dug as f32, 0.0), 0.0);
    // He sits back in either: the middle of the seat is where he sits.
    stand(d, "chair", CHAIR.at_height(0.0), 0.0);
    stand(d, "stool", STOOL.at_height(0.0), 0.0);
    let r = &world.tuning.rules;
    if world.run.way_up(r) {
        // The way up at the end of the street, half way down the tunnel's side.
        let foot = vec2(-1.05, r.way_up as f32 - 0.6);
        for side in [-0.2, 0.2] {
            d.block(vec3(foot.x, foot.y + side, 1.2) * M, vec3(0.06, 0.06, 2.4) * M, Color::rgb(58, 48, 37)).no_shadow();
        }
        for k in 0..7 {
            d.block(vec3(foot.x, foot.y, 0.3 + k as f32 * 0.32) * M, vec3(0.05, 0.4, 0.05) * M, Color::rgb(66, 55, 42)).no_shadow();
        }
        d.lamp(vec3(foot.x + 0.4, foot.y, 1.9) * M, 2.8 * M, Color::rgb(110, 170, 200)).strength(3.0);
    }
    let tape = world.case().is_some_and(|case| case.id == "tape");
    if tape {
        // A reel on the desk, under the lamp of the screens.
        let at = vec3(-0.62, -5.2, 0.86);
        d.block(at * M, vec3(0.34, 0.26, 0.05) * M, Color::rgb(70, 66, 54));
        for side in [-0.08, 0.08] {
            d.block((at + vec3(side, 0.0, 0.04)) * M, vec3(0.13, 0.13, 0.03) * M, Color::rgb(24, 24, 24));
        }
        d.lamp((at + vec3(0.0, 0.2, 0.5)) * M, 1.6 * M, Color::rgb(250, 190, 104)).strength(2.4);
    }
    // Earth flies as his claws go in.
    if world.scene == Scene::Passes(Passes::Digs) {
        for k in 0..14 {
            let time = (world.man.time * 1.25 + hash(k * 7) * 1.0).fract() * 0.8;
            let side = (hash(k * 7 + 1) - 0.5) * 1.5;
            let from = vec3(side * 0.3, world.dug() - 0.15, 1.2);
            let vel = vec3(side * 1.6, -1.6 - 1.2 * hash(k * 7 + 2), 1.4 + hash(k * 7 + 3));
            let at = from + vel * time + vec3(0.0, 0.0, -4.9 * time * time);
            if at.z > 0.02 && world.man.time > 0.25 {
                stand(d, "clod", at, time * 9.0);
            }
        }
    }
    // The rain comes down the way up.
    for k in 0..22 {
        let fell = (hash(k * 5) + world.tick as f32 * DT * (2.6 + hash(k * 5 + 1))).fract();
        let at = vec3(2.65 + (hash(k * 5 + 2) - 0.5) * 0.9, -5.6 + (hash(k * 5 + 3) - 0.4) * 0.8, 2.5 * (1.0 - fell));
        d.block(at * M, vec3(0.008, 0.008, 0.16) * M, Color::rgb(120, 160, 176)).no_shadow();
    }
    // An oil lamp hangs by the mouth of the tunnel, and one is where he digs.
    d.lamp(vec3(-1.5, -0.7, 1.7) * M, 3.4 * M, Color::rgb(236, 164, 88)).strength(1.5);
    if dug > 1 {
        d.lamp(vec3(0.3, dug as f32 - 1.2, 0.5) * M, 3.0 * M, Color::rgb(236, 172, 96)).strength(2.0);
    }
}
