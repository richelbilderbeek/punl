#!/usr/bin/env python3
"""Create the music and sounds of Super Ardean Brothers.

- assets/music/theme.ogg: the song that plays during the game
- assets/music/death.ogg: a 5 second song for when the player dies
- assets/sounds/hit.ogg: a 1 second sound for when the player is hit, yet invincible
- assets/sounds/grow.ogg: a 1 second sound for when the player takes a Magic Mushroom and grows
- assets/sounds/brick.ogg: a short crumbling sound for when a brick is bumped away
- assets/sounds/extra_life.ogg: a 1 second happy sound for taking an extra life
- assets/sounds/star_kill.ogg: a short sound for when an invincible player kills an enemy
- assets/music/star_power.ogg: fast, bright music, played over and over while invincible by a star
- assets/music/game_over.ogg: 5 seconds of sad music, for the 'Game Over' screen
- assets/sounds/stomp.ogg: a short sound for when the player jumps on an enemy
- assets/music/level_cleared.ogg: a 5 second happy song for when a level is cleared
- assets/music/game_won.ogg: a 10 second happy song for when the game is won


The song is an original chiptune, made with the sounds of old game consoles:
a pulse wave for the melody, a triangle wave for the bass and noise for the drums.
It is 16 bars long and loops without a gap.

Usage, from the root of the repository:

    pip install numpy
    python3 scripts/create_music.py

This needs ffmpeg, to create the OGG files.
"""

import os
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


# The death song: per note, the note and its duration in eighth notes.
# It is slow, sad and goes down, and lasts exactly 5 seconds
DEATH_EIGHTH = 5.0 / 25
DEATH_MELODY = [("E5", 2), ("D#5", 2), ("D5", 2), ("C#5", 2), ("C5", 3), ("B4", 3), ("A4", 8), ("R", 3)]
DEATH_BASS = [("A2", 8), ("F2", 8), ("E2", 4), ("A1", 5)]


def death_song():
    total = np.zeros(int(5.0 * SAMPLE_RATE))
    for notes, instrument, volume in [(DEATH_MELODY, pulse, 0.3), (DEATH_BASS, triangle, 0.4)]:
        start = 0
        for note, eighths in notes:
            duration = eighths * DEATH_EIGHTH
            if note != "R":
                sound = volume * instrument(frequency(note), duration * 0.95)
                total[start:start + len(sound)] += sound[: len(total) - start]
            start += int(duration * SAMPLE_RATE)
    fade = np.linspace(1, 0, int(0.3 * SAMPLE_RATE))
    total[-len(fade):] *= fade
    return total / np.max(np.abs(total)) * 0.85


def hit_sound():
    """A 1 second sound: a falling tone that wobbles"""
    t = np.arange(SAMPLE_RATE) / SAMPLE_RATE
    freq = 880 * np.exp(-t * 2.5) * (1 + 0.05 * np.sin(2 * np.pi * 12 * t))
    phase = np.cumsum(freq) / SAMPLE_RATE
    sound = np.where(phase % 1.0 < 0.5, 1.0, -1.0) * np.exp(-t * 2.0) * envelope(len(t))
    return sound * 0.8


def grow_sound():
    """A 1 second sound: quick notes that go up, as the player grows"""
    notes = ["A4", "C5", "E5", "A5", "C6", "E6", "A6", "A6"]
    duration = 1.0 / len(notes)
    sound = np.concatenate([pulse(frequency(note), duration, duty=0.5) for note in notes])
    total = np.zeros(SAMPLE_RATE)
    total[: len(sound)] = sound[:SAMPLE_RATE]
    return total * 0.6


def happy_song(melody, bass, seconds):
    """A happy song in C major, that lasts a number of seconds.
    The melody and bass are notes with their duration in eighth notes"""
    eighth = seconds / sum(eighths for _, eighths in melody)
    total = np.zeros(int(seconds * SAMPLE_RATE))
    for notes, instrument, volume in [(melody, pulse, 0.3), (bass, triangle, 0.4)]:
        start = 0
        for note, eighths in notes:
            duration = eighths * eighth
            if note != "R":
                sound = volume * instrument(frequency(note), duration * 0.9)
                total[start:start + len(sound)] += sound[: max(0, len(total) - start)]
            start += int(duration * SAMPLE_RATE)
    fade = np.linspace(1, 0, int(0.2 * SAMPLE_RATE))
    total[-len(fade):] *= fade
    return total / np.max(np.abs(total)) * 0.85


