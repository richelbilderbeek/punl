#!/usr/bin/env python3
"""Create the music of Super Nsana Brothers: one retro game song.

The song is an original chiptune, made with the sounds of old game consoles:
a pulse wave for the melody, a triangle wave for the bass and noise for the drums.
It is 16 bars long and loops without a gap.

Usage, from the root of the repository:

    pip install numpy
    python3 scripts/create_music.py

This needs ffmpeg, to create assets/music/theme.ogg.
"""

import subprocess
import tempfile
import wave

import numpy as np

SAMPLE_RATE = 32000
BEATS_PER_MINUTE = 150
EIGHTH = 60.0 / BEATS_PER_MINUTE / 2  # The duration of an eighth note, in seconds
TARGET = "assets/music/theme.ogg"

NOTE_NAMES = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"]


def frequency(note):
    """The frequency of a note such as 'A4' or 'G#5', in Hz"""
    name, octave = note[:-1], int(note[-1])
    midi = 12 * (octave + 1) + NOTE_NAMES.index(name)
    return 440.0 * 2 ** ((midi - 69) / 12)


# The melody: per bar, notes with their duration in eighth notes. 'R' is a rest
MELODY = [
    # A part
    [("A4", 2), ("C5", 1), ("E5", 1), ("D5", 2), ("C5", 2)],
    [("A4", 2), ("F4", 1), ("A4", 1), ("C5", 4)],
    [("G4", 2), ("C5", 1), ("E5", 1), ("G5", 2), ("E5", 2)],
    [("D5", 3), ("B4", 1), ("G4", 4)],
    [("A4", 1), ("B4", 1), ("C5", 1), ("E5", 1), ("A5", 2), ("G5", 2)],
    [("F5", 2), ("E5", 1), ("D5", 1), ("C5", 2), ("A4", 2)],
    [("E5", 2), ("D5", 1), ("C5", 1), ("G4", 2), ("C5", 2)],
    [("B4", 2), ("D5", 2), ("G5", 4)],
    # B part
    [("D5", 2), ("F5", 2), ("A5", 2), ("F5", 2)],
    [("E5", 2), ("C5", 2), ("A4", 4)],
    [("F4", 1), ("A4", 1), ("C5", 1), ("F5", 1), ("E5", 2), ("C5", 2)],
    [("D5", 2), ("B4", 2), ("G4", 4)],
    [("D5", 1), ("E5", 1), ("F5", 2), ("A5", 2), ("G5", 2)],
    [("E5", 2), ("C5", 1), ("D5", 1), ("E5", 4)],
    [("B4", 2), ("E5", 2), ("G#5", 2), ("B5", 2)],
    [("A5", 4), ("R", 4)],
]

# The root note of the chord of each bar, for the bass
BASS = ["A2", "F2", "C3", "G2", "A2", "F2", "C3", "G2",
        "D3", "A2", "F2", "G2", "D3", "A2", "E2", "A2"]


def envelope(length, attack=0.005, release=0.03):
    """A volume envelope that avoids clicks at the start and end of a note"""
    curve = np.ones(length)
    attack_length = min(length, int(attack * SAMPLE_RATE))
    release_length = min(length, int(release * SAMPLE_RATE))
    curve[:attack_length] = np.linspace(0, 1, attack_length)
    curve[length - release_length:] *= np.linspace(1, 0, release_length)
    return curve


def pulse(freq, duration, duty=0.25):
    """A pulse wave, the classic sound of an old game console"""
    t = np.arange(int(duration * SAMPLE_RATE)) / SAMPLE_RATE
    return np.where((t * freq) % 1.0 < duty, 1.0, -1.0) * envelope(len(t))


def triangle(freq, duration):
    """A triangle wave, for the bass"""
    t = np.arange(int(duration * SAMPLE_RATE)) / SAMPLE_RATE
    return (2 * np.abs(2 * ((t * freq) % 1.0) - 1) - 1) * envelope(len(t))


def noise(duration, decay, random):
    """A burst of noise that fades out, for the drums"""
    length = int(duration * SAMPLE_RATE)
    t = np.arange(length) / SAMPLE_RATE
    return random.uniform(-1, 1, length) * np.exp(-t / decay)


def kick(duration):
    """A drum: a quickly falling tone"""
    t = np.arange(int(duration * SAMPLE_RATE)) / SAMPLE_RATE
    freq = 150 * np.exp(-t * 25) + 45
    phase = 2 * np.pi * np.cumsum(freq) / SAMPLE_RATE
    return np.sin(phase) * np.exp(-t * 12)


def song():
    random = np.random.default_rng(seed=42)
    bar_length = int(8 * EIGHTH * SAMPLE_RATE)
    total = np.zeros(bar_length * len(MELODY))
    eighth_length = int(EIGHTH * SAMPLE_RATE)

    for bar, notes in enumerate(MELODY):
        start = bar * bar_length
        for note, eighths in notes:
            duration = eighths * EIGHTH
            if note != "R":
                sound = 0.22 * pulse(frequency(note), duration * 0.92)
                total[start:start + len(sound)] += sound
            start += int(duration * SAMPLE_RATE)

    for bar, root in enumerate(BASS):
        for eighth in range(8):
            # The bass jumps between the root and the octave above it
            freq = frequency(root) * (2 if eighth % 2 else 1)
            sound = 0.30 * triangle(freq, EIGHTH * 0.9)
            start = bar * bar_length + eighth * eighth_length
            total[start:start + len(sound)] += sound

    for bar in range(len(MELODY)):
        for eighth in range(8):
            start = bar * bar_length + eighth * eighth_length
            if eighth in (0, 4):
                sound = 0.45 * kick(EIGHTH)
            elif eighth in (2, 6):
                sound = 0.25 * noise(EIGHTH, 0.06, random)
            else:
                sound = 0.08 * noise(EIGHTH / 2, 0.015, random)
            total[start:start + len(sound)] += sound

    return total / np.max(np.abs(total)) * 0.85


def main():
    samples = (song() * 32767).astype(np.int16)
    with tempfile.NamedTemporaryFile(suffix=".wav") as wav_file:
        with wave.open(wav_file.name, "wb") as file:
            file.setnchannels(1)
            file.setsampwidth(2)
            file.setframerate(SAMPLE_RATE)
            file.writeframes(samples.tobytes())
        subprocess.run(
            ["ffmpeg", "-y", "-loglevel", "error", "-i", wav_file.name,
             "-c:a", "libvorbis", "-q:a", "4", TARGET],
            check=True,
        )


if __name__ == "__main__":
    main()
