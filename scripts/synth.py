"""The instruments of the music of Super Ardean Brothers.

The music of Arde is calm and patient, like the Ardeans themselves.
Like Vanizlan art, it is made of patterns that repeat, or that almost repeat,
changing a little bit every time.

The instruments sound like an old synthesizer, yet softer than the beeps of
old game consoles: every tone is made of only a few overtones, starts and ends
gently, and a soft echo makes it sound spacious.

Notes are MIDI numbers, where 60 is the middle C and 57 is A3 (220 Hz).
"""

import numpy as np

SAMPLE_RATE = 32000


def midi_frequency(midi):
    """The frequency of a MIDI note, in Hz"""
    return 440.0 * 2 ** ((midi - 69) / 12)


def times(duration):
    """The moments of the samples of a sound of a duration, in seconds"""
    return np.arange(int(duration * SAMPLE_RATE)) / SAMPLE_RATE


def envelope(length, attack, release):
    """A volume envelope, with an attack and release in seconds"""
    curve = np.ones(length)
    attack_length = min(length, max(1, int(attack * SAMPLE_RATE)))
    release_length = min(length, max(1, int(release * SAMPLE_RATE)))
    curve[:attack_length] = np.linspace(0, 1, attack_length) ** 2
    curve[length - release_length:] *= np.linspace(1, 0, release_length) ** 2
    return curve


def tone(freq, duration, overtones, attack, release, vibrato=0.0, detune=0.0):
    """A tone made of a fundamental and overtones, given as (multiple, loudness).
    Only overtones below 2 kHz are used, so that the tone stays mellow"""
    t = times(duration)
    wobble = 1 + vibrato * np.sin(2 * np.pi * 5.0 * t) * np.minimum(1, t / 0.4)
    phase = 2 * np.pi * np.cumsum(freq * (1 + detune) * wobble) / SAMPLE_RATE
    sound = np.zeros(len(t))
    for multiple, loudness in overtones:
        if freq * multiple < 2000:
            sound += loudness * np.sin(multiple * phase)
    return sound * envelope(len(t), attack, release)


# A soft pulse wave: the odd overtones of a square wave, fading quickly
SOFT_PULSE = [(1, 1.0), (2, 0.15), (3, 0.25), (5, 0.08), (7, 0.03)]
# A warm sawtooth wave, with only its first overtones
WARM_SAW = [(1, 1.0), (2, 0.4), (3, 0.2), (4, 0.1)]


def lead(note, duration):
    """The melody: a soft pulse wave that starts gently, with a little vibrato"""
    return tone(midi_frequency(note), duration, SOFT_PULSE, 0.04, min(0.3, duration / 2), vibrato=0.004)


def pluck(note, duration):
    """A soft plucked string, for patterns that repeat: it fades out by itself"""
    t = times(duration)
    sound = tone(midi_frequency(note), duration, [(1, 1.0), (2, 0.3), (3, 0.1)], 0.005, 0.05)
    return sound * np.exp(-t * 3.0)


def pad(notes, duration):
    """A chord of slowly swelling, slightly out-of-tune warm sawtooth waves"""
    sound = np.zeros(int(duration * SAMPLE_RATE))
    for note in notes:
        for detune in (-0.003, 0.003):
            sound += tone(midi_frequency(note), duration, WARM_SAW, duration * 0.35, duration * 0.45,
                          detune=detune)
    return sound / max(1, len(notes))


def bass(note, duration):
    """A round bass: a sine wave with a soft second overtone"""
    return tone(midi_frequency(note), duration, [(1, 1.0), (2, 0.25)], 0.02, min(0.2, duration / 2))


def soft_kick():
    """A soft, low thump"""
    t = times(0.4)
    freq = 90 * np.exp(-t * 20) + 45
    phase = 2 * np.pi * np.cumsum(freq) / SAMPLE_RATE
    return np.sin(phase) * np.exp(-t * 10) * envelope(len(t), 0.003, 0.05)


def brush(random):
    """A soft brush on a drum: noise without its high frequencies"""
    t = times(0.25)
    sound = random.uniform(-1, 1, len(t))
    spectrum = np.fft.rfft(sound)
    frequencies = np.fft.rfftfreq(len(t), 1 / SAMPLE_RATE)
    spectrum *= 1 / (1 + (frequencies / 400) ** 2)
    return np.fft.irfft(spectrum, len(t)) * np.exp(-t * 18) * envelope(len(t), 0.01, 0.05)


def add(total, sound, start, wrap=True):
    """Add a sound to a song, from a sample onwards. With wrap, the part after the end
    of the song sounds at its start, so that a song that loops has no gap"""
    if not wrap:
        part = sound[:max(0, len(total) - start)]
        total[start:start + len(part)] += part
        return
    for begin in range(0, len(sound), len(total)):
        part = sound[begin:begin + len(total)]
        position = (start + begin) % len(total)
        first = min(len(part), len(total) - position)
        total[position:position + first] += part[:first]
        total[:len(part) - first] += part[first:]


def echo(song, delay, feedback=0.35, loop=True):
    """A soft echo, as in a large cave. When the song loops, the echo of its end
    sounds at its start, so the song loops without a gap"""
    delay_length = int(delay * SAMPLE_RATE)
    result = song.copy()
    echoed = song.copy()
    for _ in range(6):
        echoed = np.roll(echoed, delay_length) * feedback if loop else \
            np.concatenate([np.zeros(delay_length), echoed[:-delay_length]]) * feedback
        result += echoed
    return result


def normalize(song, peak=0.8):
    return song / np.max(np.abs(song)) * peak


def fade_out(song, seconds):
    fade = np.linspace(1, 0, int(seconds * SAMPLE_RATE)) ** 2
    song[-len(fade):] *= fade
    return song
