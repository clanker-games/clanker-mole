//! What is drawn over the picture: the gauge behind his ear, the hours, where to go, what
//! is said, the buttons of a choice, and words on black. No line of it says how near they
//! are to knowing him: the street does that.

use engine::prelude::*;

use crate::letters::{CARD, HUGE, Hand, SAID, SMALL, TITLE};
use crate::night::{Board, Button, Card, LETTERS, Passes, Scene};
use crate::place::M;
use crate::rules::{Bar, End, Slot, Tone};
use crate::place::Place;
use crate::{Bars, CANVAS_SIZE, Costs, World, words};

const W: f32 = CANVAS_SIZE.0 as f32;
const H: f32 = CANVAS_SIZE.1 as f32;

pub const INK: Color = Color::hex(0xe8_e0_cc);
const DIM: Color = Color::hex(0x98_92_80);
const AMBER: Color = Color::hex(0xe0_a8_54);
const WORSE: Color = Color::hex(0xe0_7c_5c);
const BETTER: Color = Color::hex(0x94_c8_ac);
const BACK: Color = Color::rgba(10, 12, 11, 205);

fn bar_color(bar: Bar) -> Color {
    Color::hex(match bar {
        Bar::Anger => 0xc8_50_38,
        Bar::Wounds => 0xa8_34_40,
        Bar::Fatigue => 0xc0_98_4c,
        Bar::Gloom => 0x6c_80_94,
    })
}

fn middle(d: &mut DrawList, hand: &Hand, y: f32, text: &str, color: Color, tag: &'static str) {
    hand.say(d, vec2((W - hand.wide(text)) / 2.0, y), text, color, tag);
}

fn faded(color: Color, share: f32) -> Color {
    Color::rgba(color.r, color.g, color.b, (f32::from(color.a) * share.clamp(0.0, 1.0)) as u8)
}

/// The edges go dark as he tires, in steps.
fn tired(d: &mut DrawList, fatigue: f32) {
    if fatigue <= 0.0 {
        return;
    }
    for step in 0..4 {
        let in_by = (34.0 + 30.0 * fatigue) * (1.0 - step as f32 * 0.24);
        let dark = Color::rgba(4, 5, 5, (46.0 * fatigue) as u8 + 8);
        let (x, y) = (in_by * 1.5, in_by * 0.72);
        d.rect(Rect::new(0.0, 0.0, W, y), dark);
        d.rect(Rect::new(0.0, H - y, W, y), dark);
        d.rect(Rect::new(0.0, y, x, H - 2.0 * y), dark);
        d.rect(Rect::new(W - x, y, x, H - 2.0 * y), dark);
    }
}

/// Half of what he had with two eyes is dark, or a part of it with something in the hole.
fn one_eye(d: &mut DrawList, lack: f32) {
    let wide = 214.0 * lack;
    for step in 0..12 {
        let x = wide * (1.0 - step as f32 * 0.06);
        d.polygon(&[vec2(0.0, 0.0), vec2(x + 26.0 * lack, 0.0), vec2(x, H * 0.5), vec2(x + 26.0 * lack, H), vec2(0.0, H)], Color::rgba(3, 3, 4, 62));
    }
}

/// What a bad camera and a bad wire do to a picture.
fn tube(d: &mut DrawList, tick: u32, label: &str) {
    let (left, wide) = (80.0, 480.0);
    let black = Color::rgb(3, 4, 4);
    for k in 0..90 {
        d.rect(Rect::new(left, k as f32 * 4.0, wide, 1.4), Color::rgba(0, 0, 0, 78));
    }
    let slow = tick / 5;
    for k in 0..46 {
        let own = slow * 97 + k * 3;
        let (x, y) = (crate::draw::hash(own), crate::draw::hash(own + 1));
        let light = crate::draw::hash(own + 2);
        let color = if light > 0.5 { Color::rgba(190, 204, 196, 26) } else { Color::rgba(0, 0, 0, 60) };
        d.rect(Rect::new(left + x * wide, (y * H).floor(), 6.0 + 60.0 * light, 1.6), color);
    }
    // A bar rolls down it.
    let y = (tick as f32 * 0.9) % (H + 90.0) - 90.0;
    d.rect(Rect::new(left, y, wide, 54.0), Color::rgba(200, 220, 210, 13));
    d.rect(Rect::new(left, y + 54.0, wide, 3.0), Color::rgba(0, 0, 0, 90));
    d.rect(Rect::new(0.0, 0.0, left, H), black);
    d.rect(Rect::new(left + wide, 0.0, left, H), black);
    let pale = Color::rgb(196, 210, 202);
    SAID.say(d, vec2(left + 12.0, 12.0), label, pale, "hud");
    if (tick / 30).is_multiple_of(2) {
        d.round_rect(Rect::new(left + wide - 22.0, 12.0, 8.0, 8.0), 4.0, Color::rgb(196, 60, 48));
    }
}

