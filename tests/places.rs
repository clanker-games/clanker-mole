//! Where he is put is where he can walk on from.

use engine::prelude::*;
use mole::calls::AT_PHONES;
use mole::flesh::AT_BENCH;
use mole::night::{BED, CRATE, GIN, STOOL};
use mole::place::{BY_DRAIN, BY_HATCH, LADDER, Place};
use mole::{den, words};

#[test]
fn he_can_walk_on_from_wherever_he_is_put() {
    let mut far = Vec::new();
    let mut spots = vec![
        ("by the hatch", Place::Street, BY_HATCH, 0.05),
        ("by the drain", Place::Street, BY_DRAIN, 0.05),
        ("at the Works' phone", Place::Den, AT_PHONES[0], 0.05),
        ("at Edda's wire", Place::Den, AT_PHONES[1], 0.05),
        ("at the gin", Place::Street, GIN, 1.2),
        ("at the ladder", Place::Den, LADDER, 0.05),
        ("at the bed", Place::Den, BED, 0.9),
        ("at the stove", Place::Den, STOOL, 0.9),
        ("at the crate", Place::Den, CRATE, 0.9),
        ("at the bench", Place::Den, AT_BENCH, 0.1),
        ("at the chair", Place::Den, den::CHAIR, 0.9),
    ];
    for case in &words::CASES {
        spots.push((case.id, case.place, case.spot, 1.2));
        spots.push((case.id, case.place, case.him.0, 0.7));
    }
    for (name, place, at, room) in spots {
        let near = place.nearest(at, 3.0);
        if near.distance(at) > room {
            far.push(format!("{name}: {at:?}, and the nearest open ground is {near:?}, {:.2} m off", near.distance(at)));
        }
    }
    assert!(far.is_empty(), "{}", far.join("\n"));
}
