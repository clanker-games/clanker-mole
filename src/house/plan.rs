//! The floors of Number 9, the air in it and what stands there, in meters, y to the south: written
//! by `scripts/art/export.py` from `nine.py`, which draws them, and nobody edits it by hand.

use super::ground::{Air, Block, Floor, Room, Slab};

pub const FLOORS: &[Floor] = &[
    Floor { room: Room::Hall, west: -16.1, north: 7.0, east: -7.1, south: 8.3, at_south: 0.15, at_north: 0.15, stairs: 0 },
    Floor { room: Room::Hall, west: -12.1, north: 5.7, east: -7.1, south: 7.0, at_south: 0.15, at_north: 0.15, stairs: 0 },
    Floor { room: Room::Door, west: -7.1, north: 6.53, east: -6.0, south: 7.47, at_south: 0.15, at_north: 0.15, stairs: 0 },
    Floor { room: Room::Stairs, west: -16.1, north: 3.8, east: -14.8, south: 7.0, at_south: 0.15, at_north: 1.875, stairs: 10 },
    Floor { room: Room::Landing, west: -16.1, north: 2.5, east: -12.7, south: 3.8, at_south: 1.875, at_north: 1.875, stairs: 0 },
    Floor { room: Room::Stairs, west: -14.0, north: 3.8, east: -12.7, south: 7.0, at_south: 3.6, at_north: 1.875, stairs: 10 },
    Floor { room: Room::Top, west: -16.1, north: 7.3, east: -12.7, south: 8.3, at_south: 3.6, at_north: 3.6, stairs: 0 },
    Floor { room: Room::Top, west: -14.0, north: 7.0, east: -12.7, south: 7.3, at_south: 3.6, at_north: 3.6, stairs: 0 },
    Floor { room: Room::Edda, west: -12.7, north: 7.43, east: -11.9, south: 8.17, at_south: 3.6, at_north: 3.6, stairs: 0 },
    Floor { room: Room::Edda, west: -11.9, north: 1.9, east: -7.1, south: 8.3, at_south: 3.6, at_north: 3.6, stairs: 0 },
    Floor { room: Room::Down, west: -14.0, north: 3.8, east: -12.7, south: 7.0, at_south: 0.15, at_north: -1.625, stairs: 10 },
    Floor { room: Room::Down, west: -16.1, north: 2.5, east: -12.7, south: 3.8, at_south: -1.625, at_north: -1.625, stairs: 0 },
    Floor { room: Room::Down, west: -16.1, north: 3.8, east: -14.8, south: 7.0, at_south: -3.4, at_north: -1.625, stairs: 10 },
    Floor { room: Room::Cellar, west: -16.1, north: 7.0, east: -14.8, south: 7.3, at_south: -3.4, at_north: -3.4, stairs: 0 },
    Floor { room: Room::Cellar, west: -16.1, north: 7.3, east: -6.5, south: 14.3, at_south: -3.4, at_north: -3.4, stairs: 0 },
    Floor { room: Room::Hole, west: -8.55, north: 7.0, east: -7.45, south: 7.3, at_south: -3.4, at_north: -3.4, stairs: 0 },
    Floor { room: Room::Hole, west: -8.55, north: 4.0, east: -7.45, south: 7.0, at_south: -3.4, at_north: -4.2, stairs: 0 },
    Floor { room: Room::Hole, west: -8.55, north: 3.44, east: -7.45, south: 4.0, at_south: -4.2, at_north: -4.2, stairs: 0 },
];

pub const AIRS: &[Air] = &[
    Air { west: -16.4, north: 2.2, east: -12.4, south: 8.6, low: 0.15, high: 6.25 },
    Air { west: -16.4, north: 2.2, east: -12.4, south: 7.0, low: -3.4, high: 0.15 },
    Air { west: -12.4, north: 5.4, east: -6.8, south: 8.6, low: 0.15, high: 3.3 },
    Air { west: -6.8, north: 6.25, east: -6.1, south: 7.75, low: 0.15, high: 2.5 },
    Air { west: -12.4, north: 7.15, east: -12.2, south: 8.45, low: 3.6, high: 5.85 },
    Air { west: -12.2, north: 1.6, east: -6.8, south: 8.6, low: 3.6, high: 6.25 },
    Air { west: -16.4, north: 7.0, east: -6.2, south: 14.6, low: -3.4, high: -0.35 },
    Air { west: -16.4, north: 6.9, east: -14.5, south: 7.4, low: -3.4, high: -0.35 },
];