/// The four bars. `turns` is what the button that he is at would do to each.
fn gauge(d: &mut DrawList, world: &World, at: Vec2, bars: usize, turns: [i32; 4]) {
    let r = &world.tuning.rules;
    let long = 104.0;
    d.round_rect(Rect::new(at.x - 7.0, at.y - 7.0, long + 88.0 + if world.turned(Bar::Anger) { 32.0 } else { 0.0 }, bars as f32 * 12.0 + 10.0), 3.0, BACK);
    for (k, bar) in Bar::ALL.into_iter().enumerate().take(bars) {
        let full = world.run.long(r, bar) as f32;
        let whole = r.full as f32;
        let mut now = world.shown[k];
        // Near its end a needle shakes.
        if now >= whole * 0.83 || world.turned(bar) {
            now = (now + (crate::draw::hash(world.tick / 3 + k as u32 * 50) - 0.5) * 0.7).clamp(0.0, full);
        }
        let y = at.y + k as f32 * 12.0;
        let turned = world.turned(bar);
        let (name, _) = if turned { words::turned(bar) } else { words::bar(bar) };
        SMALL.print(d, vec2(at.x, y - 0.5), name, if turned { WORSE } else { INK }, "hud");
        let x = at.x + 54.0;
        let unit = long / whole;
        d.rect(Rect::new(x, y, unit * full, 6.0), Color::rgb(34, 36, 33));
        d.rect(Rect::new(x, y, unit * now, 6.0), bar_color(bar));
        let by = turns[k];
        if by != 0 {
            let to = (now + by as f32).clamp(0.0, full);
            let (from, to) = (now.min(to), now.max(to));
            let blink = (world.tick / 14).is_multiple_of(2);
            let color = if by > 0 { WORSE } else { BETTER };
            d.rect(Rect::new(x + unit * from, y, unit * (to - from), 6.0), faded(color, if blink { 1.0 } else { 0.62 }));
        }
        // A tick each quarter.
        for q in 1..4 {
            d.rect(Rect::new(x + unit * whole * 0.25 * q as f32, y, 0.7, 6.0), Color::rgba(0, 0, 0, 120));
        }
        let number = if bar == Bar::Anger && turned { format!("{} nights", world.run.wrath_left(r).max(0)) } else { format!("{}", world.run.bar(bar)) };
        let number = if number == "1 nights" { "1 night".to_string() } else { number };
        SMALL.print(d, vec2(x + long + 4.0, y - 0.5), number, if turned { WORSE } else { DIM }, "hud");
    }
}

/// The dial behind his ear, out in the street: it jumps as it clicks, and says no more.
fn clicks(d: &mut DrawList, world: &World) {
    let since = (world.tick % crate::night::CLICKS) as f32 * DT;
    let lit = (1.0 - since * 4.0).max(0.0);
    let at = vec2(26.0, H - 26.0);
    d.round_rect(Rect::new(at.x - 12.0, at.y - 12.0, 24.0, 24.0), 12.0, Color::rgb(92, 74, 44));
    d.round_rect(Rect::new(at.x - 9.5, at.y - 9.5, 19.0, 19.0), 9.5, Color::rgb(20, 20, 17));
    let turn = 0.55 + 0.35 * lit;
    let tip = at + Vec2::from_angle(-std::f32::consts::FRAC_PI_2 + turn) * 8.0;
    d.stroke(&[at, tip], 1.6, WORSE);
    d.round_rect(Rect::new(at.x - 2.0, at.y - 2.0, 4.0, 4.0), 2.0, INK);
    SMALL.print(d, vec2(at.x + 17.0, at.y - 3.5), "click", faded(WORSE, 0.35 + 0.65 * lit), "hud");
}

/// Tonight's hours, a valve each, and the clock.
fn hours(d: &mut DrawList, world: &World, spends: i32) {
    let r = &world.tuning.rules;
    let left = world.run.hours.max(0);
    let night = format!("Night {}", world.run.night);
    // The night goes from nine to three.
    let gone = r.hours - left;
    let clock = (21 + gone) % 24;
    let clock = match clock {
        0 => "12 AM".to_string(),
        1..=11 => format!("{clock} AM"),
        _ => format!("{} PM", clock - 12),
    };
    let wide = 178.0;
    let x = W - wide - 10.0;
    let scrap = format!("{} scrap", world.run.scrap);
    d.round_rect(Rect::new(x - 6.0, 8.0, wide + 8.0, 36.0), 3.0, BACK);
    SAID.print(d, vec2(x, 13.0), &night, INK, "hud");
    SAID.print(d, vec2(x + wide - 4.0 - SAID.wide(&clock), 13.0), &clock, AMBER, "hud");
    SMALL.print(d, vec2(x + (wide - 4.0 - SMALL.wide(&scrap)) / 2.0 + 4.0, 13.5), &scrap, DIM, "hud");
    for k in 0..r.hours {
        let at = Rect::new(x + k as f32 * 29.6, 28.0, 24.0, 10.0);
        let lit = k < left;
        let goes = lit && k >= left - spends;
        let color = if goes { faded(WORSE, if (world.tick / 14).is_multiple_of(2) { 1.0 } else { 0.5 }) } else if lit { AMBER } else { Color::rgb(44, 44, 38) };
        d.round_rect(at, 3.0, Color::rgb(24, 25, 22));
        d.round_rect(Rect::new(at.x + 2.5, at.y + 2.0, 19.0, 6.0), 2.5, color);
    }
}

