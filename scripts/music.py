"""Writes the street's music, `assets/music_street.wav`, from the notes below.

    python scripts/music.py [OUT.wav]

Slow, in D minor, for vibraphone, double bass, low strings and one muted horn far down the
street. 32 bars that go round without a seam: every tail runs on into the start. It needs
numpy. To use a track of your own, put a WAV of the same name in its place.
"""

import sys
import wave
from pathlib import Path

import numpy as np

RATE = 22050
BEAT = 60 / 63
BARS = 32
LONG = int(round(BARS * 4 * BEAT * RATE))
noise = np.random.default_rng(7)


def hz(midi):
    return 440.0 * 2 ** ((midi - 69) / 12)


def low(x, cut, order=2):
    """A soft low-pass that knows the piece goes round."""
    f = np.fft.rfftfreq(len(x), 1 / RATE)
    return np.fft.irfft(np.fft.rfft(x) / (1 + (f / cut) ** (2 * order)) ** 0.5, len(x))


def put(track, at, sound, level):
    """Adds a sound at a beat; what runs past the end goes on at the start."""
    start = int(round(at * BEAT * RATE)) % LONG
    np.add.at(track, (start + np.arange(len(sound))) % LONG, sound * level)


def ends(sound, attack, release):
    a, r = int(attack * RATE), int(release * RATE)
    sound[:a] *= 0.5 - 0.5 * np.cos(np.pi * np.arange(a) / a)
    sound[-r:] *= 0.5 + 0.5 * np.cos(np.pi * np.arange(r) / r)
    return sound


def vibes(midi):
    """A bar struck with a soft mallet, and its slow fan."""
    t = np.arange(int(4.2 * RATE)) / RATE
    f = hz(midi)
    s = np.sin(2 * np.pi * f * t) * np.exp(-t / 1.5)
    s += 0.16 * np.sin(2 * np.pi * 3.98 * f * t) * np.exp(-t / 0.22)
    s += 0.1 * np.sin(2 * np.pi * 2 * f * t) * np.exp(-t / 0.7)
    return ends(s * (1 - 0.22 * (0.5 + 0.5 * np.cos(2 * np.pi * 3.6 * t))), 0.009, 0.6)


def bass(midi, beats):
    """A gut string, plucked with the side of a finger."""
    t = np.arange(int((beats * BEAT + 0.12) * RATE)) / RATE
    f = hz(midi) * (1 + 0.006 * np.exp(-t / 0.04))
    turn = 2 * np.pi * np.cumsum(f) / RATE
    s = sum(a * np.sin(k * turn) * np.exp(-t / (1.3 / k**0.7)) for k, a in enumerate([1.0, 0.75, 0.42, 0.24, 0.13, 0.07], 1))
    return ends(s, 0.014, 0.11)


def horn(midi, beats, slides=0.0):
    """A horn with a felt hat over it: breath first, and a shake that comes late."""
    t = np.arange(int((beats * BEAT + 0.1) * RATE)) / RATE
    shake = 0.0045 * np.clip((t - 0.55) / 0.7, 0, 1) * np.sin(2 * np.pi * 4.9 * t)
    f = hz(midi) * 2 ** ((slides * np.exp(-t / 0.05)) / 12) * (1 + shake)
    turn = 2 * np.pi * np.cumsum(f) / RATE
    swell = np.minimum(1, 0.35 + t / 0.5) * np.exp(-t / 5.0)
    s = np.zeros_like(t)
    for k in range(1, 12):
        at = k * hz(midi)
        # The hat: a hump about 1100 Hz, and little above it.
        hat = (0.55 + np.exp(-(((at - 1100) / 480) ** 2))) / (1 + (at / 1900) ** 4)
        s += np.sin(k * turn) * hat / k**0.95 * swell ** (1 + 0.22 * k)
    breath = low(noise.standard_normal(len(t)), 900) * 0.05
    return ends(s + breath * swell, 0.07, 0.14)


def strings(midi, beats):
    t = np.arange(int((beats * BEAT + 1.6) * RATE)) / RATE
    s = np.zeros_like(t)
    for off in (-0.07, 0.0, 0.08):
        turn = 2 * np.pi * hz(midi + off) * t + 2 * np.pi * noise.random()
        s += sum(np.sin(k * turn) / k**1.6 for k in range(1, 7))
    return ends(s / 3, 1.5, 1.6)


# Each chord: the bass's two notes, what the vibraphone plays, what the strings hold.
CHORDS = {
    "Dm9": ((38, 45), (53, 57, 60, 64), (50, 57, 65)),
    "Dm6": ((38, 45), (53, 57, 59, 64), (50, 57, 65)),
    "Bbmaj": ((34, 41), (53, 57, 62, 64), (50, 58, 65)),
    "Gm9": ((43, 38), (53, 58, 62, 69), (50, 58, 65)),
    "C9": ((36, 43), (52, 58, 62, 67), (52, 58, 64)),
    "Fmaj9": ((41, 36), (52, 57, 60, 67), (53, 57, 64)),
    "Em7b5": ((40, 46), (55, 58, 62, 64), (52, 58, 62)),
    "A7b9": ((33, 40), (55, 58, 61, 64), (49, 57, 64)),
    "A7#5": ((33, 41), (55, 61, 65), (49, 55, 65)),
}
A = ["Dm9", "Dm9", "Bbmaj", "Bbmaj", "Gm9", "Em7b5", "A7b9", "A7b9"]
B = ["Gm9", "C9", "Fmaj9", "Bbmaj", "Em7b5", "A7#5", "Dm6", "Dm6"]
FORM = A + A + B + A

