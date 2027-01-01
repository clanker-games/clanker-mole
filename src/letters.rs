//! What the game is written in: Courier Prime, a typewriter's letters, each an outline that
//! is filled, so they are sharp at whatever size the window has over a world that is not.
//!
//! `scripts/letters.py` makes the outlines. A [`Hand`] is the face at a size: [`SAID`] for
//! nearly everything, [`SMALL`], [`TITLE`] and [`HUGE`]. Measure a line with [`Hand::wide`]
//! and break it with [`Hand::wrap`].
//!
//! A button in a line, `{use}`, is drawn on a key. Its name is the player's own, which
//! only the engine knows as it draws: it is given the letters to write it in, [`ON_KEYS`].

use engine::buttons::{Align, LOOK, Letters, Look};
use engine::prelude::*;

use crate::World;
use crate::fight::Fight;

mod courier;

pub struct Face {
    /// The letters as the engine has them, the height of the line a capital's.
    ink: engine::Face,
    /// Each a little fatter.
    shades: &'static [&'static [(i16, i16)]],
}

impl Face {
    fn place(letter: u8) -> usize {
        usize::from(if (b' '..=b'~').contains(&letter) { letter } else { b'?' }) - 32
    }

    /// From one letter to the next, in units.
    fn step(&self, letter: u8) -> i32 {
        self.ink.letters[Face::place(letter)].wide
    }
}

/// A face at a size, for a use.
pub struct Hand {
    face: &'static Face,
    size: f32,
    /// From the top of its line to the middle of a capital.
    middle: f32,
    /// From a line to the next of the same words.
    pub pitch: f32,
}

const fn hand(face: &'static Face, size: f32, middle: f32, pitch: f32) -> Hand {
    Hand { face, size, middle, pitch }
}

pub const SAID: Hand = hand(&courier::FACE, 11.0, 3.5, 12.0);
/// Words on black.
pub const CARD: Hand = hand(&courier::FACE, 14.0, 4.5, 17.0);
/// What is only good to know.
pub const SMALL: Hand = hand(&courier::FACE, 9.0, 3.0, 10.0);
/// A headline.
pub const TITLE: Hand = hand(&courier::FACE, 18.0, 6.0, 19.0);
pub const HUGE: Hand = hand(&courier::FACE, 30.0, 10.0, 30.0);

/// How the buttons in a line look: the key, and the name on it.
#[derive(Clone, Copy)]
pub struct Keys {
    pub cap: Color,
    pub letter: Color,
}

pub const KEYS: Keys = Keys { cap: Color::hex(0xd8_a0_48), letter: Color::hex(0x1c_16_10) };
/// In what is only good to know.
pub const DIM_KEYS: Keys = Keys { cap: Color::hex(0x4a_44_38), letter: Color::hex(0xf0_e8_d8) };

/// What the names of the buttons are written in.
pub const ON_KEYS: Letters = Letters { face: &courier::FACE.ink, size: 10.0 };
const NAME: Look = Look { align: Align::Middle, letters: Some(ON_KEYS), ..LOOK };
/// Dark round a letter over the scene, to be read on snow and under a lamp alike.
const SHADE: Color = Color::rgba(8, 10, 16, 175);

/// The tag's number of a letter: the letter itself, whether it begins a line and whether
/// a space is before it, for [`read`].
const BEGINS: u32 = 1 << 8;
const SPACED: u32 = 1 << 9;

/// `text` in pieces: its buttons, each alone, and the words between them.
fn pieces(text: &str) -> impl Iterator<Item = (&str, bool)> {
    let mut rest = text;
    std::iter::from_fn(move || {
        let mark = |at: usize| rest[at..].find('}').map(|end| at + end + 1);
        let (piece, button) = match rest.find('{').and_then(|at| Some((at, mark(at)?))) {
            _ if rest.is_empty() => return None,
            Some((0, end)) => (&rest[..end], true),
            Some((at, _)) => (&rest[..at], false),
            None => (rest, false),
        };
        rest = &rest[piece.len()..];
        Some((piece, button))
    })
}

impl Hand {
    /// The face at another size, its capitals in the middle of a line as high as `size`.
    pub const fn sized(size: f32) -> Hand {
        hand(&courier::FACE, size, size / 2.0, size)
    }

    fn words(&self, words: &str) -> f32 {
        let bytes = words.as_bytes();
        let units: i32 = bytes.iter().map(|&letter| self.face.step(letter)).sum();
        units as f32 * self.size / self.face.ink.em as f32
    }

