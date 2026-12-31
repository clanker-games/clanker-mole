//! The menu Esc opens (the engine's A201), as the owner picked it on 2026-12-31: one of the
//! screens in his den. Its rows are on the glass, over the street as a bad camera has it, and
//! which man this is, the night and its hours are on notes taped beside it.
//!
//! It never says more than the picture does as he plays: no bar, and nothing of how near they
//! are to knowing him. The street on the glass is a still, the same every night, and before
//! he has his gauge the notes say only which man he is.

use engine::prelude::*;

use crate::draw::hash;
use crate::letters::Hand;
use crate::{CANVAS_SIZE, World};

mod picture;

const W: f32 = CANVAS_SIZE.0 as f32;
const H: f32 = CANVAS_SIZE.1 as f32;

const INK: Color = Color::hex(0xe8_e0_cc);
const GLASS: Color = Color::hex(0x17_18_17);
const PALE: Color = Color::hex(0xb9_cf_c0);
const AMBER: Color = Color::hex(0xe4_aa_5a);
const RED: Color = Color::hex(0xc8_50_38);
const CASE: Color = Color::hex(0x8b_97_9a);
const CASE_DIM: Color = Color::hex(0x5f_6a_6e);
const CASE_DARK: Color = Color::hex(0x4c_55_58);
const PAPER: Color = Color::hex(0xc8_bb_94);

/// The screen's colors, for the title screen and the controls, and where its rows are.
pub const LOOK: MenuLook = MenuLook {
    font: MenuFont::Smooth,
    back: 0x17_18_17,
    row: 0x24_30_2b,
    chosen: 0x46_58_4f,
    edge: 0xb9_cf_c0,
    ink: 0xe8_e0_cc,
    dim: 0xb9_cf_c0,
    warn: 0xe4_aa_5a,
    rows: Some(MenuRows { at: (81.0, 98.0), wide: 320.0, pitch: 42.0, gap: 6.0, foot: 312.0 }),
};

/// The picture on the glass, a square of it, and the margin its words keep.
pub const PICTURE: Rect = Rect::new(71.0, 30.0, 344.0, 304.0);
const SQUARE: f32 = 4.0;
const LEFT: f32 = 83.0;
const RIGHT: f32 = 401.0;
/// Where a note of the menu's is, under the rows.
pub const LINE: Rect = Rect::new(71.0, 314.0, 344.0, 20.0);
/// The three papers beside it, before each is turned a little.
pub const NOTES: [Rect; 3] = [Rect::new(503.0, 35.0, 107.0, 78.0), Rect::new(503.0, 133.0, 107.0, 78.0), Rect::new(503.0, 231.0, 107.0, 78.0)];

/// What the notes say, the first at the top. Until he has his gauge the picture has no night
/// and no hours either.
pub fn notes(world: &World) -> Vec<(&'static str, String)> {
    let man = ("Man", (world.kept.falls + 1).to_string());
    if !counts(world) {
        return vec![man];
    }
    vec![("Night", world.run.night.to_string()), man, ("Hours left", world.run.hours.max(0).to_string())]
}

/// Whether the night has begun for one who has seen its hours before.
fn counts(world: &World) -> bool {
    world.kept.opened && world.run.night > 0
}

/// The hour, as the corner of the picture has it: the night goes from nine to three.
pub fn clock(world: &World) -> Option<String> {
    let hour = (21 + world.tuning.rules.hours - world.run.hours.max(0)) % 24;
    let half = if hour < 12 { "AM" } else { "PM" };
    counts(world).then(|| format!("{} {half}", if hour % 12 == 0 { 12 } else { hour % 12 }))
}

fn rect(d: &mut DrawList, x: f32, y: f32, w: f32, h: f32, color: Color) {
    d.rect(Rect::new(x, y, w, h), color);
}

/// A round thing. The engine's own circle is made of the canvas's pixels, and one would keep
/// the whole menu from being drawn at the window's size.
fn disc(d: &mut DrawList, at: Vec2, radius: f32, color: Color) {
    d.ellipse(at, radius, radius, color);
}