/// What a button costs, in its own colors: worse is one, better the other.
fn costs(d: &mut DrawList, at: Vec2, button: &Button, dim: f32, how: Costs, tag: &'static str) {
    if let Some((bar, by)) = button.takes {
        let (name, _) = words::bar(bar);
        SMALL.print(d, at, format!("-{by} {name}"), faded(BETTER, dim), tag);
        return;
    }
    let Some(o) = &button.shown else { return };
    let mut x = at.x;
    let mut part = |text: String, color: Color| {
        SMALL.print(d, vec2(x, at.y), &text, faded(color, dim), tag);
        x += SMALL.wide(&text) + 9.0;
    };
    part(match o.hours {
        0 => "no time".to_string(),
        1 => "1 hour".to_string(),
        n => format!("{n} hours"),
    }, INK);
    for (by, name) in [(o.anger, "anger"), (o.wounds, "wounds"), (o.fatigue, "fatigue"), (o.gloom, "gloom")] {
        if by == 0 || how == Costs::Hidden {
            continue;
        }
        let color = if by > 0 { WORSE } else { BETTER };
        // A mark or two or three, by how much it is.
        let marks = [1, 4, 8].into_iter().filter(|&from| by.abs() >= from).count();
        let much = if how == Costs::Plain { format!("{by:+}") } else { if by > 0 { "+" } else { "-" }.repeat(marks) };
        part(format!("{much} {name}"), color);
    }
    if o.scrap != 0 && how != Costs::Hidden {
        part(format!("{:+} scrap", o.scrap), AMBER);
    }
}

