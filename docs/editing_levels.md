# Editing levels

The game has no level editor.
To edit a level, use the [Tiled map editor](https://www.mapeditor.org/).

## Levels

The game has 10 levels, stored in the folder `assets/levels`:

| File                   | Level                                     |
|------------------------|-------------------------------------------|
| `level_1.tmx`          | Level 1, similar to level 1-1 of a famous platform game   |
| `level_2.tmx` to `level_10.tmx` | Empty levels, that cannot yet be reached |

## How to edit a level

1. Install [Tiled](https://www.mapeditor.org/)
2. In Tiled, open a level, for example `assets/levels/level_1.tmx`
3. Pick a tile from the tileset and draw it on the map
4. Save the level
5. Run the game to play the changed level

## Rules for levels

- A level has one tile layer
- A level uses the tileset `tileset.svg`, in the same folder as the level
- Each tile is 16 by 16 pixels
- The **player start** tile (a person) is where the player starts
- The **walk_enemy** tile is where an enemy starts
- Standing on a **finish** tile (white) clears the level
- A **question** block turns into a hard block when bumped from below
- A **power-up block** looks like a question block, and gives a cross
  (to a small player) or a fire flower (to a big player)
- A **star block** looks like a question block, and gives a star
