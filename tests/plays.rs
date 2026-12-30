//! Whole runs, played through the buttons by players of several kinds.

use std::collections::BTreeMap;

use engine::prelude::*;
use mole::{Begin, Event, Tuning, World};

use crate::player::{KINDS, Kind, Player};

/// Steps `world` with `player` until its run is over, and says how it ended.
fn plays(world: &mut World, player: &mut Player, most: u32) -> String {
    let mut events: Vec<Event> = Vec::new();
    for _ in 0..most {
        let input = player.input(world);
        events.clear();
        world.step(&input, &mut events);
        if let Err(why) = world.check_invariants() {
            panic!("{:?}: {why}", player.kind);
        }
        if Player::over(world) {
            return format!("{:?}", world.run.end.expect("it ended somehow"));
        }
    }
    panic!("{:?} is still at it after {most} steps: night {}, {} hours, {:?} in {:?} at {:?}, {:?} case {:?} on {} cases {} path {:?}", player.kind, world.run.night, world.run.hours, world.scene, world.man.place, world.man.at, world.spot(), world.case().map(|c| c.id), world.case_on, world.run.cases, player.aims());
}

#[test]
fn every_kind_of_player_comes_to_an_end_and_starts_again() {
    let runs: Vec<_> = (KINDS.into_iter())
        .flat_map(|kind| (0..6).map(move |seed| (kind, seed)))
        .map(|(kind, seed)| {
            std::thread::spawn(move || {
                let begin = if seed == 0 { Begin::Push } else { Begin::Night };
                let mut world = World::new(seed, Tuning { begin, ..Tuning::default() });
                let mut player = Player::new(kind, seed);
                let first = (plays(&mut world, &mut player, 120_000), world.run.night);
                // He picks one thing for the next man, who goes on to his own end.
                for _ in 0..2_000 {
                    let input = player.input(&world);
                    world.step(&input, &mut Vec::new());
                }
                assert_eq!((world.kept.falls, world.kept.ups.len()), (1, 1), "{kind:?} {seed}");
                let second = (plays(&mut world, &mut player, 120_000), world.run.night);
                (kind, first, second)
            })
        })
        .collect();
    let mut ends: BTreeMap<String, u32> = BTreeMap::new();
    for run in runs {
        let (kind, first, second) = run.join().expect("no player finds a hole");
        for (end, night) in [first, second] {
            *ends.entry(format!("{kind:?} {end} night {night}")).or_default() += 1;
        }
    }
    println!("{ends:#?}");
    // The kindest is found out and the cruelest is lost to wrath: neither way is safe.
    let seen = |kind: Kind, end: &str| ends.keys().any(|key| key.starts_with(&format!("{kind:?} {end}")));
    assert!(seen(Kind::Gentle, "Found"), "{ends:?}");
    assert!(seen(Kind::Cruel, "Wrath"), "{ends:?}");
}