/// Words with their middle at `y`, `x` their left, middle or right by `along`, 0 to 1.
fn write(d: &mut DrawList, at: Vec2, along: f32, size: f32, words: &str, color: Color) {
    let hand = Hand::sized(size);
    hand.print(d, at - vec2(hand.wide(words) * along, size / 2.0), words, color, "menu");
}

/// The largest size up to `size` at which `words` are no wider than `room`.
fn fits(words: &str, size: f32, room: f32) -> f32 {
    size.min(size * room / Hand::sized(size).wide(words).max(1.0))
}

/// The den behind it, dark, with nothing of the frame's own readouts.
fn den(d: &mut DrawList) {
    rect(d, 0.0, 0.0, W, H, Color::hex(0x17_15_13));
    for row in 0..24 {
        for k in 0..23 {
            let own = row * 40 + k;
            let light = (hash(own) * 9.0) as u8;
            let x = k as f32 * 30.0 - if row % 2 == 0 { 15.0 } else { 0.0 };
            rect(d, x + 0.8, row as f32 * 12.5 + 0.8, 28.4, 10.9, Color::rgb(30 + light, 27 + light, 25 + light / 2));
        }
    }
    // The vault over it, and the timber that holds it.
    let shade = Color::hex(0x12_12_0f);
    d.polygon(&[vec2(0.0, 0.0), vec2(150.0, 0.0), vec2(84.0, 18.0), vec2(34.0, 56.0), vec2(0.0, 108.0)], shade);
    d.polygon(&[vec2(W, 0.0), vec2(500.0, 0.0), vec2(566.0, 20.0), vec2(612.0, 62.0), vec2(W, 124.0)], shade);
    d.polygon(&[vec2(500.0, 0.0), vec2(528.0, 0.0), vec2(596.0, 26.0), vec2(631.0, 74.0), vec2(631.0, 300.0), vec2(617.0, 300.0), vec2(613.0, 80.0), vec2(582.0, 36.0)], Color::hex(0x35_20_17));
    // The floor, and the light of the stove on it.
    d.polygon(&[vec2(0.0, 292.0), vec2(W, 292.0), vec2(W, H), vec2(0.0, H)], Color::hex(0x26_1c_14));
    for k in 0..15 {
        let x = k as f32 * 46.0;
        d.stroke(&[vec2(x, 292.0), vec2(x + (x - 320.0) * 0.32, H)], 1.0, Color::hex(0x18_12_0d));
    }
    for k in 0..4 {
        let size = 1.0 - k as f32 * 0.2;
        d.ellipse(vec2(570.0, 330.0), 130.0 * size, 34.0 * size, Color::rgba(190, 92, 44, 26));
    }
    for (k, (x, y)) in [(518.0, 324.0), (536.0, 318.0), (552.0, 324.0), (533.0, 333.0), (572.0, 330.0), (553.0, 337.0)].into_iter().enumerate() {
        let size = 8.0 + hash(k as u32 + 900) * 4.0;
        // No two broken alike.
        let off = |n: usize| 0.72 + hash((k * 8 + n) as u32 + 920) * 0.5;
        let corners = [(-1.0, 0.1), (-0.5, -0.6), (0.4, -0.7), (1.0, -0.1), (0.6, 0.6), (-0.6, 0.6)];
        let lump = |scale: f32, up: f32| {
            let on = |n: usize| vec2(x + corners[n].0 * off(n) * size * scale, y - up + corners[n].1 * off(n) * size * 0.8 * scale);
            [0, 1, 2, 3, 4, 5].map(on)
        };
        d.polygon(&lump(1.0, 0.0), Color::hex(0x0d_0a_08));
        d.polygon(&lump(0.6, 1.6), Color::hex(0x2c_1f_17));
    }
    // Another screen beside it, off, on the same shelf, and the wires up the wall.
    for (x, to) in [(18.0, 44.0), (34.0, 66.0), (300.0, 306.0), (420.0, 402.0)] {
        d.stroke(&[vec2(to, 0.0), vec2(x, 134.0)], 2.0, Color::hex(0x0c_0c_0b));
    }
    d.round_rect(Rect::new(-34.0, 132.0, 84.0, 62.0), 5.0, Color::hex(0x37_3f_41));
    d.round_rect(Rect::new(-30.0, 137.0, 56.0, 52.0), 4.0, Color::hex(0x0d_11_10));
    for k in 0..3 {
        rect(d, 33.0, 146.0 + k as f32 * 12.0, 9.0, 7.0, if k == 0 { Color::hex(0x6a_22_1c) } else { Color::hex(0x5c_54_3e) });
    }
    rect(d, 0.0, 194.0, 60.0, 7.0, Color::hex(0x3a_2b_1f));
    rect(d, 0.0, 201.0, 60.0, 3.0, Color::hex(0x1c_15_10));
    // The lamp.
    for k in 0..4 {
        disc(d, vec2(253.0, 11.0), 46.0 - k as f32 * 10.0, Color::rgba(228, 160, 80, 15));
    }
    d.stroke(&[vec2(253.0, 0.0), vec2(253.0, 6.0)], 2.0, Color::hex(0x0c_0c_0b));
    disc(d, vec2(253.0, 12.0), 10.0, Color::hex(0xa8_70_2c));
}

