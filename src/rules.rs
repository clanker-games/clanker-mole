//! The rules of a run, with no picture and no words: four bars, suspicion, hours and what
//! each thing he does with them costs. They are the plan's scripted runs, `sim.py`, line
//! for line without its parts and its other districts, and `tests/rules.rs` holds them to
//! nights that `sim.py` played. Every number is in `tuning.toml`; nothing here or on the
//! screen counts on how long a bar is.

use serde::{Deserialize, Serialize};

/// The numbers. `tuning.toml` says what each is.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rules {
    pub nights: i32,
    pub hours: i32,
    pub full: i32,
    pub anger0: i32,
    pub wounds0: i32,
    pub fatigue0: i32,
    pub gloom0: i32,
    pub sus0: i32,
    pub scrap0: i32,
    pub sus_full: i32,
    pub sus_quiet: i32,
    pub sus_cameras: i32,
    pub sus_door: i32,
    pub sus_kind: i32,
    pub sus_cold: i32,
    pub sus_harsh: i32,
    pub sus_amends: i32,
    pub heat_every: i32,
    pub dear_by: i32,
    pub watch_by: i32,
    pub among_hours: i32,
    pub among: i32,
    pub among_gloom: i32,
    pub home_hours: i32,
    pub home_calm: i32,
    pub home_gloom: i32,
    pub grind: i32,
    pub streak: i32,
    pub streak_by: i32,
    pub least: i32,
    pub night_most: i32,
    pub sleep: i32,
    pub rest: i32,
    pub work: i32,
    pub worn: i32,
    pub gloomy: i32,
    pub bright: i32,
    pub mood: i32,
    pub heal: i32,
    pub heals_at: i32,
    pub way_up: i32,
    pub wall: i32,
    pub travel: i32,
    pub find: i32,
    pub wrath_nights: i32,
    pub wrath_ends: i32,
    pub amends: i32,
    pub amends_wounds: i32,
    pub amends_fatigue: i32,
    pub amends_help: i32,
    pub scar: i32,
    pub exhausted_hours: i32,
    pub exhausted_ends: i32,
    pub slept: i32,
    pub slept_anger: i32,
    pub despair_nights: i32,
    pub despair_ends: i32,
    pub crippled_ends: i32,
    pub win: f32,
    pub win_exhausted: f32,
    pub hurt_lose: i32,
    pub risky: f32,
    pub hurts: i32,
    pub watched: f32,
    pub blind: i32,
    pub vices: Vices,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tone {
    Kind,
    Cold,
    Harsh,
    Brutal,
}

/// One button of a case as the plan has it, before the night shifts it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Choice {
    pub id: String,
    pub tone: Tone,
    pub hours: i32,
    #[serde(default)]
    pub anger: i32,
    #[serde(default)]
    pub wounds: i32,
    #[serde(default)]
    pub fatigue: i32,
    #[serde(default)]
    pub gloom: i32,
    #[serde(default)]
    pub scrap: i32,
    /// The chance that it comes to a fight.
    #[serde(default)]
    pub risk: f32,
    /// In how many nights it shows what came of it, the chance that it went badly, and
    /// the anger and gloom of each.
    pub later: i32,
    pub bad: f32,
    pub badly: [i32; 2],
    pub well: [i32; 2],
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Case {
    pub id: String,
    pub choices: Vec<Choice>,
}

/// What helps now and costs later. The numbers of the four are in the order of
/// [`Vice::ALL`], and `tuning.toml` says what each is.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Vices {
    pub give: [i32; 4],
    pub dull: i32,
    pub fade: i32,
    pub hooked: i32,
    pub crave: i32,
    pub toll: i32,
    pub cough: i32,
    pub smoke_heal: i32,
    pub hangover: i32,
    pub coffee_back: i32,
    pub worms_sus: i32,
    pub worms_hours: i32,
}

