//! The push that begins it: two phones ring at once, and he has time for one. Then the
//! screens show him the other, and that both calls were a test.

use engine::prelude::*;

use crate::brawl::Brawl;
use crate::folk::{Someone, Way, Who};
use crate::man::Doing;
use crate::night::{CRATE, Card, Scene};
use crate::place::{M, Place, north};
use crate::{Event, USE, World, street, words};

/// The two phones, the Works' and Edda's: where each hangs, and where he stands at it.
pub const PHONES: [Vec3; 2] = [vec3(1.98, -5.9, 1.45), vec3(-3.36, -4.0, 1.42)];
pub const AT_PHONES: [Vec2; 2] = [north(1.85, 4.5), north(-2.68, 3.1)];
const SPEAKS: [f32; 2] = [2.1, 0.2];
/// The dig at the gate, and where he digs it out.
pub const DIG: Vec2 = north(-2.6, 29.4);
const AT_DIG: Vec2 = north(-2.6, 27.35);
/// Edda's hut, at the other end of the street.
pub const HUT: Vec2 = north(1.2, -9.7);
const BY_HUT: Vec2 = north(0.1, -6.0);

const NORTH: f32 = -std::f32::consts::FRAC_PI_2;
const SOUTH: f32 = std::f32::consts::FRAC_PI_2;
const WEST: f32 = std::f32::consts::PI;

/// The seconds that a picture of the screens stays, and from when its second line shows.
const PAGE: f32 = 8.4;
pub const TURNS: f32 = 4.0;

impl World {
    /// Which call he took, as a place in the words.
    pub fn went(&self) -> usize {
        usize::from(self.kept.went.unwrap_or(0))
    }

    /// Those who are about in the street, with those who are there because of that call.
    pub fn about(&self) -> Vec<Someone> {
        let mut all = street::regulars();
        if self.kept.went == Some(0) {
            all.extend([
                street::stands(Who::Docker, north(-5.3, 12.4), 0.5, Way::Waits),
                street::stands(Who::Docker, north(-4.6, 13.2), -0.6, Way::Waits),
                street::stands(Who::Docker, north(-5.5, 13.8), 0.1, Way::Waits),
            ]);
        }
        all
    }

    pub fn begins_phones(&mut self) {
        self.man.put(Place::Den, north(-0.5, 2.5), NORTH);
        self.heard = [false; 2];
        self.hauled = 0.0;
        self.kept.went = None;
        self.sayings.clear();
        self.folk = street::regulars();
        self.enters(Scene::Phones);
    }

    /// Whether a phone rings now: until it is lifted, and both again while he chooses.
    pub fn rings(&self, line: usize) -> bool {
        match self.scene {
            Scene::Phones => !self.heard[line],
            Scene::Call { line: on } => line != usize::from(on) && !self.heard[line],
            Scene::Calls => true,
            _ => false,
        }
    }

    /// The phone he stands at, if it still rings.
    pub fn at_phone(&self) -> Option<usize> {
        (0..2).filter(|&line| self.scene == Scene::Phones && self.rings(line)).find(|&line| self.man.at.distance(AT_PHONES[line]) < 0.95)
    }

    /// He listens to what is said, and a press goes on to the next line. True once all is.
    fn hears(&mut self, on: bool) -> bool {
        if on && self.sayings.first().is_some_and(|line| line.time > 0.35) {
            self.sayings.remove(0);
        }
        self.sayings.is_empty()
    }

