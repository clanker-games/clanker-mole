//! What he does: his claws, his guard, his left arm, and the way under the street. Presses are
//! kept for a moment, so one that comes a little early is done as soon as it can be.

use engine::people::Fall;
use engine::prelude::*;
use serde::{Deserialize, Serialize};

use super::foe::{Does, How, Met};
use super::numbers::{Arm, Begin, Tuning};
use super::site::Site;
use super::{ARM, BLOCK, DODGE, Event, Fight, HURRY, Phase, PuffKind, SWIPE, UNDER, turned};
use crate::man::{Man, wrapped};
use crate::moves::{self, Body};
use crate::place::{M, Place};
use crate::rules::{Run, Slot};
use crate::steps::Feet;

/// The bars, by their places in [`Him::bars`].
pub const ANGER: usize = 0;
pub const WOUNDS: usize = 1;
pub const FATIGUE: usize = 2;
pub const GLOOM: usize = 3;

/// What he is at.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Act {
    /// On his feet, his guard up or down.
    Free,
    /// Claws: which of the row it is, how far he goes with it, and whether it has landed.
    Claws { n: usize, far: f32, landed: bool },
    /// The answer to an opening.
    Rips { far: f32, landed: bool },
    Rebounds,
    Springs { way: Vec2, slipped: bool },
    Grabs { far: f32, landed: bool },
    /// He has one by the collar: how long, what is left of his claws for it, and the seconds
    /// since they began to go.
    Has { who: usize, left: f32, rips: u8, rip: Option<f32> },
    Hurls { who: Option<usize>, way: Vec2 },
    Hooks { far: f32, landed: bool },
    Yanks,
    /// The metal hand is drawn back, and then goes: with so much of its weight.
    Draws,
    Fist { far: f32, much: f32, landed: bool },
    Sinks,
    Under,
    Bursts { pulled: bool },
    /// On the ladder of his den, on his way `down` or up.
    Climbs { down: bool },
    Hurt { from: f32, ends: f32 },
    Broken,
    Down,
}

/// What he was told to do and has not done yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Want {
    Claw,
    Arm,
    Dodge,
    Under,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Him {
    /// Where he is, how he is held, and the eye behind him.
    pub man: Man,
    /// The height of the ground he is on.
    pub on: f32,
    /// What his body is, for the picture.
    pub run: Run,
    pub arm: Arm,
    pub act: Act,
    pub time: f32,
    pub wants: Option<(Want, f32)>,
    /// Anger, wounds, fatigue and gloom, and the seconds of wrath that are left.
    pub bars: [f32; 4],
    pub wrath: f32,
    pub breath: f32,
    /// The seconds since breath was last spent, and whether he has to get it back first.
    pub rested: f32,
    pub winded: bool,
    /// His guard: how far it is up, the seconds since it went up, those it had been down before,
    /// and those since a blow met it.
    pub guard: f32,
    pub blocks: bool,
    pub raised: f32,
    pub lowered: f32,
    pub struck: f32,
    /// How far he goes about as one who expects a blow.
    pub wary: f32,
    /// One of them is open to him, for so long.
    pub edge: Option<(usize, f32)>,
    /// The last way the stick pointed in the street, if it does.
    pub points: Option<Vec2>,
    pub feet: Feet,
}

impl Him {
    pub fn new(set: &Begin, t: &Tuning, at: Vec2, faces: f32) -> Him {
        Him::placed(set, t, at.at_height(Place::Street.floor(at)), faces)
    }

    pub fn placed(set: &Begin, t: &Tuning, place: Vec3, faces: f32) -> Him {
        let mut man = Man::new(Place::Street, place.ground(), faces);
        if place.z != Place::Street.floor(place.ground()) {
            man.stands_on(place.z);
        }
        (man.back, man.pitch) = (t.eye.back, 0.13);
        let full = t.bars.full;
        let mut him = Him {
            man,
            on: place.z,
            run: Run::new(&crate::Tuning::default().rules, &[]),
            arm: set.arm,
            act: Act::Free,
            time: 0.0,
            wants: None,
            bars: [set.anger, set.wounds, set.fatigue, set.gloom].map(|bar| bar.clamp(0.0, full)),
            wrath: 0.0,
            breath: 0.0,
            rested: 9.0,
            winded: false,
            guard: 0.0,
            blocks: false,
            raised: 9.0,
            lowered: 9.0,
            struck: 9.0,
            wary: 0.0,
            edge: None,
            points: None,
            feet: Feet::default(),
        };
        // One who would be dead as it begins has a breath of life.
        him.bars[WOUNDS] = him.bars[WOUNDS].min(full - 1.0);
        him.breath = him.most(t);
        him.changes(set.arm);
        him
    }

    /// Another arm, if he is at nothing. Says whether it is a change.
    pub fn changes(&mut self, arm: Arm) -> bool {
        let new = self.arm != arm;
        self.arm = arm;
        (self.run.empty, self.run.stub, self.run.parts) = match arm {
            Arm::Hand => (None, false, Vec::new()),
            Arm::Hook => (Some(Slot::Hand), true, Vec::new()),
            Arm::Metal => (None, false, vec![Slot::Hand]),
        };
        self.man.is_made(&self.run);
        new
    }

    /// How full a bar is, 0 to 1.
    pub fn share(&self, bar: usize, t: &Tuning) -> f32 {
        if bar == ANGER && self.wrath > 0.0 { 1.0 } else { (self.bars[bar] / t.bars.full).clamp(0.0, 1.0) }
    }

    /// The most breath he can have.
    pub fn most(&self, t: &Tuning) -> f32 {
        t.him.breath * (1.0 - t.bars.fatigue_breath * self.share(FATIGUE, t))
    }

    pub fn begins(&mut self, act: Act) {
        (self.act, self.time) = (act, 0.0);
    }

    pub fn body(&self) -> Body {
        self.man.body()
    }

    /// How much harder he hits for his anger.
    pub fn harm(&self, t: &Tuning) -> f32 {
        1.0 + t.bars.anger_harm * self.share(ANGER, t) + if self.wrath > 0.0 { t.bars.wrath_harm } else { 0.0 }
    }

    /// How much weight is behind a throw, a pull or the fist.
    pub fn weight(&self, t: &Tuning) -> f32 {
        1.0 + t.bars.fatigue_weight * self.share(FATIGUE, t)
    }

    /// How late a block may be to throw one open, in seconds.
    pub fn perfect(&self, t: &Tuning) -> f32 {
        t.him.perfect * (1.0 - t.bars.anger_late * self.share(ANGER, t)) * (1.0 + t.bars.wounds_edge * self.share(WOUNDS, t))
    }

