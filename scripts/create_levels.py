#!/usr/bin/env python3
"""Create all 16 levels, based on the levels of a famous platform game.

Level 1 is an original, easy level: a walk out of the city of Vanizla.
The levels go world by world: level 2 is world 1 level 2, level 5 is world 2 level 1,
and so on, up to level 16, which is world 4 level 4.
For levels that have two parts, only the bigger part is used.

Each level is recreated by its kind (overground, underground, treetops, city,
bridge or water, where water has no swimming yet) and its length,
not block for block.
Every level ends with a row of 10 finish blocks, that the player can reach:
steps are at most 4 blocks high and gaps at most 3 blocks wide.

Then every level is made to follow the rules for blocks and enemies:
floating blocks hang on a balloon, 4 tiles above the ground, and there are at most 30 of these.
Each level introduces a new type of enemy, and has 5 enemies more than the level before.

Usage, from the root of the repository:

  python3 scripts/create_levels.py
"""

import random

WIDTH_OF_FINISH = 10
HEIGHT = 15

# The Tiled global tile IDs, as in Tile::ALL in src/level.rs
EMPTY, GROUND, QUESTION = 0, 1, 2
PIPE_TOP_LEFT, PIPE_TOP_RIGHT, PIPE_LEFT, PIPE_RIGHT = 3, 4, 5, 6
PLAYER_START, WALK_ENEMY, FINISH, POWER_UP_BLOCK, EXTRA_LIFE_BLOCK = 7, 8, 9, 10, 11
ENEMY_PIPE_TOP_LEFT, ENEMY_PIPE_TOP_RIGHT, ENEMY_PIPE_LEFT, ENEMY_PIPE_RIGHT = 12, 13, 14, 15
SHELL_ENEMY, BEETLE_ENEMY, FLYING_SHELL_ENEMY, SPIKE_ENEMY = 16, 17, 18, 19
FISH_ENEMY, SQUID_ENEMY, BULLET_ENEMY, LAVA_BALL_ENEMY, FIRE_BAR_ENEMY = 20, 21, 22, 23, 24
HAMMER_ENEMY, CLOUD_ENEMY, BOSS_ENEMY = 25, 26, 27

# Bricks and hard blocks are only used while a level is made: in the end, these become
# ground blocks, or question blocks where these float on a balloon. Stars are not used
BRICK, HARD_BLOCK = 100, 101

# The rows of the ground: the player walks on row 13, standing in row 12
GROUND_ROW = 13

