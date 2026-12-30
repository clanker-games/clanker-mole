//! His den: the chair at the screens, the stove, the ladder, and the tunnel he digs.

use engine::prelude::*;

use crate::World;
use crate::draw::{Mood, hash, stand};
use crate::night::{CRATE, Passes, STOOL, Scene};
use crate::rules::Vice;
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
    crate::calls::phones(d, world);
    if world.scene == Scene::Caught {
        for one in &world.folk {
            crate::draw::someone(d, one, 0.0);
        }
        d.lamp(vec3(0.9, -2.9, 2.0) * M, 3.0 * M, Color::rgb(240, 176, 100)).strength(1.8);
    }
    // A crate by the desk: cigarettes, a bottle, a mug, and a jar that moves.
    let on = |x: f32, y: f32, up: f32| (CRATE + vec2(x, y)).at_height(up) * M;
    let wood = Color::rgb(74, 58, 40);
    d.block(on(0.0, 0.0, 0.27), vec3(0.56, 0.42, 0.5) * M, Color::rgb(50, 40, 29));
    for up in [0.09, 0.27, 0.45] {
        d.block(on(0.0, 0.0, up), vec3(0.6, 0.46, 0.12) * M, wood);
    }
    d.block(on(-0.18, 0.1, 0.55), vec3(0.09, 0.13, 0.035) * M, Color::rgb(196, 186, 160));
    d.block(on(-0.18, 0.06, 0.557), vec3(0.092, 0.05, 0.035) * M, Color::rgb(168, 48, 36));
    d.block(on(-0.04, -0.06, 0.64), vec3(0.085, 0.085, 0.22) * M, Color::rgb(48, 84, 56));
    d.block(on(-0.04, -0.06, 0.8), vec3(0.035, 0.035, 0.12) * M, Color::rgb(48, 84, 56));
    d.block(on(-0.04, -0.06, 0.62), vec3(0.088, 0.088, 0.09) * M, Color::rgb(186, 172, 132));
    d.block(on(0.08, 0.1, 0.565), vec3(0.09, 0.09, 0.1) * M, Color::rgb(142, 146, 140));
    d.block(on(0.08, 0.1, 0.612), vec3(0.075, 0.075, 0.012) * M, Color::rgb(34, 22, 14));
    d.block(on(0.21, -0.02, 0.6), vec3(0.13, 0.13, 0.16) * M, Color::rgb(104, 128, 112));
    d.block(on(0.21, -0.02, 0.69), vec3(0.135, 0.135, 0.02) * M, Color::rgb(120, 104, 60));
    for k in 0..4 {
        let turns = (world.tick as f32 * DT * 0.7 + k as f32 * 1.7) % std::f32::consts::TAU;
        let at = vec3(0.21 + 0.03 * trig::sin(turns), 0.05, 0.55 + 0.03 * k as f32);
        d.block(on(at.x, at.y, at.z), vec3(0.06, 0.02, 0.018) * M, Color::rgb(190, 112, 104));
    }
    d.lamp(on(0.0, 0.45, 1.25), 1.7 * M, Color::rgb(240, 180, 104)).strength(1.6);
    if let Scene::Passes(Passes::Has(vice)) = world.scene {
        holds(d, world, vice);
    }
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

/// What is in his hand as it goes to his mouth.
fn holds(d: &mut DrawList, world: &World, vice: Vice) {
    let man = &world.man;
    if !(0.55..3.0).contains(&man.time) {
        return;
    }
    let joints = man.person.joints(&crate::man::body().build);
    let way = (joints.wrists[1] - joints.elbows[1]) * (1.0 / (joints.wrists[1] - joints.elbows[1]).length().max(0.1));
    let at = joints.wrists[1] + way * (0.13 * M);
    let turn = Turn3::about_z(man.faces);
    let size = |x: f32, y: f32, z: f32| vec3(x, y, z) * M;
    match vice {
        Vice::Smoke => {
            d.block(at, size(0.09, 0.016, 0.016), Color::rgb(222, 214, 192)).orient(turn);
            let tip = at + turn.apply(size(0.05, 0.0, 0.0));
            d.block(tip, size(0.02, 0.02, 0.02), Color::rgb(255, 128, 48)).orient(turn);
            d.lamp(tip, 0.9 * M, Color::rgb(255, 140, 64)).strength(if man.time < 1.8 { 3.0 } else { 1.4 });
            for k in 0..5 {
                let age = (man.time * 0.5 + k as f32 * 0.2).fract();
                let up = vec3(0.03 * trig::sin(age * 9.0), 0.0, 0.5 * age) * M;
                for piece in crate::draw::group("smoke") {
                    d.solid(piece.name, tip + up).scale(0.05 + 0.1 * age).glass(0.35 * (1.0 - age));
                }
            }
        }
        Vice::Drink => {
            d.block(at, size(0.08, 0.08, 0.2), Color::rgb(48, 84, 56)).orient(turn);
        }
        Vice::Coffee => {
            d.block(at, size(0.09, 0.09, 0.1), Color::rgb(142, 146, 140)).orient(turn);
        }
        Vice::Worms => {
            for k in 0..4 {
                let wave = trig::sin((world.tick % 600) as f32 * 0.2 + k as f32 * 2.0) * 0.02;
                d.block(at + turn.apply(size(0.02 * k as f32 - 0.03, wave, -0.05)), size(0.018, 0.018, 0.12), Color::rgb(196, 112, 104)).orient(turn);
            }
        }
    }
}