    /// Whether nothing can hit him.
    pub fn safe(&self, t: &Tuning) -> bool {
        match self.act {
            Act::Springs { .. } => (0.03..0.03 + t.him.dodge_safe).contains(&self.time),
            Act::Sinks => self.time > t.under.sinks * 0.7,
            Act::Under | Act::Bursts { .. } | Act::Down | Act::Climbs { .. } => true,
            _ => false,
        }
    }

    /// Whether a blow goes on through a light one of theirs.
    fn steady(&self, t: &Tuning) -> bool {
        let swings = matches!(self.act, Act::Claws { .. } | Act::Rips { .. } | Act::Hooks { .. } | Act::Grabs { .. });
        matches!(self.act, Act::Draws | Act::Fist { .. } | Act::Hurls { .. }) || swings && (self.wrath > 0.0 || self.share(ANGER, t) >= t.bars.anger_steady)
    }
}

impl Fight {
    /// Takes in what was pressed, also while the picture stands still for a hit.
    pub fn him_wants(&mut self, pressed: &Input) {
        let want = [(SWIPE, Want::Claw), (ARM, Want::Arm), (DODGE, Want::Dodge), (UNDER, Want::Under)].into_iter().find(|(act, _)| pressed.held(*act));
        if let Some((_, want)) = want {
            self.him.wants = Some((want, 0.0));
        }
    }

    /// Moves a bar, unless it is set to stand still.
    pub fn moves_bar(&mut self, bar: usize, by: f32, events: &mut Vec<Event>) {
        if bar != WOUNDS && !self.set.moves || bar == ANGER && self.him.wrath > 0.0 {
            return;
        }
        let full = self.tuning.bars.full;
        let at = &mut self.him.bars[bar];
        *at = (*at + by).clamp(0.0, full);
        if bar == ANGER && *at >= full {
            self.him.wrath = self.tuning.bars.wrath;
            self.tells_once("wrath", "WRATH: nothing stops you now, and you can't block.");
            events.push(Event::Wrath);
        }
    }

    fn spends(&mut self, breath: f32, events: &mut Vec<Event>) {
        self.him.breath -= breath;
        self.him.rested = 0.0;
        if self.him.breath <= 0.0 && !self.him.winded {
            (self.him.breath, self.him.winded) = (0.0, true);
            events.push(Event::Gasps);
            self.moves_bar(FATIGUE, self.tuning.bars.fatigue_winded, events);
        }
    }

    /// Who he means: the one most nearly where the stick or the eye points, and near.
    pub fn target(&self, reach: f32) -> Option<usize> {
        let me = &self.him.man;
        let way = self.him.points.map_or(me.yaw, |way| way.angle());
        let sure = if self.him.points.is_some() { 1.0 } else { 0.55 };
        let worth = |foe: &super::foe::Foe| {
            let to = foe.at - me.at;
            let off = wrapped(to.angle() - way).abs();
            to.length() + off * 1.5 * sure
        };
        let near = self.foes.iter().enumerate().filter(|(k, foe)| foe.stands() && self.level(*k) && foe.at.distance(me.at) < reach);
        near.min_by(|(_, a), (_, b)| worth(a).total_cmp(&worth(b))).map(|(k, _)| k)
    }

    /// Turns him to one at once, or nearly, and says how far he may go to be within `reach`.
    fn goes_for(&mut self, who: Option<usize>, reach: f32, lunge: f32) -> f32 {
        let man = &mut self.him.man;
        let Some(who) = who else {
            let way = self.him.points.map_or(man.yaw, |way| way.angle());
            man.faces = turned(man.faces, way, 1.0, 1.6);
            return 0.3;
        };
        let to = self.foes[who].at - man.at;
        man.faces = turned(man.faces, to.angle(), 1.0, 2.4);
        (to.length() - reach * 0.66).clamp(0.05, lunge)
    }

    pub fn him_steps(&mut self, input: &Input, events: &mut Vec<Event>) {
        let t = self.tuning.clone();
        let him = &mut self.him;
        him.time += DT;
        him.struck += DT;
        him.rested += DT;
        if let Some((_, age)) = &mut him.wants {
            *age += DT;
            if *age > t.him.keeps {
                him.wants = None;
            }
        }
        if let Some((who, left)) = &mut him.edge {
            *left -= DT;
            if *left <= 0.0 || !self.foes.get(*who).is_some_and(|foe| foe.stands()) {
                him.edge = None;
            }
        }
        // His breath comes back, slowly under a guard and for one who has given up.
        if him.rested > t.him.breath_rest {
            let slow = (1.0 - t.bars.gloom_breath * him.share(GLOOM, &t)) * if him.blocks { 0.4 } else { 1.0 };
            him.breath += t.him.breath_back * slow * DT;
        }
        him.breath = him.breath.min(him.most(&t));
        if him.winded && him.breath >= t.him.winded.min(him.most(&t)) {
            him.winded = false;
        }
        if him.wrath > 0.0 {
            him.wrath -= DT;
            if him.wrath <= 0.0 && self.set.moves {
                him.bars[ANGER] = t.bars.wrath_ends;
            } else if him.wrath <= 0.0 {
                him.bars[ANGER] = him.bars[ANGER].min(t.bars.full - 1.0);
            }
        } else if him.struck > 3.0 && self.set.moves && self.phase == Phase::Fights {
            him.bars[ANGER] = (him.bars[ANGER] - t.bars.anger_cools * DT).max(0.0);
        }

        // Where the stick points, as the eye sees it.
        let ahead = Vec2::from_angle(him.man.yaw);
        let to = ahead * -input.axis_y() + ahead.perpendicular() * input.axis_x();
        him.points = (to.length() > 0.1).then(|| to.normalized());

        self.guards(input, &t);
        self.acts(input, events, &t);
    }

    /// His guard goes up and comes down.
    fn guards(&mut self, input: &Input, t: &Tuning) {
        let him = &mut self.him;
        let free = matches!(him.act, Act::Free) || matches!(him.act, Act::Claws { landed: true, .. }) && him.time > 0.28;
        let blocks = input.held(BLOCK) && free && him.wrath <= 0.0 && self.phase == Phase::Fights;
        if blocks && !matches!(him.act, Act::Free) {
            him.begins(Act::Free);
        }
        if blocks && !him.blocks {
            him.raised = if him.lowered >= t.him.perfect_rest { 0.0 } else { 9.0 };
        } else if blocks {
            him.raised += DT;
            him.lowered = 0.0;
        } else {
            him.lowered += DT;
        }
        him.blocks = blocks;
        let to = if blocks { 1.0 } else { 0.0 };
        him.guard += (to - him.guard) * 0.34;
    }

