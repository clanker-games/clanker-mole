# Mole

A 3D game on Clanker Engine, a Rust engine made for AI agents: everything is code or plain data, and every frame can be run, read, drawn and checked headless. He is half mole, half man, and a spy in the Works: seven nights, a choice each, four bars, and a street that slowly stops talking to him. `docs/plan.md` says what this piece is for.

## Tools

- Clanker Engine, at `../clanker-engine`, used by path. Its guide, `../clanker-engine/docs/guide.md`, is how to make a game with it: read it first. The reference docs it links, and the source of its crates, are there too. Nothing else in that repository is about making a game.
- `cargo sim`, `cargo play` and `cargo ship`, the engine's tools for this game, in `tools/`.
- Rust 1.99.0, pinned by `rust-toolchain.toml`.
- No other crates in the game: a test fails if `[dependencies]` holds anything but `engine`, `serde` and, for a game with rigid bodies, the engine's `physics`, which the guide's "Rigid bodies" adds.

## The project

- The canvas is 640×360, and the window draws both the world and the letters at its own size. `SCENE_DRAW_MAX` in `src/lib.rs` would hold the world to a coarser one: it was 640×360 until the owner played it and asked for more.
- The rules count in meters, x to the east and y to the **south**, z up; `place::north(x, n)` turns a place of the art, which counts north, into one of the game. A scene has 32 units to a meter, `place::M`. Seconds are seconds.
- The game steps at a fixed 60 Hz. Frame 0 is the state after `new`, frame N the state after N steps.
- `src/lib.rs` is the `World` and its cameras, `night.rs` which screen is up and what the buttons do on it, `rules.rs` the plan's rules with no picture, `words.rs` every word and how each case is staged, `hud.rs` what is drawn over the picture, `street.rs`, `den.rs` and `draw.rs` the places, `man.rs` and `moves.rs` the Lodger, `steps.rs` what each foot of his sounds like, `teach.rs` what a newcomer is told, `folk.rs` everyone else, `brawl.rs` the fight. `tuning.toml` holds every number, the six cases among them. `flesh.rs` is what happens to his body: the great job, the empty places, the buyer, the doctor and the bench.
- `src/rules.rs` is `sim.py` of the plan line for line, and `tests/rules.rs` holds it to 400 of its runs. Change a rule in the plan first, write `tests/data/nights.txt` again with `scripts/rules/trace.py FOLDER`, then change it here.
- `src/art.rs`, `assets/*.mesh`, `palette.txt` and `surfaces.txt` are written by `python scripts/art/export.py`, `src/letters/courier.rs` by `scripts/letters.py`. Never edit them by hand.
- The bars show at home alone, by the owner's word, `bars` in `tuning.toml`, and costs show plainly except after a drink, `World::shows`.
- What a newcomer is told is `teach.rs`, with its words in `words.rs`: each line once, when it first matters, and a name over each thing in the den until he has used it. What he knows is kept in `Kept::heard` under `how:`, so an old save loads. `teach` in `tuning.toml` is `once`, `always` or `never`, and the menu's row "Explain it all again" brings it back. `--example tour -- careful 4 out/t begin:night taught:1` looks at each line, and `round:1` round the den.
- Outside, a bar that is nearly full is named once, in a line, `World::warns`. It used to click until it went down, which the owner could not stand: let nothing repeat.
- The street's music is `assets/music_street.wav`, written by `python scripts/music.py`, which needs numpy, until the owner puts a track in its place. The rain is dull and quiet by the owner's word: `cargo sim sound rain` has half of it under 310 Hz, and it was a hiss with half over 2,600.
- Nobody here can hear: `--example fight_mix -- watches 5 out/m/a` writes a fight as the window mixes it and says how often each sound plays. The owner has called four sounds bad, and each was a short one with a hiss or a click that played over and over as loud as the first time: the rain, the gauge's click, and both steps. So give what repeats its body from 180 to 1,400 Hz, several versions, and less level the more often it plays, and hold a blow's `thump` under half of its energy, or it's heard on no small speaker.
- The menu Esc opens is `menu.rs`, a screen in his den, which the owner picked on 2026-12-31 (the engine's A201), and `menu/picture.rs` the still on its glass. It says which man this is, the night and its hours, and never a bar or how near they are: `tests/menu.rs` holds it to that. One `d.circle` in it and the window draws all of it in the canvas's pixels.
- Suspicion has no bar and no number, by the owner's word. Never show one: the street says it, `World::wonder`.
- Walking is WASD or the left stick, looking the mouse or the right stick, and the rest the game's own actions, `World::ACTIONS`: `use`, `hurry`, `swipe`, `block`, `shove`. Name one in a text as `{use}`, never as a key.
- To look at screens, `cargo run -q --release --example tour -- careful 4 out/t/a reads:2` has one of the players of `tests/player` play and writes each screen as the window draws it. `cases:1`, `watches:1` and `street:1` look at each case, each camera and the street as it grows wary, and `flesh:1` at everything that can happen to his body. `--example film` does it for a script of buttons.
- A game in 3D, one whose `draw` opens a `d.scene(camera)`, sets `const GPU_SCENE: bool = true;` in its `impl Game` with its first scene, so the window draws it on the GPU, sharper and several times faster. A test in `tests/world.rs` fails without it. Put layers, lights and blends before the scene, since one after it sends the frame back to the CPU. `sim` and its screenshots are the CPU's either way, and F3 in the window says which drew. "Scenes" in the guide has the rest.
- Any other key, a letter say, and a gamepad's shoulders, triggers and right stick reach the game only as actions of its own, `Game::ACTIONS`: `Action::new("ult", "Ultimate").key(Bind::Q).pad(Bind::PadRB)`, read with `input.held(ULT)` and named in text as `{ult}`. The player rebinds them in the menu's `Controls`, so never write a key's name in the game's text where a mark names it. No mark names the arrows, the mouse or a gamepad's sticks: write those as words, `arrows` or `the left stick`. Scripts hold one by its name, `ult:10`. "Actions" in the guide has the rest.
- `src/fight/` and `src/moves/fight.rs` are the fight test, `cargo fight`, a `Game` of its own with its numbers in `fight.toml`; `docs/fight.md` says what it is to find out. It uses the street, the men and the letters of the first playable and changes nothing there. `him.rs` is what he does, `foe.rs` what the two of them do and whose turn it is, `bench.rs` the card Tab opens. After a change of a number run `cargo run -q --release --example fight_odds -- 200 full`, and look at it with `--example fight_film -- watches 5 out/f/a arm:hook`: `tests/fight.rs` holds who wins.
- `src/house/` is one house with floors over floors, `cargo house`, a `Game` of its own round the same `Fight`, with its numbers in `house.toml`; `docs/house.md` says how it is made. `plan.rs` is written by `scripts/art/export.py` from `scripts/art/nine.py`, never by hand. What the fight asks of the ground goes through `Site`, `src/fight/site.rs`, so the street stays as it is: after a change there, `fight_odds` must print what it printed before. After a change to a room or the eye look at it with `--example house_film -- out/h/a down each:20 size:640x360`.
- `tests/dependencies.rs` checks the dependencies, `tests/world.rs` the assets, every screen and the saves, `tests/plays.rs` whole runs by five kinds of player, and `tests/walks.rs` his feet. The files of `tests/` are modules of one program, so a new one adds its line to `tests/main.rs`; a test fails if it does not.
- `Cargo.toml` pins the engine's commit in `[workspace.metadata.engine] rev`, and `.github/workflows/ship.yml` builds the game on GitHub for Windows, Linux and the browser from it.
- `NOTES.md` is what changed for the players, which each release carries and the launcher and the games page show: a draft under `# Next`, then each release's notes, newest first. The guide's "Release notes" has its shape.
- A game with achievements lists them in `Game::ACHIEVEMENTS` and says which hold in `Game::achievements` (A206). `cargo ship achievements` writes their words to `achievements.json`, which each release carries for the launcher: run it after a change of the list and commit the file, or `cargo ship` fails. Never rename or drop one that was released, since players have it under its name. The guide's "Achievements" has the rest.

## Working rules

- Change only this folder. The engine is read-only.
- Check the engine's API against its guide and source, not memory.
- Ground drawn by `ground` lines starts from one main tone that covers about three quarters of each kind, as the guide's "Ground" shows: `JOO` or `JOa`, not `JO`, which splits it half and half and reads as camouflage.
- Write tests with the code. A feature without a headless test is not finished.
- Keep tool output short by default, because it lands in an agent's context. Write full dumps to files.
- `cargo test` and `cargo lint` both pass when the work is done. While working, run the tests of what you changed, `cargo test world::` for `tests/world.rs`, and the whole of them once at the end.
- Keep `cargo test` quick, since every session waits for it. When it takes over about a minute, or one test over 10 s, find what is slow before adding more: "Tests that stay fast" in the guide has how to time them and what is usually the cause.
- Stage files by name and never throw away changes that are not yours: another session may be working here. `.claude/settings.json` denies the commands that would, `git add -A` and `git reset --hard` among them, and the reads of the owner's sign-in tokens.
- A change a player would notice adds its line under `# Next` in `NOTES.md`, in the player's words, in the commit that makes it. Before a release is tagged, `cargo ship notes TAG` makes the draft that tag's notes: commit it, then tag. It stops if the engine here is not the one the game pins, and says what to do.

## Environment

- Windows 11. The default shell is PowerShell.
- The folder is a git repository on branch `main`.

## Commands

- `cargo test`: every test of the game. `cargo test world::` runs those of `tests/world.rs`.
- `cargo lint`: clippy on the game and its tools with warnings as errors. It enforces the bans that keep game code deterministic.
- `cargo sim run --input "right:40 right+a:20"`: run a script headless. It prints the frames and the hash, and writes the state, the events and the replay in `out/sim`. `--get PATH` prints one field of the end state, `--events all` the events.
- `cargo sim run --input "right:40" --shot end`: the same with a ×2 PNG of the end frame in `out/sim`. `--sheet every:10` puts up to 16 frames on one sheet, and `--pick X,Y` names every draw command that wrote that pixel.
- `cargo play`: the window, to play. R resets, F12 bookmarks the frame on screen, Esc quits. It applies edits to `tuning.toml` and the asset files as they are saved. An agent that opens it gives it `--out out/test/NAME`.
- Saving: when the game first saves, set `const SLOTS: u32 = 3;` and give `fn summary`, so the shipped player opens on a title screen with `Continue`, `New game`, `Load` and `Delete` (the engine's A147, "Save slots and the title screen" in its guide); a signed-in player's slots 1 to 3 are then kept in the cloud too, with no code of the game's (A188, "Saves in the cloud").
- `cargo sim assets` draws every sprite and map on one sheet, `cargo sim sound NAME` writes a sound as a WAV and a picture and `cargo sim sound --page` a page for the owner to hear and judge every sound on, `cargo sim check` and `cargo sim fuzz` check runs, and `cargo sim search` finds input that reaches a goal. `cargo sim run --help` lists every flag, and the guide has the rest.
- `cargo fight`: the fight test in its window, with the same flags as `cargo play`. It applies edits to `fight.toml` as they are saved.
- `cargo house`: Number 9 in its window, with the same flags. It applies edits to `house.toml` as they are saved.
- `cargo ship`: the game for people without Rust, in `out/ship`: a zip for this machine and a zip of the web page for itch.io. `cargo ship serve` plays the web page on localhost, and `cargo ship pin` pins the engine's commit for CI. The guide's "Shipping" has the rest.
- `python ../clanker-engine/scripts/sound_pick.py "a big dog barking once" --animal dog`: an animal's sound, cut from the engine's library of recordings that are free to use and ordered by the ear; `open` gives the owner a page to click each clip and pick one; `take CLIP ASSET` puts one in the game with its credit in `CREDITS.txt`, which `cargo ship` ships. An animal is a recording, never layers or sfxr. The guide's "Sound" has the rest.
