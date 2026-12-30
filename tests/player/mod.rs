//! Players made of a few lines, who play the game through its buttons: they see the world,
//! and all they can do is what a person at the keys can.

#![allow(dead_code)]

use std::collections::VecDeque;

use engine::prelude::*;
use mole::brawl::His;
use mole::man::{Doing, wrapped};
use mole::calls::AT_PHONES;
use mole::flesh::BENCH;
use mole::night::{BED, CRATE, Card, GIN, STOOL, Scene, Spot};
use mole::place::{BY_HATCH, LADDER, Place};
use mole::rules::{Bar, Gear, Slot, Tone, Vice};
use mole::{BLOCK, SHOVE, SWIPE, USE, World, den};

/// How one plays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// The kindest button each time.
    Gentle,
    /// The cruelest, and then only sleeps.
    Cruel,
    /// Weighs the bars, as one who reads the gauge does.
    Careful,
    /// Whatever comes to hand, and digs.
    Digger,
    /// Presses anything at random.
    Any,
}

pub const KINDS: [Kind; 5] = [Kind::Gentle, Kind::Cruel, Kind::Careful, Kind::Digger, Kind::Any];

pub struct Player {
    pub kind: Kind,
    /// Takes the Works' call, and not Edda's.
    pub pulls: bool,
    /// Reads each card and each result for this long, in seconds.
    pub reads: f32,
    rng: Rng,
    path: Vec<Vec2>,
    to: Option<Vec2>,
    rests: u8,
    wants: Option<usize>,
    was: Option<Scene>,
    /// The spots he has had enough of tonight.
    night: (u32, i32),
    done: Vec<Spot>,
    stuck: u32,
}

const CELL: f32 = 0.2;

fn hold(input: &mut Input, act: Act) {
    *input = input.holding(act);
}

/// A way from `from` to within `near` of `to`, over the ground that is open.
pub fn way(place: Place, from: Vec2, to: Vec2, near: f32, dug: f32, folk: &[Vec2]) -> Option<Vec<Vec2>> {
    let (w, h, low) = (90_i32, 330_i32, vec2(-8.9, -33.9));
    let at = |k: i32| low + vec2((k % w) as f32, (k / w) as f32) * CELL;
    let of = |at: Vec2| ((at.y - low.y) / CELL).round() as i32 * w + ((at.x - low.x) / CELL).round() as i32;
    let start = of(from);
    let mut came = vec![-1_i32; (w * h) as usize];
    let mut queue = VecDeque::from([start]);
    came[start as usize] = start;
    while let Some(k) = queue.pop_front() {
        if at(k).distance(to) <= near {
            let mut path = vec![at(k)];
            let mut k = k;
            while came[k as usize] != k {
                k = came[k as usize];
                path.push(at(k));
            }
            if path.len() > 1 {
                path.pop();
            }
            path.reverse();
            return Some(path);
        }
        for by in [1, -1, w, -w] {
            let next = k + by;
            if next < 0 || next >= w * h || came[next as usize] >= 0 {
                continue;
            }
            let there = at(next);
            // Round people, but for one he already stands by.
            let open = place.open(there, dug) && !folk.iter().any(|one| one.distance(there) < 0.6 && one.distance(there) < one.distance(from));
            if open {
                came[next as usize] = k;
                queue.push_back(next);
            }
        }
    }
    None
}

/// The one button that does everything, held.
pub fn use_held() -> Input {
    let mut input = Input::NONE;
    hold(&mut input, USE);
    input
}

/// Which button of a place at the bench he would press: the first thing for one that has
/// nothing on it, or the doctor's, for one who has the scrap and has let the last settle.
fn wears(world: &World, slot: Slot) -> Option<usize> {
    let (r, run) = (&world.tuning.rules, &world.run);
    let gears: Vec<Gear> = Gear::ALL.into_iter().filter(|gear| gear.slot() == slot).collect();
    if run.can_fit(r, slot) && run.settling == 0 {
        return Some(gears.len());
    }
    if run.on.iter().any(|gear| gear.slot() == slot) {
        return None;
    }
    gears.iter().position(|&gear| run.can_strap(r, gear))
}

impl Player {
    pub fn new(kind: Kind, seed: u64) -> Player {
        Player { kind, pulls: seed.is_multiple_of(2), reads: 0.0, rng: Rng::new(seed), path: Vec::new(), to: None, rests: 0, wants: None, was: None, night: (0, 0), done: Vec::new(), stuck: 0 }
    }