    pub fn calls_steps(&mut self, input: &Input, pressed: &Input, events: &mut Vec<Event>) {
        let on = pressed.held(USE) || pressed.a || pressed.start;
        // One rings between the rings of the other.
        for line in 0..2 {
            if self.rings(line) && self.tick % 150 == 75 * line as u32 {
                events.push(Event::Rings { edda: line == 1 });
            }
        }
        match self.scene {
            Scene::Phones => {
                self.man.turns_view(input, &self.tuning);
                self.man.walks(input, &self.tuning, self.dug());
                self.man.gives_way(CRATE, self.dug());
                if on && let Some(line) = self.at_phone() {
                    let (who, says) = words::CALLS[line];
                    for text in says {
                        self.says(who, text);
                    }
                    events.push(Event::Lifts);
                    self.man.begins(Doing::Listens);
                    self.enters(Scene::Call { line: line as u8 });
                }
            }
            Scene::Call { line } => {
                let line = usize::from(line);
                self.man.at += (AT_PHONES[line] - self.man.at) * 0.12;
                self.man.turns(SPEAKS[line]);
                if self.hears(on) {
                    self.heard[line] = true;
                    self.man.begins(Doing::Walks);
                    self.enters(if self.heard == [true; 2] { Scene::Calls } else { Scene::Phones });
                }
            }
            Scene::Calls => {
                self.man.turns(NORTH);
                if let Some(which) = self.board_steps(input, pressed, events) {
                    self.kept.went = Some(which as u8);
                    if which == 0 { self.goes_to_gate() } else { self.goes_to_edda(events) }
                }
            }
            Scene::Rocks => self.rocks_step(input, on, events),
            Scene::Hut => {
                if self.hears(on) && self.since > 1.0 {
                    self.goes_home();
                }
            }
            Scene::Missed { page } => {
                if self.since > PAGE || on && self.since > 1.0 {
                    if page == 0 { self.sees_missed(1) } else { self.sees_tape(0) }
                }
            }
            Scene::Tape { page } => {
                if page == 0 && self.since >= TURNS && self.since - DT < TURNS {
                    self.folk.retain(|one| one.who != Who::Docker);
                    events.push(Event::Crash);
                }
                if self.since > PAGE || on && self.since > if page == 0 { TURNS + 0.8 } else { 1.0 } {
                    if page == 0 { self.sees_tape(1) } else { self.is_caught() }
                }
            }
            Scene::Caught => {
                let heard = self.hears(on);
                if heard && self.since > 1.6 {
                    self.man.begins(Doing::Walks);
                    self.man.sat = 0.0;
                    self.begins_claws();
                }
            }
            _ => {}
        }
    }

    fn goes_to_gate(&mut self) {
        self.man.put(Place::Street, AT_DIG, NORTH);
        self.folk = vec![street::stands(Who::Foreman, north(0.25, 28.5), WEST - 0.55, Way::Talks)];
        self.enters(Scene::Rocks);
    }

    /// He holds the button to dig, and each of the three comes out in his turn.
    fn rocks_step(&mut self, input: &Input, on: bool, events: &mut Vec<Event>) {
        let out = self.hauled as usize;
        if out < 3 {
            let digs = (input.held(USE) || input.a) && self.since > 0.5;
            if digs != (self.man.doing == Doing::Digs) {
                self.man.begins(if digs { Doing::Digs } else { Doing::Walks });
            }
            self.man.at += (AT_DIG - self.man.at) * 0.1;
            self.man.turns(NORTH);
            if digs {
                self.hauled = (self.hauled + DT / 2.6).min(3.0);
                if self.man.body().goes_in(self.man.time, DT).is_some() {
                    events.push(Event::Digs);
                }
            }
            if self.hauled as usize > out {
                let spots = [(north(-4.6, 26.9), 0.2, Way::Slumps), (north(-5.3, 27.9), 0.5, Way::Slumps), (north(-4.0, 26.0), -0.5, Way::Waits)];
                let (at, faces, way) = spots[out];
                self.folk.push(street::stands(Who::Docker, at, faces, way));
                events.push(Event::Hits);
                if out == 2 {
                    self.man.begins(Doing::Walks);
                    self.says("Foreman", words::COUNTED);
                    self.since = 0.0;
                }
            }
        } else if self.hears(on) && self.since > 1.0 {
            self.goes_home();
        }
    }

