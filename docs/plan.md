# The first playable

It answers one question: does the player hesitate before pressing the button? Two smaller ones come with it. Can you tell they're on to you, when no number says so? When he falls, do you start again?

## What is in it

- The push: the tram, the lever, the tape of the yard, the foreman, the gauge.
- Seven nights with a case each, in this order: the boy, the locked doors, the ward, the informer, the bakery, the tape, the gallows.
- The four bars, 0 to 24, which show what each button does to them before it is pressed, and what each does to the picture as it fills: faces go with anger, red comes with wounds, the edges close with fatigue, color goes with gloom.
- Suspicion, 0 to 20, which has no bar and no number. The street shows it: people nod, then they stop talking as you come near, then the cameras turn after you, then two men wait at your hatch.
- What to do with the hours that are left: watch the cameras, sit among them, sit by the stove, dig, sleep.
- One tunnel. After 5 hours it comes up at the far end of the street, after 13 it meets the wall of the Works.
- One short fight, against one man.
- Eleven things that can stay for the next man, one of three after each run, three at most.

## What it leaves out

The parts, the other districts, the center, the Digger and the Miner, and whatever scrap buys. Scrap is counted and buys nothing yet.

## The rules

`src/rules.rs` is the plan's scripted runs line for line, and `tests/data/nights.txt` holds 240 of those runs, which `tests/rules.rs` plays again. `scripts/rules/trace.py FOLDER` writes that file from the folder that holds `sim.py` and `first_playable.py`.

One number is the game's own: he begins with 1 scrap, where the plan begins with 0, or the kind button of the first night would be shut.
