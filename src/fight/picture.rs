//! What is seen of the fight: the street as it is in the game, the two of them with what they
//! hold, the glint on a blow before it comes, and what flies.

use engine::people::Part;
use engine::prelude::*;

use super::foe::{Does, Foe};
use super::him::{ANGER, Act, FATIGUE, GLOOM, WOUNDS};
use super::numbers::Who;
use super::site::Site;
use super::{Fight, Puff, PuffKind, things};
use crate::art::{STREET, STREET_LAMPS, STREET_SHUT};
use crate::draw::{self, Mood, hash};
use crate::folk;
use crate::moves::fight::Kind;
use crate::place::{CM, M, Place};

/// A blow that can be blocked glints so, and one that can't.
pub const YELLOW: Color = Color::rgb(255, 206, 96);
pub const RED: Color = Color::rgb(255, 58, 38);

impl Fight {
    /// How his bars change what he sees, as in the game.
    pub fn mood(&self) -> Mood {
        let t = &self.tuning;
        let share = |bar: usize, from: f32| ((self.him.share(bar, t) - from) / (1.0 - from)).clamp(0.0, 1.0);
        Mood {
            anger: if self.him.wrath > 0.0 { 1.0 } else { self.him.share(ANGER, t).min(0.99) },
            wounds: share(WOUNDS, 0.45),
            fatigue: share(FATIGUE, 0.55),
            gloom: share(GLOOM, 0.4),
        }
    }
}

pub fn draw(d: &mut DrawList, fight: &Fight) {
    let camera = fight.camera();
    let mood = fight.mood();
    let gone = 1.0 - fight.tuning.gloom_color.clamp(0.0, 1.0);
    draw::light(d, camera, Place::Street, mood, gone);
    draw::pieces(d, STREET);
    draw::pieces(d, STREET_SHUT);
    draw::lamps(d, STREET_LAMPS, mood, gone, fight.tick);
    things::draw(d, fight);
    let man = &fight.him.man;
    // A lamp that goes with the fight, over those he looks at, so they stand out of the dark.
    let near: Vec<Vec2> = fight.foes.iter().filter(|foe| foe.lives() && foe.at.distance(man.at) < 7.0).map(|foe| foe.at).collect();
    let middle = near.iter().fold(man.at, |sum, at| sum + *at) * (1.0 / (near.len() as f32 + 1.0));
    let back = Vec2::from_angle(man.yaw) * -1.3;
    d.lamp((middle + back).at_height(3.1) * M, 7.5 * M, Color::rgb(236, 196, 138)).strength(2.3);
    for (k, foe) in fight.foes.iter().enumerate() {
        one(d, fight, k, foe, mood.anger);
    }
    draw::rain(d, camera, fight.tick);
    for puff in &fight.puffs {
        puffs(d, fight.site, puff);
    }
    if fight.him.act == Act::Under {
        heap(d, fight);
    }
    let near = (camera.from - (man.at * M).at_height(camera.from.z)).length() < 0.55 * M;
    if !near && fight.him.act != Act::Under {
        draw::lodger(d, man, true, &fight.him.run);
    }
    d.end_scene();
    draw::finish(d, Place::Street, mood, gone);
}

/// How far a weapon is tipped up in the hand that strikes with it.
const WINDS: f32 = 0.85;

/// One of them, with what he holds.
pub(crate) fn one(d: &mut DrawList, fight: &Fight, k: usize, foe: &Foe, anger: f32) {
    let who = if foe.who == Who::Thug { folk::Who::Thug } else { folk::Who::Guard };
    let build = foe.body().build;
    let joints = foe.person.joints(&build);
    // One right before the eye hides the whole fight: he is left out.
    let eye = fight.camera().from;
    if (joints.neck - eye).length() < 0.62 * M {
        return;
    }
    let floor = fight.site.floor(foe.at, foe.on);
    if !matches!(foe.does, Does::Flies { .. }) {
        let middle = (joints.ankles[0] + joints.ankles[1]) * 0.5;
        draw::blot(d, middle.ground().at_height(floor * M));
    }
    draw::folk(d, who, &joints, anger);
    let hand = joints.bones(&build)[Part::HandRight as usize];
    let lies = match foe.does {
        Does::Winds { .. } | Does::Swings { .. } => WINDS,
        Does::Covers => 0.1,
        _ => 0.35,
    };
    let turn = hand.turn * Turn3::about(vec3(0.0, 1.0, 0.0), lies);
    let palm = hand.at + hand.turn.apply(vec3(2.0, 0.0, -8.0) * CM);
    let pipe = foe.who == Who::Thug;
    if foe.armed {
        things::weapon(d, pipe, palm, turn);
    }
    if matches!(foe.does, Does::Stuck | Does::Climbs) {
        // Stones that came up round him.
        for n in 0..9u32 {
            let own = |m: u32| hash(k as u32 * 61 + n * 7 + m);
            let at = foe.at + Vec2::from_angle(n as f32 * 0.7 + own(0) * 0.4) * (0.34 + 0.14 * own(1));
            d.block(at.at_height(floor + 0.06) * M, vec3(0.2, 0.15, 0.14) * M, Color::rgb(58, 57, 54)).orient(Turn3::about_z(own(2) * 6.0) * Turn3::about(vec3(0.0, 1.0, 0.0), own(3)));
        }
    }
    if let Some((at, time, red)) = glint_at(fight, k, foe) {
        d.lamp(at, 2.6 * M, if red { RED } else { YELLOW }).strength(0.6 + 2.0 * burst(time));
    }
}

