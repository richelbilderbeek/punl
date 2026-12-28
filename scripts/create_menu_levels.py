#!/usr/bin/env python3
"""Create the levels of the menu screens: assets/levels/menu.tmx, about.tmx and controls.tmx,
and the level of the opening sequence: assets/levels/opening.tmx.

Each level is as wide as the screen at the regular zoom: 20 blocks wide.
It is 20 blocks high, with a ground of two blocks high. The screen is 18.75 blocks high,
centered on the character, so the top of the ground is just visible: the ground is
as low as possible while still being visible,
and the enemies, when shown in debug mode, do not go through the text of the menu screens.
In the middle is where the character starts: in the menu screens,
it is invisible and flies, and the Ardean View looks from there.
Each level has multiple enemies and friendly mobs (nsana) that move, so that the Ardean View changes.
The levels follow the same principles of level design as the other levels:
no blocks float, and the crates are of the second kind, in the ground.
The level of the 'Controls' screen has a plant_enemy in the ground.

Usage, from the root of the repository:

  python3 scripts/create_menu_levels.py
"""

import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from create_levels import (  # noqa: E402
    BALAT_SRAR, EXTRA_LIFE_BLOCK_UP, FORWARD_WALKER, GROUND, HARD_BLOCK, MIL_DWILI, NSANA,
    ILMA_KABOSH, PLANT_ENEMY, PLAYER_START, WATER,
    POWER_UP_BLOCK_UP, QUESTION_UP, UPWARDS_WALKER, WALK_ENEMY, Level,
    without_bricks_and_hard_blocks,
)

WIDTH = 20
HEIGHT = 20
# The row where the character starts, in the middle of the screen
START_ROW = 9


def room():
    """A room without a ceiling, as all levels: hard block walls, and a floor of ground.
    The walls are only as high as where the character is, so that the Ardean View sees the sun,
    also when it is low"""
    level = Level(WIDTH, HEIGHT)
    for column in range(WIDTH):
        level.set(column, HEIGHT - 2, GROUND)
        level.set(column, HEIGHT - 1, GROUND)
    for row in range(START_ROW, HEIGHT):
        level.set(0, row, HARD_BLOCK)
        level.set(WIDTH - 1, row, HARD_BLOCK)
    level.set(WIDTH // 2, START_ROW, PLAYER_START)
    return level



def menu():
    level = room()
    level.set(8, HEIGHT - 2, QUESTION_UP)
    level.set(12, HEIGHT - 2, POWER_UP_BLOCK_UP)
    level.set(3, HEIGHT - 3, WALK_ENEMY)
    level.set(15, HEIGHT - 3, FORWARD_WALKER)
    level.set(6, HEIGHT - 3, NSANA)
    return level


def about():
    level = room()
    level.set(11, HEIGHT - 2, EXTRA_LIFE_BLOCK_UP)
    level.set(3, HEIGHT - 3, UPWARDS_WALKER)
    level.set(9, HEIGHT - 3, WALK_ENEMY)
    level.set(14, HEIGHT - 3, NSANA)
    return level


def controls():
    level = room()
    # A plant_enemy in the ground, between two regular ground blocks
    level.set(WIDTH - 4, HEIGHT - 2, PLANT_ENEMY)
    level.set(14, HEIGHT - 2, QUESTION_UP)
    level.set(3, HEIGHT - 3, WALK_ENEMY)
    level.set(12, HEIGHT - 3, WALK_ENEMY)
    level.set(7, HEIGHT - 3, NSANA)
    return level


def opening():
    """The sea, over which the character flies, hanging on a balloon, carried east by the wind,
    only 1 block above the sea.
    The sea is six blocks deep, with Balat Srar on its bottom and Mil Dwili floating at its surface"""
    width, height, surface, bottom = 120, 20, 12, 17
    level = Level(width, height)
    for column in range(width):
        level.set(column, height - 2, GROUND)
        level.set(column, height - 1, GROUND)
        for row in range(surface, bottom + 1):
            level.set(column, row, WATER)
    for column in [18, 44, 70, 96]:
        level.set(column, bottom, BALAT_SRAR)
    for column in [32, 84]:
        level.set(column, surface, MIL_DWILI)
    # Close to the start, a Mil Dwili and an Ilma Kabosh, so that the Ardean View shows these.
    # The Mil Dwili is behind the character, who floats east, away from it
    level.set(1, surface, MIL_DWILI)
    for column in [9, 20, 46, 60, 76, 100]:
        level.set(column, surface - 1, ILMA_KABOSH)
    # Only 1 block above the sea: an easter egg. The start is where the bottom of the player is
    level.set(6, surface - 2, PLAYER_START)
    return level


def main():
    for name, create in [("menu", menu), ("about", about), ("controls", controls),
                         ("opening", opening)]:
        level = create()
        without_bricks_and_hard_blocks(level)
        with open(f"assets/levels/{name}.tmx", "w") as file:
            file.write(level.to_tmx())


if __name__ == "__main__":
    main()
