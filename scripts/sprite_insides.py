"""The insides of the sprites, as seen in the 2D view.

The Ardean View only sees the outline of a sprite. The 2D view can look inside, and shows
what is in there: muscles, organs, bones and nerves for animals, veins and cells for plants,
and the material of an object. Everything is clipped to the outline, so that it stays inside.

The insides are drawn per sprite, in the coordinates of its outline,
see `scripts/enemy_outlines.py`.
"""

import math

# The colors of tissues
MUSCLE = "#c04040"
DARK_MUSCLE = "#8a2030"
ORGAN = "#9a3a6a"
HEART = "#e02040"
BONE = "#efe6cc"
NERVE = "#f0d060"
BRAIN = "#e8a0b0"
GUT = "#c08040"
GILL = "#e05070"
VEIN = "#60c060"
CELL = "#a0e0a0"
SPIKE = "#ff4040"
SPIKE_MUSCLE = "#a040c0"
WOOD = "#c09050"
STONE = "#a0a0a0"
METAL = "#b0b8c8"
POWDER = "#f0f0f0"
GAS = "#ffffff"


def n(x):
    """A number, as short as possible"""
    return f"{x:.2f}".rstrip("0").rstrip(".")


def line(x1, y1, x2, y2, color, width=0.5, extra=""):
    return (f'<line x1="{n(x1)}" y1="{n(y1)}" x2="{n(x2)}" y2="{n(y2)}" stroke="{color}" '
            f'stroke-width="{n(width)}" stroke-linecap="round"{extra}/>')


def circle(cx, cy, r, color, opacity=0.8):
    return f'<circle cx="{n(cx)}" cy="{n(cy)}" r="{n(r)}" fill="{color}" fill-opacity="{n(opacity)}"/>'


def ellipse(cx, cy, rx, ry, color, opacity=0.7, angle=0):
    rotate = f' transform="rotate({n(angle)} {n(cx)} {n(cy)})"' if angle else ""
    return (f'<ellipse cx="{n(cx)}" cy="{n(cy)}" rx="{n(rx)}" ry="{n(ry)}" fill="{color}" '
            f'fill-opacity="{n(opacity)}"{rotate}/>')


def path(d, color, width=0.5, fill="none", opacity=1.0):
    return (f'<path d="{d}" stroke="{color}" stroke-width="{n(width)}" fill="{fill}" '
            f'stroke-opacity="{n(opacity)}" stroke-linecap="round" stroke-linejoin="round"/>')


def fibers(x1, y1, x2, y2, count, length, color=MUSCLE, width=0.35):
    """Parallel muscle fibers along a line from (x1, y1) to (x2, y2)"""
    dx, dy = x2 - x1, y2 - y1
    size = math.hypot(dx, dy) or 1
    # Perpendicular
    px, py = -dy / size, dx / size
    parts = []
    for i in range(count):
        t = (i + 0.5) / count - 0.5
        ox, oy = px * t * length, py * t * length
        parts.append(line(x1 + ox, y1 + oy, x2 + ox, y2 + oy, color, width, ' stroke-opacity="0.7"'))
    return "".join(parts)


def zigzag(x1, y1, x2, y2, folds=4, amplitude=0.8, color=SPIKE, width=0.45):
    """A folded spike, from (x1, y1) at its base to (x2, y2) at its tip"""
    dx, dy = x2 - x1, y2 - y1
    size = math.hypot(dx, dy) or 1
    px, py = -dy / size * amplitude, dx / size * amplitude
    points = [(x1, y1)]
    for i in range(1, folds * 2):
        t = i / (folds * 2)
        side = 1 if i % 2 else -1
        points.append((x1 + dx * t + px * side, y1 + dy * t + py * side))
    points.append((x2, y2))
    d = "M" + " L".join(f"{n(x)} {n(y)}" for x, y in points)
    return path(d, color, width)


def compartment(cx, cy, tip_x, tip_y, spiked):
    """The insides of a compartment of an enemy: a folded spike with the purple muscles that push
    it out, or muscle fibers if it has no spike"""
    if spiked:
        return (fibers(cx, cy, (cx + tip_x) / 2, (cy + tip_y) / 2, 3, 1.6, SPIKE_MUSCLE, 0.4)
                + zigzag(cx, cy, tip_x, tip_y))
    return fibers(cx, cy, tip_x, tip_y, 4, 2.4)


# Which compartments of an enemy have a spike, per kind
WALKER_SPIKES = {
    "harmless": (), "forward": ("front",), "upwards": ("center",),
    "horizontal": ("back", "front"), "aggressive": ("back", "center", "front"),
}
ROUND_SPIKES = {
    "harmless": (), "forward": ("front",), "upwards": ("top",), "downward": ("bottom",),
    "aggressive": ("top", "front", "bottom", "back"),
}


