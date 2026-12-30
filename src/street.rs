//! What happens in the street, and what stands there one night only.

use engine::prelude::*;

use crate::World;
use crate::draw::{Mood, someone, stand};
use crate::folk::{Someone, Way, Who};
use crate::place::{Place, north};

/// The two cameras: where each hangs on its wall, and the way out from that wall.
pub const CAMERAS: [(Vec3, f32); 2] = [(vec3(6.35, -1.0, 4.3), std::f32::consts::PI), (vec3(-6.4, -15.0, 4.6), 0.0)];
const HANGS: f32 = 0.86;

/// Those who are always about.
pub fn regulars() -> Vec<Someone> {
    let west = std::f32::consts::PI;
    vec![
        Someone::new(Who::Docker, north(-5.95, 3.1), 0.1, Way::Slumps),
        Someone::new(Who::Smoker, north(-5.6, 9.2), 0.3, Way::Smokes),
        Someone::new(Who::Docker, north(-4.9, 6.6), -1.2, Way::Talks),
        Someone::new(Who::Clerk, north(-4.4, 7.6), 1.9, Way::Plain),
        Someone::new(Who::Woman, north(5.6, -3.4), west, Way::Waits),
    ]
}

/// Where the lens of a camera is.
pub fn lens(k: usize) -> Vec3 {
    let (at, out) = CAMERAS[k];
    at + Vec2::from_angle(out).at_height(0.0) * HANGS + vec3(0.0, 0.0, 0.1)
}

pub fn draw(d: &mut DrawList, world: &World, mood: Mood) {
    for (k, turn) in world.cameras.iter().enumerate() {
        let (at, out) = CAMERAS[k];
        let neck = at + Vec2::from_angle(out).at_height(0.0) * HANGS;
        // The model looks to the north, and hangs its head.
        let faces = Turn3::about_z(turn + std::f32::consts::FRAC_PI_2);
        let down = faces * Turn3::about(vec3(1.0, 0.0, 0.0), 0.42);
        for name in ["cam_head", if world.tick / 40 % 3 < 2 { "cam_on" } else { "cam_off" }] {
            crate::draw::put(d, name, neck * crate::place::M, down);
        }
    }
    for one in &world.folk {
        someone(d, one, mood.anger);
    }
    let _ = (stand as fn(&mut DrawList, &str, Vec3, f32), Place::Street);
}
