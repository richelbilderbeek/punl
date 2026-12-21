#!/usr/bin/env python3
"""Make sure every level has enough power-ups: at least 6 power-up blocks
(that give a Magic Mushroom or a fire flower), 2 star blocks and 1 extra life block.

Question blocks are turned into the blocks that are missing, spread over the level.
When there are too few question blocks, bricks that the player can bump are used too.

Usage, from the root of the repository:

    python3 scripts/ensure_power_ups.py
"""

import re

from create_levels import BRICK, EXTRA_LIFE_BLOCK, POWER_UP_BLOCK, QUESTION, STAR_BLOCK

# The number of blocks of each kind that every level has at least
MINIMUM = {POWER_UP_BLOCK: 6, STAR_BLOCK: 2, EXTRA_LIFE_BLOCK: 1}

# The number of levels of the game
LEVEL_COUNT = 16

# Bricks in these rows can be bumped by the player
BUMPABLE_ROWS = range(8, 11)


def free_places(rows):
    """The places, four rows above where the player can stand, with nothing in between"""
    places = []
    for x in range(10, len(rows[0]) - 20, 3):
        for y in range(5, len(rows)):
            if rows[y][x] != 0 and all(rows[above][x] == 0 for above in range(y - 5, y)):
                places.append((x, y - 4))
                break
    return places


def ensure_power_ups(rows):
    """Turn question blocks, and else bricks, into the power-up blocks that are missing"""
    # One question block stays a question block
    cells = [(x, y) for y, row in enumerate(rows) for x, tile in enumerate(row) if tile == QUESTION][1:]
    cells += [
        (x, y) for y, row in enumerate(rows) for x, tile in enumerate(row)
        if tile == BRICK and y in BUMPABLE_ROWS
    ]
    missing = []
    for kind, minimum in MINIMUM.items():
        count = sum(row.count(kind) for row in rows)
        missing += [kind] * max(0, minimum - count)
    if not missing:
        return rows
    # Without enough of these, new blocks are put in the air, four rows above where the player
    # can stand, so that the player can bump these from below
    if len(cells) < len(missing):
        cells += free_places(rows)
    # Spread the new blocks over the level, from left to right
    cells.sort()
    step = max(1, len(cells) // len(missing))
    chosen = cells[::step][:len(missing)]
    assert len(chosen) == len(missing), "Too few blocks to turn into power-up blocks"
    for (x, y), kind in zip(chosen, missing):
        rows[y][x] = kind
    return rows


def main():
    for number in range(1, LEVEL_COUNT + 1):
        path = f"assets/levels/level_{number}.tmx"
        text = open(path).read()
        data = re.search(r'(<data encoding="csv">)(.*?)(</data>)', text, re.DOTALL)
        lines = data.group(2).strip("\n").split("\n")
        rows = [[int(tile) for tile in line.strip().strip(",").split(",")] for line in lines]
        rows = ensure_power_ups(rows)
        csv = ",\n".join(",".join(str(tile) for tile in row) for row in rows)
        text = text[:data.start(2)] + "\n" + csv + "\n" + text[data.end(2):]
        with open(path, "w") as file:
            file.write(text)


if __name__ == "__main__":
    main()
