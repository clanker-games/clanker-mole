//! The fight test: one street, the eye behind him, two who mean him harm, and three left arms.
//! It is a game of its own beside the first playable, `cargo fight`, so nothing of that changes
//! while it is found out whether fighting is fun. `docs/fight.md` says what it is to find out.
//!
//! `him.rs` is what he does, `foe.rs` what they do and whose turn it is, `bench.rs` the card that
//! changes his arm and his bars, `picture.rs` what is drawn and `card.rs` what is written.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::man::{Man, toward, wrapped};
use crate::moves::fight::Kind;
use crate::house::ground;
use crate::place::{M, Place};
use crate::steps::{self, Tread};
use crate::{CANVAS_SIZE, World};

pub mod bench;
pub mod card;
pub mod foe;
pub mod him;
pub mod numbers;
pub mod picture;
pub mod site;
pub mod things;

use bench::Bench;
use foe::Foe;
use him::Him;
pub use numbers::{Arm, Tuning, Who};
use site::Site;
use things::{Thing, Weapon};

pub const SWIPE: Act = Act::of(Fight::ACTIONS, "swipe");
pub const BLOCK: Act = Act::of(Fight::ACTIONS, "block");
pub const ARM: Act = Act::of(Fight::ACTIONS, "arm");
pub const DODGE: Act = Act::of(Fight::ACTIONS, "dodge");
pub const UNDER: Act = Act::of(Fight::ACTIONS, "under");
pub const HURRY: Act = Act::of(Fight::ACTIONS, "hurry");
pub const BENCH: Act = Act::of(Fight::ACTIONS, "bench");
pub const AGAIN: Act = Act::of(Fight::ACTIONS, "again");
pub const ARMS: [Act; 3] = [Act::of(Fight::ACTIONS, "own"), Act::of(Fight::ACTIONS, "hook"), Act::of(Fight::ACTIONS, "metal")];

/// What happens in a step.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event {
    /// A foot of his comes down, the left one for a `side` of 0, and one of theirs.
    Step { at: [f32; 3], side: u8, tread: Tread },
    TheirStep { at: [f32; 3] },
    /// He swings, springs aside, or has no breath to.
    Swings,
    Springs,
    Gasps,
    /// His claws go in, or meet a guard.
    Claws { at: [f32; 3] },
    Rips { at: [f32; 3] },
    Guarded { at: [f32; 3] },
    /// A blow of theirs is drawn back, `red` for one no block stops, and comes.
    Winds { at: [f32; 3], red: bool },
    Comes { at: [f32; 3] },
    Hurt,
    Blocked,
    Perfect,
    Broken,
    Slips,
    Grabs,
    Throws,
    Hooks,
    Yanks,
    Draws,
    Fist { at: [f32; 3] },
    /// One meets a wall, a crate goes to pieces, and one goes down in the street.
    Slams { at: [f32; 3] },
    Crate { at: [f32; 3] },
    Falls { at: [f32; 3] },
    Drops { at: [f32; 3] },
    Sinks,
    Bursts,
    Pulls,
    Wrath,
    Moved,
    Chosen,
    Lost,
    Won,
}

/// How a try stands.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    Fights,
    Lost { since: f32 },
    Won { since: f32 },
}

/// What came of a try, for the card at its end and for the scripted players.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Score {
    pub time: f32,
    pub hurt: u32,
    pub blocked: u32,
    pub perfect: u32,
    pub slipped: u32,
    pub thrown: u32,
    pub broke: u32,
}

/// Something that flies for a moment and is only seen: dirt, sparks, splinters, blood.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Puff {
    pub kind: PuffKind,
    pub at: Vec3,
    pub way: Vec2,
    pub since: f32,
    pub seed: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PuffKind {
    Blood,
    Sparks,
    Dirt,
    Splinters,
    Ring,
}

