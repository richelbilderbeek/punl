#!/usr/bin/env python3
"""Create a song for every level: assets/music/level_1.ogg to assets/music/level_9.ogg.

Every song fits the tranquil culture of Arde: it has a retro vibe, yet is
smooth, mellow and ambient, without too many high notes.
See scripts/compose.py for how the songs are composed.

The kind of the level sets the mood. The level number picks the key,
the chords, the pattern and the melody, so that every level has its own song.

Usage, from the root of the repository:

  python3 scripts/create_level_music.py

This needs ffmpeg, to create the OGG files.
"""

import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from compose import render  # noqa: E402
from create_levels import LEVELS  # noqa: E402
from create_music import write_ogg  # noqa: E402


def level_kind(number):
    return "overground" if number == 1 else LEVELS[number][0]


def main():
    for number in range(1, len(LEVELS) + 2):
        write_ogg(render(1000 + number, level_kind(number)), f"assets/music/level_{number}.ogg", quality=0)


if __name__ == "__main__":
    main()
