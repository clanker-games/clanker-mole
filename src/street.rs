//! What happens in the street, and what stands there one night only. This is where he can
//! tell how near they are to knowing him: people nod, then stop talking as he comes, then
//! the cameras turn after him, and at last two men wait at his hatch.

use engine::prelude::*;

use crate::{World, words};
use crate::draw::{Mood, put, someone, stand};
use crate::folk::{Someone, Way, Who};
use crate::man::{toward, wrapped};
use crate::night::{LEVER, Passes, Scene};
use crate::place::{DRAIN, M, Place, north};

/// The two cameras: where each hangs on its wall, and the way out from that wall.
pub const CAMERAS: [(Vec3, f32); 2] = [(vec3(6.35, -1.0, 4.3), std::f32::consts::PI), (vec3(-6.4, -15.0, 4.6), 0.0)];
const HANGS: f32 = 0.86;
/// How high the floor of the scaffold is.
pub const SCAFFOLD: f32 = 1.32;
const SOUTH: f32 = std::f32::consts::FRAC_PI_2;
/// How far a camera's lamp goes, in meters.
const REACH: f32 = 13.0;
const HUT: Vec2 = north(17.5, 21.0);

pub fn stands(who: Who, at: Vec2, faces: f32, way: Way) -> Someone {
    Someone::new(who, at, faces, way)
}

/// Those who are always about.
pub fn regulars() -> Vec<Someone> {
    vec![
        stands(Who::Docker, north(-5.95, 3.1), 0.1, Way::Slumps),
        stands(Who::Smoker, north(-5.6, 9.2), 0.3, Way::Smokes),
        stands(Who::Docker, north(-4.9, 6.9), -1.2, Way::Talks),
        stands(Who::Woman, north(-4.5, 7.9), 1.9, Way::Talks),
        stands(Who::Docker, north(5.2, 11.6), 2.6, Way::Talks),
        stands(Who::Smoker, north(4.6, 12.6), 1.2, Way::Plain),
        stands(Who::Clerk, north(-5.0, 19.0), 0.4, Way::Plain),
    ]
}

/// The two who wait at his hatch when one more slip is the last.
fn door() -> [Someone; 2] {
    [stands(Who::Guard, north(-3.7, 0.3), -0.5, Way::Waits), stands(Who::Thug, north(-3.5, 3.4), 0.4, Way::Waits)]
}

/// The night of the tram: the foreman at the lever, Edda in the hut, three on the other line.
pub fn points() -> Vec<Someone> {
    vec![
        stands(Who::Foreman, north(-3.75, 17.2), 2.6, Way::Waits),
        stands(Who::Edda, HUT + vec2(-0.1, 0.2), 2.8, Way::Sits),
        stands(Who::Docker, north(-0.5, 29.6), 0.5, Way::Talks),
        stands(Who::Smoker, north(0.7, 30.3), 2.6, Way::Smokes),
        stands(Who::Docker, north(0.2, 31.2), 1.6, Way::Plain),
    ]
}

pub fn yard() -> Vec<Someone> {
    vec![stands(Who::Foreman, north(-25.3, 19.75), -1.9, Way::Works)]
}

/// Where the lens of a camera is.
pub fn lens(k: usize) -> Vec3 {
    let (at, out) = CAMERAS[k];
    at + Vec2::from_angle(out).at_height(0.0) * HANGS + vec3(0.0, 0.0, 0.1)
}

impl World {
    /// How near they are, in the steps the street shows it in: 0 to 3.
    pub fn wonder(&self) -> u8 {
        let r = &self.tuning.rules;
        if !self.kept.opened {
            return 0;
        }
        let sus = self.run.sus;
        u8::from(sus >= r.sus_quiet) + u8::from(sus >= r.sus_cameras) + u8::from(sus >= r.sus_door)
    }