impl PuffKind {
    fn lasts(self) -> f32 {
        match self {
            PuffKind::Blood => 0.5,
            PuffKind::Sparks | PuffKind::Ring => 0.28,
            PuffKind::Dirt => 0.75,
            PuffKind::Splinters => 1.1,
        }
    }
}

/// The whole state of the test.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Fight {
    /// Where it is: the street of the test, unless the house has it, and what the house asks.
    pub site: Site,
    pub inside: Inside,
    pub rng: Rng,
    pub tuning: Tuning,
    pub tick: u32,
    pub prev: Input,
    pub phase: Phase,
    /// What a try begins with, and the card that changes it, while it is open.
    pub set: numbers::Begin,
    pub bench: Option<Bench>,
    pub him: Him,
    pub foes: Vec<Foe>,
    pub things: Vec<Thing>,
    pub weapons: Vec<Weapon>,
    pub puffs: Vec<Puff>,
    /// The steps the picture still stands for a hit, and how hard it shakes.
    pub stop: u32,
    pub shakes: f32,
    /// Whether he has pressed anything yet. They wait for that, so a window that has only just
    /// opened costs him nothing.
    pub begun: bool,
    /// The seconds to the next blow of theirs, and who had the last.
    pub gap: f32,
    pub last: usize,
    /// The seconds since his own hand turned the view.
    pub looked: f32,
    /// The view's own turning, smoothed.
    pub drift: f32,
    pub score: Score,
    /// The tries so far, and what he has been told once.
    pub tries: u32,
    pub told: Vec<String>,
    pub tells: Option<(String, f32)>,
}

/// What the house asks of the fight. The street asks nothing of it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Inside {
    /// Where he begins, and the way he looks.
    pub him: Vec3,
    pub faces: f32,
    /// Where the one in the cellar stands, and the way he looks, until he wakes: from how far off
    /// he sees who comes.
    pub foe: Vec3,
    pub foe_faces: f32,
    pub wakes: f32,
    pub calm: bool,
    /// The eye, which the house moves itself.
    pub eye: Option<Seen>,
}

/// Where the eye is and what it looks at, in meters, and how wide it sees.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Seen {
    pub from: Vec3,
    pub at: Vec3,
    pub angle: f32,
}

/// Where he and they stand at first.
const HIM_AT: Vec2 = vec2(-0.3, -3.6);
const NORTH: f32 = -std::f32::consts::FRAC_PI_2;
const THEY_AT: [Vec2; 2] = [vec2(-1.3, -10.0), vec2(1.2, -10.6)];

impl Fight {
    /// A try from the start, with the arm and the bars that are set.
    pub fn again(&mut self) {
        let t = &self.tuning;
        if self.site == Site::House {
            let inside = &mut self.inside;
            inside.calm = true;
            self.him = Him::placed(&self.set, t, inside.him, inside.faces);
            let who = if self.set.who == Who::Both { Who::Thug } else { self.set.who };
            self.foes = vec![Foe::placed(who, inside.foe, inside.foe_faces, t)];
            self.things = things::in_cellar();
        } else {
            self.in_street();
        }
        self.weapons.clear();
        self.puffs.clear();
        (self.phase, self.stop, self.shakes, self.looked, self.drift) = (Phase::Fights, 0, 0.0, 9.0, 0.0);
        (self.gap, self.last) = (self.tuning.turns.first, 1);
        self.score = Score::default();
        self.tells = None;
        self.tries += 1;
    }

    fn in_street(&mut self) {
        let t = &self.tuning;
        self.him = Him::new(&self.set, t, HIM_AT, NORTH);
        self.foes = match self.set.who {
            Who::Both => vec![Foe::new(Who::Thug, THEY_AT[0], t), Foe::new(Who::Guard, THEY_AT[1], t)],
            one => vec![Foe::new(one, vec2(0.0, -10.0), t)],
        };
        self.things = things::crates();
    }

    /// Whether one of them is on his floor, and no stairs over or under him.
    pub fn level(&self, k: usize) -> bool {
        (self.foes[k].on - self.him.on).abs() < 1.2
    }

