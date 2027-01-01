//! How often each of the players made of code wins the fight test, and how: `cargo run -q
//! --release --example fight_odds -- [TRIES] [full]`. `full` goes through every arm and every bar.

#[path = "../tests/fighter/mod.rs"]
mod fighter;

use engine::prelude::*;
use fighter::{End, KINDS, Kind, plays};
use mole::fight::numbers::{Arm, Tuning, Who};

fn many(kind: Kind, tries: u64, tuning: &Tuning) -> Vec<End> {
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get()) as u64;
    std::thread::scope(|scope| {
        let all: Vec<_> = (0..threads).map(|k| scope.spawn(move || (0..tries).filter(|n| n % threads == k).map(|n| plays(kind, n + 1, tuning.clone())).collect::<Vec<_>>())).collect();
        all.into_iter().flat_map(|one| one.join().expect("it plays")).collect()
    })
}

fn line(name: &str, all: &[End]) {
    let n = all.len() as f32;
    let won = all.iter().filter(|end| end.won).count() as f32 / n;
    let mean = |of: &dyn Fn(&End) -> f32| all.iter().map(of).sum::<f32>() / n;
    let of = |f: &dyn Fn(&End) -> u32| mean(&|end| f(end) as f32);
    println!(
        "{name:34} wins {:3.0}%  {:4.0} s  wounds {:4.1}  hit {:4.1}  blocked {:4.1}  perfect {:3.1}  slipped {:3.1}  thrown {:3.1}  slammed {:3.1}",
        won * 100.0, mean(&|end| end.time), mean(&|end| end.wounds), of(&|end| end.score.hurt), of(&|end| end.score.blocked), of(&|end| end.score.perfect), of(&|end| end.score.slipped), of(&|end| end.score.thrown), of(&|end| end.score.broke),
    );
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let tries: u64 = args.first().map_or(100, |n| n.parse().expect("a number"));
    let base: Tuning = parse_tuning(&std::fs::read_to_string("fight.toml").expect("fight.toml is here")).expect("it reads");
    for kind in KINDS {
        for arm in Arm::ALL {
            let mut tuning = base.clone();
            tuning.begin.arm = arm;
            line(&format!("{kind:?}, {arm:?}"), &many(kind, tries, &tuning));
        }
    }
    for who in [Who::Thug, Who::Guard] {
        for kind in [Kind::Mashes, Kind::Learns, Kind::Watches] {
            let mut tuning = base.clone();
            tuning.begin.who = who;
            line(&format!("{kind:?}, against {who:?} alone"), &many(kind, tries, &tuning));
        }
    }
    if args.iter().any(|arg| arg == "full") {
        for (k, name) in ["anger", "wounds", "fatigue", "gloom"].into_iter().enumerate() {
            for at in [0.0, 12.0, 18.0, 23.0] {
                for kind in [Kind::Learns, Kind::Watches] {
                    let mut tuning = base.clone();
                    let b = &mut tuning.begin;
                    *[&mut b.anger, &mut b.wounds, &mut b.fatigue, &mut b.gloom][k] = at;
                    b.moves = false;
                    line(&format!("{kind:?}, {name} {at}"), &many(kind, tries, &tuning));
                }
            }
        }
    }
    let _ = DT;
}
