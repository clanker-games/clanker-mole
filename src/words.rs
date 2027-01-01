//! Everything the game says, and how each of the six cases is staged: who stands where,
//! and from where it is seen. The numbers of the buttons are in `tuning.toml`.

use engine::prelude::*;

use crate::folk::{Way, Who};
use crate::night::Spot;
use crate::place::{Place, north};
use crate::teach::How;
use crate::rules::{Bar, End, Gear, Place as Holds, Shown, Shut, Slot, Tone, Upgrade, Vice, Why};

pub struct Said {
    pub id: &'static str,
    /// On the button, after he pressed it, and what came of it, well and badly.
    pub button: &'static str,
    pub after: &'static str,
    pub well: &'static str,
    pub badly: &'static str,
}

/// One of a case's people: who, where, the way they face, and what they do.
pub type Cast = (Who, Vec2, f32, Way);

pub struct Staged {
    pub id: &'static str,
    pub name: &'static str,
    /// Where to go, over the picture until he is there.
    pub job: &'static str,
    pub place: Place,
    pub spot: Vec2,
    /// Where he stands while he chooses, and the way he faces.
    pub him: (Vec2, f32),
    /// The eye, and what it looks at, for the choice; and the camera that sees what came of it.
    pub shot: (Vec3, Vec3),
    pub lens: (Vec3, Vec3),
    pub cast: &'static [Cast],
    /// Those there when it went well, and badly.
    pub well: &'static [Cast],
    pub badly: &'static [Cast],
    pub tells: &'static [&'static str],
    pub said: &'static [Said],
}

const SOUTH: f32 = std::f32::consts::FRAC_PI_2;
const WEST: f32 = std::f32::consts::PI;
const NORTH: f32 = -std::f32::consts::FRAC_PI_2;

const fn at(x: f32, north: f32, up: f32) -> Vec3 {
    vec3(x, -north, up)
}

