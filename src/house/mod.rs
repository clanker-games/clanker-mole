//! One house, `cargo house`: Number 9 on the street, open from Edda's room under the roof to the
//! coal cellar, the hole behind it, his den and the ladder up to the pavement, with no cut between
//! them, and one man in the cellar. It is to find out whether the eye, the floors and the fight
//! work indoors; `docs/house.md` says what was found.
//!
//! The fight in it is the fight test's own, `src/fight/`, with its moves and its numbers. What is
//! here is the ground with floors over floors, `ground.rs`, the eye in small rooms, `eye.rs`, the
//! doors, the ladder, `ladder.rs`, and the picture, `picture.rs`. `plan.rs` is written with the
//! models by `scripts/art/export.py`.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::fight::foe::Does;
use crate::fight::him::Act as Doing;
use crate::fight::site::Site;
use crate::fight::{self, AGAIN, DODGE, Fight, Phase, SWIPE};
use crate::place::M;
use crate::steps::{self, Tread};
use crate::{CANVAS_SIZE, World};

pub mod card;
pub mod eye;
pub mod ground;
pub mod ladder;
pub mod picture;
pub mod plan;

use eye::{Eye, Stand};
use ground::Room;
use plan::{EDDAS_DOOR, FRONT_DOOR};

pub const USE: Act = Act::of(House::ACTIONS, "use");

/// The house's own numbers, which `house.toml` holds. Those of the fight stay in `fight.toml`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tuning {
    pub rain: f32,
    pub music: f32,
    /// From how far off the one in the cellar sees who comes, in meters.
    pub wakes: f32,
    /// How bright the lamps of the house are, and how much light there is without them.
    pub lamps: f32,
    pub dim: f32,
    pub eye: Eyes,
    /// What the fight is changed by in here, and nothing else of it.
    pub fight: Changes,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Eyes {
    /// How much of the slope of the stairs it looks along.
    pub tips: f32,
    pub room: Stand,
    pub stairs: Stand,
    pub cellar: Stand,
    pub fight: Stand,
    pub hole: Stand,
    pub street: Stand,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Changes {
    /// How far off he keeps while he waits for his turn.
    pub ring: f32,
}

impl Default for Tuning {
    fn default() -> Self {
        match parse_tuning(include_str!("../../house.toml")) {
            Ok(tuning) => tuning,
            Err(error) => panic!("house.toml: {error}"),
        }
    }
}

impl Tuning {
    /// The fight's numbers, with what a small room needs.
    fn for_fight(&self) -> fight::Tuning {
        let mut own = fight::Tuning::default();
        own.begin.who = fight::Who::Thug;
        own.thug.ring = own.thug.ring.min(self.fight.ring);
        own.guard.ring = own.guard.ring.min(self.fight.ring);
        own
    }
}

/// What happens in a step.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event {
    /// A foot of his comes down: on stone, on earth or on boards.
    Step { at: [f32; 3], side: u8, tread: Tread, on: Under },
    Fight { is: fight::Event },
    Door { at: [f32; 3] },
    Rung,
}

/// What is under his feet, for the sound of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Under {
    Stone,
    Earth,
    Boards,
}

/// A door that swings away from whoever comes, and shuts behind him.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Door {
    /// How far it is open, 1 for all of it, into the house or the other way.
    pub open: f32,
    pub goes: f32,
    pub way: f32,
}

/// The parts that have lamps of their own, which are lit while they can be seen.
pub const PARTS: usize = 6;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct House {
    pub fight: Fight,
    pub tuning: Tuning,
    pub eye: Eye,
    /// The street door and Edda's.
    pub doors: [Door; 2],
    /// The room he is in, for how long, and the last one whose name was said.
    pub room: Room,
    pub since: f32,
    pub named: String,
    /// How far the lamps of each part are lit.
    pub lit: [f32; PARTS],
    /// How far out of doors, and how far down in the earth, the eye is, 0 to 1.
    pub out: f32,
    pub deep: f32,
}