    /// Whether a man can stand there.
    pub fn open(&self, at: Vec2, near: f32) -> bool {
        self.site.open(at, near) && !self.held(at, near)
    }

    fn held(&self, at: Vec2, near: f32) -> bool {
        self.things.iter().any(|thing| (thing.on - near).abs() < 1.0 && thing.holds(at, 0.3))
    }

    /// Whether one can walk straight from one place to another.
    pub fn straight(&self, at: Vec2, near: f32, to: Vec2, to_near: f32) -> bool {
        self.site == Site::Street || ground::straight(at, near, to, to_near, |at, near| self.held(at, near))
    }

    /// Where to go next, straight, to get there on foot, round corners and over the stairs.
    pub fn leads(&self, at: Vec2, near: f32, to: Vec2, to_near: f32) -> Vec2 {
        if self.site == Site::Street {
            return to;
        }
        ground::leads(at, near, to, to_near, |at, near| self.held(at, near)).unwrap_or(to)
    }

    /// Where one comes to who goes `by` from `at`: along what is in the way.
    pub fn go(&self, at: Vec2, near: f32, by: Vec2) -> Vec2 {
        let ways = [by, vec2(by.x, 0.0), vec2(0.0, by.y)];
        ways.into_iter().map(|by| at + by).find(|&to| self.open(to, near)).unwrap_or(at)
    }

    /// A place `up` over the ground, for a sound.
    pub fn heard(&self, at: Vec2, near: f32, up: f32) -> [f32; 3] {
        let floor = if self.site == Site::House { near } else { 0.0 };
        [at.x * M, at.y * M, (floor + up) * M]
    }

    /// What the heights of dirt and splinters are counted from: the floor under a place, and in
    /// the street just its own.
    pub fn heights(&self, at: Vec3) -> f32 {
        if self.site == Site::House { self.site.under(at) } else { 0.0 }
    }

    /// How many of them are still up.
    pub fn left(&self) -> usize {
        self.foes.iter().filter(|foe| foe.lives()).count()
    }

    /// Everything stands still for a moment, and the picture shakes.
    pub fn jolts(&mut self, steps: f32, shake: f32) {
        self.stop = self.stop.max((steps * self.tuning.stops).round() as u32);
        self.shakes = self.shakes.max(shake * self.tuning.shake);
    }

    pub fn puffs(&mut self, kind: PuffKind, at: Vec3, way: Vec2) {
        let seed = self.tick.wrapping_mul(31).wrapping_add(self.puffs.len() as u32);
        self.puffs.push(Puff { kind, at, way, since: 0.0, seed });
    }

    /// Says a thing once, the first time it matters.
    pub fn tells_once(&mut self, id: &str, words: &str) {
        if !self.told.iter().any(|one| one == id) && self.tells.as_ref().is_none_or(|(_, left)| *left < 1.0) {
            self.told.push(id.into());
            self.tells = Some((words.into(), 4.5));
        }
    }

    /// Whether a place is in the picture.
    pub fn sees(&self, at: Vec2) -> bool {
        let camera = self.camera();
        let on = camera.project((at * M).at_height(1.1 * M), CANVAS_SIZE);
        on.is_some_and(|on| (20.0..620.0).contains(&on.x))
    }