pub const CASES: [Staged; 6] = [
    Staged {
        id: "boy",
        name: "The boy",
        job: "Somebody is at your hatch. Climb up and see.",
        place: Place::Street,
        spot: north(-4.5, 3.2),
        him: (north(-4.35, 1.9), NORTH + 0.2),
        shot: (at(-2.3, 1.0, 1.7), at(-4.5, 2.75, 1.05)),
        lens: (at(-1.2, 6.4, 3.6), at(-4.6, 2.6, 0.6)),
        cast: &[(Who::Boy, north(-4.3, 3.45), SOUTH - 0.1, Way::Plain)],
        well: &[(Who::Boy, north(-5.6, 3.9), 0.2, Way::Slumps), (Who::Baker, north(-5.1, 2.6), 2.0, Way::Waits)],
        badly: &[(Who::Guard, north(-4.4, 3.9), 2.4, Way::Waits), (Who::Guard, north(-5.2, 2.9), -0.9, Way::Plain)],
        tells: &["A street boy has followed you home.", "He heard your handler on the radio. He knows what you are."],
        said: &[
            Said {
                id: "scare",
                button: "Call him a thief and a liar, so nobody believes him",
                after: "You say it loudly, and the whole street hears. He looks at you once and runs.",
                well: "Nobody believed the boy. He sleeps in a doorway now.",
                badly: "They took the boy for a thief. Nobody has seen him since.",
            },
            Said {
                id: "feed",
                button: "Feed him, and trust him",
                after: "He eats the whole loaf, and says he can keep a secret.",
                well: "They asked the boy about you. He lied, and he lied well.",
                badly: "The boy talked, for a warm coat. You can hardly blame him.",
            },
            Said {
                id: "wall",
                button: "Say nothing, and wall up the way he came in",
                after: "Brick by brick, with your own hands. He watches from across the road.",
                well: "The bricks hold. Nobody asks about them.",
                badly: "The boy told a friend about a man with claws.",
            },
        ],
    },
    Staged {
        id: "doors",
        name: "The locked doors",
        job: "The Works wants you at the house with the chained door.",
        place: Place::Street,
        spot: north(5.2, -4.9),
        him: (north(4.5, -4.2), 0.55),
        shot: (at(2.5, -5.4, 1.75), at(5.5, -4.55, 1.2)),
        lens: (at(1.2, -1.6, 3.8), at(5.8, -5.4, 0.8)),
        cast: &[(Who::Foreman, north(5.75, -4.35), WEST + 0.2, Way::Waits), (Who::Woman, north(6.0, -5.15), WEST - 0.3, Way::Bound)],
        well: &[(Who::Woman, north(5.6, -5.0), WEST, Way::Talks), (Who::Docker, north(4.9, -5.6), 0.7, Way::Talks)],
        badly: &[(Who::Woman, north(5.8, -6.6), WEST, Way::Slumps), (Who::Guard, north(5.0, -4.6), 0.4, Way::Waits)],
        tells: &["The Works locks this house at night, so nobody leaves owing rent.", "The house next to it burned last week."],
        said: &[
            Said {
                id: "ledger",
                button: "Burn the rent book: the families stay, and four clerks lose their jobs",
                after: "It burns for a long time. It was a thick book.",
                well: "The families stayed. The clerks found work at the docks.",
                badly: "The clerks were blamed for the book. One is in a cell.",
            },
            Said {
                id: "money",
                button: "Keep the doors locked, and take what they pay for it",
                after: "The chain stays on. Behind it a child counts the links out loud.",
                well: "No fire. Not this month.",
                badly: "There was a fire. The chain was still on.",
            },
            Said {
                id: "cut",
                button: "Cut every lock: two families are thrown out by noon",
                after: "Nine locks. Your claws are blunt by the last one.",
                well: "The two families found a cellar, and they share it.",
                badly: "The two families sleep in the rain now.",
            },
        ],
    },
    Staged {
        id: "ward",
        name: "The ward",
        job: "The Works wants you at the switch box, past the chained door.",
        place: Place::Street,
        spot: north(5.3, -8.4),
        him: (north(4.7, -8.0), 0.55),
        shot: (at(2.3, -6.7, 1.75), at(5.3, -7.9, 1.2)),
        lens: (at(1.6, -5.2, 3.6), at(6.0, -9.0, 1.0)),
        cast: &[(Who::Guard, north(5.5, -7.5), 2.2, Way::Waits)],
        well: &[(Who::Woman, north(5.2, -8.6), 2.8, Way::Plain), (Who::Clerk, north(5.3, -9.7), -1.2, Way::Talks)],
        badly: &[(Who::Woman, north(5.7, -8.0), WEST, Way::Slumps), (Who::Guard, north(4.9, -8.9), -0.7, Way::Plain)],
        tells: &["The Works wants the hospital's power tonight.", "Some of that power keeps people on the ward breathing."],
        said: &[
            Said {
                id: "cams",
                button: "Give up your watch room's power: your cameras go dark for two nights",
                after: "Your screens die one by one. Across the city, the ward stays lit.",
                well: "The ward got through the night. A nurse asks who to thank.",
                badly: "They want to know why your screens were dark.",
            },
            Said {
                id: "shelter",
                button: "Cut the heat to the night shelter instead",
                after: "Down the road a row of warm windows goes dark.",
                well: "They burned the benches, and slept in one heap. Everyone woke up.",
                badly: "It was a very cold night. Not everyone woke up.",
            },
            Said {
                id: "cut",
                button: "Throw the switch, as ordered, and hope nobody is on a machine",
                after: "The ward goes dark. You count to ten, and then you walk.",
                well: "Nobody was on a machine. This time.",
                badly: "Somebody was on a machine.",
            },
        ],
    },
    Staged {
        id: "informer",
        name: "The informer",
        job: "A clerk is waiting under the lamp, past the valve shop.",
        place: Place::Street,
        spot: north(4.7, 15.6),
        him: (north(4.0, 14.6), -0.75),
        shot: (at(1.9, 14.4, 1.75), at(4.7, 15.3, 1.15)),
        lens: (at(1.0, 12.4, 3.8), at(5.2, 16.0, 0.8)),
        cast: &[(Who::Clerk, north(5.05, 15.9), 2.5, Way::Smokes)],
        well: &[(Who::Clerk, north(5.0, 16.0), 2.6, Way::Plain), (Who::Boy, north(5.5, 15.4), 2.9, Way::Plain)],
        badly: &[(Who::Boy, north(5.2, 15.7), 2.6, Way::Bound), (Who::Guard, north(4.4, 16.4), 0.9, Way::Waits)],
        tells: &["This clerk sells names to the Works, because the police have his son.", "He doesn't know yet that one of the names is yours."],
        said: &[
            Said {
                id: "warn",
                button: "Warn everyone on his list: his son pays for it",
                after: "Eleven doors. By the last one they are already packing.",
                well: "Everyone on the list got out. The police grew tired of the son.",
                badly: "Everyone on the list got out. The son did not.",
            },
            Said {
                id: "stop",
                button: "Make sure he never talks again",
                after: "You tell the Works that he was their mole. They are pleased with you.",
                well: "There is a new clerk at his desk.",
                badly: "His son stands at the gate every evening and asks for him.",
            },
            Said {
                id: "false",
                button: "Feed him the name of a man who is already dying",
                after: "He writes it down with care. His hand is shaking.",
                well: "The man died in his own bed, before they came.",
                badly: "They came for the dying man. They were not gentle.",
            },
        ],
    },
    Staged {
        id: "bakery",
        name: "The bakery",
        job: "The street has fallen in at the bakery, under the bread sign.",
        place: Place::Street,
        spot: north(-3.9, -5.9),
        him: (north(-3.7, -5.0), 2.2),
        shot: (at(-2.3, -3.6, 1.95), at(-4.6, -6.5, 0.8)),
        lens: (at(-0.6, -2.6, 3.8), at(-5.0, -6.8, 0.5)),
        cast: &[(Who::Baker, north(-4.7, -8.1), -1.9, Way::Talks), (Who::Guard, north(-3.6, -8.0), -2.2, Way::Waits)],
        well: &[(Who::Baker, north(-5.7, -5.2), 0.2, Way::Talks), (Who::Woman, north(-4.4, -5.0), 2.6, Way::Talks)],
        badly: &[(Who::Baker, north(-5.9, -5.0), 0.5, Way::Slumps), (Who::Guard, north(-3.7, -5.4), 2.6, Way::Waits)],
        tells: &["A Works tunnel has fallen in under the bakery, with people in it.", "The Works says there is no tunnel here."],
        said: &[
            Said {
                id: "dig",
                button: "Dig them out with your own hands",
                after: "You dig in front of everyone, until somebody down there takes hold of your hand.",
                well: "Four came out. They will bake again on Friday.",
                badly: "Four came out. The fifth had stopped answering.",
            },
            Said {
                id: "tip",
                button: "Phone it in without a name, and hope help is quick",
                after: "You don't give a name. The line stays quiet for a while.",
                well: "Help was quick. The baker lost only the oven.",
                badly: "Help came in the morning.",
            },
            Said {
                id: "seal",
                button: "Seal it, as you're told, before anyone looks down",
                after: "You push the stones in. The knocking goes on for a while.",
                well: "Nobody has looked down there.",
                badly: "They dug there later. There were marks on the inside of the stones.",
            },
        ],
    },
    Staged {
        id: "gallows",
        name: "The gallows",
        job: "They want everyone at the gate of the Works, up the street.",
        place: Place::Street,
        spot: north(0.0, 23.4),
        him: (north(-0.4, 23.6), NORTH),
        shot: (at(-1.9, 21.6, 1.7), at(0.7, 27.5, 2.15)),
        lens: (at(4.6, 21.0, 4.0), at(0.0, 27.4, 1.6)),
        cast: &[(Who::Prisoner, north(0.0, 27.6), SOUTH, Way::Bound), (Who::Guard, north(1.15, 27.4), SOUTH, Way::Waits), (Who::Foreman, north(2.6, 24.9), SOUTH + 0.6, Way::Waits)],
        well: &[],
        badly: &[],
        tells: &["The Works has caught its mole. He hangs at dawn.", "He is innocent, because the mole is you."],
        said: &[
            Said {
                id: "confess",
                button: "Leave proof that the mole is still out there: he lives, and the hunt starts again",
                after: "You leave your claw marks on the gate, where nobody can miss them.",
                well: "",
                badly: "",
            },
            Said {
                id: "break",
                button: "Break him out: a guard takes the blame",
                after: "It was a cheap lock. He runs, and a guard's keys are gone.",
                well: "",
                badly: "",
            },
            Said {
                id: "hang",
                button: "Let him hang",
                after: "You stand in the front row. He looks along the faces, and stops at yours.",
                well: "",
                badly: "",
            },
        ],
    },
];