/// One of these a night, at home, and one habit for all four.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Vice {
    Smoke,
    Drink,
    Coffee,
    Worms,
}

impl Vice {
    pub const ALL: [Vice; 4] = [Vice::Smoke, Vice::Drink, Vice::Coffee, Vice::Worms];

    /// The bar it helps.
    pub fn bar(self) -> Bar {
        [Bar::Anger, Bar::Gloom, Bar::Fatigue, Bar::Wounds][self as usize]
    }
}

/// What stays when he falls: one of these after each run.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Upgrade {
    Shovel,
    Breath,
    Lamp,
    Face,
    Stove,
    Reel,
    Sleeper,
    Cool,
    Start,
    Papers,
    Paper,
}

impl Upgrade {
    pub const ALL: [Upgrade; 11] = [
        Upgrade::Shovel,
        Upgrade::Breath,
        Upgrade::Lamp,
        Upgrade::Face,
        Upgrade::Stove,
        Upgrade::Reel,
        Upgrade::Sleeper,
        Upgrade::Cool,
        Upgrade::Start,
        Upgrade::Papers,
        Upgrade::Paper,
    ];
}

/// Why a button reads as it does tonight.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Why {
    Heat,
    Numb,
    Restless,
    Worn,
    Gloomy,
    Despair,
    OnFoot,
    Unseen,
    Breath,
}

/// Why a button is dark.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Shut {
    Hours,
    Scrap,
    Wrath,
    Weak,
}

/// A button as it reads tonight.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Shown {
    pub id: String,
    pub tone: Tone,
    pub hours: i32,
    pub anger: i32,
    pub wounds: i32,
    pub fatigue: i32,
    pub gloom: i32,
    pub scrap: i32,
    pub risk: f32,
    /// What it does to suspicion: never on the screen as a number.
    pub sus: i32,
    pub why: Vec<Why>,
    pub shut: Option<Shut>,
    pub later: Later,
}

/// What came of a choice, once it shows.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Later {
    /// The case and the choice it came of.
    pub case: String,
    pub id: String,
    /// The night it shows.
    pub night: i32,
    pub bad: f32,
    pub badly: [i32; 2],
    pub well: [i32; 2],
    /// Whether it went badly, for one that he has watched.
    pub seen: Option<bool>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum End {
    Found,
    Wrath,
    Despair,
    Dead,
    /// He is still there after the last night.
    Stands,
}

/// Whether a choice comes to blows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blows {
    None,
    /// The tunnel is near: he was gone before it began.
    Slipped,
    Fight,
}

/// How one of the bars stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Bar {
    Anger,
    Wounds,
    Fatigue,
    Gloom,
}

impl Bar {
    pub const ALL: [Bar; 4] = [Bar::Anger, Bar::Wounds, Bar::Fatigue, Bar::Gloom];
}

/// Everything the rules know of a run.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Run {
    pub night: i32,
    /// What is left of the night.
    pub hours: i32,
    pub anger: i32,
    pub wounds: i32,
    pub fatigue: i32,
    pub gloom: i32,
    pub scrap: i32,
    /// How near they are to knowing. Nothing on the screen may say this number.
    pub sus: i32,
    /// How long the anger bar is: coming back from wrath leaves it shorter.
    pub full: i32,
    /// Anger as the night's limit counts from.
    dusk: i32,
    /// The nights of wrath, counted from 1; 0 for none.
    pub wrath: i32,
    pub exhausted: bool,
    pub despair: bool,
    pub crippled: bool,
    low: i32,
    pub back: i32,
    pub crossed: i32,
    pub dug: i32,
    /// The hours dug tonight.
    pub dug_now: i32,
    pub ups: Vec<Upgrade>,
    /// The cases that are done.
    pub cases: usize,
    /// Which way anger went with each choice and what came of one, lately.
    moves: Vec<i32>,
    pub pending: Vec<Later>,
    pub blind: i32,
    pub watched: bool,
    /// How used to them he is, and the nights without since the last.
    pub habit: i32,
    dry: i32,
    /// Tonight has been settled: he had this one, or went without.
    pub had: Option<Vice>,
    settled: bool,
    pub last: Option<Vice>,
    /// He drank the evening before, or tonight; he smoked tonight; and the fatigue that is
    /// still to come of it.
    pub drunk: bool,
    smoked: bool,
    jitters: i32,
    pub homes: i32,
    pub evenings: i32,
    pub kinds: i32,
    pub harsh: i32,
    pub fights: i32,
    pub lost: i32,
    pub end: Option<End>,
}

