#!/usr/bin/env python3
"""Create a sprite of each nsana that the book names, in assets/nsana.

Every nsana has the outline of the player, in a color of its own, so that the nsana
can be told apart. Yendred and Drabk are the players of the game, and have their
sprites `assets/sprites/player_1.svg` and `assets/sprites/player_2.svg`.
The smallest child, Trab, is half the size of the others.

The sprites are shown in the table 'The nsana in the book' at the 'Arde' page.

Usage, from the root of the repository:

    python3 scripts/create_nsana_sprites.py
"""

import os
import re

import enemy_outlines

# file name: (hue, scale)
NSANA = {
    "yendreds_father": (210, 1.0),
    "tssil": (300, 1.0),
    "tba_kryd": (10, 1.0),
    "ladrd": (180, 1.0),
    "tba_shrin": (55, 1.0),
    "tba_hlyak": (160, 1.0),
    "rdidn_brother_1": (105, 1.0),
    "rdidn_brother_2": (255, 1.0),
    "na": (340, 1.0),
    "trab": (280, 0.5),
    "dar_jisbo": (35, 1.0),
    "fls_bwit": (140, 1.0),
    "ajemsana": (75, 1.0),
}


def scaled(outline, scale):
    """The path data of an outline, with all coordinates multiplied by a scale"""
    return re.sub(
        r"([\d.]+) ([\d.]+)",
        lambda match: f"{float(match.group(1)) * scale:g} {float(match.group(2)) * scale:g}",
        outline,
    )


def main():
    os.makedirs("assets/nsana", exist_ok=True)
    for name, (hue, scale) in NSANA.items():
        enemy_outlines.OUTLINES[name] = (
            *enemy_outlines.bright(hue),
            16 * scale,
            32 * scale,
            scaled(enemy_outlines.PLAYER_OUTLINE, scale),
            False,
        )
        with open(f"assets/nsana/{name}.svg", "w") as file:
            file.write(enemy_outlines.enemy_svg(name))


if __name__ == "__main__":
    main()
