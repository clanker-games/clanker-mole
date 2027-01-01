//! His den: the chair at the screens, the stove, the ladder, and the tunnel he digs.

use engine::prelude::*;

use crate::World;
use crate::draw::{Mood, hash, stand};
use crate::night::{CRATE, Passes, STOOL, Scene};
use crate::man::LIPS;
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
    crate::flesh::draw(d, world);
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
        let foot = vec2(-1.05, r.way_up - 0.6);
        for side in [-0.2, 0.2] {
            d.block(vec3(foot.x, foot.y + side, 1.2) * M, vec3(0.06, 0.06, 2.4) * M, Color::rgb(58, 48, 37)).no_shadow();
        }
        for k in 0..7 {
            d.block(vec3(foot.x, foot.y, 0.3 + k as f32 * 0.32) * M, vec3(0.05, 0.4, 0.05) * M, Color::rgb(66, 55, 42)).no_shadow();
        }
        d.lamp(vec3(foot.x + 0.4, foot.y, 1.9) * M, 2.8 * M, Color::rgb(110, 170, 200)).strength(3.0);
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
    mouth(d, world);
    if dug > 1 {
        d.lamp(vec3(0.3, dug as f32 - 1.2, 0.5) * M, 3.0 * M, Color::rgb(236, 172, 96)).strength(2.0);
    }
}

/// The mouth of his tunnel, behind the eye most of the time: an oil lamp hangs on its post, and
/// another burns inside, so its light lies on the floor of the room, and comes and goes a little.
fn mouth(d: &mut DrawList, world: &World) {
    let warm = Color::rgb(244, 160, 76);
    let time = (world.tick % 36_000) as f32 * DT;
    let burns = 1.0 + 0.09 * trig::sin(time * 7.3) * trig::sin(time * 2.9);
    let at = vec3(-1.28, -0.34, 1.62);
    d.block((at + vec3(0.0, 0.0, 0.2)) * M, vec3(0.02, 0.02, 0.2) * M, Color::rgb(60, 52, 42)).no_shadow();
    d.block((at + vec3(0.0, 0.0, 0.1)) * M, vec3(0.15, 0.15, 0.035) * M, Color::rgb(52, 46, 38)).no_shadow();
    d.block(at * M, vec3(0.1, 0.1, 0.16) * M, Color::rgb(255, 206, 122)).shine(1.0).no_shadow();
    d.block((at - vec3(0.0, 0.0, 0.1)) * M, vec3(0.15, 0.15, 0.04) * M, Color::rgb(52, 46, 38)).no_shadow();
    d.lamp((at + vec3(0.1, -0.3, 0.0)) * M, 3.6 * M, warm).strength(2.0 * burns);
    // Inside, by the wall, where he does not walk through it.
    d.lamp(vec3(0.0, 0.35, 1.35) * M, 4.2 * M, warm).strength(2.7 * burns);
}

