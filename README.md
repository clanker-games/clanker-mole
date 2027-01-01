# Mole

You're half mole, half man, and a spy in the Works, which runs a city from below. Every night it wants something done. The kind way gets you noticed, the cruel way makes you what they built you to be, and the button waits until you hold it.

This is the first playable: the push that begins it, then seven nights on one street, with your den under it and a tunnel that you dig. When you fall, one of three things stays for the next man.

## To play from source

You need Git, Rust, and [Clanker Engine](https://github.com/msholmesdev/clanker-engine) in the folder beside this one.

```
cargo play
```

| | Keys and mouse | Gamepad |
|---|---|---|
| Walk | WASD | left stick |
| Look | mouse | right stick |
| Use, and hold to choose | E | A |
| Hurry | Shift | press the left stick |
| Swipe, block, shove | left button, right button, Q | RT, LT, RB |

The game saves as each night begins.

`cargo fight` opens the fight test instead: one street, two men, and the view behind your shoulder. [docs/fight.md](docs/fight.md) has its buttons.

## Your own music

The street plays `assets/music_street.wav`, round and round, and the den has none. Put a track of your own there under the same name: a WAV, of any length and rate, in stereo or not, though it is played as one channel. It goes on from its end to its start with no rest, so cut it where it may. An MP3 or an OGG has to be made a WAV first, with Audacity or `ffmpeg -i song.mp3 music_street.wav`. How loud it is, and the rain, are `music` and `rain` in `tuning.toml`. Name the track and its license in `CREDITS.txt`. `python scripts/music.py` brings the game's own back.

## For whoever works on it

[AGENTS.md](AGENTS.md) has the rules, [docs/plan.md](docs/plan.md) what this piece is for and what it leaves out.
