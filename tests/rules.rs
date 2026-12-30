//! The rules against the plan's scripted runs: `tests/data/nights.txt` is what `sim.py`
//! played, night by night, with every roll of its dice, and these rules have to come to
//! the same bars each dawn.

use mole::Tuning;
use mole::rules::{Blows, End, Gear, Run, Slot, Upgrade, Vice};

fn upgrade(name: &str) -> Upgrade {
    let own = |up: &Upgrade| format!("{up:?}").to_lowercase() == name;
    Upgrade::ALL.into_iter().find(own).unwrap_or_else(|| panic!("no upgrade {name}"))
}

fn named<T: std::fmt::Debug + Copy>(all: &[T], name: &str) -> T {
    *all.iter().find(|one| format!("{one:?}").to_lowercase() == name).unwrap_or_else(|| panic!("no {name}"))
}

fn stands(run: &Run) -> String {
    let on = |on: bool| u8::from(on);
    format!(
        "{} {} {} {} {} {} {} {} {} {}{}{} {}",
        run.anger, run.wounds, run.fatigue, run.gloom, run.sus, run.scrap, run.full, run.dug, run.wrath, on(run.exhausted), on(run.despair), on(run.crippled),
        if run.parts.is_empty() { "-".into() } else { run.parts.iter().map(|part| format!("{part:?}").to_lowercase()).collect::<Vec<_>>().join(",") }
    )
}