LEVEL_CLEARED_MELODY = [("C5", 1), ("E5", 1), ("G5", 1), ("C6", 3), ("G5", 1), ("C6", 5),
                        ("A5", 1), ("B5", 1), ("C6", 2), ("D6", 2), ("E6", 6), ("R", 1)]
LEVEL_CLEARED_BASS = [("C3", 6), ("C3", 6), ("F3", 4), ("G3", 4), ("C3", 5)]

GAME_WON_MELODY = [
    ("C5", 1), ("E5", 1), ("G5", 1), ("C6", 2), ("G5", 1), ("E5", 2),
    ("F5", 1), ("A5", 1), ("C6", 1), ("F6", 2), ("C6", 1), ("A5", 2),
    ("G5", 1), ("B5", 1), ("D6", 1), ("G6", 2), ("F6", 1), ("D6", 2),
    ("E6", 2), ("D6", 1), ("C6", 1), ("D6", 2), ("E6", 2),
    ("C6", 1), ("E6", 1), ("G6", 1), ("C7", 4), ("G6", 1), ("C7", 6), ("R", 2),
]
GAME_WON_BASS = [("C3", 8), ("F3", 8), ("G3", 8), ("C3", 4), ("G2", 4), ("C3", 16)]


def stomp_sound():
    """A short sound: a quick low tone that jumps up"""
    duration = 0.3
    t = np.arange(int(duration * SAMPLE_RATE)) / SAMPLE_RATE
    freq = np.where(t < 0.1, 220, 440) * (1 + t)
    phase = np.cumsum(freq) / SAMPLE_RATE
    return np.where(phase % 1.0 < 0.5, 1.0, -1.0) * np.exp(-t * 8) * envelope(len(t)) * 0.8