    fn acts(&mut self, input: &Input, events: &mut Vec<Event>, t: &Tuning) {
        self.begins_next(events, t);
        let time = self.him.time;
        let was = time - DT;
        let just = |at: f32| time >= at && was < at;
        match self.him.act {
            Act::Free => self.walks(input, t),
            Act::Claws { n, far, landed } => {
                let claw = t.him.claws[n];
                self.leans_in(far, claw.lands);
                if !landed && just(claw.lands) {
                    self.him.act = Act::Claws { n, far, landed: true };
                    self.claws_land(n, claw.harm, events, t);
                }
                if time > claw.ends && matches!(self.him.act, Act::Claws { .. }) {
                    self.him.begins(Act::Free);
                }
            }
            Act::Rips { far, landed } => {
                let rip = t.him.rip;
                self.leans_in(far, rip.lands);
                if !landed && just(rip.lands) {
                    self.him.act = Act::Rips { far, landed: true };
                    if let Some(k) = self.before(t.him.reach + 0.35, 1.1).first().copied() {
                        let harm = rip.harm * (1.0 + t.bars.wounds_harm * self.him.share(WOUNDS, t)) * self.him.harm(t);
                        let at = self.foes[k].at;
                        self.hurts_foe(k, harm, How::Rip, events);
                        events.push(Event::Rips { at: self.heard(at, self.him.on, 1.2) });
                        self.jolts(8.0, 0.8);
                    }
                }
                if time > rip.ends {
                    self.him.begins(Act::Free);
                }
            }
            Act::Rebounds => {
                if time > t.him.rebound {
                    self.him.begins(Act::Free);
                }
            }
            Act::Springs { way, .. } => {
                let (ends, far) = (t.him.dodge_time, self.dodges_far(t));
                let gone = |time: f32| {
                    let x = (time / (ends * 0.82)).clamp(0.0, 1.0);
                    1.0 - (1.0 - x) * (1.0 - x)
                };
                let by = way * (far * (gone(time) - gone(was)));
                self.him.man.at = self.go(self.him.man.at, self.him.on, by);
                if time > ends {
                    self.him.begins(Act::Free);
                }
            }
            Act::Grabs { far, landed } => {
                self.leans_in(far, t.hand.lands);
                if !landed && just(t.hand.lands) {
                    self.him.act = Act::Grabs { far, landed: true };
                    if let Some(k) = self.before(t.hand.reach, 0.9).first().copied() {
                        self.takes_hold(k, events, t);
                    }
                }
                if time > t.hand.ends && matches!(self.him.act, Act::Grabs { .. }) {
                    self.him.begins(Act::Free);
                }
            }
            Act::Has { .. } => self.holds(events, t),
            Act::Hurls { who, way } => {
                if let Some(k) = who {
                    // He goes round with the arm until it lets him go.
                    let share = (time / 0.24).clamp(0.0, 1.0);
                    self.him.man.faces = turned(self.him.man.faces, way.angle(), 0.3, 0.3);
                    let at = self.him.man.at + Vec2::from_angle(self.him.man.faces) * (0.72 + 0.16 * share);
                    self.foes[k].at = if self.open(at, self.foes[k].on) { at } else { self.foes[k].at };
                    if time >= 0.24 {
                        let fast = t.hand.throw * self.him.weight(t) / self.kind(k).weight;
                        self.him.act = Act::Hurls { who: None, way };
                        self.score.thrown += 1;
                        self.is_thrown(k, way * fast, 2.1, events);
                        events.push(Event::Throws);
                    }
                }
                if time > 0.62 {
                    self.him.begins(Act::Free);
                }
            }
            Act::Hooks { far, landed } => {
                self.leans_in(far, t.hook.lands);
                if !landed && just(t.hook.lands) {
                    self.him.act = Act::Hooks { far, landed: true };
                    if let Some(k) = self.before(t.hook.reach - far * 0.5, 0.5).first().copied() {
                        self.hook_catches(k, events, t);
                    }
                }
                if time > t.hook.ends && matches!(self.him.act, Act::Hooks { .. }) {
                    self.him.begins(Act::Free);
                }
            }
            Act::Yanks => {
                if time > 0.5 {
                    self.him.begins(Act::Free);
                }
            }
            Act::Draws => {
                // He may turn and creep with it.
                let (who, man) = (self.target(5.0), &self.him.man);
                let to = who.map_or(man.yaw, |k| (self.foes[k].at - man.at).angle());
                self.him.man.faces = turned(man.faces, to, 0.14, 0.09);
                let pace = self.him.points.unwrap_or(Vec2::ZERO) * 0.9;
                self.heads(pace, 0.12);
                if time >= t.metal.least && !input.held(ARM) || time > t.metal.most {
                    let much = ((time - t.metal.least) / (t.metal.full - t.metal.least)).clamp(0.0, 1.0);
                    let who = self.target(t.metal.reach + 1.4);
                    let far = self.goes_for(who, t.metal.reach, 0.8 + 0.5 * much);
                    self.him.begins(Act::Fist { far, much, landed: false });
                    events.push(Event::Swings);
                }
            }
            Act::Fist { far, much, landed } => {
                self.leans_in(far, t.metal.lands);
                if !landed && just(t.metal.lands) {
                    self.him.act = Act::Fist { far, much, landed: true };
                    let harm = (t.metal.harm + (t.metal.harm_full - t.metal.harm) * much) * self.him.harm(t) * self.him.weight(t);
                    if let Some(k) = self.before(t.metal.reach, 0.8).first().copied() {
                        let at = self.foes[k].at;
                        let way = (at - self.him.man.at).normalized();
                        self.hurts_foe(k, harm, How::Fist, events);
                        if self.foes[k].lives() {
                            self.is_thrown(k, way * (t.metal.throw * (0.6 + 0.4 * much) * self.him.weight(t) / self.kind(k).weight), 1.7, events);
                        }
                        events.push(Event::Fist { at: self.heard(at, self.him.on, 1.1) });
                        self.jolts(8.0 + 4.0 * much, 0.9 + 0.3 * much);
                    }
                }
                if time > t.metal.ends {
                    self.him.begins(Act::Free);
                }
            }
            Act::Sinks => {
                self.him.man.up = -2.1 * (time / t.under.sinks).clamp(0.0, 1.0).powi(2);
                if self.tick.is_multiple_of(5) {
                    self.dirt(0.35);
                }
                if time > t.under.sinks {
                    self.him.begins(Act::Under);
                }
            }
            Act::Under => self.goes_under(events, t),
            Act::Bursts { .. } => {
                self.him.man.up = -2.1 * (1.0 - time / 0.2).clamp(0.0, 1.0);
                if time > 0.5 {
                    self.him.begins(Act::Free);
                }
            }
            Act::Hurt { ends, .. } => {
                let back = Vec2::from_angle(self.him.man.faces) * -0.3;
                let gone = |time: f32| (time / 0.2).clamp(0.0, 1.0);
                self.him.man.at = self.go(self.him.man.at, self.him.on, back * (gone(time) - gone(was)));
                if time > ends {
                    self.him.begins(Act::Free);
                }
            }
            Act::Broken => {
                if time > t.him.broken {
                    self.him.begins(Act::Free);
                }
            }
            Act::Climbs { down } => self.climbs(down),
            Act::Down => {}
        }
    }