/// Where a try begins: in Edda's room, and after he went down, at the foot of the cellar's stairs.
pub const UPSTAIRS: (Vec3, f32) = (vec3(-8.6, 6.6, 3.6), -2.35);
pub const DOWNSTAIRS: (Vec3, f32) = (vec3(-15.4, 7.5, -3.4), 0.5);
/// Where the one in the cellar stands: before the hole, which he looks into.
pub const POST: (Vec3, f32) = (vec3(-8.35, 8.5, -3.4), -1.45);

impl House {
    /// Begins again there.
    pub fn begins(&mut self, (at, faces): (Vec3, f32)) {
        (self.fight.inside.him, self.fight.inside.faces) = (at, faces);
        self.fight.again();
        self.settles();
    }

    /// Everything that follows him is where it should be, at once.
    pub fn settles(&mut self) {
        self.room = self.part();
        self.eye = Eye::new(&self.fight, &self.tuning, self.room);
        self.doors = [Door { open: 0.0, goes: 0.0, way: 1.0 }; 2];
        self.since = 0.0;
        self.fight.inside.eye = Some(self.eye.seen);
        (self.lit, self.out, self.deep) = self.looks();
    }

    /// Puts him somewhere, for the tests and the films.
    pub fn puts(&mut self, at: Vec3, faces: f32) {
        let him = &mut self.fight.him;
        him.on = at.z;
        him.man.at = at.ground();
        (him.man.faces, him.man.yaw, him.man.pitch, him.man.vel) = (faces, faces, 0.13, Vec2::ZERO);
        him.man.stands_on(at.z);
        self.settles();
    }

    fn part(&self) -> Room {
        let him = &self.fight.him;
        if matches!(him.act, Doing::Climbs { .. }) {
            return if him.man.up > 3.4 { Room::Street } else { Room::Den };
        }
        ground::floor(him.man.at, him.on).map_or(self.room, |(_, room)| room)
    }

    /// Whether he is at it with somebody.
    pub fn fights(&self) -> bool {
        !self.fight.inside.calm && self.fight.left() > 0
    }

    /// What can be seen from where the eye is: the lamps of which parts, and how much of the
    /// street's light and the earth's dark there is.
    fn looks(&self) -> ([f32; PARTS], f32, f32) {
        let eye = self.eye.seen.from;
        let shaft = (eye.x - plan::HATCH[0]).abs() < 0.7 && (eye.y - plan::HATCH[1]).abs() < 0.75 && eye.z < 0.3;
        let out = eye.x > -6.55 && eye.z > 0.1;
        let hole = eye.y < 7.0 && eye.y > 3.0 && eye.z < -0.4 && eye.x > -10.0;
        let den = eye.y <= 3.6 && eye.z < -0.4 && eye.x > -12.3;
        let cellar = eye.y >= 7.0 && eye.z < -0.35 || eye.y > 5.6 && eye.z < -1.6 && eye.x < -14.5;
        let room = eye.x > -12.3 && eye.z > 3.4 && !out;
        let hall = !out && !den && !hole && !room && !(cellar && eye.x > -14.4);
        let front = self.doors[0].open.abs() > 0.02;
        let upper = self.doors[1].open.abs() > 0.02;
        let yes = |is: bool| if is { 1.0 } else { 0.0 };
        let lit = [
            yes(out || hall && front || shaft && eye.z > -0.6),
            yes(hall || out && front || room && upper || cellar && eye.x < -11.5),
            yes(room || hall && upper && eye.z > 1.0),
            yes(cellar || hole || hall && eye.z < -0.2),
            yes(hole || den || cellar && eye.x > -13.0),
            yes(den || hole || shaft),
        ];
        (lit, yes(out), if den || hole || shaft { 1.0 } else if cellar || hall && eye.z < -0.8 { 0.6 } else { 0.0 })
    }

