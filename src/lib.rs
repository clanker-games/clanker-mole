//! Mole: a noir game of a man who is a mole from the waist up and a mole in the Works too.
//!
//! This is its first playable: seven nights as the Lodger, on one street, with his den
//! and one tunnel under it. `docs/plan.md` says what it is to be.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

pub mod art;
pub mod brawl;
pub mod calls;
pub mod den;
pub mod draw;
pub mod fight;
pub mod flesh;
pub mod folk;
pub mod house;
pub mod hud;
pub mod letters;
pub mod man;
pub mod menu;
pub mod moves;
pub mod night;
pub mod place;
pub mod rules;
pub mod steps;
pub mod street;
pub mod teach;
pub mod words;

use brawl::Brawl;
use draw::Mood;
use folk::Someone;
use man::{Doing, LADDER_HIGH, LADDER_TIME, Man};
use night::{Came, Card, Kept, Passes, Saying, Scene};
use place::{BY_DRAIN, BY_HATCH, DRAIN, HATCH, LADDER, M, Place, RUNGS, north};
use steps::Tread;
use teach::{Lesson, Teach};
use rules::{Bar, Case, Choice, Rules, Run, Slot, Upgrade, Vice};

pub const CANVAS_SIZE: (u32, u32) = (640, 360);

pub const USE: Act = Act::of(World::ACTIONS, "use");
pub const HURRY: Act = Act::of(World::ACTIONS, "hurry");
pub const SWIPE: Act = Act::of(World::ACTIONS, "swipe");
pub const BLOCK: Act = Act::of(World::ACTIONS, "block");
pub const SHOVE: Act = Act::of(World::ACTIONS, "shove");
pub const TEACH: Act = Act::of(World::ACTIONS, "teach");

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
    /// How loud the rain and the music are, and how much color is left at full gloom.
    pub rain: f32,
    pub music: f32,
    pub gloom_color: f32,
    pub begin: Begin,
    pub bars: Bars,
    pub costs: Costs,
    pub teach: Teach,
    pub rules: Rules,
    pub cases: Vec<Case>,
    pub brutal: Choice,
}

/// Where the bars show.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Bars {
    Always,
    Home,
}

/// How a choice says what it costs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Costs {
    Plain,
    Blurred,
    Hidden,
}

/// Where a new game begins.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Begin {
    /// With the push, as a player does.
    Push,
    /// On the first night, for a test or one who has seen the push.
    Night,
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
    /// A foot of his comes down, the left one for a `side` of 0.
    Step { side: u8, tread: Tread, earth: bool },
    Rung,
    /// Another button is chosen, one is leaned on, pressed, or is dark.
    Moved,
    Leans,
    Pressed,
    Dead,
    /// A letter of a card, a voice, the radio.
    Types,
    Speaks,
    Radio,
    /// A phone, the Works' or Edda's, and one is lifted.
    Rings { edda: bool },
    Lifts,
    /// The props take more than they can, and something is strapped on or off.
    Creaks,
    Straps,
    Crash,
    Claws,
    Dies,
    Door,
    Digs,
    Drums,
    Swings,
    Winds,
    Hits,
    Blocks,
    Dawn,
    Takes { vice: Vice },
    /// A night begins, and is saved.
    Night { night: i32 },
}