fn board(d: &mut DrawList, world: &World, board: &Board) {
    let wide = if world.scene == Scene::Pick { 330.0 } else { 318.0 };
    let x = W - wide - 12.0;
    let inner = wide - 20.0;
    let small = matches!(world.scene, Scene::Case | Scene::Crate | Scene::Buyer | Scene::Stand | Scene::Bench | Scene::Straps { .. });
    // How high it all is, so it stands in the middle.
    let words_of = |button: &Button| SAID.wrap(&button.words, inner);
    let high = |button: &Button| {
        let cost = if button.shown.is_some() || button.takes.is_some() { 11.0 } else { 0.0 };
        let note = button.shut.unwrap_or(&button.note);
        let note = if note.is_empty() { 0.0 } else { SMALL.wrap(note, inner).len() as f32 * SMALL.pitch + 1.0 };
        words_of(button).len() as f32 * 11.5 + cost + note + 11.0
    };
    let tells: Vec<String> = board.tells.iter().flat_map(|line| SAID.wrap(line, wide)).collect();
    let title = if board.name.is_empty() { 0.0 } else { 23.0 };
    let head = title + tells.len() as f32 * SAID.pitch + 6.0;
    let all: f32 = head + board.buttons.iter().map(|button| high(button) + 4.0).sum::<f32>();
    let picked = board.buttons.get(usize::from(world.pick));
    let whys: Vec<String> = picked.and_then(|button| button.shown.as_ref()).map_or(Vec::new(), |o| o.why.iter().filter(|&&why| why != crate::rules::Why::OnFoot || world.man.place == crate::place::Place::Street).flat_map(|&why| SMALL.wrap(words::why(why).1, wide)).collect());
    let mut whys = whys;
    if world.swims() {
        whys.insert(0, words::SWIMS.into());
    }
    let hint = if board.buttons.len() > 1 { "Up or down to pick, hold {use} to choose" } else { "Hold {use} to choose" };
    let all_with = all + whys.len() as f32 * SMALL.pitch + 20.0;
    let low = if small { 52.0 } else { 20.0 };
    let mut y = ((H - all_with) / 2.0).max(low).min((H - all_with - 4.0).max(6.0));
    // It goes dark towards the buttons.
    for k in 0..15 {
        d.rect(Rect::new(x - 60.0 + k as f32 * 4.0, 0.0, 4.0, H), Color::rgba(6, 8, 7, k * 10));
    }
    d.rect(Rect::new(x, 0.0, W - x, H), Color::rgba(6, 8, 7, 150));
    if !board.name.is_empty() {
        TITLE.say(d, vec2(x, y), board.name, AMBER, "hud");
        y += title;
    }
    for line in &tells {
        SAID.say(d, vec2(x, y), line, INK, "hud");
        y += SAID.pitch;
    }
    y += 6.0;
    for (k, button) in board.buttons.iter().enumerate() {
        let own = high(button);
        let on = k == usize::from(world.pick);
        let open = button.shut.is_none();
        let box_ = Rect::new(x, y, wide, own);
        d.round_rect(box_, 3.0, if on { Color::rgba(44, 42, 34, 235) } else { Color::rgba(17, 19, 17, 225) });
        if on {
            let share = (world.held / world.tuning.hold).clamp(0.0, 1.0);
            if share > 0.0 {
                d.round_rect(Rect::new(x, y, (wide * share).max(4.0), own), 3.0, Color::rgba(196, 88, 52, 130));
            }
            d.rect(Rect::new(x, y + 2.0, 3.0, own - 4.0), if open { AMBER } else { DIM });
        }
        let dim = if open { 1.0 } else { 0.5 };
        let mut line = y + 6.0;
        for text in words_of(button) {
            SAID.print(d, vec2(x + 10.0, line), text, faded(if on { Color::hex(0xff_f6_e0) } else { INK }, dim), "hud");
            line += 11.5;
        }
        line += 1.0;
        if button.shown.is_some() || button.takes.is_some() {
            if world.swims() {
                // He sees them twice.
                let wave = |every: f32| trig::sin((world.tick % 36_000) as f32 * DT / every * std::f32::consts::TAU);
                let ghost = vec2(3.0 * wave(3.1), 1.6 * wave(2.3));
                costs(d, vec2(x + 10.0, line) + ghost, button, dim * 0.35, world.shows(), "ghost");
            }
            costs(d, vec2(x + 10.0, line), button, dim, world.shows(), "hud");
            line += 11.0;
        }
        let color = match button.shown.as_ref().map(|o| o.tone) {
            _ if !open => WORSE,
            Some(Tone::Harsh | Tone::Brutal) => Color::hex(0xc8_9c_60),
            Some(Tone::Kind) => Color::hex(0xd4_c0_e0),
            _ => DIM,
        };
        for text in SMALL.wrap(button.shut.unwrap_or(&button.note), inner) {
            SMALL.print(d, vec2(x + 10.0, line), text, color, "hud");
            line += SMALL.pitch;
        }
        y += own + 4.0;
    }
    y += 3.0;
    for line in whys {
        SMALL.say(d, vec2(x, y), line, DIM, "hud");
        y += SMALL.pitch;
    }
    SMALL.say(d, vec2(x, y + 5.0), hint, DIM, "hud");
}

/// Words on black, a letter after the other.
fn card(d: &mut DrawList, world: &World, card: Card) {
    d.rect(Rect::new(0.0, 0.0, W, H), Color::rgb(6, 7, 6));
    let lines = world.card_lines(card);
    let mut left = (world.since * LETTERS) as usize;
    let paper = matches!(card, Card::Paper { .. });
    let head = match card {
        Card::End { end } => match end {
            End::Found => "FOUND OUT",
            End::Wrath => "WRATH",
            End::Despair => "DESPAIR",
            End::Dead => "KILLED",
            End::Stands => "SEVEN NIGHTS",
        },
        _ => "",
    };
    let mut rows: Vec<(String, bool)> = Vec::new();
    for (k, line) in lines.iter().enumerate() {
        let big = paper && k == 0;
        rows.extend(if big { TITLE.wrap(line, 480.0) } else { CARD.wrap(line, 450.0) }.into_iter().map(|row| (row, big)));
        rows.push((String::new(), false));
    }
    rows.pop();
    let pitch = CARD.pitch;
    let high = rows.iter().map(|(row, big)| if *big { 24.0 } else if row.is_empty() { 11.0 } else { pitch }).sum::<f32>();
    let mut y = (H - high) / 2.0 - 10.0;
    if paper {
        // The evening paper, pinned up.
        d.rect(Rect::new(92.0, y - 34.0, W - 184.0, high + 62.0), Color::rgb(120, 114, 98));
        d.rect(Rect::new(100.0, y - 13.0, W - 200.0, 1.0), Color::rgb(60, 56, 48));
        SMALL.print(d, vec2(102.0, y - 26.0), "THE EVENING PAPER", Color::rgb(48, 44, 38), "hud");
        let price = "late edition";
        SMALL.print(d, vec2(W - 102.0 - SMALL.wide(price), y - 26.0), price, Color::rgb(48, 44, 38), "hud");
    }
    if !head.is_empty() {
        middle(d, &HUGE, y - 58.0, head, if head == "SEVEN NIGHTS" { AMBER } else { WORSE }, "hud");
    }
    for (row, big) in rows {
        if row.is_empty() {
            y += 11.0;
            continue;
        }
        let shown: String = row.chars().take(left).collect();
        left = left.saturating_sub(row.len());
        let hand = if big { &TITLE } else { &CARD };
        let x = (W - hand.wide(&row)) / 2.0;
        let color = if paper { Color::rgb(26, 24, 20) } else { INK };
        if !shown.is_empty() {
            hand.print(d, vec2(x, y), shown, color, "hud");
        }
        y += if big { 24.0 } else { pitch };
    }
    let typed = world.since * LETTERS >= lines.iter().map(String::len).sum::<usize>() as f32;
    if card == Card::Dawn {
        gauge(d, world, vec2((W - 192.0) / 2.0 + 7.0, H - 84.0), 4, [0; 4]);
        let night = format!("After night {}", world.run.night);
        middle(d, &SMALL, 34.0, &night, DIM, "hud");
    }
    if typed
        && let Card::End { end } = card
        && let Some(hint) = world.end_hint(end)
    {
        for (k, line) in SAID.wrap(hint, 420.0).iter().enumerate() {
            middle(d, &SAID, H - 62.0 + k as f32 * SAID.pitch, line, AMBER, "hud");
        }
    }
    if typed && world.tick / 30 % 3 < 2 {
        middle(d, &SMALL, H - 18.0, "{use} Go on", DIM, "hud");
    }
}

