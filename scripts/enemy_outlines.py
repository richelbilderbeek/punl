"""The outlines of the enemies, and of what enemies throw.

Each enemy is one original outline, made of lines at any angle and curves.
The outlines are written as SVG path data, with M, L, Q (a curve with one control point),
C (a curve with two control points) and Z. Curves are drawn as short straight lines.

Every line of an outline has its own color: horizontal lines have the lighter color
of the enemy, vertical lines the darker color, and a slanted line a color in between:
the steeper the line, the darker. The Ardean View sees these colors.

Enemies that walk have a moving outline, like the continuous track of the player:
dashes of a lighter color move along their outline, clockwise when walking to the right.

All enemies face to the left.
"""

import colorsys
import math
import re


def hsv(hue, saturation, value):
    """A color such as '#c06020' from its hue (0 to 360), saturation and value (0 to 1)"""
    red, green, blue = colorsys.hsv_to_rgb(hue / 360.0, saturation, value)
    return "#" + "".join(f"{round(channel * 255):02x}" for channel in (red, green, blue))


def bright(hue):
    """The darker and lighter color of an outline that stands out:
    the pieces of enemies, dangerous or harmless, and the nsana"""
    return (hsv(hue, 0.9, 0.8), hsv(hue, 0.85, 1.0))


def dim(hue):
    """The darker and lighter color of the less bright outline of a neutral mob"""
    return (hsv(hue, 0.8, 0.42), hsv(hue, 0.7, 0.62))


# The hues of the outlines, chosen to be as distinguishable as possible in the Ardean View.
# Dangerous pieces of enemies are magenta, red or orange, harmless pieces green or cyan
HUES = {
    # Dangerous: each kind of enemy has its own color of danger
    "walker_danger": 0,
    "floater_danger": 290,
    "bouncer_danger": 325,
    "plant": 345,
    "bes_sallur": 15,
    "mil_dwili": 320,
    "tahti_neml": 42,
    "spike": 0,
    # Harmless: each kind of enemy has its own color of harmless
    "walker_harmless": 120,
    "floater_harmless": 100,
    "bouncer_harmless": 135,
    # The nsana are bright blue
    "nsana": 225,
    # Neutral mobs, less bright, spread over the rainbow
    "ra_nifid": 20,
    "bar_prala": 60,
    "jirri_basla": 100,
    "hadmsh_hab": 140,
    "ilma_kabosh": 180,
    "balat_srar": 220,
    "kobor_hoot": 260,
    "ara_hoot": 300,
    "zar_hyet": 340,
}

# The number of straight lines that a curve is drawn with
CURVE_LINES = 4

# The length of a dash of a moving outline, the same as the track of the player
TRACK_DASH = 6

# name: (darker color, lighter color, width, height, outline, walks)
OUTLINES = {
    # A balat_srar: a long leaf, as in the book, lying down on the bottom of the water,
    # with a curl at its end
    "balat_srar": (*dim(HUES["balat_srar"]), 32, 16,
        "M1 7 C7 4 15 4 22 7 Q25 8 27 6 Q28 3.5 30 4 Q31.5 5.5 30.5 8 Q29 11 25 10.5 C20 13 10 15 1 7 Z",
        False),
    # The plant_enemy: a cactus of one block wide and two blocks high, on a short stem,
    # that is mostly spiky
    "plant_enemy": (*bright(HUES["plant"]), 16, 32,
        "M6.5 31 L6.5 25 L1.5 22.5 L5 20 L1.5 16.5 L4.5 14 L1.5 10.5 L4.5 8.5 L2.5 3 "
        "L6.5 5.5 L8 1 L9.5 5.5 L13.5 3 L11.5 8.5 L14.5 10.5 L11.5 13 L14.5 16.5 "
        "L11.5 18.5 L14.5 23 L9.5 25 L9.5 31 Z",
        False),
}

