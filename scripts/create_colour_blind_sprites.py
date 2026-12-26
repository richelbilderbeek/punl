#!/usr/bin/env python3
"""Create the colour-blind sprites: every sprite with its colours remapped
to a spectrum that colour-blind players can tell apart.

With red-green colour blindness, the most common kind, green and red look alike,
but blue and orange are easy to tell apart. So, the colours are remapped:
dangerous colours (magenta, red and orange) become orange,
harmless colours (green and cyan) become cyan, blues stay blue,
and greys stay the same.
This is the same remapping as `colour_blind_hue` in src/colour_blind.rs.

The sprites in assets/sprites are written to assets/sprites_colour_blind,
the sprites in assets/sprites_2d to assets/sprites_2d_colour_blind,
and the tiles in assets/levels/tileset.svg to assets/levels/tileset_colour_blind.svg.

Usage, from the root of the repository:

    python3 scripts/create_colour_blind_sprites.py
"""

import colorsys
import os
import re

FOLDERS = ["sprites", "sprites_2d"]


def colour_blind_hue(hue):
    """A hue, from 0 to 360 degrees, remapped to the colour-blind spectrum"""
    hue = hue % 360.0
    if hue >= 280.0:
        # Magenta and red: vermilion
        return 20.0 + (hue - 280.0) / 80.0 * 10.0
    if hue < 60.0:
        # Red, orange and yellow: orange to a yellowish orange
        return 30.0 + hue / 60.0 * 20.0
    if hue < 200.0:
        # Green and cyan: cyan
        return 170.0 + (hue - 60.0) / 140.0 * 25.0
    # Blue and purple: blue
    return 210.0 + (hue - 200.0) / 80.0 * 40.0


def colour_blind(color):
    """A color such as '#c06020', remapped to the colour-blind spectrum.
    Its saturation and brightness stay the same"""
    red, green, blue = (int(color[index:index + 2], 16) / 255.0 for index in (1, 3, 5))
    hue, saturation, value = colorsys.rgb_to_hsv(red, green, blue)
    if saturation == 0.0:
        return color
    red, green, blue = colorsys.hsv_to_rgb(colour_blind_hue(hue * 360.0) / 360.0, saturation, value)
    return "#" + "".join(f"{round(channel * 255):02x}" for channel in (red, green, blue))


def remap(svg):
    """An SVG with all its colours remapped to the colour-blind spectrum"""
    return re.sub(r"#[0-9a-fA-F]{6}\b", lambda match: colour_blind(match.group(0).lower()), svg)


def main():
    with open("assets/levels/tileset.svg") as file:
        tileset = file.read()
    with open("assets/levels/tileset_colour_blind.svg", "w") as file:
        file.write(remap(tileset))
    for folder in FOLDERS:
        target = f"assets/{folder}_colour_blind"
        os.makedirs(target, exist_ok=True)
        for name in sorted(os.listdir(f"assets/{folder}")):
            if not name.endswith(".svg"):
                continue
            with open(f"assets/{folder}/{name}") as file:
                svg = file.read()
            svg = remap(svg)
            with open(f"{target}/{name}", "w") as file:
                file.write(svg)


if __name__ == "__main__":
    main()
