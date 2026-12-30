//! What happens to his body: the great job where the roof comes down on him, the place that
//! is empty after it, the cheap thing that stands in, the man who buys, the doctor nobody
//! asked for, and the bench at home where he straps things on.

use engine::prelude::*;

use crate::folk::{Way, Who};
use crate::man::Doing;
use crate::night::{Board, Button, Card, Scene};
use crate::place::{CM, M, Place, north};
use crate::rules::{Gear, Place as Holds, Slot, Worst};
use crate::{Event, USE, World, street, words};

/// The bench where he straps things on, by the south wall, and where he stands at it.
pub const BENCH: Vec2 = north(2.75, 0.92);
pub const AT_BENCH: Vec2 = north(2.7, 1.62);
const WEST: f32 = std::f32::consts::PI;
const SOUTH: f32 = std::f32::consts::FRAC_PI_2;
/// Where he stands to be looked at.
const SEEN: Vec2 = north(0.05, 3.3);

/// The hours of the great job, the seconds of each, and those until it is dark and quiet.
const HOURS: f32 = 5.0;
const HOUR: f32 = 1.7;
const FALLS: f32 = 2.6;

/// What a button at the bench does.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Does {
    Straps(Gear),
    TakesOff(Gear),
    Fits,
    Back,
}

impl World {
    // ---- the evening, before the night's case

    /// What comes for him before the night goes on: the great job, or the buyer.
    pub fn evening_begins(&mut self) {
        self.evening = true;
        if self.run.is_hurt_tonight(&self.tuning.rules) {
            return self.cards(Card::Great);
        }
        if self.run.is_offered(&self.tuning.rules) {
            self.man.put(Place::Den, north(-0.45, 2.95), 0.0);
            self.folk = vec![street::stands(Who::Clerk, north(0.75, 3.05), std::f32::consts::PI, Way::Waits)];
            return self.enters(Scene::Buyer);
        }
        self.limps_on();
    }

    /// A night with a place empty: he can buy something cheap for it, or go without.
    pub fn limps_on(&mut self) {
        if self.run.can_stand_in(&self.tuning.rules) {
            self.man.put(Place::Den, SEEN, SOUTH);
            return self.enters(Scene::Stand);
        }
        self.stood(false);
    }

    fn stood(&mut self, buys: bool) {
        let slot = self.run.empty;
        let fitted = self.run.limps(&self.tuning.rules, buys);
        if let Some(end) = self.run.end {
            self.evening = false;
            return self.ends(end);
        }
        match slot {
            Some(slot) if fitted => {
                self.fits = Some(slot);
                self.cards(Card::Doctor);
            }
            Some(slot) if buys => self.shows_place(slot),
            _ => self.evening_ends(),
        }
    }

    pub fn shows_place(&mut self, slot: Slot) {
        self.man.put(Place::Den, SEEN, SOUTH);
        self.man.is_made(&self.run);
        if slot == Slot::Hand && self.run.place(slot) == Holds::Bare {
            self.man.begins(Doing::Feels);
        }
        self.enters(Scene::Shows { slot });
    }

    /// The doctor has gone, or the dark has: what is seen of it.
    pub fn after_dark(&mut self, card: Card) {
        if card == Card::Doctor {
            let slot = self.fits.take().unwrap_or(Slot::Hand);
            self.shows_place(slot);
            // Where he hides nothing of what he did.
            let (at, faces) = if slot == Slot::Hand { (vec2(-0.95, 0.5), -0.5) } else { (vec2(-0.95, -0.42), 0.55) };
            self.folk = vec![street::stands(Who::Baker, SEEN + at, faces, Way::Waits)];
            return;
        }
        // Under the rock: what it took.
        let had = self.run.empty.is_some();
        let flesh = self.run.flesh();
        let pick = flesh[self.rng.index(flesh.len())];
        self.run.is_hurt(&self.tuning.rules, pick);
        self.folk.clear();
        if had { self.limps_on() } else { self.shows_place(pick) }
    }