/// A line at the foot of the picture, with who says it.
fn saying(d: &mut DrawList, who: &str, text: &str, y: f32) {
    let wide = 420.0;
    let lines = SAID.wrap(text, wide);
    let name = if who.is_empty() { 0.0 } else { 12.0 };
    let high = lines.len() as f32 * SAID.pitch + name + 9.0;
    let longest = lines.iter().map(|line| SAID.wide(line)).fold(SMALL.wide(who), f32::max);
    let x = (W - longest) / 2.0;
    d.round_rect(Rect::new(x - 9.0, y - high, longest + 18.0, high), 3.0, BACK);
    let mut at = y - high + 6.0;
    if !who.is_empty() {
        SMALL.print(d, vec2(x, at), who, AMBER, "hud");
        at += name;
    }
    for line in lines {
        SAID.print(d, vec2(x, at), line, INK, "hud");
        at += SAID.pitch;
    }
}

/// A mark over a place, or at the edge of the picture on its side.
fn mark(d: &mut DrawList, world: &World, at: Vec3) {
    let camera = world.camera();
    let to = camera.project(at * M, CANVAS_SIZE).unwrap_or_else(|| {
        let ahead = (camera.at - camera.from).ground();
        let side = ahead.perpendicular().dot(at.ground() * M - camera.from.ground());
        vec2(if side > 0.0 { W } else { 0.0 }, 120.0)
    });
    // Under a line that he is told, not behind it.
    let top = if world.lesson().is_some() && to.x < 260.0 { 140.0 } else { 56.0 };
    let to = vec2(to.x.clamp(20.0, W - 20.0), to.y.clamp(top, H - 90.0));
    let bob = trig::sin((world.tick % 90) as f32 / 90.0 * std::f32::consts::TAU) * 2.0;
    let at = to + vec2(0.0, bob);
    d.triangle(at + vec2(-7.0, -11.0), at + vec2(7.0, -11.0), at + vec2(0.0, 1.5), Color::rgba(8, 10, 9, 200));
    d.triangle(at + vec2(-5.0, -10.0), at + vec2(5.0, -10.0), at, AMBER);
}

/// What there is to do, in the corner. Gives how far down it goes.
fn task(d: &mut DrawList, words: &str) -> f32 {
    let lines = SAID.wrap(words, 250.0);
    let wide = lines.iter().map(|line| SAID.wide(line)).fold(0.0, f32::max);
    d.round_rect(Rect::new(8.0, 8.0, wide + 13.0, lines.len() as f32 * SAID.pitch + 9.0), 3.0, BACK);
    for (k, line) in lines.iter().enumerate() {
        SAID.print(d, vec2(14.0, 14.0 + k as f32 * SAID.pitch), line, INK, "hud");
    }
    lines.len() as f32 * SAID.pitch + 17.0
}

/// What the button does here, and how far it is.
fn prompt(d: &mut DrawList, text: &str, share: f32) {
    let wide = SAID.wide(text);
    let x = (W - wide) / 2.0;
    d.round_rect(Rect::new(x - 9.0, 322.0, wide + 18.0, 21.0), 3.0, BACK);
    if share > 0.0 {
        d.rect(Rect::new(x - 9.0, 340.0, (wide + 18.0) * share, 3.0), WORSE);
    }
    SAID.print(d, vec2(x, 329.0), text, INK, "hud");
}