    fn eye_steps(&mut self, input: &Input) {
        let t = &self.tuning;
        let by = vec2(f32::from(input.look.0), f32::from(input.look.1)) * t.look_speed;
        self.looked = if by.length() > 0.0004 { 0.0 } else { self.looked + DT };
        let him = &self.him.man;
        // By itself it turns to them, gently, and only when they near the edge of the picture.
        let mut helps = 0.0;
        if self.looked > t.eye.lets && self.phase == Phase::Fights && !self.inside.calm {
            let off = |foe: &Foe| wrapped((foe.at - him.at).angle() - him.yaw);
            let busy = self.foes.iter().filter(|foe| foe.lives()).filter(|foe| foe.at.distance(him.at) < 9.0 && (foe.on - self.him.on).abs() < 1.2);
            let (mut low, mut high, mut any) = (0.0_f32, 0.0_f32, false);
            for foe in busy {
                // One who draws back is looked at before the other.
                let own = off(foe);
                if foe.strikes() {
                    (low, high, any) = (own, own, true);
                    break;
                }
                (low, high) = if any { (low.min(own), high.max(own)) } else { (own, own) };
                any = true;
            }
            if any {
                // Two on two sides of him cannot both be seen: the nearer side is turned to.
                let middle = if high - low > 2.2 { if low.abs() < high.abs() { low } else { high } } else { (low + high) * 0.5 };
                // One alone is kept to the right of him, or his own back would hide him.
                let middle = if high - low < 0.5 { middle - t.eye.beside } else { middle };
                let over = middle.abs() - 0.16;
                if over > 0.0 {
                    helps = (over * 2.6).min(1.0).copysign(middle) * t.eye.helps;
                }
            }
        }
        self.drift += (helps - self.drift) * 0.1;
        if self.looked < t.eye.lets {
            self.drift *= 0.8;
        }
        let apart = match self.foes.iter().filter(|foe| foe.lives()).map(|foe| foe.at.distance(him.at)).fold(0.0, f32::max) {
            far if far < 7.0 && self.left() > 1 => 1.0,
            _ => 0.0,
        };
        let back = t.eye.back + t.eye.wider * apart;
        // Down, he is looked at from higher up.
        let down = matches!(self.phase, Phase::Lost { .. });
        let man = &mut self.him.man;
        if down {
            man.pitch += (0.42 - man.pitch) * 0.03;
        }
        man.yaw = wrapped(man.yaw + by.x + self.drift * DT);
        man.pitch = (man.pitch + by.y).clamp(-0.35, 0.75);
        if self.site == Site::House {
            return;
        }
        // Nearer at once when a wall is behind him, and back again slowly.
        let (from, way) = eye_line(man, t.eye.aside);
        let room = Place::Street.sees(from, way, back, 0.0).max(0.5);
        let man = &mut self.him.man;
        man.back = if room < man.back { man.back + (room - man.back) * 0.5 } else { man.back + (room - man.back) * 0.04 };
    }

    pub fn camera(&self) -> Camera3 {
        let shake = |every: f32| trig::sin((self.tick % 3600) as f32 * every) * self.shakes * self.shakes * 0.05;
        let jolt = vec3(shake(1.7), shake(2.3), shake(2.9));
        if let Some(eye) = self.inside.eye {
            // Less of it, or a small room's wall would be before the eye.
            return Camera3::look((eye.from + jolt * 0.5) * M, (eye.at + jolt * 1.5) * M).angle(eye.angle).near(0.05 * M);
        }
        let man = &self.him.man;
        let t = &self.tuning;
        let (shoulder, back) = eye_line(man, t.eye.aside);
        let (sin, cos) = trig::sin_cos(man.pitch);
        let over = (1.5 - man.back).max(0.0) * 0.5;
        // Under the street it stays over it, and sees the ground heave.
        let high = Place::Street.floor(man.at) + t.eye.high + over - 0.25 * (-man.up).clamp(0.0, 1.0);
        let near = shoulder.at_height(high);
        let from = near + (back * (man.back * cos)).at_height(man.back * sin + 0.12);
        let from = vec3(from.x, from.y, from.z.clamp(0.3, 4.6));
        let ahead = back * -cos;
        let at = near + vec3(ahead.x, ahead.y, -sin - over * 0.2) * 6.0;
        Camera3::look((from + jolt) * M, (at + jolt * 2.0) * M).angle(t.view_angle).near(0.05 * M)
    }

    fn sets_arm(&mut self, arm: Arm, events: &mut Vec<Event>) {
        self.set.arm = arm;
        if self.him.changes(arm) {
            events.push(Event::Chosen);
        }
    }
}

