#!/usr/bin/env python3
"""Create the music and sounds of Punl: a 2D Journey.

- assets/music/theme.ogg: the song that plays during the game
- assets/music/death.ogg: a 5 second song for when the player dies
- assets/sounds/hit.ogg: a 1 second sound for when the player is hit, yet invincible
- assets/sounds/grow.ogg: a 1 second sound for when the player takes a cross and grows
- assets/sounds/key.ogg: a key turning in a lock, for finding the key of a house
- assets/sounds/extra_life.ogg: a 1 second happy sound for taking an extra life
- assets/music/game_over.ogg: 5 seconds of sad music, for the 'Game Over' screen
- assets/sounds/stomp.ogg: a short sound for when the player jumps on an enemy
- assets/sounds/pling.ogg: a short pling for when developer mode is turned on
- assets/sounds/flashbang.ogg: a bang, for when a flashbang is triggered
- assets/music/level_cleared.ogg: a 5 second happy song for when a level is cleared
- assets/music/game_won.ogg: a 10 second happy song for when the game is won

All music fits the tranquil culture of Arde: it has a retro vibe, yet is
smooth, mellow, synthy and ambient, without too many high notes.
The instruments are in scripts/synth.py. The song of the menu loops without a gap,
and is composed like the songs of the levels, see scripts/compose.py.
The sounds are short retro beeps, made with the sounds of old game consoles.

Usage, from the root of the repository:

    pip install numpy
    python3 scripts/create_music.py

This needs ffmpeg, to create the OGG files.
"""

import os
import subprocess
import sys
import tempfile
import wave

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import synth  # noqa: E402
from compose import render  # noqa: E402

SAMPLE_RATE = 32000
TARGET = "assets/music/theme.ogg"

NOTE_NAMES = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"]


def frequency(note):
    """The frequency of a note such as 'A4' or 'G#5', in Hz"""
    name, octave = note[:-1], int(note[-1])
    midi = 12 * (octave + 1) + NOTE_NAMES.index(name)
    return 440.0 * 2 ** ((midi - 69) / 12)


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
    """The song of the menu: patient and warm, it loops without a gap"""
    return render(42, "menu")


def calm_song(chords, melody, seconds, eighth):
    """A short song that does not loop: soft pads that hold the chords, a round bass,
    plucked strings that play the notes of the chords one by one, and a soft melody.
    The chords are (notes, eighths), the melody is (note or None, eighths)"""
    eighth_length = int(eighth * synth.SAMPLE_RATE)
    total = np.zeros(int(seconds * synth.SAMPLE_RATE))
    start = 0
    for notes, eighths in chords:
        synth.add(total, 0.30 * synth.pad(notes, eighths * eighth * 1.2), start, wrap=False)
        synth.add(total, 0.45 * synth.bass(notes[0] - 12, eighths * eighth), start, wrap=False)
        for step in range(eighths):
            note = notes[step % len(notes)] + 12
            synth.add(total, 0.20 * synth.pluck(note, eighth * 3), start + step * eighth_length, wrap=False)
        start += eighths * eighth_length
    start = 0
    for note, eighths in melody:
        if note is not None:
            synth.add(total, 0.22 * synth.lead(note, eighths * eighth * 0.95), start, wrap=False)
        start += eighths * eighth_length
    total = synth.echo(total, 3 * eighth, feedback=0.3, loop=False)
    return synth.normalize(synth.fade_out(total, 0.8))


# The death song: slow and sad, it goes down and lasts exactly 5 seconds.
# Notes are MIDI numbers: 57 is A3, 60 is the middle C
DEATH_CHORDS = [([57, 60, 64], 6), ([53, 57, 60], 6), ([50, 53, 57], 6), ([45, 52, 57], 7)]
DEATH_MELODY = [(64, 4), (62, 2), (60, 4), (59, 2), (57, 6), (None, 7)]


def death_song():
    return calm_song(DEATH_CHORDS, DEATH_MELODY, 5.0, 5.0 / 25)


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


def happy_song(chords, melody, seconds):
    """A calm, happy song in C major, that lasts a number of seconds"""
    eighths = sum(eighths for _, eighths in chords)
    return calm_song(chords, melody, seconds, seconds / eighths)


LEVEL_CLEARED_CHORDS = [([48, 52, 55], 6), ([53, 57, 60], 4), ([55, 59, 62], 4), ([48, 52, 55, 60], 8)]
LEVEL_CLEARED_MELODY = [(60, 2), (64, 2), (67, 2), (69, 4), (67, 4), (72, 8)]

GAME_WON_CHORDS = [
    ([48, 52, 55], 8), ([45, 48, 52], 8), ([53, 57, 60], 8), ([55, 59, 62], 8),
    ([48, 52, 55, 60], 16),
]
GAME_WON_MELODY = [
    (64, 4), (67, 4), (69, 6), (67, 2),
    (64, 4), (60, 4), (65, 6), (64, 2),
    (62, 4), (64, 2), (65, 2), (67, 8),
    (72, 12), (None, 4),
]


