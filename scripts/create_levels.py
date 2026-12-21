#!/usr/bin/env python3
"""Create all 16 levels, based on the levels of a famous platform game.

Level 1 is similar to level 1-1 of a famous platform game.
The levels go world by world: level 2 is world 1 level 2, level 5 is world 2 level 1,
and so on, up to level 16, which is world 4 level 4.
For levels that have two parts, only the bigger part is used.

Each level is recreated by its kind (overground, underground, treetops, castle,
bridge or water, where water has no swimming yet) and its length,
not block for block.
Every level ends with a row of 10 finish blocks, that the player can reach:
steps are at most 4 blocks high and gaps at most 3 blocks wide.

Usage, from the root of the repository:

  python3 scripts/create_levels.py
"""

import random

WIDTH_OF_FINISH = 10
HEIGHT = 15

# The Tiled global tile IDs, as in Tile::ALL in src/level.rs
EMPTY, GROUND, BRICK, QUESTION, HARD_BLOCK = 0, 1, 2, 3, 4
PIPE_TOP_LEFT, PIPE_TOP_RIGHT, PIPE_LEFT, PIPE_RIGHT = 5, 6, 7, 8
PLAYER_START, WALK_ENEMY, FINISH, POWER_UP_BLOCK, STAR_BLOCK, EXTRA_LIFE_BLOCK = 9, 10, 11, 12, 13, 14
ENEMY_PIPE_TOP_LEFT, ENEMY_PIPE_TOP_RIGHT, ENEMY_PIPE_LEFT, ENEMY_PIPE_RIGHT = 15, 16, 17, 18
SHELL_ENEMY, BEETLE_ENEMY, FLYING_SHELL_ENEMY, SPIKE_ENEMY = 19, 20, 21, 22
FISH_ENEMY, SQUID_ENEMY, BULLET_ENEMY, LAVA_BALL_ENEMY, FIRE_BAR_ENEMY = 23, 24, 25, 26, 27
HAMMER_ENEMY, CLOUD_ENEMY, BOSS_ENEMY = 28, 29, 30

# The rows of the ground: the player walks on row 13, standing in row 12
GROUND_ROW = 13

# For each level from 2 to 16: its kind and its length, in blocks, before the finish
LEVELS = {
    2: ("underground", 190),
    3: ("treetops", 150),
    4: ("castle", 150),
    5: ("overground", 210),
    6: ("water", 180),
    7: ("bridge", 160),
    8: ("castle", 170),
    9: ("overground", 210),
    10: ("overground", 210),
    11: ("treetops", 160),
    12: ("castle", 170),
    13: ("overground", 230),
    14: ("underground", 200),
    15: ("treetops", 150),
    16: ("castle", 200),
}


