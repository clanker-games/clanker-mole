//! The numbers of the fight, which `fight.toml` holds and says what each does.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::moves::fight::Kind;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tuning {
    pub look_speed: f32,
    pub view_angle: f32,
    pub rain: f32,
    pub music: f32,
    pub gloom_color: f32,
    pub health: bool,
    pub shake: f32,
    pub stops: f32,
    pub begin: Begin,
    pub eye: Eye,
    pub him: Own,
    pub bars: Bars,
    pub hand: Hand,
    pub hook: Hook,
    pub metal: Metal,
    pub under: Under,
    pub turns: Turns,
    pub thug: Man,
    pub guard: Man,
}

impl Default for Tuning {
    fn default() -> Self {
        match parse_tuning(include_str!("../../fight.toml")) {
            Ok(tuning) => tuning,
            Err(error) => panic!("fight.toml: {error}"),
        }
    }
}

/// His left arm.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Arm {
    Hand,
    Hook,
    Metal,
}

impl Arm {
    pub const ALL: [Arm; 3] = [Arm::Hand, Arm::Hook, Arm::Metal];
}

/// Who comes at him.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Who {
    Both,
    Thug,
    Guard,
}

impl Who {
    pub const ALL: [Who; 3] = [Who::Both, Who::Thug, Who::Guard];
}

/// How a try begins, which the bench changes as he plays.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Begin {
    pub arm: Arm,
    pub who: Who,
    pub anger: f32,
    pub wounds: f32,
    pub fatigue: f32,
    pub gloom: f32,
    pub moves: bool,
    pub hard: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Eye {
    pub back: f32,
    pub wider: f32,
    pub high: f32,
    pub aside: f32,
    pub beside: f32,
    pub helps: f32,
    pub lets: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Strike {
    pub lands: f32,
    pub next: f32,
    pub ends: f32,
    pub harm: f32,
    pub breath: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Own {
    pub pace: f32,
    pub hurry: f32,
    pub blocking: f32,
    pub reach: f32,
    pub lunge: f32,
    pub claws: Vec<Strike>,
    pub rip: Strike,
    pub edge: f32,
    pub dodge: f32,
    pub dodge_time: f32,
    pub dodge_safe: f32,
    pub dodge_breath: f32,
    pub perfect: f32,
    pub perfect_rest: f32,
    pub block_breath: f32,
    pub leak: f32,
    pub broken: f32,
    pub hurt: f32,
    pub rebound: f32,
    pub breath: f32,
    pub breath_back: f32,
    pub breath_rest: f32,
    pub winded: f32,
    pub keeps: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bars {
    pub full: f32,
    pub anger_harm: f32,
    pub anger_leak: f32,
    pub anger_late: f32,
    pub anger_steady: f32,
    pub anger_struck: f32,
    pub anger_strikes: f32,
    pub anger_perfect: f32,
    pub anger_cools: f32,
    pub wrath: f32,
    pub wrath_harm: f32,
    pub wrath_ends: f32,
    pub wounds_edge: f32,
    pub wounds_harm: f32,
    pub wounds_slow: f32,
    pub fatigue_weight: f32,
    pub fatigue_breath: f32,
    pub fatigue_dodge: f32,
    pub fatigue_winded: f32,
    pub gloom_numb: f32,
    pub gloom_breath: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hand {
    pub lands: f32,
    pub ends: f32,
    pub reach: f32,
    pub breath: f32,
    pub fatigue: f32,
    pub pace: f32,
    pub rips: u8,
    pub rip_harm: f32,
    pub throw: f32,
    pub wise: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hook {
    pub lands: f32,
    pub ends: f32,
    pub reach: f32,
    pub breath: f32,
    pub fatigue: f32,
    pub harm: f32,
    pub pull: f32,
    pub open: f32,
    pub leak: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Metal {
    pub least: f32,
    pub full: f32,
    pub most: f32,
    pub lands: f32,
    pub ends: f32,
    pub reach: f32,
    pub breath: f32,
    pub fatigue: f32,
    pub harm: f32,
    pub harm_full: f32,
    pub throw: f32,
    pub takes: f32,
    pub dodge: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Under {
    pub sinks: f32,
    pub most: f32,
    pub pace: f32,
    pub reach: f32,
    pub breath: f32,
    pub fatigue: f32,
    pub tired: f32,
    pub harm: f32,
    pub stuck: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Turns {
    pub first: f32,
    pub least: f32,
    pub most: f32,
    pub alone: f32,
    pub rests: f32,
    pub unseen: f32,
    pub unseen_slow: f32,
    pub slam: f32,
    pub slam_open: f32,
    pub falls: f32,
    pub crash: f32,
    pub lies: f32,
}

/// One blow of theirs.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Blow {
    pub kind: Kind,
    pub often: f32,
    pub winds: f32,
    pub lands: f32,
    pub ends: f32,
    pub reach: f32,
    pub far: f32,
    pub harm: f32,
    pub red: bool,
    /// The blow that comes right after it, by its place in the list.
    #[serde(default)]
    pub then: Option<usize>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Man {
    pub health: f32,
    pub pace: f32,
    pub chase: f32,
    pub ring: f32,
    pub covers: f32,
    pub covers_time: f32,
    pub answers: f32,
    pub patience: u8,
    pub tough: bool,
    pub reels: f32,
    pub open: f32,
    pub held: f32,
    pub weight: f32,
    pub blows: Vec<Blow>,
}