    /// Whether what he is at lets him go on to another thing, and what.
    fn begins_next(&mut self, events: &mut Vec<Event>, t: &Tuning) {
        let Some((want, _)) = self.him.wants else { return };
        let (act, time) = (self.him.act, self.him.time);
        let quits = |lands: f32| time < lands * 0.5 || time > lands + 0.07;
        let can = match act {
            Act::Free => true,
            Act::Claws { n, .. } => {
                let claw = t.him.claws[n];
                match want {
                    Want::Claw => time >= claw.next,
                    Want::Dodge => quits(claw.lands),
                    _ => time > claw.lands + 0.1,
                }
            }
            Act::Rips { .. } => time > t.him.rip.lands + 0.2,
            Act::Springs { .. } => time > t.him.dodge_time * if want == Want::Dodge { 1.0 } else { 0.8 },
            Act::Grabs { .. } => want == Want::Dodge && quits(t.hand.lands),
            Act::Hooks { .. } => want == Want::Dodge && quits(t.hook.lands) || time > t.hook.lands + 0.28,
            Act::Yanks => time > 0.34,
            Act::Has { .. } => true,
            Act::Draws => want == Want::Dodge,
            Act::Fist { .. } => time > t.metal.lands + 0.34,
            Act::Hurls { who, .. } => who.is_none() && time > 0.42,
            Act::Under => matches!(want, Want::Under | Want::Claw | Want::Arm) && time > 0.15,
            Act::Bursts { .. } => time > 0.32,
            Act::Hurt { ends, .. } => want == Want::Dodge && time > ends * 0.62,
            Act::Rebounds => want == Want::Dodge && time > t.him.rebound * 0.7,
            Act::Sinks | Act::Broken | Act::Down | Act::Climbs { .. } => false,
        };
        if !can || matches!(self.phase, Phase::Lost { .. }) {
            return;
        }
        self.him.wants = None;
        if let Act::Has { who, left, rips, rip } = act {
            self.does_with_held(want, (who, left, rips, rip), events, t);
            return;
        }
        if act == Act::Under {
            return self.comes_up(events, t);
        }
        if self.him.winded && want != Want::Claw {
            self.tells_once("breath", "Out of breath. Let go of everything for a moment.");
            events.push(Event::Gasps);
            return;
        }
        match want {
            Want::Claw => self.claws(act, events, t),
            Want::Arm => {
                let (reach, lunge, breath, tires) = match self.him.arm {
                    Arm::Hand => (t.hand.reach, 1.0, t.hand.breath, t.hand.fatigue),
                    Arm::Hook => (t.hook.reach, 0.5, t.hook.breath, t.hook.fatigue),
                    Arm::Metal => (0.0, 0.0, t.metal.breath, t.metal.fatigue),
                };
                self.spends(breath, events);
                self.moves_bar(FATIGUE, tires, events);
                let who = self.target(reach + lunge + 0.6);
                let far = if self.him.arm == Arm::Metal { 0.0 } else { self.goes_for(who, reach, lunge) };
                self.him.begins(match self.him.arm {
                    Arm::Hand => Act::Grabs { far, landed: false },
                    Arm::Hook => Act::Hooks { far, landed: false },
                    Arm::Metal => Act::Draws,
                });
                events.push(if self.him.arm == Arm::Metal { Event::Draws } else { Event::Swings });
            }
            Want::Dodge => {
                self.spends(t.him.dodge_breath, events);
                let way = self.him.points.unwrap_or_else(|| Vec2::from_angle(self.him.man.faces) * -1.0);
                self.him.begins(Act::Springs { way, slipped: false });
                events.push(Event::Springs);
            }
            Want::Under => {
                if !self.site.is_earth(self.him.man.at, self.him.on) {
                    self.tells = Some(("You can't dig through boards and tiles.".into(), 2.0));
                    return;
                }
                if self.him.bars[FATIGUE] >= t.under.tired {
                    self.tells = Some(("Too tired to dig.".into(), 2.5));
                    events.push(Event::Gasps);
                    return;
                }
                self.spends(t.under.breath, events);
                self.moves_bar(FATIGUE, t.under.fatigue, events);
                self.him.begins(Act::Sinks);
                events.push(Event::Sinks);
            }
        }
    }

    fn claws(&mut self, was: Act, events: &mut Vec<Event>, t: &Tuning) {
        // One who is open is torn, if he is near enough.
        if let Some((who, _)) = self.him.edge
            && self.foes[who].at.distance(self.him.man.at) < 3.1
        {
            let far = self.goes_for(Some(who), t.him.reach, 1.9);
            self.him.edge = None;
            self.him.begins(Act::Rips { far, landed: false });
            events.push(Event::Swings);
            return;
        }
        if self.him.winded {
            events.push(Event::Gasps);
            return;
        }
        let n = match was {
            Act::Claws { n, .. } if n + 1 < t.him.claws.len() => n + 1,
            _ => 0,
        };
        self.spends(t.him.claws[n].breath, events);
        let who = self.target(t.him.reach + t.him.lunge + 0.4);
        let far = self.goes_for(who, t.him.reach, t.him.lunge);
        self.him.begins(Act::Claws { n, far, landed: false });
        events.push(Event::Swings);
        if let Some(k) = who {
            self.sees_claws(k, events);
        }
    }