    /// How wide `text` is on one line, its buttons on their keys.
    pub fn wide(&self, text: impl AsRef<str>) -> f32 {
        pieces(text.as_ref()).map(|(piece, button)| if button { key_wide(piece) } else { self.words(piece) }).sum()
    }

    /// `text` in lines no wider than `room`.
    pub fn wrap(&self, text: &str, room: f32) -> Vec<String> {
        let mut lines = vec![String::new()];
        for word in text.split_whitespace() {
            let last = lines.last_mut().expect("there is always a line");
            let longer = if last.is_empty() { word.to_string() } else { format!("{last} {word}") };
            if last.is_empty() || self.wide(&longer) <= room {
                *last = longer;
            } else {
                lines.push(word.to_string());
            }
        }
        lines
    }

    /// `text` from `at`, the top left of its line. A line is 7 high, more for a title:
    /// that is where its capitals are, and a tail goes under it.
    pub fn print(&self, d: &mut DrawList, at: Vec2, text: impl AsRef<str>, color: Color, tag: &'static str) {
        self.draw(d, at, text.as_ref(), color, KEYS, tag);
    }

    /// `text` with a shade behind it, to read over anything.
    pub fn say(&self, d: &mut DrawList, at: Vec2, text: impl AsRef<str>, color: Color, tag: &'static str) {
        let text = text.as_ref();
        let mut x = at.x;
        for (piece, button) in pieces(text) {
            if !button {
                self.each(vec2(x, at.y), piece, |letter, _| {
                    if let Some((_, shade)) = letter {
                        d.polygon(&shade, SHADE).tag("shade", 0);
                    }
                });
            }
            x += if button { key_wide(piece) } else { self.words(piece) };
        }
        self.draw(d, at, text, color, KEYS, tag);
    }

    /// `print` with keys of other colors.
    pub fn draw(&self, d: &mut DrawList, at: Vec2, text: &str, color: Color, keys: Keys, tag: &'static str) {
        let (mut x, mut number) = (at.x, BEGINS);
        for (piece, button) in pieces(text) {
            if button {
                self.key(d, vec2(x, at.y), piece, keys, (tag, number));
                (x, number) = (x + key_wide(piece), 0);
                continue;
            }
            self.each(vec2(x, at.y), piece, |letter, byte| match letter {
                Some((ink, _)) => {
                    d.polygon(&ink, color).tag(tag, number | byte);
                    number = 0;
                }
                None => number |= SPACED,
            });
            x += self.words(piece);
        }
    }

    /// The button `mark` on its key, `at` the left of it.
    fn key(&self, d: &mut DrawList, at: Vec2, mark: &str, keys: Keys, tag: (&'static str, u32)) {
        // Its middle is a capital's.
        let (x, top) = (at.x.round(), at.y + self.middle - 3.5);
        let wide = key_wide(mark);
        if ["{swipe}", "{block}"].contains(&mark) {
            // A small mouse with that side lit says more than `LMB` does.
            d.round_rect(Rect::new(x, top - 3.0, wide, 13.0), 2.0, Color::hex(0x3c_38_34)).tag("cap", 0);
            d.button(vec2(x + (wide / 2.0).floor(), top), mark, &NAME).tag(tag.0, tag.1);
        } else {
            d.round_rect(Rect::new(x, top - 2.5, wide, 12.0), 2.0, keys.cap).tag("cap", 0);
            let name = Look { color: keys.letter, edge: Color::rgba(0, 0, 0, 0), ..NAME };
            d.button(vec2(x + wide / 2.0, top), mark, &name).tag(tag.0, tag.1);
        }
    }

    /// Goes through the letters of `words`, which have no button: the outline of each and
    /// of its shade, None for a space, and what it is.
    fn each(&self, at: Vec2, words: &str, mut then: impl FnMut(Option<(Vec<Vec2>, Vec<Vec2>)>, u32)) {
        let ink = &self.face.ink;
        let k = self.size / ink.em as f32;
        let foot = at.y + self.middle + ink.up as f32 * k / 2.0;
        let mut x = at.x;
        for &byte in words.as_bytes() {
            let own = Face::place(byte);
            let point = |px: f32, py: f32| vec2(x + px * k, foot + py * k);
            let outline: Vec<Vec2> = ink.letters[own].outline.iter().map(|&(px, py)| point(px as f32, py as f32)).collect();
            let shade = self.face.shades[own].iter().map(|&(px, py)| point(f32::from(px), f32::from(py))).collect();
            then((!outline.is_empty()).then_some((outline, shade)), u32::from(byte));
            x += self.face.step(byte) as f32 * k;
        }
    }
}

/// Before the name on a key, and after it.
const PAD: f32 = 3.0;

/// How wide the key of a button is: the same on a keyboard as on a gamepad, so what
/// follows it stands well. One letter's is no narrower than it is high.
fn key_wide(mark: &str) -> f32 {
    // The fight test has actions of its own, and the same names for those they share.
    let actions = if World::ACTIONS.iter().any(|action| mark.trim_matches(['{', '}']) == action.name) { World::ACTIONS } else { Fight::ACTIONS };
    let name = |device| ON_KEYS.face.width(buttons::Names::begin(actions, device).named(mark).trim(), ON_KEYS.size);
    Device::ALL.into_iter().map(name).fold(12.0 - PAD * 2.0, f32::max).ceil() + PAD * 2.0
}

/// A line that is written on a picture, and where its letters are.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub text: String,
    pub on: Rect,
}

