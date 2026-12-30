//! Mole: a noir game of a man who is a mole from the waist up and a mole in the Works too.
//!
//! This is its first playable: seven nights as the Lodger, on one street, with his den
//! and one tunnel under it. `docs/plan.md` says what it is to be.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

pub mod art;
pub mod den;
pub mod draw;
pub mod folk;
pub mod man;
pub mod moves;
pub mod place;
pub mod rules;
pub mod street;

use draw::Mood;
use folk::Someone;
use man::{Doing, LADDER_HIGH, LADDER_TIME, Man, toward};
use rules::{Case, Choice, Rules};
use place::{BY_HATCH, HATCH, LADDER, M, Place, RUNGS, north};

pub const CANVAS_SIZE: (u32, u32) = (640, 360);

pub const USE: Act = Act::of(World::ACTIONS, "use");
pub const HURRY: Act = Act::of(World::ACTIONS, "hurry");

/// The numbers a person tunes while watching. `tuning.toml` is the only place the
/// values live, and says what each does.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tuning {
    pub bg_color: Color,
    pub look_speed: f32,
    pub view_angle: f32,
    pub back: f32,
    pub pace: f32,
    pub hurry: f32,
    pub hold: f32,
    pub rules: Rules,
    pub cases: Vec<Case>,
    pub brutal: Choice,
}

impl Default for Tuning {
    /// The embedded `tuning.toml`. Panics if that file is not a complete tuning,
    /// which any test that makes a world would catch.
    fn default() -> Self {
        match parse_tuning(include_str!("../tuning.toml")) {
            Ok(tuning) => tuning,
            Err(error) => panic!("tuning.toml: {error}"),
        }
    }
}

/// A fact the game emits during a step.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event {
    Step { x: f32, y: f32, wet: bool },
    Rung,
}

/// The whole state of the game.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct World {
    pub rng: Rng,
    pub tuning: Tuning,
    pub tick: u32,
    pub prev: Input,
    pub man: Man,
    pub folk: Vec<Someone>,
    /// The way each camera looks.
    pub cameras: [f32; 2],
    /// How dark the picture is on the way from one place to another, 0 to 1.
    pub dark: f32,
}

impl World {
    /// How many hours of digging the tunnel has.
    pub fn dug(&self) -> f32 {
        2.0
    }

    pub fn gauged(&self) -> bool {
        true
    }

    pub fn mood(&self) -> Mood {
        Mood::default()
    }

    pub fn camera(&self) -> Camera3 {
        // On a ladder he is seen from one place, as he comes and goes.
        if let Doing::Climbs { .. } = self.man.doing {
            let (from, at) = match self.man.place {
                Place::Street if self.man.at.y < -10.0 => (vec3(1.6, -22.6, 1.9), vec3(5.2, -25.4, 0.6)),
                Place::Street => (vec3(-2.3, -4.9, 1.9), vec3(-5.2, -1.7, 0.75)),
                Place::Den => (vec3(0.1, -2.0, 1.55), vec3(2.3, -5.0, 1.15)),
            };
            return Camera3::look(from * M, at * M).angle(self.tuning.view_angle).near(0.05 * M);
        }
        self.man.camera(&self.tuning)
    }

    fn walks(&mut self, input: &Input, events: &mut Vec<Event>) {
        let pressed = input.newly_pressed(&self.prev);
        self.man.turns_view(input, &self.tuning);
        let dug = self.dug();
        match self.man.doing {
            Doing::Climbs { down } => {
                // First he steps to it.
                let share = ((self.man.time - 0.25) / LADDER_TIME).clamp(0.0, 1.0);
                let to = if self.man.place == Place::Street { HATCH } else { RUNGS };
                self.man.at += (to - self.man.at) * 0.2;
                let was = self.man.up;
                self.man.up = match (self.man.place, down) {
                    (Place::Street, true) => -LADDER_HIGH * share,
                    (Place::Street, false) => -LADDER_HIGH * (1.0 - share),
                    (Place::Den, true) => LADDER_HIGH * (1.0 - share),
                    (Place::Den, false) => LADDER_HIGH * share,
                };
                if (was / 0.34).floor() != (self.man.up / 0.34).floor() {
                    events.push(Event::Rung);
                }
                let leaves = down == (self.man.place == Place::Street);
                self.dark = if leaves { (share * 2.0 - 1.0).max(0.0) } else { (1.0 - share * 2.0).max(0.0) };
                if share >= 1.0 {
                    match (self.man.place, down) {
                        (Place::Street, true) => {
                            self.man.put(Place::Den, RUNGS, north(0.0, 1.0).angle());
                            self.man.begins(Doing::Climbs { down });
                            self.man.up = LADDER_HIGH;
                        }
                        (Place::Den, false) => {
                            self.man.put(Place::Street, HATCH, vec2(1.0, 0.0).angle());
                            self.man.begins(Doing::Climbs { down });
                            self.man.up = -LADDER_HIGH;
                        }
                        (Place::Den, true) => {
                            self.man.at = LADDER;
                            self.man.begins(Doing::Walks);
                        }
                        (Place::Street, false) => {
                            self.man.at = BY_HATCH;
                            self.man.begins(Doing::Walks);
                        }
                    }
                }
            }
            _ => {
                self.man.walks(input, &self.tuning, dug);
                let by = |at: Vec2| self.man.at.distance(at) < 1.1;
                if pressed.held(USE) {
                    match self.man.place {
                        Place::Street if by(HATCH) || by(BY_HATCH) => {
                            self.man.faces = std::f32::consts::PI;
                            self.man.begins(Doing::Climbs { down: true });
                        }
                        Place::Den if by(LADDER) => {
                            self.man.faces = north(0.0, 1.0).angle();
                            self.man.begins(Doing::Climbs { down: false });
                        }
                        _ => {}
                    }
                }
            }
        }
        let stood = [0, 1].map(|side| self.man.person.stands_on(side));
        self.man.is_held(dug, 0.0, self.tick);
        for side in 0..2 {
            if !stood[side] && self.man.person.stands_on(side) && self.man.doing == Doing::Walks {
                events.push(Event::Step { x: self.man.at.x, y: self.man.at.y, wet: self.man.place == Place::Street });
            }
        }
        self.man.eye_follows(&self.tuning, dug);
    }
}