/// The whole state of the game.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct World {
    pub rng: Rng,
    pub tuning: Tuning,
    pub tick: u32,
    pub prev: Input,
    /// What stays from run to run, and that as the last save has it.
    pub kept: Kept,
    pub saved: Kept,
    pub new_save: bool,
    pub run: Run,
    pub scene: Scene,
    /// The seconds since it began.
    pub since: f32,
    /// The button he is at, how long he has held it, and whether he has let go of the last.
    pub pick: u8,
    pub held: f32,
    pub armed: bool,
    /// Whether tonight's case still waits, the place in the list of the last one, and the
    /// last button he pressed.
    pub case_on: bool,
    pub after_case: usize,
    pub last: Option<String>,
    /// He has come back from wrath, and nobody has said anything yet.
    pub back: bool,
    /// Those he made amends to have dug for him.
    pub helped: bool,
    /// What the day says of what he had, or went without.
    pub day_after: Option<String>,
    /// How near they had come when he last noticed.
    pub wondered: u8,
    /// The bars he has been told are nearly full, until they go down again.
    pub warned: Vec<Bar>,
    pub came: Vec<Came>,
    pub was_turned: Vec<Bar>,
    pub offers: Vec<Upgrade>,
    pub sayings: Vec<Saying>,
    /// What he is told of how things work, once.
    pub lessons: Vec<Lesson>,
    /// Which of the two calls he has heard, and how many are dug out at the gate.
    pub heard: [bool; 2],
    pub hauled: f32,
    /// The evening is still on, before the night's case; tonight goes to those he hurt; the
    /// hours of the great job; and where the doctor is at work.
    pub evening: bool,
    pub amends: bool,
    pub deep: f32,
    pub fits: Option<Slot>,
    pub brawl: Option<Brawl>,
    pub man: Man,
    /// The ladder he is on is the far one.
    pub far: bool,
    pub folk: Vec<Someone>,
    /// The way each camera looks.
    pub cameras: [f32; 2],
    /// How dark the picture is on the way from one place to another, 0 to 1, and how far
    /// each bar has gone on its way to where it stands.
    pub dark: f32,
    pub shown: [f32; 4],
}

/// Where he is seen from at the crate.
const CRATE_SHOT: (Vec3, Vec3) = (vec3(1.95, -3.1, 1.5), vec3(0.3, -4.1, 0.98));

impl World {
    /// How many meters the tunnel goes: one for each hour of digging, and a start.
    pub fn dug(&self) -> f32 {
        1.0 + self.run.dug.min(13.0).floor()
    }

    /// Whether the picture is a camera's.
    pub fn on_tube(&self) -> bool {
        matches!(self.scene, Scene::Missed { .. } | Scene::Tape { .. }) || self.scene == Scene::Watch && self.since > 1.9
    }

    /// How the bars change what he sees.
    pub fn mood(&self) -> Mood {
        if !self.gauged() {
            // Before the gauge there is only the picture to tell him.
            let anger = if self.scene == Scene::Claws { 1.0 } else { 0.3 };
            return Mood { anger, ..Mood::default() };
        }
        let r = &self.tuning.rules;
        let share = |k: usize, from: f32| ((self.shown[k] / r.full as f32 - from) / (1.0 - from)).clamp(0.0, 1.0);
        let turned = |on: bool, share: f32, least: f32| if on { share.max(least) } else { share.min(least) };
        Mood {
            anger: if self.run.wrath > 0 { 1.0 } else { (self.shown[0] / self.run.full as f32).min(0.99) },
            wounds: turned(self.run.crippled, share(1, 0.45), 0.75),
            fatigue: turned(self.run.exhausted, share(2, 0.55), 0.75),
            gloom: turned(self.run.despair, share(3, 0.4), 0.8),
        }
    }

