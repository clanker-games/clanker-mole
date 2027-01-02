//! Where the fight is: the street of the fight test, or Number 9 with floors above floors. All of
//! the fight asks here for the ground and the walls, at the height it is asked for.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use super::him::meets;
use crate::house::ground;
use crate::place::Place;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Site {
    #[default]
    Street,
    /// The house, its cellar, the den and the street before it.
    House,
}

impl Site {
    /// The height of the ground for one who stands `near` a height.
    pub fn floor(self, at: Vec2, near: f32) -> f32 {
        match self {
            Site::Street => Place::Street.floor(at),
            Site::House => ground::floor(at, near).map_or(near, |(z, _)| z),
        }
    }

    /// The same for a foot, which stands on a stair and not on the slope of them.
    pub fn tread(self, at: Vec2, near: f32) -> Option<f32> {
        match self {
            Site::Street => Some(Place::Street.floor(at)),
            Site::House => ground::tread(at, near),
        }
    }

    /// What is under a place in the air.
    pub fn under(self, at: Vec3) -> f32 {
        match self {
            Site::Street => Place::Street.floor(at.ground()),
            Site::House => ground::under(at),
        }
    }

    pub fn open(self, at: Vec2, near: f32) -> bool {
        match self {
            Site::Street => Place::Street.open(at, 0.0),
            Site::House => ground::open(at, near),
        }
    }

    pub fn nearest(self, at: Vec2, near: f32) -> Vec2 {
        match self {
            Site::Street => Place::Street.nearest(at, 0.0),
            Site::House => ground::nearest(at, near),
        }
    }

    /// Whether nothing is there, for what flies.
    pub fn clear(self, at: Vec3) -> bool {
        match self {
            Site::Street => Place::Street.clear(at.ground(), 0.0),
            Site::House => ground::air(at),
        }
    }

    /// Whether a wall is there, for one who is thrown.
    pub fn is_wall(self, at: Vec3) -> bool {
        match self {
            Site::Street => Place::Street.ground().built(at.ground()),
            Site::House => !ground::air(at.ground().at_height(at.z.max(ground::under(at) + 0.12))),
        }
    }

    /// Whether the floor is wet there.
    pub fn is_wet(self, at: Vec3) -> bool {
        match self {
            Site::Street => at.x.abs() < 4.0,
            Site::House => at.x.abs() < 4.0 && at.z > -0.5,
        }
    }

    /// Where he can go down into the earth.
    pub fn is_earth(self, at: Vec2, near: f32) -> bool {
        self == Site::Street || ground::is_earth(at, near)
    }

    /// Where to go next to get to one on another floor or round a corner.
    pub fn leads(self, at: Vec2, near: f32, to: Vec2, to_near: f32) -> Vec2 {
        match self {
            Site::Street => to,
            Site::House => ground::leads(at, near, to, to_near).unwrap_or(to),
        }
    }

    /// What stops a limp body, in the scene's units.
    pub fn meets(self, from: Vec3, to: Vec3, thick: f32) -> Option<(Vec3, Vec3)> {
        match self {
            Site::Street => meets(Place::Street, from, to, thick),
            Site::House => ground::meets(from, to, thick),
        }
    }
}
