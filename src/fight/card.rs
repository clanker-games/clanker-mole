//! What is written over the fight: his bars and his breath, which arm he has, what the buttons
//! do, and the card that changes it all. Suspicion has no place here, by the owner's word.

use engine::prelude::*;

use super::bench::{AGAIN_ROW, ROWS};
use super::foe::Does;
use super::him::{ANGER, Act, FATIGUE, GLOOM, WOUNDS};
use super::numbers::Arm;
use super::picture::{RED, YELLOW, burst, glint_at};
use super::{Fight, Phase};
use crate::CANVAS_SIZE;
use crate::hud::INK;
use crate::letters::{HUGE, Hand, SAID, SMALL, TITLE};
use crate::man::wrapped;
use crate::place::M;

const W: f32 = CANVAS_SIZE.0 as f32;
const H: f32 = CANVAS_SIZE.1 as f32;
const DIM: Color = Color::hex(0x98_92_80);
pub(crate) const AMBER: Color = Color::hex(0xe0_a8_54);
pub(crate) const WORSE: Color = Color::hex(0xe0_7c_5c);
pub(crate) const BACK: Color = Color::rgba(10, 12, 11, 190);
const EMPTY: Color = Color::rgb(34, 36, 33);

pub(crate) fn middle(d: &mut DrawList, hand: &Hand, y: f32, text: &str, color: Color) {
    hand.say(d, vec2((W - hand.wide(text)) / 2.0, y), text, color, "hud");
}

pub(crate) fn faded(color: Color, share: f32) -> Color {
    Color::rgba(color.r, color.g, color.b, (f32::from(color.a) * share.clamp(0.0, 1.0)) as u8)
}

pub fn draw(d: &mut DrawList, fight: &Fight) {
    health(d, fight);
    stars(d, fight);
    warnings(d, fight);
    bars(d, fight);
    breath(d, fight);
    if let Some(bench) = fight.bench {
        return card(d, fight, bench.row);
    }
    hints(d, fight);
    if let Some((words, left)) = &fight.tells
        && fight.phase == Phase::Fights
    {
        let lines = SAID.wrap(words, 300.0);
        for (k, line) in lines.iter().enumerate() {
            middle(d, &SAID, 66.0 + k as f32 * 13.0, line, faded(INK, left * 2.0));
        }
    }
    if !fight.begun {
        middle(d, &TITLE, 84.0, "They wait for you", AMBER);
        middle(d, &SAID, 104.0, "Yellow can be blocked. Red has to be dodged.", INK);
    }
    match fight.phase {
        Phase::Lost { since } => ends(d, fight, "DOWN", WORSE, since - 0.4),
        Phase::Won { since } => ends(d, fight, "BOTH DOWN", AMBER, since - 0.6),
        Phase::Fights => {}
    }
}

fn ends(d: &mut DrawList, fight: &Fight, head: &str, color: Color, since: f32) {
    if since <= 0.0 {
        return;
    }
    let share = (since * 3.0).min(1.0);
    d.rect(Rect::new(0.0, 72.0, W, 90.0), faded(BACK, share));
    let head = if fight.foes.len() < 2 && head == "BOTH DOWN" { "HE'S DOWN" } else { head };
    middle(d, &HUGE, 80.0, head, faded(color, share));
    let s = &fight.score;
    let line = format!("{:.0} seconds.  Hit {}.  Blocked {}, {} of them perfectly.  Slipped {}.", s.time, s.hurt, s.blocked + s.perfect, s.perfect, s.slipped);
    middle(d, &SAID, 118.0, &line, faded(INK, share));
    middle(d, &SAID, 138.0, "{swipe} or {again} again    {bench} change his arm and his bars", faded(INK, share));
}

/// His four bars, as the gauge at home shows them.
pub(crate) fn bars(d: &mut DrawList, fight: &Fight) {
    let t = &fight.tuning;
    let (x, y) = (12.0, 12.0);
    d.round_rect(Rect::new(x - 6.0, y - 6.0, 170.0, 56.0), 3.0, BACK);
    let all = [(ANGER, "Anger", 0xc8_50_38), (WOUNDS, "Wounds", 0xa8_34_40), (FATIGUE, "Fatigue", 0xc0_98_4c), (GLOOM, "Gloom", 0x6c_80_94)];
    for (k, (bar, name, color)) in all.into_iter().enumerate() {
        let y = y + k as f32 * 12.0;
        let wrath = bar == ANGER && fight.him.wrath > 0.0;
        let share = if wrath { fight.him.wrath / t.bars.wrath } else { fight.him.share(bar, t) };
        let bad = bar == WOUNDS && share > 0.75;
        let blinks = (wrath || bad) && (fight.tick / 9).is_multiple_of(2);
        SMALL.print(d, vec2(x, y - 0.5), if wrath { "WRATH" } else { name }, if wrath || bad { WORSE } else { INK }, "hud");
        d.rect(Rect::new(x + 50.0, y, 104.0, 6.0), EMPTY);
        d.rect(Rect::new(x + 50.0, y, 104.0 * share, 6.0), if blinks { INK } else { Color::hex(color) });
        for q in 1..4 {
            d.rect(Rect::new(x + 50.0 + 26.0 * q as f32, y, 0.7, 6.0), Color::rgba(0, 0, 0, 120));
        }
    }
}