impl Run {
    pub fn new(r: &Rules, ups: &[Upgrade]) -> Run {
        let mut run = Run {
            night: 0,
            hours: 0,
            anger: r.anger0,
            wounds: r.wounds0,
            fatigue: r.fatigue0,
            gloom: r.gloom0,
            scrap: r.scrap0,
            sus: r.sus0,
            full: r.full,
            dusk: r.anger0,
            wrath: 0,
            exhausted: false,
            despair: false,
            crippled: false,
            low: 0,
            back: 0,
            crossed: 0,
            dug: 0,
            dug_now: 0,
            ups: ups.to_vec(),
            cases: 0,
            moves: Vec::new(),
            pending: Vec::new(),
            blind: 0,
            watched: false,
            habit: 0,
            dry: 0,
            had: None,
            settled: false,
            last: None,
            drunk: false,
            smoked: false,
            jitters: 0,
            homes: 0,
            evenings: 0,
            kinds: 0,
            harsh: 0,
            fights: 0,
            lost: 0,
            end: None,
        };
        if run.has(Upgrade::Start) {
            run.dug = 3;
        }
        run
    }

    pub fn has(&self, up: Upgrade) -> bool {
        self.ups.contains(&up)
    }

    pub fn bar(&self, bar: Bar) -> i32 {
        match bar {
            Bar::Anger => self.anger,
            Bar::Wounds => self.wounds,
            Bar::Fatigue => self.fatigue,
            Bar::Gloom => self.gloom,
        }
    }

    pub fn long(&self, r: &Rules, bar: Bar) -> i32 {
        if bar == Bar::Anger { self.full } else { r.full }
    }

    /// Whether the tunnel comes up at the other end of the street.
    pub fn way_up(&self, r: &Rules) -> bool {
        self.dug >= r.way_up
    }

    /// How many times they have begun to look closer, and to ask for worse, by tonight.
    pub fn heat(&self, r: &Rules) -> (i32, i32) {
        let times = (self.night - 1 - i32::from(self.has(Upgrade::Paper))).max(0) / r.heat_every;
        ((times + 1) / 2, times / 2)
    }

    // ---- the bars

    fn angers(&mut self, r: &Rules, by: i32, outcome: bool, choice: bool) {
        let by = if by < 0 && choice { by - i32::from(self.has(Upgrade::Breath)) } else { by };
        self.anger = (self.anger + by).clamp(0, self.full);
        self.anger = self.anger.clamp(self.dusk - r.night_most, self.dusk + r.night_most);
        if by != 0 && outcome {
            self.moves.push(by.signum());
            if self.moves.len() > 8 {
                self.moves.remove(0);
            }
        }
    }

    fn wounded(&mut self, r: &Rules, by: i32) {
        if by > 0 && self.crippled {
            self.end = self.end.or(Some(End::Dead));
        }
        self.wounds = (self.wounds + by).clamp(0, r.full);
        if self.wounds >= r.full {
            self.crippled = true;
        }
    }

    fn tires(&mut self, r: &Rules, by: i32) {
        self.fatigue = (self.fatigue + by).clamp(0, r.full);
    }

    fn glooms(&mut self, r: &Rules, by: i32) {
        self.gloom = (self.gloom + by).clamp(0, r.full);
    }