def walker(kind):
    """A half circle, facing left, with three compartments separated by bone-like walls,
    and a nerve knot where the walls meet"""
    spikes = WALKER_SPIKES[kind]
    cx, cy, r = 8, 7.75, 7.25
    parts = []
    # The compartments: back (right), center (top), front (left)
    for name, angle in [("back", 30), ("center", 90), ("front", 150)]:
        a = math.radians(angle)
        tip = (cx + math.cos(a) * r * 0.85, cy - math.sin(a) * r * 0.85)
        base = (cx + math.cos(a) * r * 0.25, cy - math.sin(a) * r * 0.25)
        parts.append(compartment(*base, *tip, name in spikes))
    # The bone-like walls between the compartments
    for angle in [60, 120]:
        a = math.radians(angle)
        parts.append(line(cx, cy, cx + math.cos(a) * r, cy - math.sin(a) * r, BONE, 0.7))
    parts.append(line(cx - r, cy, cx + r, cy, BONE, 0.6))
    parts.append(circle(cx, cy - 0.8, 0.9, NERVE, 0.9))
    return "".join(parts)


def round_enemy(kind, flat_bottom):
    """A floating enemy (a circle) or bouncing enemy (a half circle on its flat side), facing left,
    with four compartments separated by bone-like walls, and a nerve knot in its center"""
    spikes = ROUND_SPIKES[kind]
    if flat_bottom:
        cx, cy, r = 8, 10, 6
    else:
        cx, cy, r = 8, 8, 7.25
    parts = []
    for name, angle in [("top", 90), ("front", 180), ("bottom", 270), ("back", 0)]:
        a = math.radians(angle)
        reach = r * 0.85 if not (flat_bottom and name == "bottom") else 4.5
        tip = (cx + math.cos(a) * reach, cy - math.sin(a) * reach)
        base = (cx + math.cos(a) * 1.5, cy - math.sin(a) * 1.5)
        parts.append(compartment(*base, *tip, name in spikes))
    for angle in [45, 135, 225, 315]:
        a = math.radians(angle)
        parts.append(line(cx, cy, cx + math.cos(a) * r * 1.6, cy - math.sin(a) * r * 1.6, BONE, 0.7))
    parts.append(circle(cx, cy, 1.2, NERVE, 0.9))
    return "".join(parts)


def humanoid(dy=0.0, color_organ=ORGAN):
    """An nsana: a brain in its head, a spine, ribs, a heart, a stomach and muscles in its limbs.
    `dy` moves it down, for a player that holds a balloon"""
    parts = [
        ellipse(8, 4.3 + dy, 2.2, 2.4, BRAIN, 0.8),
        circle(9.2, 4 + dy, 0.5, NERVE, 0.9),
        # The spine
        line(8, 8 + dy, 8, 20 + dy, BONE, 0.7),
    ]
    for i in range(4):
        y = 11 + i * 1.6 + dy
        parts.append(path(f"M8 {n(y)} Q6.2 {n(y + 0.4)} 6.3 {n(y + 1.2)}", BONE, 0.45))
        parts.append(path(f"M8 {n(y)} Q9.8 {n(y + 0.4)} 9.7 {n(y + 1.2)}", BONE, 0.45))
    parts += [
        circle(8.9, 12.3 + dy, 0.9, HEART, 0.9),
        ellipse(7.3, 17.5 + dy, 1.4, 1.0, color_organ, 0.7),
        # Muscles in the legs and arms
        fibers(7.0, 21 + dy, 5.4, 30 + dy, 3, 1.2),
        fibers(9.0, 21 + dy, 10.6, 30 + dy, 3, 1.2),
        fibers(5.5, 11.5 + dy, 2.5, 15 + dy, 2, 0.8),
        fibers(10.5, 11.5 + dy, 13.5, 15 + dy, 2, 0.8),
        fibers(5.5, 15.5 + dy, 2.5, 19 + dy, 2, 0.8),
        fibers(10.5, 15.5 + dy, 13.5, 19 + dy, 2, 0.8),
    ]
    return "".join(parts)


def balloon_player():
    """A player holding a balloon: the balloon is filled with gas"""
    return (humanoid(dy=32)
            + ellipse(12, 10, 3, 7.5, GAS, 0.25)
            + circle(12.8, 6, 1, GAS, 0.6)
            # The arm that holds the balloon, with its muscles
            + fibers(11, 41, 14.2, 34, 2, 0.8))


