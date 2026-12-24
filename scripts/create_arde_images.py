#!/usr/bin/env python3
"""Create the images of the 'Arde' page of the website that are not from the game, in docs/images.

The images use the outlines of the game: an nsana is the sprite of the nsana of the game,
and the ground is a white line, as in the 2D view.

- arde_two_dimensions.svg: water cannot flow around a rock: it can only flow over it
- arde_orbit.svg: Arde and Nagas around the star Shems; Arde's orbit is very eccentric
- arde_river.svg: a temporary river flows over a closed house, and ends in a hollow with quicksand
- arde_passing.svg: two nsana pass each other: one lies down and the other walks over it
- arde_meditating.svg: an nsana meditates, with its head pointing straight up
- arde_getting_around.svg: a boat with its mast laid flat, and a balloon over the land

Usage, from the root of the repository:

    python3 scripts/create_arde_images.py
"""

import math
import re

GROUND = "#ffffff"
WATER = "#3c79fa"
TEXT = "#a0a0a0"


def sprite(name):
    """The inside of the SVG of a sprite of the game, without its outer svg element"""
    with open(f"assets/sprites/{name}.svg") as file:
        content = file.read()
    return re.sub(r"</?svg[^>]*>", "", content).strip()


def nsana(x, y, scale, angle=0.0, name="nsana"):
    """An nsana (16 by 32 pixels in the game) with its top-left corner at (x, y), scaled and rotated
    around its center"""
    return (f'<g transform="translate({x} {y}) rotate({angle} {8 * scale} {16 * scale}) '
            f'scale({scale})">{sprite(name)}</g>')


def text(x, y, content, size=14, color=TEXT, anchor="middle"):
    return (f'<text x="{x:.1f}" y="{y:.1f}" font-family="sans-serif" font-size="{size}" '
            f'text-anchor="{anchor}" fill="{color}">{content}</text>')


def line(x1, y1, x2, y2, color=GROUND, width=2):
    return (f'<line x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}" stroke="{color}" '
            f'stroke-width="{width}" stroke-linecap="round"/>')


def wave(x1, x2, y, color=WATER, amplitude=3, period=16):
    """A wavy line, for the surface of water"""
    points = [(x, y + amplitude * math.sin(2 * math.pi * (x - x1) / period))
              for x in range(int(x1), int(x2) + 1, 2)]
    return polyline(points, color)


def polyline(points, color=GROUND, width=2, fill="none"):
    coordinates = " ".join(f"{x:.1f},{y:.1f}" for x, y in points)
    return (f'<polyline points="{coordinates}" fill="{fill}" stroke="{color}" '
            f'stroke-width="{width}" stroke-linejoin="round" stroke-linecap="round"/>')


def svg(width, height, parts):
    return "\n".join([
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" '
        f'viewBox="0 0 {width} {height}">',
        f'<rect width="{width}" height="{height}" fill="#000000"/>',
        *parts,
        "</svg>",
    ]) + "\n"


def two_dimensions():
    """In two dimensions, water cannot flow around a rock: it piles up and flows over it"""
    ground = 160
    parts = [
        line(10, ground, 470, ground),
        # The rock
        polyline([(220, ground), (228, ground - 40), (262, ground - 46), (276, ground)],
                 "#c0c0c0", 2, "#202020"),
        # The water piles up west of the rock, and flows over it
        f'<path d="M20 {ground} L20 {ground - 52} L224 {ground - 52} L222 {ground} Z" '
        f'fill="#3c79fa" opacity="0.35"/>',
        wave(20, 224, ground - 52),
        polyline([(200, ground - 60), (245, ground - 66), (290, ground - 20), (300, ground - 4)],
                 WATER),
        polyline([(292, ground - 14), (300, ground - 4), (288, ground - 6)], WATER),
        text(240, 200, "Water cannot flow around a rock: only over it", 14),
    ]
    return svg(480, 220, parts)


def orbit():
    """Arde on its eccentric orbit around Shems, and its sister planet Nagas"""
    center_x, center_y, a, b = 240, 180, 190, 130
    focus = center_x - math.sqrt(a * a - b * b)
    parts = [
        f'<ellipse cx="{center_x}" cy="{center_y}" rx="{a}" ry="{b}" fill="none" '
        f'stroke="#606060" stroke-width="1.5" stroke-dasharray="6 6"/>',
        f'<circle cx="{focus:.1f}" cy="{center_y}" r="80" fill="none" '
        f'stroke="#404040" stroke-width="1.5" stroke-dasharray="3 6"/>',
        f'<circle cx="{focus:.1f}" cy="{center_y}" r="16" fill="#ffd040"/>',
        text(focus, center_y + 36, "Shems", 14, "#ffd040"),
        # Arde in summer, close to Shems, and in winter, twice as far
        f'<circle cx="{center_x - a}" cy="{center_y}" r="9" fill="#2060c0" stroke="#80c040"/>',
        text(center_x - a + 4, center_y - 18, "summer", 13, "#ffffff", "start"),
        f'<circle cx="{center_x + a}" cy="{center_y}" r="9" fill="#2060c0" stroke="#80c040"/>',
        text(center_x + a - 4, center_y - 18, "winter", 13, "#ffffff", "end"),
        text(center_x + a - 4, center_y + 30, "Arde", 14, "#80b0ff", "end"),
        f'<circle cx="{focus:.1f}" cy="{center_y - 80}" r="7" fill="#b08060"/>',
        text(focus, center_y - 92, "Nagas", 13, "#b08060"),
    ]
    return svg(480, 360, parts)


