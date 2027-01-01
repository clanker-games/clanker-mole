//! The game as the engine sees it: its files, its screens and its saves.

use std::collections::BTreeSet;
use std::path::Path;

use engine::assets::check_folder;
use engine::parts::check_gpu;
use engine::prelude::*;
use mole::letters::{Line, read};
use mole::man::{Doing, LIPS, Man};
use mole::night::{Card, Scene};
use mole::place::{M, Place};
use mole::rules::{Bar, Vice};
use mole::{Bars, Costs, Event, Tuning, World};

use crate::player::{KINDS, Player};

#[test]
fn the_assets_folder_is_the_asset_list_and_it_loads() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    if let Err(problems) = check_folder(&folder, World::ASSETS) {
        panic!("assets:\n{problems}");
    }
}

/// What is on the screen, near enough to look at one of each: the scene, the case or the
/// card, and the button he is at.
fn screen(world: &World) -> String {
    let scene = match world.scene {
        Scene::Case => format!("{:?} {} {}", world.scene, world.run.cases, world.pick),
        Scene::After { .. } => format!("After {} {:?}", world.after_case, world.last),
        Scene::Free => format!("Free {:?} {:?} {:?}", world.man.place, world.spot(), world.goal().is_some()),
        Scene::Watch => format!("Watch {} {:?}", world.on_tube(), world.run.due().map(|later| (&later.case, &later.id, later.seen))),
        scene => format!("{scene:?} {}", world.pick),
    };
    format!("{scene} {}", (world.since > 1.2) as u8)
}

/// What is wrong with the lines on a picture: one goes off it, or lies on another.
pub fn faults(lines: &[Line]) -> Option<String> {
    let (w, h) = (World::CANVAS_SIZE.0 as f32, World::CANVAS_SIZE.1 as f32);
    for (k, line) in lines.iter().enumerate() {
        let on = line.on;
        if on.x < 0.0 || on.y < 0.0 || on.right() > w || on.bottom() > h {
            return Some(format!("\"{}\" goes off the picture: {on:?}", line.text));
        }
        for other in &lines[..k] {
            let a = other.on;
            let (x, y) = (on.right().min(a.right()) - on.x.max(a.x), on.bottom().min(a.bottom()) - on.y.max(a.y));
            if x > 0.5 && y > 0.5 {
                return Some(format!("\"{}\" lies on \"{}\"", line.text, other.text));
            }
        }
    }
    None
}

#[test]
fn every_screen_is_drawn_on_the_gpu_and_can_be_read() {
    let all: Vec<_> = (KINDS.into_iter())
        .map(|kind| {
            std::thread::spawn(move || {
                let seed = 2 + kind as u64;
                // Each way the bars and the costs can show is read by one of them.
                let costs = [Costs::Plain, Costs::Blurred, Costs::Hidden][kind as usize % 3];
                let bars = [Bars::Always, Bars::Home][kind as usize % 2];
                let mut world = World::new(seed, Tuning { bars, costs, ..Tuning::default() });
                let mut player = Player::new(kind, seed);
                player.reads = 1.5;
                let (mut seen, mut faulty) = (BTreeSet::new(), BTreeSet::new());
                let mut events = Vec::new();
                while world.kept.falls < 1 || !matches!(world.scene, Scene::Dusk) {
                    let input = player.input(&world);
                    events.clear();
                    world.step(&input, &mut events);
                    if !seen.insert(screen(&world)) {
                        continue;
                    }
                    let mut list = DrawList::new();
                    world.draw(&mut list);
                    if let Err(why) = check_gpu::<World>(&list) {
                        panic!("{}: {why}", screen(&world));
                    }
                    let lines = read(&list, "hud");
                    // Only what the picture alone tells has no words on it.
                    let silent = matches!(world.scene, Scene::Falls { .. } | Scene::Sleeps | Scene::Roof | Scene::Card(_)) || world.since < 0.5;
                    assert!(silent || !lines.is_empty(), "{}: {lines:?}", screen(&world));
                    if let Some(fault) = faults(&lines) {
                        faulty.insert(format!("{}: {fault}", screen(&world)));
                    }
                }
                (seen, faulty)
            })
        })
        .collect();
    let (mut seen, mut faulty) = (BTreeSet::new(), BTreeSet::new());
    for one in all {
        let (some, wrong) = one.join().expect("every screen is drawn");
        seen.extend(some);
        faulty.extend(wrong);
    }

    assert!(seen.len() > 200, "only {} screens were seen", seen.len());
    assert!(faulty.is_empty(), "{} faults:\n{}", faulty.len(), faulty.into_iter().collect::<Vec<_>>().join("\n"));
}

