//! He walks as a man does: a foot in the air goes ahead, and one on the ground stays.

use engine::prelude::*;
use mole::man::{Doing, body};
use mole::night::Scene;
use mole::place::{M, Place, north};
use mole::{Begin, HURRY, Tuning, World};

#[test]
fn a_lifted_foot_goes_ahead_and_a_planted_one_stays() {
    for (hurries, wounds) in [(false, 0), (true, 0), (false, 20)] {
        let mut world = World::new(1, Tuning { begin: Begin::Night, ..Tuning::default() });
        world.run.wounds = wounds;
        world.case_on = false;
        world.folk.clear();
        world.man.put(Place::Street, north(-1.0, -2.0), north(0.0, 1.0).angle());
        world.man.begins(Doing::Walks);
        world.enters(Scene::Free);
        let input = if hurries { Input { up: true, ..Input::NONE }.holding(HURRY) } else { Input { up: true, ..Input::NONE } };
        let build = body().build;
        let mut was: Option<([Vec3; 2], [bool; 2])> = None;
        let (mut steps, mut lifted) = (0, 0);
        for tick in 0..420 {
            world.step(&input, &mut Vec::new());
            let ankles = world.man.person.joints(&build).ankles;
            let stands = [0, 1].map(|side| world.man.person.stands_on(side));
            if let Some((before, stood)) = was
                && tick > 60
            {
                for side in 0..2 {
                    let moved = (ankles[side] - before[side]) * (1.0 / M);
                    // The street goes to the north, which is up the picture.
                    let ahead = -moved.y;
                    if !stands[side] && !stood[side] {
                        lifted += 1;
                        assert!(ahead > -0.004, "tick {tick}: a lifted foot goes back by {:.3} m", -ahead);
                    } else if stands[side] && stood[side] {
                        // It rolls over the ball as he goes on, and does not slide.
                        assert!(ahead.abs() < 0.035, "tick {tick}: a planted foot slides by {ahead:.3} m");
                    } else if stands[side] {
                        steps += 1;
                    }
                }
            }
            was = Some((ankles, stands));
        }
        assert!(steps >= 8 && lifted > 60, "{steps} steps and {lifted} ticks in the air");
    }
}
