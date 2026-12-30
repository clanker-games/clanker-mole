//! The rules of a run, with no picture and no words: four bars, suspicion, hours and what
//! each thing he does with them costs. They are the plan's scripted runs, `sim.py`, line
//! for line without its other districts and its upgrade for parts, and `tests/rules.rs` holds them to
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
    pub way_up: f32,
    pub doctor: f32,
    pub wall: f32,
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
    pub eyes: bool,
    pub eyes_from: i32,
    pub sus_most: i32,
    pub haunt: bool,
    pub haunts: i32,
    pub haunt_after: i32,
    pub numb_at: i32,
    pub numb: f32,
    pub numb_calm: f32,
    pub vices: Vices,
    pub gear: Gears,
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

/// His body: what he straps on, what he loses and what is put in its place.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Gears {
    pub price: i32,
    pub claws: f32,
    pub claws_sus: i32,
    pub gloves: i32,
    pub lens: f32,
    pub vest: i32,
    pub braces: i32,
    pub brace_hours: i32,
    pub soles: i32,
    pub part_price: i32,
    pub part_calm: i32,
    pub part_sus: i32,
    pub part_floor: i32,
    pub part_tires: i32,
    pub settle: i32,
    pub reject_wounds: i32,
    pub reject_anger: i32,
    pub drill: f32,
    pub win: f32,
    pub flee: f32,
    pub sleep: i32,
    pub hurt_from: i32,
    pub hurt: i32,
    pub hurt_most: i32,
    pub main_hours: i32,
    pub stand: i32,
    pub stand_tired: i32,
    pub peg_heard: i32,
    pub patience: i32,
    pub forced_gloom: i32,
    pub bare_hour: i32,
    pub buyer_from: i32,
    pub sale_wounds: i32,
    pub sale: i32,
    pub eases: [i32; 2],
}

/// The four places on his body. Each holds one thing he has strapped on, one bionic, or
/// nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Slot {
    Hand,
    Legs,
    Heart,
    Eye,
}

impl Slot {
    pub const ALL: [Slot; 4] = [Slot::Hand, Slot::Legs, Slot::Heart, Slot::Eye];
}

/// What he can strap on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Gear {
    Claws,
    Gloves,
    Braces,
    Soles,
    Vest,
    Lens,
}

impl Gear {
    pub const ALL: [Gear; 6] = [Gear::Claws, Gear::Gloves, Gear::Braces, Gear::Soles, Gear::Vest, Gear::Lens];

    pub fn slot(self) -> Slot {
        match self {
            Gear::Claws | Gear::Gloves => Slot::Hand,
            Gear::Braces | Gear::Soles => Slot::Legs,
            Gear::Vest => Slot::Heart,
            Gear::Lens => Slot::Eye,
        }
    }
}

/// How one of the four places is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Own,
    Wears(Gear),
    Bare,
    StandIn,
    Bionic,
}