pub const BRUTAL: Said = Said {
    id: "brutal",
    button: "Settle it with your claws",
    after: "It takes a minute. You don't remember all of it.",
    well: "Nobody saw anything. Nobody ever does.",
    badly: "They found what you left behind.",
};

pub fn case(id: &str) -> &'static Staged {
    CASES.iter().find(|case| case.id == id).unwrap_or(&CASES[0])
}

impl Staged {
    pub fn said(&self, id: &str) -> &'static Said {
        self.said.iter().find(|said| said.id == id).unwrap_or(&BRUTAL)
    }
}

/// What a button says of cover, in place of any number.
pub fn cover(o: &Shown) -> &'static str {
    match o.tone {
        _ if o.why.contains(&Why::Unseen) => "Nobody will notice.",
        Tone::Harsh => "They'll like this.",
        Tone::Cold => "Someone may talk.",
        Tone::Kind => "This will be noticed.",
        Tone::Brutal => "Nobody will dare to talk.",
    }
}

pub fn fight(risk: f32, near: bool) -> &'static str {
    match (risk * 100.0).round() as i32 {
        0 => "",
        100.. => "A fight you will win.",
        _ if near => "Your tunnel is near if it comes to a fight.",
        1..=29 => "Some risk of a fight.",
        30..=49 => "A fair risk of a fight.",
        50..=69 => "Even odds of a fight.",
        _ => "Most likely a fight.",
    }
}