def river():
    """A temporary river flows over a closed house, and ends in a hollow with quicksand"""
    ground = 120
    parts = [
        # The ground, with a hollow at the right
        polyline([(10, ground), (330, ground), (345, ground + 40), (415, ground + 40),
                  (430, ground), (470, ground)]),
        # The house, under the ground, with its hatch closed
        f'<rect x="120" y="{ground + 30}" width="120" height="60" fill="none" '
        f'stroke="#c0c0c0" stroke-width="2"/>',
        line(120, ground + 1, 170, ground + 1, "#ffd040", 4),
        polyline([(120, ground + 4), (120, ground + 30)], "#c0c0c0"),
        text(180, ground + 66, "a closed house", 13),
        # The river, flowing over the house to the east
        wave(10, 330, ground - 10),
        text(170, ground - 26, "a temporary river \u2192", 14, WATER),
        # The water trapped in the hollow, under a firm-looking crust
        f'<rect x="347" y="{ground + 12}" width="66" height="26" fill="#3c79fa" opacity="0.35"/>',
        line(340, ground + 10, 420, ground + 10, "#c0a060", 3),
        text(380, ground + 66, "quicksand", 13, "#c0a060"),
    ]
    return svg(480, 220, parts)


def passing():
    """Two nsana pass each other: one lies down, and the other walks over it"""
    scale, ground = 3, 170
    parts = [
        line(10, ground, 470, ground),
        # Lying down: rotated a quarter turn, two blocks long and one block high
        nsana(216, ground - 24 - 48 + 10, scale, 90, "player_2"),
        # Walking over the one that lies down
        nsana(216, ground - 48 - 96 + 22, scale, 0, "player_1"),
        text(240, 200, "To pass, one nsana lies down and the other walks over it", 14),
    ]
    return svg(480, 220, parts)


def meditating():
    """An nsana meditates, standing on the surface with its head pointing straight up"""
    scale, ground = 4, 170
    parts = [
        line(10, ground, 470, ground),
        nsana(208, ground - 128, scale, 0, "player_1"),
        polyline([(240, 30), (240, 12)], "#ffd040"),
        polyline([(232, 20), (240, 12), (248, 20)], "#ffd040"),
        text(240, 200, "Meditating, with the head pointing straight up", 14),
    ]
    return svg(480, 220, parts)


def getting_around():
    """A boat on Fiddib Har with its mast laid flat, and a balloon over the land"""
    sea = 170
    parts = [
        # The sea at the left, the land at the right
        wave(10, 230, sea),
        polyline([(230, sea + 10), (240, sea), (470, sea)]),
        # A boat, with its mast laid flat along the deck
        polyline([(60, sea - 10), (70, sea + 6), (170, sea + 6), (180, sea - 10)], "#c0a060"),
        line(76, sea - 14, 170, sea - 14, "#c0a060", 3),
        nsana(140, sea - 10 - 64, 2, 0, "player_2"),
        text(120, sea + 40, "a boat, mast laid flat", 13),
        # A balloon, bounding along with the westerly wind
        f'<ellipse cx="360" cy="50" rx="34" ry="40" fill="none" stroke="#ff8020" stroke-width="2"/>',
        line(334, 76, 346, 112, "#c0c0c0", 1.5),
        line(386, 76, 374, 112, "#c0c0c0", 1.5),
        f'<rect x="344" y="112" width="32" height="14" fill="none" stroke="#c0a060" stroke-width="2"/>',
        nsana(352, 112 - 48 + 14, 1.5, 0, "player_1"),
        text(360, sea + 40, "a balloon, with the wind \u2192", 13),
    ]
    return svg(480, 220, parts)


IMAGES = {
    "arde_two_dimensions.svg": two_dimensions,
    "arde_orbit.svg": orbit,
    "arde_river.svg": river,
    "arde_passing.svg": passing,
    "arde_meditating.svg": meditating,
    "arde_getting_around.svg": getting_around,
}


def main():
    for name, create in IMAGES.items():
        with open(f"docs/images/{name}", "w") as file:
            file.write(create())


if __name__ == "__main__":
    main()