def ra_nifid():
    """A Ra Nifid: built like the nsana, but stockier"""
    return "".join([
        ellipse(8, 3.2, 1.8, 1.9, BRAIN, 0.8),
        circle(9, 3, 0.45, NERVE, 0.9),
        line(8, 6, 8, 19, BONE, 0.7),
        path("M8 9 Q5.5 9.5 5.5 11 M8 9 Q10.5 9.5 10.5 11 M8 11.5 Q5.5 12 5.6 13.5 "
             "M8 11.5 Q10.5 12 10.4 13.5", BONE, 0.45),
        circle(9, 10.5, 0.9, HEART, 0.9),
        ellipse(7.5, 16, 1.8, 1.3, ORGAN, 0.7),
        fibers(6, 21, 4, 30, 3, 1.3),
        fibers(10, 21, 12, 30, 3, 1.3),
    ])


def fish(length, height, tail_x, eye_x):
    """A fish: a spine with ribs, gills behind its eye, a swim bladder and a gut"""
    mid = height / 2
    parts = [line(eye_x + 3, mid, tail_x, mid, BONE, 0.6)]
    for i in range(int((tail_x - eye_x - 4) / 2)):
        x = eye_x + 4 + i * 2
        parts.append(line(x, mid - 1.6, x + 0.6, mid, BONE, 0.35))
        parts.append(line(x, mid + 1.6, x + 0.6, mid, BONE, 0.35))
    parts += [
        circle(eye_x, mid - 0.8, 0.8, NERVE, 0.9),
        path(f"M{n(eye_x + 1.8)} {n(mid - 2)} Q{n(eye_x + 2.6)} {n(mid)} {n(eye_x + 1.8)} {n(mid + 2)}", GILL, 0.5),
        path(f"M{n(eye_x + 2.6)} {n(mid - 2)} Q{n(eye_x + 3.4)} {n(mid)} {n(eye_x + 2.6)} {n(mid + 2)}", GILL, 0.5),
        ellipse((eye_x + tail_x) / 2, mid - 1.2, (tail_x - eye_x) / 5, 0.9, GAS, 0.5),
        ellipse((eye_x + tail_x) / 2 - 1, mid + 1.3, (tail_x - eye_x) / 6, 0.7, GUT, 0.7),
    ]
    return "".join(parts)


def tahti_neml():
    """A Tahti Neml, as a shrew: a brain, a spine, a heart, a stomach and leg muscles"""
    return "".join([
        ellipse(11.5, 7.5, 1.5, 1.1, BRAIN, 0.8),
        circle(12.8, 7.2, 0.45, NERVE, 0.9),
        path("M10 8.5 Q6 7.5 2.5 9.5", BONE, 0.6),
        circle(9, 10, 0.8, HEART, 0.9),
        ellipse(5.5, 10.3, 1.6, 0.9, GUT, 0.7),
        fibers(4, 11, 4, 12, 2, 1),
        fibers(11, 11, 11, 12, 2, 1),
    ])


def hadmsh_hab():
    """A Hadmsh Hab, an algae-like plant with two arms: veins in its arms and body, and cells.
    As a plant, it has no heart and no brain"""
    return "".join([
        line(4.5, 12, 4.5, 2, VEIN, 0.4),
        line(11, 12, 12.5, 4, VEIN, 0.4),
        ellipse(8, 12.3, 3.5, 1.8, VEIN, 0.4),
        circle(8, 10.3, 1, CELL, 0.9),
        circle(6, 13, 0.6, CELL, 0.9),
    ])


def zar_hyet():
    """A Zar Hyet, as a roundworm: a gut through its body, and rings of muscle"""
    parts = [path("M1.5 9.8 Q4 7.3 7 9.8 Q10 12.3 13 9.8 L14.8 9.8", GUT, 0.5)]
    for x in [3, 5, 7, 9, 11, 13]:
        parts.append(line(x, 8.2 if x < 8 else 9, x, 11.5 if x > 6 else 10.5, MUSCLE, 0.3,
                          ' stroke-opacity="0.7"'))
    parts.append(circle(1.8, 9.8, 0.4, NERVE, 0.9))
    return "".join(parts)


def balat_srar():
    """A Balat Srar, as an oyster: a hard shell, with a soft body inside: a mantle, gills,
    the muscle that closes the shell and a heart"""
    return "".join([
        path("M2 7.3 C8 5.3 15 5.3 21 7.5 Q19 10.5 10 11.5 Q4 11 2 7.3 Z", ORGAN, 0.4,
             fill=ORGAN, opacity=0.6),
        path("M5 8.3 Q11 7 17 8 M5 9.3 Q11 8.3 17 9.3", GILL, 0.45),
        circle(19.5, 8.5, 1.5, DARK_MUSCLE, 0.8),
        circle(12, 10, 0.6, HEART, 0.9),
        circle(27.5, 6.5, 0.6, NERVE, 0.9),
    ])


