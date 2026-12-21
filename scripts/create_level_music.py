#!/usr/bin/env python3
"""Create a song for every level: assets/music/level_1.ogg to assets/music/level_16.ogg.

Every song is a retro game song, made of a pulse wave melody, a triangle wave bass
and drums. The kind of the level sets the mood:

- above the ground: major, quick and happy
- under the ground: minor, slow, with few drums
- treetops: major, with a melody that jumps a lot
- castle: harmonic minor, fast and with many drums
- bridge: major, quick
- water: minor, slow, like a waltz in a calm sea

The level number picks the key, the chords and the melody,
so that every level has its own song.

Usage, from the root of the repository:

  python3 scripts/create_level_music.py

This needs ffmpeg, to create the OGG files.
"""

import os
import random
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from create_levels import LEVELS  # noqa: E402
from create_music import SAMPLE_RATE, kick, noise, pulse, triangle, write_ogg  # noqa: E402

SCALES = {
    "major": [0, 2, 4, 5, 7, 9, 11],
    "minor": [0, 2, 3, 5, 7, 8, 10],
    "harmonic minor": [0, 2, 3, 5, 7, 8, 11],
}

# Chords, as the degree of the scale (0 is the first note of the scale) they start on
PROGRESSIONS = {
    "major": [[0, 4, 5, 3], [0, 3, 4, 0], [5, 3, 0, 4], [0, 5, 3, 4], [0, 3, 5, 4]],
    "minor": [[0, 5, 2, 6], [0, 3, 4, 0], [0, 6, 5, 4], [0, 3, 6, 2], [0, 5, 3, 4]],
    "harmonic minor": [[0, 3, 4, 0], [0, 5, 3, 4], [0, 4, 5, 4], [0, 3, 0, 4]],
}

# Per kind of level: scale, slowest and fastest tempo, how far the melody jumps, drums
KINDS = {
    "overground": ("major", 140, 165, 2, "full"),
    "underground": ("minor", 100, 120, 1, "sparse"),
    "treetops": ("major", 130, 150, 4, "full"),
    "castle": ("harmonic minor", 160, 185, 2, "driving"),
    "bridge": ("major", 145, 165, 2, "full"),
    "water": ("minor", 85, 100, 1, "sparse"),
}

# Rhythms of one bar, in eighth notes
RHYTHMS = [
    [2, 1, 1, 2, 2],
    [1, 1, 2, 1, 1, 2],
    [2, 2, 2, 2],
    [3, 1, 2, 2],
    [1, 1, 1, 1, 2, 2],
    [2, 1, 1, 1, 1, 2],
    [4, 2, 2],
]


def midi_frequency(midi):
    return 440.0 * 2 ** ((midi - 69) / 12)


def scale_note(root, scale, degree):
    """The MIDI note of a degree of a scale, where degrees may go below 0 or above 6"""
    octave, step = divmod(degree, len(scale))
    return root + 12 * octave + scale[step]


def level_kind(number):
    return "overground" if number == 1 else LEVELS[number][0]


def compose(number):
    """The notes of a song: melody and bass as (MIDI note or None, eighths), per bar"""
    rng = random.Random(1000 + number)
    scale_name, slowest, fastest, jump, drums = KINDS[level_kind(number)]
    scale = SCALES[scale_name]
    root = 57 + rng.randint(-5, 6)  # Around A3
    tempo = rng.randint(slowest, fastest)
    progression = rng.choice(PROGRESSIONS[scale_name])
    # Two motifs, each one bar: the song is built from these
    motifs = []
    for _ in range(2):
        rhythm = rng.choice(RHYTHMS)
        steps = []
        degree = 0
        for _ in rhythm:
            degree += rng.randint(-jump, jump)
            degree = max(-2, min(6, degree))
            steps.append(degree)
        motifs.append((rhythm, steps))
    melody = []
    bass = []
    for part in range(4):
        for bar, chord in enumerate(progression):
            rhythm, steps = motifs[(bar % 2 + part // 2) % 2]
            last_bar = part == 3 and bar == 3
            if last_bar:
                melody.append([(scale_note(root + 12, scale, 0), 6), (None, 2)])
            else:
                # The motif follows the chord, and is an octave higher in the second half
                lift = 7 if part >= 2 else 0
                melody.append([
                    (scale_note(root + 12, scale, chord + step + lift), eighths)
                    for eighths, step in zip(rhythm, steps)
                ])
            bass.append(scale_note(root - 12, scale, chord))
    return tempo, melody, bass, drums


def render(number):
    tempo, melody, bass, drums = compose(number)
    eighth = 60.0 / tempo / 2
    eighth_length = int(eighth * SAMPLE_RATE)
    bar_length = 8 * eighth_length
    total = np.zeros(bar_length * len(melody) + SAMPLE_RATE)
    random_numbers = np.random.default_rng(seed=number)
    duty = [0.125, 0.25, 0.5][number % 3]

    for bar, notes in enumerate(melody):
        start = bar * bar_length
        for note, eighths in notes:
            if note is not None:
                sound = 0.22 * pulse(midi_frequency(note), eighths * eighth * 0.9, duty)
                total[start:start + len(sound)] += sound
            start += eighths * eighth_length

    for bar, note in enumerate(bass):
        for step in range(8):
            octave = 2 if step % 2 and drums != "sparse" else 1
            if drums == "sparse" and step % 2:
                continue
            sound = 0.30 * triangle(midi_frequency(note) * octave, eighth * (0.9 if drums != "sparse" else 1.8))
            start = bar * bar_length + step * eighth_length
            total[start:start + len(sound)] += sound

    for bar in range(len(melody)):
        for step in range(8):
            start = bar * bar_length + step * eighth_length
            if drums == "sparse":
                sound = 0.35 * kick(eighth) if step == 0 else 0.05 * noise(eighth / 2, 0.015, random_numbers)
            elif drums == "driving":
                sound = 0.45 * kick(eighth) if step % 2 == 0 else 0.25 * noise(eighth, 0.04, random_numbers)
            elif step in (0, 4):
                sound = 0.45 * kick(eighth)
            elif step in (2, 6):
                sound = 0.25 * noise(eighth, 0.06, random_numbers)
            else:
                sound = 0.08 * noise(eighth / 2, 0.015, random_numbers)
            total[start:start + len(sound)] += sound

    total = total[:bar_length * len(melody)]
    return total / np.max(np.abs(total)) * 0.85


def main():
    for number in range(1, len(LEVELS) + 2):
        write_ogg(render(number), f"assets/music/level_{number}.ogg", quality=0)


if __name__ == "__main__":
    main()
