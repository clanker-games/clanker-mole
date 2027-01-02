# The house

`cargo house` opens it: Number 9 on the street, from Edda's room upstairs to the coal cellar, the hole behind it, his den, and the ladder up to the pavement, with no cut anywhere. One man stands in the cellar. It is there to find out one thing before more buildings are made that way: **do the eye, the floors and the fight work indoors?** It is a program of its own beside `cargo play` and `cargo fight`, and both of those are what they were.

Everything is on the buttons of the fight test, `docs/fight.md`, and **E**, or LB on a gamepad, is the ladder. Doors open by themselves. **R** begins again in Edda's room. After he goes down, a claw begins at the foot of the cellar's stairs.

## How it is made

- **The plan.** `scripts/art/nine.py` has the heights, the walls, the stairs and the furniture once, and draws the rooms from them. `export.py` writes the same numbers to `src/house/plan.rs`: `FLOORS`, where the middle of a man can be, `AIRS` and `SLABS`, where the eye and a thrown man can be, and `BLOCKS`, what stands on a floor. A wall moved in the one is moved in the other.
- **Floors over floors.** Every question to the ground takes the height it is asked at, `src/house/ground.rs`. The fight asks `Site`, `src/fight/site.rs`, which is the street as it always was, or the house. `Fight::leads` finds the way round a corner or over the stairs, for the man in the cellar and for the walkers of the tests.
- **The street and the den** are drawn in two halves: what both have, and what is there only with the house shut or only with it open, `STREET_SHUT` and `STREET_OPEN`. The game and the fight test draw the shut one.
- **The eye**, `src/house/eye.rs`, never goes into a wall, which a test holds at every place and every way he can look. In a small room it comes nearer, in a door it goes to the middle of him and lower, with a wall at his back it goes round to a side of him, and on stairs it looks along them. How far back it stands in each room is in `house.toml`.
- **The lamps** shine through walls, and the engine lights 32 at a time, so only those of the rooms that can be seen from where the eye is are lit: `House::looks`.

## What the fight has of its own in here

His moves and theirs, the times and the harm are `fight.toml`'s. Only these are different: the man waits for his turn a little nearer, `ring` in `house.toml`, nobody digs through boards or tiles, and the one in the cellar stands at his post until he sees or hears somebody. From behind his back one gets quite near, if one walks. Then he comes after him, up to Edda's room too.

## What is rough

- On the ladder the eye is close behind his back, and for a moment all there is to see is his hat and the rungs.
- Right after a door onto the small landing upstairs the eye is near him too.
- A pipe drawn back over a head can go through a beam.
- Edda isn't in her room, and the other doors of the house stay shut.

## How it is checked

`tests/house.rs`: every stair and door both ways, walking and running, with no jump of the eye over 80 cm in a step; twelve minutes of buttons at random from three places, after which he must still find his way to the den; the eye at every floor and each way he can look; 24 fights by a player who watches, who has to win 20, and 8 by one who only presses claw, who may win two.

`cargo run -q --release --example house_film -- out/h/a down each:20 size:640x360` writes the pictures of a walk, and `-- out/h/a at:-8.9,6.9,3.6,-150` one of a place.