    /// Everyone in the street goes on by a step.
    pub fn street_steps(&mut self) {
        let wonder = self.wonder();
        // Two men wait, on a night when nothing else is staged there.
        if wonder > self.wondered && self.scene == Scene::Free && self.man.place == Place::Street && self.since > 1.0 {
            self.wondered = wonder;
            self.says("", words::WONDER[usize::from(wonder) - 1]);
        }
        let waits = wonder >= 3 && matches!(self.scene, Scene::Free | Scene::Dusk);
        let there = self.folk.iter().any(|one| one.who == Who::Thug);
        if waits && !there {
            self.folk.extend(door());
        }
        let staged = self.case().map_or(0, |case| case.cast.len());
        let first_of_case = self.folk.len() - staged.min(self.folk.len());
        let eyes = self.man.at;
        let tube = self.on_tube();
        // On a bad screen they move a few times a second.
        if tube && !self.tick.is_multiple_of(8) {
            return;
        }
        for _ in 0..if tube { 8 } else { 1 } {
            for (k, one) in self.folk.iter_mut().enumerate() {
                let far = one.at.distance(eyes);
                let own = k >= first_of_case;
                let slumped = matches!(one.way, Way::Slumps | Way::Bound | Way::Sits);
                let looks = self.man.place == Place::Street && !tube && !slumped && (own && far < 5.0 || wonder >= 1 && far < 9.0);
                // While nobody wonders, they nod to him as he goes by.
                let greets = wonder == 0 && !own && !slumped && far < 3.2 && self.man.place == Place::Street;
                let nods = if greets { (trig::sin((self.tick % 100) as f32 / 100.0 * std::f32::consts::TAU)).max(0.0) } else { 0.0 };
                one.nods += (nods - one.nods) * 0.12;
                // And when they do, all talk stops as he comes near.
                one.hushed = wonder >= 1 && !own && far < 9.0;
                one.steps(Place::Street, (looks || greets).then_some(eyes), self.tick);
            }
        }
        for (k, turn) in self.cameras.iter_mut().enumerate() {
            let (at, out) = CAMERAS[k];
            // They sweep the street, until they have someone to follow.
            let follows = wonder >= 2 && self.man.place == Place::Street;
            let to = if follows { (self.man.at - at.ground()).angle() } else { out + trig::sin((self.tick % 1200) as f32 / 1200.0 * std::f32::consts::TAU + k as f32) * 0.95 };
            let by = wrapped(to - *turn).clamp(-0.022, 0.022);
            *turn = if follows { wrapped(*turn + by) } else { toward(*turn, to, 0.02) };
        }
    }
}

