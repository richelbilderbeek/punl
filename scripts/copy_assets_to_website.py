#!/usr/bin/env python3
"""Copy the sprites and the Ardean font to the website.

The sprites are copied to docs/sprites, for the 'Sprites' page of the website.
The Ardean font is copied to docs/fonts, so that the website uses it.

The tiles in assets/levels/tileset.svg are each put in a file of their own,
named after the id of the tile in the tileset.
This is done by the CI scripts, so that no file is stored twice.

Usage, from the root of the repository:

    python3 scripts/copy_assets_to_website.py
"""

import os
import re
import shutil

SIZE = 16


def main():
    os.makedirs("docs/fonts", exist_ok=True)
    shutil.copy("assets/fonts/ArdeanFont.ttf", "docs/fonts/ArdeanFont.ttf")
    os.makedirs("docs/sprites/tiles", exist_ok=True)
    for name in ["player_1", "player_1_solid", "player_2", "player_2_solid", "walk_enemy", "magic_mushroom", "star", "fire_flower", "extra_life",
    "shell_enemy", "beetle_enemy", "flying_shell_enemy", "plant_enemy", "hammer_enemy",
    "cloud_enemy", "spike_enemy", "fish_enemy", "squid_enemy", "bullet_enemy",
    "lava_ball_enemy", "fire_bar_enemy", "boss_enemy", "shell_enemy_shell", "beetle_enemy_shell", "hammer", "boss_fire", "balloon"]:
        shutil.copy(f"assets/sprites/{name}.svg", f"docs/sprites/{name}.svg")
    # The tileset for level design, as shown on the 'Editing levels' page
    shutil.copy("assets/levels/tileset_design.svg", "docs/sprites/tileset_design.svg")
    # Every tile in a file of its own: the tiles in the game in docs/sprites/tiles,
    # the tiles for level design in docs/sprites/design_tiles
    for tileset_path, folder in [
        ("assets/levels/tileset.svg", "docs/sprites/tiles"),
        ("assets/levels/tileset_design.svg", "docs/sprites/design_tiles"),
    ]:
        os.makedirs(folder, exist_ok=True)
        with open(tileset_path) as file:
            tileset = file.read()
        for group in re.findall(r'<g id="[^"]+".*?</g>', tileset, re.DOTALL):
            name = re.search(r'id="([^"]+)"', group).group(1)
            tile = re.sub(r'transform="translate\([^)]*\)"', 'transform="translate(0 0)"', group)
            with open(f"{folder}/{name}.svg", "w") as file:
                file.write(
                    f'<svg xmlns="http://www.w3.org/2000/svg" width="{SIZE}" height="{SIZE}" '
                    f'viewBox="0 0 {SIZE} {SIZE}">\n{tile}\n</svg>\n'
                )


if __name__ == "__main__":
    main()