# For each level from 2 to 16: its kind and its length, in blocks, before the finish
LEVELS = {
    2: ("underground", 190),
    3: ("treetops", 150),
    4: ("city", 150),
    5: ("overground", 210),
    6: ("water", 180),
    7: ("bridge", 160),
    8: ("city", 170),
    9: ("overground", 210),
    10: ("overground", 210),
    # Levels 11 and 12 are swapped, so that level 11, which introduces the fire_bar_enemy,
    # is a city
    11: ("city", 170),
    12: ("treetops", 160),
    13: ("overground", 230),
    14: ("underground", 200),
    15: ("treetops", 150),
    16: ("city", 200),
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
        assert not any(tile in (BRICK, HARD_BLOCK) for row in self.tiles for tile in row)
        data = ",\n".join(",".join(str(tile) for tile in row) for row in self.tiles)
        tile_count = 33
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
    if kind == "city":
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
    if kind == "city" and number % 4 == 0:
        # The boss, on the bridge at the end of the city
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


def city(level, rng, length):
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
    # A bridge over a long pit, at the end of the city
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
    # The end of the bridge is held up too
    level.ground(length - 16, length - 15, HARD_BLOCK, 11)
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
    "city": city,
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
    if kind == "city":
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


# The tiles of a balloon, that holds a floating block in the air
BALLOON_TOP, BALLOON_BOTTOM = 28, 29

# A cannon block that points to the right. A bullet_enemy tile is one that points to the left
BULLET_ENEMY_RIGHT = 30

# The question blocks that the player triggers by pressing Down on them, in the ground
QUESTION_UP, POWER_UP_BLOCK_UP, EXTRA_LIFE_BLOCK_UP = 31, 32, 33

# The tiles that a player and enemies can stand on, as `Tile::is_solid` in src/level.rs
SOLID = {
    GROUND, BRICK, QUESTION, HARD_BLOCK, PIPE_TOP_LEFT, PIPE_TOP_RIGHT, PIPE_LEFT, PIPE_RIGHT,
    FINISH, POWER_UP_BLOCK, EXTRA_LIFE_BLOCK, BRICK, HARD_BLOCK,
    ENEMY_PIPE_TOP_LEFT, ENEMY_PIPE_TOP_RIGHT, ENEMY_PIPE_LEFT, ENEMY_PIPE_RIGHT,
    # Cannon blocks
    BULLET_ENEMY, BULLET_ENEMY_RIGHT,
    # Question blocks that the player triggers by pressing Down on them
    QUESTION_UP, POWER_UP_BLOCK_UP, EXTRA_LIFE_BLOCK_UP,
}

# The most floating blocks a level has, and the fewest
MAX_FLOATING = 30
MIN_FLOATING = 14

# The number of empty tiles between the ground and a floating block:
# a player can bump a floating block from below, but cannot jump on top of it
FLOATING_GAP = 4

# How much a floating block is worth keeping: the most valuable are kept first
VALUE = {EXTRA_LIFE_BLOCK: 5, POWER_UP_BLOCK: 3, QUESTION: 2, BRICK: 1}

# A plant_enemy is not a tile: it is in a pipe with an enemy
PLANT = "plant"

# The types of enemies, in the order that the levels introduce these
ENEMY_ORDER = [
    WALK_ENEMY, PLANT, SHELL_ENEMY, BEETLE_ENEMY, FLYING_SHELL_ENEMY, SPIKE_ENEMY,
    FISH_ENEMY, SQUID_ENEMY, BULLET_ENEMY, LAVA_BALL_ENEMY, FIRE_BAR_ENEMY,
    HAMMER_ENEMY, CLOUD_ENEMY, BOSS_ENEMY,
]

# Where each type of enemy starts: standing on something, in a pit, in the air or in the sky
PLACE = {
    WALK_ENEMY: "stand", SHELL_ENEMY: "stand", BEETLE_ENEMY: "stand",
    FLYING_SHELL_ENEMY: "stand", SPIKE_ENEMY: "stand", BULLET_ENEMY: "stand",
    HAMMER_ENEMY: "stand", BOSS_ENEMY: "stand",
    FISH_ENEMY: "pit", LAVA_BALL_ENEMY: "pit",
    SQUID_ENEMY: "air", FIRE_BAR_ENEMY: "hang",
    CLOUD_ENEMY: "sky",
    PLANT: "pipe",
}

# Enemies and blocks are not put this close to the start or the finish
MARGIN = 12


def number_of_enemies(number):
    """Level 1 has 20 enemies, and every next level has 5 more"""
    return 20 + 5 * (number - 1)


def is_solid(level, column, row):
    if not (0 <= column < level.width and 0 <= row < level.height):
        return False
    return level.get(column, row) in SOLID


def floating_blocks(level):
    """The blocks that are not connected to the bottom of the level by other blocks"""
    connected = set()
    todo = [(column, level.height - 1) for column in range(level.width)]
    while todo:
        column, row = todo.pop()
        if (column, row) in connected or not is_solid(level, column, row):
            continue
        connected.add((column, row))
        todo += [(column - 1, row), (column + 1, row), (column, row - 1), (column, row + 1)]
    return [
        (column, row)
        for column in range(level.width)
        for row in range(level.height)
        if is_solid(level, column, row) and (column, row) not in connected
    ]


def ground_below(level, column):
    """The highest row with a block in a column, if any"""
    for row in range(level.height):
        if is_solid(level, column, row):
            return row
    return None


def floating_place(level, column):
    """The row where a block in this column would float on a balloon, if it can"""
    if column < 8 or column >= level.width - WIDTH_OF_FINISH - MARGIN:
        return None
    ground = ground_below(level, column)
    if ground is None:
        return None
    row = ground - FLOATING_GAP - 1
    if row - 2 < 0:
        return None
    # The balloon, the block and the space below it are free
    if any(level.get(column, above) not in (EMPTY,) + tuple(ENEMY_TILES) for above in range(row - 2, ground)):
        return None
    # No walkable tile in the 4 rows below it, also not up to two columns to its side,
    # from where the player could jump on top of it
    if any(is_solid(level, side, below)
           for side in range(column - 2, column + 3) for below in range(row + 1, row + 1 + FLOATING_GAP)):
        return None
    # The block does not touch the blocks next to it, apart from other floating blocks
    for side in (column - 1, column + 1):
        if is_solid(level, side, row) and level.get(side, row - 1) != BALLOON_BOTTOM:
            return None
    return row


def raise_right_sides_of_gaps(level):
    """The left side of a gap is never higher than its right side, so that players can see the gaps.
    Where it is, the right side is raised up to the height of the left side"""
    column = 1
    while column < level.width - 1:
        if ground_below(level, column) is not None or ground_below(level, column - 1) is None:
            column += 1
            continue
        end = column
        while end < level.width and ground_below(level, end) is None:
            end += 1
        left, right = ground_below(level, column - 1), ground_below(level, end)
        if left < right:
            tile = level.get(end, right)
            for row in range(left, right):
                level.set(end, row, tile)
        column = end + 1


def remove_floating_blocks(level):
    """Remove the floating blocks, and return the most valuable block of each column.
    Floating blocks that the player cannot bump, such as ceilings, are not returned"""
    removed = {}
    for column, row in floating_blocks(level):
        tile = level.get(column, row)
        level.set(column, row, EMPTY)
        # Only blocks the player could bump are kept: no ceilings
        if tile in VALUE and (tile != BRICK or row >= 6):
            if VALUE[tile] > VALUE.get(removed.get(column), 0):
                removed[column] = tile
    return removed


def float_blocks_on_balloons(level, removed, rng):
    """No free-floating ceilings: every floating block hangs on a balloon, 4 tiles above the
    ground below it. The blocks that were removed are put back first"""
    # The most valuable blocks first, from left to right
    wanted = sorted(removed.items(), key=lambda item: (-VALUE[item[1]], item[0]))
    placed = 0
    for column, tile in wanted:
        if placed == MAX_FLOATING:
            break
        row = floating_place(level, column)
        if row is not None:
            put_floating_block(level, column, row, tile)
            placed += 1
    # Every level has some floating blocks, for the power-ups
    columns = list(range(level.width))
    rng.shuffle(columns)
    for column in columns:
        if placed >= MIN_FLOATING:
            break
        row = floating_place(level, column)
        if row is not None:
            put_floating_block(level, column, row, rng.choice([BRICK, QUESTION]))
            placed += 1


def put_floating_block(level, column, row, tile):
    level.set(column, row, tile)
    level.set(column, row - 1, BALLOON_BOTTOM)
    level.set(column, row - 2, BALLOON_TOP)


ENEMY_TILES = [
    WALK_ENEMY, SHELL_ENEMY, BEETLE_ENEMY, FLYING_SHELL_ENEMY, SPIKE_ENEMY, FISH_ENEMY,
    SQUID_ENEMY, BULLET_ENEMY, LAVA_BALL_ENEMY, FIRE_BAR_ENEMY, HAMMER_ENEMY, CLOUD_ENEMY,
    BOSS_ENEMY,
]


def in_middle(level, column):
    return MARGIN <= column < level.width - WIDTH_OF_FINISH - MARGIN


def enemies_of(level):
    """Where the enemies of each type are: a plant_enemy by the top left of its pipe"""
    found = {kind: [] for kind in ENEMY_ORDER}
    for row in range(level.height):
        for column in range(level.width):
            tile = level.get(column, row)
            if tile in ENEMY_TILES:
                found[tile].append((column, row))
            elif tile == BULLET_ENEMY_RIGHT:
                found[BULLET_ENEMY].append((column, row))
            elif tile == ENEMY_PIPE_TOP_LEFT:
                found[PLANT].append((column, row))
    return found


def remove_enemy(level, kind, column, row):
    if kind == FIRE_BAR_ENEMY and row >= 2 and level.get(column, row - 1) == BALLOON_BOTTOM:
        # Its balloon is gone too
        level.set(column, row - 1, EMPTY)
        level.set(column, row - 2, EMPTY)
    if kind == PLANT:
        # The pipe stays, without an enemy
        level.set(column, row, PIPE_TOP_LEFT)
        level.set(column + 1, row, PIPE_TOP_RIGHT)
        level.set(column, row + 1, PIPE_LEFT)
        level.set(column + 1, row + 1, PIPE_RIGHT)
    else:
        level.set(column, row, EMPTY)


def free(level, column, row):
    return 0 <= row < level.height and level.get(column, row) == EMPTY


def nothing_around(level, column, row):
    return all(
        free(level, column + dx, row + dy) for dx in (-1, 0, 1) for dy in (-1, 0, 1)
    )


def places_for(level, kind):
    """Where an enemy of this type can start"""
    place = PLACE[kind]
    places = []
    for column in range(level.width):
        if not in_middle(level, column):
            continue
        if place == "stand":
            for row in range(1, level.height - 1):
                below = level.get(column, row + 1)
                if free(level, column, row) and free(level, column, row - 1) \
                        and below in SOLID and below != FINISH \
                        and (kind != BULLET_ENEMY or cannon_fits(level, column, row)):
                    places.append((column, row))
        elif place == "pit":
            bottom = level.height - 1
            if free(level, column, bottom) and free(level, column, bottom - 1):
                places.append((column, bottom))
        elif place == "air":
            ground = ground_below(level, column)
            if ground is not None:
                row = ground - 4
                if row >= 2 and nothing_around(level, column, row):
                    places.append((column, row))
        elif place == "hang":
            # A fire bar hangs from a block on a balloon, away from other fire bars
            row = floating_place(level, column)
            if row is not None and not any(
                level.get(near, other) == FIRE_BAR_ENEMY
                for near in range(column - 4, column + 5) for other in range(level.height)
                if 0 <= near < level.width
            ):
                places.append((column, row))
        elif place == "sky":
            if nothing_around(level, column, 3) and column % 3 == 0:
                places.append((column, 3))
        elif place == "pipe":
            for row in range(level.height - 1):
                if level.get(column, row) == PIPE_TOP_LEFT and level.get(column, row + 1) == PIPE_LEFT:
                    places.append((column, row))
    return places


def cannon_fits(level, column, row):
    """A cannon block is a solid block: it stands on flat ground, with room at both sides for
    its bullets, and not near a floating block, so that the player cannot jump on top of that"""
    return all(free(level, side, row) and is_solid(level, side, row + 1) for side in (column - 1, column + 1)) \
        and not any(level.get(near, above - 1) == BALLOON_BOTTOM
                    for near in range(column - 2, column + 3) for above in range(row - 4, row)
                    if 0 <= near < level.width and above >= 1)


def carve_pit(level, rng):
    """A pit, two tiles wide, in flat ground with nothing above it"""
    bottom = level.height - 1
    candidates = []
    for column in range(MARGIN, level.width - WIDTH_OF_FINISH - MARGIN - 1):
        if all(is_solid(level, near, bottom) for near in range(column - 2, column + 4)) and all(
            level.get(near, row) == EMPTY
            for near in (column, column + 1)
            for row in range(0, GROUND_ROW)
        ) and all(level.get(near, row) in (GROUND, HARD_BLOCK)
                  for near in (column, column + 1) for row in range(GROUND_ROW, level.height)) \
                and ground_below(level, column - 1) >= ground_below(level, column + 2):
            # The left side of the pit is not higher than its right side
            candidates.append(column)
    if not candidates:
        return False
    column = rng.choice(candidates)
    level.ground(column, column + 1, EMPTY, 0)
    return True


def build_pipe(level, rng):
    """A pipe, two tiles high, on flat ground with nothing above it"""
    candidates = []
    for column in range(MARGIN, level.width - WIDTH_OF_FINISH - MARGIN - 1):
        ground = ground_below(level, column)
        # Flat ground around the pipe, so that the player can always walk up to it
        if ground is None or ground < 4 or any(
            ground_below(level, near) != ground for near in range(column - 1, column + 3)
        ):
            continue
        if all(level.get(near, row) == EMPTY
               for near in range(column - 1, column + 3) for row in range(0, ground)
               if 0 <= near < level.width) and not any(
            level.get(near, row) == BALLOON_BOTTOM
            for near in range(column - 2, column + 4) for row in range(level.height)
            if 0 <= near < level.width
        ):
            candidates.append((column, ground))
    if not candidates:
        return False
    column, ground = rng.choice(candidates)
    level.pipe(column, 2, top=ground)
    remove_enemy(level, PLANT, column, ground - 2)
    return True


def add_enemy(level, kind, rng):
    """Put an enemy of a type in the level, if there is room for it"""
    places = places_for(level, kind)
    if not places:
        made = carve_pit(level, rng) if PLACE[kind] == "pit" else (
            build_pipe(level, rng) if kind == PLANT else False)
        if not made:
            return False
        places = places_for(level, kind)
    # Fire bars are packed from left to right, so that as many fit as can be
    column, row = min(places) if PLACE[kind] == "hang" else rng.choice(places)
    if kind == PLANT:
        level.set(column, row, ENEMY_PIPE_TOP_LEFT)
        level.set(column + 1, row, ENEMY_PIPE_TOP_RIGHT)
        level.set(column, row + 1, ENEMY_PIPE_LEFT)
        level.set(column + 1, row + 1, ENEMY_PIPE_RIGHT)
    elif kind == FIRE_BAR_ENEMY:
        put_floating_block(level, column, row, FIRE_BAR_ENEMY)
    elif kind == BULLET_ENEMY:
        # A cannon block points to the left or to the right
        level.set(column, row, rng.choice([BULLET_ENEMY, BULLET_ENEMY_RIGHT]))
    else:
        level.set(column, row, kind)
    return True


def wanted_enemies(number, rng):
    """How many enemies of each type a level has.
    Each level introduces a new type of enemy, of which there are at least 1 in 3 enemies.
    The other enemies are of the types that earlier levels introduced.
    After all types are introduced, there are random amounts of each type.
    Fire bars are only in cities"""
    total = number_of_enemies(number)
    wanted = {kind: 0 for kind in ENEMY_ORDER}
    city = LEVELS.get(number, ("overground",))[0] == "city"
    possible = [kind for kind in ENEMY_ORDER if city or kind != FIRE_BAR_ENEMY]
    if number <= len(ENEMY_ORDER):
        known = [kind for kind in ENEMY_ORDER[:number - 1] if kind in possible]
        new = ENEMY_ORDER[number - 1]
        wanted[new] = total if not known else -(-total // 3)
        for _ in range(total - wanted[new]):
            wanted[rng.choice(known)] += 1
    else:
        for kind in possible:
            wanted[kind] = 1
        for _ in range(total - len(possible)):
            wanted[rng.choice(possible)] += 1
    return wanted


def put_enemies(level, number, wanted, kinds, rng):
    """Keep the enemies of these kinds that are already in the level where possible,
    and add or remove enemies until each kind has the number it should have"""
    for kind, places in enemies_of(level).items():
        if kind not in kinds:
            continue
        if kind == FIRE_BAR_ENEMY:
            # A fire bar is put back on a block with a balloon
            for column, row in places:
                remove_enemy(level, kind, column, row)
            continue
        rng.shuffle(places)
        for column, row in places[wanted[kind]:]:
            remove_enemy(level, kind, column, row)
    # The enemies that are hardest to place first
    # Cannon blocks need the most room of what stands
    order = ["pipe", "pit", "hang", "sky", "air", "stand"]
    for kind in sorted(kinds, key=lambda kind: (order.index(PLACE[kind]), kind != BULLET_ENEMY)):
        while len(enemies_of(level)[kind]) < wanted[kind]:
            if not add_enemy(level, kind, rng):
                raise RuntimeError(f"No room for enemy {kind} in level {number}")


def put_question_blocks_up(level, rng):
    """Question blocks that the player triggers by pressing Down on them, in the ground:
    a power-up block and one other kind"""
    places = [
        (column, row)
        for column in range(level.width) if in_middle(level, column)
        for row in [ground_below(level, column)] if row is not None and row >= 1
        if level.get(column, row) in (GROUND, HARD_BLOCK) and not is_solid(level, column, row - 1)
        and is_solid(level, column, row + 1)
        and level.get(column - 1, row) in (GROUND, HARD_BLOCK)
        and level.get(column + 1, row) in (GROUND, HARD_BLOCK)
    ]
    rng.shuffle(places)
    kinds = [POWER_UP_BLOCK_UP, rng.choice([QUESTION_UP, EXTRA_LIFE_BLOCK_UP])]
    # Always between two regular ground blocks, also after another one has been put
    for kind in kinds:
        for column, row in places:
            if level.get(column - 1, row) in (GROUND, HARD_BLOCK) and \
                    level.get(column + 1, row) in (GROUND, HARD_BLOCK) and \
                    level.get(column, row) in (GROUND, HARD_BLOCK):
                level.set(column, row, kind)
                break


def without_bricks_and_hard_blocks(level):
    """There are no brick blocks and no hard blocks: these become ground blocks,
    apart from a brick that floats on a balloon, which becomes a question block"""
    for row in range(level.height):
        for column in range(level.width):
            tile = level.get(column, row)
            if tile == BRICK and row > 0 and level.get(column, row - 1) == BALLOON_BOTTOM:
                level.set(column, row, QUESTION)
            elif tile in (BRICK, HARD_BLOCK):
                level.set(column, row, GROUND)


def finish_level(level, number):
    """Make a level follow the rules for blocks and enemies"""
    rng = random.Random(1000 + number)
    raise_right_sides_of_gaps(level)
    wanted = wanted_enemies(number, rng)
    # Plants first, as their pipes change the level, and fire bars, as these need the most room,
    # then the floating blocks, then the other enemies
    removed = remove_floating_blocks(level)
    first = [PLANT, FIRE_BAR_ENEMY]
    put_enemies(level, number, wanted, first, rng)
    float_blocks_on_balloons(level, removed, rng)
    put_enemies(level, number, wanted, [kind for kind in ENEMY_ORDER if kind not in first], rng)
    put_question_blocks_up(level, rng)
    without_bricks_and_hard_blocks(level)


# The length of level 1, in blocks, before the finish
LEVEL_1_LENGTH = 170


def level_1():
    """Level 1: a short, easy walk out of the city of Vanizla, over hills, small pits and pipes.
    It is the first level, so it has only walk_enemies and no pipes with an enemy"""
    length = LEVEL_1_LENGTH
    level = Level(length + WIDTH_OF_FINISH)
    level.ground(0, length - 1)
    level.set(3, GROUND_ROW - 1, PLAYER_START)
    # A first question block, to try out jumping
    level.set(12, 8, QUESTION)
    # Rolling hills: up one, up two, and down again
    level.ground(18, 23, top=12)
    level.ground(24, 29, top=11)
    level.ground(30, 33, top=12)
    level.set(26, 6, POWER_UP_BLOCK)
    # A first small pit, two blocks wide
    level.ground(40, 41, EMPTY, 0)
    # Up to a plateau, with blocks above it, and down again
    level.ground(47, 48, top=12)
    level.ground(49, 50, top=11)
    level.ground(51, 60, top=10)
    level.ground(61, 62, top=11)
    level.ground(63, 64, top=12)
    level.row_of(53, 55, 5, BRICK)
    level.set(54, 5, QUESTION)
    level.set(58, 5, POWER_UP_BLOCK)
    # Two empty pipes, a low one and a higher one
    for column, height in ((70, 2), (80, 3)):
        level.pipe(column, height)
        remove_enemy(level, PLANT, column, GROUND_ROW - height)
    level.row_of(74, 77, 8, BRICK)
    level.set(75, 8, POWER_UP_BLOCK)
    level.set(76, 8, QUESTION)
    # A valley, one block lower than the ground around it
    level.ground(88, 97, EMPTY, 0)
    level.ground(88, 97, top=HEIGHT - 1)
    level.set(92, 9, QUESTION)
    level.set(93, 9, POWER_UP_BLOCK)
    # A wider pit, three blocks wide, between two hills
    level.ground(102, 104, top=12)
    level.ground(105, 107, EMPTY, 0)
    level.ground(108, 110, top=12)
    # A mound of hard blocks to climb over
    level.stairs(116, 3)
    level.row_of(119, 120, GROUND_ROW - 3, HARD_BLOCK)
    level.row_of(119, 120, GROUND_ROW - 2, HARD_BLOCK)
    level.row_of(119, 120, GROUND_ROW - 1, HARD_BLOCK)
    level.stairs(121, 3, up=False)
    # A row of floating blocks, with treasure in them
    level.row_of(130, 136, 8, BRICK)
    level.set(131, 8, POWER_UP_BLOCK)
    level.set(133, 8, EXTRA_LIFE_BLOCK)
    level.set(135, 8, QUESTION)
    # A last small pit
    level.ground(142, 143, EMPTY, 0)
    # A ramp up, and a jump down to the finish
    level.ground(150, 151, top=12)
    level.ground(152, 153, top=11)
    level.ground(154, 155, top=10)
    level.ground(156, 157, top=9)
    level.ground(length, length + WIDTH_OF_FINISH - 1, FINISH)
    # Walk enemies, in groups that get bigger
    for column in (22, 36, 44, 56, 66, 67, 84, 94, 95, 112, 113, 125, 126, 138, 146, 147):
        row = next(row for row in range(HEIGHT) if level.get(column, row) != EMPTY) - 1
        level.set(column, row, WALK_ENEMY)
    return level


def main():
    for number in range(1, len(LEVELS) + 2):
        level = level_1() if number == 1 else create_level(number)
        finish_level(level, number)
        with open(f"assets/levels/level_{number}.tmx", "w") as file:
            file.write(level.to_tmx())
    # Then make sure every level has enough power-ups
    import ensure_power_ups
    ensure_power_ups.main()


if __name__ == "__main__":
    main()
