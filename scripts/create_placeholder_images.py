#!/usr/bin/env python3
"""Create the placeholder images used by Super Nsana Brothers.

All images are SVG files that are mostly an outline, with a thick line.
Each tile has its own color.
Each tile and sprite is 16x16 SVG units,
the same size as the sprites of a famous platform game.

Usage, from the root of the repository:

    python3 scripts/create_placeholder_images.py
"""

SIZE = 16
STROKE = 'fill="none" stroke-width="1.5" stroke-linejoin="round" stroke-linecap="round"'

# Each sprite is one outline, without lines inside it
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
    ("brick", "#ff5030", BLOCK),
    ("question", "#ffd000", '<rect x="1" y="1" width="14" height="14" rx="3"/>'),
    ("hard_block", "#a08060", BLOCK),
    ("pipe_top_left", "#00e000", '<path d="M16 1 L1 1 L1 7 L3 7 L3 16"/>'),
    ("pipe_top_right", "#00a060", '<path d="M0 1 L15 1 L15 7 L13 7 L13 16"/>'),
    ("pipe_left", "#80ff80", '<path d="M3 0 L3 16"/>'),
    ("pipe_right", "#40c0a0", '<path d="M13 0 L13 16"/>'),
    ("player_start", "#ff40ff", PLAYER),
    ("walk_enemy", "#ffa040", WALK_ENEMY),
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
TRACK_DASH = 1.5


def player_with_track():
    thick = (
        f'<g stroke="#ff3030" fill="none" stroke-width="0.75" stroke-linejoin="round" '
        f'stroke-dasharray="{TRACK_DASH} {TRACK_DASH}" stroke-dashoffset="0">{PLAYER}</g>'
    )
    thin = (
        f'<g stroke="#ffd0d0" fill="none" stroke-width="0.75" stroke-linejoin="round" '
        f'stroke-dasharray="{TRACK_DASH} {TRACK_DASH}" stroke-dashoffset="{TRACK_DASH}">{PLAYER}</g>'
    )
    return thick + "\n" + thin


def write(path, text):
    with open(path, "w") as file:
        file.write(text)


def main():
    tiles = "\n".join(group(color, shapes, index * SIZE, name) for index, (name, color, shapes) in enumerate(TILES))
    player = svg(SIZE, SIZE, player_with_track())
    walk_enemy = svg(SIZE, SIZE, group("#ffa040", WALK_ENEMY))
    write("assets/levels/tileset.svg", svg(SIZE * len(TILES), SIZE, tiles))
    write("assets/sprites/player.svg", player)
    write("assets/sprites/walk_enemy.svg", walk_enemy)

if __name__ == "__main__":
    main()
