#!/usr/bin/env python3
"""Create the image that shows the open Ardean font on the FAQ page: docs/screenshots/ardean_font.png

Usage, from the root of the repository:

  python3 scripts/create_font_image.py

This needs Pillow.
"""

from PIL import Image, ImageDraw, ImageFont

FONT_PATH = "assets/fonts/ArdeanFont.ttf"
TARGET = "docs/screenshots/ardean_font.png"
LINES = ["Punl: a 2D Journey", "e a t i j % B 8 å ä ö"]


def main():
    font = ImageFont.truetype(FONT_PATH, 96)
    line_height = 140
    width = max(int(font.getlength(line)) for line in LINES) + 20
    image = Image.new("RGB", (width, line_height * len(LINES) + 10), "white")
    draw = ImageDraw.Draw(image)
    for index, line in enumerate(LINES):
        draw.text((10, 10 + index * line_height), line, font=font, fill="black")
    image.save(TARGET)


if __name__ == "__main__":
    main()
