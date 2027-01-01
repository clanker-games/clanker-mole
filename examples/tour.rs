//! One of the players plays, and each screen is written as a picture: `cargo run -q --release
//! --example tour -- KIND SEED OUT [reads:SECONDS] [night:N] [to:SECONDS] [each:SECONDS]
//! [only:Case,After] [last:N]
//! [tell:1] [flesh:1] [begin:night] [until:falls]`. It says what happens as it goes.

#[path = "../tests/player/mod.rs"]
mod player;

use engine::assets::Assets;
use engine::parts::split;
use engine::prelude::*;
use gpu::{Renderer, headless, wgpu};
use mole::{Begin, Tuning, World};
use player::{KINDS, Player};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let kind = KINDS.into_iter().find(|kind| format!("{kind:?}").to_lowercase() == args[0]).expect("a kind of player");
    let seed: u64 = args[1].parse().expect("a seed");
    let told = |name: &str| args[3..].iter().find_map(|arg| arg.strip_prefix(name)).map(str::to_string);
    let number = |name: &str, or: f32| told(name).map_or(or, |n| n.parse().expect("a number"));
    let mut player = Player::new(kind, seed);
    player.reads = number("reads:", 2.0);
    let mut tuning = Tuning::default();
    if told("begin:").is_some() {
        tuning.begin = Begin::Night;
    }
    match told("costs:").as_deref() {
        Some("blurred") => tuning.costs = mole::Costs::Blurred,
        Some("hidden") => tuning.costs = mole::Costs::Hidden,
        _ => {}
    }
    if told("bars:").as_deref() == Some("home") {
        tuning.bars = mole::Bars::Home;
    }
    let (night, to, each) = (number("night:", 1.0) as i32, number("to:", 900.0), number("each:", 0.0));
    let last = number("last:", 99.0) as i32;
    let assets = Assets::of::<World>().unwrap_or_else(|errors| panic!("{:.1500}", format!("{errors:?}")));
    let (device, queue) = headless().expect("a GPU, or one made of software");
    let mut gpu = Renderer::new(&device, &queue, gpu::FORMAT, assets);
    let size = |name: &str| told(name).map(|size| size.split_once('x').map(|(w, h)| (w.parse().expect("a width"), h.parse().expect("a height"))).expect("WxH"));
    gpu.scenes_at_most(size("most:").or(World::SCENE_DRAW_MAX));
    WINDOW.set(size("window:").unwrap_or((1280, 720))).expect("it is set once");
    tuning.gloom_color = number("color:", tuning.gloom_color);
    let mut world = World::new(seed, tuning);
    // `cases:1` only looks at each case's screen, as it is staged.
    if told("cases:").is_some() {
        for k in 0..world.tuning.cases.len() {
            world.run.cases = k;
            world.run.night = k as i32 + 1;
            world.run.hours = 6;
            world.run.drunk = told("drunk:").is_some();
            world.case_on = true;
            world.stages_case();
            let case = world.case().expect("it waits");
            world.man.put(case.place, case.him.0, case.him.1);
            world.enters(mole::night::Scene::Case);
            for _ in 0..90 {
                world.step(&Input::NONE, &mut Vec::new());
            }
            picture(&world, &mut gpu, &device, &queue, assets, &format!("{}_{k}.png", args[2]));
        }
        world.begins_claws();
        for _ in 0..90 {
            world.step(&Input::NONE, &mut Vec::new());
        }
        picture(&world, &mut gpu, &device, &queue, assets, &format!("{}_claws.png", args[2]));
        return;
    }
    // `flesh:1` looks at all that can happen to his body: the great job, each place empty, with
    // something cheap in it and with a bionic, the buyer, the bench and each thing strapped on.
    if told("flesh:").is_some() {
        use mole::night::Scene;
        use mole::rules::{Gear, Slot};
        let mut shoots = |world: &mut World, name: String, held: bool, steps: i32| {
            let input = if held { player::use_held() } else { Input::NONE };
            for _ in 0..steps {
                world.step(&input, &mut Vec::new());
            }
            picture(world, &mut gpu, &device, &queue, assets, &format!("{}_{name}.png", args[2]));
        };
        world.kept.opened = true;
        world.case_on = false;
        world.run.night = 3;
        world.run.scrap = 9;
        let clean = world.run.clone();
        world.begins_deep();
        shoots(&mut world, "a0".into(), false, 60);
        for k in 1..6 {
            shoots(&mut world, format!("a{k}"), true, 108);
        }
        for k in 6..9 {
            shoots(&mut world, format!("a{k}"), false, 14);
        }
        for slot in Slot::ALL {
            world.evening = true;
            world.run = clean.clone();
            world.run.empty = Some(slot);
            world.shows_place(slot);
            shoots(&mut world, format!("b{slot:?}0"), false, 100);
            world.limps_on();
            shoots(&mut world, format!("b{slot:?}1"), false, 60);
            world.run.stub = true;
            world.shows_place(slot);
            shoots(&mut world, format!("b{slot:?}2"), false, 100);
            (world.run.empty, world.run.stub) = (None, false);
            world.run.parts = vec![slot];
            world.fits = Some(slot);
            world.after_dark(mole::night::Card::Doctor);
            shoots(&mut world, format!("b{slot:?}3"), false, 100);
        }
        world.run = clean.clone();
        world.run.hurt_at = 2;
        (world.run.anger, world.run.gloom, world.run.wounds, world.run.fatigue) = (20, 19, 16, 18);
        world.evening_begins();
        shoots(&mut world, "c0".into(), false, 90);
        world.evening = false;
        world.run = clean.clone();
        world.enters(Scene::Bench);
        shoots(&mut world, "d0".into(), false, 90);
        for (k, gear) in Gear::ALL.into_iter().enumerate() {
            world.run.straps(&world.tuning.rules.clone(), gear);
            world.enters(Scene::Straps { slot: gear.slot() });
            shoots(&mut world, format!("e{k}"), false, 90);
        }
        world.enters(Scene::Free);
        world.man.put(mole::place::Place::Den, vec2(1.0, -2.2), 0.8);
        shoots(&mut world, "f0".into(), false, 90);
        return;
    }
    // `crate:1` looks at the crate, as he gets more used to it, and at each of the four.
    if told("crate:").is_some() {
        world.case_on = false;
        // `made:hook`, `made:onearm` and so on: with that body.
        if let Some(made) = told("made:") {
            use mole::rules::Slot;
            let (slot, how) = match made.as_str() {
                "onearm" => (Slot::Hand, 0),
                "hook" => (Slot::Hand, 1),
                "robot" => (Slot::Hand, 2),
                "crutch" => (Slot::Legs, 0),
                "peg" => (Slot::Legs, 1),
                "legs" => (Slot::Legs, 2),
                _ => panic!("no such body"),
            };
            (world.run.empty, world.run.stub) = ((how < 2).then_some(slot), how == 1);
            world.run.parts = if how == 2 { vec![slot] } else { Vec::new() };
        }
        for habit in 0..4 {
            world.man.put(mole::place::Place::Den, mole::night::CRATE + vec2(-0.1, 0.7), -1.57);
            world.run.habit = habit;
            world.enters(mole::night::Scene::Crate);
            for _ in 0..90 {
                world.step(&Input::NONE, &mut Vec::new());
            }
            picture(&world, &mut gpu, &device, &queue, assets, &format!("{}_a{habit}.png", args[2]));
        }
        for vice in mole::rules::Vice::ALL {
            world.man.begins(mole::man::Doing::Takes { vice });
            world.enters(mole::night::Scene::Passes(mole::night::Passes::Has(vice)));
            for tick in 0..205 {
                world.step(&Input::NONE, &mut Vec::new());
                if [55, 70, 85, 100, 118, 125, 132, 160].contains(&tick) || told("each:").is_some() && tick % 3 == 0 {
                    picture(&world, &mut gpu, &device, &queue, assets, &format!("{}_b{vice:?}{tick:03}.png", args[2]));
                }
            }
        }
        return;
    }
    // `watches:1` looks at what each camera shows, well and badly.
    if told("watches:").is_some() {
        for (k, case) in world.tuning.cases.clone().iter().enumerate().take(6) {
            for bad in [false, true] {
                let choice = &case.choices[k % 3];
                let (badly, well) = (choice.badly, choice.well);
                world.run.pending = vec![mole::rules::Later { case: case.id.clone(), id: choice.id.clone(), night: 0, bad: 0.5, badly, well, seen: Some(bad) }];
                world.sits_to_watch();
                for _ in 0..220 {
                    world.step(&Input::NONE, &mut Vec::new());
                }
                picture(&world, &mut gpu, &device, &queue, assets, &format!("{}_{k}{}.png", args[2], u8::from(bad)));
            }
        }
        return;
    }
    // `street:1` looks up the street as they wonder more and more, with him walking by.
    if told("street:").is_some() {
        for (k, sus) in [2, 8, 14, 19].into_iter().enumerate() {
            world.run.sus = sus;
            world.run.night = 2;
            world.case_on = false;
            world.folk = mole::street::regulars();
            world.man.put(mole::place::Place::Street, vec2(-3.2, 1.0), -1.6);
            world.wondered = k.saturating_sub(1) as u8;
            if let Some(eyes) = told("eyes:") {
                world.kept.opened = true;
                world.run.eyes = eyes.parse().expect("0, 1 or 2");
            }
            world.sayings.clear();
            world.enters(mole::night::Scene::Free);
            for tick in 0..420 {
                let walks = Input { up: true, ..Input::NONE };
                world.step(if tick > 90 { &walks } else { &Input::NONE }, &mut Vec::new());
                if tick % 100 == 99 {
                    picture(&world, &mut gpu, &device, &queue, assets, &format!("{}_{k}{tick:03}.png", args[2]));
                }
            }
        }
        return;
    }
    // `round:1` looks round the den, as the mouse turns the view, and into the tunnel.
    if told("round:").is_some() {
        world.case_on = false;
        world.run.dug = number("dug:", 0.0);
        for k in 0..9 {
            let at = if k == 8 { vec2(0.0, -0.9) } else { vec2(0.6, -3.0) };
            world.man.put(mole::place::Place::Den, at, 0.0);
            world.enters(mole::night::Scene::Free);
            if k < 8 {
                world.man.yaw += k as f32 * std::f32::consts::FRAC_PI_4;
            }
            for _ in 0..90 {
                world.step(&Input::NONE, &mut Vec::new());
            }
            picture(&world, &mut gpu, &device, &queue, assets, &format!("{}_{k}.png", args[2]));
        }
        return;
    }
    // `taught:1` looks at each thing that a newcomer is told, and at the ends of a run.
    if told("taught:").is_some() {
        use mole::night::{Card, Scene};
        use mole::place::Place;
        use mole::rules::End;
        let fresh = world.clone();
        let mut shoots = |mut world: World, name: &str, steps: i32| {
            for _ in 0..steps {
                world.step(&Input::NONE, &mut Vec::new());
            }
            picture(&world, &mut gpu, &device, &queue, assets, &format!("{}_{name}.png", args[2]));
        };
        for (k, name) in ["wrath", "tired", "crippled", "despair", "watch", "high", "quiet", "phones"].into_iter().enumerate() {
            let mut world = fresh.clone();
            world.case_on = false;
            world.learns("tunnel");
            world.enters(Scene::Free);
            match k {
                0 => {
                    (world.run.wrath, world.run.anger, world.run.hours) = (1, 24, 0);
                    world.enters(Scene::Sorry);
                }
                1 => {
                    (world.run.exhausted, world.run.fatigue, world.run.hours) = (true, 24, 4);
                    world.enters(Scene::Tired);
                }
                2 => (world.run.crippled, world.run.wounds) = (true, 24),
                3 => (world.run.despair, world.run.gloom) = (true, 24),
                4 => {
                    let choice = world.tuning.cases[0].choices[0].clone();
                    world.run.pending = vec![mole::rules::Later { case: "boy".into(), id: choice.id, night: 0, bad: 0.5, badly: choice.badly, well: choice.well, seen: None }];
                }
                5 => world.run.anger = 22,
                7 => world.begins_phones(),
                _ => {
                    world.man.put(Place::Street, vec2(-3.2, 1.0), -1.6);
                    world.learns("look");
                    (world.run.anger, world.run.sus) = (10, 8);
                }
            }
            if k == 7 {
                world.kept.opened = false;
            }
            shoots(world, name, 150);
        }
        for end in [End::Found, End::Wrath, End::Despair, End::Dead, End::Stands] {
            let mut world = fresh.clone();
            world.cards(Card::End { end });
            shoots(world, &format!("{end:?}"), 400);
        }
        return;
    }
    // `gloom:1` looks at the street and the den as his gloom fills, `color:0.3` with that much
    // of the color left.
    if told("gloom:").is_some() {
        world.kept.opened = true;
        world.case_on = false;
        world.run.night = 2;
        world.run.sus = 2;
        world.folk = mole::street::regulars();
        for (k, (place, at, yaw)) in [(mole::place::Place::Street, vec2(1.2, -13.0), -1.75), (mole::place::Place::Den, vec2(1.0, -2.2), 0.8)].into_iter().enumerate() {
            for gloom in [10, 20, 24] {
                world.run.gloom = gloom;
                world.run.despair = gloom == 24;
                world.run.anger = 8;
                world.man.put(place, at, yaw);
                world.enters(mole::night::Scene::Free);
                for _ in 0..400 {
                    world.step(&Input::NONE, &mut Vec::new());
                }
                picture(&world, &mut gpu, &device, &queue, assets, &format!("{}_{k}{gloom}.png", args[2]));
            }
        }
        return;
    }
    // `went:1` looks at what each of the two calls leaves in the street.
    if told("went:").is_some() {
        for went in 0..2 {
            world.kept.went = Some(went);
            world.kept.opened = true;
            world.run.night = 1;
            world.case_on = false;
            world.folk = world.about();
            for (k, (x, north, yaw)) in [(1.2, 15.0, 2.5), (0.6, 28.2, -1.75), (-0.2, -5.0, 1.45), (1.5, 5.0, 2.2)].into_iter().enumerate() {
                world.man.put(mole::place::Place::Street, vec2(x, -north), yaw);
                world.enters(mole::night::Scene::Free);
                for _ in 0..150 {
                    world.step(&Input::NONE, &mut Vec::new());
                }
                picture(&world, &mut gpu, &device, &queue, assets, &format!("{}_{went}{k}.png", args[2]));
            }
        }
        return;
    }
    let mut was = (world.scene, world.man.place);
    let mut events = Vec::new();
    for tick in 0..(to * 60.0) as u32 {
        let input = player.input(&world);
        events.clear();
        world.step(&input, &mut events);
        world.check_invariants().expect("the world holds");
        let now = (world.scene, world.man.place);
        let new = std::mem::discriminant(&now.0) != std::mem::discriminant(&was.0) || now.1 != was.1 || world.since < 0.02;
        if new {
            let run = &world.run;
            println!("{:7.1} night {} hours {} {:?} {:?} | {} {} {} {} sus {} dug {}", tick as f32 / 60.0, run.night, run.hours, world.scene, now.1, run.anger, run.wounds, run.fatigue, run.gloom, run.sus, run.dug);
        }
        if told("tell:").is_some() && tick % 60 == 0 {
            println!("        {:?} at {:.2?} yaw {:.2} dark {:.2} {:?} case {}", world.man.doing, world.man.at, world.man.yaw, world.dark, world.spot(), world.case().is_some());
        }
        was = now;
        // A picture of a screen once it has come on, and one a while later.
        let age = (world.since * 60.0).round() as u32;
        let shoots = if each > 0.0 { tick.is_multiple_of((each * 60.0).round() as u32) } else { age == 100 || age == 330 || told("only:").is_some() && [30, 60, 200].contains(&age) };
        let shoots = shoots && told("only:").is_none_or(|only| only.split(',').any(|name| format!("{:?}", world.scene).starts_with(name)));
        let shoots = shoots && tick as f32 >= number("from:", 0.0) * 60.0;
        if shoots && run_night(&world) >= night && run_night(&world) <= last {
            picture(&world, &mut gpu, &device, &queue, assets, &format!("{}_{tick:06}.png", args[2]));
        }
        if run_night(&world) > last || told("until:").is_some() && world.kept.falls > 0 && world.scene == mole::night::Scene::Free {
            break;
        }
    }
}

fn run_night(world: &World) -> i32 {
    world.run.night
}

/// The size of the window that the pictures are of.
static WINDOW: std::sync::OnceLock<(u32, u32)> = std::sync::OnceLock::new();

fn picture(world: &World, gpu: &mut Renderer, device: &wgpu::Device, queue: &wgpu::Queue, assets: &'static Assets, path: &str) {
    let size = *WINDOW.get().expect("it is set");
    let mut d = DrawList::new();
    world.draw(&mut d);
    d.name_marks(&engine::buttons::Names::begin(World::ACTIONS, Device::Keyboard));
    let d = d.scaled(size.0 * 4 / World::CANVAS_SIZE.0).unwrap_or_else(|| panic!("no window can enlarge {:?}", d.first_unscaled().map(|command| &command.op)));
    let parts = split(&d).unwrap_or_else(|why| panic!("the CPU draws it: {why}"));
    let mut encoder = device.create_command_encoder(&Default::default());
    gpu.draw(&mut encoder, &parts, assets, size, size, 4);
    queue.submit([encoder.finish()]);
    gpu.read_back().expect("a frame was drawn").write_png(path, 1).expect("the picture is written");
}
