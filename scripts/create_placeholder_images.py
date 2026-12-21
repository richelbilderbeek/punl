#!/usr/bin/env python3
"""Create the placeholder images used by Super Ardean Brothers.

All images are SVG files that are mostly an outline, with a thick line.
Each tile has its own color.
Each tile and sprite is 16x16 SVG units,
the same size as the sprites of a famous platform game.

Usage, from the root of the repository:

    python3 scripts/create_placeholder_images.py
"""

from enemy_outlines import OUTLINES, enemy_svg, tile_fill, tile_shapes

SIZE = 16
STROKE = 'fill="none" stroke-width="1.5" stroke-linejoin="round" stroke-linecap="round"'

# Each sprite is one outline, without lines inside it
PLAYER = (
    '<path d="M6 1 L10 1 L10 5.5 L13.5 8.5 L12.5 10 L10 8.5 L10 10.5 L11.5 15 '
    'L9 15 L8 12 L7 15 L4.5 15 L6 10.5 L6 8.5 L3.5 10 L2.5 8.5 L6 5.5 Z"/>'
)

def lighter(color, amount=0.35):
    """A lighter version of a color such as '#c06020', mixed with white"""
    channels = [int(color[i:i + 2], 16) for i in (1, 3, 5)]
    return "#" + "".join(f"{round(c + (255 - c) * amount):02x}" for c in channels)


def outline(color, horizontal, vertical, horizontal_color=None):
    """The outline of a block: the horizontal lines are a bit lighter than the vertical lines.
    The vertical lines have the color of the tile, set on the group of the tile"""
    parts = []
    if horizontal:
        parts.append(f'<path class="horizontal" stroke="{horizontal_color or lighter(color)}" d="{horizontal}"/>')
    parts.append(f'<path class="vertical" d="{vertical}"/>')
    return "".join(parts)


BLOCK_HORIZONTAL = "M1 1 L15 1 M1 15 L15 15"
QUESTION_HORIZONTAL = "M1 4 Q1 1 4 1 L12 1 Q15 1 15 4 M1 12 Q1 15 4 15 L12 15 Q15 15 15 12"
QUESTION_VERTICAL = "M1 4 L1 12 M15 4 L15 12"
BLOCK_VERTICAL = "M1 1 L1 15 M15 1 L15 15"

# Must be in the same order as `Tile::ALL` in `src/level.rs`, without `Tile::Empty`.
# Each tile has its own color, which is the color of its vertical lines.
# The lower part of a pipe is a bit darker than its top
TILES = [
    ("ground", "#c06020", outline("#c06020", BLOCK_HORIZONTAL, BLOCK_VERTICAL)),
    ("brick", "#ff5030", outline("#ff5030", BLOCK_HORIZONTAL, BLOCK_VERTICAL)),
    ("question", "#e0b000", outline("#e0b000", QUESTION_HORIZONTAL, QUESTION_VERTICAL)),
    ("hard_block", "#a08060", outline("#a08060", BLOCK_HORIZONTAL, BLOCK_VERTICAL)),
    ("pipe_top_left", "#00e000", outline("#00e000", "M16 1 L1 1 M1 7 L3 7", "M1 1 L1 7 M3 7 L3 16")),
    ("pipe_top_right", "#00b070", outline("#00b070", "M0 1 L15 1 M15 7 L13 7", "M15 1 L15 7 M13 7 L13 16")),
    ("pipe_left", "#00a800", outline("#00a800", None, "M3 0 L3 16")),
    ("pipe_right", "#007850", outline("#007850", None, "M13 0 L13 16")),
    ("player_start", "#ff40ff", PLAYER),
    ("walk_enemy", OUTLINES["walk_enemy"][0], tile_shapes("walk_enemy")),
    ("finish", "#d8d8d8", outline("#d8d8d8", BLOCK_HORIZONTAL, BLOCK_VERTICAL, "#ffffff")),
    # Question blocks with something in them look almost the same as a question block
    ("power_up_block", "#e0b400", outline("#e0b400", QUESTION_HORIZONTAL, QUESTION_VERTICAL)),
    ("star_block", "#e0b800", outline("#e0b800", QUESTION_HORIZONTAL, QUESTION_VERTICAL)),
    ("extra_life_block", "#e0bc00", outline("#e0bc00", QUESTION_HORIZONTAL, QUESTION_VERTICAL)),
    # A pipe with an enemy looks like a pipe, with a hole in the middle of its top,
    # wide enough for a plant_enemy (16 pixels wide) to come out of it.
    # Below the hole is a space for the plant, as deep as the plant:
    # its sides go down through the top tiles, and it ends in the tiles below these
    ("enemy_pipe_top_left", "#00d800", outline("#00d800", "M6 1 L1 1 M1 7 L3 7", "M1 1 L1 7 M3 7 L3 16 M6 1 L6 16")),
    ("enemy_pipe_top_right", "#00a868", outline("#00a868", "M10 1 L15 1 M15 7 L13 7", "M15 1 L15 7 M13 7 L13 16 M10 1 L10 16")),
    ("enemy_pipe_left", "#00a000", outline("#00a000", "M6 8.5 L16 8.5", "M3 0 L3 16 M6 0 L6 8.5", lighter("#00a000", 0.55))),
    ("enemy_pipe_right", "#007048", outline("#007048", "M0 8.5 L10 8.5", "M13 0 L13 16 M10 0 L10 8.5", lighter("#007048", 0.55))),
]