class Level:
    def __init__(self, width, height=HEIGHT):
        self.width = width
        self.height = height
        self.tiles = [[EMPTY] * width for _ in range(height)]

    def set(self, column, row, tile):
        if 0 <= column < self.width and 0 <= row < self.height:
            self.tiles[row][column] = tile

    def get(self, column, row):
        return self.tiles[row][column]

    def ground(self, first, last, tile=GROUND, top=GROUND_ROW):
        """Ground from column first to last, both included, from the top row down"""
        for column in range(first, last + 1):
            for row in range(top, self.height):
                self.set(column, row, tile)

    def row_of(self, first, last, row, tile):
        for column in range(first, last + 1):
            self.set(column, row, tile)

    def pipe(self, column, height, top=GROUND_ROW):
        """A pipe, two blocks wide, standing on the ground.
        As in a famous platform game, from level 2 on, pipes hold an enemy.
        The space for the plant ends in the tiles below the top: below that, it is an empty pipe"""
        for row in range(top - height, top):
            if row == top - height:
                left, right = ENEMY_PIPE_TOP_LEFT, ENEMY_PIPE_TOP_RIGHT
            elif row == top - height + 1:
                left, right = ENEMY_PIPE_LEFT, ENEMY_PIPE_RIGHT
            else:
                left, right = PIPE_LEFT, PIPE_RIGHT
            self.set(column, row, left)
            self.set(column + 1, row, right)

    def stairs(self, column, height, up=True, top=GROUND_ROW):
        """Stairs of hard blocks, going up (or down) to the right"""
        for step in range(height):
            step_height = step + 1 if up else height - step
            for row in range(top - step_height, top):
                self.set(column + step, row, HARD_BLOCK)

    def to_tmx(self):
        data = ",\n".join(",".join(str(tile) for tile in row) for row in self.tiles)
        tile_count = 30
        return (
            '<?xml version="1.0" encoding="UTF-8"?>\n'
            f'<map version="1.10" tiledversion="1.11.0" orientation="orthogonal" renderorder="right-down" '
            f'width="{self.width}" height="{self.height}" tilewidth="16" tileheight="16" infinite="0" '
            'nextlayerid="2" nextobjectid="1">\n'
            f' <tileset firstgid="1" name="tileset" tilewidth="16" tileheight="16" '
            f'tilecount="{tile_count}" columns="{tile_count}">\n'
            f'  <image source="tileset_design.svg" width="{16 * tile_count}" height="16"/>\n'
            ' </tileset>\n'
            f' <layer id="1" name="level" width="{self.width}" height="{self.height}">\n'
            '  <data encoding="csv">\n'
            f'{data}\n'
            '</data>\n'
            ' </layer>\n'
            '</map>\n'
        )


