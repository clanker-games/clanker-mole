//! Number 9 as the window draws it: `cargo run -q --release --example house_film -- OUT [ROUTE]
//! [from:S] [to:S] [each:FRAMES] [size:WxH] [part:K/N] [say:1]` writes `OUT_FRAME.png` of a walk, and
//! `-- OUT at:X,Y,Z,DEGREES[,PITCH] ...` one still of each place, `OUT_0.png` and on, with the eye
//! behind one who stands there and looks that way. ROUTE is `down` from Edda's room to the street,
//! `up` the other way, `fight`, where one of the fight's players made of code meets the man, or
//! `whole`, all of it. `alone:1` leaves the man at his post.
//! `part:0/4` writes every fourth of the pictures, so four of them can run side by side.

#[path = "../tests/fighter/mod.rs"]
mod fighter;
#[path = "../tests/walker/mod.rs"]
mod walker;

use engine::assets::Assets;
use engine::parts::split;
use engine::prelude::*;
use fighter::{Kind, Player};
use gpu::{Renderer, headless};
use mole::house::{House, Tuning};
use walker::{Walker, route};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let told = |name: &str| args[1..].iter().find_map(|arg| arg.strip_prefix(name)).map(str::to_string);
    let number = |name: &str, or: f32| told(name).map_or(or, |n| n.parse().expect("a number"));
    let pair = |words: String, by: char| words.split_once(by).map(|(a, b)| (a.parse::<u32>().expect("a number"), b.parse::<u32>().expect("a number"))).expect("two numbers");
    let size = told("size:").map_or((1280, 720), |size| pair(size, 'x'));
    let part = told("part:").map_or((0, 1), |part| pair(part, '/'));
    let assets = Assets::of::<House>().unwrap_or_else(|errors| panic!("{:.1500}", format!("{errors:?}")));
    let (device, queue) = headless().expect("a GPU, or one made of software");
    let mut gpu = Renderer::new(&device, &queue, gpu::FORMAT, assets);
    let mut draws = |house: &House, name: String| {
        let mut d = DrawList::new();
        house.draw(&mut d);
        d.name_marks(&engine::buttons::Names::begin(House::ACTIONS, Device::Keyboard));
        let d = d.scaled(size.0 * 4 / House::CANVAS_SIZE.0).expect("a window can enlarge it");
        let parts = split(&d).unwrap_or_else(|why| panic!("the CPU draws it: {why}"));
        let mut encoder = device.create_command_encoder(&Default::default());
        gpu.draw(&mut encoder, &parts, assets, size, size, 4);
        queue.submit([encoder.finish()]);
        gpu.read_back().expect("a frame was drawn").write_png(name, 1).expect("the picture is written");
    };
    let mut house = House::new(number("seed:", 3.0) as u64, Tuning::default());
    let mut events = Vec::new();
    if told("alone:").is_some() {
        // The man in the cellar sees nobody.
        house.fight.inside.wakes = 0.0;
    }

    let stills: Vec<Vec<f32>> = args.iter().filter_map(|arg| arg.strip_prefix("at:")).map(|at| at.split(',').map(|n| n.parse().expect("a number")).collect()).collect();
    for (k, at) in stills.iter().enumerate() {
        house.puts(vec3(at[0], at[1], at[2]), at[3].to_radians());
        house.fight.him.man.pitch = at.get(4).copied().unwrap_or(0.13);
        for _ in 0..50 {
            house.step(&Input::NONE, &mut events);
        }
        let eye = house.eye;
        println!("{k}: {:?} back {:.2} aside {:.2} eye {:?}", house.room, eye.back, eye.aside, eye.seen.from);
        draws(&house, format!("{}_{k}.png", args[0]));
    }
    if !stills.is_empty() {
        return;
    }

    let name = args.get(1).filter(|name| !name.contains(':')).map_or("down", String::as_str);
    let mut walker = Walker::new(route(name), false);
    let mut player = Player::new(Kind::Watches, number("seed:", 3.0) as u64);
    let (from, to, each) = (number("from:", 0.0), number("to:", 90.0), number("each:", 2.0) as u32);
    let (mut written, mut after) = (0, 0);
    for frame in 0..(to * 60.0) as u32 {
        let input = if house.fights() { player.input(&house.fight) } else { walker.input(&house) };
        events.clear();
        house.step(&input, &mut events);
        house.check_invariants().expect("it holds");
        if walker.done() && !house.fights() {
            after += 1;
            if after > 60 {
                break;
            }
        }
        if told("say:").is_some() {
            if frame.is_multiple_of(30) {
                println!("{:5.1} {:?} at {:?} on {:.2} back {:.2} lit {:?} foe {:?}", frame as f32 / 60.0, house.room, house.fight.him.man.at, house.fight.him.on, house.eye.back, house.lit, house.fight.foes[0].does);
            }
            continue;
        }
        if (frame as f32) < from * 60.0 || !frame.is_multiple_of(each) {
            continue;
        }
        written += 1;
        if written % part.1 == part.0 {
            draws(&house, format!("{}_{frame:05}.png", args[0]));
        }
    }
}