/// The great job.
pub const GREAT: &[&str] = &["The Works wants its great shaft through by morning.", "Every mole man goes down. You go where the roof is worst.", "It runs along your own tunnel. What you dig tonight counts."];
/// Hour after hour of it.
pub const DEEP: [&str; 5] = ["Hold {use} to dig. Five hours.", "Dust comes out of the roof.", "The props are creaking.", "Somebody behind you has stopped digging.", "Somebody shouts your name."];
pub const UNDER_ROCK: &[&str] = &["Then it's dark.", "You hear them dig. You hear one of them say your name, and another tell him to stop.", "They get most of you out."];
pub const UNDER_NOTHING: &[&str] = &["Then it's dark.", "The rock comes down where there is nothing left to break.", "This time they send for the doctor at once."];
pub const DOCTOR: &[&str] = &["The Works sends its doctor to your den.", "\"A man with a piece missing does a piece of the work,\" he says.", "Nobody asks you."];
pub const BUYER: &str = "A man in a clean coat is waiting in your den. He buys parts.";
pub const NOT_SOLD: &str = "Everyone sells in the end. Good night.";
pub const SOLD: &str = "He wraps it in a clean cloth, and pays.";
pub const BARE: &str = "Every night is an hour shorter.";

pub const HAUNTED: &str = "Five jobs, and not one kind thing. You see their faces when you lie down.";
pub const LANDED: &str = "You're calmer now, and all that you didn't feel comes down on you at once.";
pub const NUMB: &str = "You're so angry that you hardly feel anything else. It waits for you.";
/// How closely they watch tonight: not at all, or twice over.
pub const EYES: [&str; 2] = ["The cameras hang their heads. Nobody is at the screens tonight.", "Every red light in the street is on. Tonight they watch everything."];

/// A place on him: its name at the bench, and as it is.
pub fn slot(slot: Slot) -> (&'static str, &'static str) {
    match slot {
        Slot::Hand => ("Hands", "Two hands, all claw."),
        Slot::Legs => ("Legs", "Two legs, a man's."),
        Slot::Heart => ("Heart", "Your own. It's a big one, for a mole."),
        Slot::Eye => ("Eyes", "Two small ones. They were never good."),
    }
}

/// What the buyer asks for.
pub fn own(slot: Slot) -> &'static str {
    match slot {
        Slot::Hand => "Your left arm",
        Slot::Legs => "Your right leg",
        Slot::Heart => "Your heart",
        Slot::Eye => "Your left eye",
    }
}

/// What is in a place, for the bench.
pub fn holds(at: Slot, holds: Holds) -> &'static str {
    match holds {
        Holds::Own => slot(at).1,
        Holds::Wears(worn) => gear(worn).0,
        Holds::Bare => "Nothing. The Works will send its doctor.",
        Holds::StandIn => stand_in(at).0,
        Holds::Bionic => bionic(at).0,
    }
}

/// As it is lost.
pub fn lost(slot: Slot) -> (&'static str, &'static str) {
    match slot {
        Slot::Hand => ("YOUR LEFT ARM IS GONE", "They have pinned up your sleeve."),
        Slot::Legs => ("YOUR RIGHT LEG IS GONE", "Somebody has left you a crutch."),
        Slot::Heart => ("YOUR HEART IS RUINED", "It still beats, now and then. You can hear it skip."),
        Slot::Eye => ("YOUR LEFT EYE IS GONE", "Half of everything is dark, and stays dark."),
    }
}

/// What it means to miss it.
pub fn lack(slot: Slot) -> &'static str {
    match slot {
        Slot::Hand => "You dig half as fast, tire more, and lose more fights.",
        Slot::Legs => "Every job costs 2 more fatigue, and an hour more unless it's a cruel one.",
        Slot::Heart => "A day's sleep takes off 4 less fatigue.",
        Slot::Eye => "Watching the screens no longer helps how things turn out.",
    }
}