    fn evening_ends(&mut self) {
        self.evening = false;
        self.folk = self.about();
        self.night_goes_on();
    }

    pub fn flesh_steps(&mut self, input: &Input, pressed: &Input, events: &mut Vec<Event>) {
        let on = pressed.held(USE) || pressed.a || pressed.start;
        match self.scene {
            Scene::Deep => self.deep_step(input, events),
            Scene::Roof => {
                if self.since > 0.4 && self.man.doing != Doing::Down {
                    self.man.begins(Doing::Down);
                }
                if self.since > FALLS {
                    self.cards(Card::Under);
                }
            }
            Scene::Shows { slot } => {
                self.man.turns(SOUTH);
                if !(on && self.since > 1.3) {
                    return;
                }
                self.man.begins(Doing::Walks);
                if !self.evening {
                    self.enters(Scene::Free);
                } else if self.run.place(slot) == Holds::Bare && self.run.gone == 0 {
                    self.limps_on();
                } else {
                    self.evening_ends();
                }
            }
            Scene::Stand => {
                self.man.turns(SOUTH);
                if let Some(which) = self.board_steps(input, pressed, events) {
                    self.stood(which == 0);
                }
            }
            Scene::Buyer => {
                self.man.turns(0.0);
                if let Some(which) = self.board_steps(input, pressed, events) {
                    match self.run.flesh().get(which).copied() {
                        Some(slot) => {
                            self.run.sells(&self.tuning.rules, slot);
                            events.push(Event::Door);
                            self.folk.clear();
                            self.shows_place(slot);
                        }
                        None => {
                            self.run.refuses();
                            self.says("The buyer", words::NOT_SOLD);
                            self.limps_on();
                        }
                    }
                }
            }
            Scene::Bench => {
                self.stands_at_bench();
                if let Some(which) = self.board_steps(input, pressed, events) {
                    self.enters(Slot::ALL.get(which).map_or(Scene::Free, |&slot| Scene::Straps { slot }));
                }
            }
            Scene::Straps { slot } => {
                self.stands_at_bench();
                if let Some(which) = self.board_steps(input, pressed, events) {
                    self.does_at_bench(slot, which, events);
                }
            }
            _ => {}
        }
    }

    fn stands_at_bench(&mut self) {
        self.man.at += (AT_BENCH - self.man.at) * 0.12;
        self.man.turns(WEST);
    }

    /// The way to him from the front, as he stands to be looked at, and `x` to his left.
    fn before(&self, x: f32, y: f32) -> Vec2 {
        let west = matches!(self.scene, Scene::Bench | Scene::Straps { .. });
        self.man.at + if west { vec2(-y, x) } else { vec2(x, y) }
    }

    // ---- the great job

    pub fn begins_deep(&mut self) {
        self.deep = 0.0;
        self.folk.clear();
        let from = self.man.body().digs_from() / M;
        self.man.put(Place::Den, vec2(0.0, self.dug() - from), SOUTH);
        self.enters(Scene::Deep);
    }

    /// He holds the button to dig, an hour after the other, and the props begin to talk.
    fn deep_step(&mut self, input: &Input, events: &mut Vec<Event>) {
        let digs = (input.held(USE) || input.a) && self.since > 0.6;
        if digs != (self.man.doing == Doing::Digs) {
            self.man.begins(if digs { Doing::Digs } else { Doing::Walks });
        }
        self.man.turns(SOUTH);
        if !digs {
            return;
        }
        let was = self.deep;
        self.deep += DT / HOUR;
        if self.man.body().goes_in(self.man.time, DT).is_some() {
            events.push(Event::Digs);
        }
        for creak in [1.6, 2.7, 3.35, 3.8, 4.15, 4.4, 4.6, 4.75, 4.88] {
            if was < creak && self.deep >= creak {
                events.push(Event::Creaks);
            }
        }
        if self.deep >= HOURS {
            events.push(Event::Crash);
            self.enters(Scene::Roof);
        }
    }

