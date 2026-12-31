//! The game as the engine sees it: its files, its screens and its saves.

use std::collections::BTreeSet;
use std::path::Path;

use engine::assets::check_folder;
use engine::parts::check_gpu;
use engine::prelude::*;
use mole::letters::{Line, read};
use mole::night::{Card, Scene};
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
fn faults(lines: &[Line]) -> Option<String> {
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
