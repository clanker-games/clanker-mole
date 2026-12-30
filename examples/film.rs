//! Moments of a script as the window draws them: `cargo run -q --release --example film --
//! SCRIPT OUT FRAME...` writes `OUT_FRAME.png`, and `every:N` in place of the frames one each N.
//! `eye:X,Y,Z,X,Y,Z` first sees it from there to there, in meters, and `size:WxH` first draws at another size than 1280x720.

use engine::assets::Assets;
use engine::parts::split;
use engine::prelude::*;
use gpu::{Renderer, headless};
use mole::place::M;
use mole::{Tuning, World};

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut size = (1280, 720);
    let mut eye = None;
    while let Some((word, rest)) = args.first().and_then(|arg| arg.split_once(':')).map(|(a, b)| (a.to_string(), b.to_string())) {
        if word == "eye" {
            let at: Vec<f32> = rest.split(',').map(|n| n.parse().expect("six numbers, in meters")).collect();
            eye = Some(Camera3::look(vec3(at[0], at[1], at[2]) * M, vec3(at[3], at[4], at[5]) * M).angle(0.86).near(0.05 * M));
            args.remove(0);
            continue;
        }
        if word != "size" {
            break;
        }
        let (w, h) = rest.split_once('x').expect("a size, as 1920x1080");
        size = (w.parse().expect("a width"), h.parse().expect("a height"));
        args.remove(0);
    }
    let script = Script::parse_for::<World>(&args[0]).unwrap_or_else(|error| panic!("{error:?}"));
    let run = Run::<World>::new(1, Tuning::default(), script);
    let mut runner = run.runner();
    let frames: Vec<u64> = match args[2].strip_prefix("every:") {
        Some(each) => (0..=run.end()).step_by(each.parse().expect("a number")).collect(),
        None => args[2..].iter().map(|at| at.parse().expect("a frame")).collect(),
    };
    let assets = Assets::of::<World>().unwrap_or_else(|errors| panic!("{:.1500}", format!("{errors:?}")));
    let (device, queue) = headless().expect("a GPU, or one made of software");
    let mut gpu = Renderer::new(&device, &queue, gpu::FORMAT, assets);
    gpu.scenes_at_most(World::SCENE_DRAW_MAX);
    for frame in frames {
        runner.run_to(frame);
        let mut d = DrawList::new();
        match eye {
            Some(eye) => {
                d.clear(Color::rgb(0, 0, 0));
                mole::draw::seen(&mut d, runner.state(), eye);
            }
            None => runner.state().draw(&mut d),
        }
        d.name_marks(&engine::buttons::Names::begin(World::ACTIONS, Device::Keyboard));
        let quarters = (size.0 * 4 / World::CANVAS_SIZE.0).max(4);
        let d = d.scaled(quarters).unwrap_or_else(|| panic!("no window can enlarge {:?}", d.first_unscaled().map(|command| &command.op)));
        let canvas = (World::CANVAS_SIZE.0 * quarters / 4, World::CANVAS_SIZE.1 * quarters / 4);
        let parts = split(&d).unwrap_or_else(|why| panic!("the CPU draws it: {why}"));
        let mut encoder = device.create_command_encoder(&Default::default());
        gpu.draw(&mut encoder, &parts, assets, canvas, size, 4);
        queue.submit([encoder.finish()]);
        gpu.read_back().expect("a frame was drawn").write_png(&format!("{}_{frame:05}.png", args[1]), 1).expect("the picture is written");
    }
}
