//! What happens when: the push that begins it, the seven nights, and what comes after a
//! fall. The rules are `rules`, the words `words`; here is which screen is up, what the
//! buttons do on it, and what he can do where he stands.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::brawl::{Brawl, Hit, lies};
use crate::folk::{Way, Who};
use crate::man::{Doing, wrapped};
use crate::place::{BY_DRAIN, BY_HATCH, DRAIN, HATCH, LADDER, Place, north};
use crate::flesh::BENCH;
use crate::rules::{Bar, Blows, End, Gear, Later, Run, Shown, Slot, Upgrade, Vice, Why};
use crate::teach::Teach;
use crate::{Bars, BLOCK, Costs, Event, SHOVE, SWIPE, USE, World, den, street, words};

/// What stays when he falls, and what a save keeps beside the run.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Kept {
    /// How closely they will watch the street tonight: not at all, as ever, or twice over.
    pub eyes: i32,
    /// The push has been played: later runs begin in the den.
    pub opened: bool,
    /// Which lines the handler has said.
    pub heard: Vec<String>,
    /// The call he took, the Works' 0 or Edda's 1: the street remembers it.
    pub went: Option<u8>,
    pub ups: Vec<Upgrade>,
    /// The runs that are over.
    pub falls: u32,
    /// The run as the night began, None before the first.
    pub run: Option<Run>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Card {
    Intro { page: u8 },
    Home,
    Morning,
    Dawn,
    Paper { dear: bool },
    End { end: End },
    Next,
    /// The great job is tonight; the dark under the rock; and the Works' doctor.
    Great,
    Under,
    Doctor,
}

/// What goes by while hours do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Passes {
    Among,
    Home,
    Digs,
    Amends,
    /// He has one of the four.
    Has(Vice),
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Scene {
    /// Words on black.
    Card(Card),
    /// Two phones ring in the den, and he walks to one.
    Phones,
    /// He is on a line: the Works' is 0 and Edda's 1.
    Call { line: u8 },
    /// Both have been heard: which one?
    Calls,
    /// At the gate: three under the rock.
    Rocks,
    /// At the hut, with the man with the lamp down.
    Hut,
    /// On the screens: what became of the other call, and how both began, two pictures each.
    Missed { page: u8 },
    Tape { page: u8 },
    /// The foreman comes in behind him.
    Caught,
    /// The foreman walks home.
    Claws,
    /// The gauge comes on, a bar at a time.
    Gauge { bar: u8 },
    /// The great job, down where the roof is; and as it comes down.
    Deep,
    Roof,
    /// A place on him: what is gone, or what is there now.
    Shows { slot: Slot },
    /// Something cheap for an empty place, or nothing.
    Stand,
    /// The man who buys.
    Buyer,
    /// The bench at home, and one place on him.
    Bench,
    Straps { slot: Slot },
    /// The night's number, and in wrath or exhausted what to do with the whole of it.
    Dusk,
    Sorry,
    Tired,
    /// He goes where he likes.
    Free,
    Case,
    /// The eye goes round to his tunnel, the first time.
    Tunnel,
    /// The crate by his desk, and which of the four he has tonight.
    Crate,
    /// What he did, and whether someone comes for him over it.
    After { pressed: u8, blows: bool, slipped: bool },
    Fight,
    /// At a camera: what came of something.
    Watch,
    Passes(Passes),
    /// He lies down.
    Sleeps,
    /// The run is over, and he falls.
    Falls { end: End },
    /// One of three things for the next man.
    Pick,
}

/// A line that somebody says, over the picture.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Saying {
    pub who: String,
    pub text: String,
    pub time: f32,
}

/// What showed at dawn.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Came {
    pub later: Later,
    pub bad: bool,
}

/// What he can do where he stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spot {
    Hatch,
    Drain,
    Ladder,
    TunnelEnd,
    Case,
    Gin,
    Chair,
    Stove,
    Bed,
    Face,
    Crate,
    Bench,
}

/// A button on the screen.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Button {
    pub words: String,
    /// What it costs, when he has a gauge to say so.
    pub shown: Option<Shown>,
    /// The bar it helps, and by how much.
    pub takes: Option<(Bar, i32)>,
    /// What it says under its words.
    pub note: String,
    /// Why it can't be pressed.
    pub shut: Option<&'static str>,
}

/// A choice on the screen: what it is about, and the buttons.
#[derive(Clone, Debug, PartialEq)]
pub struct Board {
    pub name: &'static str,
    pub tells: Vec<String>,
    pub buttons: Vec<Button>,
}

pub const GIN: Vec2 = north(-5.6, 5.4);
pub const STOOL: Vec2 = north(1.75, 3.35);
/// The crate with what helps now and costs later.
pub const CRATE: Vec2 = north(0.55, 4.35);
pub const BED: Vec2 = north(-1.5, 2.3);
const CLAWS_AT: Vec2 = north(-0.6, 12.0);

const NORTH: f32 = -std::f32::consts::FRAC_PI_2;

impl World {
    pub fn enters(&mut self, scene: Scene) {
        self.scene = scene;
        self.since = 0.0;
        (self.held, self.armed) = (0.0, false);
        self.pick = self.board().map_or(0, |board| board.buttons.iter().position(|button| button.shut.is_none()).unwrap_or(0) as u8);
    }

    pub fn cards(&mut self, card: Card) {
        self.enters(Scene::Card(card));
    }

    pub fn says(&mut self, who: &str, text: &str) {
        self.sayings.push(Saying { who: who.into(), text: text.into(), time: 0.0 });
    }

    /// Whether the handler says this for the first time.
    fn first(&mut self, line: &str) -> bool {
        let new = !self.kept.heard.iter().any(|heard| heard == line);
        if new {
            self.kept.heard.push(line.into());
        }
        new
    }

