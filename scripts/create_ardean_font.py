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

import math

import pathops
from fontTools.fontBuilder import FontBuilder
from fontTools.pens.cu2quPen import Cu2QuPen
from fontTools.pens.filterPen import DecomposingFilterPen as DecomposingPen
from fontTools.pens.transformPen import TransformPen
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.ttLib import TTFont, newTable
from fontTools.ttLib.tables._k_e_r_n import KernTable_format_0

SOURCE = "assets/fonts/DejaVuSans-Bold.ttf"
TARGET = "assets/fonts/ArdeanFont.ttf"
# The solid Ardean font: a filled-in version of the open Ardean font
SOLID_TARGET = "assets/fonts/ArdeanFontSolid.ttf"

# The width of the outline, in font units
OUTLINE_WIDTH = 110

# How far the dots and rings on letters are moved up and apart, in font units, and for which glyphs
SPREAD = 80
SPREAD_GLYPHS = ["i", "j", "aring", "adieresis", "odieresis", "Aring", "Adieresis", "Odieresis"]

# Pairs of letters that need more (or less) space between them than other letters, in font units.
# At the size of the title of the game, 48 pixels, a pixel is 43 font units
KERNING = {
    # The arms of these letters nearly touch
    **{pair: 90 for pair in ["rt", "ry", "ft", "kt", "vy"]},
    **{pair: 45 for pair in ["tt", "tv", "tf"]},
    # There is a big gap under the arms of these letters
    **{pair: -120 for pair in ["To", "Tö", "Yo", "r,", "r."]},
}

# All printable ASCII characters, and the Swedish letters that are not among these
CHARACTERS = [chr(code) for code in range(32, 127)] + list("åäöÅÄÖ")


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


def path_of(glyph_set, glyph_name):
    """The path of a glyph. A letter such as 'å' is composed of an 'a' and a ring"""
    path = pathops.Path()
    glyph_set[glyph_name].draw(DecomposingPen(path.getPen(), glyph_set))
    return path


def silhouette_of(glyph_set, glyph_name):
    """The outer contours of a glyph, as a filled path.
    Dots and rings on a letter are moved away from it, and from each other,
    as else the outline would fill the space between these"""
    contours = outer_contours(path_of(glyph_set, glyph_name))
    letter = max(contours, key=bounds_area, default=None)
    spread = SPREAD if glyph_name in SPREAD_GLYPHS else 0
    silhouette = pathops.Path()
    pen = silhouette.getPen()
    for contour in contours:
        shift = (0, 0)
        if contour is not letter and spread:
            middle = (contour.bounds[0] + contour.bounds[2]) / 2
            letter_middle = (letter.bounds[0] + letter.bounds[2]) / 2
            # Two dots, at the left and right, and not one dot or ring in the middle
            sideways = 0 if len(contours) == 2 else math.copysign(spread / 2, middle - letter_middle)
            shift = (sideways, spread)
        contour.draw(TransformPen(pen, (1, 0, 0, 1, *shift)))
    silhouette.simplify(fix_winding=True)
    return silhouette


def outline_of(glyph_set, glyph_name):
    """The outline of the outer contours of a glyph, as a filled path"""
    silhouette = silhouette_of(glyph_set, glyph_name)
    outline = pathops.Path(silhouette)
    outline.stroke(OUTLINE_WIDTH, pathops.LineCap.ROUND_CAP, pathops.LineJoin.ROUND_JOIN, 4)
    outline.convertConicsToQuads()
    outline.simplify(fix_winding=True)
    return outline


def solid_of(glyph_set, glyph_name):
    """The outer contours of a glyph, filled in, as big as its outline"""
    silhouette = silhouette_of(glyph_set, glyph_name)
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
            # The outline sticks out at both sides of a letter: a letter is as much wider,
            # and moved to the middle of its width
            shift = (1, 0, 0, 1, OUTLINE_WIDTH / 2, 0)
            quadratic = Cu2QuPen(pen, max_err=1.0, reverse_direction=True)
            shape_of(glyph_set, glyph_name).draw(TransformPen(quadratic, shift))
        glyph = pen.glyph()
        glyphs[glyph_name] = glyph
        # The space at the left of a letter must be where its shape starts:
        # else, the letter is moved sideways when it is drawn
        glyph.recalcBounds(None)
        widths[glyph_name] = (metrics[glyph_name][0] + OUTLINE_WIDTH, glyph.xMin)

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
    table.kernTable = {
        (cmap[ord(left)], cmap[ord(right)]): space for (left, right), space in KERNING.items()
    }
    kern.kernTables = [table]
    builder.font["kern"] = kern
    builder.save(target)


if __name__ == "__main__":
    main()
