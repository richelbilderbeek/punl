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

import math
import re

# The number of straight lines that a curve is drawn with
CURVE_LINES = 4

# The length of a dash of a moving outline, the same as the track of the player
TRACK_DASH = 6

# name: (darker color, lighter color, width, height, outline, walks)
OUTLINES = {
    "lava_ball_enemy": ("#c04000", "#f07020", 16, 16,
        "M8 15 C2 15 1 9 3 6 L3.5 2 L5.5 4.5 L8 1 L10.5 4.5 L12.5 2 L13 6 C15 9 14 15 8 15 Z",
        False),
    "boss_enemy": ("#406010", "#709030", 16, 16,
        "M1 6 L2.5 1 L3.8 3.5 L5.5 1.5 L6 4 Q8 4 9 6 L10.5 3.5 L11.5 6.5 L13.5 5 L13.5 8.5 "
        "L15.5 8 L14.5 11 L15 15 L11 15 L10.5 12.5 L7.5 12.5 L7 15 L3.5 15 L4.5 10 Q1 10 1 6 Z",
        True),
    "plant_enemy": ("#a02040", "#d04060", 16, 21.25,
        "M2 1.5 L6 5 L3 7 Q5 10 7 10 L7 13 Q4 12 1.5 13.5 Q4 15.5 7 15 L7 20.25 L9 20.25 L9 15 "
        "Q12 15.5 14.5 13.5 Q12 12 9 13 L9 10 Q11 10 13 7 L10 5 L14 1.5 Q8 0 2 1.5 Z",
        False),
    # The shells of the enemies that hide in their shell after being jumped on
    # What enemies throw: a hammer of the hammer_enemy, and the fire of the boss_enemy
    "boss_fire": ("#c04010", "#e07030", 16, 7,
        "M1 3.5 Q4 0.5 9 1.5 L15 0.5 L12.5 2.5 L15.5 3.5 L12.5 4.5 L15 6.5 L9 5.5 Q4 6.5 1 3.5 Z",
        False),
}

# The players, items and the tile where the player starts, which are not enemies
PLAYER_OUTLINE = (
    "M6.5 1.5 Q8 0.5 9.5 1.5 Q10.5 3 9.5 4.5 L10 5.5 L13.5 8.5 L12.5 10 L10 8.3 L10 10.5 "
    "L11.5 15 L9 15 L8 12 L7 15 L4.5 15 L6 10.5 L6 8.3 L3.5 10 L2.5 8.5 L6 5.5 L6.5 4.5 "
    "Q5.5 3 6.5 1.5 Z"
)
OUTLINES.update({
    # Player 1 is Yendred, in reds. Player 2 is Drabk, in greens
    "player_1": ("#d01818", "#ff4040", 16, 16, PLAYER_OUTLINE, True),
    "player_2": ("#108a10", "#30d030", 16, 16, PLAYER_OUTLINE, True),
    # The tile that marks where the player starts
    "player_start": ("#c020c0", "#ff40ff", 16, 16, PLAYER_OUTLINE, False),
    # A cross: a vertical and a horizontal bar that cross in the middle
    "cross": ("#d02020", "#ff3030", 16, 16,
        "M6.5 1 L9.5 1 L10 1.5 L10 6 L14.5 6 L15 6.5 L15 9.5 L14.5 10 L10 10 L10 14.5 L9.5 15 L6.5 15 "
        "L6 14.5 L6 10 L1.5 10 L1 9.5 L1 6.5 L1.5 6 L6 6 L6 1.5 Z",
        True),
    "extra_life": ("#20a020", "#60e060", 16, 16,
        "M8 4 Q10 0.5 13 1.5 Q16 3 14.5 7 L8 14.5 L1.5 7 Q0 3 3 1.5 Q6 0.5 8 4 Z",
        False),
    # A balloon, two blocks high and one block wide, with a rope at the bottom.
    # It will hold blocks in the air
    "balloon": ("#c03060", "#ff6090", 16, 32,
        "M8 1 C12.5 1 15 4.5 15 9.5 C15 15 11.5 19.5 9 21 L9.8 22.5 L8.6 22.5 Q9.6 25 8.6 27 "
        "Q7.8 29 8.6 31 L7.6 31 Q6.8 29 7.6 27 Q8.6 25 7.6 22.5 L6.2 22.5 L7 21 "
        "C4.5 19.5 1 15 1 9.5 C1 4.5 3.5 1 8 1 Z",
        False),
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
WALKER_GREEN = ("#108a10", "#30c030")
WALKER_RED = ("#b01818", "#e04040")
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
        # The flat side at its bottom
        return WALKER_GREEN
    angle = math.degrees(math.atan2(middle[1], middle[0]))
    spike = front if angle > 120 else center if angle > 60 else back
    return WALKER_RED if spike else WALKER_GREEN


# The floating_enemy: a circle with 6 compartments, like pie pieces, counter-clockwise
# from the right. Which compartments have a spike
FLOATING_SPIKES = (False, True, False, True, False, True)
# The colors of a compartment with a spike (blue): darker and lighter
FLOATING_BLUE = ("#1030b0", "#4060f0")
FLOATING_CENTER = (8.0, 8.0)
FLOATING_LINES = 4


def floating_outline():
    """A circle of straight lines"""
    corners = []
    for step in range(6 * FLOATING_LINES):
        angle = step * 2 * math.pi / (6 * FLOATING_LINES)
        corners.append((FLOATING_CENTER[0] + WALKER_RADIUS * math.cos(angle),
                        FLOATING_CENTER[1] - WALKER_RADIUS * math.sin(angle)))
    return "M" + " L".join(f"{round(x, 3):g} {round(y, 3):g}" for x, y in corners) + " Z"


OUTLINES["floating_enemy"] = ("#1030b0", "#1030b0", 16, 16, floating_outline(), False)


def floating_colors(start, end):
    """The darker and lighter color of a line of the outline of a floating_enemy:
    blue at a compartment with a spike, green elsewhere"""
    middle = ((start[0] + end[0]) / 2 - FLOATING_CENTER[0], FLOATING_CENTER[1] - (start[1] + end[1]) / 2)
    angle = math.degrees(math.atan2(middle[1], middle[0])) % 360
    return FLOATING_BLUE if FLOATING_SPIKES[int(angle // 60) % 6] else WALKER_GREEN


# What is drawn only as a tile, not as a sprite of its own
TILE_ONLY = ["player_start"]


# The enemies of which the shell is drawn after being jumped on
SHELLS = []
# What enemies throw
THROWN = ["boss_fire"]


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
    if name == "floating_enemy":
        darker, lighter = floating_colors(start, end)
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
        dash_color = mix(color, "#ffffff", 0.45)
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