/// Where the star is that says a blow is coming: at the end of what he hits with. With how
/// long it has been there, and whether it is a red one.
pub fn glint_at(fight: &Fight, k: usize, foe: &Foe) -> Option<(Vec3, f32, bool)> {
    let Does::Winds { .. } = foe.does else { return None };
    let blow = fight.blow_of(k)?;
    let build = foe.body().build;
    let joints = foe.person.joints(&build);
    let hand = joints.bones(&build)[Part::HandRight as usize];
    let palm = hand.at + hand.turn.apply(vec3(2.0, 0.0, -8.0) * CM);
    let turn = hand.turn * Turn3::about(vec3(0.0, 1.0, 0.0), WINDS);
    let at = match blow.kind {
        Kind::Kick => joints.ankles[1],
        Kind::Barge => joints.shoulders[0] + vec3(0.0, 0.0, 0.1 * M),
        _ if foe.armed => palm + turn.apply(vec3(things::long(foe.who == Who::Thug), 0.0, 0.0) * M),
        _ => palm,
    };
    Some((at, foe.time, blow.red))
}

/// A star bursts as a blow is drawn back, and then stays small until it comes.
pub fn burst(time: f32) -> f32 {
    (time / 0.05).min(1.0) * (1.0 - ((time - 0.05) / 0.22).clamp(0.0, 1.0) * 0.6)
}

/// The street heaves over him as he goes along under it.
pub(crate) fn heap(d: &mut DrawList, fight: &Fight) {
    let at = fight.him.man.at;
    let floor = fight.site.floor(at, fight.him.on);
    for n in 0..16u32 {
        let own = |m: u32| hash(fight.tick / 5 * 3 + n * 11 + m);
        let on = at + Vec2::from_angle(n as f32 * 0.39 + own(0)) * (0.52 * hash(n * 5 + 3));
        let up = floor + 0.03 + 0.15 * (1.0 - on.distance(at) / 0.6) + 0.04 * own(1);
        d.block(on.at_height(up) * M, vec3(0.24, 0.18, 0.15) * M, Color::rgb(58, 57, 54)).orient(Turn3::about_z(hash(n * 3) * 6.0) * Turn3::about(vec3(0.0, 1.0, 0.0), own(2) * 0.8 - 0.4));
    }
}

pub fn puffs(d: &mut DrawList, site: Site, puff: &Puff) {
    let (count, fast, up, size) = match puff.kind {
        PuffKind::Blood => (9, 2.2, 1.0, 0.035),
        PuffKind::Sparks => (11, 3.6, 1.6, 0.022),
        PuffKind::Dirt => (7, 1.3, 2.6, 0.085),
        PuffKind::Splinters => (8, 2.6, 2.6, 0.06),
        PuffKind::Ring => (0, 0.0, 0.0, 0.0),
    };
    let time = puff.since;
    let share = (time / puff.kind.lasts()).clamp(0.0, 1.0);
    for n in 0..count {
        let own = |m: u32| hash(puff.seed.wrapping_mul(17).wrapping_add(n * 5 + m));
        let aside = Vec2::from_angle(own(0) * std::f32::consts::TAU) * (0.55 * own(1));
        let vel = ((puff.way + aside) * (fast * (0.4 + 0.8 * own(2)))).at_height(up * (0.3 + 0.9 * own(3)));
        let at = puff.at + vel * time + vec3(0.0, 0.0, -4.9 * time * time);
        let floor = site.under(at);
        let at = vec3(at.x, at.y, at.z.max(floor + 0.02));
        let s = size * (0.6 + 0.8 * own(4)) * (1.0 - share * share);
        let turn = Turn3::about_z(own(0) * 6.0 + time * 9.0) * Turn3::about(vec3(1.0, 0.0, 0.0), time * 7.0 * own(1));
        match puff.kind {
            PuffKind::Sparks => {
                d.block(at * M, vec3(s * 2.6, s, s) * M, Color::rgb(255, 226, 150)).orient(turn).shine(1.0).no_shadow();
            }
            PuffKind::Blood => {
                d.block(at * M, vec3(s, s, s) * M, Color::rgb(88, 20, 18)).orient(turn).no_shadow();
            }
            PuffKind::Splinters => {
                d.block(at * M, vec3(s * 5.0, s, s * 0.5) * M, Color::rgb(96, 62, 50)).orient(turn).no_shadow();
            }
            _ => {
                d.block(at * M, vec3(s, s * 0.8, s * 0.7) * M, Color::rgb(60, 54, 46)).orient(turn).no_shadow();
            }
        }
    }
}