/// What the buyer takes the worst off.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Worst {
    Bar(Bar),
    Suspicion,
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
    /// The balancing: less of the same.
    Used,
    /// Anger so high that he feels less.
    Numb,
    Restless,
    Worn,
    Gloomy,
    Despair,
    OnFoot,
    Unseen,
    Breath,
    Drill,
    Leg,
    NoEyes,
    Eyes,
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
    /// The gloom and the fatigue that he doesn't feel yet.
    skip: [i32; 2],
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
    /// The hours of digging that are done: a drill hand does three in one.
    pub dug: f32,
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
    /// How closely the street watches tonight: 0, 1 or 2.
    pub eyes: i32,
    /// The choices since the last kind one, and whether that weighed on him tonight.
    pub hard: i32,
    pub haunted: bool,
    /// The gloom and fatigue he has not felt, and whether they came down on him tonight.
    owed: [i32; 2],
    pub landed: bool,
    /// The bionics he has, and the nights until the last one has settled.
    pub parts: Vec<Slot>,
    pub settling: i32,
    pub rejected: bool,
    /// The place with nothing in it, whether something stands in, and the nights since.
    pub empty: Option<Slot>,
    pub stub: bool,
    pub gone: i32,
    /// What he owns to strap on, and what he wears.
    pub own: Vec<Gear>,
    pub on: Vec<Gear>,
    /// The nights of the buyer and of the accident; 0 for not yet.
    pub sold: i32,
    pub hurt_at: i32,
    /// Half of a tiredness, from digging with a stand-in for a hand.
    half: bool,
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
            dug: 0.0,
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
            eyes: 1,
            hard: 0,
            haunted: false,
            owed: [0; 2],
            landed: false,
            parts: Vec::new(),
            settling: 0,
            rejected: false,
            empty: None,
            stub: false,
            gone: 0,
            own: Vec::new(),
            on: Vec::new(),
            sold: 0,
            hurt_at: 0,
            half: false,
            end: None,
        };
        if run.has(Upgrade::Start) {
            run.dug = 3.0;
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
        self.gloom = (self.gloom + by).clamp(self.floor(r), r.full);
    }

    /// Each bionic leaves a little gloom that never goes.
    pub fn floor(&self, r: &Rules) -> i32 {
        r.gear.part_floor * self.parts.len() as i32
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

    /// The night begins, and `sorry` is one of wrath that he gives to those he hurt. `eyes`,
    /// 0, 1 or 2, is how closely the street watches.
    pub fn begins(&mut self, r: &Rules, sorry: bool, eyes: i32) {
        self.night += 1;
        self.eyes = if !r.eyes { 1 } else if self.night < r.eyes_from { eyes.min(1) } else { eyes };
        (self.haunted, self.landed, self.rejected) = (false, false, false);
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
        if self.anger < r.numb_at && self.owed != [0; 2] {
            let [gloom, fatigue] = std::mem::take(&mut self.owed);
            self.glooms(r, gloom);
            self.tires(r, fatigue);
            self.landed = true;
        }
        let jitters = std::mem::take(&mut self.jitters);
        self.tires(r, jitters);
        if self.settling > 0 {
            self.glooms(r, r.mood);
            self.settling -= 1;
        }
        if self.wrath > 0 {
            if self.wrath > r.wrath_nights + 2 * i32::from(self.has(Upgrade::Cool)) {
                self.end = Some(End::Wrath);
                return;
            }
            self.wrath += 1;
            if sorry {
                self.makes_amends(r);
            }
            if self.end.is_some() {
                return;
            }
        }
        if r.haunt && self.hard >= r.haunt_after {
            self.glooms(r, r.haunts);
            self.haunted = true;
        }
    }

    /// The nights of wrath left, tonight with them, before it is all he is.
    pub fn wrath_left(&self, r: &Rules) -> i32 {
        r.wrath_nights + 2 * i32::from(self.has(Upgrade::Cool)) + 2 - self.wrath
    }

    /// What a night given to those he hurt takes off his anger: the second time they believe
    /// him less.
    pub fn amends(&self, r: &Rules) -> i32 {
        (r.amends - r.mood * (self.back + self.parts.len() as i32 / 2)).max(0)
    }

    fn makes_amends(&mut self, r: &Rules) {
        // The second time they believe him less.
        self.angers(r, -self.amends(r), false, false);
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
            self.digs_on(r, 1.0);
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
            why.push(if shifted < anger { Why::Used } else { Why::Restless });
            anger = shifted;
        }
        if o.tone == Tone::Kind && anger < 0 {
            for (on, word) in [(self.fatigue >= r.worn, Why::Worn), (self.gloom >= r.gloomy, Why::Gloomy), (self.parts.contains(&Slot::Hand), Why::Drill)] {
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
        if !self.way_up(r) && !self.parts.contains(&Slot::Legs) {
            hours += r.travel;
            fatigue += r.travel * r.work;
            why.push(Why::OnFoot);
        }
        // Numb with anger, he feels less of what a cruel choice does to him, for now, and less
        // of the good of a kind one.
        let (mut gloom, mut skip) = (o.gloom, [0; 2]);
        if self.anger >= r.numb_at && anger != 0 {
            why.push(Why::Numb);
            if anger > 0 {
                let feels = |by: i32| if by > 0 { (by as f32 * r.numb) as i32 } else { by };
                skip = [gloom - feels(gloom), fatigue - feels(fatigue)];
                (gloom, fatigue) = (feels(gloom), feels(fatigue));
            } else {
                anger = (-(-anger as f32 * r.numb_calm).round_ties_even() as i32).min(-1);
            }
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
        if o.tone == Tone::Kind && self.wears(Gear::Claws) {
            sus += r.gear.claws_sus;
        }
        if o.tone == Tone::Harsh && self.wears(Gear::Gloves) {
            anger -= r.gear.gloves;
        }
        if o.tone == Tone::Cold && self.wears(Gear::Soles) {
            sus = (sus - r.gear.soles).max(0);
        }
        let lame = self.lack(Slot::Legs);
        if lame > 0.0 {
            fatigue += (r.work as f32 * lame) as i32;
            hours += i32::from(lame == 1.0 && o.tone != Tone::Harsh);
            why.push(Why::Leg);
        }
        if r.eyes {
            sus = (sus * self.eyes).min(r.sus_most);
            if self.eyes != 1 {
                why.push(if self.eyes == 0 { Why::NoEyes } else { Why::Eyes });
            }
        }
        let later = Later { case: case.into(), id: o.id.clone(), night: self.night + o.later, bad: o.bad, badly: o.badly, well: o.well, seen: None };
        Shown { id: o.id.clone(), tone: o.tone, hours, anger, wounds: o.wounds, fatigue, gloom, scrap: o.scrap, risk: o.risk, sus, why, shut: None, skip, later }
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

    /// He presses a button. `rolls`, from 0 to 1, say whether it comes to blows, and whether
    /// legs of steel are quicker than those.
    pub fn chooses(&mut self, r: &Rules, o: &Shown, mut rolls: impl FnMut() -> f32) -> Blows {
        self.cases += 1;
        self.hours -= o.hours;
        self.owed = [self.owed[0] + o.skip[0], self.owed[1] + o.skip[1]];
        self.hard = if o.tone == Tone::Kind { 0 } else { self.hard + 1 };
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
        if self.end.is_some() || rolls() >= o.risk {
            return Blows::None;
        }
        if o.tone != Tone::Brutal && self.way_up(r) {
            return Blows::Slipped;
        }
        if self.parts.contains(&Slot::Legs) && rolls() < r.gear.flee {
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
            let by = if self.parts.contains(&Slot::Hand) {
                r.gear.win
            } else if self.wears(Gear::Claws) {
                r.gear.claws
            } else {
                -0.2 * self.lack(Slot::Hand)
            };
            (r.win + by).min(0.95)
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
        (self.hours > 0 || self.parts.contains(&Slot::Eye)) && self.blind == 0 && !self.watched && self.due().is_some()
    }

    /// The hours it takes to watch: none for one with a camera for an eye.
    pub fn watch_hours(&self) -> i32 {
        i32::from(!self.parts.contains(&Slot::Eye))
    }

    /// He sits at a camera for an hour, and sees what comes of an earlier choice. While he
    /// watches he can still nudge it, so it goes badly less often, unless he has one eye.
    pub fn watches(&mut self, r: &Rules, roll: f32) {
        self.hours -= self.watch_hours();
        self.watched = true;
        let share = if self.lack(Slot::Eye) == 1.0 {
            1.0
        } else if self.has(Upgrade::Reel) || self.parts.contains(&Slot::Eye) {
            0.0
        } else if self.wears(Gear::Lens) {
            r.watched * r.gear.lens
        } else {
            r.watched
        };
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

    // ---- his body

    pub fn wears(&self, gear: Gear) -> bool {
        self.on.contains(&gear)
    }

    pub fn place(&self, slot: Slot) -> Place {
        if self.parts.contains(&slot) {
            Place::Bionic
        } else if self.empty == Some(slot) {
            if self.stub { Place::StandIn } else { Place::Bare }
        } else {
            self.on.iter().find(|gear| gear.slot() == slot).map_or(Place::Own, |&gear| Place::Wears(gear))
        }
    }

    /// How much he misses it: all of it, or half with something that stands in.
    pub fn lack(&self, slot: Slot) -> f32 {
        match self.place(slot) {
            Place::Bare => 1.0,
            Place::StandIn => 0.5,
            _ => 0.0,
        }
    }

    /// Whether he can put this on: a place that is his own still, and the scrap, once.
    pub fn can_strap(&self, r: &Rules, gear: Gear) -> bool {
        let free = matches!(self.place(gear.slot()), Place::Own | Place::Wears(_));
        free && !self.wears(gear) && (self.own.contains(&gear) || self.scrap >= r.gear.price)
    }

    /// One thing to a place: what was there comes off, and is his still.
    pub fn straps(&mut self, r: &Rules, gear: Gear) {
        if !self.own.contains(&gear) {
            self.scrap -= r.gear.price;
            self.own.push(gear);
        }
        self.on.retain(|other| other.slot() != gear.slot());
        self.on.push(gear);
    }

    pub fn takes_off(&mut self, gear: Gear) {
        self.on.retain(|other| *other != gear);
    }

    /// Whether the doctor behind the wall would put a bionic there: for scrap, or for nothing
    /// to one who is crippled.
    pub fn can_fit(&self, r: &Rules, slot: Slot) -> bool {
        self.dug >= r.doctor && !self.parts.contains(&slot) && self.end.is_none() && (self.crippled || self.scrap >= r.gear.part_price)
    }

    pub fn fits(&mut self, r: &Rules, slot: Slot) {
        if self.crippled {
            self.fitted(r, slot, true);
            self.wounds = r.crippled_ends;
        } else {
            self.scrap -= r.gear.part_price;
            self.fitted(r, slot, false);
        }
    }

    /// A body takes one at a time: before the last has settled, it fights the next.
    fn fitted(&mut self, r: &Rules, slot: Slot, free: bool) {
        self.rejected = self.settling > 0 && !free;
        if self.rejected {
            self.wounded(r, r.gear.reject_wounds);
            self.angers(r, r.gear.reject_anger, false, false);
        } else {
            self.angers(r, -r.gear.part_calm, false, false);
            self.sus = (self.sus - r.gear.part_sus).max(0);
        }
        self.parts.push(slot);
        self.on.retain(|gear| gear.slot() != slot);
        if self.empty == Some(slot) {
            (self.empty, self.stub) = (None, false);
        }
        self.tires(r, r.gear.part_tires);
        self.settling = r.gear.settle;
        self.glooms(r, 0);
    }

    fn loses(&mut self, r: &Rules, slot: Slot, wounds: i32) {
        self.wounds = self.wounds.max((self.wounds + wounds).min(r.gear.hurt_most));
        (self.empty, self.stub, self.gone) = (Some(slot), false, 0);
        self.on.retain(|gear| gear.slot() != slot);
        self.own.retain(|gear| gear.slot() != slot);
    }

    /// The places that are still his own flesh.
    pub fn flesh(&self) -> Vec<Slot> {
        Slot::ALL.into_iter().filter(|slot| !self.parts.contains(slot)).collect()
    }

    /// Whether the great job is tonight, which is where the roof comes down on him.
    pub fn is_hurt_tonight(&self, r: &Rules) -> bool {
        self.end.is_none() && self.hurt_at == 0 && self.hours > 0 && self.wrath == 0 && self.night >= r.gear.hurt_from && !self.flesh().is_empty()
    }

    /// The night goes on it, and on the digging it did. `pick` is one of those that he has.
    pub fn is_hurt(&mut self, r: &Rules, pick: Slot) {
        self.hurt_at = self.night;
        self.hours = 0;
        for _ in 0..r.gear.main_hours {
            self.digs_on(r, 1.0);
        }
        if self.empty.is_some() {
            // Where there is nothing it falls on nothing, and their doctor comes at once.
            self.wounds = self.wounds.max((self.wounds + r.gear.hurt).min(r.gear.hurt_most));
            self.gone = r.gear.patience;
        } else {
            self.loses(r, pick, r.gear.hurt);
        }
    }

    /// Whether the buyer is there tonight: once in a run, when things look worst.
    pub fn is_offered(&self, r: &Rules) -> bool {
        let high = [self.anger >= 18, self.gloom >= 15, self.wounds >= 14, self.fatigue >= 17, self.sus >= 13].into_iter().filter(|&on| on).count();
        self.end.is_none() && self.sold == 0 && self.empty.is_none() && self.night >= r.gear.buyer_from && !self.flesh().is_empty() && (high >= 3 || self.wrath > 0 && self.anger >= 14 || self.despair)
    }

    pub fn refuses(&mut self) {
        self.sold = self.night;
    }

    fn worst(&self) -> Worst {
        let all = [
            (self.anger as f32 / 22.0, Worst::Bar(Bar::Anger)),
            (self.fatigue as f32 / 22.0, Worst::Bar(Bar::Fatigue)),
            (self.gloom as f32 / 20.0, Worst::Bar(Bar::Gloom)),
            (self.sus as f32 / 16.0, Worst::Suspicion),
            (self.wounds as f32 / 20.0, Worst::Bar(Bar::Wounds)),
        ];
        all.into_iter().fold((-1.0, Worst::Suspicion), |best, one| if one.0 >= best.0 { one } else { best }).1
    }

    /// He sells one of them, for scrap and for help with what is worst. Gives what that was.
    pub fn sells(&mut self, r: &Rules, slot: Slot) -> [(Worst, i32); 2] {
        self.sold = self.night;
        self.loses(r, slot, r.gear.sale_wounds);
        let helped = r.gear.eases.map(|by| {
            let worst = self.worst();
            match worst {
                Worst::Suspicion => self.sus = (self.sus - by).max(0),
                Worst::Bar(Bar::Anger) => self.anger = (self.anger - by).max(0),
                Worst::Bar(bar) => self.moves_bar(r, bar, -by),
            }
            (worst, by)
        });
        self.scrap += r.gear.sale;
        helped
    }

    /// Whether there is a cheap thing to buy for an empty place tonight.
    pub fn can_stand_in(&self, r: &Rules) -> bool {
        self.empty.is_some() && !self.stub && self.scrap >= r.gear.stand && self.gone < r.gear.patience
    }

    /// A night with a place empty, after he has bought something for it or not. After some
    /// nights the Works fits a bionic whether he asked or not: then this is true.
    pub fn limps(&mut self, r: &Rules, buys: bool) -> bool {
        let Some(slot) = self.empty else { return false };
        self.gone += 1;
        if self.gone > r.gear.patience {
            self.fitted(r, slot, true);
            self.glooms(r, r.gear.forced_gloom);
            return true;
        }
        if buys {
            self.scrap -= r.gear.stand;
            self.stub = true;
        }
        if self.stub {
            self.tires(r, r.gear.stand_tired);
            if slot == Slot::Legs {
                self.suspected(r, r.gear.peg_heard);
            }
        } else {
            self.hours = (self.hours - r.gear.bare_hour).max(0);
        }
        false
    }

    pub fn rests(&mut self, r: &Rules) {
        self.hours -= 1;
        self.tires(r, -r.rest);
    }

    pub fn can_dig(&self, r: &Rules) -> bool {
        self.hours > 0 && !self.crippled && self.dug < r.wall
    }

    /// How much one hour of his digging does.
    pub fn an_hour_digs(&self, r: &Rules) -> f32 {
        if self.parts.contains(&Slot::Hand) { r.gear.drill } else { 1.0 - 0.5 * self.lack(Slot::Hand) }
    }

    /// An hour of digging. The third in a night brings another for nothing, to one with a
    /// shovel that stays, and to one with claws.
    pub fn digs(&mut self, r: &Rules) {
        self.hours -= 1;
        self.dug_now += 1;
        let more = if self.dug_now == 3 { i32::from(self.has(Upgrade::Shovel)) + i32::from(self.wears(Gear::Claws)) } else { 0 };
        let by = self.an_hour_digs(r);
        if self.dug >= r.wall {
            return;
        }
        let mut tires = r.work;
        if self.wears(Gear::Braces) {
            // The hours for nothing count as the first ones, which the braces would have eased.
            let eased = if self.dug_now < r.gear.brace_hours { 1 } else if self.dug_now == r.gear.brace_hours { 1 - more } else { 0 };
            tires -= r.gear.braces * eased;
        }
        match self.lack(Slot::Hand) {
            0.0 => {}
            1.0 => tires += 1,
            _ => {
                tires += i32::from(self.half);
                self.half = !self.half;
            }
        }
        self.tires(r, tires);
        for _ in 0..=more {
            self.digs_on(r, by);
        }
    }

    fn digs_on(&mut self, r: &Rules, by: f32) {
        if self.dug >= r.wall {
            return;
        }
        // What comes up, and what is behind the wall, begins on a new face.
        let next = [r.way_up, r.doctor, r.wall].into_iter().find(|&end| self.dug < end).unwrap_or(r.wall);
        self.dug = (self.dug + by).min(next);
        if self.dug == r.way_up || self.dug == r.doctor {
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
        let heart = if self.parts.contains(&Slot::Heart) {
            r.gear.sleep
        } else if self.wears(Gear::Vest) {
            r.gear.vest
        } else {
            (-4.0 * self.lack(Slot::Heart)) as i32
        };
        self.tires(r, -(r.sleep + heart + if self.has(Upgrade::Sleeper) { 2 } else { 0 }));
        if self.fatigue <= r.heals_at {
            let less = if self.smoked { r.vices.smoke_heal } else { 0 };
            self.wounded(r, -(r.heal - less).max(0));
        }
        if self.gloom >= r.gloomy {
            self.angers(r, r.mood, false, false);
        } else if self.gloom <= r.bright && !self.parts.contains(&Slot::Eye) {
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
        self.despair = turned(self.despair, self.gloom, r.despair_ends.max(self.floor(r) + 1));
        self.crippled = turned(self.crippled, self.wounds, r.crippled_ends);
    }
}
