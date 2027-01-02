//! What a fight sounds like, mixed as the window plays it, for one who cannot hear it: `cargo run
//! -q --release --example fight_mix -- KIND SEED OUT [for:S] [arm:hook] [who:guard] [dry:1]
//! [feet:1]` writes `OUT.wav` and prints a line a sound: its plays, the energy of one, and the
//! most in a second. KIND is one of the players made of code, or `walk` or `run`, which
//! press nothing else. `dry:1` leaves out the rain and the music, and `feet:1` says
//! when each foot comes down, whose it is, and how high its sole still is.

#[path = "../tests/fighter/mod.rs"]
mod fighter;

use std::collections::BTreeMap;

use engine::assets::Assets;
use engine::prelude::*;
use engine::sound::{Heard, Mixer, Sound, Sounding, Varied, heard_by, sounding, varied};
use fighter::{KINDS, Player};
use mole::fight::numbers::{Arm, Tuning, Who};
use mole::fight::{Event, Fight, HURRY, Phase};
use mole::place::{M, Place};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let kind = KINDS.into_iter().find(|kind| format!("{kind:?}").to_lowercase() == args[0]);
    let seed: u64 = args[1].parse().expect("a seed");
    let told = |name: &str| args[3..].iter().find_map(|arg| arg.strip_prefix(name)).map(str::to_string);
    let mut tuning = Tuning::default();
    match told("arm:").as_deref() {
        Some("hook") => tuning.begin.arm = Arm::Hook,
        Some("metal") => tuning.begin.arm = Arm::Metal,
        _ => {}
    }
    match told("who:").as_deref() {
        Some("thug") => tuning.begin.who = Who::Thug,
        Some("guard") => tuning.begin.who = Who::Guard,
        _ => {}
    }
    let long = told("for:").map_or(12.0, |s| s.parse::<f32>().expect("seconds"));
    let (dry, feet) = (told("dry:").is_some(), told("feet:").is_some());
    let assets = Assets::of::<Fight>().unwrap_or_else(|errors| panic!("{:.1500}", format!("{errors:?}")));
    let made: BTreeMap<String, (f32, Vec<Sound>)> = assets.sounds().map(|one| (one.name.clone(), (one.vary, one.variants()))).collect();

    let mut fight = Fight::new(seed, tuning);
    let mut player = kind.map(|kind| Player::new(kind, seed));
    let mut mixer = Mixer::new(0, true);
    let (mut end, mut after) = (0, 0);
    let mut events = Vec::new();
    let mut lasts = [0.0; 2];
    for frame in 0..(long * 60.0) as u64 {
        let lasting: Vec<Sounding> = sounding(&fight, 0).into_iter().filter(|_| !dry).collect();
        let lasting: Vec<(Sounding, &Sound)> = lasting.into_iter().map(|one| (one, &made[one.name].1[0])).collect();
        mixer.voices(frame, &lasting);
        let input = match &mut player {
            Some(player) => player.input(&fight),
            None => goes(&args[0], &mut fight),
        };
        events.clear();
        fight.step(&input, &mut events);
        end = frame + 1;
        let plays: Vec<(&str, &Sound, Varied, Heard)> = events
            .iter()
            .filter_map(|event| {
                let name = Fight::sound(event)?;
                let (vary, variants) = &made[name];
                let play = varied(name, end, *vary, variants.len());
                Some((name, &variants[play.variant], play, heard_by(&fight, event, 0)))
            })
            .collect();
        mixer.step_heard(end, &plays);
        if feet {
            for event in &events {
                let Event::Step { at, .. } = event else { continue };
                let man = &fight.him.man;
                let his = [0, 1].into_iter().find(|side| man.person.stands_on(*side) && (man.person.sole(*side).ground() - vec2(at[0], at[1])).length() < 0.01);
                let time = end as f32 / 60.0;
                match his {
                    Some(side) => {
                        let sole = man.person.sole(side);
                        let high = sole.z - Place::Street.floor(sole.ground() * (1.0 / M)) * M;
                        println!("{time:6.2}  his {}  {:.2} s after that foot's last, at {:.1} m/s, {:.1} cm up  {:?}", ["left ", "right"][side], time - lasts[side], man.vel.length(), high / M * 100.0, fight.him.act);
                        lasts[side] = time;
                    }
                    None => println!("{time:6.2}  another's"),
                }
            }
        }
        if fight.phase != Phase::Fights {
            after += 1;
            if after > 120 {
                break;
            }
        }
    }
    let mix = mixer.finish(end);
    println!("{:.1} s  {} plays  {} at once  peak {:.2}  clips {:.2} s", end as f32 / 60.0, mix.plays, mix.at_once, mix.peak, mix.clipped_seconds());
    for one in &mix.sounds {
        println!("{:10} {:4} plays  {:6.1} dB each  {:2} in a second {:6.1} dB", one.name, one.plays, one.energy_db.unwrap_or(-99.0), one.in_a_second, one.second_db().unwrap_or(-99.0));
    }
    std::fs::write(format!("{}.wav", args[2]), mix.wav_bytes().expect("it was kept")).expect("it is written");
}

/// One who only goes on up the street, with nobody to fight.
fn goes(how: &str, fight: &mut Fight) -> Input {
    // The two of them are out of hearing, so their feet are not among his.
    for foe in &mut fight.foes {
        foe.at = vec2(0.0, 60.0);
    }
    let on = Input { up: true, ..Input::NONE };
    match how {
        "walk" => on,
        "run" => on.holding(HURRY),
        _ => panic!("{how} is no player, `walk` or `run`"),
    }
}