    /// Those before him within `reach`, the nearest to where he faces first.
    fn before(&self, reach: f32, wide: f32) -> Vec<usize> {
        let man = &self.him.man;
        let off = |foe: &super::foe::Foe| wrapped((foe.at - man.at).angle() - man.faces).abs();
        let mut all: Vec<usize> = (0..self.foes.len()).filter(|&k| self.foes[k].stands() && self.level(k) && self.foes[k].at.distance(man.at) <= reach && (off(&self.foes[k]) < wide || self.foes[k].at.distance(man.at) < 0.5)).collect();
        all.sort_by(|&a, &b| off(&self.foes[a]).total_cmp(&off(&self.foes[b])));
        all
    }

    fn claws_land(&mut self, n: usize, harm: f32, events: &mut Vec<Event>, t: &Tuning) {
        let all = self.before(t.him.reach, if n == 2 { 1.1 } else { 0.9 });
        let harm = harm * self.him.harm(t);
        let mut met = false;
        for (order, k) in all.into_iter().enumerate() {
            if order > 0 && n < 2 {
                break;
            }
            let at = self.foes[k].at;
            match self.hurts_foe(k, harm, How::Claw { last: n == 2 }, events) {
                Met::Guard => {
                    self.him.begins(Act::Rebounds);
                    events.push(Event::Guarded { at: self.heard(at, self.him.on, 1.3) });
                    self.jolts(4.0, 0.35);
                    let beats = match self.him.arm {
                        Arm::Hand => "{arm} takes a man by the collar, guard or not.",
                        Arm::Hook => "{arm} tears his guard down.",
                        Arm::Metal => "Hold {arm} and let go: the fist goes through a guard.",
                    };
                    self.tells_once("guard", &format!("He covers. {beats}"));
                }
                Met::Hit => {
                    met = true;
                    events.push(Event::Claws { at: self.heard(at, self.him.on, 1.2) });
                }
                Met::Nothing => {}
            }
        }
        if met {
            self.moves_bar(ANGER, t.bars.anger_strikes, events);
            self.jolts(if n == 2 { 5.0 } else { 3.0 }, if n == 2 { 0.5 } else { 0.25 });
        }
    }

    /// Goes ahead with a blow, and stops at one who stands there.
    fn leans_in(&mut self, far: f32, lands: f32) {
        let blow = moves::Blow { lands, ends: 1.0, far };
        let by = blow.gone(self.him.time) - blow.gone(self.him.time - DT);
        let man = &self.him.man;
        let to = self.go(man.at, self.him.on, Vec2::from_angle(man.faces) * by);
        let near = self.foes.iter().any(|foe| foe.stands() && foe.at.distance(to) < 0.74 && foe.at.distance(to) < foe.at.distance(man.at));
        if !near {
            self.him.man.at = to;
        }
    }

    fn dodges_far(&self, t: &Tuning) -> f32 {
        t.him.dodge * (1.0 - t.bars.fatigue_dodge * self.him.share(FATIGUE, t)) * if self.him.arm == Arm::Metal { t.metal.dodge } else { 1.0 }
    }

    fn heads(&mut self, to: Vec2, share: f32) {
        let vel = self.him.man.vel + (to - self.him.man.vel) * share;
        let was = self.him.man.at;
        let at = self.go(was, self.him.on, vel * DT);
        self.him.man.at = at;
        self.him.man.vel = if vel.length() < 0.03 { Vec2::ZERO } else { (at - was) * (1.0 / DT) };
    }

    fn walks(&mut self, input: &Input, t: &Tuning) {
        let near = self.target(5.2).filter(|_| !self.inside.calm);
        let runs = input.held(HURRY) && !self.him.blocks && !self.him.winded;
        let him = &self.him;
        let pace = if him.blocks { t.him.blocking } else if runs { t.him.hurry } else { t.him.pace } * (1.0 - t.bars.wounds_slow * him.share(WOUNDS, t));
        let way = him.points.unwrap_or(Vec2::ZERO);
        self.heads(way * pace, 0.26);
        let wary = near.is_some() && !runs || self.him.blocks;
        let him = &mut self.him;
        him.wary += (if wary { 1.0 } else { 0.0 } - him.wary) * 0.12;
        // He looks at one who is near, and else where he goes.
        let comes = self.foes.iter().position(|foe| foe.strikes() && foe.at.distance(him.man.at) < 4.0);
        let to = match comes.filter(|_| him.blocks).or(near).filter(|_| wary) {
            Some(k) => Some((self.foes[k].at - him.man.at).angle()),
            None if way.length() > 0.1 => Some(way.angle()),
            None => him.blocks.then_some(him.man.yaw),
        };
        if let Some(to) = to {
            him.man.faces = turned(him.man.faces, to, if him.blocks { 0.34 } else { 0.2 }, 0.3);
        }
    }

    // ---- his own hand

    fn takes_hold(&mut self, k: usize, events: &mut Vec<Event>, t: &Tuning) {
        let foe = &self.foes[k];
        // One who swings is not to be held, and one who was held knows better.
        let knows = foe.wise > 0.0 && foe.does == Does::Waits;
        if foe.strikes() || knows {
            if knows {
                self.slips_off(k, events);
            }
            return;
        }
        let left = self.kind(k).held * (1.0 - 0.3 * self.him.share(FATIGUE, t)) * if matches!(self.foes[k].does, Does::Opens | Does::Reels) { 1.25 } else { 1.0 };
        self.foes[k].begins(Does::Held, left);
        self.him.begins(Act::Has { who: k, left, rips: t.hand.rips, rip: None });
        events.push(Event::Grabs);
        self.jolts(3.0, 0.2);
        self.tells_once("has", "You have him. {swipe} claws him, {arm} throws him where you point. He takes what the other one swings.");
    }