/// What he has: in his hand on its way to his mouth. A cigarette and a worm stay there when
/// the hand goes, and a bottle and a mug go down with it.
fn holds(d: &mut DrawList, world: &World, vice: Vice) {
    let man = &world.man;
    if man.time < 0.55 {
        return;
    }
    let build = crate::man::body().build;
    let joints = man.person.joints(&build);
    let way = (joints.wrists[1] - joints.elbows[1]) * (1.0 / (joints.wrists[1] - joints.elbows[1]).length().max(0.1));
    let hand = joints.wrists[1] + way * (0.13 * M);
    let turn = Turn3::about_z(man.faces);
    let head = joints.bones(&build)[2];
    let size = |x: f32, y: f32, z: f32| vec3(x, y, z) * M;
    let lips = head.at + head.turn.apply(LIPS * M);
    let soft = |x: f32| { let x = x.clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) };
    // How far it has come from his hand to his lips, and what goes down again with the hand.
    let up = soft((man.time - 0.75) / 0.6);
    let there = up * (1.0 - soft((man.time - 1.9) / 0.45));
    // It goes by the hand for most of the way, and is laid to his lips at the end of it.
    let laid = |share: f32| share.powi(5);
    match vice {
        Vice::Smoke => {
            // It sticks out at the side of his mouth, clear of the snout.
            let at = hand + (lips - hand) * laid(up);
            let aim = head.turn * Turn3::about_z(0.38) * Turn3::about(vec3(0.0, 1.0, 0.0), 0.34);
            let along = |far: f32| at + aim.apply(size(far, 0.0, 0.0));
            d.block(along(0.045), size(0.105, 0.017, 0.017), Color::rgb(232, 226, 206)).orient(aim);
            let tip = along(0.105);
            let draws = up >= 1.0 && man.time < 2.3;
            d.block(tip, size(0.02, 0.021, 0.021), if draws { Color::rgb(255, 170, 70) } else { Color::rgb(250, 104, 40) }).orient(aim);
            d.lamp(tip + aim.apply(size(0.04, 0.02, 0.0)), 1.0 * M, Color::rgb(255, 140, 64)).strength(if draws { 3.6 } else { 1.8 });
            for k in 0..11 {
                let age = (man.time * 0.45 + k as f32 / 11.0).fract();
                let up = vec3(0.05 * trig::sin(age * 8.0 + man.time), 0.0, 0.03 + 0.62 * age) * M;
                let wide = 0.02 + 0.05 * age;
                d.block(tip + up, size(wide, wide, wide), Color::rgb(176, 178, 172)).orient(Turn3::about_z(age * 4.0 + k as f32)).glass(0.62 * (1.0 - age)).no_shadow();
            }
        }
        Vice::Drink => {
            // Its neck goes to his lips from the side, and its bottom goes up as he drinks.
            let turn = turn * Turn3::about(vec3(0.443, -0.896, 0.0), 1.86 * there);
            let hand = hand + (lips - turn.apply(size(0.0, 0.0, 0.225)) - hand) * laid(there);
            let glass = Color::rgb(66, 124, 74);
            let part = |d: &mut DrawList, up: f32, size: Vec3, color: Color| {
                d.block(hand + turn.apply(vec3(0.0, 0.0, up) * M), size, color).orient(turn);
            };
            part(d, 0.03, size(0.085, 0.085, 0.17), glass);
            part(d, 0.03, size(0.09, 0.09, 0.08), Color::rgb(214, 196, 150));
            part(d, 0.16, size(0.036, 0.036, 0.1), glass);
            part(d, 0.215, size(0.044, 0.044, 0.025), Color::rgb(196, 160, 84));
        }
        Vice::Coffee => {
            // The rim goes to his lips from the side, and he tips it.
            let turn = turn * Turn3::about(vec3(0.47, -0.883, 0.0), 0.75 * there);
            let hand = hand + (lips - turn.apply(size(-0.042, -0.022, 0.105)) - hand) * laid(there);
            let part = |d: &mut DrawList, at: Vec3, size: Vec3, color: Color| {
                d.block(hand + turn.apply(at * M), size, color).orient(turn);
            };
            part(d, vec3(0.0, 0.0, 0.05), size(0.1, 0.1, 0.12), Color::rgb(168, 176, 172));
            part(d, vec3(0.0, 0.0, 0.112), size(0.085, 0.085, 0.008), Color::rgb(44, 28, 20));
            part(d, vec3(0.0, 0.0, 0.02), size(0.104, 0.104, 0.018), Color::rgb(58, 84, 110));
            for (up, high) in [(0.085, 0.016), (0.05, 0.08), (0.018, 0.016)] {
                let out = if high > 0.05 { 0.09 } else { 0.07 };
                part(d, vec3(0.0, out, up), size(0.016, if high > 0.05 { 0.016 } else { 0.05 }, high), Color::rgb(168, 176, 172));
            }
        }
        Vice::Worms => {
            let at = hand + (lips - hand) * laid(up);
            let placed = man.time > 1.6;
            // They hang and wriggle, and go in one after another.
            for k in 0..4 {
                let gone = if placed { ((man.time - 1.9 - 0.35 * k as f32) / 0.5).clamp(0.0, 1.0) } else { 0.0 };
                if gone >= 1.0 {
                    continue;
                }
                let mut from = at + turn.apply(size(0.012 * k as f32 - 0.03, 0.011 * k as f32 - 0.012, 0.0));
                for piece in 0..5 {
                    let wave = trig::sin((world.tick % 600) as f32 * 0.21 + k as f32 * 2.0 + piece as f32 * 1.1) * 0.016;
                    let long = 0.034 * (1.0 - gone);
                    from = from + turn.apply(size(wave, wave * 0.7, -long));
                    d.block(from, size(0.022, 0.022, long + 0.012), if piece == 2 { Color::rgb(232, 150, 136) } else { Color::rgb(206, 112, 102) }).orient(turn);
                }
            }
        }
    }
}
