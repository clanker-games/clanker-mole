//! What a foot sounds like as it comes down: by how far it went, how fast he goes and what is
//! under it. In a fight his feet are never still, and six in ten of the times one comes down it
//! has gone less than a hand's length or two, so what is heard of a stride is not heard of those.

use engine::people::Person;
use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::place::M;

/// How a foot comes down.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tread {
    /// It is set a little to a side, or under him again.
    Scuffs,
    Walks,
    Runs,
}

/// A foot that goes less than this far, in meters, is not heard, and one that goes less than
/// the second only scuffs.
const STILL: f32 = 0.18;
const SHORT: f32 = 0.55;
/// From this fast on he runs, in meters a second: between his pace and his hurry, in the street
/// and in the fight.
const RUNS: f32 = 2.85;

/// Both his feet: which of them stand, and where each last stood, in meters.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Feet {
    stood: [bool; 2],
    at: [Vec2; 2],
}

impl Default for Feet {
    fn default() -> Feet {
        Feet { stood: [true; 2], at: [Vec2::ZERO; 2] }
    }
}

impl Feet {
    /// How each foot that comes down in this step does, the left one first, for one who goes at
    /// `speed`, in meters a second. A foot that hardly left its place is none.
    pub fn land(&mut self, person: &Person, speed: f32) -> [Option<Tread>; 2] {
        [0, 1].map(|side| {
            let (stands, at) = (person.stands_on(side), person.sole(side).ground() * (1.0 / M));
            let lands = stands && !self.stood[side];
            let gone = at.distance(self.at[side]);
            self.stood[side] = stands;
            if stands {
                self.at[side] = at;
            }
            lands.then(|| tread(gone, speed)).flatten()
        })
    }
}

/// How a foot comes down that went so far, in meters, under one who goes at `speed`.
pub fn tread(gone: f32, speed: f32) -> Option<Tread> {
    match gone {
        gone if gone < STILL => None,
        gone if gone < SHORT => Some(Tread::Scuffs),
        _ if speed < RUNS => Some(Tread::Walks),
        _ => Some(Tread::Runs),
    }
}

/// The sound of his own foot, the left one for 0, on wet stone or on `earth`. A left foot is
/// another sound than a right one, so no two steps in a row are the same.
pub fn sound(side: u8, tread: Tread, earth: bool) -> &'static str {
    match (tread, earth, side) {
        (Tread::Scuffs, ..) => "scuff",
        (_, true, 0) => "earth_left",
        (_, true, _) => "earth_right",
        (Tread::Walks, _, 0) => "step_left",
        (Tread::Walks, ..) => "step_right",
        (Tread::Runs, _, 0) => "run_left",
        (Tread::Runs, ..) => "run_right",
    }
}