/// The lines written on a picture under `tag`, as they were given, since letters are only
/// outlines there: for a test to read. Two spaces in a line are one.
pub fn read(d: &DrawList, tag: &'static str) -> Vec<Line> {
    let mut lines: Vec<Line> = Vec::new();
    for command in d.tagged(tag) {
        let id = command.tag.as_ref().map_or(0, |tag| tag.id);
        let (text, on) = match &command.op {
            Op::Polygon { points, .. } if id & 0xff > 32 => {
                let (low, high) = points.iter().fold((points[0], points[0]), |(low, high), at| (vec2(low.x.min(at.x), low.y.min(at.y)), vec2(high.x.max(at.x), high.y.max(at.y))));
                (char::from((id & 0xff) as u8).to_string(), Rect::new(low.x, low.y, high.x - low.x, high.y - low.y))
            }
            Op::Button { pos, text, .. } => {
                let wide = key_wide(text);
                (text.clone(), Rect::new(pos.x - wide / 2.0, pos.y - 2.5, wide, 12.0))
            }
            _ => continue,
        };
        match lines.last_mut() {
            Some(line) if id & BEGINS == 0 => {
                if id & SPACED != 0 {
                    line.text.push(' ');
                }
                line.text.push_str(&text);
                let (x, y) = (line.on.x.min(on.x), line.on.y.min(on.y));
                line.on = Rect::new(x, y, line.on.right().max(on.right()) - x, line.on.bottom().max(on.bottom()) - y);
            }
            _ => lines.push(Line { text, on }),
        }
    }
    lines
}

/// The bar of buttons at the foot of the picture, `band`: none for no hints.
pub fn foot(d: &mut DrawList, band: Rect, hints: &[Hint]) {
    if hints.is_empty() {
        return;
    }
    d.rect(band, Color::hex(0x1a_1c_2c)).tag("hud", 0);
    let mut x = band.x + 6.0;
    // A little over its middle, for the tails.
    let y = band.y + (band.h - 7.0) / 2.0 - 0.5;
    for hint in hints {
        if let Some(key) = hint.key {
            // `hold {start}`: the word before a key is no key.
            x += match key {
                "^v" | "<>" => {
                    arrows(d, vec2(x, y - 2.5), key == "^v");
                    17.0
                }
                key => {
                    SAID.print(d, vec2(x, y), key, INK, "hud");
                    SAID.wide(key)
                }
            } + 4.0;
        }
        SAID.print(d, vec2(x, y), &hint.text, INK, "hud");
        x += SAID.wide(&hint.text) + 14.0;
    }
}

const INK: Color = Color::hex(0xf2_ef_e0);

/// A key with two arrows on it, up and down or left and right.
fn arrows(d: &mut DrawList, at: Vec2, up: bool) {
    d.round_rect(Rect::new(at.x, at.y, 17.0, 12.0), 2.0, KEYS.cap).tag("cap", 0);
    let middle = at + vec2(8.5, 6.0);
    for side in [-1.0, 1.0] {
        let (tip, aside) = if up { (vec2(3.5 * side, 3.0 * side), vec2(2.5, 0.0)) } else { (vec2(6.0 * side, 0.0), vec2(0.0, 3.0)) };
        let back = if up { vec2(3.5 * side, -2.0 * side) } else { vec2(1.5 * side, 0.0) };
        d.triangle(middle + tip, middle + back + aside, middle + back - aside, KEYS.letter).tag("cap", 0);
    }
}
