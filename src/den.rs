//! His den: the chair at the screens, the stove, the ladder, and the tunnel he digs.

use engine::prelude::*;

use crate::World;
use crate::draw::{Mood, hash, stand};
use crate::place::M;

const BORES: [&str; 14] = ["bore_0", "bore_1", "bore_2", "bore_3", "bore_4", "bore_5", "bore_6", "bore_7", "bore_8", "bore_9", "bore_10", "bore_11", "bore_12", "bore_13"];
const FACES: [&str; 15] = ["face_0", "face_1", "face_2", "face_3", "face_4", "face_5", "face_6", "face_7", "face_8", "face_9", "face_10", "face_11", "face_12", "face_13", "face_14"];
/// Where the chair stands, before the desk.
pub const CHAIR: Vec2 = vec2(-1.0, -4.15);

pub fn draw(d: &mut DrawList, world: &World, _mood: Mood) {
    let dug = (world.dug() as usize).min(14);
    for bore in &BORES[..dug] {
        stand(d, bore, Vec3::ZERO, 0.0);
    }
    stand(d, FACES[dug], Vec3::ZERO, 0.0);
    stand(d, "chair", CHAIR.at_height(0.0), 0.0);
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
