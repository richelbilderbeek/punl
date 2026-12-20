#!/usr/bin/env python3
"""Create the placeholder images used by Super Nsana Brothers.

All images are SVG files that are mostly an outline, with a thick line.
Each tile has its own color.
Each tile and sprite is 16x16 SVG units,
the same size as the sprites of a famous platform game.

This also creates copies in docs/sprites, for the website.

Usage, from the root of the repository:

    python3 scripts/create_placeholder_images.py
"""

import os

SIZE = 16
STROKE = 'fill="none" stroke-width="1.5" stroke-linejoin="round" stroke-linecap="round"'

# The sprites are mostly an outline, of one line where possible
PLAYER = (
    '<path d="M6 1 L10 1 L10 5.5 L13.5 8.5 L12.5 10 L10 8.5 L10 10.5 L11.5 15 '
    'L9 15 L8 12 L7 15 L4.5 15 L6 10.5 L6 8.5 L3.5 10 L2.5 8.5 L6 5.5 Z"/>'
)

WALK_ENEMY = '<path d="M1.5 10 Q1.5 1.5 8 1.5 Q14.5 1.5 14.5 10 L11 10 L12.5 14.5 L9 14.5 L8 12 L7 14.5 L3.5 14.5 L5 10 Z"/>'

BLOCK = '<rect x="1" y="1" width="14" height="14"/>'

# Must be in the same order as `Tile::ALL` in `src/level.rs`, without `Tile::Empty`.
# Each tile has its own color
TILES = [
    ("ground", "#c06020", BLOCK),
    ("brick", "#ff5030", BLOCK + '<path d="M1 8 L15 8"/>'),
    ("question", "#ffd000", '<rect x="1" y="1" width="14" height="14" rx="3"/>'),
    ("hard_block", "#a08060", '<rect x="1" y="1" width="14" height="14"/><rect x="5" y="5" width="6" height="6"/>'),
    ("pipe_top_left", "#00e000", '<path d="M16 1 L1 1 L1 7 L16 7 M3 7 L3 16"/>'),
    ("pipe_top_right", "#00a060", '<path d="M0 1 L15 1 L15 7 L0 7 M13 7 L13 16"/>'),
    ("pipe_left", "#80ff80", '<path d="M3 0 L3 16"/>'),
    ("pipe_right", "#40c0a0", '<path d="M13 0 L13 16"/>'),
    ("flag_pole", "#e0ffe0", '<path d="M8 0 L8 16"/>'),
    ("flag_top", "#ffffff", '<circle cx="8" cy="9" r="4"/>'),
    ("castle", "#a0a0ff", '<path d="M1 15 L1 4 L4 4 L4 6.5 L6.5 6.5 L6.5 4 L9.5 4 L9.5 6.5 L12 6.5 L12 4 L15 4 L15 15 Z"/>'),
    ("player_start", "#ff40ff", PLAYER),
    ("walk_enemy", "#ffa040", WALK_ENEMY),
]


def svg(width, height, body):
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" '
        f'viewBox="0 0 {width} {height}">\n{body}\n</svg>\n'
    )


def group(color, shapes, x=0):
    return f'<g transform="translate({x} 0)" stroke="{color}" {STROKE}>{shapes}</g>'


def write(path, text):
    with open(path, "w") as file:
        file.write(text)


def main():
    tiles = "\n".join(group(color, shapes, index * SIZE) for index, (_name, color, shapes) in enumerate(TILES))
    player = svg(SIZE, SIZE, group("#ff3030", PLAYER))
    walk_enemy = svg(SIZE, SIZE, group("#ffa040", WALK_ENEMY))
    write("assets/levels/tileset.svg", svg(SIZE * len(TILES), SIZE, tiles))
    write("assets/sprites/player.svg", player)
    write("assets/sprites/walk_enemy.svg", walk_enemy)
    # Copies for the 'Sprites' page of the website, with each tile in its own file
    os.makedirs("docs/sprites/tiles", exist_ok=True)
    write("docs/sprites/player.svg", player)
    write("docs/sprites/walk_enemy.svg", walk_enemy)
    for name, color, shapes in TILES:
        write(f"docs/sprites/tiles/{name}.svg", svg(SIZE, SIZE, group(color, shapes)))


if __name__ == "__main__":
    main()