    fn suspected(&mut self, r: &Rules, by: i32) {
        self.sus = (self.sus + by).max(0);
        if self.sus >= r.sus_full {
            self.end = self.end.or(Some(End::Found));
        }
    }

    /// The balancing: each move the same way in a row makes the next one that way smaller
    /// and one the other way bigger.
    fn shifted(&self, r: &Rules, by: i32) -> i32 {
        let Some(&last) = self.moves.last() else { return by };
        let row = self.moves.iter().rev().take_while(|&&way| way == last).count() as i32;
        let shift = -row.min(r.streak) * r.streak_by * last;
        match by.signum() {
            0 => 0,
            1 => (by + shift).max(r.least),
            _ => (by + shift).min(-r.least),
        }
    }

    // ---- a night

    /// The night begins, and `sorry` is one of wrath that he gives to those he hurt.
    pub fn begins(&mut self, r: &Rules, sorry: bool) {
        self.night += 1;
        (self.dug_now, self.watched) = (0, false);
        (self.had, self.settled) = (None, false);
        if self.night > r.nights {
            self.night = r.nights;
            self.end = Some(End::Stands);
            return;
        }
        self.hours = if self.exhausted { r.exhausted_hours } else { r.hours };
        self.low = if self.despair { self.low + 1 } else { 0 };
        if self.low > r.despair_nights {
            self.end = Some(End::Despair);
            return;
        }
        self.anger = (self.anger + r.grind).min(self.full);
        self.dusk = self.anger;
        let jitters = std::mem::take(&mut self.jitters);
        self.tires(r, jitters);
        if self.wrath > 0 {
            if self.wrath > r.wrath_nights + 2 * i32::from(self.has(Upgrade::Cool)) {
                self.end = Some(End::Wrath);
                return;
            }
            self.wrath += 1;
            if sorry {
                self.makes_amends(r);
            }
        }
    }

    /// The nights of wrath left, tonight with them, before it is all he is.
    pub fn wrath_left(&self, r: &Rules) -> i32 {
        r.wrath_nights + 2 * i32::from(self.has(Upgrade::Cool)) + 2 - self.wrath
    }

    fn makes_amends(&mut self, r: &Rules) {
        // The second time they believe him less.
        self.angers(r, -(r.amends - r.mood * self.back).max(0), false, false);
        self.wounded(r, r.amends_wounds);
        self.tires(r, r.amends_fatigue);
        self.glooms(r, -r.mood);
        self.sus += r.sus_amends;
        if self.sus >= r.sus_full {
            self.end = Some(End::Found);
        }
        if self.end.is_some() {
            return;
        }
        for _ in 0..r.amends_help {
            self.digs_on(r, true);
        }
        self.hours = 0;
        if self.anger <= r.wrath_ends {
            self.wrath = 0;
            self.back += 1;
            self.full -= r.scar;
        }
    }

    /// Exhausted, he sleeps the whole night, and it goes on without him.
    pub fn sleeps_through(&mut self, r: &Rules) {
        self.tires(r, -r.slept);
        self.angers(r, r.slept_anger, false, false);
        self.hours = 0;
    }

