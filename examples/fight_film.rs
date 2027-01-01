//! The fight test as the window draws it, played by one of the players made of code: `cargo run -q
//! --release --example fight_film -- KIND SEED OUT [arm:hook] [who:guard] [from:S] [to:S]
//! [each:FRAMES] [size:WxH] [bars:A,W,F,G] [say:1] [part:K/N] [bench:FRAME]` writes `OUT_FRAME.png`.
//! `bench:60` opens the card at that frame.
//! `part:0/4` writes every fourth of the pictures, so four of them can run side by side.

#[path = "../tests/fighter/mod.rs"]
mod fighter;

use engine::assets::Assets;
use engine::parts::split;
use engine::prelude::*;
use fighter::{KINDS, Player};
use gpu::{Renderer, headless};
use mole::fight::numbers::{Arm, Tuning, Who};
use mole::fight::{BENCH, Fight, Phase};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let kind = KINDS.into_iter().find(|kind| format!("{kind:?}").to_lowercase() == args[0]).expect("a kind of player");
    let seed: u64 = args[1].parse().expect("a seed");
    let told = |name: &str| args[3..].iter().find_map(|arg| arg.strip_prefix(name)).map(str::to_string);
    let number = |name: &str, or: f32| told(name).map_or(or, |n| n.parse().expect("a number"));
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
    if let Some(bars) = told("bars:") {
        let at: Vec<f32> = bars.split(',').map(|n| n.parse().expect("a number")).collect();
        (tuning.begin.anger, tuning.begin.wounds, tuning.begin.fatigue, tuning.begin.gloom) = (at[0], at[1], at[2], at[3]);
    }
    let size = told("size:").map_or((1280, 720), |size| size.split_once('x').map(|(w, h)| (w.parse().expect("a width"), h.parse().expect("a height"))).expect("WxH"));
    let part = told("part:").map_or((0, 1), |part| part.split_once('/').map(|(k, n)| (k.parse::<u32>().expect("a number"), n.parse::<u32>().expect("a number"))).expect("K/N"));
    let (from, to, each) = (number("from:", 0.0), number("to:", 150.0), number("each:", 2.0) as u32);
    let assets = Assets::of::<Fight>().unwrap_or_else(|errors| panic!("{:.1500}", format!("{errors:?}")));
    let mut gpu = told("say:").is_none().then(|| {
        let (device, queue) = headless().expect("a GPU, or one made of software");
        let gpu = Renderer::new(&device, &queue, gpu::FORMAT, assets);
        (device, queue, gpu)
    });
    let mut fight = Fight::new(seed, tuning);
    let mut player = Player::new(kind, seed);
    let mut events = Vec::new();
    let (mut after, mut written) = (0, 0);
    let mut was = Vec::new();
    for frame in 0..(to * 60.0) as u32 {
        let input = if told("bench:").is_some_and(|at| at.parse() == Ok(frame)) { Input::NONE.holding(BENCH) } else if fight.bench.is_some() { Input::NONE } else { player.input(&fight) };
        events.clear();
        fight.step(&input, &mut events);
        fight.check_invariants().expect("it holds");
        if fight.phase != Phase::Fights {
            after += 1;
            if after > 150 {
                break;
            }
        }
        if told("say:").is_some() {
            let now: Vec<String> = std::iter::once(format!("{:?}", fight.him.act)).chain(fight.foes.iter().map(|foe| format!("{:?}", foe.does))).map(|words| words.split(" {").next().unwrap_or("").to_string()).collect();
            let loud: Vec<String> = events.iter().filter(|event| !matches!(event, mole::fight::Event::Step { .. })).map(|event| format!("{event:?}").split(" {").next().unwrap_or("").to_string()).collect();
            if now != was || !loud.is_empty() {
                let health: Vec<i32> = fight.foes.iter().map(|foe| foe.health as i32).collect();
                println!("{:6.2} {:40} wounds {:4.1} breath {:3.0} health {health:?} {}", frame as f32 / 60.0, now.join(" "), fight.him.bars[1], fight.him.breath, loud.join(" "));
            }
            was = now;
            continue;
        }
        if (frame as f32) < from * 60.0 || !frame.is_multiple_of(each) {
            continue;
        }
        written += 1;
        if written % part.1 != part.0 {
            continue;
        }
        let Some((device, queue, gpu)) = &mut gpu else { continue };
        let mut d = DrawList::new();
        fight.draw(&mut d);
        d.name_marks(&engine::buttons::Names::begin(Fight::ACTIONS, Device::Keyboard));
        let d = d.scaled(size.0 * 4 / Fight::CANVAS_SIZE.0).unwrap_or_else(|| panic!("no window can enlarge {:?}", d.first_unscaled().map(|command| &command.op)));
        let parts = split(&d).unwrap_or_else(|why| panic!("the CPU draws it: {why}"));
        let mut encoder = device.create_command_encoder(&Default::default());
        gpu.draw(&mut encoder, &parts, assets, size, size, 4);
        queue.submit([encoder.finish()]);
        gpu.read_back().expect("a frame was drawn").write_png(format!("{}_{frame:05}.png", args[2]), 1).expect("the picture is written");
    }
}