def brick_sound():
    """A short crumbling sound: noise that falls in pitch and fades out"""
    duration = 0.4
    n = int(duration * SAMPLE_RATE)
    t = np.arange(n) / SAMPLE_RATE
    rng = np.random.default_rng(42)
    # Noise that is held for a while, so it sounds lower as time goes on
    hold = (1 + t * 60).astype(int)
    noise = rng.uniform(-1, 1, n)
    crumble = noise[(np.arange(n) // hold) * hold]
    return crumble * np.exp(-t * 7) * envelope(n) * 0.7


def extra_life_sound():
    """A 1 second happy sound: six quick notes going up"""
    notes = [659.26, 783.99, 1318.51, 1046.50, 1174.66, 1567.98]
    parts = []
    for frequency in notes:
        n = int(SAMPLE_RATE / 6)
        t = np.arange(n) / SAMPLE_RATE
        parts.append(np.where((t * frequency) % 1.0 < 0.5, 1.0, -1.0) * envelope(n) * 0.5)
    return np.concatenate(parts)


def star_kill_sound():
    """A short sound: a high tone that jumps up twice"""
    parts = []
    for frequency in [880, 1320, 1760]:
        n = int(SAMPLE_RATE * 0.05)
        t = np.arange(n) / SAMPLE_RATE
        parts.append(np.where((t * frequency) % 1.0 < 0.5, 1.0, -1.0) * envelope(n) * 0.6)
    return np.concatenate(parts)


def star_power_song():
    """Fast and bright: a 2 bar melody, played 4 times, over a quick bass and drums"""
    eighth = 60.0 / 200 / 2
    melody = ["C5", "R", "C5", "R", "C5", "D5", "C5", "R", "C5", "R", "C5", "D5", "C5", "R", "C5", "R",
              "B4", "R", "B4", "R", "B4", "C5", "B4", "R", "B4", "R", "B4", "C5", "B4", "R", "B4", "R"]
    bass = ["F3", "C3", "F3", "C3", "F3", "C3", "F3", "C3", "F3", "C3", "F3", "C3", "F3", "C3", "F3", "C3",
            "G3", "D3", "G3", "D3", "G3", "D3", "G3", "D3", "G3", "D3", "G3", "D3", "G3", "D3", "G3", "D3"]
    length = int(eighth * SAMPLE_RATE)
    random = np.random.default_rng(seed=7)
    total = np.zeros(length * len(melody) * 4)
    for repeat in range(4):
        for step, (note, bass_note) in enumerate(zip(melody, bass)):
            start = (repeat * len(melody) + step) * length
            if note != "R":
                sound = 0.25 * pulse(frequency(note) * (2 if repeat % 2 else 1), eighth * 0.8, 0.5)
                total[start:start + len(sound)] += sound
            sound = 0.3 * triangle(frequency(bass_note), eighth * 0.9)
            total[start:start + len(sound)] += sound
            drum = 0.4 * kick(eighth) if step % 4 == 0 else 0.15 * noise(eighth / 2, 0.02, random)
            total[start:start + len(drum)] += drum
    return total / np.max(np.abs(total)) * 0.85


# The 'Game Over' song: slow and sad, going down, in exactly 5 seconds
GAME_OVER_MELODY = [("C5", 3), ("G4", 3), ("E4", 2), ("A4", 2), ("B4", 2), ("A4", 2), ("G#4", 2), ("A#4", 2),
                    ("G#4", 2), ("G4", 1), ("F4", 1), ("G4", 3), ("R", 2)]
GAME_OVER_BASS = [("C3", 8), ("F2", 8), ("C3", 6), ("G2", 3), ("C2", 2)]


def game_over_song():
    total = np.zeros(int(5.0 * SAMPLE_RATE))
    eighth = 5.0 / 27
    for notes, instrument, volume in [(GAME_OVER_MELODY, pulse, 0.3), (GAME_OVER_BASS, triangle, 0.4)]:
        start = 0
        for note, eighths in notes:
            duration = eighths * eighth
            if note != "R":
                sound = volume * instrument(frequency(note), duration * 0.95)
                total[start:start + len(sound)] += sound
            start += int(duration * SAMPLE_RATE)
    return total / np.max(np.abs(total)) * 0.85


def write_ogg(samples, target, quality=4):
    """Save samples, between -1 and 1, as an OGG file, of a quality from 0 to 10"""
    samples = (samples * 32767).astype(np.int16)
    with tempfile.NamedTemporaryFile(suffix=".wav") as wav_file:
        with wave.open(wav_file.name, "wb") as file:
            file.setnchannels(1)
            file.setsampwidth(2)
            file.setframerate(SAMPLE_RATE)
            file.writeframes(samples.tobytes())
        subprocess.run(
            ["ffmpeg", "-y", "-loglevel", "error", "-i", wav_file.name,
             "-c:a", "libvorbis", "-q:a", str(quality), target],
            check=True,
        )


def main():
    os.makedirs("assets/sounds", exist_ok=True)
    write_ogg(song(), TARGET)
    write_ogg(death_song(), "assets/music/death.ogg")
    write_ogg(hit_sound(), "assets/sounds/hit.ogg")
    write_ogg(grow_sound(), "assets/sounds/grow.ogg")
    write_ogg(stomp_sound(), "assets/sounds/stomp.ogg")
    write_ogg(brick_sound(), "assets/sounds/brick.ogg")
    write_ogg(extra_life_sound(), "assets/sounds/extra_life.ogg")
    write_ogg(star_kill_sound(), "assets/sounds/star_kill.ogg")
    write_ogg(star_power_song(), "assets/music/star_power.ogg")
    write_ogg(game_over_song(), "assets/music/game_over.ogg")
    write_ogg(happy_song(LEVEL_CLEARED_MELODY, LEVEL_CLEARED_BASS, 5.0), "assets/music/level_cleared.ogg")
    write_ogg(happy_song(GAME_WON_MELODY, GAME_WON_BASS, 10.0), "assets/music/game_won.ogg")


if __name__ == "__main__":
    main()