    /// A button as it reads tonight, after every shift, with the reason of each.
    fn shown(&self, r: &Rules, case: &str, o: &Choice) -> Shown {
        let (watch, dear) = self.heat(r);
        let mut why = Vec::new();
        let (mut anger, mut hours, mut fatigue) = (o.anger, o.hours, o.fatigue);
        if dear > 0 && o.tone == Tone::Harsh {
            anger += dear * r.dear_by;
            why.push(Why::Heat);
        }
        let shifted = self.shifted(r, anger);
        if shifted != anger {
            why.push(if shifted < anger { Why::Numb } else { Why::Restless });
            anger = shifted;
        }
        if o.tone == Tone::Kind && anger < 0 {
            for (on, word) in [(self.fatigue >= r.worn, Why::Worn), (self.gloom >= r.gloomy, Why::Gloomy)] {
                if on {
                    anger += r.mood;
                    why.push(word);
                }
            }
            anger = if self.despair { 0 } else { anger.min(0) };
            if self.despair {
                why.push(Why::Despair);
            }
        }
        if o.tone == Tone::Cold && self.despair && anger > 0 {
            anger = 0;
            why.push(Why::Despair);
        }
        if !self.way_up(r) {
            hours += r.travel;
            fatigue += r.travel * r.work;
            why.push(Why::OnFoot);
        }
        let mut sus = match o.tone {
            Tone::Kind => r.sus_kind + watch * r.watch_by,
            Tone::Cold => r.sus_cold + watch * r.watch_by,
            Tone::Harsh => r.sus_harsh,
            Tone::Brutal => 0,
        };
        if o.tone == Tone::Kind && self.has(Upgrade::Papers) && self.kinds == 0 {
            sus = 0;
            why.push(Why::Unseen);
        }
        let later = Later { case: case.into(), id: o.id.clone(), night: self.night + o.later, bad: o.bad, badly: o.badly, well: o.well, seen: None };
        Shown { id: o.id.clone(), tone: o.tone, hours, anger, wounds: o.wounds, fatigue, gloom: o.gloom, scrap: o.scrap, risk: o.risk, sus, why, shut: None, later }
    }

    /// Tonight's buttons. Those that he cannot press say why, and one at least is open
    /// unless he has no hours at all.
    pub fn options(&self, r: &Rules, case: &Case, brutal: &Choice) -> Vec<Shown> {
        let all = case.choices.iter().chain((self.wrath > 0).then_some(brutal));
        let mut all: Vec<Shown> = all.map(|o| self.shown(r, &case.id, o)).collect();
        for o in &mut all {
            o.shut = if o.hours > self.hours {
                Some(Shut::Hours)
            } else if o.scrap + self.scrap < 0 {
                Some(Shut::Scrap)
            } else {
                None
            };
        }
        // Each of these shuts nothing if it would shut all that is open.
        let mut shuts = |on: bool, shut: Shut, which: &dyn Fn(&Shown) -> bool| {
            if on && all.iter().any(|o| o.shut.is_none() && !which(o)) {
                for o in all.iter_mut().filter(|o| o.shut.is_none() && which(o)) {
                    o.shut = Some(shut);
                }
            }
        };
        shuts(self.wrath > 0, Shut::Wrath, &|o| o.tone == Tone::Kind);
        shuts(self.exhausted || self.crippled, Shut::Weak, &|o| o.risk >= r.risky || o.wounds >= r.hurts);
        all
    }

    /// He presses a button. `roll`, from 0 to 1, says whether it comes to blows.
    pub fn chooses(&mut self, r: &Rules, o: &Shown, roll: f32) -> Blows {
        self.cases += 1;
        self.hours -= o.hours;
        self.angers(r, o.anger, true, true);
        self.tires(r, o.fatigue);
        self.glooms(r, o.gloom);
        self.scrap += o.scrap;
        self.suspected(r, o.sus);
        if self.end.is_some() {
            return Blows::None;
        }
        self.harsh += i32::from(o.tone == Tone::Harsh);
        self.kinds += i32::from(o.tone == Tone::Kind);
        if o.wounds != 0 {
            self.wounded(r, o.wounds);
        }
        self.pending.push(o.later.clone());
        if o.id == "cams" {
            self.blind = r.blind;
        }
        if self.end.is_some() || roll >= o.risk {
            return Blows::None;
        }
        if o.tone != Tone::Brutal && self.way_up(r) {
            return Blows::Slipped;
        }
        self.fights += 1;
        self.tires(r, r.work);
        Blows::Fight
    }

    /// How likely he wins a fight, for one that nobody plays.
    pub fn wins(&self, r: &Rules) -> f32 {
        if self.wrath > 0 {
            1.0
        } else if self.exhausted {
            r.win_exhausted
        } else {
            r.win
        }
    }