def svg(width, height, body):
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" '
        f'viewBox="0 0 {width} {height}">\n{body}\n</svg>\n'
    )


def group(color, shapes, x=0, name=None):
    identifier = f' id="{name}"' if name else ""
    return f'<g{identifier} transform="translate({x} 0)" stroke="{color}" {STROKE}>{shapes}</g>'


# The player's outline looks like the continuous track of a tank:
# thick dark dashes alternate with thin light dashes.
# The game moves the dashes along the outline, by changing the stroke-dashoffset,
# so that the player seems to drive itself
TRACK_DASH = 6


# The cross is an item, made of horizontal and vertical lines.
# These are the corners of its outline, going around clockwise
CROSS_CORNERS = [
    (6, 1), (10, 1), (10, 6), (15, 6), (15, 10), (10, 10),
    (10, 15), (6, 15), (6, 10), (1, 10), (1, 6), (6, 6),
]
CROSS = '<path d="M' + " L".join(f"{x} {y}" for x, y in CROSS_CORNERS) + ' Z"/>'


def cells_outline(cells, size, offset):
    """The outline of a shape made of square cells, as horizontal and vertical lines.
    Edges that two cells share are inside the shape, so they are not drawn"""
    edges = {}
    for x, y in cells:
        x0, y0 = offset + x * size, offset + y * size
        x1, y1 = x0 + size, y0 + size
        for edge in [((x0, y0), (x1, y0)), ((x0, y1), (x1, y1)), ((x0, y0), (x0, y1)), ((x1, y0), (x1, y1))]:
            edges[edge] = edges.get(edge, 0) + 1
    outline = [edge for edge, count in edges.items() if count == 1]
    horizontal = " ".join(f"M{a[0]:g} {a[1]:g} L{b[0]:g} {b[1]:g}" for a, b in outline if a[1] == b[1])
    vertical = " ".join(f"M{a[0]:g} {a[1]:g} L{b[0]:g} {b[1]:g}" for a, b in outline if a[0] == b[0])
    return horizontal, vertical


# The fire flower is an item: a flower made of square cells,
# so it has horizontal and vertical lines only.
# Its horizontal lines are yellow, its vertical lines red
FIRE_FLOWER_CELLS = (
    [(x, y) for x in range(2, 6) for y in range(0, 3)]  # the flower
    + [(3, y) for y in range(3, 8)] + [(4, y) for y in range(3, 8)]  # the stem
    + [(1, 5), (2, 5), (5, 5), (6, 5), (1, 6), (6, 6)]  # the leaves
)
FIRE_FLOWER_COLOR = "#ff3030"
FIRE_FLOWER_HORIZONTAL_COLOR = "#ffd000"


def fire_flower_outline():
    horizontal, vertical = cells_outline(FIRE_FLOWER_CELLS, 1.75, 1)
    return (
        f'<path class="horizontal" stroke="{FIRE_FLOWER_HORIZONTAL_COLOR}" stroke-linecap="square" d="{horizontal}"/>'
        f'<path class="vertical" stroke-linecap="square" d="{vertical}"/>'
    )


# The extra life is an item: a blocky heart, made of square cells,
# so it has horizontal and vertical lines only.
# Its vertical lines are darker green than its horizontal lines
EXTRA_LIFE_ROWS = [
    ".##..##.",
    "########",
    "########",
    "########",
    ".######.",
    "..####..",
    "...##...",
]
EXTRA_LIFE_COLOR = "#20a020"
EXTRA_LIFE_HORIZONTAL_COLOR = "#60e060"


def extra_life_outline():
    cells = [(x, y) for y, row in enumerate(EXTRA_LIFE_ROWS) for x, cell in enumerate(row) if cell == "#"]
    horizontal, vertical = cells_outline(cells, 1.75, 1)
    return (
        f'<path class="horizontal" stroke="{EXTRA_LIFE_HORIZONTAL_COLOR}" stroke-linecap="square" d="{horizontal}"/>'
        f'<path class="vertical" stroke-linecap="square" d="{vertical}"/>'
    )


# The star is an item: an X shaped star with four points,
# made of square cells, so it has horizontal and vertical lines only.
# Its horizontal lines are white, its vertical lines light red
STAR_CELLS = [(x, y) for x in range(8) for y in range(8) if abs(x - y) <= 1 or abs(x + y - 7) <= 1]
STAR_COLOR = "#ff9090"
STAR_HORIZONTAL_COLOR = "#ffffff"


def star_outline():
    horizontal, vertical = cells_outline(STAR_CELLS, 1.75, 1)
    return (
        f'<path class="horizontal" stroke="{STAR_HORIZONTAL_COLOR}" stroke-linecap="square" d="{horizontal}"/>'
        f'<path class="vertical" stroke-linecap="square" d="{vertical}"/>'
    )