def bes_sallur():
    """A Bes Sallur, a snake: a long spine with ribs, a brain, a heart and a long gut"""
    parts = [path("M8 8 Q16 8 32 8 Q48 8 64 8 Q80 8 92 8", BONE, 0.6)]
    for x in range(14, 90, 3):
        parts.append(line(x, 6.8, x + 0.8, 9.2, BONE, 0.3))
    parts += [
        ellipse(6, 7, 2.5, 1.8, BRAIN, 0.8),
        circle(4, 6.5, 0.6, NERVE, 0.9),
        circle(16, 9, 0.9, HEART, 0.9),
        path("M20 9.3 Q40 10.5 60 9.3 Q75 8.5 88 9", GUT, 0.6),
    ]
    return "".join(parts)


def mil_dwili(arm_end):
    """A Mil Dwili, a carnivorous plant: air chambers in its cap, a digestive sac under it, and
    muscles along its two arms, with which it strikes. As a plant, it has no heart and no brain"""
    return "".join([
        circle(11, 5.5, 1.2, GAS, 0.6),
        circle(16, 4.5, 1.4, GAS, 0.6),
        circle(21, 5.5, 1.2, GAS, 0.6),
        ellipse(16, 8.5, 8, 1.6, ORGAN, 0.6),
        fibers(8, 12, 8, arm_end, 3, 2.4),
        fibers(24, 12, 24, arm_end, 3, 2.4),
        line(8, 12, 8, arm_end, DARK_MUSCLE, 0.4),
        line(24, 12, 24, arm_end, DARK_MUSCLE, 0.4),
    ])


def plant_enemy():
    """A plant enemy: a vascular bundle through its stem, veins into its leaves, and a digestive
    sac in its head"""
    parts = [line(8, 31, 8, 4, VEIN, 0.6)]
    for y, side in [(22, -1), (17, -1), (12, -1), (21, 1), (16, 1), (11, 1)]:
        parts.append(line(8, y, 8 + side * 4.5, y - 1.5, VEIN, 0.35))
    parts += [circle(8, 7, 1.3, ORGAN, 0.7), circle(8, 26, 0.5, CELL, 0.9)]
    return "".join(parts)


def jirri_basla():
    """A Jirri Basla, a crop: veins through its leaves and stalk, and seeds in its ear"""
    parts = [line(24, 14.5, 24, 8, VEIN, 0.6), path("M3 14.6 Q12 13 20 13.5", VEIN, 0.4),
             path("M45 14.6 Q36 13 28 13.5", VEIN, 0.4)]
    for y in [8.5, 10, 11.5]:
        parts.append(circle(23, y, 0.6, CELL, 0.9))
        parts.append(circle(25, y, 0.6, CELL, 0.9))
    return "".join(parts)


def bar_prala():
    """A Bar Prala, a mushroom: gills under its cap, and threads of fungus in its stem"""
    parts = []
    for x in [3, 5, 7, 9, 11, 13]:
        parts.append(line(x, 6.8, 8 + (x - 8) * 0.7, 4.5, CELL, 0.35))
    for x in [7, 8, 9]:
        parts.append(path(f"M{x} 14.5 Q{x + 0.5} 11 {x} 7.5", CELL, 0.3))
    parts.append(circle(8, 3.5, 0.7, CELL, 0.8))
    return "".join(parts)


def ilma_kabosh():
    """An Ilma Kabosh, a floating plant: air chambers that make it float, veins, and roots"""
    parts = [path("M2 5 Q16 3 30 5", VEIN, 0.4)]
    for x in [5, 9, 13, 17, 21, 25, 28]:
        parts.append(circle(x, 4.8, 0.9, GAS, 0.6))
    for x1, x2 in [(11, 11.5), (20, 20.5)]:
        parts.append(line(x1, 8, x2, 13.5, VEIN, 0.4))
    return "".join(parts)


def cross():
    """A cross: made of wood, with its grain"""
    parts = []
    for x in [7, 8, 9]:
        parts.append(line(x, 1.5, x, 14.5, WOOD, 0.3))
    for y in [7, 8, 9]:
        parts.append(line(1.5, y, 14.5, y, WOOD, 0.3))
    parts.append(circle(8, 8, 0.9, WOOD, 0.9))
    return "".join(parts)