    /// He has one by the collar, and goes about with him.
    fn holds(&mut self, events: &mut Vec<Event>, t: &Tuning) {
        let Act::Has { who, mut left, rips, mut rip } = self.him.act else { return };
        left -= DT;
        if let Some(since) = &mut rip {
            let was = *since;
            *since += DT;
            if was < 0.22 && *since >= 0.22 {
                let harm = t.hand.rip_harm * self.him.harm(t);
                let at = self.foes[who].at;
                self.hurts_foe(who, harm, How::Held, events);
                events.push(Event::Claws { at: self.heard(at, self.him.on, 1.2) });
                self.moves_bar(ANGER, t.bars.anger_strikes, events);
                self.jolts(4.0, 0.3);
                if !self.foes[who].lives() {
                    return self.him.begins(Act::Free);
                }
            }
            if *since > 0.5 {
                rip = None;
            }
        }
        // The view turns the two of them: he is held out to whoever is before it.
        let other = self.foes.iter().enumerate().find(|(k, foe)| *k != who && foe.stands());
        let man = &self.him.man;
        let to = match other {
            Some((_, foe)) if self.him.points.is_none() && foe.at.distance(man.at) < 5.0 => (foe.at - man.at).angle(),
            _ => man.yaw,
        };
        self.him.man.faces = turned(man.faces, to, 0.1, 0.07);
        let pace = self.him.points.unwrap_or(Vec2::ZERO) * t.hand.pace;
        self.heads(pace, 0.14);
        let man = &self.him.man;
        let at = man.at + Vec2::from_angle(man.faces) * 0.74;
        if self.open(at, self.him.on) {
            self.foes[who].at = at;
        }
        self.foes[who].faces = wrapped(man.faces + std::f32::consts::PI);
        self.him.act = Act::Has { who, left, rips, rip };
        if left <= 0.0 {
            // He tears himself loose, and both go back a step.
            let way = Vec2::from_angle(self.him.man.faces);
            self.foes[who].wise = t.hand.wise;
            self.foes[who].vel = way * 2.4;
            self.foes[who].begins(Does::Reels, 0.35);
            self.him.begins(Act::Hurt { from: 0.0, ends: 0.3 });
        }
    }

    fn does_with_held(&mut self, want: Want, (who, left, rips, rip): (usize, f32, u8, Option<f32>), events: &mut Vec<Event>, t: &Tuning) {
        match want {
            Want::Claw if rip.is_none() && rips > 0 => {
                self.him.act = Act::Has { who, left: left.max(0.5), rips: rips - 1, rip: Some(0.0) };
                events.push(Event::Swings);
            }
            Want::Claw => {}
            Want::Arm | Want::Under => {
                let man = &self.him.man;
                let way = self.him.points.unwrap_or_else(|| Vec2::from_angle(man.faces));
                self.foes[who].wise = t.hand.wise;
                self.him.begins(Act::Hurls { who: Some(who), way });
                events.push(Event::Swings);
            }
            Want::Dodge => {
                self.foes[who].begins(Does::Reels, 0.35);
                self.foes[who].wise = t.hand.wise;
                let way = self.him.points.unwrap_or_else(|| Vec2::from_angle(self.him.man.faces) * -1.0);
                self.him.begins(Act::Springs { way, slipped: false });
                events.push(Event::Springs);
            }
        }
    }

    /// Lets go of whoever he has, since something else has happened to him.
    pub fn lets_go(&mut self) {
        let who = match self.him.act {
            Act::Has { who, .. } | Act::Hurls { who: Some(who), .. } => who,
            _ => return,
        };
        if self.foes[who].does == Does::Held {
            self.foes[who].begins(Does::Reels, 0.3);
        }
    }

    // ---- the hook

    fn hook_catches(&mut self, k: usize, events: &mut Vec<Event>, t: &Tuning) {
        let strong = self.him.weight(t);
        let me = self.him.man.at;
        let way = (self.foes[k].at - me).normalized();
        // A weapon on its way, or held across, is torn out of his hand.
        let caught = self.foes[k].armed && matches!(self.foes[k].does, Does::Winds { .. } | Does::Covers);
        self.hurts_foe(k, t.hook.harm * strong, How::Hook, events);
        events.push(Event::Yanks);
        self.jolts(6.0, 0.5);
        self.him.begins(Act::Yanks);
        if !self.foes[k].lives() {
            return;
        }
        if caught {
            self.disarms(k, way * -2.2);
            self.tells_once("torn", "You tore his weapon away. His fists do half as much.");
        }
        let points = self.him.points.filter(|to| to.dot(way) > -0.15);
        // He comes to him, or goes where the stick points.
        let vel = match points {
            Some(to) => to * (t.hook.pull * strong),
            None => way * -(t.hook.pull * 0.8),
        };
        self.stumbles(k, vel, if points.is_some() { 0.62 } else { 0.3 }, points.is_none().then_some(t.hook.open * strong));
    }

    // ---- the ladder of his den

    /// Gets on it, if he is at nothing else.
    pub fn climbs_on(&mut self, down: bool) -> bool {
        if self.him.act != Act::Free || self.site != Site::House {
            return false;
        }
        self.him.begins(Act::Climbs { down });
        (self.him.wants, self.him.man.vel) = (None, Vec2::ZERO);
        true
    }

    /// From the den's floor to the pavement or back: to the rungs, along them, and off them.
    fn climbs(&mut self, down: bool) {
        use crate::house::ladder::{BOTTOM, FOOT, HIGH, RUNGS, TOP};
        const ON: f32 = 0.45;
        const ALONG: f32 = 2.7;
        let (time, man) = (self.him.time, &mut self.him.man);
        let smooth = |x: f32| x * x * (3.0 - 2.0 * x);
        let (from, to) = if down { (TOP, FOOT) } else { (FOOT, TOP) };
        man.faces = turned(man.faces, BOTTOM.1, 0.2, 0.2);
        man.yaw = wrapped(man.yaw + wrapped(BOTTOM.1 - man.yaw) * 0.04);
        self.him.on = BOTTOM.0;
        let (low, high) = (0.0, HIGH);
        if time < ON {
            let share = smooth(time / ON);
            man.at = from + (RUNGS - from) * share;
            man.up = if down { high - 0.3 * share } else { low };
        } else if time < ON + ALONG {
            let share = (time - ON) / ALONG;
            man.at = RUNGS;
            man.up = if down { (high - 0.3) * (1.0 - share) } else { (high - 0.1) * share };
        } else if time < ON * 2.0 + ALONG {
            let share = smooth((time - ON - ALONG) / ON);
            man.at = RUNGS + (to - RUNGS) * share;
            man.up = if down { low } else { high - 0.1 * (1.0 - share) };
        } else {
            (man.at, man.up) = (to, 0.0);
            self.him.on = if down { BOTTOM.0 } else { BOTTOM.0 + HIGH };
            self.him.man.on = Some(self.him.on);
            let (feet, faces) = (self.him.man.feet(), self.him.man.faces);
            self.him.man.person.put(feet, faces);
            self.him.begins(Act::Free);
        }
    }

    // ---- under the street

    /// Earth comes up over him.
    fn dirt(&mut self, wide: f32) {
        let own = crate::draw::hash(self.tick * 7);
        let off = Vec2::from_angle(own * 6.2) * (wide * crate::draw::hash(self.tick * 7 + 1));
        let at = self.him.man.at + off;
        self.puffs(PuffKind::Dirt, at.at_height(self.site.floor(at, self.him.on)), off);
    }

