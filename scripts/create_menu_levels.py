#!/usr/bin/env python3
"""Create the levels of the menu screens: assets/levels/menu.tmx, about.tmx and controls.tmx.

Each level is as big as the screen at the regular zoom: 20 blocks wide and 18 blocks high.
In the middle is where the character starts: in the menu screens,
it is invisible and flies, and the Ardean View looks from there.
Each level has enemies that move, so that the Ardean View changes.
The levels follow the same principles of level design as the other levels:
blocks float on balloons, 4 empty tiles above the ground, and there are question blocks
of the second kind in the ground.
The level of the 'Controls' screen has a pipe with an enemy in its bottom right corner.

Usage, from the root of the repository:

  python3 scripts/create_menu_levels.py
"""

import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from create_levels import (  # noqa: E402
    BEETLE_ENEMY, BRICK, ENEMY_PIPE_LEFT, ENEMY_PIPE_RIGHT, ENEMY_PIPE_TOP_LEFT,
    ENEMY_PIPE_TOP_RIGHT, FLYING_SHELL_ENEMY, GROUND, HARD_BLOCK, PLAYER_START, QUESTION,
    SHELL_ENEMY, WALK_ENEMY, Level, without_bricks_and_hard_blocks,
    POWER_UP_BLOCK, QUESTION_UP, EXTRA_LIFE_BLOCK_UP, put_floating_block,
)

WIDTH = 20
HEIGHT = 18


def room():
    """A room: a brick ceiling, hard block walls, and a floor of ground"""
    level = Level(WIDTH, HEIGHT)
    for column in range(WIDTH):
        level.set(column, 0, BRICK)
        level.set(column, HEIGHT - 2, GROUND)
        level.set(column, HEIGHT - 1, GROUND)
    for row in range(HEIGHT):
        level.set(0, row, HARD_BLOCK)
        level.set(WIDTH - 1, row, HARD_BLOCK)
    level.set(WIDTH // 2, HEIGHT // 2, PLAYER_START)
    return level


# The row of a floating block: 4 empty tiles above the floor
FLOATING_ROW = HEIGHT - 2 - 5


def floating_blocks(level, columns, tiles):
    """Blocks that float on balloons, 4 empty tiles above the floor"""
    for column, tile in zip(columns, tiles):
        put_floating_block(level, column, FLOATING_ROW, tile)


def menu():
    level = room()
    floating_blocks(level, range(3, 7), [BRICK, QUESTION, BRICK, BRICK])
    floating_blocks(level, range(13, 17), [BRICK, BRICK, POWER_UP_BLOCK, BRICK])
    level.set(8, HEIGHT - 2, QUESTION_UP)
    level.set(3, HEIGHT - 3, WALK_ENEMY)
    level.set(15, HEIGHT - 3, SHELL_ENEMY)
    return level


def about():
    level = room()
    for step in range(4):
        for row in range(HEIGHT - 3 - step, HEIGHT - 2):
            level.set(WIDTH - 2 - step, row, HARD_BLOCK)
    floating_blocks(level, range(4, 7), [BRICK, QUESTION, BRICK])
    level.set(11, HEIGHT - 2, EXTRA_LIFE_BLOCK_UP)
    level.set(3, HEIGHT - 3, BEETLE_ENEMY)
    level.set(9, HEIGHT - 3, FLYING_SHELL_ENEMY)
    return level


def controls():
    level = room()
    # A pipe with an enemy in the bottom right corner
    column = WIDTH - 3
    level.set(column, HEIGHT - 4, ENEMY_PIPE_TOP_LEFT)
    level.set(column + 1, HEIGHT - 4, ENEMY_PIPE_TOP_RIGHT)
    level.set(column, HEIGHT - 3, ENEMY_PIPE_LEFT)
    level.set(column + 1, HEIGHT - 3, ENEMY_PIPE_RIGHT)
    floating_blocks(level, range(4, 9), [BRICK, BRICK, QUESTION, BRICK, BRICK])
    level.set(14, HEIGHT - 2, QUESTION_UP)
    level.set(3, HEIGHT - 3, WALK_ENEMY)
    level.set(12, HEIGHT - 3, WALK_ENEMY)
    return level


def main():
    for name, create in [("menu", menu), ("about", about), ("controls", controls)]:
        level = create()
        without_bricks_and_hard_blocks(level)
        with open(f"assets/levels/{name}.tmx", "w") as file:
            file.write(level.to_tmx())


if __name__ == "__main__":
    main()