    /// How near the roof is to coming down, 0 to 1 and 1 as it does.
    pub fn strains(&self) -> f32 {
        match self.scene {
            Scene::Deep => ((self.deep - 1.4) / (HOURS - 1.4)).clamp(0.0, 1.0),
            Scene::Roof => 1.0,
            _ => 0.0,
        }
    }

    pub fn deep_line(&self) -> &'static str {
        words::DEEP[(self.deep as usize).min(words::DEEP.len() - 1)]
    }

    // ---- the buttons

    pub fn flesh_board(&self) -> Option<Board> {
        let r = &self.tuning.rules;
        let run = &self.run;
        let scrap = |n: i32| format!("{n} scrap");
        match self.scene {
            Scene::Stand => {
                let slot = run.empty?;
                let (name, note, _) = words::stand_in(slot);
                let buttons = vec![
                    Button { words: name.into(), note: format!("{}. {note}", scrap(r.gear.stand)), ..Button::default() },
                    Button { words: "Go without".into(), note: words::BARE.into(), ..Button::default() },
                ];
                Some(Board { name: "Something in its place?", tells: vec![words::lack(slot).into(), has(run.scrap)], buttons })
            }
            Scene::Buyer => {
                let flesh = run.flesh();
                let helped = run.clone().sells(r, *flesh.first()?);
                let says = |(worst, by): (Worst, i32)| match worst {
                    Worst::Bar(bar) => format!("-{by} {}", words::bar(bar).0),
                    Worst::Suspicion => "a word with those who watch you".to_string(),
                };
                let deal = format!("{} for one of them, and he takes the worst off you: {}, {}. It costs +{} wounds.", scrap(r.gear.sale), says(helped[0]), says(helped[1]), r.gear.sale_wounds);
                let mut buttons: Vec<Button> = flesh.iter().map(|&slot| Button { words: words::own(slot).into(), note: words::lack(slot).into(), ..Button::default() }).collect();
                buttons.push(Button { words: "Not for sale".into(), note: "He won't come twice.".into(), ..Button::default() });
                Some(Board { name: "The buyer", tells: vec![words::BUYER.into(), deal], buttons })
            }
            Scene::Bench => {
                let button = |slot: Slot| {
                    let (name, _) = words::slot(slot);
                    Button { words: name.into(), note: words::holds(slot, run.place(slot)).into(), ..Button::default() }
                };
                let mut buttons: Vec<Button> = Slot::ALL.into_iter().map(button).collect();
                buttons.push(Button { words: "That's enough".into(), ..Button::default() });
                Some(Board { name: "Your body", tells: vec!["One thing to a place.".into(), has(run.scrap)], buttons })
            }
            Scene::Straps { slot } => {
                let holds = run.place(slot);
                let flesh = matches!(holds, Holds::Own | Holds::Wears(_));
                let button = |does: Does| match does {
                    Does::Straps(gear) => {
                        let (name, note) = words::gear(gear);
                        let price = if run.own.contains(&gear) { "Yours".to_string() } else { scrap(r.gear.price) };
                        let shut = (!run.can_strap(r, gear)).then_some(if flesh { "Not enough scrap." } else { "There is nothing left to strap it to." });
                        Button { words: name.into(), note: format!("{price}. {note}"), shut, ..Button::default() }
                    }
                    Does::TakesOff(gear) => Button { words: format!("Take off {}", words::gear(gear).0.to_lowercase()), note: "It stays yours.".into(), ..Button::default() },
                    Does::Fits => {
                        let (name, note, _) = words::bionic(slot);
                        let price = if run.crippled { "For nothing, as you are now".to_string() } else { scrap(r.gear.part_price) };
                        let soon = if run.settling > 0 { " It's too soon after the last one: your body will fight it." } else { "" };
                        let shut = (!run.can_fit(r, slot)).then_some("Not enough scrap.");
                        Button { words: format!("{name}, from the doctor below"), note: format!("{price}. {note}{soon}"), shut, ..Button::default() }
                    }
                    Does::Back => Button { words: "Back".into(), ..Button::default() },
                };
                let buttons = self.at_bench(slot).into_iter().map(button).collect();
                Some(Board { name: words::slot(slot).0, tells: vec![words::holds(slot, holds).into(), has(run.scrap)], buttons })
            }
            _ => None,
        }
    }

    fn at_bench(&self, slot: Slot) -> Vec<Does> {
        let mut all: Vec<Does> = Vec::new();
        for gear in Gear::ALL.into_iter().filter(|gear| gear.slot() == slot) {
            all.push(if self.run.wears(gear) { Does::TakesOff(gear) } else { Does::Straps(gear) });
        }
        // The doctor's shop is behind the wall, where the tunnel ends.
        if self.run.dug >= self.tuning.rules.doctor && !self.run.parts.contains(&slot) {
            all.push(Does::Fits);
        }
        all.push(Does::Back);
        all
    }

    fn does_at_bench(&mut self, slot: Slot, which: usize, events: &mut Vec<Event>) {
        let r = self.tuning.rules.clone();
        match self.at_bench(slot).get(which) {
            Some(&Does::Straps(gear)) => {
                self.run.straps(&r, gear);
                events.push(Event::Straps);
                self.enters(Scene::Straps { slot });
            }
            Some(&Does::TakesOff(gear)) => {
                self.run.takes_off(gear);
                events.push(Event::Straps);
                self.enters(Scene::Straps { slot });
            }
            Some(Does::Fits) => {
                self.run.fits(&r, slot);
                events.push(Event::Straps);
                match self.run.end {
                    Some(end) => self.ends(end),
                    None => self.shows_place(slot),
                }
            }
            _ => self.enters(Scene::Bench),
        }
        self.man.is_made(&self.run);
    }

    /// The words of a place on him that is shown: a heading, whether it is a loss, and what it
    /// comes to.
    pub fn shown_words(&self, slot: Slot) -> (&'static str, bool, String) {
        match self.run.place(slot) {
            Holds::StandIn => {
                let (name, _, after) = words::stand_in(slot);
                (name, false, after.into())
            }
            Holds::Bionic => {
                let (name, does, after) = words::bionic(slot);
                let g = &self.tuning.rules.gear;
                let took = if self.run.rejected { format!("Your body fights it: +{} wounds, +{} anger.", g.reject_wounds, g.reject_anger) } else { format!("-{} anger, +{} fatigue.", g.part_calm, g.part_tires) };
                (name, false, format!("{after} {does} {took} Your gloom never goes under {} again.", self.run.floor(&self.tuning.rules)))
            }
            _ => {
                let (head, line) = words::lost(slot);
                let first = if self.run.sold == self.run.night { words::SOLD } else { line };
                (head, true, format!("{first} {}", words::lack(slot)))
            }
        }
    }

    // ---- where it is seen from

    /// Where these scenes are seen from, and whether there are buttons beside it.
    pub fn flesh_shot(&self) -> Option<((Vec3, Vec3), bool)> {
        let at = |x: f32, y: f32, z: f32| self.before(x, y).at_height(z);
        let slot_shot = |slot: Slot| match slot {
            // An empty sleeve is a small thing: from near.
            Slot::Hand if self.run.place(slot) == Holds::Bare && matches!(self.scene, Scene::Shows { .. }) => (at(1.0, 1.35, 1.6), at(0.12, 0.1, 1.2)),
            Slot::Hand => (at(1.6, 1.3, 1.45), at(0.12, 0.0, 1.16)),
            Slot::Legs => (at(-0.75, 2.72, 1.15), at(0.0, 0.0, 0.8)),
            Slot::Heart => (at(0.35, 1.7, 1.5), at(0.0, 0.0, 1.22)),
            Slot::Eye => (at(0.5, 1.15, 1.62), at(0.0, 0.05, 1.56)),
        };
        Some(match self.scene {
            Scene::Deep | Scene::Roof => {
                let strains = self.strains();
                let jolt = if self.scene == Scene::Roof { (1.0 - self.since * 0.9).max(0.0) } else { 0.0 };
                let shake = |every: f32| trig::sin((self.tick % 3600) as f32 * every) * (0.012 * strains * strains + 0.16 * jolt);
                let y = self.dug();
                ((vec3(0.62 + shake(1.3), y - 3.3, 1.62 + shake(1.9)), vec3(-0.05, y - 0.4, 0.98 + shake(2.3))), false)
            }
            Scene::Shows { slot } => (slot_shot(slot), false),
            Scene::Stand => (slot_shot(self.run.empty?), true),
            Scene::Straps { slot } => (slot_shot(slot), true),
            Scene::Bench => ((at(0.35, 2.45, 1.5), at(0.0, 0.0, 0.98)), true),
            Scene::Buyer => ((vec3(-0.35, -0.75, 1.62), vec3(0.2, -3.0, 1.15)), true),
            _ => return None,
        })
    }

    /// How closely the street watches tonight: 1 as ever.
    pub fn watched(&self) -> i32 {
        if self.kept.opened { self.run.eyes } else { 1 }
    }
}

