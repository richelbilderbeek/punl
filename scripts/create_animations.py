#!/usr/bin/env python3
"""Create the animations of the game, as animated SVG files, in assets/animations.

In the game, the outline of a player, the cross, an nsana and a walker enemy
looks like the track of a tank, that turns as it moves.
The game draws these animation frames itself, from the sprites.
This script makes an animated SVG file of each of these,
so that the animations can be shown on the 'Graphics' page of the website.

Each dashed line of the track gets an animation of its dash offset,
that moves the dashes clockwise over one period of a dash and a gap,
in the same way as the game does.

Usage, from the root of the repository:

    python3 scripts/create_animations.py
"""

import os
import re

# The length of one dash of the track, as TRACK_DASH in src/assets.rs
TRACK_DASH = 6.0

# The time the track takes to move over one dash and one gap, in seconds
DURATION = 1.0

# The sprites that have a moving outline
ANIMATED_SPRITES = [
    "player_1",
    "player_2",
    "cross",
    "nsana",
    "harmless_walker",
    "forward_walker",
    "horizontal_walker",
    "upwards_walker",
    "aggressive_walker",
]


def number(value):
    """A number as short text, without a trailing '.0'."""
    text = f"{value:.3f}".rstrip("0").rstrip(".")
    return "0" if text == "-0" else text


def animate(svg):
    """An SVG of which the dashes of the track move clockwise, forever."""
    period = 2.0 * TRACK_DASH

    def add_animation(match):
        element = match.group(0)
        offset = float(re.search(r'stroke-dashoffset="([^"]+)"', element).group(1))
        animation = (
            f'<animate attributeName="stroke-dashoffset" from="{number(offset)}" '
            f'to="{number(offset - period)}" dur="{number(DURATION)}s" repeatCount="indefinite"/>'
        )
        return element[: -len("/>")] + ">" + animation + "</path>"

    return re.sub(r"<path[^>]*stroke-dashoffset=\"[^\"]*\"[^>]*/>", add_animation, svg)


def main():
    os.makedirs("assets/animations", exist_ok=True)
    for folder, suffix in [("sprites", ""), ("sprites_2d", "_2d")]:
        for name in ANIMATED_SPRITES:
            with open(f"assets/{folder}/{name}.svg") as file:
                svg = file.read()
            with open(f"assets/animations/{name}{suffix}.svg", "w") as file:
                file.write(animate(svg))


if __name__ == "__main__":
    main()
