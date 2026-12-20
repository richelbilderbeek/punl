#!/usr/bin/env python3
"""Create the placeholder PNG images used by Super Nsana Brothers.

All images are 16x16 pixels per tile/sprite, the same size as the
sprites of the original Super Mario Bros.

Usage, from the root of the repository:

    python3 scripts/create_placeholder_images.py
"""

from PIL import Image, ImageDraw, ImageFont

TILE_SIZE = 16

# Must be in the same order as `Tile::ALL` in `src/level.rs`,
# without `Tile::Empty`
TILES = [
    ("ground", (176, 96, 48), "G"),
    ("brick", (200, 76, 12), "B"),
    ("question", (240, 176, 32), "?"),
    ("hard_block", (136, 88, 40), "H"),
    ("pipe_top_left", (0, 168, 0), "/"),
    ("pipe_top_right", (0, 168, 0), "\\"),
    ("pipe_left", (0, 128, 0), "|"),
    ("pipe_right", (0, 128, 0), "|"),
    ("flag_pole", (120, 200, 120), "F"),
    ("flag_top", (240, 240, 240), "T"),
    ("castle", (150, 150, 150), "C"),
    ("player_start", (255, 0, 255), "P"),
    ("goomba", (110, 60, 20), "g"),
]


def darker(color):
    return tuple(max(0, c - 60) for c in color)


def draw_placeholder(color, letter):
    image = Image.new("RGBA", (TILE_SIZE, TILE_SIZE), color + (255,))
    draw = ImageDraw.Draw(image)
    draw.rectangle([0, 0, TILE_SIZE - 1, TILE_SIZE - 1], outline=darker(color) + (255,))
    font = ImageFont.load_default()
    left, top, right, bottom = draw.textbbox((0, 0), letter, font=font)
    x = (TILE_SIZE - (right - left)) // 2 - left
    y = (TILE_SIZE - (bottom - top)) // 2 - top
    draw.text((x, y), letter, fill=(0, 0, 0, 255), font=font)
    return image


def main():
    tileset = Image.new("RGBA", (TILE_SIZE * len(TILES), TILE_SIZE))
    for index, (_name, color, letter) in enumerate(TILES):
        tileset.paste(draw_placeholder(color, letter), (index * TILE_SIZE, 0))
    tileset.save("assets/levels/tileset.png")
    draw_placeholder((228, 0, 0), "N").save("assets/sprites/player.png")
    draw_placeholder((110, 60, 20), "g").save("assets/sprites/goomba.png")


if __name__ == "__main__":
    main()