    pub fn camera(&self) -> Camera3 {
        let angle = self.tuning.view_angle;
        // After a drink nothing stands quite still.
        let sways = if self.run.drunk && self.kept.opened { 1.0 } else { 0.0 };
        let wave = |every: f32| trig::sin((self.tick % 36_000) as f32 * DT / every * std::f32::consts::TAU) * sways;
        let look = |(from, at): (Vec3, Vec3)| (from + vec3(0.05 * wave(5.3), 0.0, 0.03 * wave(3.7)), at + vec3(0.07 * wave(4.1), 0.05 * wave(6.1), 0.04 * wave(2.9)));
        let look = |shot: (Vec3, Vec3)| look(shot);
        let look = |shot: (Vec3, Vec3)| { let (from, at) = look(shot); Camera3::look(from * M, at * M).angle(angle).near(0.05 * M) };
        // What he looks at stands to the left of the buttons.
        let aside = |(from, at): (Vec3, Vec3)| {
            let way = (at - from).ground();
            let by = way.perpendicular() * 0.34;
            look((from, at + by.at_height(0.0)))
        };
        // On a ladder he is seen from one place, as he comes and goes.
        if let Doing::Climbs { .. } = self.man.doing {
            return look(match self.man.place {
                Place::Street if self.man.at.y < -10.0 => (vec3(1.9, -22.4, 1.9), vec3(5.0, -25.3, 0.7)),
                Place::Street => (vec3(-2.3, -4.9, 1.9), vec3(-5.2, -1.7, 0.75)),
                Place::Den if self.far => (vec3(0.75, self.tunnel_end() - 2.6, 1.6), vec3(-0.5, self.tunnel_end(), 1.0)),
                Place::Den => (vec3(0.1, -2.0, 1.55), vec3(2.3, -5.0, 1.15)),
            });
        }
        let at = |x: f32, north: f32, up: f32| vec3(x, -north, up);
        if let Some(shot) = self.calls_shot() {
            return look(shot);
        }
        if let Some((shot, beside)) = self.flesh_shot() {
            return if beside { aside(shot) } else { look(shot) };
        }
        match self.scene {
            Scene::Calls => aside((vec3(1.2, -1.5, 1.95), vec3(-0.9, -4.6, 1.15))),
            Scene::Claws => aside((at(-0.2, 8.6, 1.8), at(-1.2, 12.0, 1.2))),
            Scene::Gauge { .. } => look((at(-1.75, 1.95, 1.8), at(-0.15, 3.15, 1.5))),
            Scene::Case => self.case().map_or_else(|| self.man.camera(&self.tuning), |case| aside(case.shot)),
            Scene::After { .. } => look(self.pressed().0.shot),
            Scene::Crate => aside(CRATE_SHOT),
            Scene::Passes(Passes::Has(_)) => look((vec3(1.5, -4.95, 1.6), vec3(0.42, -4.05, 1.42))),
            Scene::Passes(Passes::Among) => look((at(-2.9, 7.3, 1.65), at(-5.6, 5.5, 1.15))),
            Scene::Passes(Passes::Amends) => look((at(2.0, -3.0, 1.8), at(5.6, -5.0, 1.0))),
            Scene::Passes(Passes::Home) => look((at(0.35, 1.55, 1.5), at(2.3, 3.6, 0.95))),
            Scene::Fight => match &self.brawl {
                Some(brawl) => {
                    let middle = (self.man.at + brawl.at) * 0.5;
                    // At Edda's door it is seen from the other side, with the hut behind them.
                    let side = if self.kept.opened { 3.1 } else { -3.3 };
                    look((vec3(middle.x + 0.35, middle.y + side, 1.6), vec3(middle.x, middle.y, 1.0)))
                }
                None => self.man.camera(&self.tuning),
            },
            Scene::Watch if self.on_tube() => look(self.run.due().map_or(words::CASES[0].lens, |later| words::case(&later.case).lens)),
            _ => self.man.camera(&self.tuning),
        }
    }

    /// Where along the tunnel its far way up is.
    pub fn tunnel_end(&self) -> f32 {
        self.tuning.rules.way_up - 0.6
    }