    fn goes_to_edda(&mut self, events: &mut Vec<Event>) {
        self.man.put(Place::Street, BY_HUT, 0.0);
        self.man.begins(Doing::Guards);
        self.brawl = Some(Brawl::new(BY_HUT, 0.0, false, false));
        self.folk = vec![street::stands(Who::Edda, HUT + vec2(-0.2, -0.45), NORTH, Way::Waits)];
        events.push(Event::Drums);
        self.enters(Scene::Fight);
    }

    /// The man with the lamp is down, by him or by the stool.
    pub fn edda_is_safe(&mut self, won: bool) {
        self.brawl = None;
        self.man.stands_up(BY_HUT + vec2(0.2, 0.7), SOUTH - 0.5);
        self.folk = vec![street::stands(Who::Edda, HUT + vec2(-0.35, -2.1), NORTH - 0.55, Way::Talks)];
        if !won {
            self.says("", words::STOOL);
        }
        for text in words::WORTH {
            self.says("Edda", text);
        }
        self.enters(Scene::Hut);
    }

    fn goes_home(&mut self) {
        self.man.begins(Doing::Walks);
        self.enters(Scene::Card(Card::Home));
    }

    /// The screens, on the call that he did not take.
    pub fn sees_missed(&mut self, page: u8) {
        self.man.put(Place::Den, crate::den::CHAIR, NORTH);
        let at = HUT + vec2(-0.2, -1.35);
        self.folk = match (self.went(), page) {
            (0, 0) => {
                let mut guards = [street::stands(Who::Guard, HUT + vec2(-3.6, -2.6), 0.4, Way::Plain), street::stands(Who::Guard, HUT + vec2(-3.9, -1.5), 0.2, Way::Plain)];
                guards[0].to = Some(HUT + vec2(-1.1, -1.9));
                guards[1].to = Some(HUT + vec2(-1.3, -0.9));
                let [one, two] = guards;
                vec![street::stands(Who::Edda, at + vec2(0.3, 0.5), WEST - 0.4, Way::Waits), one, two]
            }
            (0, _) => vec![
                street::stands(Who::Edda, at, (MISSED_FROM.ground() - at).angle(), Way::Bound),
                street::stands(Who::Guard, at + vec2(-0.75, 0.25), -0.4, Way::Plain),
                street::stands(Who::Guard, at + vec2(0.8, 0.3), WEST + 0.4, Way::Plain),
            ],
            _ => Vec::new(),
        };
        self.enters(Scene::Missed { page });
    }

    /// And how both began.
    fn sees_tape(&mut self, page: u8) {
        self.folk = if page == 0 {
            vec![
                street::stands(Who::Foreman, north(-2.2, 26.85), 0.5, Way::Smokes),
                street::stands(Who::Guard, north(0.25, 27.9), WEST, Way::Plain),
                street::stands(Who::Docker, north(-3.1, 28.9), NORTH, Way::Works),
                street::stands(Who::Docker, north(-2.3, 29.2), NORTH + 0.4, Way::Works),
                street::stands(Who::Docker, north(-2.7, 29.9), NORTH - 0.3, Way::Works),
            ]
        } else {
            vec![
                street::stands(Who::Edda, HUT + vec2(0.05, -0.45), NORTH, Way::Sits),
                street::stands(Who::Guard, HUT + vec2(-0.7, -0.75), 0.35, Way::Talks),
                street::stands(Who::Guard, HUT + vec2(1.5, -1.7), WEST + 0.8, Way::Waits),
            ]
        };
        self.enters(Scene::Tape { page });
    }

    fn is_caught(&mut self) {
        self.man.put(Place::Den, crate::den::CHAIR + vec2(0.0, 0.4), NORTH);
        self.man.begins(Doing::Sits { up: false });
        self.man.sat = 1.0;
        self.folk = vec![street::stands(Who::Foreman, north(1.35, 3.5), WEST + 0.45, Way::Waits)];
        self.says("Foreman", words::CAUGHT);
        self.enters(Scene::Caught);
    }