# The players, items and the tile where the player starts, which are not enemies
# An nsana: 2 legs and 4 arms, 2 arms at each side, and a head on a neck.
# One block wide and two blocks high
PLAYER_OUTLINE = (
    "M8 1 Q11 1 11 4.5 Q11 7.5 9 8 L9 9.5 "
    "L10.5 10 L14.5 14.5 L13.5 15.5 L10 12 "
    "L10 14 L14 18.5 L13 19.5 L10 16.5 "
    "L10 20 L11.5 31 L9.5 31 L8 22 L6.5 31 L4.5 31 L6 20 "
    "L6 16.5 L3 19.5 L2 18.5 L6 14 "
    "L6 12 L2.5 15.5 L1.5 14.5 L5.5 10 "
    "L7 9.5 L7 8 Q5 7.5 5 4.5 Q5 1 8 1 Z"
)
# The tile that marks where the player starts: the player, at half its size, in one block
PLAYER_START_OUTLINE = re.sub(
    r"([\d.]+) ([\d.]+)",
    lambda match: f"{4 + float(match.group(1)) / 2:g} {float(match.group(2)) / 2:g}",
    PLAYER_OUTLINE,
)
OUTLINES.update({
    # Player 1 is Yendred, in reds. Player 2 is Drabk, in greens
    "player_1": ("#d01818", "#ff4040", 16, 32, PLAYER_OUTLINE, True),
    "player_2": ("#108a10", "#30d030", 16, 32, PLAYER_OUTLINE, True),
    # The tile that marks where the player starts
    "player_start": ("#c020c0", "#ff40ff", 16, 16, PLAYER_START_OUTLINE, False),
    # An nsana: a neutral mob, with the outline of the player, in blues
    "nsana": (*bright(HUES["nsana"]), 16, 32, PLAYER_OUTLINE, True),
    # A cross: a vertical and a horizontal bar that cross in the middle
    "cross": ("#d02020", "#ff3030", 16, 16,
        "M6.5 1 L9.5 1 L10 1.5 L10 6 L14.5 6 L15 6.5 L15 9.5 L14.5 10 L10 10 L10 14.5 L9.5 15 L6.5 15 "
        "L6 14.5 L6 10 L1.5 10 L1 9.5 L1 6.5 L1.5 6 L6 6 L6 1.5 Z",
        True),
    # A flashbang: a can, with a lever on its right and a pin at its top
    "flashbang": ("#2060c0", "#80c0ff", 16, 16,
        "M5 4 L5 2.5 L7 1 L9 1 L10 2.5 L13 3.5 L12.5 5 L11 4.5 L11 14 Q11 15 10 15 L6 15 "
        "Q5 15 5 14 Z",
        False),
    # A spike, that extrudes from a compartment of an enemy, pointing up, down, left or right
    "spike_up": (*bright(HUES["spike"]), 16, 16, "M3 15 L8 1 L13 15 Z", False),
    "spike_down": (*bright(HUES["spike"]), 16, 16, "M3 1 L13 1 L8 15 Z", False),
    "spike_left": (*bright(HUES["spike"]), 16, 16, "M15 3 L15 13 L1 8 Z", False),
    "spike_right": (*bright(HUES["spike"]), 16, 16, "M1 3 L15 8 L1 13 Z", False),
    "extra_life": ("#20a020", "#60e060", 16, 16,
        "M8 4 Q10 0.5 13 1.5 Q16 3 14.5 7 L8 14.5 L1.5 7 Q0 3 3 1.5 Q6 0.5 8 4 Z",
        False),
    # A player that holds a balloon with one arm, its upper right arm: four blocks high,
    # of which the balloon and its string are the upper two
    "player_1_balloon": ("#d01818", "#ff4040", 16, 64,
        "M8 33 Q11 33 11 36.5 Q11 39.5 9 40 L9 41.5 L10.5 42 L15 34 L14.6 33 L12.4 20.2 "
        "Q16 18 16 10 Q16 1 12 1 Q8 1 8 10 Q8 18 11.6 20.2 L13.9 33.2 L13.6 34.3 L10 43.5 "
        "L10 46 L14 50.5 L13 51.5 L10 48.5 "
        "L10 52 L11.5 63 L9.5 63 L8 54 L6.5 63 L4.5 63 L6 52 "
        "L6 48.5 L3 51.5 L2 50.5 L6 46 "
        "L6 44 L2.5 47.5 L1.5 46.5 L5.5 42 "
        "L7 41.5 L7 40 Q5 39.5 5 36.5 Q5 33 8 33 Z", False),
})
# The shrine of Dahl Radam, over which Punizla and Vanizla have a long history of conflict,
# as drawn in the book: three blocks wide and three blocks high, two brick pillars on the ground,
# with between them an opening that is wide at the top and narrow at the bottom, like a vase
OUTLINES.update({
    "shrine": ("#7a6a40", "#c8b070", 48, 48,
        "M1 47 L1 1 L13 1 Q4 5 8 18 L19 43 L19 47 L29 47 L29 43 L40 18 Q44 5 35 1 "
        "L47 1 L47 47 Z", False),
})
# The plants and animals of Arde, from the book 'The Planiverse', facing to the left.
# Most are not in the game yet, and are shown on the 'Arde' page of the website
OUTLINES.update({
    # Jirri basla: the most common plant, with two long leaves flat on the ground
    # and a bulb in the middle
    "jirri_basla": (*dim(HUES["jirri_basla"]), 48, 16,
        "M1 15 Q12 12.5 20 13 Q20 9 24 6 Q28 9 28 13 Q36 12.5 47 15 Z", False),
    # Ilma kabosh: a plant that floats on the sea, with roots that hang in the water
    "ilma_kabosh": (*dim(HUES["ilma_kabosh"]), 32, 16,
        "M1 4 Q16 1 31 4 L31 6 Q25 7 22 8 L21 15 L19 8 Q16 7 13 8 L12 14 L10 8 Q6 7 1 6 Z",
        False),
    # Mil dwili: a giant carnivorous plant that floats on the sea,
    # and traps fish between its two dangling arms
    "mil_dwili": (*bright(HUES["mil_dwili"]), 32, 48,
        "M4 6 Q16 0 28 6 Q30 9 26 10 L25 40 Q24 46 18 45 L20 42 Q22 41 22 38 L22 12 L10 12 "
        "L10 38 Q10 41 12 42 L14 45 Q8 46 7 40 L6 10 Q2 9 4 6 Z", False),
    # A Mil Dwili with its arms extended, two blocks further down, to the bottom of its pit
    "mil_dwili_striking": (*bright(HUES["mil_dwili"]), 32, 80,
        "M4 6 Q16 0 28 6 Q30 9 26 10 L27 74 Q27 79 21 78 L22 74 Q23 73 22 70 L22 12 L10 12 "
        "L10 70 Q9 73 10 74 L11 78 Q5 79 5 74 L6 10 Q2 9 4 6 Z", False),
    # Kobor hoot: a fish of the sea
    "kobor_hoot": (*dim(HUES["kobor_hoot"]), 32, 16,
        "M1 8 Q8 2 18 4 Q24 5 26 7 L31 3 L30 8 L31 13 L26 9 Q24 11 18 12 Q8 14 1 8 Z", False),
    # Ara hoot: a smaller fish of the sea
    "ara_hoot": (*dim(HUES["ara_hoot"]), 16, 16,
        "M1 8 L6 4 Q10 3 12 6 L15 3 L15 13 L12 10 Q10 13 6 12 Z", False),
    # Tahti neml: a small creature that burrows through the soil
    "tahti_neml": (*bright(HUES["tahti_neml"]), 16, 16,
        "M1 9 Q3 6 6 6 Q11 4 14 8 Q15 11 12 12 L4 12 Q1 12 1 9 Z", False),
    # Ra nifid: an intelligent animal that walks on three limbs
    "ra_nifid": (*bright(HUES["ra_nifid"]), 16, 32,
        "M6 1 Q8 0 10 1 Q11 3 10 5 L11 6 Q13 9 12 16 L14 31 L12 31 L10 20 L8 31 L6 31 L6 20 "
        "L4 31 L2 31 L4 16 Q3 9 5 6 L6 5 Q5 3 6 1 Z", False),
    # Bes sallur: a dangerous flying snake, that swoops down on its prey on Dahl Radam:
    # a head of one block, at its left, and a body of five blocks
    "bes_sallur": (*bright(HUES["bes_sallur"]), 96, 16,
        "M1 8 Q2 2 8 2 Q14 2 16 6 Q24 3 32 6 Q40 9 48 6 Q56 3 64 6 Q72 9 80 6 Q88 3 95 8 "
        "Q88 11 80 10 Q72 13 64 10 Q56 7 48 10 Q40 13 32 10 Q24 7 16 10 Q14 14 8 14 Q2 14 1 8 Z",
        False),
    # Zar hyet: a tiny, thread-like creature
    "zar_hyet": (*dim(HUES["zar_hyet"]), 16, 16,
        "M1 9 Q4 6 7 9 Q10 12 13 9 L15 9 L15 10.5 L13 10.5 Q10 13.5 7 10.5 Q4 7.5 1 10.5 Z",
        False),
    # Hadmsh hab: algae, with wavy fronds
    "hadmsh_hab": (*dim(HUES["hadmsh_hab"]), 16, 16,
        "M2 15 Q1 10 4 7 Q2 4 5 1 Q7 4 6 7 L8 9 Q10 5 13 3 Q14 7 11 10 Q14 12 14 15 Z", False),
    # Bar prala: a plant shaped like a mushroom
    "bar_prala": (*dim(HUES["bar_prala"]), 16, 16,
        "M1 7 Q2 1 8 1 Q14 1 15 7 L10 7 L10 15 L6 15 L6 7 Z", False),
})
# The walker enemies: half a circle, with the flat side at its bottom, facing to the left.
# Three compartments, like pie pieces: at the front (left), in the center and at the back (right).
# Which compartments have a spike: (back, center, front)
WALKER_SPIKES = {
    "harmless_walker": (False, False, False),
    "forward_walker": (False, False, True),
    "horizontal_walker": (True, False, True),
    "upwards_walker": (False, True, False),
    "aggressive_walker": (True, True, True),
}
# The colors of a compartment without a spike (green) and with one (red): darker and lighter
WALKER_GREEN = bright(HUES["walker_harmless"])
# All red parts are of the same red
# The steepest red of the outline of the players, of which the dashes stay the same red
PLAYER_STEEPEST_RED = OUTLINES["player_1"][0]
WALKER_RED = (bright(HUES["walker_danger"])[1], bright(HUES["walker_danger"])[1])
# The middle of the flat side, and the radius of the half circle
WALKER_CENTER = (8.0, 7.75)
WALKER_RADIUS = 7.25
# The number of lines of the outline of each compartment
WALKER_LINES = 4