pub fn draw(d: &mut DrawList, world: &World, mood: Mood) {
    for (k, turn) in world.cameras.iter().enumerate() {
        let (at, out) = CAMERAS[k];
        let neck = at + Vec2::from_angle(out).at_height(0.0) * HANGS;
        // The model looks to the north, and hangs its head.
        let faces = Turn3::about_z(turn + SOUTH);
        let down = faces * Turn3::about(vec3(1.0, 0.0, 0.0), 0.42);
        // Its eye is steady while it follows someone.
        let on = world.wonder() >= 2 || world.tick / 40 % 3 < 2;
        for name in ["cam_head", if on { "cam_on" } else { "cam_off" }] {
            put(d, name, neck * M, down);
        }
        if world.wonder() >= 2 {
            let eye = lens(k) + Vec2::from_angle(*turn).at_height(-0.3) * 0.5;
            d.lamp(eye * M, 3.2 * M, Color::rgb(236, 48, 34)).strength(2.2).cone(Vec2::from_angle(*turn).at_height(-0.55), 0.2, 0.5);
            // Its lamp goes along the street with him.
            let far = world.man.at.distance(eye.ground());
            if far < REACH && world.man.place == Place::Street && !world.on_tube() {
                // It would be too weak by the time it reaches him: it is hung near him, on
                // the line from the camera.
                let on = eye.ground() + Vec2::from_angle(*turn) * far;
                let from = (on - Vec2::from_angle(*turn) * 2.3).at_height(3.4);
                let way = on.at_height(0.3) - from;
                d.lamp(from * M, 7.0 * M, Color::rgb(255, 232, 214)).strength(3.6).cone(way * (1.0 / way.length()), 0.24, 0.33);
            }
        }
    }
    for one in &world.folk {
        someone(d, one, mood.anger);
    }
    if let Some(brawl) = &world.brawl {
        let build = crate::brawl::thug().build;
        // A lamp over the two of them, wherever they are.
        let middle = (world.man.at + brawl.at) * 0.5;
        d.lamp((middle + vec2(-0.4, 1.3)).at_height(2.7) * M, 5.0 * M, Color::rgb(240, 190, 120)).strength(3.4);
        crate::draw::folk(d, Who::Thug, &brawl.person.joints(&build), mood.anger);
    }
    let staged = |id: &str| world.case().is_some_and(|case| case.id == id) || matches!(world.scene, Scene::After { .. } | Scene::Fight) && world.pressed().0.id == id;
    let on_tube = |id: &str| world.on_tube() && world.run.due().is_some_and(|later| later.case == id);
    if staged("bakery") || on_tube("bakery") {
        stand(d, "fallen", north(-5.2, -6.8).at_height(0.15), 0.0);
        d.lamp(north(-5.2, -6.8).at_height(0.5) * M, 3.0 * M, Color::rgb(240, 120, 52)).strength(2.6);
    }
    if staged("gallows") {
        // Its steps come down to the south.
        stand(d, "scaffold", north(0.0, 27.5).at_height(0.0), 0.0);
        d.lamp(vec3(0.0, -25.0, 3.4) * M, 6.0 * M, Color::rgb(236, 176, 96)).strength(2.4);
    }
    if world.run.way_up(&world.tuning.rules) && world.kept.opened {
        stand(d, "hatch_open", DRAIN.at_height(0.15), std::f32::consts::PI);
        d.lamp((DRAIN + vec2(-0.2, 0.0)).at_height(1.0) * M, 3.4 * M, Color::rgb(240, 150, 72)).strength(2.6);
    }
    if matches!(world.scene, Scene::Points | Scene::Tape) {
        if world.scene == Scene::Tape {
            d.lamp(vec3(-24.0, -18.6, 3.6) * M, 8.0 * M, Color::rgb(236, 220, 180)).strength(4.0);
        }
        stand(d, "hut", HUT.at_height(0.0), 0.0);
        d.lamp((HUT + vec2(-0.3, 0.0)).at_height(1.7) * M, 5.5 * M, Color::rgb(240, 176, 92)).strength(3.2);
        stand(d, "pickers", north(0.0, 30.2).at_height(0.02), 0.0);
        d.lamp(vec3(0.1, -29.1, 0.8) * M, 5.0 * M, Color::rgb(240, 180, 100)).strength(3.0);
        stand(d, "lever", LEVER.at_height(0.15), 0.0);
        // The arm goes over as it is pulled.
        let pulled = world.tram.is_some_and(|tram| tram.pulled);
        let over = if pulled { ((world.man.time - 0.45) / 0.45).clamp(0.0, 1.0) } else { 0.0 };
        let over = if pulled && world.man.doing == crate::man::Doing::Walks { 1.0 } else { over };
        put(d, "lever_arm", (LEVER.at_height(0.7)) * M, Turn3::about(vec3(1.0, 0.0, 0.0), 0.42 - 0.84 * over));
        d.lamp((LEVER + vec2(0.3, 0.6)).at_height(2.0) * M, 3.6 * M, Color::rgb(240, 170, 90)).strength(2.2);
        if let Some(tram) = world.tram {
            let (at, faces) = tram.place();
            stand(d, "tram", at.at_height(0.0), faces);
            let ahead = Vec2::from_angle(faces);
            let front = (at + ahead * 3.1).at_height(1.3);
            d.lamp(front * M, 9.0 * M, Color::rgb(250, 214, 150)).strength(4.0).cone(ahead.at_height(-0.12), 0.25, 0.6);
        }
    }
    if world.scene == Scene::Passes(Passes::Among) {
        d.lamp(vec3(-5.2, -5.8, 1.9) * M, 4.0 * M, Color::rgb(240, 160, 84)).strength(2.0);
    }
}
