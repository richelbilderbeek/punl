# Editing levels

The game has no level editor.
To edit a level, use the [Tiled map editor](https://www.mapeditor.org/).

## Levels

The game has 16 levels, stored in the folder `assets/levels`,
one for each level of a famous platform game, world by world:
`level_1.tmx` is world 1 level 1, `level_5.tmx` is world 2 level 1,
up to `level_16.tmx`, which is world 4 level 4.
For levels that have two parts, only the bigger part is used.

Level 1 is made by hand. The others are made by the script `scripts/create_levels.py`.

| Filename | Level |
|---|---|
| [`level_1.tmx`](https://github.com/richelbilderbeek/super_ardean_brothers/blob/main/assets/levels/level_1.tmx) | ![level_1](sprites/levels/level_1.svg) |
| [`level_2.tmx`](https://github.com/richelbilderbeek/super_ardean_brothers/blob/main/assets/levels/level_2.tmx) | ![level_2](sprites/levels/level_2.svg) |
| [`level_3.tmx`](https://github.com/richelbilderbeek/super_ardean_brothers/blob/main/assets/levels/level_3.tmx) | ![level_3](sprites/levels/level_3.svg) |
| [`level_4.tmx`](https://github.com/richelbilderbeek/super_ardean_brothers/blob/main/assets/levels/level_4.tmx) | ![level_4](sprites/levels/level_4.svg) |
| [`level_5.tmx`](https://github.com/richelbilderbeek/super_ardean_brothers/blob/main/assets/levels/level_5.tmx) | ![level_5](sprites/levels/level_5.svg) |
| [`level_6.tmx`](https://github.com/richelbilderbeek/super_ardean_brothers/blob/main/assets/levels/level_6.tmx) | ![level_6](sprites/levels/level_6.svg) |
| [`level_7.tmx`](https://github.com/richelbilderbeek/super_ardean_brothers/blob/main/assets/levels/level_7.tmx) | ![level_7](sprites/levels/level_7.svg) |
| [`level_8.tmx`](https://github.com/richelbilderbeek/super_ardean_brothers/blob/main/assets/levels/level_8.tmx) | ![level_8](sprites/levels/level_8.svg) |
| [`level_9.tmx`](https://github.com/richelbilderbeek/super_ardean_brothers/blob/main/assets/levels/level_9.tmx) | ![level_9](sprites/levels/level_9.svg) |
| [`level_10.tmx`](https://github.com/richelbilderbeek/super_ardean_brothers/blob/main/assets/levels/level_10.tmx) | ![level_10](sprites/levels/level_10.svg) |
| [`level_11.tmx`](https://github.com/richelbilderbeek/super_ardean_brothers/blob/main/assets/levels/level_11.tmx) | ![level_11](sprites/levels/level_11.svg) |
| [`level_12.tmx`](https://github.com/richelbilderbeek/super_ardean_brothers/blob/main/assets/levels/level_12.tmx) | ![level_12](sprites/levels/level_12.svg) |
| [`level_13.tmx`](https://github.com/richelbilderbeek/super_ardean_brothers/blob/main/assets/levels/level_13.tmx) | ![level_13](sprites/levels/level_13.svg) |
| [`level_14.tmx`](https://github.com/richelbilderbeek/super_ardean_brothers/blob/main/assets/levels/level_14.tmx) | ![level_14](sprites/levels/level_14.svg) |
| [`level_15.tmx`](https://github.com/richelbilderbeek/super_ardean_brothers/blob/main/assets/levels/level_15.tmx) | ![level_15](sprites/levels/level_15.svg) |
| [`level_16.tmx`](https://github.com/richelbilderbeek/super_ardean_brothers/blob/main/assets/levels/level_16.tmx) | ![level_16](sprites/levels/level_16.svg) |

Every level ends with a row of 10 finish blocks, that the player can reach.

In Tiled, the levels use the tileset for level design, `tileset_design.svg`.
Its tiles show what they will be in the game: blocks and pipes are filled in,
and the kinds of question blocks have a letter: '?' for a question block,
'P' for a power-up block, 'S' for a star block and '+1' for an extra life block.
The game itself only shows the outlines of the tiles, from `tileset.svg`.

The tileset for level design:

![The tileset for level design](sprites/tileset_design.svg){ width="100%" }

The menu screens have levels too: `menu.tmx`, `about.tmx` and `controls.tmx`,
made by the script `scripts/create_menu_levels.py`.
These are 20 by 18 tiles, to fit the screens, so these should probably not be resized.
The player start tile is where the invisible, flying character is.

| Filename | Level |
|---|---|
| [`menu.tmx`](https://github.com/richelbilderbeek/super_ardean_brothers/blob/main/assets/levels/menu.tmx) | ![menu](sprites/levels/menu.svg) |
| [`about.tmx`](https://github.com/richelbilderbeek/super_ardean_brothers/blob/main/assets/levels/about.tmx) | ![about](sprites/levels/about.svg) |
| [`controls.tmx`](https://github.com/richelbilderbeek/super_ardean_brothers/blob/main/assets/levels/controls.tmx) | ![controls](sprites/levels/controls.svg) |

## How to edit a level

1. Install [Tiled](https://www.mapeditor.org/)
2. In Tiled, open a level, for example `assets/levels/level_1.tmx`
3. Pick a tile from the tileset and draw it on the map
4. Save the level
5. Run the game to play the changed level

## Rules for levels

- A level has one tile layer
- A level uses the tileset `tileset_design.svg`, in the same folder as the level
- Each tile is 16 by 16 pixels
- The **player start** tile (a person) is where the player starts
- The **walk_enemy** tile is where an enemy starts.
  The tiles of the other enemies, such as **shell_enemy** and **fire_bar_enemy**,
  are where those enemies start. The **bullet_enemy** tile is a launcher of bullets
- Standing on a **finish** tile (white) clears the level
- A **question** block turns into a hard block when bumped from below
- A **power-up block** looks like a question block, and gives a Magic Mushroom
  (to a small player) or a fire flower (to a big player)
- A **star block** looks like a question block, and gives a star
- A **pipe with an enemy** looks like a pipe with a hole in its top
- An **extra life block** looks like a question block, and gives an extra life