/// His breath, in the middle below him: as long as he can have, and dark where fatigue took it.
pub(crate) fn breath(d: &mut DrawList, fight: &Fight) {
    let (him, t) = (&fight.him, &fight.tuning);
    let wide = 150.0;
    let (x, y) = ((W - wide) / 2.0, H - 34.0);
    let whole = t.him.breath;
    d.round_rect(Rect::new(x - 3.0, y - 3.0, wide + 6.0, 10.0), 3.0, BACK);
    d.rect(Rect::new(x, y, wide * him.most(t) / whole, 4.0), EMPTY);
    let color = if him.winded { if (fight.tick / 7).is_multiple_of(2) { WORSE } else { Color::rgb(110, 60, 46) } } else { Color::hex(0xa8_bc_a4) };
    d.rect(Rect::new(x, y, wide * (him.breath / whole).clamp(0.0, 1.0), 4.0), color);
    if him.winded {
        middle(d, &SMALL, y - 15.0, "out of breath", WORSE);
    } else if let Act::Draws = him.act {
        let much = ((him.time - t.metal.least) / (t.metal.full - t.metal.least)).clamp(0.0, 1.0);
        d.rect(Rect::new(x, y - 9.0, wide * much, 3.0), if much >= 1.0 { INK } else { AMBER });
    } else if let Act::Has { left, .. } = him.act {
        d.rect(Rect::new(x, y - 9.0, wide * (left / 2.2).clamp(0.0, 1.0), 3.0), AMBER);
    } else if him.edge.is_some() {
        middle(d, &SAID, y - 17.0, "{swipe} now", AMBER);
    }
}

pub fn arm_does(arm: Arm) -> (&'static str, &'static str) {
    match arm {
        Arm::Hand => ("His own hand", "grab"),
        Arm::Hook => ("The hook", "hook"),
        Arm::Metal => ("The metal hand", "hold: fist"),
    }
}

pub(crate) fn hints(d: &mut DrawList, fight: &Fight) {
    let (name, does) = arm_does(fight.him.arm);
    d.round_rect(Rect::new(W - 130.0, 6.0, 124.0, 31.0), 3.0, BACK);
    SAID.print(d, vec2(W - 124.0, 12.0), name, AMBER, "hud");
    SMALL.print(d, vec2(W - 124.0, 25.0), "{bench} changes it", DIM, "hud");
    let holds = matches!(fight.him.act, Act::Has { .. });
    let line = if holds {
        "{swipe} claw him   {arm} throw him   {dodge} let go".to_string()
    } else if fight.him.act == Act::Under {
        "{under} up, under one of them".to_string()
    } else if fight.him.wrath > 0.0 {
        format!("{{swipe}} claws  {{dodge}} dodge  {{arm}} {does}  and no block, while the wrath lasts")
    } else {
        format!("{{swipe}} claws  {{block}} block  {{dodge}} dodge  {{arm}} {does}  {{under}} under  {{hurry}} run")
    };
    let wide = SMALL.wide(&line);
    d.round_rect(Rect::new((W - wide) / 2.0 - 8.0, H - 21.0, wide + 16.0, 17.0), 3.0, BACK);
    SMALL.print(d, vec2((W - wide) / 2.0, H - 16.0), &line, INK, "hud");
}

/// How much each of them can still take, over his head, once he is hurt.
pub(crate) fn health(d: &mut DrawList, fight: &Fight) {
    if !fight.tuning.health {
        return;
    }
    let camera = fight.camera();
    let mut last: Option<Vec2> = None;
    for (k, foe) in fight.foes.iter().enumerate() {
        let share = foe.health / fight.kind(k).health;
        if !foe.lives() || share >= 1.0 {
            continue;
        }
        // Not over one who lies or flies: it would cover him.
        if foe.person.limp.is_some() {
            continue;
        }
        let (high, at) = (2.12 + foe.up, foe.at);
        let up = fight.site.floor(at, foe.on) + high;
        let Some(on) = camera.project(at.at_height(up) * M, CANVAS_SIZE) else { continue };
        if !(20.0..W - 20.0).contains(&on.x) || !(4.0..H).contains(&on.y) {
            continue;
        }
        let wide = 40.0;
        let (x, mut y) = (on.x - wide / 2.0, on.y.max(96.0));
        // Two that stand close have them one over the other.
        if last.is_some_and(|other| (other.x - x).abs() < wide + 4.0 && (other.y - y).abs() < 7.0) {
            y -= 8.0;
        }
        last = Some(vec2(x, y));
        d.rect(Rect::new(x - 1.0, y - 1.0, wide + 2.0, 5.0), BACK);
        let open = matches!(foe.does, Does::Opens | Does::Stuck);
        d.rect(Rect::new(x, y, wide * share, 3.0), if open && (fight.tick / 5).is_multiple_of(2) { INK } else { Color::hex(0xa8_34_40) });
    }
}