def walker_outline():
    """Half a circle of straight lines, with the flat side at its bottom"""
    corners = []
    for step in range(3 * WALKER_LINES + 1):
        angle = math.pi - step * math.pi / (3 * WALKER_LINES)
        corners.append((WALKER_CENTER[0] + WALKER_RADIUS * math.cos(angle),
                        WALKER_CENTER[1] - WALKER_RADIUS * math.sin(angle)))
    return "M" + " L".join(f"{round(x, 3):g} {round(y, 3):g}" for x, y in corners) + " Z"


# The color of each walker enemy, as a tile, is its own
OUTLINES.update({
    name: (color, color, 16, 8, walker_outline(), True)
    for name, color in [
        ("harmless_walker", "#108a10"),
        ("forward_walker", "#9a2a10"),
        ("horizontal_walker", "#a01830"),
        ("upwards_walker", "#902048"),
        ("aggressive_walker", "#b01010"),
    ]
})


def walker_colors(name, start, end):
    """The darker and lighter color of a line of the outline of a walker enemy:
    red at a compartment with a spike, green elsewhere"""
    back, center, front = WALKER_SPIKES[name]
    middle = ((start[0] + end[0]) / 2 - WALKER_CENTER[0], WALKER_CENTER[1] - (start[1] + end[1]) / 2)
    if middle[1] < 0.01:
        # The flat side at its bottom: red for a walker with all spikes
        return WALKER_RED if back and center and front else WALKER_GREEN
    angle = math.degrees(math.atan2(middle[1], middle[0]))
    spike = front if angle > 120 else center if angle > 60 else back
    return WALKER_RED if spike else WALKER_GREEN