def blocks_in_the_air(level, rng, column, row):
    """A short row of bricks and question blocks, sometimes with a power-up block"""
    length = rng.choice([1, 3, 5])
    for offset in range(length):
        tile = BRICK if offset % 2 == 0 and length > 1 else QUESTION
        level.set(column + offset, row, tile)
    if rng.random() < 0.15:
        level.set(column + length // 2, row, POWER_UP_BLOCK)
    return length


def enemies(level, rng, first, last, row=GROUND_ROW - 1, chance=0.35):
    """Enemies on empty places with ground under them, of the kinds of the level"""
    for column in range(first, last, 6):
        if rng.random() < chance and level.get(column, row) == EMPTY and level.get(column, row + 1) != EMPTY:
            level.set(column, row, level.enemy_kind_random.choice(level.enemy_kinds))


def enemy_kinds(number, kind):
    """The kinds of enemies in a level, as in a famous platform game"""
    world = (number - 1) // 4 + 1
    if kind == "underground":
        return [WALK_ENEMY, WALK_ENEMY, BEETLE_ENEMY]
    if kind in ("overground", "treetops", "bridge", "water"):
        kinds = [WALK_ENEMY, WALK_ENEMY, SHELL_ENEMY]
        if world >= 3:
            kinds.append(FLYING_SHELL_ENEMY)
        return kinds
    return [WALK_ENEMY]


def hazards(level, number, kind, length):
    """The enemies that do not walk, in the same kinds of places as in a famous platform game"""
    world = (number - 1) // 4 + 1
    rng = level.enemy_kind_random
    pits = [
        column for column in range(20, length - 20)
        if level.get(column, HEIGHT - 1) == EMPTY and level.get(column - 1, HEIGHT - 1) != EMPTY
    ]
    if kind == "bridge":
        # Fish leap up from under the bridge
        for column in range(24, length - 20, 12):
            level.set(column, HEIGHT - 1, FISH_ENEMY)
    if kind == "water":
        for column in range(30, length - 30, 20):
            if level.get(column, 9) == EMPTY:
                level.set(column, 9, SQUID_ENEMY)
        for column in pits:
            level.set(column, HEIGHT - 1, FISH_ENEMY)
    if kind == "castle":
        # Lava balls jump out of the pits, fire bars turn in the air
        for column in pits:
            level.set(column, HEIGHT - 1, LAVA_BALL_ENEMY)
        for column in range(30, length - 35, 25):
            if level.get(column, 8) == EMPTY:
                level.set(column, 8, FIRE_BAR_ENEMY)
    if kind == "overground" and world >= 3:
        # A thrower of hammers, before the last stairs
        column = length - 40
        if level.get(column, GROUND_ROW - 1) == EMPTY:
            level.set(column, GROUND_ROW - 1, HAMMER_ENEMY)
    if number in (13, 21, 30):
        # A cloud_enemy, that throws spike_enemies, as in 4-1, 6-1 and 8-2
        level.set(30, 3, CLOUD_ENEMY)
    if kind == "castle" and number % 4 == 0:
        # The boss, on the bridge at the end of the castle
        level.set(length - 25, GROUND_ROW - 1, BOSS_ENEMY)
    if kind == "overground" and world >= 3:
        # Launchers of bullets, above the ground
        for column in range(40, length - 30, 40):
            if level.get(column, 10) == EMPTY and rng.random() < 0.7:
                level.set(column, 10, BULLET_ENEMY)


def overground(level, rng, length):
    level.ground(0, length - 1)
    column = 16
    while column < length - 30:
        feature = rng.choice(["blocks", "pipe", "pit", "stairs", "blocks", "pipe"])
        if feature == "blocks":
            column += blocks_in_the_air(level, rng, column, 9) + 3
            if rng.random() < 0.3:
                blocks_in_the_air(level, rng, column - 2, 5)
        elif feature == "pipe":
            level.pipe(column, rng.choice([2, 3, 4]))
            column += 6
        elif feature == "pit":
            gap = rng.choice([2, 3])
            level.ground(column, column + gap - 1, EMPTY)
            column += gap + 5
        else:
            height = rng.choice([3, 4])
            level.stairs(column, height)
            if rng.random() < 0.5:
                # A pit between two stairs, as in a famous platform game
                level.ground(column + height, column + height + 1, EMPTY)
                level.stairs(column + height + 2, height, up=False)
                column += 2 * height + 2
            else:
                column += height
            column += 5
        column += rng.randint(2, 6)
    # The final big staircase, as in a famous platform game
    level.stairs(length - 22, 8)
    enemies(level, rng, 12, length - 30)


def final_staircase(level, start, height):
    """Stairs up, of at most 4 blocks higher than the previous step"""
    for step in range(height):
        for row in range(GROUND_ROW - step - 1, GROUND_ROW):
            level.set(start + step, row, HARD_BLOCK)


def underground(level, rng, length):
    level.ground(0, length - 1)
    # A brick ceiling, apart from the start and the end
    level.row_of(8, length - 20, 2, BRICK)
    column = 16
    while column < length - 30:
        feature = rng.choice(["bricks", "pipe", "pit", "wall", "blocks"])
        if feature == "bricks":
            width = rng.randint(3, 8)
            level.row_of(column, column + width - 1, 9, BRICK)
            column += width
        elif feature == "blocks":
            column += blocks_in_the_air(level, rng, column, 9)
        elif feature == "pipe":
            level.pipe(column, rng.choice([2, 3]))
            column += 2
        elif feature == "pit":
            gap = rng.choice([2, 3])
            level.ground(column, column + gap - 1, EMPTY)
            column += gap
        else:
            height = rng.choice([2, 3, 4])
            for row in range(GROUND_ROW - height, GROUND_ROW):
                level.row_of(column, column + 1, row, BRICK)
            column += 2
        column += rng.randint(4, 8)
    enemies(level, rng, 12, length - 30)


def treetops(level, rng, length):
    """Platforms high above a pit"""
    level.ground(0, 14)
    column = 15
    top = GROUND_ROW
    while column < length - 14:
        width = rng.randint(4, 9)
        new_top = max(6, min(GROUND_ROW, top + rng.randint(-3, 3)))
        # Jumping up, a gap can only be 2 blocks wide
        gap = 2 if new_top < top else rng.choice([2, 3])
        column += gap
        level.ground(column, min(column + width - 1, length - 15), GROUND, new_top)
        if rng.random() < 0.3 and new_top >= 10:
            blocks_in_the_air(level, rng, column + 1, new_top - 4)
        if rng.random() < 0.4 and width >= 5:
            level.set(column + width // 2, new_top - 1, level.enemy_kind_random.choice(level.enemy_kinds))
        top = new_top
        column += width
    level.ground(length - 14, length - 1)
    # Make sure the last platform leads down to the ground
    last_platform = max(c for c in range(length - 14) if any(level.get(c, r) == GROUND for r in range(HEIGHT)))
    if length - 14 - last_platform > 4:
        level.ground(last_platform + 1, length - 15)


def castle(level, rng, length):
    """Hard blocks, a low ceiling, and pits where the lava would be"""
    level.ground(0, length - 1, HARD_BLOCK)
    level.row_of(6, length - 20, 1, HARD_BLOCK)
    level.row_of(6, length - 20, 2, HARD_BLOCK)
    column = 16
    while column < length - 30:
        feature = rng.choice(["pit", "step", "blocks", "pit", "ceiling"])
        if feature == "pit":
            gap = rng.choice([2, 3])
            level.ground(column, column + gap - 1, EMPTY)
            column += gap
        elif feature == "step":
            height = rng.choice([2, 3])
            width = rng.randint(3, 8)
            level.ground(column, column + width - 1, HARD_BLOCK, GROUND_ROW - height)
            column += width
        elif feature == "ceiling":
            width = rng.randint(3, 6)
            for row in range(3, 6):
                level.row_of(column, column + width - 1, row, HARD_BLOCK)
            column += width
        else:
            column += blocks_in_the_air(level, rng, column, 9)
        column += rng.randint(3, 7)
    # A bridge over a long pit, at the end of the castle
    level.ground(length - 30, length - 21, EMPTY)
    level.row_of(length - 30, length - 21, GROUND_ROW, HARD_BLOCK)
    enemies(level, rng, 12, length - 32)


def bridge(level, rng, length):
    """A long bridge over a pit, held up by columns"""
    level.ground(0, 14)
    level.ground(length - 14, length - 1)
    level.row_of(15, length - 15, 10, HARD_BLOCK)
    column = 20
    while column < length - 20:
        level.ground(column, column + 1, HARD_BLOCK, 11)
        if rng.random() < 0.5:
            gap = rng.choice([2, 3])
            gap_start = column + rng.randint(4, 8)
            level.row_of(gap_start, gap_start + gap - 1, 10, EMPTY)
        if rng.random() < 0.35:
            blocks_in_the_air(level, rng, column + 3, 6)
        column += rng.randint(12, 18)
    enemies(level, rng, 18, length - 18, row=9)
    enemies(level, rng, 4, 12)


def water(level, rng, length):
    """Without swimming yet: ground with columns of hard blocks, like coral"""
    level.ground(0, length - 1)
    column = 16
    while column < length - 30:
        feature = rng.choice(["coral", "coral", "pit", "blocks"])
        if feature == "coral":
            height = rng.choice([2, 3, 4])
            for row in range(GROUND_ROW - height, GROUND_ROW):
                level.set(column, row, HARD_BLOCK)
            column += 1
        elif feature == "pit":
            gap = rng.choice([2, 3])
            level.ground(column, column + gap - 1, EMPTY)
            column += gap
        else:
            column += blocks_in_the_air(level, rng, column, 8)
        column += rng.randint(4, 9)
    enemies(level, rng, 12, length - 30)


KINDS = {
    "overground": overground,
    "underground": underground,
    "treetops": treetops,
    "castle": castle,
    "bridge": bridge,
    "water": water,
}


def create_level(number):
    kind, length = LEVELS[number]
    rng = random.Random(number)
    level = Level(length + WIDTH_OF_FINISH)
    level.enemy_kinds = enemy_kinds(number, kind)
    # A random generator of its own, so that the kinds of enemies do not change the level
    level.enemy_kind_random = random.Random(100 + number)
    KINDS[kind](level, rng, length)
    # Every level has a question block near the start
    level.set(10, 9, QUESTION)
    # Clear the start, so the player does not start inside something
    for column in range(0, 8):
        for row in range(3, GROUND_ROW):
            if level.get(column, row) != PLAYER_START:
                level.set(column, row, EMPTY)
        level.ground(column, column)
    if kind == "castle":
        for column in range(0, 8):
            level.ground(column, column, HARD_BLOCK)
    level.set(2, GROUND_ROW - 1, PLAYER_START)
    # The end: flat ground, then the finish blocks
    for column in range(length - 12, length):
        for row in range(0, HEIGHT):
            level.set(column, row, EMPTY)
    level.ground(length - 12, length - 1)
    for column in range(length, length + WIDTH_OF_FINISH):
        level.ground(column, column)
        level.set(column, GROUND_ROW, FINISH)
    hazards(level, number, kind, length)
    # As in a famous platform game, some levels have an extra life in a question block
    if kind in ("overground", "underground"):
        questions = [
            (column, row)
            for column in range(40, length - 30)
            for row in range(HEIGHT)
            if level.get(column, row) == QUESTION
        ]
        if questions:
            column, row = questions[0]
            level.set(column, row, EXTRA_LIFE_BLOCK)
    if kind not in ("overground", "treetops", "bridge"):
        final_staircase(level, length - 20, 4)
    return level


# Level 1, similar to level 1-1 of a famous platform game, row by row, from the top.
# Every character is a tile:
LEVEL_1_TILES = {
    ".": EMPTY,
    "#": GROUND,
    "b": BRICK,
    "?": QUESTION,
    "H": HARD_BLOCK,
    "[": PIPE_TOP_LEFT,
    "]": PIPE_TOP_RIGHT,
    "{": PIPE_LEFT,
    "}": PIPE_RIGHT,
    "P": PLAYER_START,
    "w": WALK_ENEMY,
    "F": FINISH,
    "p": POWER_UP_BLOCK,
    "s": STAR_BLOCK,
    "l": EXTRA_LIFE_BLOCK,
    "S": SHELL_ENEMY,
}
LEVEL_1 = [
    "..............................................................................................................................................................................................................................",
    "..............................................................................................................................................................................................................................",
    "..............................................................................................................................................................................................................................",
    "..............................................................................................................................................................................................................................",
    "................................................................................w.w...........................................................................................................................................",
    "......................?.........................................................bbbbbbbb...bbb?..............p...........bbb....b??b........................................................HH................................",
    "...........................................................................................................................................................................................HHH................................",
    "..........................................................................................................................................................................................HHHH................................",
    "................................................................l........................................................................................................................HHHHH................................",
    "................p...bpb?b.....................[].........[]..................ppb..............b.....bs....p..?..?.....b..........sb......H..H..........HH..H............bb?b............HHHHHH................................",
    "......................................[]......{}.........{}.............................................................................HH..HH........HHH..HH..........................HHHHHHH................................",
    "............................[]........{}......{}.........{}............................................................................HHH..HHH......HHHH..HHH.....[]..............[].HHHHHHHH................................",
    "...P..................w.....{}........{}w.....{}...w.w...{}......................................w.w.......S.w....w.w.......w.w.w.w...HHHH..HHHH....HHHHH..HHHH....{}.........w.w..{}HHHHHHHHH........H.......................",
    "#####################################################################..###############...################################################################..#########################################################FFFFFFFFFF",
    "#####################################################################..###############...################################################################..#########################################################FFFFFFFFFF",
]


def level_1():
    """Level 1, similar to level 1-1 of a famous platform game"""
    level = Level(len(LEVEL_1[0]))
    for row, line in enumerate(LEVEL_1):
        for column, character in enumerate(line):
            level.set(column, row, LEVEL_1_TILES[character])
    return level


def main():
    for number in range(1, len(LEVELS) + 2):
        level = level_1() if number == 1 else create_level(number)
        with open(f"assets/levels/level_{number}.tmx", "w") as file:
            file.write(level.to_tmx())
    # Then make sure every level has enough power-ups
    import ensure_power_ups
    ensure_power_ups.main()


if __name__ == "__main__":
    main()