/// What the camera sees, in the gray and green of a cheap tube.
fn street(d: &mut DrawList) {
    let shades = b"abcdefgh";
    // As a light of 0 to 255 is on this glass.
    let color = |shade: u8| {
        let light = [36.0, 50.0, 58.0, 68.0, 82.0, 100.0, 126.0, 165.0][usize::from(shade - shades[0])];
        Color::rgb((14.0 + light * 0.24) as u8, (22.0 + light * 0.34) as u8, (20.0 + light * 0.31) as u8)
    };
    d.rect(PICTURE, color(b'd'));
    for (row, line) in picture::STREET.iter().enumerate() {
        let line = line.as_bytes();
        let mut from = 0;
        while from < line.len() {
            let same = line[from..].iter().take_while(|&&shade| shade == line[from]).count();
            if line[from] != b'd' {
                rect(d, PICTURE.x + from as f32 * SQUARE, PICTURE.y + row as f32 * SQUARE, same as f32 * SQUARE, SQUARE, color(line[from]));
            }
            from += same;
        }
    }
    lines(d, PICTURE, 70);
    for (y, high) in [(78.0, 3.5), (215.0, 2.0), (300.0, 5.0)] {
        rect(d, PICTURE.x, y, PICTURE.w, high, Color::rgba(200, 220, 205, 34));
    }
}

/// The dark lines of a tube over `on`.
fn lines(d: &mut DrawList, on: Rect, dark: u8) {
    let mut y = on.y;
    while y < on.bottom() {
        rect(d, on.x, y, on.w, 1.0, Color::rgba(0, 0, 0, dark));
        y += 3.0;
    }
}

/// The set it is all in.
fn set(d: &mut DrawList) {
    d.round_rect(Rect::new(60.0, 20.0, 430.0, 338.0), 13.0, Color::rgba(0, 0, 0, 130));
    d.round_rect(Rect::new(55.0, 13.0, 430.0, 338.0), 13.0, CASE_DIM);
    d.round_rect(Rect::new(57.0, 15.0, 426.0, 334.0), 11.0, CASE);
    d.polygon(&[vec2(479.0, 19.0), vec2(483.0, 23.0), vec2(483.0, 341.0), vec2(479.0, 347.0)], CASE_DIM);
    d.round_rect(Rect::new(66.0, 24.0, 355.0, 316.0), 10.0, GLASS);
    for k in 0..3 {
        let y = 45.0 + k as f32 * 37.0;
        d.round_rect(Rect::new(433.0, y, 34.0, 23.0), 4.0, CASE_DARK);
        d.round_rect(Rect::new(435.0, y + 1.0, 29.0, 18.0), 3.0, Color::hex(if k == 0 { 0xc8_3c_30 } else { 0xd8_c4_8c }));
    }
    for k in 0..7 {
        rect(d, 433.0, 178.0 + k as f32 * 9.0, 34.0, 3.5, CASE_DIM);
    }
    let knob = vec2(449.0, 278.5);
    disc(d, knob + vec2(1.0, 1.5), 17.0, CASE_DARK);
    disc(d, knob, 14.0, Color::hex(0xa9_b4_b6));
    d.stroke(&[knob, knob + vec2(8.0, -9.5)], 3.0, CASE_DARK);
}

