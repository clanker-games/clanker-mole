//! The fight test, `cargo fight`: who wins it, and that it can be read.

use std::collections::BTreeSet;

use engine::parts::check_gpu;
use engine::prelude::*;
use mole::fight::foe::Does;
use mole::fight::numbers::{Arm, Tuning, Who};
use mole::fight::{BENCH, Fight, Phase, SWIPE};
use mole::letters::read;
use mole::place::M;

use crate::fighter::{KINDS, Kind, Player, plays};
use crate::world::faults;

/// What the fight is for: pressing one button over and over is not enough, and looking is.
#[test]
fn one_who_only_presses_loses_and_one_who_looks_wins() {
    let wins = |kind: Kind, arm: Arm, hard: f32| {
        std::thread::spawn(move || {
            let mut tuning = Tuning::default();
            (tuning.begin.arm, tuning.begin.hard) = (arm, hard);
            (1..=40).filter(|&seed| plays(kind, seed, tuning.clone()).won).count()
        })
    };
    for (arm, kinds) in Arm::ALL.map(|arm| (arm, [Kind::Mashes, Kind::Hides, Kind::Learns, Kind::Watches].map(|kind| wins(kind, arm, 1.0)))) {
        let [mashes, hides, learns, watches] = kinds.map(|one| one.join().expect("it plays"));
        assert!(mashes <= 8, "{arm:?}: mashing wins {mashes} of 40");
        assert!(hides <= 12, "{arm:?}: hiding wins {hides} of 40");
        assert!((14..=37).contains(&learns), "{arm:?}: one who learns it wins {learns} of 40");
        assert!(watches >= 30, "{arm:?}: one who watches wins {watches} of 40");
    }
}

#[test]
fn it_goes_the_same_way_each_time() {
    for arm in Arm::ALL {
        let runs = [(); 2].map(|()| {
            let mut tuning = Tuning::default();
            tuning.begin.arm = arm;
            let mut fight = Fight::new(5, tuning);
            let mut player = Player::new(Kind::Watches, 5);
            for _ in 0..60 * 15 {
                let input = player.input(&fight);
                fight.step(&input, &mut Vec::new());
            }
            format!("{fight:?}")
        });
        assert!(runs[0] == runs[1], "{arm:?}");
    }
}

/// Every kind of player with every arm, to the end of it and a second after: nothing breaks,
/// only one blow is on its way at a time, and a foot that stands does not slide.
#[test]
fn only_one_of_them_draws_back_at_a_time_and_feet_stay_where_they_stand() {
    for (k, kind) in KINDS.into_iter().enumerate() {
        for (n, arm) in Arm::ALL.into_iter().enumerate() {
            let seed = (10 * k + n + 1) as u64;
            let mut tuning = Tuning::default();
            tuning.begin.arm = arm;
            let mut fight = Fight::new(seed, tuning);
            let mut player = Player::new(kind, seed);
            let (mut after, mut worst) = (0, 0.0_f32);
            let mut was: Option<([Vec2; 2], [bool; 2])> = None;
            for tick in 0..60 * 90 {
                let input = player.input(&fight);
                fight.step(&input, &mut Vec::new());
                if let Err(why) = fight.check_invariants() {
                    panic!("{kind:?}, {arm:?}, tick {tick}: {why}");
                }
                let draws = fight.foes.iter().filter(|foe| matches!(foe.does, Does::Winds { .. })).count();
                assert!(draws < 2, "{kind:?}, {arm:?}, tick {tick}: both draw back at once");
                // Only on his own feet: a blow may shove him.
                let man = &fight.him.man;
                let free = fight.him.act == mole::fight::him::Act::Free && fight.him.struck > 0.5;
                let feet = [0, 1].map(|side| man.person.sole(side).ground() * (1.0 / M));
                let stands = [0, 1].map(|side| free && man.person.stands_on(side));
                if let Some((before, stood)) = was {
                    for side in 0..2 {
                        if stands[side] && stood[side] {
                            worst = worst.max(feet[side].distance(before[side]));
                        }
                    }
                }
                was = Some((feet, stands));
                after += u32::from(fight.phase != Phase::Fights);
                if after > 60 {
                    break;
                }
            }
            assert!(worst < 0.05, "{kind:?}, {arm:?}: a foot that stands slides by {worst:.3} m in a step");
        }
    }
}

