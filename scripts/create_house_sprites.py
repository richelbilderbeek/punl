#!/usr/bin/env python3
"""Create the outlines of the houses below ground, assets/sprites/house_*.svg.

A house is as in the figure on page 10 of The Planiverse: each floor has a left part,
to arrive at from the top, and a right part at the right wall, 1 block higher,
to arrive at from the bottom. The flights of stairs and the foldable stairs between
the two parts are separate sprites, see src/houses.rs.

Furniture is folded into the floor, and other things hang on the left wall,
so that nothing on a floor blocks the way.

Usage, from the root of the repository:

    python3 scripts/create_house_sprites.py
"""

# The size of a block, in pixels
BLOCK = 16
# The height of a floor, in blocks
FLOOR_HEIGHT = 3
# The kinds of houses: their name, width in blocks and number of floors
HOUSES = [("house_small", 4, 2), ("house_family", 7, 2), ("house_city", 11, 3)]
# The color of the outline
COLOR = "#c8c8c8"


def house(width_in_blocks, floors):
    """The outline of a house, as the 'd' of an SVG path"""
    width = width_in_blocks * BLOCK
    height = (1 + FLOOR_HEIGHT * floors) * BLOCK
    # Where the left part of a floor ends, and the right part starts
    left_end = width - 2 * BLOCK
    right_start = width - BLOCK
    parts = [
        # The ceiling, with the opening for the stairs from the door at the right
        f"M1 {BLOCK} L{left_end} {BLOCK}",
        # The walls and the bottom
        f"M1 {BLOCK} L1 {height - 1} L{width - 1} {height - 1} L{width - 1} {BLOCK}",
    ]
    for floor in range(1, floors + 1):
        y = BLOCK + floor * FLOOR_HEIGHT * BLOCK
        if floor == floors:
            y = height - 1
        else:
            # The left part of the floor
            parts.append(f"M1 {y} L{left_end} {y}")
        # The right part of the floor: 1 block higher
        parts.append(f"M{right_start} {y - BLOCK} L{width - 1} {y - BLOCK}")
        if floor == floors:
            parts.append(f"M{right_start} {y - BLOCK} L{right_start} {y}")
        # Beds, folded into the left part of the floor
        x = 6
        while x + 20 <= left_end - 4:
            parts.append(f"M{x} {y} L{x} {y - 3} L{x + 20} {y - 3} L{x + 20} {y}")
            x += 30
        # A shelf, hanging high on the left wall
        top = y - FLOOR_HEIGHT * BLOCK + 4
        parts.append(f"M1 {top} L7 {top} L7 {top + 5} L1 {top + 5} L1 {top}")
    return width, height, " ".join(parts)


def main():
    """Write the house sprites"""
    for name, width_in_blocks, floors in HOUSES:
        width, height, d = house(width_in_blocks, floors)
        svg = (
            f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" '
            f'viewBox="0 0 {width} {height}">\n'
            f'<path fill="none" stroke="{COLOR}" stroke-width="1" d="{d}"/>\n'
            "</svg>\n"
        )
        with open(f"assets/sprites/{name}.svg", "w", encoding="utf-8") as file:
            file.write(svg)


if __name__ == "__main__":
    main()