# The floating enemies: a circle, facing to the left, with 4 compartments like pie pieces:
# at its top, front (left), bottom and back (right).
# Which compartments have a spike: (top, front, bottom, back)
FLOATER_SPIKES = {
    "harmless_floater": (False, False, False, False),
    "forward_floater": (False, True, False, False),
    "downward_floater": (False, False, True, False),
    "upwards_floater": (True, False, False, False),
    "aggressive_floater": (True, True, True, True),
}
# The colors of a compartment with a spike (magenta) and without (yellowish green): darker and lighter
FLOATER_MAGENTA = bright(HUES["floater_danger"])
FLOATER_GREEN = bright(HUES["floater_harmless"])
# The colors of a compartment of a bouncing enemy with a spike (pink magenta) and without (spring green)
BOUNCER_ORANGE = bright(HUES["bouncer_danger"])
BOUNCER_CYAN = bright(HUES["bouncer_harmless"])
FLOATING_CENTER = (8.0, 8.0)
FLOATING_LINES = 6


def floating_outline():
    """A circle of straight lines"""
    corners = []
    for step in range(4 * FLOATING_LINES):
        # Starting at 45 degrees, so that every compartment has its own lines
        angle = math.pi / 4 + step * 2 * math.pi / (4 * FLOATING_LINES)
        corners.append((FLOATING_CENTER[0] + WALKER_RADIUS * math.cos(angle),
                        FLOATING_CENTER[1] - WALKER_RADIUS * math.sin(angle)))
    return "M" + " L".join(f"{round(x, 3):g} {round(y, 3):g}" for x, y in corners) + " Z"