    fn doors_step(&mut self, events: &mut Vec<Event>) {
        for (k, [x, y, wide, z]) in [FRONT_DOOR, EDDAS_DOOR].into_iter().enumerate() {
            let middle = vec2(x, y - wide * 0.5);
            let foes = self.fight.foes.iter().filter(|foe| foe.does != Does::Out).map(|foe| (foe.at, foe.on));
            let all = std::iter::once((self.fight.him.man.at, self.fight.him.on)).chain(foes).filter(|(_, on)| (on - z).abs() < 0.6);
            let near = all.min_by(|(a, _), (b, _)| a.distance(middle).total_cmp(&b.distance(middle)));
            let far = near.map_or(9.0, |(at, _)| at.distance(middle));
            let eye = (self.eye.seen.from.ground().distance(middle) < 1.0) && (self.eye.seen.from.z - z - 1.5).abs() < 1.3;
            let door = &mut self.doors[k];
            if far < 1.5 && door.goes == 0.0 {
                door.goes = 1.0;
                if door.open < 0.05 {
                    door.way = if near.is_some_and(|(at, _)| at.x < x) { 1.0 } else { -1.0 };
                }
                events.push(Event::Door { at: [middle.x * M, middle.y * M, (z + 1.0) * M] });
            } else if far > 2.6 && !eye {
                door.goes = 0.0;
            }
            door.open += (door.goes - door.open) * if door.goes > 0.5 { 0.14 } else { 0.06 };
            if door.goes == 0.0 && door.open < 0.004 {
                door.open = 0.0;
            }
        }
    }

    /// What his foot comes down on.
    fn treads_on(&self) -> Under {
        match self.room {
            Room::Hole | Room::Den => Under::Earth,
            Room::Stairs | Room::Landing | Room::Top | Room::Edda => Under::Boards,
            _ => Under::Stone,
        }
    }
}

/// The fight's buttons, and one more.
const ACTIONS: [Action; 12] = {
    let mut all = [Action::new("use", "The ladder").key(Bind::E).pad(Bind::PadLB); 12];
    let mut k = 0;
    while k < Fight::ACTIONS.len() {
        all[k] = Fight::ACTIONS[k];
        k += 1;
    }
    all
};