/// One picture of each thing that can be on it: it is drawn, the words have their places, and
/// nothing says what they suspect.
#[test]
fn every_picture_is_drawn_on_the_gpu_and_can_be_read() {
    let all: Vec<_> = (Arm::ALL.into_iter().enumerate())
        .flat_map(|(n, arm)| [(n as u64 + 2, arm, Kind::Learns, 21.0), (n as u64 + 7, arm, Kind::Watches, 6.0)])
        .map(|(seed, arm, kind, anger)| {
            std::thread::spawn(move || {
                let mut tuning = Tuning::default();
                (tuning.begin.arm, tuning.begin.anger) = (arm, anger);
                let mut fight = Fight::new(seed, tuning);
                let mut player = Player::new(kind, seed);
                let (mut seen, mut faulty) = (BTreeSet::new(), BTreeSet::new());
                let mut after = 0;
                while after < 90 {
                    let input = player.input(&fight);
                    fight.step(&input, &mut Vec::new());
                    after += u32::from(fight.phase != Phase::Fights);
                    let name = |debug: String| debug.split(" {").next().unwrap_or("").to_string();
                    let screen = format!("{arm:?} {} {} {} {}", name(format!("{:?}", fight.him.act)), fight.foes.iter().map(|foe| name(format!("{:?}", foe.does))).collect::<Vec<_>>().join(" "), name(format!("{:?}", fight.phase)), fight.tells.as_ref().map_or("", |tells| tells.0.as_str()));
                    if !seen.insert(screen.clone()) && after != 89 {
                        continue;
                    }
                    look(&fight, &screen, &mut faulty);
                }
                (seen, faulty)
            })
        })
        .collect();
    let (mut seen, mut faulty) = (0, BTreeSet::new());
    for one in all {
        let (some, wrong) = one.join().expect("every picture is drawn");
        seen += some.len();
        faulty.extend(wrong);
    }
    assert!(seen > 250, "only {seen} pictures were seen");
    assert!(faulty.is_empty(), "{} faults:\n{}", faulty.len(), faulty.into_iter().collect::<Vec<_>>().join("\n"));
}

fn look(fight: &Fight, screen: &str, faulty: &mut BTreeSet<String>) {
    let mut list = DrawList::new();
    fight.draw(&mut list);
    if let Err(why) = check_gpu::<Fight>(&list) {
        panic!("{screen}: {why}");
    }
    let lines = read(&list, "hud");
    assert!(!lines.is_empty(), "{screen}");
    if let Some(fault) = faults(&lines) {
        faulty.insert(format!("{screen}: {fault}"));
    }
    assert!(!lines.iter().any(|line| line.text.to_lowercase().contains("suspic")), "{screen}: suspicion has no place here");
}

/// The card: each row is gone through, changes what it says, and leads back into the fight.
#[test]
fn the_card_changes_his_arm_his_bars_and_who_comes() {
    let mut fight = Fight::new(3, Tuning::default());
    let press = |fight: &mut Fight, input: Input| {
        fight.step(&input, &mut Vec::new());
        fight.step(&Input::NONE, &mut Vec::new());
    };
    press(&mut fight, Input::NONE.holding(BENCH));
    let rows = mole::fight::bench::ROWS.len();
    let mut faulty = BTreeSet::new();
    for row in 0..rows {
        let (before, _) = fight.bench_row(row);
        for _ in 0..3 {
            look(&fight, &format!("the card, row {row}"), &mut faulty);
            press(&mut fight, Input { right: true, ..Input::NONE });
        }
        // Three arms and three ways of hardness come round to where they were.
        if !matches!(row, 0 | 6 | 7) && row + 1 < rows {
            assert_ne!(before, fight.bench_row(row).0, "row {row}");
        }
        if row + 1 < rows {
            press(&mut fight, Input { down: true, ..Input::NONE });
        }
    }
    assert!(faulty.is_empty(), "{faulty:?}");
    // It is out of the way, and a try begins with what was set.
    press(&mut fight, Input::NONE.holding(SWIPE));
    assert!(fight.bench.is_none());
    assert_eq!((fight.set.who, fight.foes.len()), (Who::Both, 2));
    assert_eq!(fight.him.bars[0], fight.set.anger);
}

#[test]
fn a_stride_is_heard_and_a_foot_that_only_shifts_is_not() {
    use mole::fight::Event;
    use mole::steps::{Tread, tread};
    assert_eq!([0.05, 0.3, 1.0].map(|gone| tread(gone, 1.4)), [None, Some(Tread::Scuffs), Some(Tread::Walks)]);
    assert_eq!(tread(1.9, 4.3), Some(Tread::Runs));

    let mut whole = [0, 0];
    for (k, hurries) in [false, true].into_iter().enumerate() {
        let mut fight = Fight::new(1, Tuning::default());
        let input = Input { up: true, ..Input::NONE };
        let input = if hurries { input.holding(mole::fight::HURRY) } else { input };
        let (mut events, mut last) = (Vec::new(), None);
        for _ in 0..240 {
            for foe in &mut fight.foes {
                foe.at = vec2(0.0, 60.0);
            }
            fight.step(&input, &mut events);
        }
        for event in &events {
            let Event::Step { side, tread, .. } = event else { continue };
            assert!(*tread != Tread::Scuffs, "he walks on, and a foot scuffs");
            assert!(last != Some(*side), "the same foot comes down twice");
            (last, whole[k]) = (Some(*side), whole[k] + 1);
        }
    }
    // Two and a half a second as he walks, three as he runs.
    assert!((8..=11).contains(&whole[0]) && (10..=14).contains(&whole[1]), "{whole:?} steps in four seconds");

    // In a fight most of what his feet do is no step.
    let mut fight = Fight::new(5, Tuning::default());
    let mut player = Player::new(Kind::Watches, 5);
    let mut events = Vec::new();
    for _ in 0..1800 {
        let input = player.input(&fight);
        fight.step(&input, &mut events);
    }
    let heard = events.iter().filter(|event| matches!(event, Event::Step { tread, .. } if *tread != Tread::Scuffs)).count();
    assert!((10..=60).contains(&heard), "{heard} whole steps of his in half a minute");
}
