#!/usr/bin/env python3
"""Create the placeholder images used by Punl: a 2D Journey.

All images are SVG files that are mostly an outline, with a thick line.
Each tile has its own color.
Each tile and sprite is 16x16 SVG units,
the same size as the sprites of a famous platform game.

Usage, from the root of the repository:

    python3 scripts/create_placeholder_images.py
"""

import os

from enemy_outlines import OUTLINES, TILE_ONLY, enemy_svg, segments, sprite_2d_svg, tile_fill, tile_shapes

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
# A crate that the player triggers by pressing Down on it has a peak at its top
QUESTION_UP_HORIZONTAL = "M0 1 L16 1"
BLOCK_VERTICAL = "M1 1 L1 15 M15 1 L15 15"

# Must be in the same order as `Tile::ALL` in `src/level.rs`, without `Tile::Empty`.
# Each tile has its own color, which is the color of its vertical lines.
# The lower part of a pipe is a bit darker than its top
TILES = [
    ("ground", "#808080", outline("#808080", BLOCK_HORIZONTAL, BLOCK_VERTICAL, "#ffffff")),
    ("question", "#e0b000", outline("#e0b000", QUESTION_HORIZONTAL, QUESTION_VERTICAL)),
    ("player_start", OUTLINES["player_start"][0], tile_shapes("player_start")),
    ("harmless_walker", OUTLINES["harmless_walker"][0], tile_shapes("harmless_walker")),
    # A finish block is only a white vertical line at its left side
    ("finish", "#ffffff", outline("#ffffff", None, "M0.5 0 L0.5 16")),
    # Crates with something in them look almost the same as a crate
    ("power_up_block", "#e0b400", outline("#e0b400", QUESTION_HORIZONTAL, QUESTION_VERTICAL)),
    ("extra_life_block", "#e0bc00", outline("#e0bc00", QUESTION_HORIZONTAL, QUESTION_VERTICAL)),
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
    "harmless_floater",
]

TILES.extend((name, OUTLINES[name][0], tile_shapes(name)) for name in ENEMY_TILES)

# The crates that the player triggers by pressing Down on them
# These are in the ground: only their top shows, as a simple dark-yellow line,
# the rest is hidden from the 2D view
TILES.extend(
    (name, color, f'<path class="horizontal" stroke="{color}" stroke-linecap="butt" '
                  f'd="{QUESTION_UP_HORIZONTAL}"/>')
    for name, color in (
        # All look the same: what is inside is a surprise until opening it
        ("question_up", "#b08800"),
        ("power_up_block_up", "#b08800"),
        ("extra_life_block_up", "#b08800"),
    )
)
# The walker enemies with spikes
TILES.extend(
    (name, OUTLINES[name][0], tile_shapes(name))
    for name in ["forward_walker", "horizontal_walker", "upwards_walker", "aggressive_walker"]
)
# Quicksand, in a 2D world: only its top line is visible, a firm-looking crust,
# that is not perfectly straight, but has a subtle wobble, due to the nature of quicksand
QUICKSAND_TOP = "M0 1 Q2 0.6 4 1 Q6 1.4 8 1 Q10 0.6 12 1 Q14 1.4 16 1"
# Water, in a lower area: a blue wave at its top
WATER_TOP = "M0 2 Q2 0 4 2 Q6 4 8 2 Q10 0 12 2 Q14 4 16 2"
# The ground block at the edge of a lower area: in the game, it looks the same as a ground block.
# The ground from which a plant_enemy comes out: a ground block with a hole in its top
TILES.extend([
    ("quicksand", "#c8a050", f'<path class="horizontal" stroke="#e0c080" d="{QUICKSAND_TOP}"/>'),
    ("water", "#1050c0", f'<path class="horizontal" stroke="#4090ff" d="{WATER_TOP}"/>'),
    ("pit_edge", "#7c7c7c", outline("#7c7c7c", BLOCK_HORIZONTAL, BLOCK_VERTICAL, "#ffffff")),
    # Its vertical lines are at its sides, so that the plant does not overlap with them
    ("plant_enemy", "#848484",
     '<path class="vertical" stroke="#808080" stroke-linecap="butt" d="M0.5 1 L0.5 15 M15.5 1 L15.5 15"/>'),
    ("balat_srar", OUTLINES["balat_srar"][0], tile_shapes("balat_srar")),
])
# The floating enemies with spikes
TILES.extend(
    (name, OUTLINES[name][0], tile_shapes(name))
    for name in ["forward_floater", "downward_floater", "upwards_floater", "aggressive_floater"]
)
# A closed door, in the ground, that marks a house: two blocks wide, white.
# Only its top shows: a horizontal stairs, folded flat, and the closed door itself
# No line at its top, so that it does not look as if there is ground on top of it
# A swing stairs, swung flat: a stairs that goes up to the door at its right, rotated 45 degrees
# clockwise, so that the staircase is horizontal. Its treads go down-right and its risers up-right
STAIRS_STEP = 16 / 7
CLOSED_DOOR_STAIRS = "M" + " L".join(
    f"{index * STAIRS_STEP:.3f} {2 + (index % 2) * STAIRS_STEP:.3f}" for index in range(8)
)
CLOSED_DOOR = "M1 1 L1 3 L15 3 L15 1"
TILES.extend([
    ("closed_door_stairs", "#f4f4f4",
     f'<path class="horizontal" stroke="#ffffff" stroke-linecap="butt" d="{CLOSED_DOOR_STAIRS}"/>'),
    ("closed_door", "#ffffff",
     f'<path class="horizontal" stroke="#ffffff" stroke-linecap="butt" d="{CLOSED_DOOR}"/>'),
])
# The bouncing enemies
TILES.extend(
    (name, OUTLINES[name][0], tile_shapes(name))
    for name in ["harmless_bouncer", "forward_bouncer", "downward_bouncer", "upwards_bouncer",
                 "aggressive_bouncer"]
)
# After the bouncers, as in Tile::ALL: a crate in the ground with a flashbang, triggered by pressing Down on it
TILES.append(
    ("flashbang_block_up", "#b08800",
     f'<path class="horizontal" stroke="#b08800" stroke-linecap="butt" d="{QUESTION_UP_HORIZONTAL}"/>'))