    /// Where these scenes are seen from, and what they look at.
    pub fn calls_shot(&self) -> Option<(Vec3, Vec3)> {
        let hut = HUT.at_height(1.0);
        let dig = DIG.at_height(1.0);
        Some(match self.scene {
            Scene::Call { line: 0 } => (vec3(0.35, -3.7, 1.75), vec3(1.95, -5.3, 1.35)),
            Scene::Call { .. } => (vec3(-1.35, -2.2, 1.75), vec3(-2.95, -3.9, 1.3)),
            Scene::Rocks => (dig + vec3(3.2, 5.2, 1.3), dig + vec3(0.1, 0.8, 0.0)),
            Scene::Hut => (vec3(-2.6, 4.9, 1.7), vec3(0.7, 7.5, 1.1)),
            Scene::Missed { page: 1 } if self.went() == 0 => (MISSED_FROM, hut + vec3(-0.2, -1.3, 0.35)),
            Scene::Missed { .. } if self.went() == 0 => (vec3(-3.6, 4.4, 3.7), hut + vec3(-0.8, -1.2, -0.2)),
            Scene::Missed { .. } => (dig + vec3(3.4, 4.3, 2.6), dig + vec3(0.2, 0.0, -0.3)),
            Scene::Tape { page: 0 } => {
                // It shakes the camera.
                let since = self.since - TURNS;
                let shake = if (0.0..0.7).contains(&since) { trig::sin(since * 70.0) * 0.09 * (0.7 - since) } else { 0.0 };
                (dig + vec3(3.4, 4.6, 2.6), dig + vec3(0.5, 0.0, 0.1 + shake))
            }
            Scene::Tape { .. } => (vec3(-1.4, 5.6, 2.7), hut + vec3(-0.1, -0.5, 0.1)),
            Scene::Caught => (vec3(-2.35, -2.5, 1.65), vec3(0.45, -4.0, 1.15)),
            _ => return None,
        })
    }

    /// The caption of a picture on the screens.
    pub fn caption(&self) -> Option<&'static str> {
        let second = usize::from(self.since > TURNS);
        match self.scene {
            Scene::Missed { page } => Some(words::MISSED[self.went()][usize::from(page)]),
            Scene::Tape { page } => Some(words::TAPE[usize::from(page)][second]),
            _ => None,
        }
    }
}

/// The camera that Edda looks up into.
const MISSED_FROM: Vec3 = vec3(-0.9, 5.9, 3.0);

/// What the opening puts in the street, and what it leaves there afterwards.
pub fn draw(d: &mut DrawList, world: &World) {
    use crate::draw::stand;
    let warm = Color::rgb(240, 176, 92);
    let opening = !world.kept.opened;
    // The hut, with a lamp in it as long as Edda is there. Its open side is to the north.
    stand(d, "hut", HUT.at_height(0.0), SOUTH);
    let gone = matches!(world.scene, Scene::Missed { page: 1 } if world.went() == 0) || !opening;
    if !opening {
        // Its lamp is out.
        d.block(HUT.at_height(2.1) * M, vec3(0.3, 0.3, 0.26) * M, Color::rgb(22, 20, 18));
    }
    if !gone {
        d.lamp((HUT + vec2(0.0, -0.3)).at_height(1.75) * M, 6.0 * M, warm).strength(3.2);
    } else if opening {
        d.lamp((HUT + vec2(-0.9, -2.3)).at_height(1.9) * M, 4.5 * M, warm).strength(3.0);
    }
    if opening && !matches!(world.scene, Scene::Claws) {
        let stands = matches!(world.scene, Scene::Tape { page: 0 } if world.since < TURNS);
        stand(d, if stands { "propped" } else { "rockfall" }, DIG.at_height(0.0), 0.0);
        d.lamp((DIG + vec2(1.6, 2.6)).at_height(2.6) * M, 7.0 * M, warm).strength(3.0);
        // Three lamps under it: as he digs them out they come with him, and else they go out.
        for (k, (x, y, z)) in [(-0.3, 1.75, 0.3), (0.3, 1.5, 0.3), (1.2, 1.2, 0.5)].into_iter().enumerate() {
            let burns = match world.scene {
                Scene::Rocks => world.hauled < (k + 1) as f32,
                Scene::Missed { page: 1 } => world.since < 1.6 + 1.7 * k as f32,
                Scene::Missed { .. } => true,
                _ => false,
            };
            if burns {
                let at = (DIG + vec2(x, y)).at_height(z);
                d.block(at * M, vec3(0.1, 0.1, 0.14) * M, Color::rgb(255, 214, 140));
                d.lamp((at + vec3(0.0, 0.25, 0.1)) * M, 2.2 * M, warm).strength(3.4);
            }
        }
    }
    if matches!(world.scene, Scene::Tape { page: 1 }) {
        // The receiver, at Edda's ear.
        d.block((HUT + vec2(-0.16, -0.5)).at_height(1.22) * M, vec3(0.06, 0.06, 0.2) * M, Color::rgb(30, 30, 30));
    }
    if world.kept.went == Some(1) && !opening {
        wanted(d);
    }
}

