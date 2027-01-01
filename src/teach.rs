//! What a newcomer is told: each thing once, in a line, when it first matters to him. The
//! words are `words`'; here is when each is said, and what in his den and in the street still
//! wears its name because he has never used it.
//!
//! What he has been told is kept with [`crate::night::Kept`], so it doesn't come back in later
//! runs. `teach` in `tuning.toml` and a row in the menu bring it all back.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::man::Doing;
use crate::night::{BED, CRATE, GIN, STOOL, Scene, Spot};
use crate::place::{HATCH, Place};
use crate::rules::{Bar, End};
use crate::{TEACH, World, den, flesh, words};

/// How often the game explains itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Teach {
    /// Each thing once.
    Once,
    /// Each thing once in every run.
    Always,
    Never,
}

/// Something he is told.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum How {
    /// How to look round in the street.
    Look,
    /// What a choice spends and does.
    Case,
    /// What it means that people go quiet.
    Quiet,
    /// What brings a bar down that is nearly full.
    High,
    /// Why he would watch the screens.
    Watch,
    /// Why he would dig.
    Dig,
    /// How he comes back from each bar that is full.
    Wrath,
    Crippled,
    Exhausted,
    Despair,
}

/// A line that waits or shows, with the seconds it has shown.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Lesson {
    pub how: How,
    pub time: f32,
}

/// A name over a thing that he could use and never has.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tag {
    pub spot: Spot,
    pub at: Vec3,
    pub name: &'static str,
}

/// What marks a line of [`crate::night::Kept::heard`] as one of these.
const MARK: &str = "how:";
/// When the eye turns to his tunnel, stays on it, and turns back, in seconds.
const TURNS: f32 = 1.2;
const STAYS: f32 = 6.0;
pub const SEEN: f32 = STAYS + 0.9;

impl How {
    /// Whether it is about what he is at now: it shows then, and waits else.
    fn fits(self, world: &World) -> bool {
        let free = |place: Place| world.scene == Scene::Free && world.man.place == place && world.man.doing == Doing::Walks;
        match self {
            How::Case => world.scene == Scene::Case,
            How::Wrath => world.scene == Scene::Sorry,
            How::Exhausted => world.scene == Scene::Tired,
            How::Look => free(Place::Street),
            // Not on his way to the night's case: he has enough to read there.
            How::Quiet => free(Place::Street) && !world.case_on,
            How::Watch | How::High | How::Dig => free(Place::Den) && !world.case_on,
            How::Crippled | How::Despair => free(Place::Den),
        }
    }

    /// Whether it stays for as long as the buttons that it is about.
    fn stays(self) -> bool {
        matches!(self, How::Case | How::Wrath | How::Exhausted)
    }
}

/// What a thing that he has used is remembered by.
fn used(spot: Spot) -> String {
    format!("used_{spot:?}").to_lowercase()
}

