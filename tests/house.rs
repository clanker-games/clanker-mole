//! Number 9: whoever goes about in it by the buttons gets everywhere, falls through nothing and is
//! held up by nothing, the eye stays out of the walls, and the fight in the cellar can be won.

use engine::prelude::*;
use mole::fight::foe::Does;
use mole::fight::{AGAIN, Phase, SWIPE};
use mole::house::ground::{self, Room};
use mole::house::{DOWNSTAIRS, House, POST, Tuning, UPSTAIRS, ladder, plan};

use crate::fighter::{Kind, Player};
use crate::walker::{Todo, Walker, route};

fn alone(seed: u64) -> House {
    let mut house = House::new(seed, Tuning::default());
    // The man in the cellar sees nobody.
    house.fight.inside.wakes = 0.0;
    house
}

/// A step, with what has to hold after each.
fn step(house: &mut House, input: &Input) -> Vec<mole::house::Event> {
    let mut events = Vec::new();
    house.step(input, &mut events);
    house.check_invariants().unwrap_or_else(|why| panic!("{why}, in {:?}", house.room));
    events
}

fn walks(mut house: House, all: Vec<Todo>, runs: bool) -> (House, f32) {
    let mut walker = Walker::new(all, runs);
    let mut time = 0.0;
    while !walker.done() {
        let input = walker.input(&house);
        let was = house.eye.seen.from;
        step(&mut house, &input);
        time += DT;
        // A corner that comes between them is a jump of the eye, and the smaller the better.
        let far = (house.eye.seen.from - was).length();
assert!(far < 0.8, "the eye jumps {far} meters in {:?}, to {:?}", house.room, house.eye.seen.from);
        assert!(walker.stuck < 2.5, "he is held up at {:?}, {} in {:?} on his way to {:?}", house.fight.him.man.at, house.fight.him.on, house.room, walker.all[walker.at]);
    }
    (house, time)
}

#[test]
fn he_gets_from_eddas_room_to_the_street_and_back_without_a_cut() {
    for runs in [false, true] {
        let (house, down) = walks(alone(1), route("down"), runs);
        assert_eq!(house.room, Room::Street);
        let (house, up) = walks(house, route("up"), runs);
        assert_eq!(house.room, Room::Edda);
        let (house, round) = walks(house, route("round"), runs);
        assert_eq!(house.room, Room::Edda);
        assert!(down < 32.0 && up < 32.0 && round < 62.0, "{down} {up} {round}");
    }
}

#[test]
fn every_room_is_passed_on_the_way() {
    let mut house = alone(1);
    let mut walker = Walker::new(route("round"), false);
    let mut seen = Vec::new();
    while !walker.done() {
        let input = walker.input(&house);
        step(&mut house, &input);
        if seen.last() != Some(&house.room) {
            seen.push(house.room);
        }
    }
    for room in [Room::Edda, Room::Top, Room::Stairs, Room::Landing, Room::Hall, Room::Door, Room::Street, Room::Den, Room::Hole, Room::Cellar, Room::Down] {
        assert!(seen.contains(&room), "{room:?} is never passed: {seen:?}");
    }
}

/// Somebody who leans on the buttons and swings the mouse about: nowhere does he fall through,
/// or get into a place he can't walk out of.
fn about(seed: u64, from: (Vec3, f32)) {
    let mut house = alone(seed);
    house.puts(from.0, from.1);
    let mut rng = Rng::new(seed * 977 + 5);
    let mut input = Input::NONE;
    for frame in 0..60 * 40 {
        if frame % 24 == 0 {
            input = Input::NONE;
            (input.up, input.down) = (rng.chance(0.75), rng.chance(0.1));
            (input.left, input.right) = (rng.chance(0.25), rng.chance(0.25));
            for (act, often) in [(mole::fight::HURRY, 0.5), (mole::fight::DODGE, 0.12), (mole::fight::UNDER, 0.06), (mole::house::USE, 0.3), (SWIPE, 0.1)] {
                if rng.chance(often) {
                    input = input.holding(act);
                }
            }
            input.look = ((rng.f32() * 60.0 - 30.0) as i16, (rng.f32() * 8.0 - 4.0) as i16);
        }
        step(&mut house, &input);
    }
    for _ in 0..240 {
        step(&mut house, &Input::NONE);
    }
    let him = &house.fight.him;
    let (at, on) = (him.man.at, him.on);
    let den = vec3(-7.6, 0.6, -4.2);
    assert!(ground::leads(at, on, den.ground(), den.z, |_, _| false).is_some(), "there is no way out from {at:?}, {on}");
    walks(house, vec![Todo::To(den)], true);
}

#[test]
fn nobody_falls_through_or_is_caught_upstairs() {
    for seed in 0..6 {
        about(seed, UPSTAIRS);
    }
}