/// A paper taped up beside the set, a little askew.
fn paper(d: &mut DrawList, on: Rect, turn: f32, name: &str, value: &str) {
    let about = on.center();
    let way = Vec2::from_angle(turn);
    let turned = |x: f32, y: f32, w: f32, h: f32| {
        [(x, y), (x + w, y), (x + w, y + h), (x, y + h)].map(|(x, y)| {
            let from = vec2(x, y) - about;
            about + way * from.x + way.perpendicular() * from.y
        })
    };
    d.polygon(&turned(on.x + 3.0, on.y + 4.0, on.w, on.h), Color::rgba(0, 0, 0, 120));
    d.polygon(&turned(on.x, on.y, on.w, on.h), PAPER).tag("note", 0);
    d.polygon(&turned(on.x + 37.0, on.y - 7.0, 33.0, 15.0), Color::rgba(240, 230, 190, 170));
    write(d, vec2(about.x, on.y + 19.0), 0.5, 15.0, name, Color::hex(0x3b_32_27));
    write(d, vec2(about.x, on.y + 50.0), 0.5, fits(value, 42.0, on.w - 16.0), value, Color::hex(0x3f_1e_19));
}

pub fn draw(world: &World, menu: &MenuView, d: &mut DrawList) {
    den(d);
    set(d);
    street(d);

    write(d, vec2(LEFT, 46.5), 0.0, 19.0, "CAMERA 3", PALE);
    if let Some(clock) = clock(world) {
        write(d, vec2(RIGHT, 46.5), 1.0, 19.0, &clock, PALE);
    }
    let title = menu.title.to_uppercase();
    let size = fits(&title, 33.0, RIGHT - LEFT);
    write(d, vec2(LEFT, 73.5), 0.0, size, &title, INK);
    let after = LEFT + Hand::sized(size).wide(&title) + 20.0;
    if after + 20.0 < RIGHT {
        rect(d, after, 63.0, 7.5, 21.0, RED);
        rect(d, after + 13.0, 63.0, 7.5, 21.0, RED);
    }

    // The rows are all one size: what the longest has room for.
    let value = |row: &MenuRow| row.value.as_ref().map_or(String::new(), |value| format!("< {value} >"));
    let size = menu.rows.iter().fold(25.0_f32, |size, row| {
        let [_, _, wide, high] = row.at;
        let both = format!("{}{}{}", row.words, if row.value.is_some() { "  " } else { "" }, value(row));
        fits(&both, size.min(high * 0.95), wide - 20.0)
    });
    for row in &menu.rows {
        let [x, y, wide, high] = row.at;
        let ink = if row.chosen { GLASS } else { INK };
        if row.chosen {
            let on = Rect::new(x, y, wide, high);
            d.rect(on, PALE).tag("chosen", 0);
            lines(d, on, 34);
        }
        let middle = y + high / 2.0;
        write(d, vec2(x + 10.0, middle), 0.0, size, &row.words, ink);
        write(d, vec2(x + wide - 10.0, middle), 1.0, size, &value(row), ink);
    }
    if let Some((note, warns)) = &menu.note {
        d.rect(LINE, Color::rgba(12, 16, 14, 215));
        let color = if *warns { AMBER } else { PALE };
        write(d, vec2(LEFT + 8.0, LINE.center().y), 0.0, fits(note, 15.0, RIGHT - LEFT - 16.0), note, color);
    }

    for ((on, turn), (name, value)) in NOTES.into_iter().zip([0.035, -0.044, 0.026]).zip(notes(world)) {
        paper(d, on, turn, name, &value);
    }
}
