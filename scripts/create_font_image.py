#!/usr/bin/env python3
"""Create the images that show the open and solid Ardean fonts on the FAQ page:
docs/screenshots/ardean_font.png and docs/screenshots/ardean_font_solid.png

Usage, from the root of the repository:

  python3 scripts/create_font_image.py

This needs Pillow.
"""

from PIL import Image, ImageDraw, ImageFont

FONTS = [
    ("assets/fonts/ArdeanFont.ttf", "docs/screenshots/ardean_font.png"),
    ("assets/fonts/ArdeanFontSolid.ttf", "docs/screenshots/ardean_font_solid.png"),
]
LINES = ["Punl: a 2D Journey", "e a t i j % B 8 å ä ö"]


def create(font_path, target):
    font = ImageFont.truetype(font_path, 96)
    line_height = 140
    width = max(int(font.getlength(line)) for line in LINES) + 20
    image = Image.new("RGB", (width, line_height * len(LINES) + 10), "white")
    draw = ImageDraw.Draw(image)
    for index, line in enumerate(LINES):
        draw.text((10, 10 + index * line_height), line, font=font, fill="black")
    image.save(target)


def main():
    for font_path, target in FONTS:
        create(font_path, target)


if __name__ == "__main__":
    main()