# Where in a bar the vibraphone comes in, by turns: the notes swing by thirds.
COMPS = [[(0.0, 1.0)], [(1.67, 0.8)], [(0.0, 0.9), (2.67, 0.55)], [(0.67, 0.75)]]

# The horn: bar, beat, beats, note. It waits for the second time round, and leaves the last to
# the others.
HORN = [
    (8, 2.0, 0.67, 65), (8, 2.67, 0.33, 69), (8, 3.0, 2.9, 72), (9, 2.0, 1.0, 69), (9, 3.0, 0.9, 67),
    (10, 0.0, 3.2, 69), (11, 1.0, 0.67, 65), (11, 1.67, 0.33, 67), (11, 2.0, 1.0, 69), (11, 3.0, 0.9, 65),
    (12, 0.0, 2.6, 70), (12, 2.67, 0.33, 69), (12, 3.0, 0.9, 67), (13, 0.0, 3.2, 67),
    (14, 1.0, 0.67, 70), (14, 1.67, 0.33, 69), (14, 2.0, 1.0, 67), (14, 3.0, 0.9, 64), (15, 0.0, 3.0, 61),
    (16, 0.0, 2.0, 74), (16, 2.0, 0.67, 72), (16, 2.67, 0.33, 70), (16, 3.0, 0.9, 69), (17, 0.0, 3.1, 70),
    (18, 0.0, 2.0, 72), (18, 2.0, 0.67, 69), (18, 2.67, 0.33, 67), (18, 3.0, 0.9, 65), (19, 0.0, 3.1, 69),
    (20, 0.0, 2.0, 70), (20, 2.0, 0.67, 69), (20, 2.67, 0.33, 67), (20, 3.0, 0.9, 64),
    (21, 0.0, 2.5, 65), (21, 3.0, 0.9, 64), (22, 0.0, 4.6, 62),
]
# What the vibraphone sings by itself, before the horn and after it.
SINGS = [
    (1, 2.67, 76), (1, 3.0, 72), (3, 2.0, 69), (3, 2.67, 72), (5, 1.0, 70), (5, 1.67, 74), (7, 2.0, 73), (7, 3.0, 70),
    (23, 2.0, 69), (23, 2.67, 71), (25, 2.67, 76), (25, 3.0, 72), (27, 1.67, 77), (27, 2.0, 76), (27, 3.0, 72),
    (29, 1.0, 70), (29, 1.67, 67), (31, 1.0, 64), (31, 1.67, 61),
]


def plays():
    bar_of = {name: np.zeros(LONG) for name in ("vibes", "bass", "horn", "strings")}
    late = lambda: float(noise.normal(0, 0.012))
    held = None
    for k, name in enumerate(FORM):
        (root, fifth), hands, bows = CHORDS[name]
        at = k * 4
        for beat, loud in COMPS[k % 4]:
            for j, note in enumerate(hands):
                # The hand rolls a little from the lowest up.
                put(bar_of["vibes"], at + beat + late() + 0.02 * j, vibes(note), 0.30 * loud * (0.85 + 0.15 * noise.random()))
        put(bar_of["bass"], at + late(), bass(root, 1.9), 1.0)
        put(bar_of["bass"], at + 2 + late(), bass(fifth, 1.5), 0.8)
        after = CHORDS[FORM[(k + 1) % BARS]][0][0]
        if k % 2 == 1:
            put(bar_of["bass"], at + 3.67 + late(), bass(after + (1 if after < 40 else -1), 0.33), 0.6)
        if FORM[k - 1] != name or k % 8 == 0:
            beats = 8 if FORM[(k + 1) % BARS] == name else 4
            for note in bows:
                put(bar_of["strings"], at, strings(note, beats), 0.12)
    for bar, beat, note in SINGS:
        put(bar_of["vibes"], bar * 4 + beat + late(), vibes(note), 0.3)
    for bar, beat, beats, note in HORN:
        put(bar_of["horn"], bar * 4 + beat + late() + 0.02, horn(note, beats, -0.5 if beats > 1.5 else 0.0), 0.5)
    return bar_of


def street(x, wet, long):
    """The walls of the street, answering: circular, so it has no seam either."""
    t = np.arange(LONG) / RATE
    tail = noise.standard_normal(LONG) * np.exp(-t / (long / 6.9)) * (t > 0.028)
    tail = low(tail, 1700, 1)
    tail /= np.sqrt((tail**2).sum())
    return x + wet * np.fft.irfft(np.fft.rfft(x) * np.fft.rfft(tail), LONG)


def stems():
    """Each instrument as it is in the mix: the bass near, the horn far off."""
    tracks = plays()
    return {
        "bass": street(tracks["bass"], 0.07, 1.2) * 0.75,
        "vibes": street(tracks["vibes"], 0.42, 2.6) * 0.72,
        "horn": street(tracks["horn"], 0.95, 3.2) * 0.17,
        "strings": street(low(tracks["strings"], 700), 0.5, 2.6) * 0.8,
    }


def main():
    # Nothing under what a small speaker can use, and nothing sharp.
    mix = low(sum(stems().values()), 4200)
    mix -= low(mix, 38)
    # Only the tallest notes are held down.
    mix = np.tanh(mix / np.abs(mix).max() * 0.9)
    mix *= 0.7 / np.abs(mix).max()
    out = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).parent.parent / "assets/music_street.wav"
    with wave.open(str(out), "wb") as f:
        f.setnchannels(1), f.setsampwidth(2), f.setframerate(RATE)
        f.writeframes((np.round(mix * 32767)).astype("<i2").tobytes())
    print(f"{out}: {LONG / RATE:.1f} s, {20 * np.log10(np.sqrt((mix**2).mean())):.1f} dB, highest {np.abs(mix).max():.2f}")


if __name__ == "__main__":
    main()
