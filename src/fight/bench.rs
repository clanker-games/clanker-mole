//! The card that changes his left arm, his bars and who comes at him, while the fight stands
//! still: for trying one thing against another.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use super::numbers::{Arm, Who};
use super::{BENCH, DODGE, Event, Fight, SWIPE};

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Bench {
    pub row: usize,
    /// How long a way has been held.
    pub held: u32,
    /// Something was changed that a try begins with.
    pub changed: bool,
}

/// The rows, by their places.
pub const ROWS: [&str; 9] = ["Left arm", "Anger", "Wounds", "Fatigue", "Gloom", "The bars", "Against", "How hard", "Begin again"];
pub const AGAIN_ROW: usize = 8;

/// How much of their harm he takes: gently, as it is meant, and hard.
pub const HARD: [f32; 3] = [0.65, 1.0, 1.4];

fn round<T: Copy + PartialEq>(all: &[T], at: T, by: i32) -> T {
    let now = all.iter().position(|one| *one == at).unwrap_or(0) as i32;
    all[(now + by).rem_euclid(all.len() as i32) as usize]
}

impl Fight {
    pub fn bench_steps(&mut self, input: &Input, pressed: &Input, events: &mut Vec<Event>) {
        let Some(mut bench) = self.bench else { return };
        let (x, y) = (input.axis_x(), input.axis_y());
        // Held, it goes on by itself.
        bench.held = if x != 0.0 || y != 0.0 { bench.held + 1 } else { 0 };
        let goes = bench.held == 1 || bench.held > 22 && bench.held.is_multiple_of(5);
        let full = self.tuning.bars.full;
        if goes && y != 0.0 {
            bench.row = (bench.row as i32 + y.signum() as i32).rem_euclid(ROWS.len() as i32) as usize;
            events.push(Event::Moved);
        } else if goes && x != 0.0 {
            let by = x.signum() as i32;
            match bench.row {
                0 => self.set.arm = round(&Arm::ALL, self.set.arm, by),
                1..=4 => {
                    let bar = match bench.row {
                        1 => &mut self.set.anger,
                        2 => &mut self.set.wounds,
                        3 => &mut self.set.fatigue,
                        _ => &mut self.set.gloom,
                    };
                    *bar = ((*bar / 3.0).round() * 3.0 + 3.0 * by as f32).clamp(0.0, if bench.row == 2 { full - 3.0 } else { full });
                    // It counts at once, and for every try after it.
                    self.him.bars[bench.row - 1] = *bar;
                    if bench.row == 1 {
                        self.him.wrath = if *bar >= full { self.tuning.bars.wrath } else { 0.0 };
                    }
                }
                5 => self.set.moves = !self.set.moves,
                6 => {
                    self.set.who = round(&Who::ALL, self.set.who, by);
                    bench.changed = true;
                }
                7 => self.set.hard = round(&HARD, self.set.hard, by),
                _ => {}
            }
            if bench.row == 0 {
                // An arm is changed on one who holds nobody.
                self.lets_go();
                self.him.changes(self.set.arm);
                self.him.begins(super::him::Act::Free);
                self.him.man.up = 0.0;
            }
            if bench.row != AGAIN_ROW {
                events.push(Event::Moved);
            }
        }
        self.bench = Some(bench);
        let on = pressed.held(SWIPE) || pressed.held(DODGE) || pressed.start;
        if pressed.held(BENCH) || on {
            self.bench = None;
            self.him.wants = None;
            events.push(Event::Chosen);
            if bench.changed || on && bench.row == AGAIN_ROW || !matches!(self.phase, super::Phase::Fights) {
                self.again();
            }
        }
    }

    /// What a row stands at, and what that does.
    pub fn bench_row(&self, row: usize) -> (String, &'static str) {
        let set = &self.set;
        let level = |bar: f32| {
            let words = if bar >= self.tuning.bars.full { "full" } else if bar > 15.0 { "high" } else if bar > 7.0 { "some" } else { "low" };
            format!("{bar:.0}, {words}")
        };
        match row {
            0 => match set.arm {
                Arm::Hand => ("His own hand".into(), "Takes a man by the collar: claw him, hide behind him, throw him."),
                Arm::Hook => ("The hook".into(), "Long. Tears weapons and guards away, and pulls a man where you point. Blocks worse."),
                Arm::Metal => ("The metal hand".into(), "Hold it back and let go: through any guard. A perfect block crushes the weapon. Slow, and heavy."),
            },
            1 => (level(set.anger), "Hits harder, and steadier. More gets through a block. Full is wrath: no block at all."),
            2 => (level(set.wounds), "Cornered: perfect blocks are easier, and what follows them harder. Slower, and nearer to dead."),
            3 => (level(set.fatigue), "Dead weight: throws, pulls and the fist hit harder. Less breath, and shorter dodges."),
            4 => (level(set.gloom), "Numb: a blow hardly stops him. His breath comes back slowly."),
            5 => (if set.moves { "move as he fights".into() } else { "stay as they are set".into() }, "Wounds always go up when he is hit."),
            6 => (
                match set.who {
                    Who::Both => "both",
                    Who::Thug => "the big one",
                    Who::Guard => "the quick one",
                }
                .into(),
                "A change begins the fight again.",
            ),
            7 => (if set.hard < 0.9 { "gentle" } else if set.hard > 1.1 { "hard" } else { "even" }.into(), "How much their blows hurt him. They come just as fast."),
            _ => (String::new(), "From the start, with all of this."),
        }
    }
}
