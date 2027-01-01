//! Players made of code for the fight test: one who only mashes, and some who watch. They see
//! what a person sees, the picture and its glints, a while after it is there, and press buttons.
#![allow(dead_code)]

use engine::prelude::*;
use mole::fight::foe::Does;
use mole::fight::him::Act as Doing;
use mole::fight::numbers::{Arm, Tuning};
use mole::fight::{ARM, BLOCK, DODGE, Fight, Phase, SWIPE, UNDER};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Goes up to the nearest and presses claw, claw, claw.
    Mashes,
    /// Holds block, and claws between blows.
    Hides,
    /// New to it: slow to see, and wrong one time in four.
    Learns,
    /// Watches, answers, and uses what he has.
    Watches,
    /// Quick, and seldom wrong.
    Knows,
}

pub const KINDS: [Kind; 5] = [Kind::Mashes, Kind::Hides, Kind::Learns, Kind::Watches, Kind::Knows];

/// How one of them does: how long he takes to see a thing, in seconds, how much longer now and
/// then, how often he takes one glint for the other or for nothing, and how often he waits for the last
/// moment.
struct Hand {
    sees: f32,
    later: f32,
    wrong: f32,
    fine: f32,
}

pub struct Player {
    kind: Kind,
    rng: Rng,
    /// What he made of the blow that is on its way: whose it is, when he acts on it, and how.
    plan: Option<(usize, f32, Plan)>,
    watched: [f32; 2],
    presses: f32,
    clock: f32,
    opens: f32,
    /// He holds the fist back until then.
    holds: f32,
    uses: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Plan {
    Block,
    Dodge,
    Nothing,
}

impl Player {
    pub fn new(kind: Kind, seed: u64) -> Player {
        Player { kind, rng: Rng::new(seed ^ 0x5eed), plan: None, watched: [9.0; 2], presses: 0.0, clock: 0.0, opens: 0.0, holds: 0.0, uses: 0.0 }
    }

    fn hand(&self) -> Hand {
        match self.kind {
            Kind::Learns => Hand { sees: 0.33, later: 0.16, wrong: 0.26, fine: 0.1 },
            Kind::Watches => Hand { sees: 0.27, later: 0.1, wrong: 0.1, fine: 0.3 },
            _ => Hand { sees: 0.22, later: 0.06, wrong: 0.03, fine: 0.6 },
        }
    }

    pub fn input(&mut self, fight: &Fight) -> Input {
        self.clock += DT;
        let mut input = Input::NONE;
        if fight.phase != Phase::Fights {
            return input;
        }
        let me = &fight.him.man;
        let near = (0..fight.foes.len()).filter(|&k| fight.foes[k].stands()).min_by(|&a, &b| fight.foes[a].at.distance(me.at).total_cmp(&fight.foes[b].at.distance(me.at)));
        let Some(near) = near else { return input };
        match self.kind {
            Kind::Mashes => {
                self.goes(&mut input, fight, fight.foes[near].at, 1.3);
                self.every(0.17, |on| if on { input = input.holding(SWIPE) });
                input
            }
            Kind::Hides => {
                let safe = !fight.foes.iter().any(|foe| matches!(foe.does, Does::Comes { .. }) || foe.strikes());
                self.goes(&mut input, fight, fight.foes[near].at, 1.5);
                if safe { self.every(0.3, |on| if on { input = input.holding(SWIPE) }) } else { input = input.holding(BLOCK) }
                input
            }
            _ => self.watches(fight, near),
        }
    }

    /// Presses for a step, once in so many seconds.
    fn every(&mut self, seconds: f32, mut then: impl FnMut(bool)) {
        self.presses -= DT;
        let on = self.presses <= 0.0;
        if on {
            self.presses = seconds;
        }
        then(on);
    }

    /// Holds the stick toward a place, until he is `near` to it.
    fn goes(&self, input: &mut Input, fight: &Fight, to: Vec2, near: f32) {
        let me = &fight.him.man;
        if to.distance(me.at) > near {
            self.points(input, fight, (to - me.at).normalized());
        }
    }

    /// The stick goes where a way in the street is on the picture, to the nearest eighth.
    fn points(&self, input: &mut Input, fight: &Fight, way: Vec2) {
        let ahead = Vec2::from_angle(fight.him.man.yaw);
        let (x, y) = (way.dot(ahead.perpendicular()), way.dot(ahead));
        (input.right, input.left, input.up, input.down) = (x > 0.38, x < -0.38, y > 0.38, y < -0.38);
    }

