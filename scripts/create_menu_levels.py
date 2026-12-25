#!/usr/bin/env python3
"""Create the levels of the menu screens: assets/levels/menu.tmx, about.tmx and controls.tmx.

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
    EXTRA_LIFE_BLOCK_UP, FORWARD_WALKER, GROUND, HARD_BLOCK, NSANA, PLANT_ENEMY, PLAYER_START,
    POWER_UP_BLOCK_UP, QUESTION_UP, UPWARDS_WALKER, WALK_ENEMY, Level,
    without_bricks_and_hard_blocks,
)

WIDTH = 20
HEIGHT = 20
# The row where the character starts, in the middle of the screen
START_ROW = 9


def room():
    """A room without a ceiling, as all levels: hard block walls, and a floor of ground"""
    level = Level(WIDTH, HEIGHT)
    for column in range(WIDTH):
        level.set(column, HEIGHT - 2, GROUND)
        level.set(column, HEIGHT - 1, GROUND)
    for row in range(HEIGHT):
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


def main():
    for name, create in [("menu", menu), ("about", about), ("controls", controls)]:
        level = create()
        without_bricks_and_hard_blocks(level)
        with open(f"assets/levels/{name}.tmx", "w") as file:
            file.write(level.to_tmx())


if __name__ == "__main__":
    main()
