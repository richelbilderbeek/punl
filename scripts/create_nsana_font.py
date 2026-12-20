#!/usr/bin/env python3
"""Create the Nsana font: a font that only shows the outer outline of letters.

The Nsana font is made from DejaVu Sans Bold:

1. For each character, only the outer contours are kept.
   Holes, such as the triangle inside an 'A', are removed
2. The outline of what is left is drawn as a line

Usage, from the root of the repository:

    pip install fonttools skia-pathops
    python3 scripts/create_nsana_font.py

This creates assets/fonts/NsanaFont.ttf, used by the game,
and docs/fonts/NsanaFont.ttf, used by the website.
"""

import shutil

import pathops
from fontTools.fontBuilder import FontBuilder
from fontTools.pens.cu2quPen import Cu2QuPen
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.ttLib import TTFont

SOURCE = "assets/fonts/DejaVuSans-Bold.ttf"
TARGET = "assets/fonts/NsanaFont.ttf"
WEBSITE_TARGET = "docs/fonts/NsanaFont.ttf"

# The width of the outline, in font units
OUTLINE_WIDTH = 110

# All printable ASCII characters
CHARACTERS = [chr(code) for code in range(32, 127)]


def bounds_area(contour):
    """The area of the bounding box of a contour"""
    x_min, y_min, x_max, y_max = contour.bounds
    return (x_max - x_min) * (y_max - y_min)


def outer_contours(path):
    """The contours of a path that are not holes.
    Outer contours go around in the same direction as the biggest contour"""
    contours = list(path.contours)
    if not contours:
        return []
    direction = max(contours, key=bounds_area).clockwise
    return [contour for contour in contours if contour.clockwise == direction]


def outline_of(glyph_set, glyph_name):
    """The outline of the outer contours of a glyph, as a filled path"""
    path = pathops.Path()
    glyph_set[glyph_name].draw(path.getPen())
    silhouette = pathops.Path()
    pen = silhouette.getPen()
    for contour in outer_contours(path):
        contour.draw(pen)
    silhouette.simplify(fix_winding=True)
    outline = pathops.Path(silhouette)
    outline.stroke(OUTLINE_WIDTH, pathops.LineCap.ROUND_CAP, pathops.LineJoin.ROUND_JOIN, 4)
    outline.convertConicsToQuads()
    outline.simplify(fix_winding=True)
    return outline


def main():
    source = TTFont(SOURCE)
    glyph_set = source.getGlyphSet()
    cmap = source.getBestCmap()
    metrics = source["hmtx"].metrics
    glyph_names = [".notdef"] + [cmap[ord(character)] for character in CHARACTERS]

    glyphs = {}
    widths = {}
    for glyph_name in glyph_names:
        pen = TTGlyphPen(None)
        if glyph_name != ".notdef":
            outline_of(glyph_set, glyph_name).draw(Cu2QuPen(pen, max_err=1.0, reverse_direction=True))
        glyphs[glyph_name] = pen.glyph()
        widths[glyph_name] = (metrics[glyph_name][0], 0)

    builder = FontBuilder(source["head"].unitsPerEm, isTTF=True)
    builder.setupGlyphOrder(glyph_names)
    builder.setupCharacterMap({ord(character): cmap[ord(character)] for character in CHARACTERS})
    builder.setupGlyf(glyphs)
    builder.setupHorizontalMetrics(widths)
    builder.setupHorizontalHeader(ascent=source["hhea"].ascent, descent=source["hhea"].descent)
    builder.setupNameTable(
        {
            "familyName": "Nsana",
            "styleName": "Regular",
            "fullName": "Nsana Regular",
            "psName": "NsanaFont-Regular",
            "copyright": "Based on DejaVu Sans Bold. See LICENSE_DejaVu.txt",
        }
    )
    builder.setupOS2(
        sTypoAscender=source["OS/2"].sTypoAscender,
        sTypoDescender=source["OS/2"].sTypoDescender,
        usWinAscent=source["OS/2"].usWinAscent,
        usWinDescent=source["OS/2"].usWinDescent,
    )
    builder.setupPost()
    builder.save(TARGET)
    shutil.copy(TARGET, WEBSITE_TARGET)


if __name__ == "__main__":
    main()