/// Where to go now.
fn goal(d: &mut DrawList, world: &World) {
    let Some((at, words)) = world.goal() else { return };
    if let Some(at) = at
        && (world.man.at.distance(at) > 1.6 || world.man.place == Place::Den)
    {
        mark(d, world, at.at_height(world.man.place.floor(at) + 2.25));
    }
    task(d, &words);
}

/// What he is told once, under what there is to do: `y` is where that ends.
fn lesson(d: &mut DrawList, words: &str, y: f32) {
    let lines = SAID.wrap(words, 212.0);
    let wide = lines.iter().map(|line| SAID.wide(line)).fold(0.0, f32::max);
    let high = lines.len() as f32 * SAID.pitch + 11.0;
    d.round_rect(Rect::new(8.0, y, wide + 22.0, high), 3.0, BACK);
    d.rect(Rect::new(8.0, y + 2.0, 3.0, high - 4.0), AMBER);
    for (k, line) in lines.iter().enumerate() {
        SAID.print(d, vec2(19.0, y + 7.0 + k as f32 * SAID.pitch), line, INK, "hud");
    }
}

/// The names of what he has never used, each over its thing, or at the edge of the picture on
/// its side. None lies on another, or on what is in `taken`.
fn tags(d: &mut DrawList, world: &World, mut taken: Vec<Rect>) {
    let camera = world.camera();
    let ahead = (camera.at - camera.from) * (1.0 / (camera.at - camera.from).length());
    let aside = ahead.ground().perpendicular().normalized();
    for tag in world.tags() {
        let to = tag.at * M - camera.from;
        let (far, side) = (to.dot(ahead), to.ground().dot(aside));
        let behind = far < 0.0 && side.abs() < 1.2 * M;
        let name = if behind { format!("Behind you: {}{}", tag.name[..1].to_lowercase(), &tag.name[1..]) } else { tag.name.to_string() };
        let wide = SAID.wide(&name) + 12.0;
        let on = camera.project(tag.at * M, CANVAS_SIZE).filter(|at| far > 0.5 * M && (wide / 2.0..W - wide / 2.0).contains(&at.x) && (40.0..H - 24.0).contains(&at.y));
        // Where its arrow's tip is, and the way the arrow points.
        let (tip, way) = match on {
            Some(at) => (at, vec2(0.0, 1.0)),
            None if behind => (vec2(W / 2.0, H - 5.0), vec2(0.0, 1.0)),
            None => (vec2(if side > 0.0 { W - 5.0 } else { 5.0 }, 236.0), vec2(side.signum(), 0.0)),
        };
        // The words are behind the arrow.
        let mut on = if way.x == 0.0 { Rect::new(tip.x - wide / 2.0, tip.y - 24.0, wide, 17.0) } else { Rect::new(tip.x - way.x * 7.0 - if way.x > 0.0 { wide } else { 0.0 }, tip.y - 8.5, wide, 17.0) };
        let lies = |on: Rect, taken: &[Rect]| taken.iter().any(|other| on.x < other.right() && other.x < on.right() && on.y < other.bottom() && other.y < on.bottom());
        let mut tries = 0;
        while lies(on, &taken) && tries < 5 {
            on.y -= 6.0;
            tries += 1;
        }
        if lies(on, &taken) || on.y < 40.0 {
            continue;
        }
        taken.push(Rect::new(on.x, on.y, on.w, on.h + 7.0));
        d.round_rect(on, 3.0, BACK);
        SAID.print(d, vec2(on.x + 6.0, on.y + 5.0), name, AMBER, "hud");
        let from = if way.x == 0.0 { vec2(tip.x, on.bottom()) } else { vec2(tip.x - way.x * 7.0, on.y + 8.5) };
        let across = way.perpendicular() * 5.0;
        d.triangle(from + across, from - across, from + way * 6.0, AMBER);
    }
}

impl World {
    /// Whether he reads tonight's costs through last night's drink.
    pub fn swims(&self) -> bool {
        self.run.drunk && self.scene == Scene::Case
    }

    /// How a choice says what it costs, tonight.
    pub fn shows(&self) -> Costs {
        if self.swims() && self.tuning.costs == Costs::Plain { Costs::Blurred } else { self.tuning.costs }
    }
}

