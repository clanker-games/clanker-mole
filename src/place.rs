//! Where things are and where one can walk. The rules count in meters, x to the east and
//! y to the south, z up: the Works stands at the north end of the street, so `north` turns
//! a place of the art, which counts to the north, into one of the game.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::art::{DEN_GROUND, STREET_GROUND};

/// Units of the scene in a meter, and in a centimeter.
pub const M: f32 = 32.0;
pub const CM: f32 = M / 100.0;

/// The two places of the first playable. The tunnel is a part of his den.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Place {
    Street,
    Den,
}

pub const fn north(x: f32, north: f32) -> Vec2 {
    vec2(x, -north)
}

/// A map of cells, written by `scripts/art/export.py` from the models themselves: `.` for
/// where a man can stand and the eye can be, `x` the man alone, `o` the eye alone, `#` neither.
pub struct Ground {
    pub west: f32,
    pub north: f32,
    pub cell: f32,
    pub rows: &'static [&'static str],
}

impl Ground {
    /// Whether something stands there from the ground to over his head: a wall, a house.
    pub fn built(&self, at: Vec2) -> bool {
        self.at(at) == b'#'
    }

    /// Whether a man can stand there.
    pub fn walks(&self, at: Vec2) -> bool {
        matches!(self.at(at), b'.' | b'x')
    }

    /// Whether the eye can be there.
    pub fn sees(&self, at: Vec2) -> bool {
        matches!(self.at(at), b'.' | b'o')
    }

    fn at(&self, at: Vec2) -> u8 {
        let (x, y) = ((at.x - self.west) / self.cell, (at.y - self.north) / self.cell);
        if x < 0.0 || y < 0.0 {
            return b'#';
        }
        let row = self.rows.get(y as usize).map_or(&[][..], |row| row.as_bytes());
        row.get(x as usize).copied().unwrap_or(b'#')
    }
}

/// The middle of the way down in the street, and where he stands to use it.
pub const HATCH: Vec2 = north(-5.35, 1.6);
pub const BY_HATCH: Vec2 = north(-4.1, 1.95);
/// The foot of the ladder in the den.
pub const LADDER: Vec2 = north(2.55, 4.5);
/// Where he hangs on it.
pub const RUNGS: Vec2 = north(2.65, 5.7);
/// The second way up, once the tunnel comes out: the drain at the other end.
pub const DRAIN: Vec2 = north(5.2, 25.4);
pub const BY_DRAIN: Vec2 = north(4.4, 25.4);
/// Half the width of the tunnel where he can walk.
pub const BORE: f32 = 0.9;

impl Place {
    pub fn ground(self) -> &'static Ground {
        match self {
            Place::Street => &STREET_GROUND,
            Place::Den => &DEN_GROUND,
        }
    }

    /// Whether a man can stand there. `dug` is how many meters the tunnel goes from the
    /// den's south wall.
    pub fn open(self, at: Vec2, dug: f32) -> bool {
        match self {
            // The Works' fence ends the street, and nobody walks off round the corners.
            Place::Street => (at.x.abs() < 14.0 && at.y > -31.0 && at.y < 8.0) && matches!(self.ground().at(at), b'.' | b'x'),
            Place::Den if at.y > -0.45 => at.x.abs() < BORE && at.y < dug - 0.45,
            Place::Den => matches!(self.ground().at(at), b'.' | b'x'),
        }
    }

    /// The nearest place to `at` where a man can stand.
    pub fn nearest(self, at: Vec2, dug: f32) -> Vec2 {
        let ring = |k: i32| (0..k * 8).map(move |n| at + Vec2::from_angle(n as f32 / (k * 8) as f32 * std::f32::consts::TAU) * (k as f32 * 0.1));
        std::iter::once(at).chain((1..40).flat_map(ring)).find(|&to| self.open(to, dug)).unwrap_or(at)
    }

    /// Whether the eye can be there.
    pub fn clear(self, at: Vec2, dug: f32) -> bool {
        match self {
            Place::Den if at.y > -0.3 => at.x.abs() < 1.2 && at.y < dug - 0.2,
            _ => matches!(self.ground().at(at), b'.' | b'o'),
        }
    }

    /// The height of the ground.
    pub fn floor(self, at: Vec2) -> f32 {
        let paved = |at: Vec2| at.x.abs() > 4.0 && !(-24.0..=-18.0).contains(&at.y);
        if self == Place::Street && paved(at) { 0.15 } else { 0.0 }
    }

    /// Where he comes to who goes `by` from `at`: along a wall when it is in the way.
    pub fn go(self, at: Vec2, by: Vec2, dug: f32) -> Vec2 {
        let ways = [by, vec2(by.x, 0.0), vec2(0.0, by.y)];
        ways.into_iter().map(|by| at + by).find(|&to| self.open(to, dug)).unwrap_or(at)
    }

    /// How far the eye can go back from `from` along `way`, up to `far`.
    pub fn sees(self, from: Vec2, way: Vec2, far: f32, dug: f32) -> f32 {
        let mut gone = 0.0;
        while gone < far {
            let next = (gone + 0.08_f32).min(far);
            // By a wall or a ladder the line begins in something: that is let be.
            if next > 0.7 && !self.clear(from + way * next, dug) {
                return gone;
            }
            gone = next;
        }
        far
    }
}