#[test]
fn the_nights_of_the_scripted_runs_come_out_the_same() {
    let tuning = Tuning::default();
    let mut rules = tuning.rules.clone();
    // Ours alone: the scripted runs began with none.
    rules.scrap0 = 0;
    // The scripted runs dig on from there, to the center of the Works.
    rules.wall = 999.0;
    let (mut nights, mut runs) = (0, 0);
    let mut run = Run::new(&rules, &[]);
    let mut past = false;
    for (at, line) in include_str!("data/nights.txt").lines().enumerate().skip(1) {
        if let Some(ups) = line.strip_prefix("run ") {
            let ups: Vec<Upgrade> = ups.split(',').filter(|up| *up != "-").map(upgrade).collect();
            run = Run::new(&rules, &ups);
            (runs, past) = (runs + 1, false);
            continue;
        }
        if past {
            continue;
        }
        let (did, dawn) = line.split_once(" = ").expect("a night");
        let words: Vec<(&str, &str)> = did.split(' ').skip(1).filter_map(|word| word.split_once(':')).collect();
        let of = |name: &str| words.iter().find(|(own, _)| *own == name).map(|(_, value)| *value);
        let yes = |name: &str| of(name) == Some("1");
        run.begins(&rules, yes("repents"), of("eyes").map_or(1, |eyes| eyes.parse().expect("0, 1 or 2")));
        let mut won = true;
        // What happens to his body, in its order, before the night's case.
        let mut fitted = false;
        for &(word, what) in &words {
            match word {
                "fit" => run.fits(&rules, named(&Slot::ALL, what)),
                "strap" => {
                    let gear = named(&Gear::ALL, what);
                    assert!(run.can_strap(&rules, gear), "line {}: {what}", at + 1);
                    run.straps(&rules, gear);
                }
                "hurt" => {
                    assert!(run.is_hurt_tonight(&rules), "line {}", at + 1);
                    run.is_hurt(&rules, named(&Slot::ALL, what));
                    fitted = true;
                }
                "sold" => {
                    assert!(run.is_offered(&rules), "line {}", at + 1);
                    run.sells(&rules, named(&Slot::ALL, what));
                    fitted = true;
                }
                _ => {}
            }
        }
        // One that comes where there is nothing already has no word of its own.
        if !fitted && run.is_hurt_tonight(&rules) && run.empty.is_some() {
            run.is_hurt(&rules, Slot::Hand);
        }
        if run.end.is_none() {
            assert!(!yes("stand") || run.can_stand_in(&rules), "line {}", at + 1);
            run.limps(&rules, yes("stand"));
        }
        if run.end.is_none() && yes("sleeps") {
            run.sleeps_through(&rules);
        }
        let mut dice: Vec<f32> = Vec::new();
        if let Some(choice) = of("choose") {
            let choice: Vec<&str> = choice.split(':').collect();
            let options = run.options(&rules, &tuning.cases[run.cases], &tuning.brutal);
            let mut chance = of("fight").map_or(Vec::new(), |rolls| rolls.split(',').filter_map(|roll| roll.parse::<f32>().ok()).collect()).into_iter();
            let o = options.iter().find(|o| o.id == choice[0]).unwrap_or_else(|| panic!("line {}: no {}", at + 1, choice[0]));
            // The scripted runs have the upgrade's 1 off apart from the button.
            let reads = format!("{}:{}:{}:{}", o.anger, o.hours, o.fatigue, o.sus);
            assert_eq!(reads, choice[1..].join(":"), "line {}: {}", at + 1, o.id);
            assert_eq!(o.shut, None, "line {}: {}", at + 1, o.id);
            if run.chooses(&rules, o, || chance.next().unwrap_or(1.0)) == Blows::Fight {
                won = chance.next().expect("a roll for the fight") < run.wins(&rules);
                run.fought(&rules, won);
            }
        }
        if run.end.is_none() {
            dice = of("after").map_or(Vec::new(), |rolls| rolls.split(',').filter_map(|roll| roll.parse().ok()).collect());
            let watched = of("watched") == Some("1");
            if watched {
                run.watches(&rules, dice.remove(0));
            }
            if yes("shows_face") {
                run.sits_among(&rules);
            }
            match of("vice") {
                Some("-") => run.goes_without(&rules),
                Some(vice) => run.has_one(&rules, Vice::ALL.into_iter().find(|own| format!("{own:?}").to_lowercase() == vice).expect("one of the four")),
                None => {}
            }
            if yes("stays_home") {
                run.stays_home(&rules);
            }
            for _ in 0..of("rest").map_or(0, |hours| hours.parse().expect("hours")) {
                run.rests(&rules);
            }
            for _ in 0..of("dig").map_or(0, |hours| hours.parse().expect("hours")) {
                run.digs(&rules);
            }
        }
        if run.end.is_none() {
            let mut dice = dice.into_iter();
            run.dawns(&rules, || dice.next().expect("a roll for each"));
        }
        nights += 1;
        match dawn.strip_prefix("end ") {
            // Out by the center of the Works.
            Some("out") => past = true,
            Some(end) => {
                let ends = match run.end {
                    Some(End::Found) => "found",
                    Some(End::Wrath) => "wrath",
                    Some(End::Despair) => "despair",
                    Some(End::Dead) => "dead",
                    _ => "none",
                };
                assert_eq!(ends, end.trim_end_matches(" stands"), "line {}: won {won}", at + 1);
            }
            None => assert_eq!(stands(&run), dawn.trim_end_matches(" stands"), "line {}", at + 1),
        }
    }
    assert!(nights > 2000 && runs == 400, "{nights} nights of {runs} runs");
}

#[test]
fn a_night_always_has_a_button_that_is_open() {
    let tuning = Tuning::default();
    for (wrath, exhausted, crippled) in [(0, false, false), (1, false, false), (0, true, false), (1, true, true), (0, false, true)] {
        for (k, case) in tuning.cases.iter().enumerate() {
            let mut run = Run::new(&tuning.rules, &[]);
            (run.wrath, run.exhausted, run.crippled) = (wrath, exhausted, crippled);
            run.scrap = 0;
            run.begins(&tuning.rules, false, 1);
            let options = run.options(&tuning.rules, case, &tuning.brutal);
            assert!(options.iter().any(|o| o.shut.is_none()), "case {k}");
let kind = |o: &&mole::rules::Shown| o.tone == mole::rules::Tone::Kind && o.shut.is_none();
            assert!(wrath == 0 || options.iter().find(kind).is_none(), "case {k}");
        }
    }
}
