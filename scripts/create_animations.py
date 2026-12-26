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

It also makes the stabbing of each walker enemy that has spikes (forward, horizontal, upwards
and aggressive), in every direction it stabs in (forwards, backwards and upwards), in the outline of how its physiology unfolds:
muscles pull the red outside of the shell away, then other muscles extend the red spike.
Its 2D View version also shows the bone between the compartments (grey),
the muscles that pull the shell (blue) and the muscles that extend the spike (purple).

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


# The stabbing of a walker enemy takes this many seconds, after which it starts again
STAB_DURATION = 3.0
# The moments of the stabbing, as fractions of its duration:
# the shell opens, the spike is out, the spike is in again, the shell is closed again
STAB_TIMES = "0;0.2;0.4;0.6;0.8;1"
# How far each half of the red outside of the shell moves away, sideways to the spike
SHELL_DISTANCE = 2.2
# The length and half the width of the spike
SPIKE_LENGTH = 7.0
SPIKE_HALF_WIDTH = 1.6
# The colors of the insides of the 2D View version
BONE = "#a8a8a8"
SHELL_MUSCLE = "#3070ff"
SPIKE_MUSCLE = "#b040e0"


# The compartments of a walker, as the index of their first segment: the front, the center and the back.
# Each compartment has 4 segments, so the corners between compartments are at indices 4 and 8
FRONT, CENTER, BACK = 0, 4, 8
# The walkers that stab, and with which compartments
STABBING_WALKERS = {
    "forward_walker": [FRONT],
    "horizontal_walker": [FRONT, BACK],
    "upwards_walker": [CENTER],
    "aggressive_walker": [FRONT, CENTER, BACK],
}