#[test]
fn nobody_falls_through_or_is_caught_on_the_stairs() {
    for seed in 10..16 {
        about(seed, (vec3(-11.0, 7.0, 0.15), 3.0));
    }
}

#[test]
fn nobody_falls_through_or_is_caught_below() {
    for seed in 20..26 {
        about(seed, if seed % 2 == 0 { DOWNSTAIRS } else { (vec3(-7.6, 0.6, -4.2), 0.0) });
    }
}

/// In every place he can stand in, whichever way he looks.
#[test]
fn the_eye_is_never_in_a_wall() {
    let (mut near, mut all) = (0, 0);
    for one in plan::FLOORS {
        for (share, across) in [(0.05, 0.05), (0.5, 0.5), (0.95, 0.05), (0.05, 0.95), (0.95, 0.95)] {
            let at = vec2(one.west + (one.east - one.west) * across, one.north + (one.south - one.north) * share);
            let z = one.at_north + (one.at_south - one.at_north) * share;
            if !ground::open(at, z) {
                continue;
            }
            for turn in 0..8 {
                let mut house = alone(1);
                house.puts(at.at_height(z), turn as f32 * std::f32::consts::FRAC_PI_4);
                for look in [0, 3, -3] {
                    for _ in 0..30 {
                        step(&mut house, &Input { look: (0, look * 4), ..Input::NONE });
                    }
                    all += 1;
                    near += usize::from(house.eye.near(&house.fight) < 0.62);
                }
            }
        }
    }
    // So near that he is left out of the picture.
    assert!(near * 20 < all, "{near} of {all} times he can't be seen");
}

struct Tried {
    won: bool,
    time: f32,
    slammed: u32,
}

/// One of the fight's players made of code comes down the stairs to the man in the cellar.
fn fights(kind: Kind, seed: u64) -> Tried {
    let mut house = House::new(seed, Tuning::default());
    house.begins(DOWNSTAIRS);
    let mut walker = Walker::new(vec![Todo::To(vec3(-9.0, 9.0, -3.4))], false);
    let mut player = Player::new(kind, seed);
    let mut time = 0.0;
    while time < 150.0 {
        let input = if house.fights() { player.input(&house.fight) } else { walker.input(&house) };
        step(&mut house, &input);
        time += DT;
        for foe in &house.fight.foes {
            assert!((-4.3..3.7).contains(&foe.on), "he is at the height {}", foe.on);
            let hips = foe.person.limp.as_ref().map(|limp| limp.middle() * (1.0 / mole::place::M));
            if let Some(at) = hips {
                assert!(at.z > foe.on - 0.25 && at.z < foe.on + 2.9, "thrown, he is at {at:?}, over a floor at {}", foe.on);
                let free = |x: f32, y: f32| ground::air(at + vec3(x, y, 0.0)) || ground::air(at + vec3(x, y, 0.3));
                assert!(free(0.0, 0.0) || free(0.2, 0.0) || free(-0.2, 0.0) || free(0.0, 0.2) || free(0.0, -0.2), "thrown, he is in a wall at {at:?}");
            }
        }
        match house.fight.phase {
            Phase::Fights => {}
            Phase::Won { since } | Phase::Lost { since } if since < 3.0 => {}
            phase => return Tried { won: matches!(phase, Phase::Won { .. }), time, slammed: house.fight.score.broke },
        }
    }
    panic!("nobody has won after {time} seconds, he at {:?} and the other at {:?} {:?}", house.fight.him.man.at, house.fight.foes[0].at, house.fight.foes[0].does);
}

#[test]
fn who_watches_wins_in_the_cellar_and_who_mashes_does_not() {
    let all: Vec<Tried> = (0..24).map(|seed| fights(Kind::Watches, seed)).collect();
    let won = all.iter().filter(|tried| tried.won).count();
    let time = all.iter().map(|tried| tried.time).sum::<f32>() / all.len() as f32;
    assert!(won >= 20, "{won} of {}", all.len());
    assert!((10.0..50.0).contains(&time), "{time} seconds");
    assert!(all.iter().map(|tried| tried.slammed).sum::<u32>() > 12, "nobody is thrown into anything");
    let mashed = (0..8).filter(|&seed| fights(Kind::Mashes, seed).won).count();
    assert!(mashed <= 2, "{mashed} of 8 who mash");
}