pub const SLABS: &[Slab] = &[
    Slab { west: -16.4, north: 3.8, east: -14.5, south: 7.0, at_south: 0.15, at_north: 1.875, thick: 0.3 },
    Slab { west: -14.3, north: 3.8, east: -12.4, south: 7.0, at_south: 3.6, at_north: 1.875, thick: 0.3 },
    Slab { west: -16.4, north: 2.2, east: -12.4, south: 3.8, at_south: 1.875, at_north: 1.875, thick: 0.25 },
    Slab { west: -16.4, north: 7.0, east: -12.4, south: 8.6, at_south: 3.6, at_north: 3.6, thick: 0.3 },
    Slab { west: -16.4, north: 7.0, east: -12.4, south: 8.6, at_south: 0.15, at_north: 0.15, thick: 0.5 },
    Slab { west: -14.5, north: 3.8, east: -12.4, south: 7.0, at_south: 0.15, at_north: -1.625, thick: 9.0 },
    Slab { west: -16.4, north: 3.8, east: -14.5, south: 7.0, at_south: -3.4, at_north: -1.625, thick: 9.0 },
    Slab { west: -16.4, north: 2.2, east: -12.4, south: 3.8, at_south: -1.625, at_north: -1.625, thick: 9.0 },
];

pub const BLOCKS: &[Block] = &[
    Block { west: -7.95, north: 5.45, east: -6.85, south: 6.05, low: 0.15, high: 1.15, tall: false },
    Block { west: -12.3, north: 8.15, east: -11.55, south: 8.55, low: 0.15, high: 0.65, tall: false },
    Block { west: -10.12, north: 4.65, east: -8.88, south: 5.55, low: 3.6, high: 4.4, tall: false },
    Block { west: -9.78, north: 4.82, east: -9.22, south: 5.38, low: 5.28, high: 5.58, tall: true },
    Block { west: -9.75, north: 5.6, east: -9.25, south: 6.2, low: 3.6, high: 4.5, tall: false },
    Block { west: -9.72, north: 3.98, east: -9.2, south: 4.5, low: 3.6, high: 4.5, tall: false },
    Block { west: -12.1, north: 2.65, east: -11.19, south: 3.55, low: 3.6, high: 4.5, tall: false },
    Block { west: -11.75, north: 3.0, east: -11.55, south: 3.2, low: 4.48, high: 6.25, tall: true },
    Block { west: -11.6, north: 3.65, east: -11.2, south: 4.05, low: 3.6, high: 3.94, tall: false },
    Block { west: -11.72, north: 1.6, east: -10.28, south: 2.09, low: 3.6, high: 5.7, tall: true },
    Block { west: -7.95, north: 1.72, east: -6.88, south: 3.75, low: 3.6, high: 4.3, tall: false },
    Block { west: -7.9, north: 4.55, east: -6.95, south: 5.4, low: 3.6, high: 4.5, tall: false },
    Block { west: -7.5, north: 5.82, east: -6.88, south: 6.38, low: 3.6, high: 4.5, tall: false },
    Block { west: -9.08, north: 2.17, east: -8.72, south: 2.53, low: 3.6, high: 3.94, tall: false },
    Block { west: -16.4, north: 10.52, east: -16.06, south: 11.1, low: -3.4, high: -0.35, tall: true },
    Block { west: -6.54, north: 10.52, east: -6.2, south: 11.1, low: -3.4, high: -0.35, tall: true },
    Block { west: -8.55, north: 12.35, east: -6.2, south: 14.6, low: -3.4, high: -2.25, tall: false },
    Block { west: -16.15, north: 12.7, east: -14.55, south: 14.3, low: -3.4, high: -2.35, tall: false },
    Block { west: -15.75, north: 13.7, east: -15.55, south: 13.9, low: -2.4, high: -0.35, tall: true },
    Block { west: -14.4, north: 13.9, east: -13.7, south: 14.6, low: -3.4, high: -2.85, tall: false },
    Block { west: -13.25, north: 14.24, east: -10.85, south: 14.6, low: -3.4, high: -1.5, tall: false },
    Block { west: -16.4, north: 9.05, east: -15.8, south: 9.55, low: -3.4, high: -3.06, tall: false },
    Block { west: -14.25, north: 7.0, east: -12.4, south: 7.4, low: -3.4, high: -2.5, tall: false },
    Block { west: -12.0, north: 7.0, east: -10.6, south: 7.35, low: -3.4, high: -2.2, tall: false },
];

/// The middle of the hatch, where he hangs on the ladder under it, and the den's own 0 and floor.
pub const HATCH: [f32; 2] = [-5.35, -1.6];
pub const DEN_AT: [f32; 3] = [-8.0, 4.0, -4.2];
/// The arch of the hole to the den: its south end, its north end, and half as wide at each.
pub const HOLE: [f32; 4] = [7.1, 3.38, 1.34, 1.6];
/// Each door: its hinge, how wide it is, the height of its floor.
pub const FRONT_DOOR: [f32; 4] = [-6.85, 7.75, 1.5, 0.15];
pub const EDDAS_DOOR: [f32; 4] = [-12.3, 8.45, 1.3, 3.6];
