//! The menu Esc opens (`menu.rs`, the engine's A201): a screen in his den.

use engine::prelude::*;
use mole::letters::read;
use mole::night::Scene;
use mole::place::{BY_HATCH, Place};
use mole::{Begin, Tuning, World, menu};

/// A title, and a note under the rows with whether it warns.
type Says = (&'static str, Option<(&'static str, bool)>);

const SAYS: [Says; 4] = [
    ("Paused", None),
    ("Settings", Some(("Unsaved play is lost", true))),
    ("Paused by player 2 of 8", Some(("Saved", false))),
    ("The match goes on", None),
];

/// He stands in the street on the first night, with nothing to choose.
fn out() -> World {
    let mut world = World::new(3, Tuning { begin: Begin::Night, ..Tuning::default() });
    world.case_on = false;
    world.man.put(Place::Street, BY_HATCH, 0.0);
    world.enters(Scene::Free);
    world
}

fn drawn(world: &World, view: &MenuView) -> DrawList {
    let mut d = DrawList::new();
    world.draw_menu(0, view, &mut d);
    d
}

fn rows(count: usize, says: Says) -> MenuView {
    let words = (0..count)
        .map(|row| match row {
            1 => ("Effects".to_string(), Some("off".to_string())),
            2 => ("Sound".to_string(), Some("100%".to_string())),
            _ => ("Explain it all again".to_string(), None),
        })
        .collect();
    menu_view(&World::MENU.rows.unwrap(), says.0, words, count - 1, says.1.map(|(note, warns)| (note.to_string(), warns)))
}

#[test]
fn every_word_has_its_place_with_any_number_of_rows() {
    let mut world = out();
    world.kept.falls = 122;
    for count in 1..=8 {
        for says in SAYS {
            let view = rows(count, says);
            let d = drawn(&world, &view);
            d.check_vectors().unwrap();
            assert!(d.scaled(8).is_some(), "a window would draw it in the canvas's pixels");
            let lines = read(&d, "menu");
            // Over the rows, one row, under them, or a paper.
            let mut places = vec![Rect::new(menu::PICTURE.x, menu::PICTURE.y, menu::PICTURE.w, 66.0), menu::LINE];
            places.extend(menu::NOTES);
            places.extend(view.rows.iter().map(|row| Rect::new(row.at[0], row.at[1], row.at[2], row.at[3])));
            for (k, line) in lines.iter().enumerate() {
                assert!(places.iter().any(|place| place.contains_rect(line.on)), "{count} rows, {}: {line:?}", says.0);
                for other in &lines[..k] {
                    assert!(!line.on.overlaps(other.on), "{line:?} lies on {other:?}");
                }
            }
            let has = |words: &str| lines.iter().any(|line| line.text == words);
            assert!(has(&says.0.to_uppercase()) && has("123"), "{lines:?}");
            assert!(count < 2 || has("Effects") && has("< off >"), "{lines:?}");
            assert!(says.1.is_none_or(|(note, _)| has(note)), "{lines:?}");
        }
    }
}

/// The night, its hours and the clock are those in the corner as he plays.
#[test]
fn the_notes_say_what_the_corner_says() {
    let mut world = out();
    world.run.night = 3;
    for left in 0..=world.tuning.rules.hours {
        world.run.hours = left;
        let mut d = DrawList::new();
        world.draw(&mut d);
        let corner = read(&d, "hud");
        let clock = menu::clock(&world).unwrap();
        for words in ["Night 3", &clock] {
            assert!(corner.iter().any(|line| line.text == words), "{words}: {corner:?}");
        }
        let notes = [("Night", "3".to_string()), ("Man", "1".to_string()), ("Hours left", left.to_string())];
        assert_eq!(menu::notes(&world), notes);
    }
}

/// Before the gauge the picture has no night and no hours, and nor has the menu.
#[test]
fn a_new_game_says_only_which_man_he_is() {
    let world = World::new(3, Tuning::default());
    assert_eq!(menu::notes(&world), [("Man", "1".to_string())]);
    assert_eq!(menu::clock(&world), None);
}

/// No bar, and nothing of how near they are, by the owner's word: whatever these are, the
/// menu is the same to the last line.
#[test]
fn it_tells_nothing_of_his_bars_nor_of_what_they_suspect() {
    let mut world = out();
    let view = menu_of(&world, 0, false).unwrap();
    let before = drawn(&world, &view);
    for much in [0, 5, 12, 19] {
        world.run.sus = much;
        (world.run.anger, world.run.wounds, world.run.fatigue, world.run.gloom) = (much, much, much, much);
        world.shown = world.bars();
        world.wondered = 3;
        assert!(drawn(&world, &view).commands() == before.commands(), "it shows {much}");
    }
}

/// Nothing of the frame under it shows, where he could read a bar at home.
#[test]
fn it_covers_the_picture() {
    let world = out();
    let view = menu_of(&world, 0, false).unwrap();
    let assets = engine::assets::Assets::of::<World>().unwrap();
    let over = |ground: Color| {
        let mut d = DrawList::new();
        d.clear(ground);
        world.draw_menu(0, &view, &mut d);
        rasterize_at(&d, assets, World::CANVAS_SIZE, Overlay::Off)
    };
    let (dark, light) = (over(Color::BLACK), over(Color::WHITE));
    for (x, y) in (0..360).flat_map(|y| (0..640).map(move |x| (x, y))) {
        assert_eq!(dark.pixel(x, y), light.pixel(x, y), "{x},{y} is open");
    }
}

/// The menu with eight rows and a warning, written to `out/menu_8.png`.
#[test]
#[ignore = "it writes a picture"]
fn menu_shot() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("out");
    std::fs::create_dir_all(&dir).expect("out");
    let assets = engine::assets::Assets::of::<World>().unwrap();
    for (name, count, says) in [("menu_8", 8, SAYS[1]), ("menu_5", 5, SAYS[2])] {
        let d = drawn(&out(), &rows(count, says)).scaled(8).unwrap();
        rasterize_at(&d, assets, (1280, 720), Overlay::Off).to_image().write_png(dir.join(format!("{name}.png")), 1).expect("a png");
    }
}