    pub fn fought(&mut self, r: &Rules, won: bool) {
        if !won {
            self.lost += 1;
            self.wounded(r, r.hurt_lose);
        }
    }

    /// What will have come of an earlier choice by tomorrow, if anything.
    pub fn due(&self) -> Option<&Later> {
        self.pending.iter().find(|later| later.night <= self.night)
    }

    pub fn can_watch(&self) -> bool {
        self.hours > 0 && self.blind == 0 && !self.watched && self.due().is_some()
    }

    /// He sits at a camera for an hour, and sees what comes of an earlier choice. While he
    /// watches he can still nudge it, so it goes badly less often.
    pub fn watches(&mut self, r: &Rules, roll: f32) {
        self.hours -= 1;
        self.watched = true;
        let share = if self.has(Upgrade::Reel) { 0.0 } else { r.watched };
        let night = self.night;
        if let Some(later) = self.pending.iter_mut().find(|later| later.night <= night) {
            later.seen = Some(roll < later.bad * share);
        }
    }

    pub fn among_hours(&self, r: &Rules) -> i32 {
        (r.among_hours - i32::from(self.has(Upgrade::Face))).max(1)
    }

    /// An evening among them, to be seen.
    pub fn sits_among(&mut self, r: &Rules) {
        self.hours -= self.among_hours(r);
        self.sus = (self.sus - r.among).max(0);
        self.glooms(r, r.among_gloom);
        self.evenings += 1;
    }

    pub fn home_hours(&self, r: &Rules) -> i32 {
        let short = self.has(Upgrade::Stove) && (self.homes + 1) % 2 == 0;
        (r.home_hours - i32::from(short)).max(1)
    }

    /// What an evening by the stove does to anger and gloom.
    pub fn home(&self, r: &Rules) -> (i32, i32) {
        let gloom = r.home_gloom * (1 + i32::from(self.way_up(r)) + i32::from(self.has(Upgrade::Lamp)));
        (-r.home_calm - i32::from(self.has(Upgrade::Breath)), -gloom)
    }

    pub fn stays_home(&mut self, r: &Rules) {
        self.hours -= self.home_hours(r);
        let (_, gloom) = self.home(r);
        self.angers(r, -r.home_calm, false, true);
        self.glooms(r, gloom);
        self.homes += 1;
    }

    // ---- what helps now and costs later

    fn moves_bar(&mut self, r: &Rules, bar: Bar, by: i32) {
        match bar {
            Bar::Anger => self.angers(r, by, false, false),
            Bar::Wounds => self.wounded(r, by),
            Bar::Fatigue => self.tires(r, by),
            Bar::Gloom => self.glooms(r, by),
        }
    }

    /// What one would take off its bar tonight: less, the more he is used to them.
    pub fn gives(&self, r: &Rules, vice: Vice) -> i32 {
        (r.vices.give[vice as usize] - r.vices.dull * self.habit).max(1)
    }

    /// Whether he can have one yet tonight.
    pub fn can_have(&self) -> bool {
        !self.settled
    }

    pub fn hooked(&self, r: &Rules) -> bool {
        self.habit >= r.vices.hooked
    }

    pub fn has_one(&mut self, r: &Rules, vice: Vice) {
        let v = &r.vices;
        (self.drunk, self.smoked, self.settled) = (false, false, true);
        self.moves_bar(r, vice.bar(), -self.gives(r, vice));
        let was = self.habit;
        self.habit += 1;
        self.dry = 0;
        match vice {
            Vice::Smoke => {
                self.smoked = true;
                if was >= v.hooked - 1 {
                    self.wounded(r, v.cough);
                }
            }
            Vice::Drink => (self.drunk, self.jitters) = (true, v.hangover),
            Vice::Coffee => self.jitters = v.coffee_back,
            Vice::Worms => {
                self.sus += v.worms_sus;
                self.hours += v.worms_hours;
            }
        }
        (self.had, self.last) = (Some(vice), Some(vice));
        self.grayer(r);
    }