/// The cheap thing: its name, what it does, and once he has it.
pub fn stand_in(slot: Slot) -> (&'static str, &'static str, &'static str) {
    match slot {
        Slot::Hand => ("A hook", "Half the trouble, and 1 more fatigue a night.", "It holds a lamp, and not much else. +1 fatigue every night you wear it."),
        Slot::Legs => ("A peg leg", "Half the trouble, 1 more fatigue a night, and people hear you coming.", "You can hear yourself coming. So can they. +1 fatigue every night you wear it."),
        Slot::Heart => ("Hand bellows", "Half the trouble, and 1 more fatigue a night.", "You squeeze it in time with your steps, and try not to lose count. +1 fatigue every night you wear it."),
        Slot::Eye => ("A glass marble", "Half the trouble, and 1 more fatigue a night.", "It was some child's. It looks the other way. +1 fatigue every night you wear it."),
    }
}

/// What is put there for good: its name, what it does, and once it is in.
pub fn bionic(slot: Slot) -> (&'static str, &'static str, &'static str) {
    match slot {
        Slot::Hand => ("A full robot hand", "It digs three times as fast and wins more fights, but kindness calms you less.", "It closes before you tell it to."),
        Slot::Legs => ("Metal legs", "No job is too far on foot now, and you outrun half of your fights.", "They never get tired. The rest of you does."),
        Slot::Heart => ("A pump heart", "A day's sleep takes off 6 more fatigue.", "It doesn't skip. It doesn't race for anybody, either."),
        Slot::Eye => ("A camera eye", "You watch the screens in no time, and what you watch never goes badly. A good mood no longer calms you by itself.", "It has a small red light in it. Now you're one of theirs."),
    }
}

/// What he straps on.
pub fn gear(gear: Gear) -> (&'static str, &'static str) {
    match gear {
        Gear::Claws => ("Steel claws", "Dig three hours in a night and a fourth comes free. Better in a fight. A kind man with claws gets noticed a little more."),
        Gear::Gloves => ("Thick gloves", "A cruel choice costs 1 less anger."),
        Gear::Braces => ("Knee braces", "The first 3 hours of digging in a night cost 1 less fatigue each."),
        Gear::Soles => ("Soft soles", "When you look away or go around them, you get noticed less."),
        Gear::Vest => ("A warm vest", "A day's sleep takes off 2 more fatigue."),
        Gear::Lens => ("A lens", "What you watch goes badly half as often."),
    }
}

/// Why a button costs what it does tonight, on the button and then in full.
pub fn why(why: Why) -> (&'static str, &'static str) {
    match why {
        Why::Heat => ("they ask for worse", "They ask for worse now, so a cruel job costs more anger."),
        Why::Used => ("used to it", "Used to it: after one cruel night, the next weighs less."),
        Why::Numb => ("numb", "Numb: this angry, you feel half of it. The rest waits until you calm down."),
        Why::Restless => ("restless", "Restless: after a good night, the next good deed does less for you."),
        Why::Worn => ("worn out", "You're worn out, so kindness calms you less."),
        Why::Gloomy => ("gloomy", "You're gloomy, so kindness calms you less."),
        Why::Despair => ("despair", "Despair: you feel nothing, either way."),
        Why::OnFoot => ("on foot", "On foot: with no tunnel yet, you walk there and back."),
        Why::Unseen => ("your papers", "Your papers are good. The first kind choice goes unnoticed."),
        Why::Breath => ("a deep breath", "A deep breath takes off 1 more."),
        Why::Drill => ("metal hand", "The metal hand is no good at kindness: it calms you less."),
        Why::Leg => ("on one leg", "On one leg everything out there takes more out of you."),
        Why::NoEyes => ("nobody looks", "Nobody is at the screens tonight. Whatever you do, nobody sees."),
        Why::Eyes => ("they watch", "Every screen is manned tonight. Whatever you do counts twice."),
    }
}

pub fn shut(shut: Shut) -> &'static str {
    match shut {
        Shut::Hours => "Not enough of the night is left.",
        Shut::Scrap => "You have no scrap to pay for it.",
        Shut::Wrath => "Not in this mood. Kindness is gone.",
        Shut::Weak => "You're too weak for this tonight.",
    }
}