#[test]
fn he_stands_at_his_post_until_he_sees_him_and_then_follows_him_upstairs() {
    let mut house = House::new(4, Tuning::default());
    for _ in 0..600 {
        step(&mut house, &Input::NONE);
    }
    assert!(house.fight.inside.calm, "he wakes with nobody in the cellar");
    assert!(house.fight.foes[0].at.distance(POST.0.ground()) < 0.1);
    let (mut house, _) = walks(house, vec![Todo::To(DOWNSTAIRS.0), Todo::To(vec3(-12.4, 9.2, -3.4))], true);
    for _ in 0..20 {
        step(&mut house, &Input::NONE);
    }
    assert!(!house.fight.inside.calm, "he sees nobody");
    // Up to Edda's room: whoever does not fall for the pipe has him in it a little later.
    house.fight.him.bars[1] = 0.0;
    let mut walker = Walker::new(vec![Todo::To(vec3(-8.6, 6.6, 3.6))], true);
    let mut came = false;
    for _ in 0..60 * 40 {
        let input = walker.input(&house);
        step(&mut house, &input);
        house.fight.him.bars[1] = 0.0;
        let foe = &house.fight.foes[0];
        came |= house.room == Room::Edda && foe.on > 3.4 && foe.at.distance(house.fight.him.man.at) < 4.0;
        if came {
            break;
        }
    }
    assert!(came, "he is at {:?}, {} while the other is at {:?}", house.fight.foes[0].at, house.fight.foes[0].on, house.fight.him.man.at);
}

#[test]
fn who_goes_down_gets_up_at_the_foot_of_the_stairs_and_r_begins_upstairs() {
    let mut house = House::new(2, Tuning::default());
    house.begins(DOWNSTAIRS);
    house.fight.him.bars[1] = 23.9;
    let mut walker = Walker::new(vec![Todo::To(vec3(-9.0, 9.0, -3.4))], false);
    for _ in 0..60 * 60 {
        let input = if walker.done() { Input::NONE } else { walker.input(&house) };
        step(&mut house, &input);
        if matches!(house.fight.phase, Phase::Lost { since } if since > 1.0) {
            break;
        }
    }
    assert!(matches!(house.fight.phase, Phase::Lost { .. }), "nobody hits him");
    step(&mut house, &Input::NONE.holding(SWIPE));
    assert_eq!(house.fight.phase, Phase::Fights);
    assert!(house.fight.inside.calm && house.fight.him.man.at.distance(DOWNSTAIRS.0.ground()) < 0.2);
    step(&mut house, &Input::NONE);
    step(&mut house, &Input::NONE.holding(AGAIN));
    assert_eq!(house.room, Room::Edda);
}

#[test]
fn nobody_digs_through_the_boards() {
    let mut house = alone(3);
    step(&mut house, &Input::NONE.holding(mole::fight::UNDER));
    assert_eq!(house.fight.him.act, mole::fight::him::Act::Free);
    house.puts(DOWNSTAIRS.0, DOWNSTAIRS.1);
    step(&mut house, &Input::NONE);
    step(&mut house, &Input::NONE.holding(mole::fight::UNDER));
    assert_eq!(house.fight.him.act, mole::fight::him::Act::Sinks);
}

#[test]
fn the_plan_and_the_places_named_in_it_agree() {
    let cellar = plan::FLOORS.iter().find(|one| one.room == Room::Cellar).expect("a cellar");
    assert_eq!(cellar.at_south, ground::CELLAR);
    for (at, _) in [UPSTAIRS, DOWNSTAIRS, POST] {
        assert!(ground::open(at.ground(), at.z), "nobody can stand at {at:?}");
    }
    assert!(ground::open(ladder::FOOT, plan::DEN_AT[2]) && ground::open(ladder::TOP, ground::PAVED));
    assert_eq!(ladder::near(ladder::FOOT, plan::DEN_AT[2]), Some(false));
    assert_eq!(ladder::near(ladder::TOP, ground::PAVED), Some(true));
    for thing in mole::fight::things::in_cellar() {
        assert!(ground::open(thing.at, thing.on), "a crate stands in something at {:?}", thing.at);
    }
}

#[test]
fn the_same_buttons_come_to_the_same_end() {
    let plays = || {
        let mut house = House::new(9, Tuning::default());
        house.begins(DOWNSTAIRS);
        let mut walker = Walker::new(vec![Todo::To(vec3(-9.0, 9.0, -3.4))], true);
        for _ in 0..900 {
            let input = walker.input(&house);
            step(&mut house, &input);
        }
        house
    };
    assert!(plays() == plays());
    let house = plays();
    assert!(house.fight.foes[0].does != Does::Out);
}

/// At every half second of the way through it all, the picture can be drawn, with no more lamps
/// than the engine lights at a time.
#[test]
fn every_picture_of_the_way_can_be_drawn() {
    let mut house = alone(1);
    let mut walker = Walker::new(route("round"), true);
    let mut frame = 0;
    while !walker.done() {
        let input = walker.input(&house);
        step(&mut house, &input);
        frame += 1;
        if frame % 30 == 0 {
            let mut d = DrawList::new();
            house.draw(&mut d);
            let text = format!("{:?}", house.lit);
            engine::parts::split(&d).unwrap_or_else(|why| panic!("{why} in {:?}, {text}", house.room));
        }
    }
}
