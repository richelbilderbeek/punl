#!/usr/bin/env python3
"""Copy the sprites and the open Ardean font to the website.

The sprites are copied to docs/sprites, for the 'Graphics' page of the website.
The animations are copied to docs/animations, for the same page.
The open Ardean font is copied to docs/fonts, so that the website uses it.

The tiles in assets/levels/tileset.svg are each put in a file of their own,
named after the id of the tile in the tileset.
This is done by the CI scripts, so that no file is stored twice.

Usage, from the root of the repository:

    python3 scripts/copy_assets_to_website.py
"""

import os
import re
import shutil

SIZE = 16


def main():
    os.makedirs("docs/fonts", exist_ok=True)
    shutil.copy("assets/fonts/ArdeanFont.ttf", "docs/fonts/ArdeanFont.ttf")
    shutil.copy("assets/fonts/ArdeanFontSolid.ttf", "docs/fonts/ArdeanFontSolid.ttf")
    os.makedirs("docs/sprites/tiles", exist_ok=True)
    # The music and sound effects, for the 'Sound' page
    for folder in ["music", "sounds"]:
        os.makedirs(f"docs/{folder}", exist_ok=True)
        for name in sorted(os.listdir(f"assets/{folder}")):
            shutil.copy(f"assets/{folder}/{name}", f"docs/{folder}/{name}")
    # Every sprite, also the ones that are not used in the game (yet)
    for name in sorted(os.listdir("assets/sprites")):
        if name.endswith(".svg"):
            shutil.copy(f"assets/sprites/{name}", f"docs/sprites/{name}")
    # The sprites of the nsana in the book, for the 'Arde' page
    os.makedirs("docs/nsana", exist_ok=True)
    for name in sorted(os.listdir("assets/nsana")):
        shutil.copy(f"assets/nsana/{name}", f"docs/nsana/{name}")
    # The versions of the sprites for the 2D view, which also show their insides
    os.makedirs("docs/sprites_2d", exist_ok=True)
    for name in sorted(os.listdir("assets/sprites_2d")):
        shutil.copy(f"assets/sprites_2d/{name}", f"docs/sprites_2d/{name}")
    # The animations, for the 'Graphics' page
    os.makedirs("docs/animations", exist_ok=True)
    for name in sorted(os.listdir("assets/animations")):
        shutil.copy(f"assets/animations/{name}", f"docs/animations/{name}")
    # The tileset for level design, as shown on the 'Editing levels' page
    shutil.copy("assets/levels/tileset_design.svg", "docs/sprites/tileset_design.svg")
    # Every tile in a file of its own: the tiles in the game in docs/sprites/tiles,
    # the tiles for level design in docs/sprites/design_tiles
    for tileset_path, folder in [
        ("assets/levels/tileset.svg", "docs/sprites/tiles"),
        ("assets/levels/tileset_design.svg", "docs/sprites/design_tiles"),
    ]:
        os.makedirs(folder, exist_ok=True)
        with open(tileset_path) as file:
            tileset = file.read()
        for group in re.findall(r'<g id="[^"]+".*?</g>', tileset, re.DOTALL):
            name = re.search(r'id="([^"]+)"', group).group(1)
            tile = re.sub(r'transform="translate\([^)]*\)"', 'transform="translate(0 0)"', group)
            with open(f"{folder}/{name}.svg", "w") as file:
                file.write(
                    f'<svg xmlns="http://www.w3.org/2000/svg" width="{SIZE}" height="{SIZE}" '
                    f'viewBox="0 0 {SIZE} {SIZE}">\n{tile}\n</svg>\n'
                )

    # A closed door, as it lies in the ground: ground, the swing stairs, the door and ground
    with open("docs/sprites/tiles/closed_door_house.svg", "w") as file:
        file.write(closed_door_house())

    # The maps of all levels, for the requirements
    with open("docs/sprites/level_maps.svg", "w") as file:
        file.write(level_maps())
    # The maps of the special levels, for the requirements
    with open("docs/sprites/special_level_maps.svg", "w") as file:
        file.write(level_maps(["tutorial", "menu", "about", "controls"], labels=True))
    # The map of every level, for the 'Levels' page
    os.makedirs("docs/sprites/levels", exist_ok=True)
    names = [f"level_{number}" for number in range(1, 10)] + ["tutorial", "menu", "about", "controls"]
    for name in names:
        with open(f"docs/sprites/levels/{name}.svg", "w") as file:
            file.write(level_maps([name], scale=4, labels=False))


def closed_door_house():
    """A closed door between two ground blocks, as one SVG image of four tiles wide"""
    with open("assets/levels/tileset.svg") as file:
        tileset = file.read()
    groups = {
        re.search(r'id="([^"]+)"', group).group(1): group
        for group in re.findall(r'<g id="[^"]+".*?</g>', tileset, re.DOTALL)
    }
    tiles = []
    for index, name in enumerate(["ground", "closed_door_stairs", "closed_door", "ground"]):
        tiles.append(re.sub(r'transform="translate\([^)]*\)"',
                            f'transform="translate({index * SIZE} 0)"', groups[name]).replace(
            f'id="{name}"', f'id="{name}_{index}"'))
    return (f'<svg xmlns="http://www.w3.org/2000/svg" width="{4 * SIZE}" height="{SIZE}" '
            f'viewBox="0 0 {4 * SIZE} {SIZE}">\n' + "\n".join(tiles) + "\n</svg>\n")


def level_maps(names=None, scale=2, labels=True):
    """The maps of levels, by their names, from the first at the top, as one SVG image.
    Every tile is a square in the color of its tile in the tileset"""
    with open("assets/levels/tileset.svg") as file:
        tileset = file.read()
    # The color of every tile, by its Tiled global tile ID
    colors = {
        index + 1: re.search(r'stroke="([^"]+)"', group).group(1)
        for index, group in enumerate(re.findall(r'<g id="[^"]+"[^>]*>', tileset))
    }
    rows_svg = []
    y = 0
    width = 0
    # Numbered levels are labeled by their number, other levels by their name
    numbered = names is None
    names = names or [f"level_{number}" for number in range(1, 10)]
    margin = (12 if numbered else 32) if labels else 0
    for number, name in enumerate(names, start=1):
        with open(f"assets/levels/{name}.tmx") as file:
            text = file.read()
        data = re.search(r'<data encoding="csv">(.*?)</data>', text, re.DOTALL).group(1)
        rows = [[int(tile) for tile in line.strip().strip(",").split(",")] for line in data.strip().split("\n")]
        if labels:
            label = number if numbered else name
            rows_svg.append(f'<text x="0" y="{y + 7 * scale}" fill="white" font-size="{6 * scale}">{label}</text>')
        for row_index, row in enumerate(rows):
            for column, tile in enumerate(row):
                if tile:
                    rows_svg.append(
                        f'<rect x="{(column + margin) * scale}" y="{y + row_index * scale}" '
                        f'width="{scale}" height="{scale}" fill="{colors[tile]}"/>'
                    )
        width = max(width, (len(rows[0]) + margin) * scale)
        y += (len(rows) + (2 if labels else 0)) * scale
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{y}" viewBox="0 0 {width} {y}">\n'
        f'<rect width="{width}" height="{y}" fill="black"/>\n' + "\n".join(rows_svg) + "\n</svg>\n"
    )


if __name__ == "__main__":
    main()