    fn goes_under(&mut self, events: &mut Vec<Event>, t: &Tuning) {
        self.him.man.up = -2.1;
        let way = self.him.points.unwrap_or(Vec2::ZERO);
        let was = self.him.man.at;
        self.heads(way * t.under.pace, 0.2);
        if !self.site.is_earth(self.him.man.at, self.him.on) {
            (self.him.man.at, self.him.man.vel) = (was, Vec2::ZERO);
        }
        if way.length() > 0.1 {
            self.him.man.faces = turned(self.him.man.faces, way.angle(), 0.2, 0.3);
        }
        if self.tick.is_multiple_of(6) {
            self.dirt(0.3);
        }
        self.tells_once("under", "Get under one of them and press {under} or {swipe}.");
        if self.him.time > t.under.most {
            self.comes_up(events, t);
        }
    }

    fn comes_up(&mut self, events: &mut Vec<Event>, t: &Tuning) {
        self.tells = None;
        let me = self.him.man.at;
        let near = (0..self.foes.len()).filter(|&k| self.foes[k].stands() && self.level(k) && self.foes[k].at.distance(me) < t.under.reach);
        let who = near.min_by(|&a, &b| self.foes[a].at.distance(me).total_cmp(&self.foes[b].at.distance(me)));
        if let Some(k) = who {
            // His legs go out from under him, and the other comes up behind his back.
            let harm = t.under.harm * self.him.weight(t);
            self.foes[k].at = me;
            self.hurts_foe(k, harm, How::Pulled, events);
            if self.foes[k].lives() {
                self.foes[k].begins(Does::Stuck, t.under.stuck);
            }
            let back = Vec2::from_angle(self.foes[k].faces) * -1.0;
            let spots = [back, back.perpendicular(), back.perpendicular() * -1.0, back * -1.0];
            let to = spots.into_iter().map(|way| me + way * 1.15).find(|&at| self.open(at, self.him.on)).unwrap_or(me);
            self.him.man.at = to;
            self.him.man.faces = (me - to).angle();
            self.him.edge = Some((k, t.under.stuck - 0.3));
            events.push(Event::Pulls);
            self.jolts(5.0, 0.7);
            self.tells_once("stuck", "He's in the street up to his belt. Every blow counts double.");
        }
        for k in 0..7 {
            let off = Vec2::from_angle(k as f32 * 0.9) * 0.3;
            let at = self.him.man.at + off;
            self.puffs(PuffKind::Dirt, at.at_height(self.site.floor(at, self.him.on)), off * 2.0);
        }
        self.him.man.vel = Vec2::ZERO;
        self.him.begins(Act::Bursts { pulled: who.is_some() });
        events.push(Event::Bursts);
    }

    // ---- what is done to him

    /// A blow of theirs comes to where he is. `from` is the way it comes from, seen from him.
    pub fn is_struck(&mut self, k: usize, harm: f32, red: bool, events: &mut Vec<Event>) {
        let t = self.tuning.clone();
        let me = self.him.man.at;
        let from = (self.foes[k].at - me).normalized();
        let off = wrapped(from.angle() - self.him.man.faces);
        if self.him.safe(&t) {
            if let Act::Springs { way, slipped: false } = self.him.act {
                self.him.act = Act::Springs { way, slipped: true };
                self.him.edge = Some((k, t.him.edge));
                self.score.slipped += 1;
                self.holds_back();
                events.push(Event::Slips);
                self.jolts(5.0, 0.0);
                self.tells_once("slip", "You slipped it, and he's open. {swipe} tears him.");
            }
            return;
        }
        if matches!(self.phase, Phase::Lost { .. } | Phase::Won { .. }) {
            return;
        }
        // One he holds before him takes it.
        if let Act::Has { who, .. } = self.him.act
            && who != k
            && off.abs() < 1.15
        {
            self.hurts_foe(who, harm * 5.0, How::Shield, events);
            events.push(Event::Claws { at: self.heard(self.foes[who].at, self.him.on, 1.2) });
            self.jolts(5.0, 0.4);
            if !self.foes[who].lives() {
                self.him.begins(Act::Free);
            }
            return;
        }
        let blocks = self.him.blocks && off.abs() < 1.35;
        if blocks && !red {
            if self.him.raised <= self.him.perfect(&t) {
                self.score.perfect += 1;
                self.him.struck = 0.0;
                self.him.edge = Some((k, t.him.edge));
                self.him.breath = (self.him.breath + 15.0).min(self.him.most(&t));
                self.moves_bar(ANGER, -t.bars.anger_perfect, events);
                let open = self.kind(k).open;
                let at = (me + from * 0.55).at_height(self.site.floor(me, self.him.on) + 1.35);
                self.puffs(PuffKind::Sparks, at, from);
                events.push(Event::Perfect);
                self.jolts(9.0, 0.5);
                if self.him.arm == Arm::Metal && self.foes[k].armed {
                    self.disarms(k, from * 1.5);
                    self.tells_once("crush", "The metal hand crushed what he hit you with.");
                }
                self.foes[k].begins(Does::Opens, open);
                self.holds_back();
                self.tells_once("perfect", "Blocked at the last moment, and he's open. {swipe} tears him.");
                return;
            }
            let leak = t.him.leak + t.bars.anger_leak * self.him.share(ANGER, &t) + if self.him.arm == Arm::Hook { t.hook.leak } else { 0.0 };
            self.him.struck = 0.0;
            self.score.blocked += 1;
            self.him.bars[WOUNDS] = (self.him.bars[WOUNDS] + harm * leak).min(t.bars.full);
            self.spends(harm * t.him.block_breath, events);
            self.him.man.at = self.go(me, self.him.on, from * -0.16);
            events.push(Event::Blocked);
            self.jolts(4.0, 0.35);
            if self.him.winded {
                self.him.begins(Act::Broken);
                events.push(Event::Broken);
            }
            self.dies_if_full(from, events);
            return;
        }
        // It lands.
        self.score.hurt += 1;
        self.him.struck = 0.0;
        let drawn = matches!(self.him.act, Act::Draws) || matches!(self.him.act, Act::Fist { landed: false, .. });
        let harm = harm * if drawn { t.metal.takes } else { 1.0 };
        self.him.bars[WOUNDS] = (self.him.bars[WOUNDS] + harm).min(t.bars.full);
        self.moves_bar(ANGER, harm * t.bars.anger_struck, events);
        let at = (me + from * 0.2).at_height(self.site.floor(me, self.him.on) + 1.3);
        self.puffs(PuffKind::Blood, at, from * -1.0);
        events.push(Event::Hurt);
        self.jolts(6.0, 0.9);
        if red {
            self.tells_once("red", "Red can't be blocked. {dodge} out of its way.");
        } else {
            self.tells_once("amber", "{block} stops what glints yellow. At the last moment it throws him open.");
        }
        if self.him.steady(&t) && self.him.bars[WOUNDS] < t.bars.full {
            return;
        }
        self.lets_go();
        self.him.man.up = 0.0;
        if blocks {
            self.him.begins(Act::Broken);
            events.push(Event::Broken);
        } else {
            let ends = t.him.hurt * (1.0 - t.bars.gloom_numb * self.him.share(GLOOM, &t)) * if red { 1.3 } else { 1.0 };
            self.him.begins(Act::Hurt { from: if off > 0.5 { 1.0 } else if off < -0.5 { -1.0 } else { 0.0 }, ends: ends.max(0.14) });
        }
        self.him.edge = None;
        self.dies_if_full(from, events);
    }