impl Game for House {
    const NAME: &'static str = "mole-house";
    const TITLE: &'static str = "Mole: Number 9";
    const CANVAS_SIZE: (u32, u32) = CANVAS_SIZE;
    const WINDOW_DRAW_MAX: (u32, u32) = World::WINDOW_DRAW_MAX;
    const GPU_SCENE: bool = true;
    const LOOK: bool = true;
    const HEARING: f32 = World::HEARING;
    const MUSIC: &'static [&'static str] = World::MUSIC;
    const ASSETS: &'static [AssetFile<'static>] = World::ASSETS;
    const ACTIONS: &'static [Action] = &ACTIONS;

    type Tuning = Tuning;
    type Event = Event;
    type Frame = DrawList;

    fn new(seed: u64, tuning: Tuning) -> Self {
        let mut fight = Fight::new(seed, tuning.for_fight());
        fight.site = Site::House;
        fight.inside.wakes = tuning.wakes;
        (fight.inside.foe, fight.inside.foe_faces) = POST;
        (fight.inside.him, fight.inside.faces) = UPSTAIRS;
        fight.again();
        let eye = Eye::new(&fight, &tuning, Room::Edda);
        let door = Door { open: 0.0, goes: 0.0, way: 1.0 };
        let mut house = House { fight, tuning, eye, doors: [door; 2], room: Room::Edda, since: 0.0, named: String::new(), lit: [0.0; PARTS], out: 0.0, deep: 0.0 };
        house.settles();
        house
    }

    fn step(&mut self, input: &Input, events: &mut Vec<Event>) {
        let pressed = input.newly_pressed(&self.fight.prev);
        let over = matches!(self.fight.phase, Phase::Lost { since } if since > 0.7) && (pressed.held(SWIPE) || pressed.held(DODGE) || pressed.start);
        if self.fight.bench.is_none() && pressed.held(AGAIN) {
            (self.fight.inside.him, self.fight.inside.faces) = UPSTAIRS;
        } else if over {
            (self.fight.inside.him, self.fight.inside.faces) = DOWNSTAIRS;
        }
        let tries = self.fight.tries;
        let up = self.fight.him.man.up;
        if pressed.held(USE)
            && let Some(down) = ladder::near(self.fight.him.man.at, self.fight.him.on)
        {
            self.fight.climbs_on(down);
        }
        let mut own = Vec::new();
        self.fight.step(input, &mut own);
        if self.fight.tries != tries {
            self.settles();
        }
        let on = self.treads_on();
        events.extend(own.into_iter().map(|event| match event {
            fight::Event::Step { at, side, tread } => Event::Step { at, side, tread, on },
            is => Event::Fight { is },
        }));
        if self.fight.bench.is_some() {
            return;
        }
        if matches!(self.fight.him.act, Doing::Climbs { .. }) && (up / 0.34).floor() != (self.fight.him.man.up / 0.34).floor() {
            events.push(Event::Rung);
        }
        let room = self.part();
        self.since += DT;
        if room != self.room {
            self.room = room;
            if let Some(name) = card::name(room).filter(|name| *name != self.named) {
                (self.named, self.since) = (name.into(), 0.0);
            }
        }
        self.doors_step(events);
        let fights = self.fights() && self.fight.level(0);
        self.eye.goes(&self.fight, &self.tuning, self.room, fights);
        self.fight.inside.eye = Some(self.eye.seen);
        let (lit, out, deep) = self.looks();
        for (now, to) in self.lit.iter_mut().zip(lit) {
            *now += (to - *now) * 0.16;
            if (to - *now).abs() < 0.01 {
                *now = to;
            }
        }
        self.out += (out - self.out) * 0.08;
        self.deep += (deep - self.deep) * 0.05;
    }

    fn draw(&self, d: &mut DrawList) {
        d.clear(Color::rgb(7, 9, 8));
        picture::draw(d, self);
        card::draw(d, self);
    }

    fn sound(event: &Event) -> Option<&'static str> {
        match event {
            Event::Step { side, tread, on: Under::Boards, .. } if *tread != Tread::Scuffs => Some(if *side == 0 { "board_left" } else { "board_right" }),
            Event::Step { side, tread, on, .. } => Some(steps::sound(*side, *tread, *on == Under::Earth)),
            Event::Fight { is } => Fight::sound(is),
            Event::Door { .. } => Some("door"),
            Event::Rung => Some("ladder"),
        }
    }

    fn sound_place(event: &Event) -> Option<[f32; 3]> {
        match event {
            Event::Step { at, .. } | Event::Door { at } => Some(*at),
            Event::Fight { is } => Fight::sound_place(is),
            Event::Rung => None,
        }
    }

    fn listener(&self, seat: u32) -> Option<Listener> {
        let him = &self.fight.him;
        let _ = seat;
        Some(self.fight.camera().listener((him.man.at * M).at_height((him.on + him.man.up + 1.6) * M)))
    }

    fn voices(&self, _seat: u32, voices: &mut Voices) {
        let t = &self.tuning;
        let quiet = if self.fight.bench.is_some() { 0.4 } else { 1.0 };
        // Through a wall it is another rain, and through the earth hardly any.
        let rain = self.out + (1.0 - self.out) * (0.3 - 0.24 * self.deep) + 0.25 * (1.0 - self.out) * self.doors[0].open;
        voices.play("rain").level(t.rain.clamp(0.0, 2.0) * quiet * rain);
        voices.play("music_street").level(t.music.clamp(0.0, 2.0) * quiet * (0.35 + 0.65 * self.out)).since(self.fight.tick.into());
        voices.play("works").level(0.3 * quiet);
        voices.play("tubes").level(0.5 * quiet * self.lit[5]);
        let anger = ((self.fight.him.share(0, &self.fight.tuning) - 0.6) / 0.4).clamp(0.0, 1.0);
        voices.play("blood").level(anger * 0.8 * quiet).pitch(1.0 + 0.25 * anger);
    }

    fn set_tuning(&mut self, tuning: Tuning) {
        self.fight.inside.wakes = tuning.wakes;
        self.fight.set_tuning(tuning.for_fight());
        self.tuning = tuning;
    }

    fn check_invariants(&self) -> Result<(), String> {
        self.fight.check_invariants()?;
        let him = &self.fight.him;
        if !matches!(him.act, Doing::Climbs { .. } | Doing::Down) && ground::floor(him.man.at, him.on).is_none() {
            return Err(format!("he stands on nothing at {:?}, {}", him.man.at, him.on));
        }
        if !ground::air(self.eye.seen.from) {
            return Err(format!("the eye is in a wall at {:?}, he at {:?}", self.eye.seen.from, him.man.at));
        }
        Ok(())
    }
}