/// Edda's face on the walls, and three names in chalk by the gate.
fn wanted(d: &mut DrawList) {
    for (x, y, up) in [(-6.38, 0.6, 1.75), (6.38, -2.9, 1.8), (-6.38, -11.6, 1.8), (6.38, -13.4, 1.75), (-6.38, 4.0, 1.8)] {
        let out = if x < 0.0 { 1.0 } else { -1.0 };
        let mut part = |off: f32, along: f32, z: f32, wide: f32, high: f32, color: Color| {
            d.block(vec3(x + out * off, y + along, up + z) * M, vec3(0.012, wide, high) * M, color).no_shadow();
        };
        part(0.02, 0.0, 0.0, 0.52, 0.72, Color::rgb(168, 158, 130));
        part(0.03, 0.0, 0.0, 0.2, 0.26, Color::rgb(112, 92, 74));
        part(0.035, 0.0, 0.15, 0.26, 0.09, Color::rgb(36, 34, 32));
        part(0.036, -0.045, 0.03, 0.03, 0.025, Color::rgb(26, 24, 22));
        part(0.036, 0.045, 0.03, 0.03, 0.025, Color::rgb(26, 24, 22));
        part(0.036, 0.0, -0.17, 0.3, 0.09, Color::rgb(58, 54, 48));
        part(0.03, 0.0, -0.29, 0.4, 0.05, Color::rgb(150, 40, 32));
    }
    let board = vec3(-4.2, -33.3, 1.5);
    d.block(board * M, vec3(1.7, 0.05, 1.1) * M, Color::rgb(24, 26, 25));
    for line in 0..3 {
        let mut x = -0.68;
        for k in 0..11 {
            let own = crate::draw::hash(line * 40 + k);
            let wide = 0.05 + 0.05 * own;
            if k % 6 != 5 {
                let up = 0.3 - line as f32 * 0.3 + 0.03 * crate::draw::hash(line * 40 + k + 20);
                d.block((board + vec3(x, 0.035, up)) * M, vec3(wide, 0.01, 0.09 + 0.07 * own) * M, Color::rgb(206, 204, 190)).no_shadow();
            }
            x += wide + 0.045;
        }
    }
    d.lamp((board + vec3(0.0, 1.4, 0.7)) * M, 3.2 * M, Color::rgb(236, 180, 110)).strength(1.8);
}