fn smooth(share: f32) -> f32 {
    let x = share.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

impl World {
    /// Whether he has been told of this, or has done it.
    pub fn knows(&self, what: &str) -> bool {
        self.tuning.teach == Teach::Never || self.kept.heard.iter().any(|heard| heard.strip_prefix(MARK) == Some(what))
    }

    pub fn learns(&mut self, what: &str) {
        if !self.kept.heard.iter().any(|heard| heard.strip_prefix(MARK) == Some(what)) {
            self.kept.heard.push(format!("{MARK}{what}"));
        }
    }

    /// He is told everything again, from now on.
    pub fn forgets(&mut self) {
        self.lessons.clear();
        self.kept.heard.retain(|heard| !heard.starts_with(MARK));
        self.saved.heard.retain(|heard| !heard.starts_with(MARK));
    }

    /// The line that shows now.
    pub fn lesson(&self) -> Option<Lesson> {
        self.lessons.iter().find(|lesson| lesson.how.fits(self)).copied()
    }

    /// Goes on by a step: what is new to him now, and the line that shows.
    pub fn teaches(&mut self, pressed: &Input) {
        if pressed.held(TEACH) {
            self.forgets();
        }
        if self.tuning.teach == Teach::Never {
            return self.lessons.clear();
        }
        if !self.kept.opened {
            return;
        }
        for how in [How::Look, How::Case, How::Quiet, How::High, How::Watch, How::Dig, How::Wrath, How::Crippled, How::Exhausted, How::Despair] {
            if !self.knows(words::how(how).0) && !self.lessons.iter().any(|lesson| lesson.how == how) && how.fits(self) && self.is_new(how) {
                self.lessons.push(Lesson { how, time: 0.0 });
            }
        }
        let now = self.lesson().map(|lesson| lesson.how);
        for lesson in &mut self.lessons {
            if Some(lesson.how) == now {
                lesson.time += DT;
            }
        }
        // He knows it once it has shown for a second.
        if let Some(lesson) = self.lesson().filter(|lesson| lesson.time > 1.0) {
            self.learns(words::how(lesson.how).0);
        }
        let done = |lesson: &Lesson| if lesson.how.stays() { Some(lesson.how) != now } else { lesson.time > 3.5 + words::how(lesson.how).1.len() as f32 * 0.062 };
        self.lessons.retain(|lesson| !done(lesson));
        // The first time he is home with hours to spend, the eye turns to his tunnel.
        if How::Dig.fits(self) && self.run.can_dig(&self.tuning.rules) && !self.man.in_tunnel() && self.man.time > 0.35 && !self.knows("tunnel") {
            self.learns("tunnel");
            self.sayings.clear();
            self.enters(Scene::Tunnel);
        }
    }

    fn is_new(&self, how: How) -> bool {
        match how {
            How::Look | How::Case | How::Wrath | How::Exhausted => true,
            How::Quiet => self.wonder() >= 1,
            How::High => Bar::ALL.into_iter().any(|bar| self.nearly(bar)),
            How::Watch => self.run.can_watch(),
            How::Dig => matches!(self.spot(), Some((Spot::Face, _))),
            How::Crippled => self.turned(Bar::Wounds),
            How::Despair => self.turned(Bar::Gloom),
        }
    }

    /// The eye goes round to the tunnel, and back. He stands and listens to the radio.
    pub fn tunnel_steps(&mut self, on: bool) {
        self.man.vel = Vec2::ZERO;
        if on && self.since > TURNS {
            self.since = self.since.max(STAYS);
        }
        let share = smooth(self.since / TURNS) * (1.0 - smooth((self.since - STAYS) / (SEEN - STAYS)));
        self.man.turns_to(share);
        if self.since >= SEEN {
            self.enters(Scene::Free);
        }
    }

    /// What still wears its name: the things he could use now and has never used.
    pub fn tags(&self) -> Vec<Tag> {
        if self.scene != Scene::Free || self.man.doing != Doing::Walks || self.case_on || !self.kept.opened {
            return Vec::new();
        }
        let (r, run) = (&self.tuning.rules, &self.run);
        // At the end of his tunnel the room is out of sight, until it is time for bed.
        if self.man.in_tunnel() && run.hours > 0 {
            return Vec::new();
        }
        let near = self.spot().map(|(spot, _)| spot);
        let all: &[(Spot, Vec2, f32, bool)] = match self.man.place {
            Place::Street => &[(Spot::Gin, GIN, 1.35, run.hours >= run.among_hours(r) && self.wonder() >= 1)],
            Place::Den => &[
                (Spot::Face, vec2(0.0, 0.15), 2.05, run.can_dig(r)),
                (Spot::Chair, den::CHAIR + vec2(0.0, -0.5), 1.45, run.can_watch()),
                (Spot::Stove, STOOL + vec2(1.05, 0.0), 1.55, run.hours >= run.home_hours(r)),
                (Spot::Crate, CRATE, 0.95, run.can_have()),
                (Spot::Bench, flesh::BENCH, 1.05, true),
                (Spot::Bed, BED + vec2(-0.75, 0.0), 0.75, true),
            ],
        };
        let place = self.man.place;
        (all.iter())
            .filter(|&&(spot, _, _, open)| open && near != Some(spot) && (run.hours > 0 || spot == Spot::Bed))
            .filter(|&&(spot, ..)| !self.has_used(spot))
            .map(|&(spot, at, up, _)| Tag { spot, at: at.at_height(place.floor(at) + up), name: words::tag(spot) })
            .collect()
    }

    /// He uses a thing: it needs no name any more.
    pub fn uses(&mut self, spot: Spot) {
        if !words::tag(spot).is_empty() {
            self.learns(&used(spot));
        }
    }

    fn has_used(&self, spot: Spot) -> bool {
        self.knows(&used(spot))
    }

    /// What there is to do once the night's job is done, until he has been through it once.
    pub fn next(&self) -> Option<(Option<Vec2>, String)> {
        if self.case_on || !self.kept.opened || self.run.hours <= 0 {
            return None;
        }
        match self.man.place {
            Place::Street if !self.has_used(Spot::Hatch) => Some((Some(HATCH), words::GO_HOME.into())),
            Place::Den if !self.has_used(Spot::Bed) => {
                let left = if self.run.hours == 1 { "1 hour is".to_string() } else { format!("{} hours are", self.run.hours) };
                Some((None, format!("{left} left. {}", words::SPEND)))
            }
            _ => None,
        }
    }

    /// What would have helped, the first time that a run ends this way.
    pub fn end_hint(&self, end: End) -> Option<&'static str> {
        let (what, hint) = words::end_hint(end)?;
        (!self.knows(what)).then_some(hint)
    }
}
