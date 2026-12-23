#!/usr/bin/env python3
"""Draw the continent of the simplified map of Arde, in assets/sprites/arde.svg,
as shown on the 'Start level' and 'Game Won' screens.

The continent Ajem Kollosh has three regions, from west to east, as in the book:
Punizla, that slopes gently up from the ocean, the high plateau Dahl Radam in the middle,
and Vanizla, that slopes gently down to the ocean.

This script keeps the planet, the water and the bottom of the continent,
and draws the top of the continent and the two cities on it again.

Usage, from the root of the repository:

    python3 scripts/create_arde_map.py
"""

import math
import re

PATH = "assets/sprites/arde.svg"

# The x coordinates of the coasts, and of the plateau Dahl Radam: the middle 28 percent
WEST_COAST, EAST_COAST = 60.0, 740.0
PLATEAU_WEST, PLATEAU_EAST = 305.0, 495.0
# How high the land is above the coast, at the coasts and on the plateau
COAST_HEIGHT = 22.0
PLATEAU_HEIGHT = 60.0
# The x coordinates of the cities, at the ends of the journey
CITIES = [96.0, 704.0]
CITY_SIZE = 14


def height(x):
    """How high the land is above the bottom of the continent, at x"""
    if x <= PLATEAU_WEST:
        fraction = (x - WEST_COAST) / (PLATEAU_WEST - WEST_COAST)
    elif x >= PLATEAU_EAST:
        fraction = (EAST_COAST - x) / (EAST_COAST - PLATEAU_EAST)
    else:
        fraction = 1.0
    # Gentle slopes, that get steeper close to the plateau, and a few small hills
    slope = COAST_HEIGHT + (PLATEAU_HEIGHT - COAST_HEIGHT) * fraction ** 1.5
    hills = 1.5 * math.sin(x / 23.0) + 1.0 * math.sin(x / 9.0)
    return slope + (hills if WEST_COAST < x < EAST_COAST else 0.0)


def main():
    with open(PATH) as file:
        svg = file.read()
    continent = re.search(r'<path class="continent" d="([^"]+)"', svg)
    points = [tuple(map(float, point.split(",")))
              for point in re.findall(r"[-\d.]+,[-\d.]+", continent.group(1))]
    # The bottom goes from east to west, after the top
    east_coast_bottom = next(index for index, (x, y) in enumerate(points)
                             if x == EAST_COAST and y == max(y for x2, y in points if x2 == EAST_COAST))
    bottom = points[east_coast_bottom:]
    bottom_y = {round(x): y for x, y in bottom}
    top = [(x, bottom_y[round(x)] - height(x)) for x, _ in reversed(bottom)]
    path = "M " + " L ".join(f"{x:.1f},{y:.1f}" for x, y in top + bottom) + " Z"
    svg = svg.replace(continent.group(1), path)
    top_y = dict((round(x), y) for x, y in top)
    cities = [
        f'<rect class="city" x="{x - CITY_SIZE / 2:.0f}" y="{top_y[round(x)] - CITY_SIZE:.1f}" '
        f'width="{CITY_SIZE}" height="{CITY_SIZE}" fill="#ffffff" stroke="#ff3030" stroke-width="2"/>'
        for x in CITIES
    ]
    svg = re.sub(r'  <rect class="city"[^>]*/>\n', "", svg)
    svg = svg.replace("</svg>", "".join(f"  {city}\n" for city in cities) + "</svg>")
    svg = svg.replace(
        "with Punizla (west) and Vanizla (east).",
        "with Punizla (west), the high plateau Dahl Radam (middle) and Vanizla (east).")
    svg = svg.replace("Created by hand, with a short Python script",
                      "Its continent is drawn by scripts/create_arde_map.py")
    with open(PATH, "w") as file:
        file.write(svg)


if __name__ == "__main__":
    main()