/// Where the eye's line begins, over his shoulder, and the way it goes back.
fn eye_line(man: &Man, aside: f32) -> (Vec2, Vec2) {
    let ahead = Vec2::from_angle(man.yaw);
    let to = ahead.perpendicular() * aside;
    let open = Place::Street.clear(man.at + to, 100.0);
    (if open { man.at + to } else { man.at }, ahead * -1.0)
}

/// Turned to by no more than `most` in a step.
pub fn turned(from: f32, to: f32, share: f32, most: f32) -> f32 {
    let by = wrapped(toward(from, to, share) - from);
    wrapped(from + by.clamp(-most, most))
}

impl Game for Fight {
    const NAME: &'static str = "mole-fight";
    const TITLE: &'static str = "Mole: the fight test";
    const CANVAS_SIZE: (u32, u32) = CANVAS_SIZE;
    const WINDOW_DRAW_MAX: (u32, u32) = World::WINDOW_DRAW_MAX;
    const GPU_SCENE: bool = true;
    const LOOK: bool = true;
    const HEARING: f32 = World::HEARING;
    const MUSIC: &'static [&'static str] = World::MUSIC;
    const ASSETS: &'static [AssetFile<'static>] = World::ASSETS;

    const ACTIONS: &'static [Action] = &[
        Action::new("swipe", "Claw").key(Bind::MouseLeft).pad(Bind::PadRT),
        Action::new("block", "Block").key(Bind::MouseRight).pad(Bind::PadLT),
        Action::new("arm", "The left arm").key(Bind::Q).pad(Bind::PadRB),
        Action::new("dodge", "Dodge").key(Bind::Space).pad(Bind::PadSouth),
        Action::new("under", "Go under").key(Bind::F).pad(Bind::PadEast),
        Action::new("hurry", "Run").key(Bind::Shift).pad(Bind::PadLeftStick),
        Action::new("bench", "Change arm and bars").key(Bind::Tab).pad(Bind::PadNorth),
        Action::new("again", "Again").key(Bind::R).pad(Bind::PadWest),
        Action::new("own", "His own hand").key(Bind::Digit1),
        Action::new("hook", "The hook").key(Bind::Digit2),
        Action::new("metal", "The metal hand").key(Bind::Digit3),
    ];

    type Tuning = Tuning;
    type Event = Event;
    type Frame = DrawList;

    fn new(seed: u64, tuning: Tuning) -> Self {
        let set = tuning.begin;
        let him = Him::new(&set, &tuning, HIM_AT, NORTH);
        let mut fight = Fight {
            site: Site::Street,
            inside: Inside::default(),
            rng: Rng::new(seed),
            tick: 0,
            prev: Input::NONE,
            phase: Phase::Fights,
            set,
            bench: None,
            him,
            foes: Vec::new(),
            things: Vec::new(),
            weapons: Vec::new(),
            puffs: Vec::new(),
            stop: 0,
            shakes: 0.0,
            begun: false,
            gap: 0.0,
            last: 1,
            looked: 9.0,
            drift: 0.0,
            score: Score::default(),
            tries: 0,
            told: Vec::new(),
            tells: None,
            tuning,
        };
        fight.again();
        fight
    }

    fn step(&mut self, input: &Input, events: &mut Vec<Event>) {
        self.tick = self.tick.wrapping_add(1);
        let pressed = input.newly_pressed(&self.prev);
        if self.bench.is_some() {
            self.bench_steps(input, &pressed, events);
            self.prev = *input;
            return;
        }
        let over = match self.phase {
            Phase::Lost { since } => since > 0.7,
            Phase::Won { since } => since > 1.2 && self.site == Site::Street,
            Phase::Fights => false,
        };
        if pressed.held(BENCH) {
            self.bench = Some(Bench::default());
            events.push(Event::Chosen);
        } else if pressed.held(AGAIN) || over && (pressed.held(SWIPE) || pressed.held(DODGE) || pressed.start) {
            self.again();
            events.push(Event::Chosen);
        } else {
            for (arm, act) in Arm::ALL.into_iter().zip(ARMS) {
                if pressed.held(act) {
                    self.sets_arm(arm, events);
                }
            }
            self.begun |= Input { look: (0, 0), ..*input } != Input::NONE;
            self.goes_on(input, &pressed, events);
            if !self.begun {
                (self.gap, self.score.time) = (self.tuning.turns.first, 0.0);
            }
        }
        self.prev = *input;
    }

    fn draw(&self, d: &mut DrawList) {
        d.clear(Color::rgb(7, 9, 8));
        picture::draw(d, self);
        card::draw(d, self);
    }

    fn sound(event: &Event) -> Option<&'static str> {
        Some(match event {
            Event::Step { side, tread, .. } => steps::sound(*side, *tread, false),
            Event::TheirStep { .. } => "their_step",
            Event::Swings | Event::Comes { .. } => "swing",
            Event::Springs => "springs",
            Event::Gasps => "gasp",
            Event::Claws { .. } => "claws_in",
            Event::Rips { .. } => "rips",
            Event::Guarded { .. } => "guarded",
            Event::Winds { red: false, .. } => "wind_up",
            Event::Winds { .. } => "wind_red",
            Event::Hurt => "hit",
            Event::Blocked => "block",
            Event::Perfect => "clang",
            Event::Broken => "broken",
            Event::Slips => "slips",
            Event::Grabs => "grabs",
            Event::Throws | Event::Hooks => "throws",
            Event::Yanks => "yanks",
            Event::Draws => "draws",
            Event::Fist { .. } => "fist",
            Event::Slams { .. } | Event::Falls { .. } => "slams",
            Event::Crate { .. } => "crate",
            Event::Drops { .. } => "drops",
            Event::Sinks | Event::Pulls => "dig",
            Event::Bursts => "bursts",
            Event::Wrath => "creak",
            Event::Moved => "tick",
            Event::Chosen => "press",
            Event::Lost => "dawn",
            Event::Won => "rung",
        })
    }

    fn sound_place(event: &Event) -> Option<[f32; 3]> {
        match event {
            Event::Step { at, .. }
            | Event::TheirStep { at }
            | Event::Claws { at }
            | Event::Rips { at }
            | Event::Guarded { at }
            | Event::Winds { at, .. }
            | Event::Comes { at }
            | Event::Fist { at }
            | Event::Slams { at }
            | Event::Crate { at }
            | Event::Falls { at }
            | Event::Drops { at } => Some(*at),
            _ => None,
        }
    }

    fn listener(&self, _seat: u32) -> Option<Listener> {
        Some(self.camera().listener((self.him.man.at * M).at_height(1.6 * M)))
    }

    fn voices(&self, _seat: u32, voices: &mut Voices) {
        let t = &self.tuning;
        let quiet = if self.bench.is_some() { 0.4 } else { 1.0 };
        voices.play("rain").level(t.rain.clamp(0.0, 2.0) * quiet);
        voices.play("music_street").level(t.music.clamp(0.0, 2.0) * quiet).since(self.tick.into());
        voices.play("works").level(0.3 * quiet);
        let anger = ((self.him.share(0, t) - 0.6) / 0.4).clamp(0.0, 1.0);
        voices.play("blood").level(anger * 0.8 * quiet).pitch(1.0 + 0.25 * anger);
    }

    fn set_tuning(&mut self, tuning: Tuning) {
        if tuning.begin != self.tuning.begin {
            self.set = tuning.begin;
        }
        self.tuning = tuning;
    }

    fn check_invariants(&self) -> Result<(), String> {
        let t = &self.tuning;
        for (k, bar) in self.him.bars.iter().enumerate() {
            if !(0.0..=t.bars.full).contains(bar) {
                return Err(format!("bar {k} is {bar}, and a bar goes from 0 to {}", t.bars.full));
            }
        }
        if !self.him.man.at.x.is_finite() || !self.him.man.at.y.is_finite() {
            return Err(format!("he is at {:?}", self.him.man.at));
        }
        for (k, foe) in self.foes.iter().enumerate() {
            if !(foe.at.x.is_finite() && foe.at.y.is_finite() && foe.at.length() < 80.0) {
                return Err(format!("foe {k} is at {:?}", foe.at));
            }
        }
        if let him::Act::Has { who, .. } = self.him.act
            && self.foes.get(who).is_none_or(|foe| foe.does != foe::Does::Held)
        {
            return Err(format!("he holds foe {who}, who is not held"));
        }
        Ok(())
    }
}