/// The two phones on the walls of his den: each shakes and blinks as it rings.
pub fn phones(d: &mut DrawList, world: &World) {
    for (line, at) in PHONES.into_iter().enumerate() {
        let beat = (world.tick + 150 - 75 * line as u32) % 150;
        let rings = world.rings(line) && beat < 62;
        let shakes = if rings { trig::sin(world.tick as f32 * 1.9) * 0.012 } else { 0.0 };
        let lifted = world.scene == Scene::Call { line: line as u8 };
        // Each is given as it hangs on the north wall; Edda's hangs on the west one.
        let part = |d: &mut DrawList, x: f32, out: f32, up: f32, size: Vec3, color: Color| {
            let (off, size) = if line == 0 { (vec3(x, out, up), size) } else { (vec3(out, -x, up), vec3(size.y, size.x, size.z)) };
            d.block((at + off + vec3(shakes, 0.0, shakes)) * M, size * M, color);
        };
        let (body, bell) = if line == 0 { (Color::rgb(38, 40, 40), Color::rgb(150, 128, 76)) } else { (Color::rgb(112, 84, 54), Color::rgb(126, 132, 128)) };
        part(d, 0.0, 0.06, 0.0, vec3(0.26, 0.12, 0.36), body);
        for side in [-0.07, 0.07] {
            part(d, side, 0.09, 0.25, vec3(0.1, 0.1, 0.09), bell);
        }
        part(d, 0.0, 0.13, -0.06, vec3(0.13, 0.03, 0.13), bell);
        if !lifted {
            part(d, -0.19, 0.08, 0.02, vec3(0.07, 0.08, 0.3), Color::rgb(24, 24, 24));
        }
        let glow = if line == 0 { Color::rgb(236, 60, 40) } else { Color::rgb(250, 190, 90) };
        part(d, 0.0, 0.13, 0.12, vec3(0.05, 0.03, 0.05), if rings { glow } else { Color::rgb(60, 40, 34) });
        let near = if line == 0 { vec3(0.0, 0.45, 0.2) } else { vec3(0.45, 0.0, 0.2) };
        d.lamp((at + near) * M, 1.9 * M, if rings { glow } else { Color::rgb(220, 170, 110) }).strength(if rings { 3.0 } else { 1.0 });
    }
    // The receiver at his ear, and its cord.
    if let Scene::Call { line } = world.scene
        && world.man.time > 0.5
    {
        let man = &world.man;
        let build = crate::man::body().build;
        let joints = man.person.joints(&build);
        let head = joints.bones(&build)[2];
        let lifted = ((man.time - 0.75) / 0.6).clamp(0.0, 1.0);
        let ear = head.at + head.turn.apply(vec3(0.02, 0.135, -0.02) * M);
        let at = joints.wrists[1] + (ear - joints.wrists[1]) * lifted;
        let turn = head.turn * Turn3::about(vec3(0.0, 1.0, 0.0), 0.35);
        let color = if line == 0 { Color::rgb(30, 30, 32) } else { Color::rgb(126, 92, 56) };
        d.block(at, vec3(0.04, 0.045, 0.2) * M, color).orient(turn);
        d.block(at + turn.apply(vec3(0.02, -0.012, 0.095) * M), vec3(0.075, 0.06, 0.05) * M, color).orient(turn);
        d.block(at + turn.apply(vec3(0.03, -0.012, -0.095) * M), vec3(0.09, 0.06, 0.05) * M, color).orient(turn);
        let (from, to) = (at + turn.apply(vec3(0.0, 0.0, -0.11) * M), (PHONES[usize::from(line)] + vec3(0.0, 0.0, -0.16)) * M);
        let mut was = from;
        for k in 1..=8 {
            let share = k as f32 / 8.0;
            let now = from + (to - from) * share + vec3(0.0, 0.0, -0.9 * share * (1.0 - share)) * M;
            let way = now - was;
            let flat = way.ground().length().max(0.01);
            let along = Turn3::about_z(way.ground().angle()) * Turn3::about(vec3(0.0, 1.0, 0.0), -trig::atan2(way.z, flat));
            d.block((was + now) * 0.5, vec3(way.length() / M, 0.012, 0.012) * M, color).orient(along).no_shadow();
            was = now;
        }
    }
    // Edda's wire, along the wall and up through the roof.
    let wire = Color::rgb(120, 96, 60);
    d.block(vec3(-3.4, -3.25, 1.9) * M, vec3(0.014, 1.5, 0.014) * M, wire).no_shadow();
    d.block(vec3(-3.4, -4.0, 1.8) * M, vec3(0.014, 0.014, 0.2) * M, wire).no_shadow();
    d.block(vec3(-3.4, -2.5, 2.3) * M, vec3(0.014, 0.014, 0.8) * M, wire).no_shadow();
}
