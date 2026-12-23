# Levels

The game has no level editor.
To edit a level, use the [Tiled map editor](https://www.mapeditor.org/).

## The levels of the journey

The game has 9 levels, stored in the folder `assets/levels`,
from [`level_1.tmx`](https://github.com/richelbilderbeek/super_ardean_brothers/blob/main/assets/levels/level_1.tmx) to [`level_9.tmx`](https://github.com/richelbilderbeek/super_ardean_brothers/blob/main/assets/levels/level_9.tmx).

All levels are made by the script [`scripts/create_levels.py`](https://github.com/richelbilderbeek/super_ardean_brothers/blob/main/scripts/create_levels.py).

| Filename | Level |
|---|---|
| [`level_1.tmx`](https://github.com/richelbilderbeek/super_ardean_brothers/blob/main/assets/levels/level_1.tmx) | [![level_1](sprites/levels/level_1.svg)](sprites/levels/level_1.svg) |
| [`level_2.tmx`](https://github.com/richelbilderbeek/super_ardean_brothers/blob/main/assets/levels/level_2.tmx) | [![level_2](sprites/levels/level_2.svg)](sprites/levels/level_2.svg) |
| [`level_3.tmx`](https://github.com/richelbilderbeek/super_ardean_brothers/blob/main/assets/levels/level_3.tmx) | [![level_3](sprites/levels/level_3.svg)](sprites/levels/level_3.svg) |
| [`level_4.tmx`](https://github.com/richelbilderbeek/super_ardean_brothers/blob/main/assets/levels/level_4.tmx) | [![level_4](sprites/levels/level_4.svg)](sprites/levels/level_4.svg) |
| [`level_5.tmx`](https://github.com/richelbilderbeek/super_ardean_brothers/blob/main/assets/levels/level_5.tmx) | [![level_5](sprites/levels/level_5.svg)](sprites/levels/level_5.svg) |
| [`level_6.tmx`](https://github.com/richelbilderbeek/super_ardean_brothers/blob/main/assets/levels/level_6.tmx) | [![level_6](sprites/levels/level_6.svg)](sprites/levels/level_6.svg) |
| [`level_7.tmx`](https://github.com/richelbilderbeek/super_ardean_brothers/blob/main/assets/levels/level_7.tmx) | [![level_7](sprites/levels/level_7.svg)](sprites/levels/level_7.svg) |
| [`level_8.tmx`](https://github.com/richelbilderbeek/super_ardean_brothers/blob/main/assets/levels/level_8.tmx) | [![level_8](sprites/levels/level_8.svg)](sprites/levels/level_8.svg) |
| [`level_9.tmx`](https://github.com/richelbilderbeek/super_ardean_brothers/blob/main/assets/levels/level_9.tmx) | [![level_9](sprites/levels/level_9.svg)](sprites/levels/level_9.svg) |

Every level ends with a row of 10 finish blocks, that the player can reach.

In Tiled, the levels use the tileset for level design, [`tileset_design.svg`](https://github.com/richelbilderbeek/super_ardean_brothers/blob/main/assets/levels/tileset_design.svg).
Its tiles show what they will be in the game: blocks are filled in,
and the kinds of crates have a letter: '?' for a crate,
'P' for a crate with a cross and '+1' for an extra life block.
Crates with a 'v' are opened by standing on them and pressing Down.
The game itself only shows the outlines of the tiles, from [`tileset.svg`](https://github.com/richelbilderbeek/super_ardean_brothers/blob/main/assets/levels/tileset.svg).

The tileset for level design:

[![The tileset for level design](sprites/tileset_design.svg){ width="100%" }](sprites/tileset_design.svg)

The tutorial has a level of its own, [`tutorial.tmx`](https://github.com/richelbilderbeek/super_ardean_brothers/blob/main/assets/levels/tutorial.tmx), made by the script [`scripts/create_levels.py`](https://github.com/richelbilderbeek/super_ardean_brothers/blob/main/scripts/create_levels.py).
The menu screens have levels too: [`menu.tmx`](https://github.com/richelbilderbeek/super_ardean_brothers/blob/main/assets/levels/menu.tmx), [`about.tmx`](https://github.com/richelbilderbeek/super_ardean_brothers/blob/main/assets/levels/about.tmx) and [`controls.tmx`](https://github.com/richelbilderbeek/super_ardean_brothers/blob/main/assets/levels/controls.tmx),
made by the script [`scripts/create_menu_levels.py`](https://github.com/richelbilderbeek/super_ardean_brothers/blob/main/scripts/create_menu_levels.py).
These are 20 by 18 tiles, to fit the screens, so these should probably not be resized.
The player start tile is where the invisible, flying character is.

| Filename | Level |
|---|---|
| [`tutorial.tmx`](https://github.com/richelbilderbeek/super_ardean_brothers/blob/main/assets/levels/tutorial.tmx) | [![tutorial](sprites/levels/tutorial.svg)](sprites/levels/tutorial.svg) |
| [`menu.tmx`](https://github.com/richelbilderbeek/super_ardean_brothers/blob/main/assets/levels/menu.tmx) | [![menu](sprites/levels/menu.svg)](sprites/levels/menu.svg) |
| [`about.tmx`](https://github.com/richelbilderbeek/super_ardean_brothers/blob/main/assets/levels/about.tmx) | [![about](sprites/levels/about.svg)](sprites/levels/about.svg) |
| [`controls.tmx`](https://github.com/richelbilderbeek/super_ardean_brothers/blob/main/assets/levels/controls.tmx) | [![controls](sprites/levels/controls.svg)](sprites/levels/controls.svg) |

## How to edit a level

1. Install [Tiled](https://www.mapeditor.org/)
2. In Tiled, open a level, for example [`assets/levels/level_1.tmx`](https://github.com/richelbilderbeek/super_ardean_brothers/blob/main/assets/levels/level_1.tmx)
3. Pick a tile from the tileset and draw it on the map
4. Save the level
5. Run the game to play the changed level

## Rules for levels

- A level has one tile layer
- A level uses the tileset [`tileset_design.svg`](https://github.com/richelbilderbeek/super_ardean_brothers/blob/main/assets/levels/tileset_design.svg), in the same folder as the level
- Each tile is 16 by 16 pixels
- The **player start** tile (a person) is where the player starts
- The **harmless_walker** tile is where a walker enemy without spikes starts.
  The tiles of the other enemies, such as **forward_walker** and **harmless_floater**,
  are where those enemies start
- Touching the (white) **finish** tiles clears the level
- A **cross crate** looks like a crate, and gives a cross
- A **plant_enemy** block is in the ground: a plant comes out of it
- **Lava** is at the bottom of a lower area, **water** fills one,
  and a **pit_edge** block, marked '|', is a ground block at its edge
- An **extra life block** looks like a crate, and gives an extra life
