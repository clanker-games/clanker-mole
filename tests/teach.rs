//! What a newcomer is told: once each, while it is true, and never again until he asks.

use engine::prelude::*;
use harness::read_save;
use mole::night::{Scene, Spot};
use mole::place::{M, Place};
use mole::rules::Bar;
use mole::teach::{How, Teach};
use mole::{Begin, Tuning, World, words};

use crate::player::{Kind, Player};

const ALL: [How; 10] = [How::Look, How::Case, How::Quiet, How::Gauge, How::Watch, How::Dig, How::Wrath, How::Crippled, How::Exhausted, How::Despair];

/// Plays until `falls` runs are over, and gives each lesson that showed, in order, with the
/// times that the eye went to his tunnel.
fn told(kind: Kind, seed: u64, teach: Teach, falls: u32) -> (Vec<How>, u32) {
    let mut world = World::new(seed, Tuning { teach, begin: Begin::Night, ..Tuning::default() });
    let mut player = Player::new(kind, seed);
    // He reads what he is told before he presses.
    player.reads = 1.5;
    let (mut all, mut now, mut tunnels, mut was) = (Vec::new(), None, 0, world.scene);
    while world.kept.falls < falls {
        let input = player.input(&world);
        world.step(&input, &mut Vec::new());
        let lesson = world.lesson().filter(|lesson| lesson.time > 1.1).map(|lesson| lesson.how);
        if lesson != now && let Some(how) = lesson && !all.contains(&(world.kept.falls, how)) {
            all.push((world.kept.falls, how));
        }
        now = lesson;
        tunnels += u32::from(world.scene == Scene::Tunnel && was != Scene::Tunnel);
        was = world.scene;
    }
    (all.into_iter().map(|(_, how)| how).collect(), tunnels)
}

#[test]
fn each_thing_is_told_once_and_all_again_only_when_asked() {
    let mut seen = Vec::new();
    for (kind, seed) in [(Kind::Gentle, 1), (Kind::Digger, 5), (Kind::Careful, 4), (Kind::Any, 3)] {
        let (all, tunnels) = told(kind, seed, Teach::Once, 2);
        assert_eq!(tunnels, 1, "{kind:?}");
        for how in &all {
            assert_eq!(all.iter().filter(|one| *one == how).count(), 1, "{kind:?} is told {how:?} again: {all:?}");
        }
        seen.extend(all);
    }
    for how in [How::Look, How::Case, How::Quiet, How::Gauge, How::Watch, How::Dig] {
        assert!(seen.contains(&how), "nobody was told {how:?}: {seen:?}");
    }
    let (all, tunnels) = told(Kind::Gentle, 1, Teach::Always, 2);
    assert!(tunnels == 2 && all.iter().filter(|how| **how == How::Case).count() == 2, "{tunnels} {all:?}");
    assert_eq!(told(Kind::Gentle, 1, Teach::Never, 1), (Vec::new(), 0));
}

#[test]
fn the_menu_brings_it_all_back() {
    let mut world = World::new(1, Tuning { begin: Begin::Night, ..Tuning::default() });
    world.learns("case");
    world.kept.heard.push("numb".into());
    assert!(world.knows("case"));
    world.step(&Input::NONE.holding(mole::TEACH), &mut Vec::new());
    assert!(!world.knows("case"));
    // What the handler has said is a part of the story, and stays said.
    assert!(world.kept.heard.contains(&"numb".to_string()));
}

/// Where his tunnel's mouth is on the picture, if it is on it.
fn mouth(world: &World) -> Option<Vec2> {
    let (w, h) = (World::CANVAS_SIZE.0 as f32, World::CANVAS_SIZE.1 as f32);
    world.camera().project(vec3(0.0, 0.0, 1.0) * M, World::CANVAS_SIZE).filter(|at| (0.0..w).contains(&at.x) && (0.0..h).contains(&at.y))
}

#[test]
fn the_eye_goes_to_his_tunnel_the_first_time_he_is_home_with_hours_to_spend() {
    let mut world = World::new(1, Tuning { begin: Begin::Night, ..Tuning::default() });
    world.case_on = false;
    world.enters(Scene::Free);
    let (mut saw, mut steps) = (0, 0);
    while !(saw > 0 && world.scene == Scene::Free) {
        world.step(&Input::NONE, &mut Vec::new());
        saw += u32::from(mouth(&world).is_some());
        steps += 1;
        assert!(steps < 900, "it never came back: {:?}", world.scene);
    }
    assert!(saw > 180, "it was seen for {saw} steps");
    assert_eq!(mouth(&world), None, "the eye is back at the mouth itself");
    // It has its name until he has been to it, and is said to be behind him.
    assert!(world.tags().iter().any(|tag| tag.spot == Spot::Face));
    // And whoever turns the view sees it, as he sees every corner.
    let half = (std::f32::consts::PI / world.tuning.look_speed) as i16;
    world.step(&Input { look: (half, 0), ..Input::NONE }, &mut Vec::new());
    assert!(mouth(&world).is_some());
}

#[test]
fn what_he_has_used_has_no_name_any_more() {
    let mut world = World::new(1, Tuning { begin: Begin::Night, ..Tuning::default() });
    world.case_on = false;
    world.learns("tunnel");
    world.enters(Scene::Free);
    let named = |world: &World, spot: Spot| world.tags().iter().any(|tag| tag.spot == spot);
    world.man.put(Place::Den, vec2(-0.4, -2.0), 0.0);
    for spot in [Spot::Face, Spot::Stove, Spot::Crate, Spot::Bench, Spot::Bed] {
        assert!(named(&world, spot), "{spot:?}");
        world.uses(spot);
        assert!(!named(&world, spot), "{spot:?}");
    }
}

/// The words give a few of the rules' numbers: a rule that is tuned must change its line too.
#[test]
fn the_words_say_what_the_rules_do() {
    let r = Tuning::default().rules;
    let says = |how: How, number: String| assert!(words::how(how).1.contains(&number), "{how:?} does not say {number}: {}", words::how(how).1);
    says(How::Wrath, format!("at {} or less", r.wrath_ends));
    says(How::Crippled, format!("down to {}", r.crippled_ends));
    says(How::Exhausted, format!("down to {}", r.exhausted_ends));
    says(How::Despair, format!("down to {}", r.despair_ends));
    assert_eq!((r.nights, r.way_up, r.despair_nights), (7, 5.0, 4), "\"Seven nights\", \"five hours of digging\" and \"four nights\" are words");
    let mut names: Vec<&str> = ALL.into_iter().map(|how| words::how(how).0).collect();
    names.dedup();
    assert_eq!(names.len(), ALL.len());
}

/// A save of the version before any of this, by one who had played three nights and is in wrath.
#[test]
fn a_save_from_before_loads_and_he_is_told_from_there_on() {
    let save = read_save::<World>(include_str!("data/save_before_lessons.json")).expect("it is a save");
    let mut world = World::load(1, Tuning::default(), &save).expect("it loads");
    assert_eq!(world.run.night, 3);
    assert!(!world.knows("case"));
    assert!(Bar::ALL.into_iter().all(|bar| world.run.bar(bar) <= 24));
    for _ in 0..600 {
        world.step(&Input::NONE, &mut Vec::new());
    }
    world.check_invariants().expect("it holds");
}