    fn watches(&mut self, fight: &Fight, near: usize) -> Input {
        let hand = self.hand();
        let mut input = Input::NONE;
        let (him, me) = (&fight.him, fight.him.man.at);
        let t = &fight.tuning;
        // What is coming, seen a while after it began.
        for k in 0..fight.foes.len() {
            let foe = &fight.foes[k];
            let Does::Winds { blow } = foe.does else { continue };
            if self.plan.is_some_and(|(who, ..)| who == k) || foe.time > 0.05 {
                continue;
            }
            let own = fight.kind(k).blows[blow];
            let sees = self.clock + hand.sees + hand.later * self.rng.f32();
            let lands = self.clock + foe.ends + if own.kind == mole::moves::fight::Kind::Barge { 0.3 } else { own.lands };
            let right = if own.red { Plan::Dodge } else { Plan::Block };
            let plan = if !self.rng.chance(hand.wrong) {
                right
            } else if self.rng.chance(0.5) {
                Plan::Nothing
            } else if own.red {
                Plan::Block
            } else {
                Plan::Dodge
            };
            // He waits with it: a dodge for the last moment, more or less, and a block if he dares.
            let waits = match plan {
                Plan::Dodge => lands - 0.2 - 0.1 * self.rng.f32(),
                Plan::Block if self.rng.chance(hand.fine) => lands - 0.04 - 0.16 * self.rng.f32(),
                _ => sees,
            };
            self.plan = Some((k, waits.max(sees), plan));
        }
        if let Some((k, when, plan)) = self.plan {
            let foe = &fight.foes[k];
            if !foe.strikes() {
                self.plan = None;
                self.opens = self.clock + hand.sees;
            } else if self.clock >= when {
                match plan {
                    Plan::Block => return input.holding(BLOCK),
                    Plan::Dodge => {
                        let off = (me - foe.at).normalized();
                        let way = if self.rng.chance(0.5) { off.perpendicular() } else { off.perpendicular() * -1.0 };
                        self.points(&mut input, fight, way);
                        if !matches!(him.act, Doing::Springs { .. }) {
                            input = input.holding(DODGE);
                        }
                        self.plan = Some((k, when, Plan::Nothing));
                        return input;
                    }
                    Plan::Nothing => {}
                }
            } else if matches!(him.act, Doing::Free) && foe.at.distance(me) < 3.0 {
                // He sees it coming and holds still for it.
                return input;
            }
        }
        // He has one by the collar.
        if let Doing::Has { left, rips, .. } = him.act {
            if rips > 0 && left > 0.9 {
                self.every(0.3, |on| if on { input = input.holding(SWIPE) });
                return input;
            }
            let other = (0..fight.foes.len()).find(|&k| fight.foes[k].stands() && fight.foes[k].does != Does::Held);
            let goal = other.map(|k| fight.foes[k].at).into_iter().chain(fight.things.iter().filter(|thing| !thing.broken).map(|thing| thing.at)).min_by(|a, b| a.distance(me).total_cmp(&b.distance(me)));
            if let Some(goal) = goal {
                self.points(&mut input, fight, (goal - me).normalized());
            }
            self.every(0.25, |on| if on { input = input.holding(ARM) });
            return input;
        }
        if matches!(him.act, Doing::Draws) {
            return if self.clock < self.holds { input.holding(ARM) } else { input };
        }
        if him.act == Doing::Under {
            let goal = fight.foes[near].at;
            self.goes(&mut input, fight, goal, 0.2);
            if goal.distance(me) < t.under.reach * 0.8 {
                self.every(0.2, |on| if on { input = input.holding(UNDER) });
            }
            return input;
        }
        // One that is open is torn.
        if let Some((who, _)) = him.edge {
            self.goes(&mut input, fight, fight.foes[who].at, 1.0);
            if self.clock > self.opens {
                self.every(0.2, |on| if on { input = input.holding(SWIPE) });
            }
            return input;
        }
        let foe = &fight.foes[near];
        let far = foe.at.distance(me);
        let tired = him.winded || him.breath < 32.0;
        if tired {
            // He goes back, and gets his breath.
            self.points(&mut input, fight, (me - foe.at).normalized());
            return input;
        }
        // Now and then he goes under, when neither is near.
        if self.clock > self.uses && far > 2.0 && him.bars[2] < 12.0 && self.rng.chance(0.004) {
            self.uses = self.clock + 18.0;
            return input.holding(UNDER);
        }
        // What a raised guard asks for, and a man who only stands there.
        let arm = match him.arm {
            Arm::Hand => t.hand.reach + 0.8,
            Arm::Hook => t.hook.reach,
            Arm::Metal => 2.4,
        };
        let covers = foe.does == Does::Covers && foe.time > hand.sees;
        if far < arm && (covers || foe.wise <= 0.0 && self.rng.chance(0.012)) && self.clock > self.uses - 15.0 {
            self.holds = self.clock + t.metal.least + 0.05 + 0.35 * self.rng.f32();
            self.every(0.2, |on| if on { input = input.holding(ARM) });
            return input;
        }
        self.goes(&mut input, fight, foe.at, 1.7);
        // Two claws and a look, or three at one who reels.
        let n = if let Doing::Claws { n, .. } = him.act { n + 1 } else { 0 };
        let goes_on = n == 0 || n == 1 || matches!(foe.does, Does::Reels | Does::Opens | Does::Stuck);
        if far < 2.2 && !covers && goes_on && !foe.strikes() {
            self.every(0.3, |on| if on { input = input.holding(SWIPE) });
        }
        input
    }
}

/// What came of a try.
#[derive(Clone, Copy, Debug)]
pub struct End {
    pub won: bool,
    pub time: f32,
    pub wounds: f32,
    pub score: mole::fight::Score,
}

/// A try played to its end, or for two minutes, which is no win.
pub fn plays(kind: Kind, seed: u64, tuning: Tuning) -> End {
    let mut fight = Fight::new(seed, tuning);
    let mut player = Player::new(kind, seed);
    let mut events = Vec::new();
    for _ in 0..60 * 150 {
        let input = player.input(&fight);
        events.clear();
        fight.step(&input, &mut events);
        if fight.phase != Phase::Fights {
            break;
        }
    }
    End { won: matches!(fight.phase, Phase::Won { .. }), time: fight.score.time, wounds: fight.him.bars[1], score: fight.score }
}