    fn climbs_on(&mut self, down: bool, events: &mut Vec<Event>) {
        // First he steps to it.
        let share = ((self.man.time - 0.25) / LADDER_TIME).clamp(0.0, 1.0);
        let end = vec2(-0.72, self.tunnel_end());
        let to = match (self.man.place, self.far) {
            (Place::Street, false) => HATCH,
            (Place::Street, true) => DRAIN,
            (Place::Den, false) => RUNGS,
            (Place::Den, true) => end,
        };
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
        if share < 1.0 {
            return;
        }
        let west = std::f32::consts::PI;
        let (place, at, faces) = match (self.man.place, down) {
            (Place::Street, true) if self.far => (Place::Den, end, west),
            (Place::Street, true) => (Place::Den, RUNGS, north(0.0, 1.0).angle()),
            (Place::Den, false) if self.far => (Place::Street, DRAIN, west),
            (Place::Den, false) => (Place::Street, HATCH, 0.0),
            (Place::Den, true) => {
                self.man.at = if self.far { vec2(-0.2, self.tunnel_end()) } else { LADDER };
                return self.man.begins(Doing::Walks);
            }
            (Place::Street, false) => {
                self.man.at = if self.far { BY_DRAIN } else { BY_HATCH };
                self.man.yaw = if self.far { north(-0.2, -1.0).angle() } else { north(0.35, 1.0).angle() };
                return self.man.begins(Doing::Walks);
            }
        };
        self.man.put(place, at, faces);
        self.man.begins(Doing::Climbs { down });
        self.man.up = if down { LADDER_HIGH } else { -LADDER_HIGH };
    }
}