    /// What is held on the next step.
    pub fn input(&mut self, world: &World) -> Input {
        let mut input = Input::NONE;
        // A board that comes up again after a press is a new one.
        if self.was != Some(world.scene) || world.since < 0.05 {
            self.was = Some(world.scene);
            (self.wants, self.to, self.rests) = (None, None, 3);
        }
        if self.night != (world.kept.falls, world.run.night) {
            self.night = (world.kept.falls, world.run.night);
            self.done.clear();
        }
        let taps = world.tick.is_multiple_of(8);
        match world.scene {
            Scene::Card(card) => {
                let letters: usize = world.card_lines(card).iter().map(String::len).sum();
                let typed = letters as f32 / mole::night::LETTERS;
                if taps && (self.reads == 0.0 || world.since > typed + self.reads) {
                    hold(&mut input, USE);
                }
            }
            Scene::Phones => match (0..2).find(|&line| world.rings(line)) {
                Some(line) if world.at_phone() == Some(line) => {
                    if taps {
                        hold(&mut input, USE);
                    }
                }
                Some(line) => {
                    self.goes(world, AT_PHONES[line], 0.5, &mut input);
                }
                None => {}
            },
            Scene::Rocks | Scene::Deep => hold(&mut input, USE),
            Scene::Case | Scene::Stand | Scene::Buyer | Scene::Bench | Scene::Straps { .. } | Scene::Calls | Scene::Crate | Scene::Claws | Scene::Sorry | Scene::Tired | Scene::Pick => self.presses(world, &mut input),
            Scene::Free => self.walks(world, taps, &mut input),
            Scene::Fight => self.fights(world, &mut input),
            _ if taps && world.since > self.reads.max(0.9) => hold(&mut input, USE),
            _ => {}
        }
        input
    }

    /// Walks to within `near` of `to`; says when he is there.
    fn goes(&mut self, world: &World, to: Vec2, near: f32, input: &mut Input) -> bool {
        let man = &world.man;
        if man.at.distance(to) <= near {
            self.to = None;
            return true;
        }
        if self.rests > 0 {
            self.rests -= 1;
            return false;
        }
        self.stuck = if man.vel.length() < 0.15 { self.stuck + 1 } else { 0 };
        if self.to != Some(to) || self.stuck > 90 {
            self.to = Some(to);
            self.stuck = 0;
            let folk: Vec<Vec2> = if man.place == Place::Street { world.folk.iter().map(|one| one.at).collect() } else { vec![CRATE, BENCH] };
            self.path = way(man.place, man.place.nearest(man.at, world.dug()), to, near, world.dug(), &folk).unwrap_or_else(|| panic!("no way to {to:?} from {:?} {:?}", man.place, man.at));
            self.rests = 2;
        }
        while self.path.len() > 1 && man.at.distance(self.path[0]) < 0.3 {
            self.path.remove(0);
        }
        let Some(&next) = self.path.first() else { return false };
        let turn = (next - man.at).angle();
        if man.place == Place::Street {
            let by = wrapped(turn - man.yaw);
            input.look.0 = (by * 0.16 / world.tuning.look_speed).clamp(-60.0, 60.0) as i16;
            input.up = by.abs() < 0.7;
        } else {
            let by = wrapped(turn - man.goes_by);
            let eighth = (by / std::f32::consts::FRAC_PI_4).round() as i32;
            input.up = eighth.abs() <= 1;
            input.down = eighth.abs() >= 3;
            input.right = (1..=3).contains(&eighth);
            input.left = (-3..=-1).contains(&eighth);
        }
        false
    }

    fn presses(&mut self, world: &World, input: &mut Input) {
        let Some(board) = world.board() else { return };
        let wants = match self.wants {
            Some(wants) => wants,
            None => {
                let open: Vec<usize> = (0..board.buttons.len()).filter(|&k| board.buttons[k].shut.is_none()).collect();
                let tone = |k: usize| board.buttons[k].shown.as_ref().map_or(1, |o| match o.tone {
                    Tone::Kind => 0,
                    Tone::Cold => 1,
                    Tone::Harsh => 2,
                    Tone::Brutal => 3,
                });
                let r = &world.tuning.rules;
                let weighs = |k: usize| {
                    let Some(o) = &board.buttons[k].shown else { return 0 };
                    let mut all = 0;
                    for (bar, by) in Bar::ALL.into_iter().zip([o.anger, o.wounds, o.fatigue, o.gloom]) {
                        let to = (world.run.bar(bar) + by).max(0);
                        all += to * to + if to >= world.run.long(r, bar) { 4000 } else { 0 };
                    }
                    let sus = (world.run.sus + o.sus).max(0);
                    all + sus * sus * 2 + o.hours * 12
                };
                let wants = match self.kind {
                    _ if world.scene == Scene::Calls => usize::from(!self.pulls),
                    // One more wound would be his last.
                    _ if world.scene == Scene::Sorry && world.run.crippled => *open.last().expect("one is open"),
                    Kind::Cruel if world.scene == Scene::Sorry => *open.last().expect("one is open"),
                    // Goes without at first, and sells only when he is that kind of man.
                    Kind::Any if matches!(world.scene, Scene::Stand | Scene::Buyer) => open[self.rng.index(open.len())],
                    Kind::Gentle if world.scene == Scene::Buyer => *open.last().expect("one is open"),
                    // A place he can put something on, that, and back again.
                    _ if world.scene == Scene::Bench => Slot::ALL.into_iter().position(|slot| wears(world, slot).is_some()).unwrap_or(4),
                    _ if matches!(world.scene, Scene::Straps { .. }) => {
                        let Scene::Straps { slot } = world.scene else { unreachable!() };
                        wears(world, slot).unwrap_or(board.buttons.len() - 1)
                    }
                    Kind::Any if world.scene == Scene::Pick => open[self.rng.index(open.len())],
                    Kind::Any if world.scene == Scene::Crate => self.rng.index(4),
                    // What helps the highest bar.
                    _ if world.scene == Scene::Crate => (0..4).max_by_key(|&k| world.run.bar(Vice::ALL[k].bar())).expect("there are four"),
                    _ if world.scene != Scene::Case => open[0],
                    Kind::Gentle => *open.iter().min_by_key(|&&k| tone(k)).expect("one is open"),
                    Kind::Cruel => *open.iter().max_by_key(|&&k| tone(k)).expect("one is open"),
                    Kind::Careful | Kind::Digger => *open.iter().min_by_key(|&&k| weighs(k)).expect("one is open"),
                    Kind::Any => open[self.rng.index(open.len())],
                };
                self.wants = Some(wants);
                wants
            }
        };
        let at = usize::from(world.pick);
        if at != wants {
            if world.tick.is_multiple_of(6) {
                (input.up, input.down) = (wants < at, wants > at);
            }
        } else if world.since > self.reads.max(0.7) + if self.reads > 0.0 { 2.0 } else { 0.0 } && world.armed || world.held > 0.0 {
            hold(input, USE);
        }
    }