def flashbang():
    """A flashbang: powder inside a metal can, with a fuse at its top"""
    parts = [path("M6 4.5 L6 14 L10 14 L10 4.5", METAL, 0.4)]
    for x, y in [(7, 7), (8.5, 8), (7.5, 10), (9, 11), (7, 12.5), (8.5, 13), (8, 6)]:
        parts.append(circle(x, y, 0.5, POWDER, 0.9))
    parts.append(line(8, 4, 8, 2, NERVE, 0.5))
    return "".join(parts)


def extra_life():
    """An extra life: a heart, with its chambers and blood vessels"""
    return "".join([
        line(8, 4, 8, 12, DARK_MUSCLE, 0.5),
        ellipse(5, 6, 2, 2.3, HEART, 0.7),
        ellipse(11, 6, 2, 2.3, HEART, 0.7),
        circle(8, 9.5, 1, DARK_MUSCLE, 0.8),
    ])


def spike(direction):
    """A spike: hard and pointed, with growth lines"""
    parts = []
    for t in [0.3, 0.55, 0.8]:
        half = 5 * (1 - t)
        y = 15 - 14 * t
        parts.append(line(8 - half, y, 8 + half, y, METAL, 0.4))
    parts.append(circle(8, 12, 0.8, METAL, 0.8))
    rotation = {"up": 0, "right": 90, "down": 180, "left": 270}[direction]
    return f'<g transform="rotate({rotation} 8 8)">{"".join(parts)}</g>'


def shrine_inner_edges(y):
    """Where the opening of the shrine is, at a height: its left and right side.
    The opening follows the curves of the outline of the shrine"""
    def bezier(a, control, b, t):
        return tuple((1 - t) ** 2 * a[i] + 2 * (1 - t) * t * control[i] + t ** 2 * b[i]
                     for i in range(2))
    curve = [bezier((13, 1), (4, 5), (8, 18), t / 20) for t in range(21)]
    curve += [bezier((8, 18), (13.5, 30.5), (19, 43), t / 20) for t in range(1, 21)]
    curve += [(19, 47)]
    left = min(curve, key=lambda point: abs(point[1] - y))[0]
    return left, 48 - left


def shrine():
    """The shrine of Dahl Radam, as drawn in the book: two pillars of bricks"""
    parts = []
    for row, y in enumerate(range(5, 45, 4)):
        left, right = shrine_inner_edges(y)
        parts.append(line(1, y, left, y, STONE, 0.4))
        parts.append(line(right, y, 47, y, STONE, 0.4))
        # The joints between the bricks, in every other place on each row
        top = y - 4
        for x in range(4 if row % 2 else 7, 48, 6):
            top_left, top_right = shrine_inner_edges(top)
            if x < min(left, top_left) - 0.5 or x > max(right, top_right) + 0.5:
                parts.append(line(x, top, x, y, STONE, 0.4))
    # Pebbles of the gravel in the opening, as in the drawing in the book
    for x in (21, 24.5, 27):
        parts.append(circle(x, 45.5, 0.8, STONE, 0.6))
    return "".join(parts)


def insides(name):
    """The insides of a sprite, as SVG elements in the coordinates of its outline"""
    for kind in WALKER_SPIKES:
        if name == f"{kind}_walker":
            return walker(kind)
    for kind in ROUND_SPIKES:
        if name == f"{kind}_floater":
            return round_enemy(kind, flat_bottom=False)
        if name == f"{kind}_bouncer":
            return round_enemy(kind, flat_bottom=True)
    if name.startswith("spike_"):
        return spike(name[len("spike_"):])
    return {
        "player_1": humanoid,
        "player_2": humanoid,
        "nsana": humanoid,
        "player_1_balloon": balloon_player,
        "ra_nifid": ra_nifid,
        "kobor_hoot": lambda: fish(32, 16, 26, 5),
        "ara_hoot": lambda: fish(16, 16, 12, 3.5),
        "tahti_neml": tahti_neml,
        "hadmsh_hab": hadmsh_hab,
        "zar_hyet": zar_hyet,
        "balat_srar": balat_srar,
        "bes_sallur": bes_sallur,
        "mil_dwili": lambda: mil_dwili(40),
        "mil_dwili_striking": lambda: mil_dwili(74),
        "plant_enemy": plant_enemy,
        "jirri_basla": jirri_basla,
        "bar_prala": bar_prala,
        "ilma_kabosh": ilma_kabosh,
        "cross": cross,
        "flashbang": flashbang,
        "extra_life": extra_life,
        "shrine": shrine,
    }[name]()