# Where a bes_sallur lurks, with its head, in its pit
TILES.append(("bes_sallur", OUTLINES["bes_sallur"][0], tile_shapes("bes_sallur")))
# Where an nsana starts: a neutral mob, that looks like the player
TILES.append(("nsana", OUTLINES["nsana"][0], tile_shapes("nsana")))
# A brick: identical to a ground block, except that it is red. The remnants of a dam
BRICK_COLOR, BRICK_HORIZONTAL_COLOR = "#c02020", "#ff6060"
TILES.append(("brick", BRICK_COLOR, outline(BRICK_COLOR, BLOCK_HORIZONTAL, BLOCK_VERTICAL, BRICK_HORIZONTAL_COLOR)))
# Where a Bar Prala, a mushroom, and a Jirri Basla, a crop, are: stationary neutral mobs
TILES.append(("bar_prala", OUTLINES["bar_prala"][0], tile_shapes("bar_prala")))
TILES.append(("jirri_basla", OUTLINES["jirri_basla"][0], tile_shapes("jirri_basla")))
# Where a Mil Dwili floats in a water pit, at its top left, and where a Tahti Neml burrows
TILES.append(("mil_dwili", OUTLINES["mil_dwili"][0], tile_shapes("mil_dwili")))
TILES.append(("tahti_neml", OUTLINES["tahti_neml"][0], tile_shapes("tahti_neml")))
# A crate in the ground with the key of a house: it looks like the other crates
TILES.append(
    ("key_block_up", "#b08800",
     f'<path class="horizontal" stroke="#b08800" stroke-linecap="butt" d="{QUESTION_UP_HORIZONTAL}"/>'))
TILES.append(("shrine", OUTLINES["shrine"][0], tile_shapes("shrine")))
TILES.append(("zar_hyet", OUTLINES["zar_hyet"][0], tile_shapes("zar_hyet")))
TILES.append(("ra_nifid", OUTLINES["ra_nifid"][0], tile_shapes("ra_nifid")))
TILES.append(("ilma_kabosh", OUTLINES["ilma_kabosh"][0], tile_shapes("ilma_kabosh")))


# In level design, with Tiled, tiles show what they will be in the game:
# blocks are filled in, and every kind of crate has its own letter.
# The game itself only uses the outlines, of tileset.svg
DESIGN_FILLED = ["ground", "finish", "quicksand", "water", "pit_edge", "plant_enemy", "brick"]
DESIGN_LETTERS = {
    "question": "?",
    "power_up_block": "P",
    "extra_life_block": "+1",
    "question_up": "v?",
    "power_up_block_up": "vP",
    "extra_life_block_up": "v+",
    "flashbang_block_up": "vF",
    "key_block_up": "vK",
    "pit_edge": "|",
    "plant_enemy": "pl",
    "closed_door_stairs": "/",
    "closed_door": "D",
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


def ground_edges(index, horizontal_color="#ffffff", vertical_color="#808080"):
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
            f'<path class="horizontal" stroke="{horizontal_color}" stroke-linecap="butt" d="{horizontal}"/>'
        )
    if vertical:
        parts.append(f'<path class="vertical" stroke="{vertical_color}" stroke-linecap="butt" d="{vertical}"/>')
    return "".join(parts)


# The ground blocks of the game, after the tiles in the tileset of the game
GROUND_EDGES = [(f"ground_edges_{index}", "#808080", ground_edges(index)) for index in range(16)]
# The brick blocks of the game, after the ground blocks: the same, but red
GROUND_EDGES += [
    (f"brick_edges_{index}", BRICK_COLOR, ground_edges(index, BRICK_HORIZONTAL_COLOR, BRICK_COLOR))
    for index in range(16)
]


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
    # The enemies, their shells, and what they throw
    for name in OUTLINES:
        if name not in TILE_ONLY:
            write(f"assets/sprites/{name}.svg", enemy_svg(name))
    # The versions of the sprites for the 2D view, which also show their insides
    os.makedirs("assets/sprites_2d", exist_ok=True)
    for name in OUTLINES:
        if name not in TILE_ONLY:
            write(f"assets/sprites_2d/{name}.svg", sprite_2d_svg(name))


if __name__ == "__main__":
    main()
