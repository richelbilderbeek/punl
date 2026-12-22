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
    "walk_enemy": ("#6018a0", "#9030d0", 16, 16,
        "M4 12 Q1 9 2 5 Q3 1 8 1 Q12 1 13 4 L15 2.5 L14.5 7 Q14 11 12 12 L12.5 15 L10 15 L10 12.5 L7 12.5 L7 15 L4.5 15 Z",
        True),
    "shell_enemy": ("#2a8a2a", "#40b040", 16, 16,
        "M1 6 Q1 2 4 2 Q6.5 2 6.5 5 L6.5 7 Q8 3 12 4 Q15.5 5 15 11 L14 12 L13 15 L10 15 L10 13 "
        "L7 13 L7 15 L4 15 L4.5 12 Q3 9 3.5 8 Q1 8 1 6 Z",
        True),
    "beetle_enemy": ("#304080", "#4a60b0", 16, 12,
        "M1 9 Q1 7 3 7 Q4 1 10 1 Q15 1 15 8 L15 9 L13 9 L13 11 L10 11 L10 10 L6 10 L6 11 "
        "L3 11 L3 10 Q1 10.5 1 9 Z",
        True),
    "flying_shell_enemy": ("#a02020", "#d04040", 16, 16,
        "M1 6 Q1 2 4 2 Q6.5 2 6.5 5 L6.5 7 Q7.5 4 9 3.5 L8 0.5 Q12 0.5 13 4.2 Q15.5 5 15 11 "
        "L14 12 L13 15 L10 15 L10 13 L7 13 L7 15 L4 15 L4.5 12 Q3 9 3.5 8 Q1 8 1 6 Z",
        False),
    "spike_enemy": ("#b03010", "#e05030", 16, 12,
        "M1 10 L2 6 L1 4 L4 4.5 L4.5 1.5 L7 3.5 L9 1 L10.5 3.8 L13 2 L13 5 L15 5 L14.5 8 "
        "L15 10 L13 10 L13 11 L10 11 L10 10.5 L6 10.5 L6 11 L3 11 L3 10.5 Z",
        True),
    "fish_enemy": ("#c03030", "#f05050", 16, 10,
        "M1 5 Q5 0 10 2 L15 1 Q13 5 15 9 L10 8 Q5 10 1 5 Z",
        False),
    "squid_enemy": ("#505070", "#7878a0", 16, 16,
        "M8 1 Q13 4 12.5 9 L14 15 L11.5 12 L10 15 L8 12.5 L6 15 L4.5 12 L2 15 L3.5 9 Q3 4 8 1 Z",
        False),
    "bullet_enemy": ("#0080b0", "#00b0e0", 16, 16,
        "M1 8 C1 3 4 2 8 2 L13 2 L13 1 L15 1 L15 15 L13 15 L13 14 L8 14 C4 14 1 13 1 8 Z",
        False),
    "lava_ball_enemy": ("#c04000", "#f07020", 16, 16,
        "M8 15 C2 15 1 9 3 6 L3.5 2 L5.5 4.5 L8 1 L10.5 4.5 L12.5 2 L13 6 C15 9 14 15 8 15 Z",
        False),
    "fire_bar_enemy": ("#b05000", "#e08020", 32, 6,
        "M3 1 Q5.5 0 8 1 Q10.5 0 13 1 Q15.5 0 18 1 Q20.5 0 23 1 Q25.5 0 28 1 Q31 1 31 3 "
        "Q31 5 28 5 Q25.5 6 23 5 Q20.5 6 18 5 Q15.5 6 13 5 Q10.5 6 8 5 Q5.5 6 3 5 Q1 5 1 3 Q1 1 3 1 Z",
        False),
    "hammer_enemy": ("#2a7a5a", "#40a080", 16, 16,
        "M5 15 L5.5 11 Q3 10 3.5 7 Q2 6.5 2.5 4 Q3 1.5 6 1.5 Q8.5 1.5 8.5 4 L8.5 5 L11 3 L10 1 "
        "L15 0.5 L15.5 3 L12.5 3.5 L10 7 Q11 9 10 11 L11 15 L8 15 L8 12.5 L7.5 12.5 L7.5 15 Z",
        True),
    "cloud_enemy": ("#707020", "#a0a040", 16, 16,
        "M2 13 Q0.5 13 0.5 10.5 Q0.5 8 3 8 Q3 5 6 5.5 L6 3 Q6 1 8 1 Q10 1 10 3 L10 5.5 "
        "Q13 5 13 8 Q15.5 8 15.5 10.5 Q15.5 13 13.5 13 Q12 15.5 9.5 14 Q8 15.5 6.5 14 Q4 15.5 2 13 Z",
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
    "shell_enemy_shell": ("#2a8a2a", "#40b040", 16, 12,
        "M1 9 Q1 1 8 1 Q15 1 15 9 L14 11 L2 11 Z",
        True),
    "beetle_enemy_shell": ("#304080", "#4a60b0", 16, 12,
        "M1 10 Q1 2 8 1 Q15 2 15 10 Q8 11.5 1 10 Z",
        True),
    # What enemies throw: a hammer of the hammer_enemy, and the fire of the boss_enemy
    "hammer": ("#505050", "#808080", 10, 9,
        "M1 0.5 L9 0.5 Q9.8 2 9 3.5 L6 3.5 L6.3 8.5 L3.7 8.5 L4 3.5 L1 3.5 Q0.2 2 1 0.5 Z",
        False),
    "boss_fire": ("#c04010", "#e07030", 16, 7,
        "M1 3.5 Q4 0.5 9 1.5 L15 0.5 L12.5 2.5 L15.5 3.5 L12.5 4.5 L15 6.5 L9 5.5 Q4 6.5 1 3.5 Z",
        False),
    # What the player shoots, after taking a fire flower: a ball of fire, as wide as half a block
    "fire_ball": ("#ff3000", "#ffd000", 8, 8,
        "M4 0.5 L5.2 2.2 L7.5 2 L6.3 4 L7.5 6 L5.2 5.8 L4 7.5 L2.8 5.8 L0.5 6 L1.7 4 L0.5 2 L2.8 2.2 Z",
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
    "magic_mushroom": ("#d02020", "#ff3030", 16, 16,
        "M1 9.5 C1 4 4 1 8 1 C12 1 15 4 15 9.5 Q15 10.5 13.5 10.5 L11 10.5 L11.5 14 "
        "Q11.5 15 10.5 15 L5.5 15 Q4.5 15 4.5 14 L5 10.5 L2.5 10.5 Q1 10.5 1 9.5 Z",
        True),
    "fire_flower": ("#ff3030", "#ffd000", 16, 16,
        "M8 1 Q11 0 12 2.5 Q14.5 3 13.5 5.5 Q12 7.5 9 7 L9 9 Q12 7.5 14 9 Q12 11.5 9 11 "
        "L9 15 L7 15 L7 11 Q4 11.5 2 9 Q4 7.5 7 9 L7 7 Q4 7.5 2.5 5.5 Q1.5 3 4 2.5 Q5 0 8 1 Z",
        False),
    "star": ("#ff9090", "#ffffff", 16, 16,
        "M1 1 L8 5 L15 1 L11 8 L15 15 L8 11 L1 15 L5 8 Z",
        False),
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
# Cannon blocks, that shoot bullet_enemies: a block with a barrel, pointing left or right
OUTLINES.update({
    "cannon_left": ("#0080b0", "#00b0e0", 16, 16,
        "M1 5 L7 5 L7 2 L15 2 L15 15 L7 15 L7 11 L1 11 Z", False),
    "cannon_right": ("#0080b0", "#00b0e0", 16, 16,
        "M15 5 L9 5 L9 2 L1 2 L1 15 L9 15 L9 11 L15 11 Z", False),
})
# The block that a fire_bar_enemy hangs from
OUTLINES.update({
    "fire_bar_block": ("#c04000", "#f08020", 16, 16, "M1 1 L15 1 L15 15 L9 15 L8 13 L7 15 L1 15 Z", False),
})
# What is drawn only as a tile, not as a sprite of its own
TILE_ONLY = ["player_start", "cannon_left", "cannon_right", "fire_bar_block"]


def solid_svg(name, fill):
    """A player, filled in, with the same moving outline: as drawn after taking a fire flower"""
    svg = enemy_svg(name)
    _, _, _, _, outline, _ = OUTLINES[name]
    path = "M" + " L".join(f"{number(x)} {number(y)}" for x, y in points(outline)) + " Z"
    filled = f'<path d="{path}" fill="{fill}"/>'
    return svg.replace("\n<g ", f"\n{filled}\n<g ", 1)


# The enemies of which the shell is drawn after being jumped on
SHELLS = ["shell_enemy_shell", "beetle_enemy_shell"]
# What enemies throw
THROWN = ["hammer", "boss_fire"]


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


def segments(name, scale=1.0, offset=(0.0, 0.0)):
    """The lines of the outline of an enemy, as SVG paths, each in its own color"""
    darker, lighter, _, _, outline, _ = OUTLINES[name]
    corners = [(x * scale + offset[0], y * scale + offset[1]) for x, y in points(outline)]
    paths = []
    for start, end in zip(corners, corners[1:] + corners[:1]):
        color = mix(lighter, darker, steepness(start, end))
        paths.append(
            f'<path class="segment" stroke="{color}" '
            f'd="M{number(start[0])} {number(start[1])} L{number(end[0])} {number(end[1])}"/>'
        )
    return "".join(paths)


def track(name):
    """The moving outline of an enemy that walks: dashes of a lighter color along its outline.
    Every line has its dash offset, so that the dashes go on from one line to the next.
    The game changes the dash offsets to move the dashes"""
    darker, lighter, _, _, outline, _ = OUTLINES[name]
    corners = points(outline)
    paths = []
    distance = 0.0
    for start, end in zip(corners, corners[1:] + corners[:1]):
        color = mix(lighter, darker, steepness(start, end))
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
