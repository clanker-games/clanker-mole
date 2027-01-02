# The fight test

`cargo fight` opens it. It is there to find out one thing before a bigger city is built round it: **is fighting from behind his shoulder fun enough to do for a whole story?** It is a program of its own beside the first playable, with its own numbers in `fight.toml`, and `cargo play` is what it was.

## What it is

One street, two men, and three left arms to try against them. The view is behind him and goes with the mouse or the right stick.

| | Keys and mouse | Gamepad |
|---|---|---|
| Walk, look | WASD, mouse | left stick, right stick |
| Claw | left button | RT |
| Block | right button | LT |
| His left arm | Q | RB |
| Dodge | Space | A |
| Go under, and up again | F | B |
| Run | Shift | press the left stick |
| The card that changes his arm, his bars, who comes and how hard | Tab | Y |
| Again | R | X |

- **Timing is the base.** A blow is shown before it comes, by how he draws back and by a star: yellow can be blocked, red has to be dodged. A block at the last moment, or a dodge that it just misses, leaves him open, and the next claw tears him.
- **Three things beat each other.** Claws beat a man who draws back or stands there, a raised guard beats claws and answers them, and his left arm beats a raised guard.
- **The left arm is what he does, not how much.** His own hand takes a man by the collar: claw him, let the other one hit him, throw him into the other one, a wall or a crate. The hook is long, tears a weapon out of a hand or a guard down, and pulls a man where the stick points, but it blocks worse. The metal hand is held back and let go: it goes through a guard and nothing stops it, and a perfect block with it crushes the weapon, but it is slow and heavy.
- **Under the street, and up with a man's legs.** It takes a third of his breath and a sixth of his fatigue, and leaves the man stuck to his belt.
- **Breath** is what stops him doing all of it at once.

## The bars

Each has a good side. The card sets them, and `bars` in `fight.toml` says how much each does.

- **Anger** hits harder and steadies him, and more comes through a block. Full, it is wrath: no blocking, nothing stops him, and it passes.
- **Wounds** are his life. The worse they are, the longer the moment for a perfect block and the harder the answer after it, and the slower he is.
- **Fatigue** is dead weight behind a throw, a pull and the fist, and less breath and a shorter dodge.
- **Gloom** numbs him, so a blow hardly stops him, and his breath comes back slowly.

Suspicion isn't in it, and nothing on the screen names it.

## Who was asked

The owner played it on 2027-01-01: "fighting feels good", with the balance and some simple combos for later, and the walking sound "aweful", which was made again the same day and not heard since. Beside him there are players made of code, in `tests/fighter`, who see a star a fifth to a third of a second after it is there. `cargo run -q --release --example fight_odds -- 200 full` has each fight 200 times. With his own hand, against both: one who only presses claw wins none, one who hides behind his guard none, one who is slow and wrong one time in four 72 in a hundred, one who watches 97. A fight takes them about half a minute. `tests/fight.rs` holds the fight to about that.

`--example fight_film` writes the pictures of any such fight as the window draws it.

`--example fight_mix` writes what one sounds like, and `feet:1` says when each foot comes down. A whole step of his is heard, a foot that goes less than 55 cm only scuffs, and one under 18 cm is silent, `src/steps.rs`: before that, all 250 times a foot came down in half a minute sounded alike.

## What it leaves out

Saves, a way in from the game, more than one street, fighting in the tunnels, parts other than the left arm, and any more enemies.
