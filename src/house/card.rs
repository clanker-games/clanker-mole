//! What is written over the house: the name of a room as he comes into it, what the ladder's
//! button does, and, while he fights, what the fight test writes.

use engine::prelude::*;

use super::ground::Room;
use super::{House, ladder};
use crate::CANVAS_SIZE;
use crate::fight::card::{self, AMBER, BACK, WORSE, faded, middle};
use crate::fight::him::{Act, FATIGUE, WOUNDS};
use crate::fight::{Fight, Phase};
use crate::hud::INK;
use crate::letters::{HUGE, SAID, TITLE};

const W: f32 = CANVAS_SIZE.0 as f32;
const H: f32 = CANVAS_SIZE.1 as f32;

/// What a room is called, for those that are places of their own.
pub fn name(room: Room) -> Option<&'static str> {
    match room {
        Room::Street => Some("Gate Street"),
        Room::Hall => Some("Number 9"),
        Room::Edda => Some("Edda's room"),
        Room::Cellar => Some("The coal cellar"),
        Room::Den => Some("Your den"),
        _ => None,
    }
}

pub fn draw(d: &mut DrawList, house: &House) {
    let fight = &house.fight;
    let fights = house.fights();
    if let Some(bench) = fight.bench {
        return card::card(d, fight, bench.row);
    }
    let full = fight.tuning.bars.full;
    if fights {
        card::health(d, fight);
        card::stars(d, fight);
        card::warnings(d, fight);
    }
    // Hurt or tired, he sees how much so.
    if fights || fight.him.bars[WOUNDS] > fight.set.wounds + 0.5 || fight.him.bars[FATIGUE] > full * 0.6 {
        card::bars(d, fight);
    }
    if fights || fight.him.breath < fight.him.most(&fight.tuning) - 1.0 {
        card::breath(d, fight);
    }
    if fights && !matches!(fight.phase, Phase::Lost { .. }) {
        card::hints(d, fight);
    }
    if let Some((words, left)) = &fight.tells
        && !matches!(fight.phase, Phase::Lost { .. })
    {
        for (k, line) in SAID.wrap(words, 300.0).iter().enumerate() {
            middle(d, &SAID, 66.0 + k as f32 * 13.0, line, faded(INK, left * 2.0));
        }
    }
    if !fights || house.since < 1.6 {
        names(d, house);
    }
    uses(d, fight);
    match fight.phase {
        Phase::Lost { since } => ends(d, since - 0.4),
        Phase::Won { since } if since < 4.5 => middle(d, &HUGE, 80.0, "HE'S DOWN", faded(AMBER, ((since - 0.5) * 3.0).min(4.5 - since))),
        _ => {}
    }
}

fn names(d: &mut DrawList, house: &House) {
    let since = house.since;
    if since > 3.2 {
        return;
    }
    let share = ((since - 0.15) * 2.5).min((3.2 - since) * 1.5).clamp(0.0, 1.0);
    let name = if house.named.is_empty() { name(house.room).unwrap_or("") } else { &house.named };
    TITLE.say(d, vec2(18.0, H - 34.0), name, faded(INK, share), "hud");
}

/// What the button for the ladder does here.
fn uses(d: &mut DrawList, fight: &Fight) {
    if fight.him.act != Act::Free {
        return;
    }
    let Some(down) = ladder::near(fight.him.man.at, fight.him.on) else { return };
    let line = if down { "{use}  down into your den" } else { "{use}  up to the street" };
    let wide = SAID.wide(line);
    d.round_rect(Rect::new((W - wide) / 2.0 - 8.0, H - 66.0, wide + 16.0, 19.0), 3.0, BACK);
    SAID.print(d, vec2((W - wide) / 2.0, H - 61.0), line, INK, "hud");
}

fn ends(d: &mut DrawList, since: f32) {
    if since <= 0.0 {
        return;
    }
    let share = (since * 3.0).min(1.0);
    d.rect(Rect::new(0.0, 72.0, W, 78.0), faded(BACK, share));
    middle(d, &HUGE, 80.0, "DOWN", faded(WORSE, share));
    middle(d, &SAID, 124.0, "{swipe} the cellar again    {again} from Edda's room", faded(INK, share));
}