impl Fight {
    /// A step of the fight itself.
    fn goes_on(&mut self, input: &Input, pressed: &Input, events: &mut Vec<Event>) {
        self.eye_steps(input);
        self.shakes = (self.shakes - DT * 3.2).max(0.0);
        if let Some((_, left)) = &mut self.tells {
            *left -= DT;
            if *left <= 0.0 {
                self.tells = None;
            }
        }
        self.him_wants(pressed);
        if self.stop > 0 {
            self.stop -= 1;
            return;
        }
        match &mut self.phase {
            Phase::Fights => self.score.time += DT,
            Phase::Lost { since } | Phase::Won { since } => *since += DT,
        }
        for puff in &mut self.puffs {
            puff.since += DT;
        }
        self.puffs.retain(|puff| puff.since < puff.kind.lasts());
        self.him_steps(input, events);
        self.foes_step(events);
        self.stand_apart();
        self.him_is_held(events);
        self.foes_are_held(events);
        self.weapons_step(events);
        if self.phase == Phase::Fights && self.left() == 0 {
            self.phase = Phase::Won { since: 0.0 };
            events.push(Event::Won);
        }
    }

    /// Nobody stands in another.
    fn stand_apart(&mut self) {
        let me = self.him.man.at;
        let solid = self.him.man.up > -0.3;
        for k in 0..self.foes.len() {
            if !self.foes[k].stands() {
                continue;
            }
            let held = self.foes[k].does == foe::Does::Held;
            if solid && !held && self.level(k) {
                let off = self.foes[k].at - me;
                let least = 0.72;
                if off.length() < least {
                    let way = if off.length() > 0.01 { off.normalized() } else { Vec2::from_angle(self.him.man.faces) };
                    let by = (least - off.length()) * 0.5;
                    let heavy = matches!(self.foes[k].does, foe::Does::Stuck);
                    let (his, mine) = if heavy { (0.0, 1.0) } else { (0.7, 0.3) };
                    self.foes[k].at = self.go(self.foes[k].at, self.foes[k].on, way * (by * his));
                    self.him.man.at = self.go(self.him.man.at, self.him.on, way * (-by * mine));
                }
            }
            for j in k + 1..self.foes.len() {
                if !self.foes[j].stands() {
                    continue;
                }
                let off = self.foes[j].at - self.foes[k].at;
                if off.length() < 0.85 {
                    let way = if off.length() > 0.01 { off.normalized() } else { vec2(1.0, 0.0) };
                    let by = way * ((0.85 - off.length()) * 0.3);
                    if self.foes[j].does != foe::Does::Held {
                        self.foes[j].at = self.go(self.foes[j].at, self.foes[j].on, by);
                    }
                    if !held {
                        self.foes[k].at = self.go(self.foes[k].at, self.foes[k].on, by * -1.0);
                    }
                }
            }
        }
    }
}

/// What a blow is called in a sentence.
pub fn called(kind: Kind) -> &'static str {
    match kind {
        Kind::Swing => "the pipe",
        Kind::Overhead => "the pipe, from above",
        Kind::Barge => "his shoulder",
        Kind::Chop | Kind::Back => "the baton",
        Kind::Kick => "his boot",
    }
}