pub fn draw(d: &mut DrawList, world: &World) {
    if let Scene::Card(which) = world.scene {
        return card(d, world, which);
    }
    let mood = world.mood();
    if world.on_tube() {
        let label = match (world.scene, world.went()) {
            (Scene::Missed { .. }, 0) => "CAMERA 2   10:14 PM",
            (Scene::Missed { .. }, _) => "CAMERA 7   10:14 PM",
            (Scene::Tape { page: 0 }, _) => "CAMERA 7   8:51 PM",
            (Scene::Tape { .. }, _) => "CAMERA 2   8:51 PM",
            _ => "CAMERA 3   LIVE",
        };
        tube(d, world.tick, label);
    } else {
        tired(d, mood.fatigue);
        if world.kept.opened && !matches!(world.scene, Scene::Deep | Scene::Roof | Scene::Buyer) {
            // Beside a board he would not be seen at all.
            let beside = matches!(world.scene, Scene::Stand | Scene::Bench | Scene::Straps { .. });
            one_eye(d, world.run.lack(Slot::Eye) * if beside { 0.5 } else { 1.0 });
        }
    }
    if world.dark > 0.0 {
        d.rect(Rect::new(0.0, 0.0, W, H), Color::rgba(3, 4, 4, (world.dark * 255.0) as u8));
    }
    let foot = vec2(17.0, H - 57.0);
    let board_now = world.board();
    let mut turns = [0; 4];
    let mut spends = 0;
    if let Some(o) = board_now.as_ref().and_then(|board| board.buttons.get(usize::from(world.pick))).filter(|button| button.shut.is_none()).and_then(|button| button.shown.as_ref()) {
        if world.shows() == Costs::Plain {
            turns = [o.anger, o.wounds, o.fatigue, o.gloom];
        }
        spends = o.hours;
    }
    let plays = world.kept.opened && !matches!(world.scene, Scene::Claws | Scene::Gauge { .. } | Scene::Falls { .. } | Scene::Pick | Scene::Deep | Scene::Roof | Scene::Shows { .. });
    if plays && !world.on_tube() {
        if world.tuning.bars == Bars::Always || world.man.place == Place::Den {
            gauge(d, world, foot, 4, turns);
        } else if world.nearly() {
            clicks(d, world);
        }
        hours(d, world, spends);
    }
    if let Some(board_now) = &board_now {
        board(d, world, board_now);
    }
    match world.scene {
        Scene::Gauge { bar } => {
            let bars = usize::from(bar).min(3) + 1;
            // It flickers as it comes on.
            let on = world.since > 0.5 || (world.tick / 3).is_multiple_of(2);
            gauge(d, world, foot, if on { bars } else { bars - 1 }, [0; 4]);
            let text = Bar::ALL.get(usize::from(bar)).map_or(words::GAUGE_LAST, |&bar| words::bar(bar).1);
            saying(d, "The gauge", text, 282.0);
            middle(d, &SMALL, H - 16.0, "{use} Go on", DIM, "hud");
        }
        Scene::Deep => {
            task(d, if world.deep < 1.0 { "The great job. Five hours." } else { world.deep_line() });
            prompt(d, "Hold {use} to dig", world.deep / 5.0);
        }
        Scene::Shows { slot } => {
            let (head, loss, text) = world.shown_words(slot);
            let share = ((world.since - 0.35) * 1.6).clamp(0.0, 1.0);
            let color = if loss { WORSE } else { AMBER };
            if share > 0.0 {
                // In the corner over the screens, so that nothing is between us and him.
                let (hand, tall) = if loss { (&HUGE, 32.0) } else { (&TITLE, 20.0) };
                let lines = hand.wrap(head, 215.0);
                let wide = lines.iter().map(|line| hand.wide(line)).fold(0.0, f32::max);
                d.round_rect(Rect::new(8.0, 8.0, wide + 20.0, lines.len() as f32 * tall + 12.0), 3.0, faded(BACK, share));
                for (k, line) in lines.iter().enumerate() {
                    hand.print(d, vec2(18.0, 17.0 + tall * k as f32), line, faded(color, share), "hud");
                }
            }
            if world.since > 1.0 {
                saying(d, "", &text, 336.0);
            }
            if world.since > 1.3 {
                middle(d, &SMALL, H - 14.0, "{use} Go on", DIM, "hud");
            }
        }
        Scene::Dusk => {
            let share = (world.since * 2.0).min((2.6 - world.since) * 2.0).clamp(0.0, 1.0);
            let text = format!("NIGHT {}", world.run.night);
            HUGE.print(d, vec2((W - HUGE.wide(&text)) / 2.0, 92.0), text, faded(INK, share), "hud");
        }
        Scene::Phones => {
            let rings = usize::from(world.heard != [false; 2]);
            task(d, words::RINGS[rings]);
            let at = world.at_phone();
            for (line, phone) in crate::calls::PHONES.into_iter().enumerate() {
                if world.rings(line) && at != Some(line) {
                    mark(d, world, phone + vec3(0.0, 0.0, 0.5));
                }
            }
            match at {
                Some(line) => prompt(d, words::LIFTS[line], 0.0),
                None => middle(d, &SMALL, H - 16.0, "WASD or the left stick to walk, the mouse or the right stick to look round", INK, "hud"),
            }
        }
        Scene::Call { .. } | Scene::Hut | Scene::Caught => middle(d, &SMALL, H - 16.0, "{use} Go on", DIM, "hud"),
        Scene::Rocks => {
            let out = (world.hauled as usize).min(3);
            task(d, words::UNDER[out]);
            if out < 3 {
                prompt(d, "Hold {use} to dig", world.hauled.fract());
            }
        }
        Scene::Missed { .. } | Scene::Tape { .. } => {
            saying(d, "", world.caption().unwrap_or(""), 330.0);
        }
        Scene::Tunnel => {
            // Its name stands over it while the eye rests on it.
            let at = vec3(0.0, 0.0, 1.75);
            if (1.0..crate::teach::SEEN - 1.1).contains(&world.since) {
                mark(d, world, at);
            }
            saying(d, "Radio", words::RADIO_TUNNEL, 286.0);
            middle(d, &SMALL, H - 16.0, "{use} Go on", DIM, "hud");
        }
        Scene::Free => {
            goal(d, world);
            // The gauge, the hours, what there is to do and what is said.
            let mut taken = vec![Rect::new(0.0, H - 66.0, 210.0, 66.0), Rect::new(W - 210.0, 0.0, 210.0, 48.0), Rect::new(0.0, 0.0, 275.0, 42.0)];
            if world.lesson().is_some() {
                taken.push(Rect::new(0.0, 0.0, 250.0, 126.0));
            }
            if !world.sayings.is_empty() {
                taken.push(Rect::new(90.0, 236.0, 460.0, 52.0));
            }
            if let Some((_, line)) = world.spot() {
                let hand = &SAID;
                let lines = hand.wrap(&line, 330.0);
                let wide = lines.iter().map(|line| hand.wide(line)).fold(0.0, f32::max);
                let high = lines.len() as f32 * 13.0 + 9.0;
                let x = (W - wide) / 2.0 + 70.0;
                let on = Rect::new(x - 9.0, H - 14.0 - high, wide + 18.0, high);
                // With room for the arrow of what is behind him.
                taken.push(Rect::new(on.x, on.y - 11.0, on.w, on.h + 11.0));
                d.round_rect(on, 3.0, BACK);
                for (k, text) in lines.iter().enumerate() {
                    hand.print(d, vec2(x, H - 7.0 - high + k as f32 * 13.0), text, INK, "hud");
                }
            }
            tags(d, world, taken);
        }
        Scene::After { blows, slipped, .. } => {
            let (_, said) = world.pressed();
            let mut text = said.after.to_string();
            if blows {
                text += " Then somebody steps out of the dark.";
            } else if slipped {
                text += " You hear boots, and you're down your tunnel before they turn the corner.";
            }
            saying(d, "", &text, 296.0);
            if world.since > 0.9 {
                middle(d, &SMALL, H - 14.0, "{use} Go on", DIM, "hud");
            }
        }
        Scene::Fight => {
            if let Some(brawl) = &world.brawl
                && brawl.over.is_none()
            {
                // To the right of the gauge.
                let mut line = |y: f32, text: &str, color: Color| SAID.say(d, vec2(424.0 - SAID.wide(text) / 2.0, y), text, color, "hud");
                line(336.0, "{swipe} swipe   {block} hold to block   {shove} shove", INK);
                let told = match brawl.does {
                    crate::brawl::His::Winds => "He swings. Block it.",
                    crate::brawl::His::Covers => "His guard is up. Shove him.",
                    _ => "",
                };
                line(316.0, told, AMBER);
            }
        }
        Scene::Watch if world.on_tube() => {
            if let Some(later) = world.run.due().filter(|later| later.seen.is_some()) {
                let said = words::case(&later.case).said(&later.id);
                let bad = later.seen == Some(true);
                saying(d, "", if bad { said.badly } else { said.well }, 326.0);
                if world.since > 4.0 {
                    middle(d, &SMALL, H - 14.0, "{use} Get up", DIM, "hud");
                }
            }
        }
        Scene::Passes(Passes::Amends) => saying(d, "", "You carry coal, mend a roof, and say nothing. Some of them let you.", 282.0),
        Scene::Passes(Passes::Has(vice)) => saying(d, "", words::vice(vice).2, 282.0),
        Scene::Passes(Passes::Among) => saying(d, "", "Cards, their gin and their jokes. You laugh when they do.", 282.0),
        Scene::Passes(Passes::Home) => saying(d, "", "The stove ticks. For a while nobody wants anything from you.", 282.0),
        _ => {}
    }
    if let Some(now) = world.lesson() {
        let y = if world.scene == Scene::Free { world.goal().map_or(8.0, |(_, words)| SAID.wrap(&words, 250.0).len() as f32 * SAID.pitch + 21.0) } else { 8.0 };
        lesson(d, words::how(now.how).1, y);
    }
    if let Some(line) = world.sayings.first()
        && !matches!(world.scene, Scene::Case | Scene::After { .. } | Scene::Watch | Scene::Fight | Scene::Passes(_))
        && line.time > 0.0
    {
        saying(d, &line.who, &line.text, 286.0);
    }
}