    /// The evening goes by without one, which matters to one who is hooked.
    pub fn goes_without(&mut self, r: &Rules) {
        (self.drunk, self.smoked, self.settled) = (false, false, true);
        if let Some(last) = self.last
            && self.hooked(r)
        {
            self.moves_bar(r, last.bar(), r.vices.crave);
        }
        self.dry += 1;
        if self.dry % r.vices.fade == 0 {
            self.habit = (self.habit - 1).max(0);
        }
        self.grayer(r);
    }

    /// Once hooked, every evening is a little grayer. And who was seen at the worms is found.
    fn grayer(&mut self, r: &Rules) {
        if self.hooked(r) {
            self.glooms(r, r.vices.toll);
        }
        self.suspected(r, 0);
    }

    pub fn rests(&mut self, r: &Rules) {
        self.hours -= 1;
        self.tires(r, -r.rest);
    }

    pub fn can_dig(&self, r: &Rules) -> bool {
        self.hours > 0 && !self.crippled && self.dug < r.wall
    }

    /// An hour of digging.
    pub fn digs(&mut self, r: &Rules) {
        self.hours -= 1;
        self.dug_now += 1;
        self.digs_on(r, false);
        if self.dug_now == 3 && self.has(Upgrade::Shovel) {
            self.digs_on(r, true);
        }
    }

    fn digs_on(&mut self, r: &Rules, free: bool) {
        if self.dug >= r.wall {
            return;
        }
        self.dug += 1;
        if !free {
            self.tires(r, r.work);
        }
        if self.dug == r.way_up || self.dug == r.wall {
            self.scrap += r.find;
        }
    }

    /// The night is over, and he sleeps by day. `rolls` gives a number from 0 to 1 for each
    /// thing that shows and that he did not watch. Gives what showed, and whether it went
    /// badly.
    pub fn dawns(&mut self, r: &Rules, mut rolls: impl FnMut() -> f32) -> Vec<(Later, bool)> {
        self.blind = (self.blind - 1).max(0);
        if !self.settled {
            self.goes_without(r);
        }
        let (due, rest): (Vec<Later>, Vec<Later>) = self.pending.drain(..).partition(|later| later.night <= self.night);
        self.pending = rest;
        let mut came = Vec::new();
        for later in due {
            let bad = later.seen.unwrap_or_else(|| rolls() < later.bad);
            let [anger, gloom] = if bad { later.badly } else { later.well };
            self.angers(r, self.shifted(r, anger), true, false);
            self.glooms(r, gloom);
            came.push((later, bad));
        }
        self.turns(r);
        self.tires(r, -r.sleep - if self.has(Upgrade::Sleeper) { 2 } else { 0 });
        if self.fatigue <= r.heals_at {
            let less = if self.smoked { r.vices.smoke_heal } else { 0 };
            self.wounded(r, -(r.heal - less).max(0));
        }
        if self.gloom >= r.gloomy {
            self.angers(r, r.mood, false, false);
        } else if self.gloom <= r.bright {
            self.angers(r, -r.mood, false, false);
        }
        came
    }

    /// What is full turns, and what has gone down far enough turns back.
    fn turns(&mut self, r: &Rules) {
        if self.wrath == 0 && self.anger >= self.full {
            self.wrath = 1;
            self.crossed += 1;
        }
        let turned = |on: bool, bar: i32, ends: i32| if bar >= r.full { true } else { on && bar > ends };
        self.exhausted = turned(self.exhausted, self.fatigue, r.exhausted_ends);
        self.despair = turned(self.despair, self.gloom, r.despair_ends);
        self.crippled = turned(self.crippled, self.wounds, r.crippled_ends);
    }
}