#[test]
fn a_night_goes_on_from_its_save_as_it_would_have() {
    let mut world = World::new(9, Tuning::default());
    let mut player = Player::new(KINDS[4], 9);
    let mut events = Vec::new();
    let mut nights = 0;
    while nights < 9 {
        let input = player.input(&world);
        events.clear();
        world.step(&input, &mut events);
        let Some(night) = events.iter().find(|event| World::saves(event)) else { continue };
        let save = world.save().expect("there is a night to save");
        let again = World::load(9, Tuning::default(), &save).expect("it loads");
        assert_eq!((&again.run, &again.kept, again.scene), (&world.run, &world.kept, world.scene), "{night:?}");
        assert_eq!(again.save(), Some(save), "the same save again");
        assert!(matches!(night, Event::Night { .. }));
        nights += 1;
    }
}

#[test]
fn the_cards_that_say_what_came_of_it_are_no_time_played() {
    let mut world = World::new(2, Tuning::default());
    let mut player = Player::new(KINDS[0], 2);
    let (mut out, mut told) = (BTreeSet::new(), false);
    // Through a whole run, its end and the next man's first steps.
    for _ in 0..240_000 {
        let on = world.in_play(0);
        match world.scene {
            Scene::Card(Card::Dawn) => assert!(!on, "what came of the night"),
            Scene::Card(Card::End { .. }) => assert!(!on, "how the run ended"),
            Scene::Card(Card::Next) => assert!(!on, "the next man"),
            scene => assert!(on, "{scene:?} is play"),
        }
        if !on {
            out.insert(format!("{:?}", world.scene).split(' ').next().unwrap().to_owned());
        }
        told |= matches!(world.scene, Scene::Card(Card::Home | Card::Morning));
        if out.len() == 3 && on {
            assert!(told, "a card of the story was seen, and is play");
            return;
        }
        let input = player.input(&world);
        world.step(&input, &mut Vec::new());
    }
    panic!("only {out:?} were seen");
}

/// He stands in the street with these bars, and all is quiet.
fn out_with(anger: i32, gloom: i32) -> World {
    let mut world = World::new(3, Tuning { begin: mole::Begin::Night, ..Tuning::default() });
    world.kept.opened = true;
    world.case_on = false;
    world.run.sus = 0;
    (world.run.anger, world.run.gloom) = (anger, gloom);
    world.man.put(Place::Street, mole::place::BY_HATCH, 0.0);
    world.sayings.clear();
    world.enters(Scene::Free);
    world
}

/// What is said over some seconds, each line once for each time it comes up.
fn said(world: &mut World, seconds: u32) -> Vec<String> {
    let mut lines = Vec::new();
    for _ in 0..seconds * 60 {
        world.step(&Input::NONE, &mut Vec::new());
        lines.extend(world.sayings.first().filter(|line| line.time > 0.0 && line.time < 0.02).map(|line| line.text.clone()));
    }
    lines
}

#[test]
fn a_bar_that_is_nearly_full_is_named_once_outside() {
    let line = mole::words::nearly;
    assert!(said(&mut out_with(19, 5), 20).is_empty(), "19 of 24 is not nearly full");

    let mut world = out_with(20, 21);
    assert_eq!(said(&mut world, 40), [line(Bar::Anger), line(Bar::Gloom)]);
    // It goes down and comes back.
    world.run.anger = 10;
    assert!(said(&mut world, 5).is_empty());
    world.run.anger = 22;
    assert_eq!(said(&mut world, 20), [line(Bar::Anger)]);
}

#[test]
fn the_music_is_the_streets_and_both_it_and_the_rain_can_be_turned_down() {
    let level = |world: &World, name: &str| {
        let mut voices = Voices::default();
        world.voices(0, &mut voices);
        voices.list().iter().find(|voice| voice.sound == name).expect("it is named on every frame").level
    };
    let mut world = out_with(5, 5);
    world.dark = 0.0;
    assert!(level(&world, "music_street") > 0.2 && level(&world, "rain") > 0.2);
    (world.tuning.music, world.tuning.rain) = (0.0, 0.0);
    assert_eq!((level(&world, "music_street"), level(&world, "rain")), (0.0, 0.0));
    let mut world = out_with(5, 5);
    world.man.put(Place::Den, mole::place::LADDER, 0.0);
    assert_eq!(level(&world, "music_street"), 0.0);
}

#[test]
fn his_hand_comes_to_his_lips_with_whatever_he_has() {
    for vice in Vice::ALL {
        for (arm, leg) in [(0, 0), (1, 1), (2, 2)] {
            let mut man = Man::new(Place::Den, mole::night::CRATE + vec2(-0.1, 0.7), -1.57);
            (man.arm, man.leg) = (arm, leg);
            man.begins(Doing::Takes { vice });
            for _ in 0..100 {
                man.is_held(3.0, 0.0, 0);
            }
            let build = mole::man::body().build;
            let joints = man.person.joints(&build);
            let head = joints.bones(&build)[2];
            let lips = head.at + head.turn.apply(LIPS * M);
            let far = (joints.wrists[1] - lips).length() / M;
            assert!((0.1..0.24).contains(&far), "{vice:?}: his wrist is {far:.2} m from his lips");
        }
    }
}