for floater, floater_spikes in FLOATER_SPIKES.items():
    color = FLOATER_MAGENTA[0] if any(floater_spikes) else FLOATER_GREEN[0]
    OUTLINES[floater] = (color, color, 16, 16, floating_outline(), False)


def floating_colors(name, start, end):
    """The darker and lighter color of a line of the outline of a floating enemy:
    magenta at a compartment with a spike, yellowish green elsewhere"""
    middle = ((start[0] + end[0]) / 2 - FLOATING_CENTER[0], FLOATING_CENTER[1] - (start[1] + end[1]) / 2)
    angle = math.degrees(math.atan2(middle[1], middle[0])) % 360
    top, front, bottom, back = FLOATER_SPIKES[name]
    # Counter-clockwise from the right: back, top, front, bottom
    spike = [back, top, front, bottom][int(((angle + 45) % 360) // 90)]
    return FLOATER_MAGENTA if spike else FLOATER_GREEN


# The bouncing enemies: half an ellipse, with the flat side at its bottom, facing to the left,
# one block wide and one block high. Four compartments, as the floating enemies:
# at its top, front (left), bottom (the flat side) and back (right)
BOUNCER_SPIKES = {
    "harmless_bouncer": (False, False, False, False),
    "forward_bouncer": (False, True, False, False),
    "downward_bouncer": (False, False, True, False),
    "upwards_bouncer": (True, False, False, False),
    "aggressive_bouncer": (True, True, True, True),
}
BOUNCER_CENTER = (8.0, 15.25)
BOUNCER_RADII = (7.25, 14.5)
BOUNCER_LINES = 4


def bouncer_outline():
    """Half an ellipse of straight lines, closed by its flat bottom"""
    corners = []
    for step in range(3 * BOUNCER_LINES + 1):
        angle = math.pi - step * math.pi / (3 * BOUNCER_LINES)
        corners.append((BOUNCER_CENTER[0] + BOUNCER_RADII[0] * math.cos(angle),
                        BOUNCER_CENTER[1] - BOUNCER_RADII[1] * math.sin(angle)))
    return "M" + " L".join(f"{round(x, 3):g} {round(y, 3):g}" for x, y in corners) + " Z"


for bouncer, bouncer_spikes in BOUNCER_SPIKES.items():
    color = BOUNCER_ORANGE[0] if any(bouncer_spikes) else BOUNCER_CYAN[0]
    OUTLINES[bouncer] = (color, color, 16, 16, bouncer_outline(), False)


def bouncer_colors(name, start, end):
    """The darker and lighter color of a line of the outline of a bouncing enemy:
    pink magenta at a compartment with a spike, spring green elsewhere"""
    top, front, bottom, back = BOUNCER_SPIKES[name]
    if abs(start[1] - BOUNCER_CENTER[1]) < 0.01 and abs(end[1] - BOUNCER_CENTER[1]) < 0.01:
        spike = bottom
    else:
        middle = ((start[0] + end[0]) / 2 - BOUNCER_CENTER[0], BOUNCER_CENTER[1] - (start[1] + end[1]) / 2)
        angle = math.degrees(math.atan2(middle[1], middle[0]))
        spike = front if angle > 120 else top if angle > 60 else back
    return BOUNCER_ORANGE if spike else BOUNCER_CYAN


# What is drawn only as a tile, not as a sprite of its own
TILE_ONLY = ["player_start"]



def bezier(points, t):
    """A point on a curve with control points, at t from 0 to 1"""
    while len(points) > 1:
        points = [
            (a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t)
            for a, b in zip(points, points[1:])
        ]
    return points[0]


def points(outline):
    """The corners of an outline, going around, with curves made of short lines.
    The corners go around clockwise on the screen, where y goes down"""
    tokens = re.findall(r"[MLQCZ]|-?[\d.]+", outline)
    result = []
    index = 0
    while index < len(tokens):
        command = tokens[index]
        index += 1
        count = {"M": 2, "L": 2, "Q": 4, "C": 6, "Z": 0}[command]
        numbers = [float(number) for number in tokens[index:index + count]]
        index += count
        pairs = list(zip(numbers[::2], numbers[1::2]))
        if command in "ML":
            result.append(pairs[0])
        elif command in "QC":
            for step in range(1, CURVE_LINES + 1):
                result.append(bezier([result[-1]] + pairs, step / CURVE_LINES))
    if result[0] == result[-1]:
        result.pop()
    # Clockwise on the screen means a positive area, as y goes down
    area = sum(x1 * y2 - x2 * y1 for (x1, y1), (x2, y2) in zip(result, result[1:] + result[:1]))
    if area < 0:
        result.reverse()
    return result


def mix(color_a, color_b, fraction):
    """A color between two colors such as '#c06020': 0 is the first, 1 the second"""
    a = [int(color_a[i:i + 2], 16) for i in (1, 3, 5)]
    b = [int(color_b[i:i + 2], 16) for i in (1, 3, 5)]
    return "#" + "".join(f"{round(x + (y - x) * fraction):02x}" for x, y in zip(a, b))


def steepness(start, end):
    """How steep a line is: 0 for horizontal, 1 for vertical"""
    return math.atan2(abs(end[1] - start[1]), abs(end[0] - start[0])) / (math.pi / 2)


def number(value):
    return f"{round(value, 3):g}"


def line_color(name, start, end):
    """The color of a line of an outline: steeper lines are darker"""
    darker, lighter = OUTLINES[name][:2]
    if name in WALKER_SPIKES:
        darker, lighter = walker_colors(name, start, end)
    if name in FLOATER_SPIKES:
        darker, lighter = floating_colors(name, start, end)
    if name in BOUNCER_SPIKES:
        darker, lighter = bouncer_colors(name, start, end)
    return mix(lighter, darker, steepness(start, end))


def segments(name, scale=1.0, offset=(0.0, 0.0)):
    """The lines of the outline of an enemy, as SVG paths, each in its own color"""
    _, _, _, _, outline, _ = OUTLINES[name]
    points_of = points(outline)
    corners = [(x * scale + offset[0], y * scale + offset[1]) for x, y in points_of]
    paths = []
    for index, (start, end) in enumerate(zip(corners, corners[1:] + corners[:1])):
        original = (points_of[index], points_of[(index + 1) % len(points_of)])
        color = line_color(name, *original)
        paths.append(
            f'<path class="segment" stroke="{color}" '
            f'd="M{number(start[0])} {number(start[1])} L{number(end[0])} {number(end[1])}"/>'
        )
    return "".join(paths)


def track(name):
    """The moving outline of an enemy that walks: dashes of a lighter color along its outline.
    Every line has its dash offset, so that the dashes go on from one line to the next.
    The game changes the dash offsets to move the dashes"""
    _, _, _, _, outline, _ = OUTLINES[name]
    corners = points(outline)
    paths = []
    distance = 0.0
    for start, end in zip(corners, corners[1:] + corners[:1]):
        color = line_color(name, start, end)
        # The red of a walker enemy, and the steepest red of the players, stay the same red
        dash_color = color if color in (WALKER_RED[0], PLAYER_STEEPEST_RED) else mix(color, "#ffffff", 0.45)
        paths.append(
            f'<path class="track" stroke="{dash_color}" stroke-dasharray="{TRACK_DASH} {TRACK_DASH}" '
            f'stroke-dashoffset="{number(distance % (2 * TRACK_DASH))}" '
            f'd="M{number(start[0])} {number(start[1])} L{number(end[0])} {number(end[1])}"/>'
        )
        distance += math.dist(start, end)
    return "".join(paths)


def enemy_svg(name):
    """The image of an enemy: its outline, and its moving outline if it walks"""
    darker, _, width, height, _, walks = OUTLINES[name]
    body = (
        f'<g stroke="{darker}" fill="none" stroke-width="0.75" stroke-linejoin="round" '
        f'stroke-linecap="round">{segments(name)}{track(name) if walks else ""}</g>'
    )
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{number(width)}" height="{number(height)}" '
        f'viewBox="0 0 {number(width)} {number(height)}">\n{body}\n</svg>\n'
    )


def sprite_2d_svg(name):
    """The version of a sprite for the 2D view, which also shows its insides:
    its outline, filled in a light color, with what is inside it, such as muscles, organs,
    bones and nerves, see `scripts/sprite_insides.py`. The insides are clipped to the outline.
    The Ardean View only sees the outline, the 2D view also sees the insides"""
    from sprite_insides import insides

    darker, lighter_color, width, height, outline, walks = OUTLINES[name]
    corners = points(outline)
    shape = "M" + " L".join(f"{number(x)} {number(y)}" for x, y in corners) + " Z"
    clip = f"inside_{name}"
    body = (
        f'<g stroke="{darker}" fill="none" stroke-width="0.75" stroke-linejoin="round" '
        f'stroke-linecap="round">{segments(name)}{track(name) if walks else ""}</g>'
    )
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{number(width)}" height="{number(height)}" '
        f'viewBox="0 0 {number(width)} {number(height)}">\n'
        f'<defs><clipPath id="{clip}"><path d="{shape}"/></clipPath></defs>\n'
        f'<path d="{shape}" fill="{lighter_color}" fill-opacity="0.25" stroke="none"/>\n'
        f'<g clip-path="url(#{clip})">{insides(name)}</g>\n'
        f"{body}\n</svg>\n"
    )


def tile_fill(name):
    """The shape of an enemy in a tile, fully filled in its own color, for level design"""
    darker, _, width, height, outline, _ = OUTLINES[name]
    scale = 14 / max(width, height)
    offset = (1 + (14 - width * scale) / 2, 1 + (14 - height * scale) / 2)
    corners = [(x * scale + offset[0], y * scale + offset[1]) for x, y in points(outline)]
    path = "M" + " L".join(f"{number(x)} {number(y)}" for x, y in corners) + " Z"
    return f'<path d="{path}" fill="{darker}" stroke="none"/>'


def tile_shapes(name):
    """The outline of an enemy, made smaller to fit in a tile, centered"""
    _, _, width, height, _, _ = OUTLINES[name]
    scale = 14 / max(width, height)
    offset = (1 + (14 - width * scale) / 2, 1 + (14 - height * scale) / 2)
    return segments(name, scale, offset)