    /// Goes to the night's case, and then does what he likes with the hours that are left.
    fn walks(&mut self, world: &World, taps: bool, input: &mut Input) {
        if world.man.doing != Doing::Walks {
            return;
        }
        let r = &world.tuning.rules;
        let run = &world.run;
        let (place, to, near, spot) = match world.case() {
            Some(case) => (case.place, case.spot, 1.2, Spot::Case),
            None if self.kind == Kind::Cruel => (Place::Den, BED, 0.85, Spot::Bed),
            None => {
                let mut likes: Vec<(Place, Vec2, f32, Spot)> = Vec::new();
                let not = |spot: Spot| !self.done.contains(&spot);
                // The digger has one every night, and the careful one when a bar is high.
                let high = Bar::ALL.into_iter().any(|bar| run.bar(bar) >= 14);
                let has = match self.kind {
                    Kind::Digger => true,
                    Kind::Careful => high && run.habit < 2,
                    Kind::Any => self.night.1 % 2 == 0,
                    _ => false,
                };
                if run.hours >= run.among_hours(r) && not(Spot::Gin) && (run.sus > 8 || self.kind == Kind::Any) {
                    likes.push((Place::Street, GIN, 1.0, Spot::Gin));
                }
                if run.can_dig(r) && matches!(self.kind, Kind::Digger | Kind::Any) {
                    likes.push((Place::Den, vec2(0.0, world.dug() - 0.75), 0.25, Spot::Face));
                }
                if run.can_watch() && not(Spot::Chair) {
                    likes.push((Place::Den, den::CHAIR, 0.9, Spot::Chair));
                }
                if run.hours >= run.home_hours(r) && not(Spot::Stove) && (run.anger > 12 || run.gloom > 12) {
                    likes.push((Place::Den, STOOL, 0.85, Spot::Stove));
                }
                if not(Spot::Bench) && Slot::ALL.into_iter().any(|slot| wears(world, slot).is_some()) {
                    likes.push((Place::Den, BENCH, 0.95, Spot::Bench));
                }
                if run.can_have() && not(Spot::Crate) && has {
                    likes.push((Place::Den, CRATE, 0.9, Spot::Crate));
                }
                likes.first().copied().unwrap_or((Place::Den, BED, 0.85, Spot::Bed))
            }
        };
        let man = &world.man;
        let (to, near, spot) = match (man.place == place, place) {
            (true, _) => (to, near, spot),
            (false, Place::Den) => (BY_HATCH, 0.7, Spot::Hatch),
            (false, Place::Street) if run.way_up(r) && man.at.y > 2.5 => (vec2(-0.2, world.tunnel_end()), 0.3, Spot::TunnelEnd),
            (false, Place::Street) => (LADDER, 0.8, Spot::Ladder),
        };
        let at_it = world.spot().is_some_and(|(at, _)| at == spot);
        if at_it {
            if taps {
                hold(input, USE);
                self.done.push(spot);
            }
        } else if self.goes(world, to, near, input) {
            // Another thing is nearer: he goes right up to this one.
            self.goes(world, to, 0.35, input);
        }
    }

    fn fights(&mut self, world: &World, input: &mut Input) {
        let Some(brawl) = &world.brawl else { return };
        match brawl.does {
            // He is a little late with it, as a person is.
            His::Winds => hold(input, BLOCK),
            His::Covers if world.tick.is_multiple_of(20) => hold(input, SHOVE),
            _ if world.tick.is_multiple_of(24) => hold(input, SWIPE),
            _ => {}
        }
    }

    /// Where he is on his way to, for whoever wonders why he is not there.
    pub fn aims(&self) -> (Option<Vec2>, usize, Option<Vec2>) {
        (self.to, self.path.len(), self.path.first().copied())
    }

    /// Whether the game waits for nobody any more: the run is over.
    pub fn over(world: &World) -> bool {
        matches!(world.scene, Scene::Card(Card::End { .. }))
    }
}
