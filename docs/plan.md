# The first playable

It answers one question: does the player hesitate before pressing the button? Two smaller ones come with it. Can you tell they're on to you, when no number says so? When he falls, do you start again?

## What is in it

- The push: two phones that ring at once, the gate or Edda, the other call on the screens, the tape, the foreman, the gauge.
- Seven nights with a case each, in this order: the boy, the locked doors, the ward, the informer, the bakery, the gallows. The third night has no case: the Works sends everyone down, and the roof comes down on him.
- The accident takes one of four places: his left arm, his right leg, his heart or his left eye. He sees at once which, and what it costs him. One scrap buys something cheap for it, a hook, a peg leg, hand bellows or a glass marble, which is half the trouble and 1 more fatigue a night. Or he goes without, and every night is an hour shorter. After three nights the Works sends its doctor and fits a bionic, whether he wants it or not.
- Four bionics, one to a place: a robot hand, metal legs, a pump heart, a camera eye. Each is strong, and with each his gloom never goes as low again. The doctor below the wall sells them too.
- A bench at home for what he straps on, one thing to a place: claws or gloves, braces or soles, a vest, a lens. Two scrap each, and they are his from then on.
- A buyer, once in a run, when three things stand badly: scrap and the worst off him, for a part.
- Numbness: from 16 anger he feels half the gloom and fatigue of what happens, and the rest comes when he is calmer.
- Two rules that the plan added and the owner kept, each with its own setting in `tuning.toml`: `eyes`, some nights nobody is at the screens and some nights everyone is, and `haunt`, five jobs without one kind thing bring gloom every night until he does one.
- The four bars, 0 to 24, which he reads at home alone, by the screens: outside there is the picture, and one line that names a bar when it reaches five sixths, once until it has gone down again. What a choice costs is on its button, and what each does to the picture as it fills: faces go with anger, red comes with wounds, the edges close with fatigue, color goes with gloom.
- Suspicion, 0 to 20, which has no bar and no number. The street shows it: people nod, then they stop talking as you come near, then the cameras turn after you, then two men wait at your hatch.
- A crate by his desk: a cigarette, a drink, coffee or live worms, one a night after the case, and one habit for all four. Each helps one bar at once and costs something the day after; from the third step of the habit a night without is worse than one with. The night after a drink the costs are marks and not numbers, `+`, `++`, `+++`, seen double.
- What to do with the hours that are left: watch the cameras, sit among them, sit by the stove, dig, sleep.
- One tunnel. After 5 hours it comes up at the far end of the street, after 13 it meets the wall of the Works.
- One short fight, against one man.
- Eleven things that can stay for the next man, one of three after each run, three at most.

- What a newcomer is told: one line for each thing, the first time it matters, and never again unless he asks. The names of the things in his den stay over them until he has used each. The first time he comes home with hours left, the eye goes round to his tunnel, whose lamps light the floor of the den from then on, and the view of the den can be turned all the way round.
- The menu Esc opens, a screen in his den, as the owner picked it from two pictures on 2026-12-31. Beside it are the night, which man this is and the hours left; before he has his gauge, only which man. No bar, and nothing of suspicion.

## What it leaves out

The other districts, the center, the Digger and the Miner, and the faster ways that cost a part.

## The rules

They are the plan's `with-body-parts-version`.

`src/rules.rs` is the plan's scripted runs line for line, and `tests/data/nights.txt` holds 400 of those runs, which `tests/rules.rs` plays again. `scripts/rules/trace.py FOLDER` writes that file from the folder that holds `sim.py` and `first_playable.py`.

Two things are the game's own. With something cheap for a hand, digging tires him 1 more every second hour, where the plan has half of 1 every hour. And he begins with 1 scrap, where the plan begins with 0, or the kind button of the first night would be shut.
