#!/usr/bin/env python3
"""Create the placeholder images used by Super Ardean Brothers.

All images are SVG files that are mostly an outline, with a thick line.
Each tile has its own color.
Each tile and sprite is 16x16 SVG units,
the same size as the sprites of a famous platform game.

Usage, from the root of the repository:

    python3 scripts/create_placeholder_images.py
"""

from enemy_outlines import OUTLINES, TILE_ONLY, enemy_svg, segments, solid_svg, tile_fill, tile_shapes

SIZE = 16
STROKE = 'fill="none" stroke-width="1.5" stroke-linejoin="round" stroke-linecap="round"'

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
# A question block that the player triggers by pressing Down on it has a peak at its top
QUESTION_UP_HORIZONTAL = "M1 4 Q1 1 4 1 L6 1 L8 -0.5 L10 1 L12 1 Q15 1 15 4 M1 12 Q1 15 4 15 L12 15 Q15 15 15 12"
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
    ("player_start", OUTLINES["player_start"][0], tile_shapes("player_start")),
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


# The enemies that can be put in a level have a tile in the tileset, that marks where they start
ENEMY_TILES = [
    "shell_enemy", "beetle_enemy", "flying_shell_enemy", "spike_enemy",
    "fish_enemy", "squid_enemy", "bullet_enemy", "lava_ball_enemy", "fire_bar_enemy",
    "hammer_enemy", "cloud_enemy", "boss_enemy",
]

TILES.extend((name, OUTLINES[name][0], tile_shapes(name)) for name in ENEMY_TILES)
# The tile of a fire_bar_enemy is the block that it hangs from
TILES[[name for name, _, _ in TILES].index("fire_bar_enemy")] = (
    "fire_bar_enemy", OUTLINES["fire_bar_enemy"][0], segments("fire_bar_block"))
# The tile of a bullet_enemy is a cannon block that points to the left
TILES[[name for name, _, _ in TILES].index("bullet_enemy")] = (
    "bullet_enemy", OUTLINES["bullet_enemy"][0], segments("cannon_left"))

# A balloon, that holds a block in the air, is two tiles: its top half and its bottom half,
# with the rope. Each tile shows its half of the balloon sprite. The bottom half has the lighter color
TILES.extend([
    ("balloon_top", OUTLINES["balloon"][0], segments("balloon")),
    ("balloon_bottom", OUTLINES["balloon"][1], segments("balloon", 1.0, (0.0, -16.0))),
])
# A cannon block that points to the right, in the lighter color of a bullet_enemy
TILES.append(("bullet_enemy_right", OUTLINES["bullet_enemy"][1], segments("cannon_right")))
# The question blocks that the player triggers by pressing Down on them
TILES.extend(
    (name, color, outline(color, QUESTION_UP_HORIZONTAL, QUESTION_VERTICAL))
    for name, color in (
        ("question_up", "#d09c00"),
        ("power_up_block_up", "#d0a000"),
        ("star_block_up", "#d0a400"),
        ("extra_life_block_up", "#d0a800"),
    )
)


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
    "question_up": "v?",
    "power_up_block_up": "vP",
    "star_block_up": "vS",
    "extra_life_block_up": "v+",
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


def ground_edges(index):
    """A ground block in the game, that shows the outline of the ground only:
    a line at each side where there is no ground next to it.
    The bits of the index are the sides with a line: 1 top, 2 right, 4 bottom, 8 left"""
    top, right, bottom, left = (bool(index & bit) for bit in (1, 2, 4, 8))
    # A line goes on to the side of the block where the ground goes on,
    # and to the outer side of the line at a corner
    x0, x1 = (0.25 if left else 0), (15.75 if right else 16)
    y0, y1 = (0.25 if top else 0), (15.75 if bottom else 16)
    horizontal = "".join(
        f"M{x0} {y} L{x1} {y} " for y, shown in ((1, top), (15, bottom)) if shown
    ).strip()
    vertical = "".join(
        f"M{x} {y0} L{x} {y1} " for x, shown in ((1, left), (15, right)) if shown
    ).strip()
    # Lines end flat, so that these do not show up in the image next to it in the tileset
    parts = []
    if horizontal:
        parts.append(
            f'<path class="horizontal" stroke="{lighter("#c06020")}" stroke-linecap="butt" d="{horizontal}"/>'
        )
    if vertical:
        parts.append(f'<path class="vertical" stroke-linecap="butt" d="{vertical}"/>')
    return "".join(parts)


# The ground blocks of the game, after the tiles in the tileset of the game
GROUND_EDGES = [(f"ground_edges_{index}", "#c06020", ground_edges(index)) for index in range(16)]


def main():
    game_tiles = TILES + GROUND_EDGES
    tiles = "\n".join(group(color, shapes, index * SIZE, name) for index, (name, color, shapes) in enumerate(game_tiles))
    # Player 1 is Yendred, in reds. Player 2 is Drabk, in greens
    write("assets/levels/tileset.svg", svg(SIZE * len(game_tiles), SIZE, tiles))
    design_tiles = "\n".join(
        group(color, design_tile(name, color, shapes), index * SIZE, name)
        for index, (name, color, shapes) in enumerate(TILES)
    )
    write("assets/levels/tileset_design.svg", svg(SIZE * len(TILES), SIZE, design_tiles))
    # The players, filled in, with their moving outline: as drawn after taking a fire flower
    write("assets/sprites/player_1_solid.svg", solid_svg("player_1", "#a01818"))
    write("assets/sprites/player_2_solid.svg", solid_svg("player_2", "#187018"))
    # The enemies, their shells, and what they throw
    for name in OUTLINES:
        if name not in TILE_ONLY:
            write(f"assets/sprites/{name}.svg", enemy_svg(name))


if __name__ == "__main__":
    main()
