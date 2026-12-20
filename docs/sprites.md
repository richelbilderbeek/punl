# Sprites

These are all sprites of the game.
Each sprite is an SVG file of 16 by 16 pixels, that is mostly an outline.
Each tile has its own color.

The sprites are created by the script `scripts/create_placeholder_images.py`.
The tiles are all in one file, `assets/levels/tileset.svg`,
which is used by the levels, see [editing levels](editing_levels.md).
For this page, each tile is put in a file of its own.

<div class="sprite-table" markdown>

| Sprite | Filename | Description |
|:-:|---|---|
| ![player.svg](sprites/player.svg){ width="64" } | [player.svg](sprites/player.svg) | The player: a person, in red. The tile `player_start.svg` marks where the player starts |
| ![walk_enemy.svg](sprites/walk_enemy.svg){ width="64" } | [walk_enemy.svg](sprites/walk_enemy.svg) | The walk_enemy: an enemy that walks, in orange. Jump on it to remove it. In the tileset, the same image marks where a walk_enemy starts |
| ![ground.svg](sprites/tiles/ground.svg){ width="64" } | [ground.svg](sprites/tiles/ground.svg) | A tile in `tileset.svg`. Ground, to walk on |
| ![brick.svg](sprites/tiles/brick.svg){ width="64" } | [brick.svg](sprites/tiles/brick.svg) | A tile in `tileset.svg`. A brick block, which is solid |
| ![question.svg](sprites/tiles/question.svg){ width="64" } | [question.svg](sprites/tiles/question.svg) | A tile in `tileset.svg`. A question block: bump it from below to get a coin. Then it becomes a hard block |
| ![hard_block.svg](sprites/tiles/hard_block.svg){ width="64" } | [hard_block.svg](sprites/tiles/hard_block.svg) | A tile in `tileset.svg`. A hard block, which is solid |
| ![pipe_top_left.svg](sprites/tiles/pipe_top_left.svg){ width="64" } | [pipe_top_left.svg](sprites/tiles/pipe_top_left.svg) | A tile in `tileset.svg`. The top left part of a pipe, which is solid |
| ![pipe_top_right.svg](sprites/tiles/pipe_top_right.svg){ width="64" } | [pipe_top_right.svg](sprites/tiles/pipe_top_right.svg) | A tile in `tileset.svg`. The top right part of a pipe, which is solid |
| ![pipe_left.svg](sprites/tiles/pipe_left.svg){ width="64" } | [pipe_left.svg](sprites/tiles/pipe_left.svg) | A tile in `tileset.svg`. The left part of a pipe, below its top, which is solid |
| ![pipe_right.svg](sprites/tiles/pipe_right.svg){ width="64" } | [pipe_right.svg](sprites/tiles/pipe_right.svg) | A tile in `tileset.svg`. The right part of a pipe, below its top, which is solid |
| ![flag_pole.svg](sprites/tiles/flag_pole.svg){ width="64" } | [flag_pole.svg](sprites/tiles/flag_pole.svg) | A tile in `tileset.svg`. The flag pole: touch it to complete the level |
| ![flag_top.svg](sprites/tiles/flag_top.svg){ width="64" } | [flag_top.svg](sprites/tiles/flag_top.svg) | A tile in `tileset.svg`. The top of the flag pole: touch it to complete the level |
| ![castle.svg](sprites/tiles/castle.svg){ width="64" } | [castle.svg](sprites/tiles/castle.svg) | A tile in `tileset.svg`. Part of the castle at the end of the level, for decoration |
| ![player_start.svg](sprites/tiles/player_start.svg){ width="64" } | [player_start.svg](sprites/tiles/player_start.svg) | A tile in `tileset.svg`. Where the player starts. Only used in level files, not shown in the game |

</div>