fn has(scrap: i32) -> String {
    format!("You have {scrap} scrap.")
}

/// The bench in his den, and what comes with these scenes.
pub fn draw(d: &mut DrawList, world: &World) {
    let on = |x: f32, y: f32, up: f32| (BENCH + vec2(x, y)).at_height(up) * M;
    let (wood, dark, steel) = (Color::rgb(86, 64, 42), Color::rgb(48, 38, 28), Color::rgb(150, 154, 150));
    d.block(on(0.0, 0.0, 0.6), vec3(0.98, 0.44, 0.06) * M, wood);
    for (x, y) in [(-0.44, -0.17), (0.44, -0.17), (-0.44, 0.17), (0.44, 0.17)] {
        d.block(on(x, y, 0.29), vec3(0.06, 0.06, 0.58) * M, dark);
    }
    // A vise, a tin of screws, straps, and claws laid out.
    d.block(on(-0.33, 0.05, 0.7), vec3(0.14, 0.18, 0.14) * M, Color::rgb(70, 84, 92));
    d.block(on(-0.33, 0.17, 0.72), vec3(0.03, 0.12, 0.03) * M, steel);
    d.block(on(0.36, -0.06, 0.67), vec3(0.15, 0.15, 0.09) * M, Color::rgb(150, 62, 44));
    d.block(on(0.06, -0.12, 0.645), vec3(0.3, 0.05, 0.03) * M, Color::rgb(122, 82, 46));
    for k in 0..4 {
        d.block(on(-0.1 + 0.075 * k as f32, 0.07, 0.645), vec3(0.022, 0.2, 0.022) * M, steel);
    }
    d.lamp(on(0.0, -0.3, 1.25), 1.8 * M, Color::rgb(240, 186, 112)).strength(1.7);
    match world.scene {
        Scene::Shows { .. } | Scene::Stand | Scene::Bench | Scene::Straps { .. } => {
            // A work lamp on him, and nothing on the rest.
            d.lamp(world.before(0.75, 1.25).at_height(2.05) * M, 4.2 * M, Color::rgb(255, 216, 160)).strength(3.6);
            d.lamp(world.before(-0.5, 1.5).at_height(1.0) * M, 2.4 * M, Color::rgb(150, 176, 190)).strength(1.1);
        }
        Scene::Buyer => {
            d.lamp(vec3(0.2, -2.1, 2.1) * M, 4.0 * M, Color::rgb(250, 200, 134)).strength(3.0);
        }
        _ => {}
    }
    if matches!(world.scene, Scene::Shows { .. } | Scene::Buyer) {
        for one in &world.folk {
            crate::draw::someone(d, one, 0.0);
            if matches!(world.scene, Scene::Shows { .. }) {
                // The doctor's: a round mirror on a band, and a bag at his feet.
                let head = one.person.joints(&one.who.build()).bones(&one.who.build())[2];
                let on = |x: f32, y: f32, up: f32| head.at + head.turn.apply(vec3(x, y, up) * CM);
                d.block(on(1.0, 0.0, 24.0), vec3(22.5, 20.0, 2.4) * CM, Color::rgb(38, 34, 32)).orient(head.turn);
                d.block(on(13.0, 0.0, 26.0), vec3(1.6, 8.0, 8.0) * CM, Color::rgb(210, 220, 216)).orient(head.turn);
                d.block(on(13.6, 0.0, 26.0), vec3(1.6, 2.2, 2.2) * CM, Color::rgb(20, 20, 22)).orient(head.turn);
                let bag = one.at + vec2(-0.1, 0.55);
                d.block(bag.at_height(0.14) * M, vec3(0.42, 0.2, 0.26) * M, Color::rgb(44, 32, 28));
                d.block(bag.at_height(0.3) * M, vec3(0.16, 0.04, 0.06) * M, Color::rgb(150, 122, 70));
            }
        }
    }
    if matches!(world.scene, Scene::Deep | Scene::Roof) {
        deep(d, world);
    }
}