def stomp_sound():
    """A short sound: a quick low tone that jumps up"""
    duration = 0.3
    t = np.arange(int(duration * SAMPLE_RATE)) / SAMPLE_RATE
    freq = np.where(t < 0.1, 220, 440) * (1 + t)
    phase = np.cumsum(freq) / SAMPLE_RATE
    return np.where(phase % 1.0 < 0.5, 1.0, -1.0) * np.exp(-t * 8) * envelope(len(t)) * 0.8


def extra_life_sound():
    """A 1 second happy sound: six quick notes going up"""
    notes = [659.26, 783.99, 1318.51, 1046.50, 1174.66, 1567.98]
    parts = []
    for frequency in notes:
        n = int(SAMPLE_RATE / 6)
        t = np.arange(n) / SAMPLE_RATE
        parts.append(np.where((t * frequency) % 1.0 < 0.5, 1.0, -1.0) * envelope(n) * 0.5)
    return np.concatenate(parts)



def key_sound():
    """A key turning in a lock: the key scrapes in over the pins, which click one by one,
    then it turns, and the bolt snaps back with a heavy clack"""
    random = np.random.default_rng(7)
    total = np.zeros(int(1.4 * SAMPLE_RATE))

    def add(sound, start):
        first = int(start * SAMPLE_RATE)
        total[first:first + len(sound)] += sound

    def scrape(duration, volume):
        """Metal sliding over metal: hiss without its low tones, that rattles"""
        length = int(duration * SAMPLE_RATE)
        hiss = np.diff(random.uniform(-1, 1, length + 1)) / 2
        rattle = np.repeat(random.uniform(0.2, 1.0, length // 160 + 1), 160)[:length]
        return hiss * rattle * envelope(length, 0.02, 0.04) * volume

    def hit(partials, decay, volume):
        """Metal hitting metal: a burst of noise, that rings at tones that are not in tune"""
        t = np.arange(int(8 * decay * SAMPLE_RATE)) / SAMPLE_RATE
        ring = sum(np.sin(2 * np.pi * f * t + random.uniform(0, 6.28))
                   * np.exp(-t / (decay * random.uniform(0.6, 1.4))) for f in partials)
        burst = random.uniform(-1, 1, len(t)) * np.exp(-t / 0.002)
        return (ring / len(partials) + burst) * envelope(len(t), 0.0005, 0.005) * volume

    pin = [2630, 4170, 6890, 9420]
    # The key slides in, and the pins drop into its teeth, unevenly
    add(scrape(0.34, 0.16), 0.0)
    for start, volume in [(0.04, 0.2), (0.095, 0.14), (0.17, 0.24), (0.215, 0.16), (0.29, 0.22)]:
        add(hit(pin, 0.006, volume), start)
    # It stops at the end of the lock
    add(hit([1240, 2710, 4380], 0.012, 0.4), 0.36)
    # The key turns, against the spring of the lock
    add(scrape(0.26, 0.07), 0.58)
    add(hit(pin, 0.005, 0.18), 0.66)
    add(hit(pin, 0.005, 0.22), 0.75)
    # The bolt snaps back: a heavy clack, and a smaller one as it comes to rest
    add(hit([310, 740, 1530, 2890], 0.035, 0.75), 0.86)
    add(kick(0.15) * 0.3, 0.86)
    add(hit([520, 1180, 2350, 3900], 0.02, 0.35), 0.93)
    return total * 0.9 / np.max(np.abs(total))


def pling_sound():
    """A short pling: a high bell-like tone that fades out"""
    duration = 0.6
    t = np.arange(int(duration * SAMPLE_RATE)) / SAMPLE_RATE
    tone = np.sin(2 * np.pi * 1760 * t) + 0.5 * np.sin(2 * np.pi * 3520 * t)
    return tone * np.exp(-t * 7) * envelope(len(t)) * 0.5



def flashbang_sound():
    """A bang: a burst of noise that fades out, with a high ringing tone"""
    duration = 1.0
    t = np.arange(int(duration * SAMPLE_RATE)) / SAMPLE_RATE
    random = np.random.default_rng(3)
    bang = random.uniform(-1.0, 1.0, len(t)) * np.exp(-t * 12)
    ringing = 0.3 * np.sin(2 * np.pi * 3000 * t) * np.exp(-t * 3)
    return (bang + ringing) * envelope(len(t)) * 0.7


# The 'Game Over' song: slow and sad, in C minor, it lasts exactly 5 seconds
GAME_OVER_CHORDS = [([48, 51, 55], 7), ([44, 48, 51], 7), ([41, 44, 48], 7), ([48, 51, 55], 7)]
GAME_OVER_MELODY = [(67, 4), (63, 3), (62, 4), (60, 3), (58, 4), (56, 3), (55, 4), (None, 3)]


def game_over_song():
    return calm_song(GAME_OVER_CHORDS, GAME_OVER_MELODY, 5.0, 5.0 / 28)


def enemy_sound(base, wave, notes, duration, wobble=0.0, slide=0.0):
    """A soft sound of an enemy, that loops: a few notes of a base frequency,
    of a wave ('square', 'triangle', 'noise' or 'saw'), that can wobble and slide"""
    total = []
    note_duration = duration / len(notes)
    random = np.random.default_rng(int(base))
    for step in notes:
        n = int(note_duration * SAMPLE_RATE)
        t = np.arange(n) / SAMPLE_RATE
        freq = base * 2 ** (step / 12) * (1 + wobble * np.sin(2 * np.pi * 20 * t)) * (1 + slide * t / note_duration)
        phase = np.cumsum(freq) / SAMPLE_RATE
        if wave == "square":
            sound = np.where(phase % 1.0 < 0.5, 1.0, -1.0)
        elif wave == "triangle":
            sound = 2 * np.abs(2 * (phase % 1.0) - 1) - 1
        elif wave == "saw":
            sound = 2 * (phase % 1.0) - 1
        else:
            sound = random.uniform(-1, 1, n) * (np.sin(2 * np.pi * phase) > 0)
        total.append(sound * envelope(n, release=note_duration / 2))
    pattern = np.concatenate(total) * 0.3
    # The sound plays over and over again: repeat the pattern to fill about a second, without a pause
    return np.tile(pattern, max(1, round(1.0 / duration)))


# The sound of every kind of enemy: base frequency, wave, notes, duration, wobble, slide
ENEMY_SOUNDS = {
    "harmless_walker": (220, "square", [0, -5], 0.2, 0.0, 0.0),
    "forward_walker": (260, "square", [0, 7], 0.2, 0.0, 0.0),
    "horizontal_walker": (300, "saw", [0, -7, 0], 0.3, 0.0, 0.0),
    "upwards_walker": (350, "triangle", [0, 12], 0.2, 0.0, 0.3),
    "plant_enemy": (330, "triangle", [0, 0, 0], 0.3, 0.0, 0.0),
    "balat_srar": (180, "triangle", [0, 3, 7, 3], 0.6, 0.03, 0.0),
    "mil_dwili": (140, "triangle", [0, -2, -5, -2], 0.8, 0.06, -0.1),
    "tahti_neml": (700, "square", [0, 2, 0, 2], 0.1, 0.0, 0.0),
    "aggressive_walker": (900, "square", [0], 0.12, 0.0, -0.5),
    "harmless_floater": (260, "triangle", [0, -3, -6], 0.35, 0.05, 0.0),
    "forward_floater": (290, "triangle", [0, 4, 0, -3], 0.35, 0.05, 0.0),
    "downward_floater": (240, "triangle", [0, -5, -10], 0.35, 0.05, -0.3),
    "upwards_floater": (280, "triangle", [0, 5, 10], 0.35, 0.05, 0.3),
    "aggressive_floater": (600, "square", [0, 6], 0.15, 0.05, 0.0),
    "harmless_bouncer": (200, "square", [0, 12, 0], 0.25, 0.0, 0.5),
    "forward_bouncer": (230, "square", [0, 7, 12], 0.25, 0.0, 0.5),
    "downward_bouncer": (210, "saw", [12, 7, 0], 0.25, 0.0, -0.5),
    "upwards_bouncer": (250, "saw", [0, 5, 12], 0.25, 0.0, 0.5),
    "aggressive_bouncer": (700, "square", [0, 12], 0.12, 0.0, 0.5),
    # A low hiss, from deep in its pit
    "bes_sallur": (110, "saw", [0, 1, 0, -1], 0.5, 0.08, 0.0),
}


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
    write_ogg(extra_life_sound(), "assets/sounds/extra_life.ogg")
    write_ogg(pling_sound(), "assets/sounds/pling.ogg")
    write_ogg(key_sound(), "assets/sounds/key.ogg")
    write_ogg(flashbang_sound(), "assets/sounds/flashbang.ogg")
    for name, (base, wave, notes, duration, wobble, slide) in ENEMY_SOUNDS.items():
        write_ogg(enemy_sound(base, wave, notes, duration, wobble, slide), f"assets/sounds/{name}.ogg")
    write_ogg(game_over_song(), "assets/music/game_over.ogg")
    write_ogg(happy_song(LEVEL_CLEARED_CHORDS, LEVEL_CLEARED_MELODY, 5.0), "assets/music/level_cleared.ogg")
    write_ogg(happy_song(GAME_WON_CHORDS, GAME_WON_MELODY, 10.0), "assets/music/game_won.ogg")


if __name__ == "__main__":
    main()