    /// The case of tonight, if it still waits.
    pub fn case(&self) -> Option<&'static words::Staged> {
        let case = self.tuning.cases.get(self.run.cases)?;
        self.case_on.then(|| words::case(&case.id))
    }

    pub fn options(&self) -> Vec<Shown> {
        self.tuning.cases.get(self.run.cases).map_or(Vec::new(), |case| self.run.options(&self.tuning.rules, case, &self.tuning.brutal))
    }

    // ---- the buttons of a choice

    pub fn board(&self) -> Option<Board> {
        let plain = |name: &'static str, tells: &[&'static str], buttons: &[(&str, &str)]| Board {
            name,
            tells: tells.iter().map(|line| line.to_string()).collect(),
            buttons: buttons.iter().map(|(words, note)| Button { words: (*words).into(), note: (*note).into(), ..Button::default() }).collect(),
        };
        match self.scene {
            Scene::Claws => {
                let mut board = plain("", &words::CLAWS, &words::CLAWS_BUTTONS);
                for (button, (_, shut)) in board.buttons.iter_mut().zip(words::CLAWS_BUTTONS).take(2) {
                    (button.note, button.shut) = (String::new(), Some(shut));
                }
                Some(board)
            }
            Scene::Calls => Some(plain("Two calls", &words::BOTH, &[(words::GO[0], "2 hours"), (words::GO[1], "2 hours")])),
            Scene::Sorry => {
                let mut board = plain(words::SORRY[0], &words::SORRY[1..], &words::SORRY_BUTTONS);
                let r = &self.tuning.rules;
                if self.run.crippled {
                    // He would be warned of it out there, and here too.
                    board.buttons[0].note = "They won't be gentle, and one more wound kills you.".into();
                } else if self.tuning.costs == Costs::Plain {
                    board.buttons[0].note = format!("The whole night: -{} anger, +{} wounds, +{} fatigue. They'll wonder where you were.", self.run.amends(r), r.amends_wounds, r.amends_fatigue);
                }
                Some(board)
            }
            Scene::Tired => Some(plain("Exhausted", &words::TIRED, &words::TIRED_BUTTONS)),
            Scene::Pick => Some(Board {
                name: "What he leaves behind",
                tells: vec!["One thing stays for the next man.".into()],
                buttons: (self.offers.iter())
                    .map(|&up| {
                        let (name, does) = words::upgrade(up);
                        Button { words: name.into(), note: does.into(), ..Button::default() }
                    })
                    .collect(),
            }),
            Scene::Crate => {
                let r = &self.tuning.rules;
                let mut buttons: Vec<Button> = (Vice::ALL.into_iter())
                    .map(|vice| {
                        let (words, later, _) = words::vice(vice);
                        Button { words: words.into(), note: later.into(), takes: Some((vice.bar(), self.run.gives(r, vice))), ..Button::default() }
                    })
                    .collect();
                let without = if self.run.hooked(r) { "You'll feel it tomorrow." } else { "" };
                buttons.push(Button { words: "Not tonight".into(), note: without.into(), ..Button::default() });
                let tells = words::habit(self.run.habit, r.vices.hooked).into_iter().filter(|line| !line.is_empty()).map(String::from).collect();
                Some(Board { name: words::CRATE, tells, buttons })
            }
            Scene::Case => {
                let case = self.case()?;
                let near = self.run.way_up(&self.tuning.rules);
                let button = |o: Shown| {
                    let said = case.said(&o.id);
                    let fight = words::fight(o.risk, near);
                    let note = if fight.is_empty() { words::cover(&o).to_string() } else { format!("{} {fight}", words::cover(&o)) };
                    Button { words: said.button.into(), note, shut: o.shut.map(words::shut), shown: Some(self.as_felt(o)), takes: None }
                };
                Some(Board { name: case.name, tells: case.tells.iter().map(|line| line.to_string()).collect(), buttons: self.options().into_iter().map(button).collect() })
            }
            _ => self.flesh_board(),
        }
    }

    /// A button with what his upgrades take off it: the number is what the gauge will do.
    fn as_felt(&self, mut o: Shown) -> Shown {
        if o.anger < 0 && self.run.has(Upgrade::Breath) {
            o.anger -= 1;
            o.why.push(Why::Breath);
        }
        o
    }

    /// Steps the buttons: up and down go through them, and one is pressed by holding `use`,
    /// so there is time to let go. Gives the one that is pressed.
    pub fn board_steps(&mut self, input: &Input, pressed: &Input, events: &mut Vec<Event>) -> Option<usize> {
        let buttons = self.board()?.buttons;
        let last = buttons.len() - 1;
        let was = self.pick;
        let by = i32::from(pressed.down) - i32::from(pressed.up) + input.wheel.signum();
        self.pick = (i32::from(self.pick) + by).clamp(0, last as i32) as u8;
        if self.pick != was {
            self.held = 0.0;
            events.push(Event::Moved);
        }
        let on = input.held(USE) || input.a;
        self.armed |= !on;
        let open = buttons[usize::from(self.pick)].shut.is_none();
        if on && self.armed && open && self.since > 0.6 {
            if self.held == 0.0 {
                events.push(Event::Leans);
            }
            self.held += DT;
        } else {
            if pressed.held(USE) && !open {
                events.push(Event::Dead);
            }
            self.held = (self.held - 3.0 * DT).max(0.0);
        }
        if self.held < self.tuning.hold {
            return None;
        }
        (self.held, self.armed) = (0.0, false);
        events.push(Event::Pressed);
        Some(usize::from(self.pick))
    }

    // ---- what is where

    /// Whether the push is over and he has a gauge.
    pub fn gauged(&self) -> bool {
        self.kept.opened || matches!(self.scene, Scene::Gauge { .. })
    }

    /// What he can do where he stands, with what it says.
    pub fn spot(&self) -> Option<(Spot, String)> {
        if self.scene != Scene::Free || self.man.doing != Doing::Walks {
            return None;
        }
        let (r, run) = (&self.tuning.rules, &self.run);
        let by = |at: Vec2, far: f32| self.man.at.distance(at) < far;
        if let Some(case) = self.case()
            && case.place == self.man.place
            && by(case.spot, 1.5)
        {
            return Some((Spot::Case, format!("{{use}} {}", case.name)));
        }
        let hours = |n: i32| if n == 1 { "1 hour".to_string() } else { format!("{n} hours") };
        // What he digs in an hour is not always one of them.
        let more = |far: f32| hours((far / run.an_hour_digs(r)).ceil() as i32);
        let first = "First, tonight's trouble. It won't wait.";
        let line = |spot: Spot, open: bool, can: String, cannot: &str| Some((spot, if self.case_on { first.to_string() } else if open { can } else { cannot.to_string() }));
        match self.man.place {
            Place::Street => {
                if by(HATCH, 1.5) || by(BY_HATCH, 0.9) {
                    return Some((Spot::Hatch, "{use} Climb down to your den".into()));
                }
                if run.way_up(r) && by(DRAIN, 1.5) {
                    return Some((Spot::Drain, "{use} Down into your tunnel".into()));
                }
                if by(GIN, 1.3) {
                    let n = run.among_hours(r);
                    let can = format!("{{use}} An evening among them: {}, +{} gloom. They wonder less about you.", hours(n), r.among_gloom);
                    return line(Spot::Gin, run.hours >= n, can, "An evening among them takes more night than is left.");
                }
            }
            Place::Den => {
                if by(LADDER, 1.0) {
                    return Some((Spot::Ladder, "{use} Climb up to the street".into()));
                }
                if by(CRATE, 1.05) && self.man.at.distance(CRATE) < self.man.at.distance(den::CHAIR) {
                    return line(Spot::Crate, run.can_have(), "{use} Something to help: one a night".into(), "One a night. You've had yours.");
                }
                if by(BENCH, 1.05) && self.man.at.distance(BENCH) < self.man.at.distance(den::CHAIR) {
                    return Some((Spot::Bench, "{use} The bench: what you strap on".into()));
                }
                if by(den::CHAIR, 1.05) {
                    let why = if run.blind > 0 { "The screens are dark." } else if run.watched { "You have seen what there is to see tonight." } else if run.due().is_none() { "Nothing on the screens has come of anything yet." } else { "The night is over." };
                    return line(Spot::Chair, run.can_watch(), if run.watch_hours() == 0 { "{use} Watch the cameras, with the eye they gave you: no time. See what came of an earlier night.".into() } else { "{use} Watch the cameras: 1 hour. See what came of an earlier night.".into() }, why);
                }
                if by(STOOL, 1.0) {
                    let n = run.home_hours(r);
                    let (anger, gloom) = run.home(r);
                    let can = format!("{{use}} Sit by the stove: {}, {anger} anger, {gloom} gloom", hours(n));
                    return line(Spot::Stove, run.hours >= n, can, "An evening by the stove takes more night than is left.");
                }
                if by(BED, 1.0) {
                    let left = run.hours.max(0);
                    let can = if left > 0 { format!("{{use}} Sleep. {} of rest: -{} more fatigue", hours(left), left * r.rest) } else { "{use} Sleep".into() };
                    return line(Spot::Bed, true, can, "");
                }
                if run.way_up(r) && (self.man.at.y - self.tunnel_end()).abs() < 0.5 {
                    return Some((Spot::TunnelEnd, "{use} Up to the far end of the street".into()));
                }
                let face = self.man.at.y > self.dug() - if run.way_up(r) { 1.1 } else { 1.9 } && self.man.at.y > -1.2 && self.man.at.x.abs() < 1.3;
                if face {
                    let to = if run.dug < r.way_up { format!("{} more to the end of the street", more(r.way_up - run.dug)) } else { format!("{} more to the wall of the Works", more(r.wall - run.dug)) };
                    let why = if run.crippled { "You can't dig with these wounds." } else if run.dug >= r.wall { "This is their wall. It ends here, for now." } else { "The night is over." };
                    return line(Spot::Face, run.can_dig(r), format!("{{use}} Dig: 1 hour, +{} fatigue. {to}", r.work), why);
                }
            }
        }
        None
    }

    /// Where to go now, over the picture, with what to say of it.
    pub fn goal(&self) -> Option<(Option<Vec2>, String)> {
        let home = |at: Vec2| if self.man.place == Place::Den { at } else { HATCH };
        match self.scene {
            Scene::Free => match self.case() {
                Some(case) if case.place == self.man.place => Some((Some(case.spot), case.job.into())),
                Some(case) => Some((Some(if case.place == Place::Den { HATCH } else { LADDER }), case.job.into())),
                None if self.run.hours <= 0 => Some((Some(home(BED)), "The night is over. Sleep.".into())),
                None => self.next(),
            },
            _ => None,
        }
    }

    // ---- the flow

    pub fn begins(&mut self) {
        self.cards(Card::Intro { page: 0 });
    }

    /// On the first night, the push behind him.
    pub fn begins_at_night(&mut self) {
        self.begins_run();
    }

    fn begins_run(&mut self) {
        if self.tuning.teach == Teach::Always {
            self.forgets();
        }
        self.run = Run::new(&self.tuning.rules, &self.kept.ups);
        self.shown = self.bars();
        self.wondered = 0;
        self.begins_night();
    }

    pub fn bars(&self) -> [f32; 4] {
        Bar::ALL.map(|bar| self.run.bar(bar) as f32)
    }

    /// He wakes in the den as it gets dark. This is where a save begins.
    fn begins_night(&mut self) {
        self.kept.opened = true;
        self.kept.eyes = self.rng.index(3) as i32;
        self.kept.run = Some(self.run.clone());
        self.saved = self.kept.clone();
        self.wakes();
        self.new_save = true;
    }

    /// The den at dusk, before the night is counted.
    pub fn wakes(&mut self) {
        self.man.put(Place::Den, BED + vec2(0.6, 0.1), -0.6);
        self.man.begins(Doing::Walks);
        self.man.sat = 0.0;
        self.brawl = None;
        self.folk = self.about();
        self.case_on = false;
        self.sayings.clear();
        self.lessons.clear();
        let r = &self.tuning.rules;
        // On its last night there is nothing left to choose.
        if self.run.wrath > 0 && self.run.wrath_left(r) > 1 {
            self.enters(Scene::Sorry);
        } else {
            self.night(false);
        }
    }

    fn night(&mut self, sorry: bool) {
        let (was_in, dug) = (self.run.wrath > 0, self.run.dug);
        self.run.begins(&self.tuning.rules, sorry, self.kept.eyes);
        if let Some(end) = self.run.end {
            return self.ends(end);
        }
        self.helped = self.run.dug > dug;
        self.back = sorry && was_in && self.run.wrath == 0;
        self.amends = sorry;
        self.evening_begins();
    }

    /// What came for him in the evening is over, and here is the night.
    pub fn night_goes_on(&mut self) {
        if std::mem::take(&mut self.amends) {
            self.man.put(Place::Street, north(5.05, -4.55), -0.2);
            self.folk = vec![street::stands(Who::Woman, north(5.6, -6.1), 2.6, Way::Plain), street::stands(Who::Docker, north(4.2, -5.9), 0.3, Way::Waits)];
            self.man.begins(Doing::Digs);
            return self.enters(Scene::Passes(Passes::Amends));
        }
        if self.run.hurt_at == self.run.night {
            // The great job was the whole of it.
            self.man.put(Place::Den, north(0.05, 3.05), 0.6);
            return self.enters(Scene::Free);
        }
        if self.run.exhausted {
            return self.enters(Scene::Tired);
        }
        self.goes_out();
    }

    fn goes_out(&mut self) {
        self.case_on = true;
        self.stages_case();
        self.enters(Scene::Dusk);
        if self.run.haunted {
            self.says("", words::HAUNTED);
        }
        if self.run.landed {
            self.says("", words::LANDED);
        }
        if self.run.anger >= self.tuning.rules.numb_at && self.run.wrath == 0 && self.first("numb") {
            self.says("", words::NUMB);
        }
        if self.run.eyes != 1 && self.run.night >= self.tuning.rules.eyes_from {
            self.says("", words::EYES[usize::from(self.run.eyes > 1)]);
        }
        if std::mem::take(&mut self.back) && self.first("back") {
            self.says("Radio", words::RADIO_BACK);
        } else if self.run.night == 1 && self.kept.falls > 0 {
            self.says("Radio", words::RADIO_NEXT);
        } else if self.run.harsh > 0 && self.first("harsh") {
            self.says("Radio", words::RADIO_HARSH);
        }
    }

    /// Puts those of tonight's case where they wait.
    pub fn stages_case(&mut self) {
        self.folk = self.about();
        if let Some(case) = self.case() {
            for &(who, at, faces, way) in case.cast {
                let one = street::stands(who, at, faces, way);
                // Two of the last night's stand on the scaffold.
                let on_it = case.id == "gallows" && at.y < -26.2 && at.x.abs() < 1.8;
                self.folk.push(if on_it { one.raised(street::SCAFFOLD) } else { one });
            }
        }
    }

    pub fn ends(&mut self, end: End) {
        self.enters(Scene::Falls { end });
        if end == End::Dead {
            self.man.begins(Doing::Down);
        }
    }

    /// Three things to pick from: one that would have helped, and two by chance.
    fn offers(&mut self, end: End) {
        use Upgrade::*;
        let helps: &[Upgrade] = match end {
            End::Wrath => &[Breath, Cool, Stove],
            End::Found => &[Papers, Face, Paper],
            End::Despair => &[Lamp, Stove, Breath],
            End::Dead => &[Start, Sleeper, Reel],
            End::Stands => &[Start, Shovel, Reel],
        };
        let open = |up: &Upgrade, offers: &[Upgrade], ups: &[Upgrade]| !offers.contains(up) && !ups.contains(up);
        let mut offers: Vec<Upgrade> = Vec::new();
        while offers.len() < 3 {
            let from: Vec<Upgrade> = if offers.is_empty() { helps.to_vec() } else { Upgrade::ALL.to_vec() };
            let mut from: Vec<Upgrade> = from.into_iter().filter(|up| open(up, &offers, &self.kept.ups)).collect();
            if from.is_empty() {
                from = Upgrade::ALL.into_iter().filter(|up| open(up, &offers, &self.kept.ups)).collect();
            }
            offers.push(from[self.rng.index(from.len())]);
        }
        self.offers = offers;
    }

    /// A step of whatever is on.
    pub fn scene_steps(&mut self, input: &Input, events: &mut Vec<Event>) {
        let pressed = input.newly_pressed(&self.prev);
        let on = pressed.held(USE) || pressed.a || pressed.start;
        self.since += DT;
        self.speaks(events);
        for (shown, bar) in self.shown.iter_mut().zip(Bar::ALL) {
            let to = self.run.bar(bar) as f32;
            *shown += (to - *shown).clamp(-7.0 * DT, 7.0 * DT);
        }
        let to = self.wants_dark();
        self.dark += (to - self.dark).clamp(-2.4 * DT, 2.4 * DT);
        match self.scene {
            Scene::Card(card) => self.card_steps(card, on, events),
            Scene::Phones | Scene::Call { .. } | Scene::Calls | Scene::Rocks | Scene::Hut | Scene::Missed { .. } | Scene::Tape { .. } | Scene::Caught => self.calls_steps(input, &pressed, events),
            Scene::Claws => {
                if self.board_steps(input, &pressed, events).is_some() {
                    events.push(Event::Claws);
                    self.cards(Card::Morning);
                }
            }
            Scene::Gauge { bar } => {
                if on && self.since > 0.5 {
                    events.push(Event::Moved);
                    if bar < 4 {
                        self.enters(Scene::Gauge { bar: bar + 1 });
                    } else {
                        for line in words::RADIO_FIRST {
                            self.says("Radio", line);
                        }
                        let lines = std::mem::take(&mut self.sayings);
                        self.begins_run();
                        self.sayings = lines;
                    }
                }
            }
            Scene::Dusk => {
                self.man.turns_view(input, &self.tuning);
                if self.since > 2.6 || (on && self.since > 0.6) {
                    self.enters(Scene::Free);
                }
            }
            Scene::Deep | Scene::Roof | Scene::Shows { .. } | Scene::Stand | Scene::Buyer | Scene::Bench | Scene::Straps { .. } => self.flesh_steps(input, &pressed, events),
            Scene::Sorry => {
                if let Some(which) = self.board_steps(input, &pressed, events) {
                    self.night(which == 0);
                }
            }
            Scene::Tired => match self.board_steps(input, &pressed, events) {
                Some(0) => {
                    self.run.sleeps_through(&self.tuning.rules);
                    self.enters(Scene::Sleeps);
                }
                Some(_) => self.goes_out(),
                None => {}
            },
            Scene::Free => self.free_steps(input, &pressed, events),
            Scene::Tunnel => {
                if self.since < DT * 1.5 {
                    events.push(Event::Radio);
                }
                self.tunnel_steps(on);
            }
            Scene::Case => {
                if let Some(which) = self.board_steps(input, &pressed, events) {
                    self.chooses(which, events);
                }
            }
            Scene::Crate => match self.board_steps(input, &pressed, events) {
                Some(which) if which < 4 => {
                    let vice = Vice::ALL[which];
                    self.run.has_one(&self.tuning.rules, vice);
                    events.push(Event::Takes { vice });
                    self.man.begins(Doing::Takes { vice });
                    self.enters(Scene::Passes(Passes::Has(vice)));
                }
                Some(_) => self.enters(Scene::Free),
                None => {}
            },
            Scene::After { blows, .. } => {
                if (on && self.since > 0.9) || self.since > 12.0 {
                    self.after(blows, events);
                }
            }
            Scene::Fight => self.fight_steps(input, &pressed, events),
            Scene::Watch => {
                if on && self.since > 2.0 {
                    self.man.begins(Doing::Sits { up: true });
                    self.stages_case();
                    self.enters(Scene::Free);
                }
            }
            Scene::Passes(passes) => self.passes(passes, events),
            Scene::Sleeps => {
                if self.since > 1.4 {
                    self.dawns(events);
                }
            }
            Scene::Falls { end } => {
                if self.since > 1.6 {
                    self.cards(Card::End { end });
                }
            }
            Scene::Pick => {
                if let Some(which) = self.board_steps(input, &pressed, events) {
                    let up = self.offers[which];
                    self.kept.ups.push(up);
                    // He carries three at most: the oldest goes.
                    if self.kept.ups.len() > 3 {
                        self.kept.ups.remove(0);
                    }
                    self.cards(Card::Next);
                }
            }
        }
    }

    /// How dark the picture is to be, but for a ladder, which has its own way.
    fn wants_dark(&self) -> f32 {
        match self.scene {
            Scene::Card(_) => 1.0,
            Scene::Sleeps | Scene::Falls { .. } => 1.0,
            Scene::Roof if self.since > 0.62 => 1.0,
            _ => 0.0,
        }
    }

    fn speaks(&mut self, events: &mut Vec<Event>) {
        let waits = matches!(self.scene, Scene::Case | Scene::After { .. } | Scene::Card(_) | Scene::Watch);
        if let Some(saying) = self.sayings.first_mut()
            && !waits
        {
            if saying.time == 0.0 {
                events.push(if saying.who == "Radio" { Event::Radio } else { Event::Speaks });
            }
            saying.time += DT;
            if saying.time > 1.8 + saying.text.len() as f32 * 0.052 {
                self.sayings.remove(0);
            }
        }
    }

    fn card_steps(&mut self, card: Card, on: bool, events: &mut Vec<Event>) {
        let lines = self.card_lines(card);
        let letters: usize = lines.iter().map(String::len).sum();
        let typed = self.since * LETTERS;
        if typed < letters as f32 {
            if strikes(&lines, (typed - DT * LETTERS).max(0.0) as usize, typed as usize) {
                events.push(Event::Types);
            }
            if on && self.since > 0.35 {
                self.since = letters as f32 / LETTERS;
            }
            return;
        }
        if !on {
            return;
        }
        match card {
            Card::Intro { page: 0 } => self.cards(Card::Intro { page: 1 }),
            Card::Intro { .. } => self.begins_phones(),
            Card::Home => self.sees_missed(0),
            Card::Morning => {
                self.kept.opened = false;
                self.run = Run::new(&self.tuning.rules, &[]);
                self.shown = [0.0; 4];
                self.folk = self.about();
                self.man.put(Place::Den, north(-0.4, 3.0), NORTH);
                events.push(Event::Radio);
                self.enters(Scene::Gauge { bar: 0 });
            }
            Card::Dawn => {
                self.came.clear();
                let (now, next) = (self.run.heat(&self.tuning.rules), {
                    let mut next = self.run.clone();
                    next.night += 1;
                    next.heat(&self.tuning.rules)
                });
                if now != next && self.run.night < self.tuning.rules.nights {
                    self.cards(Card::Paper { dear: next.1 > now.1 });
                } else {
                    self.begins_night();
                }
            }
            Card::Paper { .. } => self.begins_night(),
            Card::End { end } => {
                if let Some((what, _)) = words::end_hint(end) {
                    self.learns(what);
                }
                self.kept.falls += 1;
                self.offers(end);
                self.enters(Scene::Pick);
            }
            Card::Next => self.begins_run(),
            Card::Great => self.begins_deep(),
            Card::Under | Card::Doctor => self.after_dark(card),
        }
    }

    pub fn card_lines(&self, card: Card) -> Vec<String> {
        let own = |lines: &[&str]| lines.iter().map(|line| line.to_string()).collect::<Vec<_>>();
        match card {
            Card::Intro { page } => own(words::INTRO[usize::from(page.min(1))]),
            Card::Home => own(words::HOME[self.went()]),
            Card::Morning => {
                let [saw, thanks, gauge] = words::MORNING;
                vec![saw.into(), format!("{thanks} {}", words::THANKS[self.went()]), gauge.into()]
            }
            Card::Dawn => {
                let mut lines: Vec<String> = (self.came.iter())
                    .map(|came| {
                        let said = words::case(&came.later.case).said(&came.later.id);
                        if came.bad { said.badly } else { said.well }.to_string()
                    })
                    .collect();
                let turned = Bar::ALL.into_iter().filter(|&bar| self.turned(bar) && !self.was_turned.contains(&bar));
                lines.extend(turned.map(|bar| {
                    let (name, what) = words::turned(bar);
                    format!("{name}. {what}")
                }));
                lines.extend(self.day_after.clone());
                if self.helped {
                    lines.push("Somebody you helped has been digging at your tunnel for you.".into());
                }
                if lines.is_empty() {
                    lines.push("You sleep through the day.".into());
                }
                lines
            }
            Card::Paper { dear } => {
                let (head, what) = if dear { words::PAPER_DEAR } else { words::PAPER_WATCH };
                vec![head.into(), what.into()]
            }
            Card::End { end } => {
                let r = &self.tuning.rules;
                own(&words::end(end, self.last.as_deref(), self.run.dug >= r.wall, self.run.way_up(r)))
            }
            Card::Next => own(words::NEXT),
            Card::Great => own(words::GREAT),
            Card::Under => own(if self.run.empty.is_some() { words::UNDER_NOTHING } else { words::UNDER_ROCK }),
            Card::Doctor => own(words::DOCTOR),
        }
    }

    /// Whether a bar has turned, for as long as that lasts.
    pub fn turned(&self, bar: Bar) -> bool {
        match bar {
            Bar::Anger => self.run.wrath > 0,
            Bar::Wounds => self.run.crippled,
            Bar::Fatigue => self.run.exhausted,
            Bar::Gloom => self.run.despair,
        }
    }

    // ---- the push, whose first half is in `calls.rs`

    /// The foreman walks home, and he is behind him.
    pub fn begins_claws(&mut self) {
        self.man.put(Place::Street, CLAWS_AT + vec2(-1.1, 1.0), NORTH + 0.4);
        self.folk = vec![street::stands(Who::Foreman, CLAWS_AT + vec2(-0.3, -1.0), NORTH + 0.15, Way::Plain)];
        self.enters(Scene::Claws);
    }

    // ---- a night

    fn free_steps(&mut self, input: &Input, pressed: &Input, events: &mut Vec<Event>) {
        if let Doing::Sits { .. } = self.man.doing {
            return;
        }
        let spot = self.spot();
        self.man.turns_view(input, &self.tuning);
        if self.man.doing == Doing::Walks {
            let dug = self.dug();
            self.man.walks(input, &self.tuning, dug);
            self.goes_round(dug);
            if self.man.place == Place::Den {
                self.man.gives_way(CRATE, dug);
                self.man.gives_way(BENCH, dug);
            }
            self.warns();
        }
        let Some((spot, line)) = spot else { return };
        if !(pressed.held(USE) || pressed.a) {
            return;
        }
        if !line.starts_with("{use}") {
            events.push(Event::Dead);
            return;
        }
        self.uses(spot);
        let r = self.tuning.rules.clone();
        match spot {
            Spot::Case => {
                self.sayings.clear();
                self.enters(Scene::Case);
                events.push(Event::Moved);
            }
            Spot::Hatch => self.climbs(true, false),
            Spot::Drain => self.climbs(true, true),
            Spot::Ladder => self.climbs(false, false),
            Spot::TunnelEnd => self.climbs(false, true),
            Spot::Gin => {
                self.run.sits_among(&r);
                self.enters(Scene::Passes(Passes::Among));
                events.push(Event::Door);
            }
            Spot::Chair => {
                let roll = self.rng.f32();
                self.run.watches(&r, roll);
                self.sits_to_watch();
            }
            Spot::Stove => {
                self.run.stays_home(&r);
                self.man.begins(Doing::Sits { up: false });
                self.enters(Scene::Passes(Passes::Home));
            }
            Spot::Face => {
                self.man.begins(Doing::Digs);
                self.enters(Scene::Passes(Passes::Digs));
            }
            Spot::Crate => {
                self.sayings.clear();
                self.enters(Scene::Crate);
                // Going without is a button too, and the one he is at first.
                self.pick = 4;
                events.push(Event::Moved);
            }
            Spot::Bench => {
                self.sayings.clear();
                self.enters(Scene::Bench);
                events.push(Event::Moved);
            }
            Spot::Bed => {
                while self.run.hours > 0 {
                    self.run.rests(&r);
                }
                self.enters(Scene::Sleeps);
            }
        }
    }

    /// Sits down to what the camera has seen: those who are in it stand where they stood.
    pub fn sits_to_watch(&mut self) {
        if let Some(later) = self.run.due() {
            let case = words::case(&later.case);
            let cast = if later.seen == Some(true) { case.badly } else { case.well };
            self.folk = cast.iter().map(|&(who, at, faces, way)| street::stands(who, at, faces, way)).collect();
        }
        self.man.begins(Doing::Sits { up: false });
        self.enters(Scene::Watch);
    }

    /// People in the street are not walked through.
    fn goes_round(&mut self, dug: f32) {
        if self.man.place == Place::Street {
            for one in &self.folk {
                self.man.gives_way(one.at, dug);
            }
        }
    }

    /// Whether a bar is nearly full, and has not turned.
    pub fn nearly(&self, bar: Bar) -> bool {
        self.run.bar(bar) >= self.run.long(&self.tuning.rules, bar) * 5 / 6 && !self.turned(bar)
    }

    /// Outside he can't read his bars, so he feels it when one is nearly full: a line that
    /// names it, once, and not again before it has gone down and come back.
    fn warns(&mut self) {
        let told = std::mem::take(&mut self.warned);
        self.warned = told.into_iter().filter(|&bar| self.nearly(bar)).collect();
        let out = self.tuning.bars == Bars::Home && self.kept.opened && self.man.place == Place::Street;
        if !out || !self.sayings.is_empty() {
            return;
        }
        if let Some(bar) = Bar::ALL.into_iter().find(|&bar| self.nearly(bar) && !self.warned.contains(&bar)) {
            self.warned.push(bar);
            self.says("", words::nearly(bar));
        }
    }

    fn climbs(&mut self, down: bool, far: bool) {
        self.man.faces = match (self.man.place, far) {
            (Place::Street, false) => std::f32::consts::PI,
            (Place::Street, true) => 0.0,
            (Place::Den, _) => NORTH,
        };
        self.far = far;
        self.man.begins(Doing::Climbs { down });
    }

    /// What sitting among them, by the stove, digging and making amends look like, for as
    /// long as each takes.
    fn passes(&mut self, passes: Passes, events: &mut Vec<Event>) {
        let r = self.tuning.rules.clone();
        match passes {
            Passes::Among => {
                self.man.at += (GIN + vec2(0.35, -0.55) - self.man.at) * 0.1;
                self.man.turns(2.7);
                if self.since > 4.6 {
                    self.enters(Scene::Free);
                }
            }
            Passes::Home => {
                if self.since > 5.0 {
                    self.man.begins(Doing::Sits { up: true });
                    self.enters(Scene::Free);
                }
            }
            Passes::Digs => {
                let from = self.man.body().digs_from() / crate::place::M;
                self.man.at += (vec2(0.0, self.dug() - from) - self.man.at) * 0.15;
                self.man.turns(std::f32::consts::FRAC_PI_2);
                if self.man.body().goes_in(self.man.time, DT).is_some() {
                    events.push(Event::Digs);
                }
                if self.since > 3.3 {
                    let was = self.run.dug;
                    self.run.digs(&r);
                    self.man.begins(Doing::Walks);
                    if was < r.way_up && self.run.dug >= r.way_up {
                        self.says("", "Your claws go through into rain. The tunnel comes up at the far end of the street.");
                    } else if self.run.dug >= r.wall {
                        self.says("", "Your claws meet iron. This is the wall of the Works, and there are machines behind it.");
                    }
                    self.enters(Scene::Free);
                }
            }
            Passes::Has(_) => {
                self.man.turns(NORTH);
                if self.since > 3.5 {
                    self.man.begins(Doing::Walks);
                    match self.run.end {
                        Some(end) => self.ends(end),
                        None => self.enters(Scene::Free),
                    }
                }
            }
            Passes::Amends => {
                if self.since > 5.2 {
                    self.enters(Scene::Sleeps);
                }
            }
        }
    }

    fn chooses(&mut self, which: usize, events: &mut Vec<Event>) {
        let options = self.options();
        let Some(o) = options.get(which) else { return };
        let rng = &mut self.rng;
        let blows = self.run.chooses(&self.tuning.rules, o, || rng.f32());
        self.last = Some(o.id.clone());
        self.case_on = false;
        if o.id == "cams" {
            events.push(Event::Dies);
        }
        // The words are the case's that is just over.
        self.after_case = self.run.cases - 1;
        let which = which as u8;
        self.enters(Scene::After { pressed: which, blows: blows == Blows::Fight, slipped: blows == Blows::Slipped });
        self.pick = which;
    }

    /// The id of the case and of the button that he has just pressed.
    pub fn pressed(&self) -> (&'static words::Staged, &'static words::Said) {
        let id = self.tuning.cases.get(self.after_case).map_or("", |case| &case.id);
        let case = words::case(id);
        (case, case.said(self.last.as_deref().unwrap_or("")))
    }

    fn after(&mut self, blows: bool, events: &mut Vec<Event>) {
        let (case, _) = self.pressed();
        if let Some(end) = self.run.end {
            return self.ends(end);
        }
        if !blows {
            if case.place == self.man.place {
                self.man.put(case.place, if case.place == Place::Den { case.spot } else { self.man.at }, self.man.faces);
            }
            self.folk = self.about();
            return self.enters(Scene::Free);
        }
        // Someone waits for him in the road.
        let y = if case.place == Place::Den { HATCH.y } else { case.spot.y.clamp(-22.5, 6.0) };
        let at = vec2(-1.0, y);
        self.man.put(Place::Street, at, 0.0);
        self.man.begins(Doing::Guards);
        let mut brawl = Brawl::new(at, 0.0, self.run.exhausted, self.run.wrath > 0);
        // Steel hits harder, and with one arm he takes less.
        if self.run.wears(Gear::Claws) || self.run.parts.contains(&Slot::Hand) {
            brawl.his -= 1;
        }
        if self.run.lack(Slot::Hand) == 1.0 {
            brawl.mine = (brawl.mine - 1).max(1);
        }
        self.brawl = Some(brawl);
        self.folk = self.about().into_iter().filter(|one| one.at.distance(at) > 3.4).collect();
        events.push(Event::Drums);
        self.enters(Scene::Fight);
    }

    fn fight_steps(&mut self, input: &Input, pressed: &Input, events: &mut Vec<Event>) {
        let Some(brawl) = &mut self.brawl else { return };
        let man = &mut self.man;
        let own = man.body();
        let ends = match man.doing {
            Doing::Swipes { side } => own.swipe(side.into()).ends,
            Doing::Shoves => own.shove().ends,
            Doing::Hurt { .. } => own.hurt().ends,
            _ => 0.0,
        };
        let busy = ends > 0.0 && man.time < ends * 0.82;
        if let Doing::Blocks { struck } = &mut man.doing {
            *struck += DT;
        }
        if brawl.over.is_none() && !busy && self.since > 0.5 {
            // The left hand and the right one, by turns.
            if pressed.held(SWIPE) {
                let side = if let Doing::Swipes { side } = man.doing { 1 - side } else { 0 };
                man.begins(Doing::Swipes { side });
                events.push(Event::Swings);
            } else if pressed.held(SHOVE) {
                man.begins(Doing::Shoves);
                events.push(Event::Swings);
            } else if input.held(BLOCK) {
                if !matches!(man.doing, Doing::Blocks { .. }) {
                    man.begins(Doing::Blocks { struck: 9.0 });
                }
            } else if man.doing != Doing::Guards && (ends == 0.0 || man.time >= ends) {
                man.begins(Doing::Guards);
            }
        }
        let was = brawl.does;
        let hit = brawl.steps(&own, &mut man.doing, &mut man.time, man.at, &mut self.rng);
        if brawl.does != was && brawl.does == crate::brawl::His::Winds {
            events.push(Event::Winds);
        }
        match hit {
            Hit::None => {}
            Hit::Him | Hit::Me => events.push(Event::Hits),
            Hit::Blocked | Hit::Missed => events.push(Event::Blocks),
        }
        man.faces = crate::man::toward(man.faces, (brawl.at - man.at).angle(), 0.2);
        if let Some((won, since)) = brawl.over {
            if !won && since > 0.45 && man.doing != Doing::Down {
                man.begins(Doing::Down);
            } else if won && man.doing != Doing::Guards && man.time > ends {
                man.begins(Doing::Guards);
            }
            if since > 2.6 && !self.kept.opened {
                return self.edda_is_safe(won);
            }
            if since > 2.6 {
                self.run.fought(&self.tuning.rules, won);
                self.brawl = None;
                let (at, faces) = (self.man.at, self.man.faces);
                self.man.stands_up(at, faces);
                self.folk = self.about();
                self.says("", if won { "He won't be getting up for a while." } else { "He takes your last coin, and leaves you in the rain." });
                match self.run.end {
                    Some(end) => self.ends(end),
                    None => self.enters(Scene::Free),
                }
            }
        }
    }

    fn dawns(&mut self, events: &mut Vec<Event>) {
        self.was_turned = Bar::ALL.into_iter().filter(|&bar| self.turned(bar)).collect();
        let hooked = self.run.hooked(&self.tuning.rules);
        self.day_after = match self.run.had {
            Some(vice) => Some(words::after(vice).to_string()),
            None if hooked => Some(words::WITHOUT.to_string()),
            None => None,
        };
        let rng = &mut self.rng;
        let came = self.run.dawns(&self.tuning.rules, || rng.f32());
        self.came = came.into_iter().map(|(later, bad)| Came { later, bad }).collect();
        events.push(Event::Dawn);
        self.cards(Card::Dawn);
    }

    /// How the man moves while he is not the buttons' to move, and what is seen of him.
    pub fn man_steps(&mut self, events: &mut Vec<Event>) {
        // He gets to a chair, sits back, and gets up again.
        if let Doing::Sits { up } = self.man.doing {
            let (seat, faces) = if self.scene == Scene::Passes(Passes::Home) || self.man.at.x > 0.5 { (STOOL, 0.0) } else { (den::CHAIR, NORTH) };
            let own = self.man.body();
            let back = own.seat_behind(crate::man::SEAT * crate::place::CM) / crate::place::M;
            let at = seat + Vec2::from_angle(faces) * back;
            self.man.at += (at - self.man.at) * 0.16;
            self.man.turns(faces);
            let ready = self.man.at.distance(at) < 0.08 && wrapped(self.man.faces - faces).abs() < 0.2;
            let by = if up { -DT / 0.9 } else if ready { DT / 1.1 } else { 0.0 };
            self.man.sat = (self.man.sat + by).clamp(0.0, 1.0);
            if up && self.man.sat <= 0.0 {
                self.man.begins(Doing::Walks);
            }
        } else {
            self.man.sat = (self.man.sat - DT).max(0.0);
        }
        if self.scene == Scene::Crate {
            self.man.at += (CRATE + vec2(-0.12, 0.62) - self.man.at) * 0.12;
            self.man.turns(NORTH);
        } else if self.scene == Scene::Case {
            if let Some(case) = self.case() {
                self.man.at += (case.him.0 - self.man.at) * 0.12;
                self.man.turns(case.him.1);
            }
        } else if !matches!(self.scene, Scene::Free | Scene::Phones | Scene::Fight | Scene::Passes(_)) {
            self.man.vel = Vec2::ZERO;
        }
        let hurt = if self.gauged() { (self.run.wounds as f32 / self.tuning.rules.full as f32 - 0.35).max(0.0) / 0.65 } else { 0.0 };
        if self.man.doing == Doing::Down {
            let ground = self.man.place.floor(self.man.at) * crate::place::M;
            lies(&mut self.man.person, &crate::man::body().build, Vec2::from_angle(self.man.faces) * -1.1, ground);
            return;
        }
        let dug = self.dug();
        self.man.is_made(&self.run);
        self.man.is_held(dug, hurt, self.tick);
        let speed = self.man.vel.length();
        let lands = self.man.feet.land(&self.man.person, speed);
        for (side, tread) in (0..).zip(lands) {
            if let Some(tread) = tread.filter(|_| speed > 0.2) {
                events.push(Event::Step { side, tread, earth: self.man.place == Place::Den });
            }
        }
        self.man.eye_follows(&self.tuning, dug);
        let _ = BY_DRAIN;
    }
}

/// How many letters a second a card is typed at.
pub const LETTERS: f32 = 42.0;

/// Whether one of the letters from `from` to `to` is heard: the first of a word of four or more,
/// so it goes by the words, and is no even rattle.
fn strikes(lines: &[String], from: usize, to: usize) -> bool {
    let mut at = 0;
    for line in lines {
        let mut word = at;
        for part in line.split(' ') {
            if part.len() >= 4 && (from..to).contains(&word) {
                return true;
            }
            word += part.len() + 1;
        }
        at += line.len();
    }
    false
}