impl Game for World {
    const NAME: &'static str = "mole";
    const TITLE: &'static str = "Mole";
    const MENU: MenuLook = menu::LOOK;
    const CANVAS_SIZE: (u32, u32) = CANVAS_SIZE;
    const WINDOW_DRAW_MAX: (u32, u32) = (1920, 1080);
    const GPU_SCENE: bool = true;
    /// The world has a pixel for each of the window's, by the owner's word. A size here, as
    /// `Some((1280, 720))`, draws it no larger than that, in squares.
    const SCENE_DRAW_MAX: Option<(u32, u32)> = None;
    const LOOK: bool = true;
    const SLOTS: u32 = 3;
    const HEARING: f32 = 26.0 * M;
    const MUSIC: &'static [&'static str] = &["music_street"];

    const ACTIONS: &'static [Action] = &[
        Action::new("use", "Use, talk, choose").key(Bind::E).pad(Bind::PadWest),
        Action::new("hurry", "Hurry").key(Bind::Shift).pad(Bind::PadLeftStick),
        Action::new("swipe", "Swipe").key(Bind::MouseLeft).pad(Bind::PadRT),
        Action::new("block", "Block").key(Bind::MouseRight).pad(Bind::PadLT),
        Action::new("shove", "Shove").key(Bind::Q).pad(Bind::PadRB),
        Action::new("teach", "Explain it all again").menu(),
    ];

    /// Every file in `assets/`, by its path from that folder. A test fails on a
    /// file there that this list leaves out.
    const ASSETS: &'static [AssetFile<'static>] = &[
        AssetFile { name: "palette.txt", bytes: include_bytes!("../assets/palette.txt") },
        AssetFile { name: "surfaces.txt", bytes: include_bytes!("../assets/surfaces.txt") },
        AssetFile { name: "sounds.toml", bytes: include_bytes!("../assets/sounds.toml") },
        AssetFile { name: "music_street.wav", bytes: include_bytes!("../assets/music_street.wav") },
        AssetFile { name: "street.mesh", bytes: include_bytes!("../assets/street.mesh") },
        AssetFile { name: "den.mesh", bytes: include_bytes!("../assets/den.mesh") },
        AssetFile { name: "house.mesh", bytes: include_bytes!("../assets/house.mesh") },
        AssetFile { name: "tunnel.mesh", bytes: include_bytes!("../assets/tunnel.mesh") },
        AssetFile { name: "props.mesh", bytes: include_bytes!("../assets/props.mesh") },
        AssetFile { name: "folk.mesh", bytes: include_bytes!("../assets/folk.mesh") },
        AssetFile { name: "lodger.mesh", bytes: include_bytes!("../assets/lodger.mesh") },
    ];

    type Tuning = Tuning;
    type Event = Event;
    type Frame = DrawList;

    fn new(seed: u64, tuning: Tuning) -> Self {
        let run = Run::new(&tuning.rules, &[]);
        let begin = tuning.begin;
        let mut world = World {
            rng: Rng::new(seed),
            tuning,
            tick: 0,
            prev: Input::NONE,
            kept: Kept::default(),
            saved: Kept::default(),
            new_save: false,
            run,
            scene: Scene::Free,
            since: 0.0,
            pick: 0,
            held: 0.0,
            armed: false,
            case_on: false,
            after_case: 0,
            last: None,
            back: false,
            helped: false,
            day_after: None,
            wondered: 0,
            warned: Vec::new(),
            came: Vec::new(),
            was_turned: Vec::new(),
            offers: Vec::new(),
            sayings: Vec::new(),
            lessons: Vec::new(),
            heard: [false; 2],
            hauled: 0.0,
            evening: false,
            amends: false,
            deep: 0.0,
            fits: None,
            brawl: None,
            man: Man::new(Place::Den, north(-0.4, 3.0), north(0.0, 1.0).angle()),
            far: false,
            folk: street::regulars(),
            cameras: [std::f32::consts::PI, 0.0],
            dark: 1.0,
            shown: [0.0; 4],
        };
        match begin {
            Begin::Push => world.begins(),
            Begin::Night => world.begins_at_night(),
        }
        world
    }

    fn step(&mut self, input: &Input, events: &mut Vec<Event>) {
        self.tick = self.tick.wrapping_add(1);
        if let Doing::Climbs { down } = self.man.doing {
            self.since += DT;
            self.climbs_on(down, events);
        } else {
            self.scene_steps(input, events);
        }
        self.teaches(&input.newly_pressed(&self.prev));
        self.man_steps(events);
        if self.man.place == Place::Street || self.on_tube() || self.scene == Scene::Caught {
            self.street_steps();
        }
        if std::mem::take(&mut self.new_save) {
            events.push(Event::Night { night: self.run.night });
        }
        self.prev = *input;
    }

    fn draw(&self, d: &mut DrawList) {
        d.clear(self.tuning.bg_color);
        if !matches!(self.scene, Scene::Card(_)) {
            draw::world(d, self);
        }
        hud::draw(d, self);
    }

    fn draw_menu(&self, _seat: u32, menu: &MenuView, d: &mut DrawList) {
        menu::draw(self, menu, d);
    }

    fn sound(event: &Event) -> Option<&'static str> {
        Some(match event {
            Event::Step { side, tread, earth } => steps::sound(*side, *tread, *earth),
            Event::Rung => "rung",
            Event::Moved => "tick",
            Event::Leans => "lean",
            Event::Pressed => "press",
            Event::Dead => "dead",
            Event::Types => "key",
            Event::Speaks => "voice",
            Event::Radio => "radio",
            Event::Rings { edda: false } => "phone",
            Event::Rings { edda: true } => "wire",
            Event::Lifts => "lifts",
            Event::Creaks => "creak",
            Event::Straps => "straps",
            Event::Crash => "crash",
            Event::Claws => "claws",
            Event::Dies => "tube_dies",
            Event::Door => "door",
            Event::Digs => "dig",
            Event::Drums => "steps_out",
            Event::Swings => "swing",
            Event::Winds => "wind_up",
            Event::Hits => "hit",
            Event::Blocks => "block",
            Event::Dawn => "dawn",
            Event::Takes { vice: Vice::Smoke } => "match",
            Event::Takes { vice: Vice::Drink } => "pour",
            Event::Takes { vice: Vice::Coffee } => "mug",
            Event::Takes { vice: Vice::Worms } => "worms",
            Event::Night { .. } => return None,
        })
    }

    fn voices(&self, _seat: u32, voices: &mut Voices) {
        // Every voice is named on every frame, at no level where it is not heard, so none
        // takes another's place.
        let card = matches!(self.scene, Scene::Card(_));
        let street = self.man.place == Place::Street && !card;
        let light = 1.0 - self.dark * 0.8;
        let mood = self.mood();
        let quiet = if card { 0.35 } else { 1.0 };
        let tuning = &self.tuning;
        voices.play("rain").level(tuning.rain.clamp(0.0, 2.0) * if street { light } else if card { 0.3 } else { 0.25 });
        // Only out in the street, and it goes on where it would be when he comes up again.
        voices.play("music_street").level(if street { tuning.music.clamp(0.0, 2.0) * (1.0 - self.dark) } else { 0.0 }).since(self.tick.into());
        voices.play("tubes").level(if street || card { 0.0 } else { 0.5 * light });
        // The Works is louder the nearer its gate, and as he gives up.
        let near = if street { ((-self.man.at.y - 4.0) / 24.0).clamp(0.0, 1.0) } else { 0.2 };
        // Talk in the street, until they stop as he comes near.
        let talks = self.folk.iter().filter(|one| matches!(one.way, folk::Way::Talks) && !one.hushed);
        let talk = talks.map(|one| one.at.distance(self.man.at)).fold(99.0, f32::min);
        voices.play("talk").level(if street && !self.on_tube() { (1.0 - talk / 14.0).clamp(0.0, 1.0) * light } else { 0.0 });
        let turns = street && self.wonder() >= 2 && self.man.vel.length() > 0.1;
        voices.play("servo").level(if turns { 0.8 } else { 0.0 });
        voices.play("works").level((0.25 + 0.45 * near + 0.4 * mood.gloom) * quiet);
        let anger = if card { 0.0 } else { ((mood.anger - 0.6) / 0.4).clamp(0.0, 1.0) };
        voices.play("blood").level(anger * 0.9).pitch(1.0 + 0.25 * anger);
        voices.play("static").level(if self.on_tube() { 0.7 } else { 0.0 });
    }

    fn saves(event: &Event) -> bool {
        matches!(event, Event::Night { .. })
    }

    fn save(&self) -> Option<Save> {
        Some(Save::of(&self.saved))
    }

    fn load(seed: u64, tuning: Tuning, save: &Save) -> Result<Self, String> {
        let kept: Kept = save.read()?;
        let mut world = World::new(seed, Tuning { begin: Begin::Night, ..tuning.clone() });
        world.tuning = tuning;
        world.kept = kept.clone();
        world.saved = kept;
        if let Some(run) = &world.kept.run {
            world.run = run.clone();
        }
        world.shown = world.bars();
        world.wakes();
        world.new_save = false;
        Ok(world)
    }

    fn summary(&self) -> Option<String> {
        let run = self.saved.run.as_ref()?;
        Some(format!("Man {}, night {}", self.saved.falls + 1, run.night + 1))
    }

    fn listener(&self, _seat: u32) -> Option<Listener> {
        Some(self.camera().listener((self.man.at * M).at_height(1.6 * M)))
    }

    /// The launcher's time played (A226 of the engine) leaves out the cards that say what came
    /// of a night or a run and wait for a press. The other cards tell the story, and are play.
    fn in_play(&self, _seat: u32) -> bool {
        !matches!(self.scene, Scene::Card(Card::Dawn | Card::End { .. } | Card::Next))
    }

    fn set_tuning(&mut self, tuning: Tuning) {
        self.tuning = tuning;
    }

    fn check_invariants(&self) -> Result<(), String> {
        let run = &self.run;
        let r = &self.tuning.rules;
        for bar in Bar::ALL {
            let at = run.bar(bar);
            if !(0..=r.full).contains(&at) {
                return Err(format!("{bar:?} is {at}, and a bar goes from 0 to {}", r.full));
            }
        }
        if run.hours < 0 {
            return Err(format!("the night has {} hours left", run.hours));
        }
        if let Some(board) = self.board()
            && usize::from(self.pick) >= board.buttons.len()
        {
            return Err(format!("he is at button {} of {}", self.pick, board.buttons.len()));
        }
        Ok(())
    }
}