def stab_svg(walker, with_insides):
    """The stabbing of a walker: the compartments with a spike open and their spikes come out"""
    with open(f"assets/sprites/{walker}.svg") as file:
        sprite = file.read()
    segments = re.findall(r'<path class="segment"[^>]*/>', sprite)
    corners = [tuple(float(n) for n in re.search(r'd="M([^ ]+) ([^ ]+) L', segment).groups()) for segment in segments]
    center = (8.0, 7.75)
    timing = f'dur="{number(STAB_DURATION)}s" keyTimes="{STAB_TIMES}" repeatCount="indefinite"'
    stabbing = set()
    spikes = ""
    moving_shell = ""
    muscles = ""
    for first in STABBING_WALKERS[walker]:
        shell = segments[first : first + 4]
        stabbing.update(range(first, first + 4))
        red = re.search(r'stroke="(#[0-9a-f]{6})"', shell[0]).group(1)
        start, end = corners[first], corners[first + 4]
        middle = ((start[0] + end[0]) / 2, (start[1] + end[1]) / 2)
        # The spike points outwards, away from the middle of the flat side
        direction = (middle[0] - center[0], middle[1] - center[1])
        size = (direction[0] ** 2 + direction[1] ** 2) ** 0.5
        direction = (direction[0] / size, direction[1] / size)
        across = (-direction[1], direction[0])
        tip = (SPIKE_LENGTH * direction[0], SPIKE_LENGTH * direction[1])
        side = (SPIKE_HALF_WIDTH * across[0], SPIKE_HALF_WIDTH * across[1])
        spikes += (
            f'<g class="spike" transform="translate({number(middle[0])} {number(middle[1])})">'
            f'<animate attributeName="opacity" values="0;1;1;1;1;0" {timing}/>'
            f'<g><animateTransform attributeName="transform" type="scale" '
            f'values="0.01;0.01;1;1;0.01;0.01" {timing}/>'
            f'<path stroke="{red}" d="M{number(side[0])} {number(side[1])} L{number(tip[0])} {number(tip[1])} '
            f'L{number(-side[0])} {number(-side[1])}"/></g></g>'
        )
        # The red outside of the shell opens in two halves, that move apart,
        # sideways to the spike, so that the spike comes out between them
        halves = [(shell[:2], -1.0), (shell[2:], 1.0)]
        moves = [(sign * SHELL_DISTANCE * across[0], sign * SHELL_DISTANCE * across[1]) for _, sign in halves]
        moving_shell += "".join(
            f'<g class="shell"><animateTransform attributeName="transform" type="translate" '
            f'values="0 0;{number(move[0])} {number(move[1])};{number(move[0])} {number(move[1])};'
            f'{number(move[0])} {number(move[1])};0 0;0 0" {timing}/>{"".join(pieces)}</g>'
            for (pieces, _), move in zip(halves, moves)
        )
        if with_insides:
            # The bone wall of the compartment is at the corner between it and its neighbor
            walls = [corners[max(first, FRONT + 4)], corners[min(first + 4, BACK)]]
            for anchor_fraction, shell_corner, wall, move in [
                (0.6, corners[first + 1], walls[0], moves[0]),
                (0.25, corners[first + 3], walls[1], moves[1]),
            ]:
                # From the bone wall to the inside of the shell, which it pulls away
                anchor = (center[0] + anchor_fraction * (wall[0] - center[0]),
                          center[1] + anchor_fraction * (wall[1] - center[1]))
                inner = (shell_corner[0] + 0.6 * (center[0] - shell_corner[0]) / 7.25,
                         shell_corner[1] + 0.6 * (center[1] - shell_corner[1]) / 7.25)
                moved = (inner[0] + move[0], inner[1] + move[1])
                xs = ";".join(number(v) for v in [inner[0], moved[0], moved[0], moved[0], inner[0], inner[0]])
                ys = ";".join(number(v) for v in [inner[1], moved[1], moved[1], moved[1], inner[1], inner[1]])
                muscles += (
                    f'<line class="shell-muscle" stroke="{SHELL_MUSCLE}" stroke-width="0.4" '
                    f'x1="{number(anchor[0])}" y1="{number(anchor[1])}" x2="{number(inner[0])}" y2="{number(inner[1])}">'
                    f'<animate attributeName="x2" values="{xs}" {timing}/>'
                    f'<animate attributeName="y2" values="{ys}" {timing}/></line>'
                )
            # From the bottom of the compartment to the base of the spike, which it pushes out
            muscles += (
                f'<line class="spike-muscle" stroke="{SPIKE_MUSCLE}" stroke-width="0.4" '
                f'x1="{number(center[0] + (first - CENTER) * 0.75)}" y1="{number(center[1] - 0.4)}" '
                f'x2="{number(middle[0])}" y2="{number(middle[1])}">'
                f'<animate attributeName="stroke-width" values="0.4;0.4;0.9;0.9;0.4;0.4" {timing}/></line>'
            )
    rest = "".join(segment for i, segment in enumerate(segments) if i not in stabbing)
    insides = ""
    if with_insides:
        bones = "".join(
            f'<path class="bone" stroke="{BONE}" d="M{number(center[0])} {number(center[1])} '
            f'L{number(corner[0])} {number(corner[1])}"/>'
            for corner in (corners[CENTER], corners[BACK])
        )
        insides = bones + muscles
    # Make room for the spikes
    left = -6 if FRONT in STABBING_WALKERS[walker] else 0
    right = 22 if BACK in STABBING_WALKERS[walker] else 16
    top = -7 if CENTER in STABBING_WALKERS[walker] else -2
    width, height = right - left, 10 - top
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" '
        f'viewBox="{left} {top} {width} {height}">\n'
        f'<g fill="none" stroke-width="0.75" stroke-linejoin="round" stroke-linecap="round">'
        f'{insides}{rest}{moving_shell}{spikes}</g>\n</svg>\n'
    )


def main():
    os.makedirs("assets/animations", exist_ok=True)
    for folder, suffix in [("sprites", ""), ("sprites_2d", "_2d")]:
        for name in ANIMATED_SPRITES:
            with open(f"assets/{folder}/{name}.svg") as file:
                svg = file.read()
            with open(f"assets/animations/{name}{suffix}.svg", "w") as file:
                file.write(animate(svg))
    for walker in STABBING_WALKERS:
        for suffix, with_insides in [("", False), ("_2d", True)]:
            with open(f"assets/animations/{walker}_stabbing{suffix}.svg", "w") as file:
                file.write(stab_svg(walker, with_insides))


if __name__ == "__main__":
    main()