/// The star on a blow that is coming. It is drawn over the picture, so that his own back never
/// hides it. A red one has more points, for who can't tell the colors apart.
pub(crate) fn stars(d: &mut DrawList, fight: &Fight) {
    let camera = fight.camera();
    for (k, foe) in fight.foes.iter().enumerate() {
        let Some((at, time, red)) = glint_at(fight, k, foe) else { continue };
        let Some(on) = camera.project(at, CANVAS_SIZE) else { continue };
        let far = (at - camera.from).length() / M;
        let long = 34.0 * burst(time) * (4.5 / far.max(2.0));
        let (color, points) = if red { (RED, 4) } else { (YELLOW, 2) };
        for (share, color) in [(1.0, color), (0.5, Color::rgb(255, 250, 232))] {
            let (long, thin) = (long * share, 2.6 * share);
            for n in 0..points {
                let way = Vec2::from_angle(std::f32::consts::PI * n as f32 / points as f32);
                let side = way.perpendicular() * thin;
                d.triangle(on + way * long, on + side, on - side, color);
                d.triangle(on - way * long, on + side, on - side, color);
            }
        }
    }
}

/// A wedge at the side of the picture where a blow comes from that he can't see.
pub(crate) fn warnings(d: &mut DrawList, fight: &Fight) {
    let man = &fight.him.man;
    for (k, foe) in fight.foes.iter().enumerate() {
        if !foe.strikes() || foe.unseen <= 0.0 {
            continue;
        }
        let Some(blow) = fight.blow_of(k) else { continue };
        let color = if blow.red { RED } else { YELLOW };
        let right = wrapped((foe.at - man.at).angle() - man.yaw) > 0.0;
        let (x, tip) = if right { (W - 26.0, W - 8.0) } else { (26.0, 8.0) };
        let y = H * 0.48;
        d.triangle(vec2(tip, y), vec2(x, y - 20.0), vec2(x, y + 20.0), color);
    }
}

/// The card that changes it all.
pub(crate) fn card(d: &mut DrawList, fight: &Fight, row: usize) {
    d.rect(Rect::new(0.0, 0.0, W, H), Color::rgba(4, 6, 5, 130));
    let (x, y, wide) = (150.0, 58.0, 340.0);
    d.round_rect(Rect::new(x, y, wide, 248.0), 4.0, Color::rgba(14, 16, 14, 240));
    TITLE.print(d, vec2(x + 16.0, y + 12.0), "Try it another way", AMBER, "hud");
    for (k, name) in ROWS.iter().enumerate() {
        let at = y + 42.0 + k as f32 * 16.0;
        let on = k == row;
        if on {
            d.round_rect(Rect::new(x + 8.0, at - 4.0, wide - 16.0, 15.0), 2.0, Color::rgba(62, 56, 42, 255));
        }
        SAID.print(d, vec2(x + 16.0, at), name, if on { Color::hex(0xff_f6_e0) } else { INK }, "hud");
        let (value, _) = fight.bench_row(k);
        if (1..=4).contains(&k) {
            let share = [fight.set.anger, fight.set.wounds, fight.set.fatigue, fight.set.gloom][k - 1] / fight.tuning.bars.full;
            d.rect(Rect::new(x + 120.0, at + 1.0, 96.0, 5.0), EMPTY);
            d.rect(Rect::new(x + 120.0, at + 1.0, 96.0 * share, 5.0), if on { AMBER } else { DIM });
            SAID.print(d, vec2(x + 226.0, at), value, if on { INK } else { DIM }, "hud");
        } else if k != AGAIN_ROW {
            SAID.print(d, vec2(x + 120.0, at), if on { format!("< {value} >") } else { value }, if on { INK } else { DIM }, "hud");
        }
    }
    let (_, note) = fight.bench_row(row);
    for (k, line) in SMALL.wrap(note, wide - 32.0).iter().enumerate() {
        SMALL.print(d, vec2(x + 16.0, y + 194.0 + k as f32 * 10.0), line, DIM, "hud");
    }
    SMALL.print(d, vec2(x + 16.0, y + 230.0), "Up, down to pick.  Left, right to change.  {bench} back to it", INK, "hud");
}