    fn dies_if_full(&mut self, from: Vec2, events: &mut Vec<Event>) {
        if self.him.bars[WOUNDS] < self.tuning.bars.full || self.phase != Phase::Fights {
            return;
        }
        self.lets_go();
        self.him.begins(Act::Down);
        self.him.man.up = 0.0;
        let build = self.him.body().build;
        self.him.man.person.falls(&build, &Fall::over((from * -2.2).at_height(0.6) * M, 2.0));
        self.phase = Phase::Lost { since: 0.0 };
        events.push(Event::Lost);
    }

    // ---- how he is held

    pub fn him_is_held(&mut self, events: &mut Vec<Event>) {
        let t = &self.tuning;
        let site = self.site;
        let climbs = matches!(self.him.act, Act::Climbs { .. });
        if self.him.act != Act::Down && !climbs {
            self.him.on = site.floor(self.him.man.at, self.him.on);
        }
        let on = self.him.on;
        if site == Site::House {
            self.him.man.on = Some(on);
        }
        let him = &self.him;
        let (man, own, time) = (&him.man, him.body(), him.time);
        let (build, cm) = (own.build, own.cm);
        if him.act == Act::Down {
            self.him.man.person.lies(&build, 9.8 * M, |from, to, thick| site.meets(from, to, thick));
            return;
        }
        let hurt = ((him.share(WOUNDS, t) - 0.45) * 1.3).clamp(0.0, 0.7);
        let feet = (man.at * M).at_height((if climbs { on } else { site.floor(man.at, on) } + man.up) * M);
        let mut person = man.person.clone();
        person.goes(&build, &own.walk(hurt), feet, man.faces);
        let blow = |lands: f32, ends: f32, far: f32| moves::Blow { lands, ends, far: far * 100.0 * cm };
        let hold = match him.act {
            Act::Free => own.stalks(&person, hurt, him.wary.max(him.guard), him.guard, him.struck),
            Act::Claws { n, far, .. } => {
                let claw = t.him.claws[n];
                own.claws(n, blow(claw.lands, claw.ends, far), time)
            }
            Act::Rips { far, .. } => own.claws(3, blow(t.him.rip.lands, t.him.rip.ends, far), time),
            Act::Rebounds => own.rebounds(time, t.him.rebound),
            Act::Springs { way, .. } => {
                let ahead = Vec2::from_angle(man.faces);
                own.springs((way.dot(ahead), way.dot(ahead.perpendicular())), time, t.him.dodge_time)
            }
            Act::Grabs { far, .. } => own.grabs(blow(t.hand.lands, t.hand.ends, far), time),
            Act::Has { rip, .. } => own.has(&person, hurt, rip, time),
            Act::Hurls { .. } => own.hurls(blow(0.24, 0.62, 0.0), time),
            Act::Hooks { far, .. } => own.hooks(blow(t.hook.lands, t.hook.ends, far), time),
            Act::Yanks => own.yanks(blow(0.13, 0.5, 0.0), time),
            Act::Draws => own.fists(blow(t.metal.lands, t.metal.ends, 0.0), time, None),
            Act::Fist { far, .. } => own.fists(blow(t.metal.lands, t.metal.ends, far), 0.0, Some(time)),
            Act::Sinks => own.sinks(time / t.under.sinks, time),
            Act::Under => own.sinks(1.0, time),
            Act::Bursts { .. } => own.bursts(time / 0.5),
            Act::Climbs { down } => crate::man::climbs(&own, man.up, down),
            Act::Hurt { from, ends } => own.hurts(from, time * own.hurt().ends / ends.max(0.1)),
            Act::Broken => own.is_broken(time, t.him.broken),
            Act::Down => unreachable!("it is seen to above"),
        };
        let deep = man.up < -0.02 || climbs;
        person.hold(&build, &hold, |at| if deep { None } else { site.tread(at.ground() * (1.0 / M), on).map(|z| z * M) });
        let lands = self.him.feet.land(&person, self.him.man.vel.length());
        for (side, tread) in (0..).zip(lands) {
            if let Some(tread) = tread.filter(|_| !deep) {
                let at = person.sole(side.into()).ground() * (1.0 / M);
                events.push(Event::Step { at: self.heard(at, on, 0.0), side, tread });
            }
        }
        self.him.man.person = person;
        // For the picture of his coat and his crutch, which ask what he is at.
        self.him.man.time = time;
    }
}

/// What stops a limp body: the street and the houses on it.
pub fn meets(place: Place, from: Vec3, to: Vec3, thick: f32) -> Option<(Vec3, Vec3)> {
    let ground = place.floor(to.ground() * (1.0 / M)) * M;
    let wall = |at: Vec2| place.ground().built(at * (1.0 / M));
    if wall(to.ground()) && !wall(from.ground()) {
        let by = (to - from).ground();
        let aside = vec2(to.x, from.y);
        let (at, out) = if !wall(aside) { (aside, vec2(0.0, -by.y.signum())) } else { (vec2(from.x, if wall(vec2(from.x, to.y)) { from.y } else { to.y }), vec2(-by.x.signum(), 0.0)) };
        return Some((at.at_height(to.z.max(ground + thick)), out.at_height(0.0)));
    }
    (to.z < ground + thick).then(|| (vec3(to.x, to.y, ground + thick), vec3(0.0, 0.0, 1.0)))
}
