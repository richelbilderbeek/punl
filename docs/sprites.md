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
| ![player_1.svg](sprites/player_1.svg){ width="64" } | [player_1.svg](sprites/player_1.svg) | Player 1, Yendred: a person, of which the outline looks like the track of a tank, in two alternating reds. The track turns when the player moves. The tile `player_start.svg` marks where the player starts |
| ![player_1_solid.svg](sprites/player_1_solid.svg){ width="64" } | [player_1_solid.svg](sprites/player_1_solid.svg) | Player 1, Yendred, filled in, with the same moving outline: how Yendred looks after taking a fire flower |
| ![player_2.svg](sprites/player_2.svg){ width="64" } | [player_2.svg](sprites/player_2.svg) | Player 2, Drabk: like Yendred, but in two alternating greens |
| ![player_2_solid.svg](sprites/player_2_solid.svg){ width="64" } | [player_2_solid.svg](sprites/player_2_solid.svg) | Player 2, Drabk, filled in, with the same moving outline: how Drabk will look after taking a fire flower |
| ![cross.svg](sprites/cross.svg){ width="64" } | [cross.svg](sprites/cross.svg) | The cross: an item that comes out of a power-up block bumped by a small player. Its outline looks like the track of a tank, in two alternating reds, which turns when it moves. Touch it to become twice as tall |
| ![shell_enemy.svg](sprites/shell_enemy.svg){ width="64" } | [shell_enemy.svg](sprites/shell_enemy.svg) | An enemy that walks, with a shell on its back. Jump on it and it hides in its shell. Touch or jump on the shell to kick it: it slides away, killing the enemies it touches |
| ![beetle_enemy.svg](sprites/beetle_enemy.svg){ width="64" } | [beetle_enemy.svg](sprites/beetle_enemy.svg) | An enemy that walks, low and with a hard shell. It behaves as a shell_enemy |
| ![flying_shell_enemy.svg](sprites/flying_shell_enemy.svg){ width="64" } | [flying_shell_enemy.svg](sprites/flying_shell_enemy.svg) | An enemy with a shell on its back and wings, that hops. Jump on it and it becomes a shell_enemy |
| ![plant_enemy.svg](sprites/plant_enemy.svg){ width="64" } | [plant_enemy.svg](sprites/plant_enemy.svg) | An enemy plant, that comes out of pipes with an enemy. You cannot jump on it |
| ![hammer_enemy.svg](sprites/hammer_enemy.svg){ width="64" } | [hammer_enemy.svg](sprites/hammer_enemy.svg) | An enemy that moves back and forth, jumps now and then, and throws hammers at the player. It can be jumped on |
| ![cloud_enemy.svg](sprites/cloud_enemy.svg){ width="64" } | [cloud_enemy.svg](sprites/cloud_enemy.svg) | An enemy riding a cloud, that follows the player high in the air and throws spike_enemies. It can be jumped on |
| ![spike_enemy.svg](sprites/spike_enemy.svg){ width="64" } | [spike_enemy.svg](sprites/spike_enemy.svg) | An enemy that walks, with spikes on its back: you cannot jump on it |
| ![fish_enemy.svg](sprites/fish_enemy.svg){ width="64" } | [fish_enemy.svg](sprites/fish_enemy.svg) | An enemy fish, that leaps out from below in an arc, again and again. It can be jumped on |
| ![squid_enemy.svg](sprites/squid_enemy.svg){ width="64" } | [squid_enemy.svg](sprites/squid_enemy.svg) | An enemy squid, that sinks slowly, then darts up towards the player. It cannot be jumped on |
| ![bullet_enemy.svg](sprites/bullet_enemy.svg){ width="64" } | [bullet_enemy.svg](sprites/bullet_enemy.svg) | An enemy bullet, that a launcher shoots at the player every few seconds. It flies straight, and can be jumped on |
| ![lava_ball_enemy.svg](sprites/lava_ball_enemy.svg){ width="64" } | [lava_ball_enemy.svg](sprites/lava_ball_enemy.svg) | An enemy ball of lava, that jumps out of a pit and falls back. It cannot be jumped on or killed |
| ![fire_bar_enemy.svg](sprites/fire_bar_enemy.svg){ width="64" } | [fire_bar_enemy.svg](sprites/fire_bar_enemy.svg) | An enemy bar of fire balls, that turns around its middle block. It cannot be jumped on or killed |
| ![boss_enemy.svg](sprites/boss_enemy.svg){ width="64" } | [boss_enemy.svg](sprites/boss_enemy.svg) | The boss: the biggest enemy, at the end of every castle. It walks back and forth, jumps and breathes fire. It cannot be jumped on or killed: get past it, and it falls into the pit below its bridge |
| ![extra_life.svg](sprites/extra_life.svg){ width="64" } | [extra_life.svg](sprites/extra_life.svg) | The extra life: an item that comes out of an extra life block. A blocky heart in greens, that moves like a cross. Touch it to get one more life |
| ![fire_flower.svg](sprites/fire_flower.svg){ width="64" } | [fire_flower.svg](sprites/fire_flower.svg) | The fire flower: an item that comes out of a power-up block bumped by a big player. A flower made of yellow horizontal and red vertical lines, that stays put. A big player that touches it is drawn solid |
| ![star.svg](sprites/star.svg){ width="64" } | [star.svg](sprites/star.svg) | The star: an item that comes out of a star block. Touch it to be invincible for 10 seconds. It is a 4-point X shaped star that moves to the right, jumping, made of white horizontal and light red vertical lines |
| ![walk_enemy.svg](sprites/walk_enemy.svg){ width="64" } | [walk_enemy.svg](sprites/walk_enemy.svg) | The walk_enemy: an enemy that walks, made of horizontal and vertical lines, in purple. Its vertical lines are darker. Jump on it to remove it. In the tileset, the same image marks where a walk_enemy starts |
| ![ground.svg](sprites/tiles/ground.svg){ width="64" } | [ground.svg](sprites/tiles/ground.svg) | A tile in `tileset.svg`. Ground, to walk on |
| ![brick.svg](sprites/tiles/brick.svg){ width="64" } | [brick.svg](sprites/tiles/brick.svg) | A tile in `tileset.svg`. A brick block, which is solid. Bumped from below, it disappears |
| ![question.svg](sprites/tiles/question.svg){ width="64" } | [question.svg](sprites/tiles/question.svg) | A tile in `tileset.svg`. A question block, which is solid. Bumped from below, it turns into a hard block |
| ![hard_block.svg](sprites/tiles/hard_block.svg){ width="64" } | [hard_block.svg](sprites/tiles/hard_block.svg) | A tile in `tileset.svg`. A hard block, which is solid |
| ![pipe_top_left.svg](sprites/tiles/pipe_top_left.svg){ width="64" } | [pipe_top_left.svg](sprites/tiles/pipe_top_left.svg) | A tile in `tileset.svg`. The top left part of a pipe, which is solid |
| ![pipe_top_right.svg](sprites/tiles/pipe_top_right.svg){ width="64" } | [pipe_top_right.svg](sprites/tiles/pipe_top_right.svg) | A tile in `tileset.svg`. The top right part of a pipe, which is solid |
| ![pipe_left.svg](sprites/tiles/pipe_left.svg){ width="64" } | [pipe_left.svg](sprites/tiles/pipe_left.svg) | A tile in `tileset.svg`. The left part of a pipe, below its top, which is solid |
| ![pipe_right.svg](sprites/tiles/pipe_right.svg){ width="64" } | [pipe_right.svg](sprites/tiles/pipe_right.svg) | A tile in `tileset.svg`. The right part of a pipe, below its top, which is solid |
| ![enemy_pipe_top_left.svg](sprites/tiles/enemy_pipe_top_left.svg){ width="64" } | [enemy_pipe_top_left.svg](sprites/tiles/enemy_pipe_top_left.svg) | A tile in `tileset.svg`. The top left of a pipe with an enemy: like an empty pipe, with a hole in the middle of its top, where a plant_enemy can come out |
| ![enemy_pipe_top_right.svg](sprites/tiles/enemy_pipe_top_right.svg){ width="64" } | [enemy_pipe_top_right.svg](sprites/tiles/enemy_pipe_top_right.svg) | A tile in `tileset.svg`. The top right of a pipe with an enemy |
| ![enemy_pipe_left.svg](sprites/tiles/enemy_pipe_left.svg){ width="64" } | [enemy_pipe_left.svg](sprites/tiles/enemy_pipe_left.svg) | A tile in `tileset.svg`. The lower left of a pipe with an enemy |
| ![enemy_pipe_right.svg](sprites/tiles/enemy_pipe_right.svg){ width="64" } | [enemy_pipe_right.svg](sprites/tiles/enemy_pipe_right.svg) | A tile in `tileset.svg`. The lower right of a pipe with an enemy |
| ![shell_enemy_shell.svg](sprites/shell_enemy_shell.svg){ width="64" } | [shell_enemy_shell.svg](sprites/shell_enemy_shell.svg) | The shell of a shell_enemy that hides in it |
| ![beetle_enemy_shell.svg](sprites/beetle_enemy_shell.svg){ width="64" } | [beetle_enemy_shell.svg](sprites/beetle_enemy_shell.svg) | The shell of a beetle_enemy that hides in it |
| ![shell_enemy.svg](sprites/tiles/shell_enemy.svg){ width="64" } | [shell_enemy.svg](sprites/tiles/shell_enemy.svg) | A tile in `tileset.svg`, that marks where a shell_enemy starts |
| ![beetle_enemy.svg](sprites/tiles/beetle_enemy.svg){ width="64" } | [beetle_enemy.svg](sprites/tiles/beetle_enemy.svg) | A tile in `tileset.svg`, that marks where a beetle_enemy starts |
| ![flying_shell_enemy.svg](sprites/tiles/flying_shell_enemy.svg){ width="64" } | [flying_shell_enemy.svg](sprites/tiles/flying_shell_enemy.svg) | A tile in `tileset.svg`, that marks where a flying_shell_enemy starts |
| ![spike_enemy.svg](sprites/tiles/spike_enemy.svg){ width="64" } | [spike_enemy.svg](sprites/tiles/spike_enemy.svg) | A tile in `tileset.svg`, that marks where a spike_enemy starts |
| ![fish_enemy.svg](sprites/tiles/fish_enemy.svg){ width="64" } | [fish_enemy.svg](sprites/tiles/fish_enemy.svg) | A tile in `tileset.svg`, that marks where a fish_enemy starts |
| ![squid_enemy.svg](sprites/tiles/squid_enemy.svg){ width="64" } | [squid_enemy.svg](sprites/tiles/squid_enemy.svg) | A tile in `tileset.svg`, that marks where a squid_enemy starts |
| ![bullet_enemy.svg](sprites/tiles/bullet_enemy.svg){ width="64" } | [bullet_enemy.svg](sprites/tiles/bullet_enemy.svg) | A tile in `tileset.svg`, that marks where a bullet_enemy starts (a launcher of bullets) |
| ![lava_ball_enemy.svg](sprites/tiles/lava_ball_enemy.svg){ width="64" } | [lava_ball_enemy.svg](sprites/tiles/lava_ball_enemy.svg) | A tile in `tileset.svg`, that marks where a lava_ball_enemy starts |
| ![fire_bar_enemy.svg](sprites/tiles/fire_bar_enemy.svg){ width="64" } | [fire_bar_enemy.svg](sprites/tiles/fire_bar_enemy.svg) | A tile in `tileset.svg`, that marks where a fire_bar_enemy starts |
| ![hammer.svg](sprites/hammer.svg){ width="64" } | [hammer.svg](sprites/hammer.svg) | A hammer, thrown by a hammer_enemy. It hurts the player |
| ![boss_fire.svg](sprites/boss_fire.svg){ width="64" } | [boss_fire.svg](sprites/boss_fire.svg) | Fire, breathed by the boss_enemy. It hurts the player |
| ![hammer_enemy.svg](sprites/tiles/hammer_enemy.svg){ width="64" } | [hammer_enemy.svg](sprites/tiles/hammer_enemy.svg) | A tile in `tileset.svg`, that marks where a hammer_enemy starts |
| ![cloud_enemy.svg](sprites/tiles/cloud_enemy.svg){ width="64" } | [cloud_enemy.svg](sprites/tiles/cloud_enemy.svg) | A tile in `tileset.svg`, that marks where a cloud_enemy starts |
| ![boss_enemy.svg](sprites/tiles/boss_enemy.svg){ width="64" } | [boss_enemy.svg](sprites/tiles/boss_enemy.svg) | A tile in `tileset.svg`, that marks where a boss_enemy starts |
| ![finish.svg](sprites/tiles/finish.svg){ width="64" } | [finish.svg](sprites/tiles/finish.svg) | A tile in `tileset.svg`. A white finish block: standing on it clears the level |
| ![power_up_block.svg](sprites/tiles/power_up_block.svg){ width="64" } | [power_up_block.svg](sprites/tiles/power_up_block.svg) | A tile in `tileset.svg`. A power-up block: looks like a question block, and gives a cross or a fire flower |
| ![extra_life_block.svg](sprites/tiles/extra_life_block.svg){ width="64" } | [extra_life_block.svg](sprites/tiles/extra_life_block.svg) | A tile in `tileset.svg`. An extra life block: looks like a question block, and gives an extra life |
| ![star_block.svg](sprites/tiles/star_block.svg){ width="64" } | [star_block.svg](sprites/tiles/star_block.svg) | A tile in `tileset.svg`. A star block: looks like a question block, and gives a star |
| ![player_start.svg](sprites/tiles/player_start.svg){ width="64" } | [player_start.svg](sprites/tiles/player_start.svg) | A tile in `tileset.svg`. Where the player starts. Only used in level files, not shown in the game |

</div>
