#!/usr/bin/env python3
"""Create the open Ardean font: a font that only shows the outer outline of letters.

The open Ardean font is made from DejaVu Sans Bold:

1. For each character, only the outer contours are kept.
   Holes, such as the triangle inside an 'A', are removed
2. The outline of what is left is drawn as a line

Usage, from the root of the repository:

    pip install fonttools skia-pathops
    python3 scripts/create_ardean_font.py

This creates the open Ardean font, assets/fonts/ArdeanFont.ttf, used by the game and the website,
and the solid Ardean font, assets/fonts/ArdeanFontSolid.ttf: a filled-in version of it, used by the website.
"""

import pathops
from fontTools.fontBuilder import FontBuilder
from fontTools.pens.cu2quPen import Cu2QuPen
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.ttLib import TTFont, newTable
from fontTools.ttLib.tables._k_e_r_n import KernTable_format_0

SOURCE = "assets/fonts/DejaVuSans-Bold.ttf"
TARGET = "assets/fonts/ArdeanFont.ttf"
# The solid Ardean font: a filled-in version of the open Ardean font
SOLID_TARGET = "assets/fonts/ArdeanFontSolid.ttf"

# The width of the outline, in font units
OUTLINE_WIDTH = 110

# Pairs of letters that need more space between them, in font units:
# a capital 'J' touches a lowercase 'o', as its hook sticks out to the right.
# This gives one empty pixel between these, at the size of the title of the game
KERNING = {("J", "o"): 110}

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


def solid_of(glyph_set, glyph_name):
    """The outer contours of a glyph, filled in, as big as its outline"""
    path = pathops.Path()
    glyph_set[glyph_name].draw(path.getPen())
    silhouette = pathops.Path()
    pen = silhouette.getPen()
    for contour in outer_contours(path):
        contour.draw(pen)
    silhouette.simplify(fix_winding=True)
    solid = pathops.op(silhouette, outline_of(glyph_set, glyph_name), pathops.PathOp.UNION)
    solid.convertConicsToQuads()
    solid.simplify(fix_winding=True)
    return solid


def main():
    build(outline_of, TARGET, "Ardean")
    build(solid_of, SOLID_TARGET, "Ardean Solid")


def build(shape_of, target, family):
    """Build a font in which each glyph has the shape that a function gives it"""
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
            shape_of(glyph_set, glyph_name).draw(Cu2QuPen(pen, max_err=1.0, reverse_direction=True))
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
            "familyName": family,
            "styleName": "Regular",
            "fullName": f"{family} Regular",
            "psName": f"{family.replace(' ', '')}Font-Regular",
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
    # Kerning, in a 'kern' table, which the game and web browsers use
    kern = newTable("kern")
    kern.version = 0
    table = KernTable_format_0()
    table.version = 0
    table.coverage = 1
    table.kernTable = dict(KERNING)
    kern.kernTables = [table]
    builder.font["kern"] = kern
    builder.save(target)


if __name__ == "__main__":
    main()