/// Dust and stones come out of the roof over him, more and more, and then all of it.
fn deep(d: &mut DrawList, world: &World) {
    let strains = world.strains();
    let (face, seconds) = (world.dug(), world.tick as f32 * DT);
    let hash = crate::draw::hash;
    let count = (strains * 46.0) as u32;
    for k in 0..count {
        let every = 0.75 + 0.5 * hash(k * 5);
        let time = (seconds / every + hash(k * 5 + 1)).fract() * every;
        let at = vec3((hash(k * 5 + 2) - 0.5) * 1.9, face - 0.3 - 2.6 * hash(k * 5 + 3), 2.1 - 4.9 * time * time);
        if at.z > 0.03 {
            let wide = 0.02 + 0.05 * hash(k * 5 + 4) * strains;
            d.solid("clod_0", at * M).orient(Turn3::about_z(time * 6.0 + k as f32)).scale(wide * 9.0);
        }
    }
    // Two props over him bend as they take the weight.
    for (k, x) in [-0.92, 0.92].into_iter().enumerate() {
        let lean = 0.1 * strains * strains * if k == 0 { 1.0 } else { -1.0 };
        let turn = Turn3::about(vec3(0.0, 1.0, 0.0), lean);
        d.block(vec3(x, face - 1.35, 1.0) * M, vec3(0.15, 0.15, 2.0) * M, Color::rgb(60, 47, 33)).orient(turn);
    }
    let sag = 0.14 * strains * strains;
    d.block(vec3(0.0, face - 1.35, 1.98 - sag) * M, vec3(2.0, 0.2, 0.16) * M, Color::rgb(54, 42, 30));
    if world.scene == Scene::Roof {
        // It takes a third of a second to come down.
        for k in 0..34 {
            let falls = ((world.since - 0.012 * k as f32) / 0.42).clamp(0.0, 1.0);
            let rests = 0.18 + 0.75 * hash(k * 9);
            let at = vec3((hash(k * 9 + 1) - 0.5) * 2.0, face - 0.35 - 2.0 * hash(k * 9 + 2), 2.5 + (rests - 2.5) * falls * falls);
            let wide = 0.2 + 0.32 * hash(k * 9 + 3);
            let turn = Turn3::about_z(hash(k * 9 + 4) * 6.0) * Turn3::about(vec3(1.0, 0.0, 0.0), hash(k * 9 + 5) * 2.0);
            d.solid("clod_0", at * M).orient(turn).scale(wide * 11.0);
        }
    }
    // The one lamp flickers with it.
    let out = strains > 0.5 && hash(world.tick / 4) < strains * 0.4;
    if !out && !(world.scene == Scene::Roof && world.since > 0.5) {
        d.lamp(vec3(0.55, face - 0.95, 1.75) * M, 3.4 * M, Color::rgb(236, 170, 92)).strength(2.1);
    }
}