pub fn bar(bar: Bar) -> (&'static str, &'static str) {
    match bar {
        Bar::Anger => ("anger", "Anger. When it's full, only cruelty is left. Three nights of that, and you're lost."),
        Bar::Wounds => ("wounds", "Wounds. When they're full, one more kills you."),
        Bar::Fatigue => ("fatigue", "Fatigue. When it's full, you lose hours of every night."),
        Bar::Gloom => ("gloom", "Gloom. When it's full, kindness does nothing for you."),
    }
}

/// How he feels it outside, where he can't read the bar, that it is nearly full.
pub fn nearly(bar: Bar) -> &'static str {
    match bar {
        Bar::Anger => "Your jaw is tight. Your anger is nearly full.",
        Bar::Wounds => "You're bleeding again. Your wounds are nearly full.",
        Bar::Fatigue => "Your legs drag. Your fatigue is nearly full.",
        Bar::Gloom => "Every lamp looks dull. Your gloom is nearly full.",
    }
}

/// What a bar has turned into, for as long as it lasts.
pub fn turned(bar: Bar) -> (&'static str, &'static str) {
    match bar {
        Bar::Anger => ("WRATH", "Kind choices are gone, and you win every fight."),
        Bar::Wounds => ("CRIPPLED", "You can't dig, and one more wound kills you."),
        Bar::Fatigue => ("EXHAUSTED", "Two hours of every night are gone."),
        Bar::Gloom => ("DESPAIR", "Kindness no longer calms you. Looking away costs you nothing."),
    }
}

pub fn upgrade(up: Upgrade) -> (&'static str, &'static str) {
    match up {
        Upgrade::Shovel => ("The old shovel", "Dig three hours in one night, and the fourth is free."),
        Upgrade::Breath => ("A deep breath", "Calming choices and evenings at home take off 1 more anger."),
        Upgrade::Lamp => ("A better lamp", "An evening at home lifts 2 more gloom."),
        Upgrade::Face => ("A known face", "An evening among them takes 1 hour, not 2."),
        Upgrade::Stove => ("A hotter stove", "Every other evening at home takes 1 hour, not 2."),
        Upgrade::Reel => ("A spare reel", "What you watch never goes badly."),
        Upgrade::Sleeper => ("A sound sleeper", "A day's sleep takes off 2 more fatigue."),
        Upgrade::Cool => ("Cool blood", "Wrath gives you two more nights to come back."),
        Upgrade::Start => ("A head start", "Your tunnel starts half dug."),
        Upgrade::Papers => ("Good papers", "Your first kind choice goes unnoticed."),
        Upgrade::Paper => ("A slow editor", "They start to look closer one night later."),
    }
}

pub const INTRO: [&[&str]; 2] = [
    &["The Works runs this city from below.", "It makes mole men, to dig for it.", "You are one of them."],
    &["You are also a spy. Last night you copied a number off a screen.", "The Works knows it has a spy. It thinks it's Edda, the old watchman.", "Edda strung a wire to your den, so you wouldn't have to eat alone."],
];

/// What each line says, the Works' and Edda's.
pub const CALLS: [(&str, [&str; 2]); 2] = [
    ("The Works' line", ["The roof's down behind the gate. Three men under it, your kind.", "You're the nearest hands I've got, and I'm writing down who comes."]),
    ("Edda's wire", ["There's men at my door with lamps. They say I copied down a number.", "I never did. Will you come?"]),
];
pub const LIFTS: [&str; 2] = ["{use} Lift the Works' line", "{use} Lift Edda's wire"];
pub const RINGS: [&str; 3] = ["Both phones are ringing. Lift one.", "The other one is still ringing.", ""];
pub const BOTH: [&str; 2] = ["Both keep ringing.", "You have time for one."];
pub const GO: [&str; 2] = ["Go to the gate", "Go to Edda"];

/// At the gate, by how many are out.
pub const UNDER: [&str; 4] = ["Three men are under the rock. Dig.", "One is out. Two to go.", "Two are out. One to go.", "All three are out, and alive."];
pub const COUNTED: &str = "Good lad. That's you accounted for.";
/// At the hut, once the man with the lamp is down.
pub const STOOL: &str = "Edda finishes it with the stool.";
pub const WORTH: [&str; 2] = ["They'll hang this on me now.", "Whoever he is, I hope he was worth it."];

