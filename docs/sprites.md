# Sprites

These are all sprites of the game.
Each sprite is an SVG file of 16 by 16 pixels, that is mostly an outline.
Each tile has its own color.

The sprites are created by the script `scripts/create_placeholder_images.py`.
The tiles are all in one file, `tileset.svg`,
which is used by the levels, see [editing levels](editing_levels.md).

<div class="sprite-table" markdown>

| Sprite | Filename | Description |
|:-:|---|---|
| ![player.svg](sprites/player.svg){ width="64" } | [player.svg](https://github.com/richelbilderbeek/super_nsana_brothers/blob/main/assets/sprites/player.svg) | The player: a person, in red |
| ![walk_enemy.svg](sprites/walk_enemy.svg){ width="64" } | [walk_enemy.svg](https://github.com/richelbilderbeek/super_nsana_brothers/blob/main/assets/sprites/walk_enemy.svg) | The walk_enemy: an enemy that walks, in orange. Jump on it to remove it |
| ![tileset.svg, tile 1](sprites/tiles/ground.svg){ width="64" } | [tileset.svg, tile 1](https://github.com/richelbilderbeek/super_nsana_brothers/blob/main/assets/levels/tileset.svg) | Tile 'ground': Ground, to walk on |
| ![tileset.svg, tile 2](sprites/tiles/brick.svg){ width="64" } | [tileset.svg, tile 2](https://github.com/richelbilderbeek/super_nsana_brothers/blob/main/assets/levels/tileset.svg) | Tile 'brick': A brick block, which is solid |
| ![tileset.svg, tile 3](sprites/tiles/question.svg){ width="64" } | [tileset.svg, tile 3](https://github.com/richelbilderbeek/super_nsana_brothers/blob/main/assets/levels/tileset.svg) | Tile 'question': A question block: bump it from below to get a coin. Then it becomes a hard block |
| ![tileset.svg, tile 4](sprites/tiles/hard_block.svg){ width="64" } | [tileset.svg, tile 4](https://github.com/richelbilderbeek/super_nsana_brothers/blob/main/assets/levels/tileset.svg) | Tile 'hard_block': A hard block, which is solid |
| ![tileset.svg, tile 5](sprites/tiles/pipe_top_left.svg){ width="64" } | [tileset.svg, tile 5](https://github.com/richelbilderbeek/super_nsana_brothers/blob/main/assets/levels/tileset.svg) | Tile 'pipe_top_left': The top left part of a pipe, which is solid |
| ![tileset.svg, tile 6](sprites/tiles/pipe_top_right.svg){ width="64" } | [tileset.svg, tile 6](https://github.com/richelbilderbeek/super_nsana_brothers/blob/main/assets/levels/tileset.svg) | Tile 'pipe_top_right': The top right part of a pipe, which is solid |
| ![tileset.svg, tile 7](sprites/tiles/pipe_left.svg){ width="64" } | [tileset.svg, tile 7](https://github.com/richelbilderbeek/super_nsana_brothers/blob/main/assets/levels/tileset.svg) | Tile 'pipe_left': The left part of a pipe, below its top, which is solid |
| ![tileset.svg, tile 8](sprites/tiles/pipe_right.svg){ width="64" } | [tileset.svg, tile 8](https://github.com/richelbilderbeek/super_nsana_brothers/blob/main/assets/levels/tileset.svg) | Tile 'pipe_right': The right part of a pipe, below its top, which is solid |
| ![tileset.svg, tile 9](sprites/tiles/flag_pole.svg){ width="64" } | [tileset.svg, tile 9](https://github.com/richelbilderbeek/super_nsana_brothers/blob/main/assets/levels/tileset.svg) | Tile 'flag_pole': The flag pole: touch it to complete the level |
| ![tileset.svg, tile 10](sprites/tiles/flag_top.svg){ width="64" } | [tileset.svg, tile 10](https://github.com/richelbilderbeek/super_nsana_brothers/blob/main/assets/levels/tileset.svg) | Tile 'flag_top': The top of the flag pole: touch it to complete the level |
| ![tileset.svg, tile 11](sprites/tiles/castle.svg){ width="64" } | [tileset.svg, tile 11](https://github.com/richelbilderbeek/super_nsana_brothers/blob/main/assets/levels/tileset.svg) | Tile 'castle': Part of the castle at the end of the level, for decoration |
| ![tileset.svg, tile 12](sprites/tiles/player_start.svg){ width="64" } | [tileset.svg, tile 12](https://github.com/richelbilderbeek/super_nsana_brothers/blob/main/assets/levels/tileset.svg) | Tile 'player_start': Where the player starts. Only used in level files, not shown in the game |
| ![tileset.svg, tile 13](sprites/tiles/walk_enemy.svg){ width="64" } | [tileset.svg, tile 13](https://github.com/richelbilderbeek/super_nsana_brothers/blob/main/assets/levels/tileset.svg) | Tile 'walk_enemy': Where a walk_enemy starts. Only used in level files: in the game, it becomes a walk_enemy |

</div>
