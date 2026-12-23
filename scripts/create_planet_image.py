#!/usr/bin/env python3
"""Create an image of the planet Arde, for the 'Arde' page of the website: docs/images/planet_arde.svg.

Arde is a disk: a hot, molten core, a cool, hard crust, and on top of it
the ocean Fiddib Har (three quarters) and the continent Ajem Kollosh (one quarter).
The continent has three regions, from west (left) to east (right):
Punizla, the high plateau Dahl Radam and Vanizla.

Usage, from the root of the repository:

    python3 scripts/create_planet_image.py
"""

import math

SIZE = 480
CENTER = SIZE / 2
CRUST_RADIUS = 160
CORE_RADIUS = 90
OCEAN_DEPTH = 8


def point(angle, radius):
    """A point at an angle in degrees, counter-clockwise from the east, at a distance from the center"""
    radians = math.radians(angle)
    return CENTER + radius * math.cos(radians), CENTER - radius * math.sin(radians)


def land_height(angle):
    """How high the continent is above the crust, at an angle: 45 is its east coast, 135 its west coast.
    The land slopes gently up to the plateau Dahl Radam, in the middle"""
    distance_to_middle = abs(angle - 90)
    if distance_to_middle > 45:
        return 0.0
    if distance_to_middle < 12:
        return 22.0
    return 4 + 18 * (45 - distance_to_middle) / 33


def path(points):
    return "M" + " L".join(f"{x:.1f} {y:.1f}" for x, y in points) + " Z"


def text(x, y, content, size=16, color="#ffffff"):
    return (f'<text x="{x:.1f}" y="{y:.1f}" font-family="sans-serif" font-size="{size}" '
            f'text-anchor="middle" fill="{color}">{content}</text>')


def main():
    angles = [step / 2 for step in range(720)]
    ocean = path([point(angle, CRUST_RADIUS + OCEAN_DEPTH) for angle in angles])
    land = path([point(angle, CRUST_RADIUS + max(OCEAN_DEPTH / 2, land_height(angle) + 2))
                 if 44 <= angle <= 136 else point(angle, CRUST_RADIUS) for angle in angles])
    parts = [
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{SIZE}" height="{SIZE}" '
        f'viewBox="0 0 {SIZE} {SIZE}">',
        f'<rect width="{SIZE}" height="{SIZE}" fill="#000000"/>',
        # The star Shems, far away
        f'<circle cx="440" cy="40" r="18" fill="#ffd040"/>',
        text(440, 80, "Shems", 14, "#ffd040"),
        f'<path d="{ocean}" fill="#2060c0"/>',
        f'<path d="{land}" fill="#4a8a30" stroke="#80c040" stroke-width="1.5"/>',
        f'<circle cx="{CENTER}" cy="{CENTER}" r="{CRUST_RADIUS}" fill="#5a3a1a"/>',
        f'<circle cx="{CENTER}" cy="{CENTER}" r="{CORE_RADIUS}" fill="#d04010"/>',
        f'<circle cx="{CENTER}" cy="{CENTER}" r="{CORE_RADIUS * 0.6}" fill="#ff8020"/>',
        text(CENTER, CENTER + 6, "molten core", 16, "#000000"),
        text(CENTER, CENTER + CRUST_RADIUS - 30, "crust", 16),
        text(*point(90, CRUST_RADIUS + 52), "Ajem Kollosh", 20),
        text(*point(90, CRUST_RADIUS + 32), "Dahl Radam", 13),
        text(*point(122, CRUST_RADIUS + 26), "Punizla", 13),
        text(*point(58, CRUST_RADIUS + 26), "Vanizla", 13),
        text(*point(270, CRUST_RADIUS + 28), "Fiddib Har", 20, "#80b0ff"),
        # On the surface of the continent, west is to the left and east to the right
        text(60, 100, "\u2190 west", 14, "#a0a0a0"),
        text(SIZE - 60, 120, "east \u2192", 14, "#a0a0a0"),
        "</svg>",
    ]
    with open("docs/images/planet_arde.svg", "w") as file:
        file.write("\n".join(parts) + "\n")


if __name__ == "__main__":
    main()