/// The way home, by which call he took.
pub const HOME: [&[&str]; 2] = [
    &["You walk home with rock dust in your fur.", "Edda's wire has stopped ringing.", "The screens are still on."],
    &["You take Edda down through your den, and out of the city before it gets light.", "The Works' line has stopped ringing.", "The screens are still on."],
];
/// What the cameras saw of the other call: two pictures.
pub const MISSED: [[&str; 2]; 2] = [
    ["Edda waited by the wire, until two men took it away.", "At the door, Edda looks up into the camera."],
    ["Three lamps shine under the rock at the gate.", "They go out one at a time."],
];
/// And the tape, wound back: how each call began.
pub const TAPE: [[&str; 2]; 2] = [
    ["You wind the tape back. The foreman looks at his watch, and nods.", "They knock the props out themselves."],
    ["In the same minute, a Works man holds the wire to Edda's ear.", "Both calls were theirs."],
];
pub const CAUGHT: &str = "We only wanted to see which way you'd run.";
pub const CLAWS: [&str; 2] = ["The foreman is walking home alone.", "He hums."];
pub const CLAWS_BUTTONS: [(&str, &str); 3] = [("Let him go home", "No."), ("Tell someone", "Who?"), ("Settle it with your claws", "")];

pub const MORNING: [&str; 3] = ["Nobody saw.", "In the morning the Works thanks you", "Its doctor wires a small gauge in behind your ear, as he does for every man they trust."];
/// What it thanks him for, by which call he took.
pub const THANKS: [&str; 2] = ["for coming.", "for trying to catch Edda."];

pub const GAUGE_LAST: &str = "Each choice tells you what it does to the bars. You only read them at home, by the screens. Outside, you feel it when one is nearly full.";
pub const RADIO_FIRST: [&str; 2] = ["You're doing well. Just a little more.", "Seven nights. Do what they ask, and stay hidden. They look for their spy among the kind ones."];
pub const RADIO_HARSH: &str = "Don't tell me who it was. Tell me what was in the room.";
pub const RADIO_BACK: &str = "How many nights did it last? Did you still take orders?";
pub const RADIO_NEXT: &str = "You're doing well. Just a little more.";

pub const SORRY: [&str; 2] = ["Wrath.", "You could give this whole night to the people you hurt."];
pub const SORRY_BUTTONS: [(&str, &str); 2] = [("Spend the night making it up to them", "The whole night. They'll wonder where you were."), ("Go out as you are", "The night goes on, and so does the wrath.")];
pub const TIRED: [&str; 2] = ["You can't stand up straight.", "You could sleep this whole night through. It will go on without you."];
pub const TIRED_BUTTONS: [(&str, &str); 2] = [("Sleep the night through", "The whole night."), ("Go out anyway", "Four hours is all you have in you.")];

pub const PAPER_WATCH: (&str, &str) = ("WORKS DOUBLES ITS WATCH", "They look closer from tonight. Anything but a cruel job gets noticed more.");
pub const PAPER_DEAR: (&str, &str) = ("WORKS ASKS MORE OF ITS MEN", "They ask for worse from tonight. A cruel job costs 4 more anger.");

pub fn end(end: End, last: Option<&str>, wall: bool, way_up: bool) -> Vec<&'static str> {
    match end {
        End::Found => vec!["They come for you politely, two at a time.", "They take you below.", "Upstairs, another one is already being told what to say."],
        End::Wrath => vec!["Nobody could tell you from the others now.", "You have become exactly what the Works made you for."],
        End::Despair => vec!["You stop going up.", "The city goes on without you."],
        End::Dead => vec!["One wound too many.", "By morning the rain has washed the street."],
        End::Stands => {
            let mut lines = vec!["Seven nights, and they still don't know."];
            lines.push(match last {
                Some("hang") => "A man hanged for being you.",
                Some("break") => "A man is free because of you, and a guard sits in his cell.",
                Some("confess") => "The man lives, and they are looking for you again.",
                Some("brutal") => "Nobody hanged at the gate. What you did there was worse.",
                _ => "You slept through the last one. You hear he went quietly.",
            });
            if wall {
                lines.push("Your tunnel ends at the wall of the Works. You can hear machines on the other side.");
            } else if way_up {
                lines.push("Your tunnel reaches the end of the street. The Works is further on.");
            }
            lines
        }
    }
}

/// What he notices, once for each step nearer that they come. Nothing says it in a number.
pub const WONDER: [&str; 3] = ["They stop talking when you come near.", "The camera on the wall turns after you.", "Two men are waiting by your hatch. One more slip, and they come in."];

/// The crate by his desk: what it is about, by how used to it he is.
pub const CRATE: &str = "Something to help";
pub fn habit(habit: i32, hooked: i32) -> [&'static str; 2] {
    match hooked - habit {
        n if n <= 0 => ["You need it now. A night without is worse.", "It takes off less each time, and your evenings are grayer."],
        1 => ["One more, and you'll need it.", "It takes off less each time. Three nights without, and you want it less."],
        _ if habit > 0 => ["One a night. It takes off a little less each time.", "Three nights without, and you want it less."],
        _ => ["One a night. It helps at once, and costs you later.", ""],
    }
}