def with_track(shape, colors=("#ff3030", "#ffd0d0")):
    """An outline that looks like the continuous track of a tank, in two alternating colors"""
    thick = (
        f'<g stroke="{colors[0]}" fill="none" stroke-width="0.75" stroke-linejoin="round" '
        f'stroke-dasharray="{TRACK_DASH} {TRACK_DASH}" stroke-dashoffset="0">{shape}</g>'
    )
    thin = (
        f'<g stroke="{colors[1]}" fill="none" stroke-width="0.75" stroke-linejoin="round" '
        f'stroke-dasharray="{TRACK_DASH} {TRACK_DASH}" stroke-dashoffset="{TRACK_DASH}">{shape}</g>'
    )
    return thick + "\n" + thin


# The enemies that can be put in a level have a tile in the tileset, that marks where they start
ENEMY_TILES = [
    "shell_enemy", "beetle_enemy", "flying_shell_enemy", "spike_enemy",
    "fish_enemy", "squid_enemy", "bullet_enemy", "lava_ball_enemy", "fire_bar_enemy",
    "hammer_enemy", "cloud_enemy", "boss_enemy",
]

TILES.extend((name, OUTLINES[name][0], tile_shapes(name)) for name in ENEMY_TILES)


# In level design, with Tiled, tiles show what they will be in the game:
# blocks are filled in, and every kind of question block has its own letter.
# The game itself only uses the outlines, of tileset.svg
DESIGN_FILLED = [
    "ground", "brick", "hard_block", "pipe_top_left", "pipe_top_right", "pipe_left", "pipe_right",
    "enemy_pipe_top_left", "enemy_pipe_top_right", "enemy_pipe_left", "enemy_pipe_right", "finish",
]
DESIGN_LETTERS = {
    "question": "?",
    "power_up_block": "P",
    "star_block": "S",
    "extra_life_block": "+1",
}


def design_tile(name, color, shapes):
    """A tile for level design: its outline, with information inside"""
    inside = ""
    # Enemies are fully filled in
    if name in OUTLINES:
        inside += tile_fill(name)
    if name in DESIGN_FILLED:
        inside += f'<rect x="1" y="1" width="14" height="14" fill="{color}" fill-opacity="0.4" stroke="none"/>'
    if name in DESIGN_LETTERS:
        size = 9 if len(DESIGN_LETTERS[name]) == 1 else 7
        inside += (
            f'<text x="8" y="12" font-family="sans-serif" font-weight="bold" font-size="{size}" '
            f'text-anchor="middle" fill="{color}" stroke="none">{DESIGN_LETTERS[name]}</text>'
        )
    return inside + shapes


def write(path, text):
    with open(path, "w") as file:
        file.write(text)


def main():
    tiles = "\n".join(group(color, shapes, index * SIZE, name) for index, (name, color, shapes) in enumerate(TILES))
    # Player 1 is Yendred, in reds. Player 2 is Drabk, in greens
    player_1 = svg(SIZE, SIZE, with_track(PLAYER))
    player_2 = svg(SIZE, SIZE, with_track(PLAYER, ("#20c020", "#c0ffc0")))
    cross = svg(SIZE, SIZE, with_track(CROSS))
    write("assets/levels/tileset.svg", svg(SIZE * len(TILES), SIZE, tiles))
    design_tiles = "\n".join(
        group(color, design_tile(name, color, shapes), index * SIZE, name)
        for index, (name, color, shapes) in enumerate(TILES)
    )
    write("assets/levels/tileset_design.svg", svg(SIZE * len(TILES), SIZE, design_tiles))
    write("assets/sprites/player_1.svg", player_1)
    write("assets/sprites/player_2.svg", player_2)
    write("assets/sprites/cross.svg", cross)
    star = group(STAR_COLOR, star_outline()).replace('stroke-width="1.5"', 'stroke-width="0.75"')
    write("assets/sprites/star.svg", svg(SIZE, SIZE, star))
    fire_flower = group(FIRE_FLOWER_COLOR, fire_flower_outline()).replace('stroke-width="1.5"', 'stroke-width="0.75"')
    write("assets/sprites/fire_flower.svg", svg(SIZE, SIZE, fire_flower))
    extra_life = group(EXTRA_LIFE_COLOR, extra_life_outline()).replace('stroke-width="1.5"', 'stroke-width="0.75"')
    write("assets/sprites/extra_life.svg", svg(SIZE, SIZE, extra_life))
    # The players, filled in, with their moving outline: as drawn after taking a fire flower
    player_1_solid = f'<g fill="#a01818">{PLAYER}</g>\n' + with_track(PLAYER)
    write("assets/sprites/player_1_solid.svg", svg(SIZE, SIZE, player_1_solid))
    player_2_solid = f'<g fill="#187018">{PLAYER}</g>\n' + with_track(PLAYER, ("#20c020", "#c0ffc0"))
    write("assets/sprites/player_2_solid.svg", svg(SIZE, SIZE, player_2_solid))
    # The enemies, their shells, and what they throw
    for name in OUTLINES:
        write(f"assets/sprites/{name}.svg", enemy_svg(name))


if __name__ == "__main__":
    main()
