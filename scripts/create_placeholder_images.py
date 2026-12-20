#!/usr/bin/env python3
"""Create the placeholder images used by Super Nsana Brothers.

All images are SVG files that only have outlines.
Each tile and sprite is 16x16 SVG units,
the same size as the sprites of a famous platform game.

Usage, from the root of the repository:

    python3 scripts/create_placeholder_images.py
"""

SIZE = 16
STROKE = 'fill="none" stroke-width="0.75" stroke-linejoin="round" stroke-linecap="round"'

PLAYER = """
  <circle cx="8" cy="4.5" r="2.5"/>
  <path d="M5 3.5 Q8 0 11 3.5 L12.5 3.5"/>
  <path d="M5 8 L11 8 L11.5 12 L4.5 12 Z"/>
  <path d="M5 9 L3 11 M11 9 L13 11"/>
  <path d="M6 12 L5.5 15.5 L3.5 15.5 M10 12 L10.5 15.5 L12.5 15.5"/>
"""

WALK_ENEMY = """
  <path d="M2 10 Q2 2 8 2 Q14 2 14 10 Z"/>
  <path d="M5.5 10 L5.5 12.5 L10.5 12.5 L10.5 10"/>
  <path d="M5 6 L7 7 M11 6 L9 7"/>
  <path d="M2.5 15 Q2.5 12.5 5.5 12.5 L7 15 Z M13.5 15 Q13.5 12.5 10.5 12.5 L9 15 Z"/>
"""

# Must be in the same order as `Tile::ALL` in `src/level.rs`, without `Tile::Empty`
TILES = [
    ("ground", "#d08040", '<rect x="0.5" y="0.5" width="15" height="15"/>'
        '<path d="M0.5 5 L6 5 L8 0.5 M8 9 L15.5 9 M5 15.5 L5 9 L8 9 L9 5 L15.5 5"/>'),
    ("brick", "#e05010", '<rect x="0.5" y="0.5" width="15" height="15"/>'
        '<path d="M0.5 4.25 L15.5 4.25 M0.5 8 L15.5 8 M0.5 11.75 L15.5 11.75 '
        'M8 0.5 L8 4.25 M4 4.25 L4 8 M12 4.25 L12 8 M8 8 L8 11.75 M4 11.75 L4 15.5 M12 11.75 L12 15.5"/>'),
    ("question", "#f0c020", '<rect x="0.5" y="0.5" width="15" height="15" rx="1.5"/>'
        '<path d="M5.5 5.5 Q5.5 3 8 3 Q10.5 3 10.5 5.5 Q10.5 7 8 8 L8 10"/>'
        '<circle cx="8" cy="12.5" r="0.75"/>'),
    ("hard_block", "#b07040", '<rect x="0.5" y="0.5" width="15" height="15"/>'
        '<rect x="3.5" y="3.5" width="9" height="9"/>'
        '<path d="M0.5 0.5 L3.5 3.5 M15.5 0.5 L12.5 3.5 M0.5 15.5 L3.5 12.5 M15.5 15.5 L12.5 12.5"/>'),
    ("pipe_top_left", "#30c030", '<path d="M15.5 0.5 L0.5 0.5 L0.5 7.5 L15.5 7.5 M2.5 7.5 L2.5 15.5 M4 2 L4 6"/>'),
    ("pipe_top_right", "#30c030", '<path d="M0.5 0.5 L15.5 0.5 L15.5 7.5 L0.5 7.5 M13.5 7.5 L13.5 15.5"/>'),
    ("pipe_left", "#30c030", '<path d="M2.5 0 L2.5 16 M5 0 L5 16"/>'),
    ("pipe_right", "#30c030", '<path d="M13.5 0 L13.5 16"/>'),
    ("flag_pole", "#80e080", '<path d="M7 0 L7 16 M9 0 L9 16"/>'),
    ("flag_top", "#80e080", '<circle cx="8" cy="10" r="3.5"/><path d="M7 13.5 L7 16 M9 13.5 L9 16"/>'),
    ("castle", "#c0c0c0", '<path d="M0.5 15.5 L0.5 4 L3.5 4 L3.5 6.5 L6 6.5 L6 4 L10 4 L10 6.5 L12.5 6.5 '
        'L12.5 4 L15.5 4 L15.5 15.5 Z M6 15.5 L6 11 Q8 8.5 10 11 L10 15.5"/>'),
    ("player_start", "#ff40ff", PLAYER),
    ("walk_enemy", "#d08050", WALK_ENEMY),
]


def svg(width, height, body):
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" '
        f'viewBox="0 0 {width} {height}">\n{body}\n</svg>\n'
    )


def group(color, shapes, x=0):
    return f'<g transform="translate({x} 0)" stroke="{color}" {STROKE}>{shapes}</g>'


def main():
    tiles = "\n".join(group(color, shapes, index * SIZE) for index, (_name, color, shapes) in enumerate(TILES))
    with open("assets/levels/tileset.svg", "w") as file:
        file.write(svg(SIZE * len(TILES), SIZE, tiles))
    with open("assets/sprites/player.svg", "w") as file:
        file.write(svg(SIZE, SIZE, group("#ff4040", PLAYER)))
    with open("assets/sprites/walk_enemy.svg", "w") as file:
        file.write(svg(SIZE, SIZE, group("#d08050", WALK_ENEMY)))


if __name__ == "__main__":
    main()