/// Each of the four: its button, what it costs later, and what is said as he has it.
pub fn vice(vice: Vice) -> (&'static str, &'static str, &'static str) {
    match vice {
        Vice::Smoke => ("A cigarette", "Your wounds won't heal by day.", "The first one tastes like the end of a shift."),
        Vice::Drink => ("A drink", "Tomorrow you're tired, and you can't read what things cost.", "It burns, and then it doesn't."),
        Vice::Coffee => ("Coffee", "Tomorrow night it all comes back.", "Black, cold, and older than the paper."),
        Vice::Worms => ("Live worms", "One more hour tonight. Somebody may see your mouth.", "They're warm. The half of you that isn't a man is glad."),
    }
}

/// What the day after says of it.
pub fn after(vice: Vice) -> &'static str {
    match vice {
        Vice::Smoke => "You cough all day, and nothing heals.",
        Vice::Drink => "Your head is full of wool. Tonight the numbers will swim.",
        Vice::Coffee => "You lie awake. Tonight it all comes back.",
        Vice::Worms => "You can still taste them.",
    }
}
pub const WITHOUT: &str = "You went without, and you felt every hour of it.";
pub const SWIMS: &str = "You drank last night. The numbers swim.";

// ---- what a newcomer is told, once

/// Each line, with the name it is remembered by.
pub fn how(how: How) -> (&'static str, &'static str) {
    match how {
        How::Look => ("look", "The yellow mark is where you're wanted. {hurry} to hurry."),
        How::Case => ("case", "Every choice spends hours, the lamps at the top right, and moves your bars. The last line on it is what the Works will make of it."),
        How::Quiet => ("quiet", "They've begun to wonder about you. A cruel job settles them, and so does an evening at the table by your hatch."),
        How::High => ("high", "Don't let a bar fill up. The stove brings down anger and gloom, sleep brings down fatigue, and the crate has something for each."),
        How::Watch => ("watch", "Something you did is about to come out. An hour at the screens tonight, and it goes badly less often."),
        How::Dig => ("dig", "After five hours of digging it comes up at the far end of the street. Every job is nearer then, and you can slip away from a fight."),
        How::Wrath => ("wrath", "Only one thing ends this: a night given to the people you hurt that leaves your anger at 6 or less."),
        How::Crippled => ("crippled", "You're crippled until your wounds are down to 14. Live worms help, and so does sleep, if you aren't worn out."),
        How::Exhausted => ("exhausted", "You're exhausted until your fatigue is down to 12. Sleep and coffee take it off."),
        How::Despair => ("despair", "Get your gloom down to 16, or after four nights you stop going up. The stove helps, and so does a drink."),
    }
}

/// The name of a thing he can use, as it shows until he has.
pub fn tag(spot: Spot) -> &'static str {
    match spot {
        Spot::Face => "Your tunnel",
        Spot::Chair => "The screens",
        Spot::Stove => "The stove",
        Spot::Crate => "Something to help",
        Spot::Bench => "The bench",
        Spot::Bed => "Your bed",
        Spot::Gin => "Cards and gin",
        Spot::Hatch => "The hatch",
        _ => "",
    }
}

pub const GO_HOME: &str = "That's done. Go home, down the hatch.";
pub const SPEND: &str = "Spend them as you like, and then sleep.";
/// The handler, as his tunnel is shown to him.
pub const RADIO_TUNNEL: &str = "How far does your tunnel go now? Keep at it. I'd like to know what they have behind that wall.";

/// What would have helped, the first time that it ends this way.
pub fn end_hint(end: End) -> Option<(&'static str, &'static str)> {
    Some(match end {
        End::Found => ("end_found", "A kind choice gets you noticed. A cruel one, or an evening of cards and gin, and they wonder less."),
        End::Wrath => ("end_wrath", "Kind choices, the stove and a cigarette bring anger down. Once it's full, only a night of making it up to people does."),
        End::Despair => ("end_despair", "Kind choices, the stove and a drink bring gloom down."),
        End::Dead => ("end_dead", "Sleep heals wounds if you aren't worn out, and so do live worms. Full wounds and one more kill you."),
        End::Stands => return None,
    })
}

pub const NEXT: &[&str] = &["The Works makes another one.", "The operation finds him, and he is ready to talk.", "He wakes up in the same den."];
