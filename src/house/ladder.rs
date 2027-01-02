//! The ladder from his den to the pavement: where he gets on it, where he hangs, where he gets off.

use engine::prelude::*;

use super::plan::{DEN_AT, HATCH};
use crate::place::{BY_HATCH, LADDER};

/// The height of its foot, and the way he faces on it.
pub const BOTTOM: (f32, f32) = (DEN_AT[2], -std::f32::consts::FRAC_PI_2);
/// How far it is from the den's floor to the pavement.
pub const HIGH: f32 = super::ground::PAVED - DEN_AT[2];
pub const FOOT: Vec2 = vec2(LADDER.x + DEN_AT[0], LADDER.y + DEN_AT[1]);
pub const RUNGS: Vec2 = vec2(HATCH[0], HATCH[1] - 0.12);
pub const TOP: Vec2 = BY_HATCH;

/// Whether one who stands there can get on it, and whether he then goes down.
pub fn near(at: Vec2, on: f32) -> Option<bool> {
    if (on - DEN_AT[2]).abs() < 0.2 && at.distance(FOOT) < 1.0 {
        Some(false)
    } else if (on - super::ground::PAVED).abs() < 0.2 && at.distance(TOP) < 1.1 {
        Some(true)
    } else {
        None
    }
}