impl Game for World {
    const NAME: &'static str = "mole";
    const TITLE: &'static str = "Mole";
    const CANVAS_SIZE: (u32, u32) = CANVAS_SIZE;
    const WINDOW_DRAW_MAX: (u32, u32) = (1920, 1080);
    const GPU_SCENE: bool = true;
    /// The world is drawn as coarse as the canvas, and what is written over it is sharp.
    const SCENE_DRAW_MAX: Option<(u32, u32)> = Some(CANVAS_SIZE);
    const LOOK: bool = true;

    const ACTIONS: &'static [Action] = &[
        Action::new("use", "Use, talk, choose").key(Bind::E).pad(Bind::PadWest),
        Action::new("hurry", "Hurry").key(Bind::Shift).pad(Bind::PadLeftStick),
    ];

    /// Every file in `assets/`, by its path from that folder. A test fails on a
    /// file there that this list leaves out.
    const ASSETS: &'static [AssetFile<'static>] = &[
        AssetFile { name: "palette.txt", bytes: include_bytes!("../assets/palette.txt") },
        AssetFile { name: "surfaces.txt", bytes: include_bytes!("../assets/surfaces.txt") },
        AssetFile { name: "street.mesh", bytes: include_bytes!("../assets/street.mesh") },
        AssetFile { name: "den.mesh", bytes: include_bytes!("../assets/den.mesh") },
        AssetFile { name: "tunnel.mesh", bytes: include_bytes!("../assets/tunnel.mesh") },
        AssetFile { name: "props.mesh", bytes: include_bytes!("../assets/props.mesh") },
        AssetFile { name: "folk.mesh", bytes: include_bytes!("../assets/folk.mesh") },
        AssetFile { name: "lodger.mesh", bytes: include_bytes!("../assets/lodger.mesh") },
    ];

    type Tuning = Tuning;
    type Event = Event;
    type Frame = DrawList;

    fn new(seed: u64, tuning: Tuning) -> Self {
        World {
            rng: Rng::new(seed),
            tuning,
            tick: 0,
            prev: Input::NONE,
            man: Man::new(Place::Street, north(0.4, 13.5), north(0.0, -1.0).angle()),
            folk: street::regulars(),
            cameras: [std::f32::consts::PI, 0.0],
            dark: 0.0,
        }
    }

    fn step(&mut self, input: &Input, events: &mut Vec<Event>) {
        self.tick += 1;
        self.walks(input, events);
        for one in &mut self.folk {
            let near = one.at.distance(self.man.at) < 6.0;
            one.steps(Place::Street, near.then_some(self.man.at), self.tick);
        }
        for (k, turn) in self.cameras.iter_mut().enumerate() {
            let to = (self.man.at - street::CAMERAS[k].0.ground()).angle();
            *turn = toward(*turn, to, 0.03);
        }
        self.prev = input.clone();
    }

    fn draw(&self, d: &mut DrawList) {
        d.clear(self.tuning.bg_color);
        draw::world(d, self);
        if self.dark > 0.0 {
            let (w, h) = (CANVAS_SIZE.0 as f32, CANVAS_SIZE.1 as f32);
            d.rect(Rect::new(0.0, 0.0, w, h), Color::rgba(0, 0, 0, (self.dark * 255.0) as u8));
        }
    }

    fn set_tuning(&mut self, tuning: Tuning) {
        self.tuning = tuning;
    }

    fn check_invariants(&self) -> Result<(), String> {
        Ok(())
    }
}
