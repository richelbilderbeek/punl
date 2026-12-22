# Requirements

These are the requirements of Super Ardean Brothers.
A checked box means the requirement is done.
This file is used to communicate about the game:
add, change or remove requirements here.
Requirements that are no longer needed are removed.

## 1. Requirements

The requirements of these requirements.

- [x] R1.1: All requirements are kept in `docs/requirements.md`,
  with a checkbox in front of each requirement
- [x] R1.2: Each requirement has a number, `Ra.b`, where `a` is its section and `b` its place
  in the section (and `Ra.b.c` for a part of a requirement).
  Each requirement that is done is tested by one minimal test,
  of which the documentation says which requirement it tests, such as `/// Tests R1.2: ...`
- [x] R1.3: The section headings are numbered successively, starting at 1, such as '1. Requirements'.
  The requirements of a section start with the number of their section, such as `R1.`,
  and are numbered successively, as are their parts

## 2. General

- [x] R2.1: The game is called 'Super Ardean Brothers'
- [x] R2.2: The code is at <https://github.com/richelbilderbeek/super_ardean_brothers>
- [x] R2.3: Written in Rust, using the Bevy game engine
- [x] R2.4: Developed using test-driven development: write a minimal test first,
  commit, confirm that the code is broken, fix the code,
  confirm that the code works again, then commit and push
- [x] R2.5: It is a game inspired by the Nintendo game 'Super Mario Brothers'
  and the book 'The Planiverse' by A.K. Dewdney
- [x] R2.6: The game and website properly attribute the game and the book as its source of inspiration
- [x] R2.7: There are two players: Yendred (player 1, in reds) and Drabk (player 2, in greens)
- [x] R2.8: The game makes clear somewhere what the story is:
  the player travels over the land of Arde, eastwards,
  from Vanizla to Kollosh, on the continent of Ajam Kollosh.
  The levels scroll from left to right: from west to east
- [x] R2.9: There is no score: it is not relevant to this game
- [x] R2.10: There are no coins: they are not relevant to this game
- [x] R2.11: The game can be played online, on the website.
  A script converts the game to WebAssembly, which Bevy supports.
  The home page of the website has the link 'Play online', right after the description of the game,
  that opens the game on a page of its own, in a new tab. There is no 'Play online' page
- [x] R2.12: The game finds its levels wherever it is started from, as it finds its images
- [x] R2.13: The game builds cleanly: building the game and its tests gives no warnings.
  The CI script that checks the build fails on a warning
- [x] R2.14: The game runs without warnings
- [x] R2.15: The code follows the style of the Clippy linter, in the pedantic setting.
  A CI script checks this

## 3. Controls

- [x] R3.1: By default, the arrow keys move, Space jumps and Left Shift runs:
  Left Shift is the most standard key for running in platform games played with a keyboard
- [x] R3.2: Running is 1.5 times as fast as walking
- [x] R3.3: F1 is the debug key: pressing it enters debug mode, pressing it again
  goes back to normal mode. In debug mode, 'Debug mode' is shown at the
  top-left of the screen
- [x] R3.4: In debug mode, the 2D view is shown, at the zoom of
  a famous platform game: the screen is around 20 blocks wide.
  When debug mode is turned off, the zoom is set back,
  so that the player is half the screen tall.
  This is so wherever debug mode is turned on: in the menu, in the game or elsewhere
- [x] R3.5: F2 zooms in and F3 zooms out
- [x] R3.6: F4 skips to the next level directly, without delay: without the 'Start level' screen
- [x] R3.7: Escape goes back to the main menu
- [x] R3.8: Keys are shown as images of keys, not as words: an arrow key as a key with an arrow on it.
  This is so in the game (such as on the 'Controls' screen and in the hints of the main menu)
  and on the website
- [x] R3.9: In debug mode, F5 gives the player an extra life

## 4. Ardean View

![The Ardean View](screenshots/2026-12-21_screens/ardean_view.png){ width="384" }

- [x] R4.1: The twist of the game is the Ardean View, which shows the 1D view that a 2D character has of the world
- [x] R4.2: Outside of debug mode, the Ardean View is the only view.
  Only in debug mode is the 2D view shown
- [x] R4.3: The Ardean View is a circle around the character, as big as fits on the screen,
  drawn over the 2D view
- [x] R4.4: At each angle, the circle shows the color of the outline of the first block
  that the character sees in that direction. The character cannot look behind anything
- [x] R4.5: The Ardean View shows the lighter color when it sees a horizontal outline,
  and the darker color when it sees a vertical outline
- [x] R4.6: The Ardean View sees the outlines of enemies as they are drawn, at any angle.
  A slanted line has a color between the lighter and the darker color:
  the steeper the line, the darker
- [x] R4.7: The Ardean View sees enemies and power-ups too, with the same rules as tiles.
  Enemies and power-ups are not shown as images outside of debug mode
- [x] R4.8: The Ardean View updates when the character moves
- [x] R4.9: Whatever the zoom, the character sees 10 blocks far in all directions in the Ardean View
- [x] R4.10: The circle is 20 pixels thick. In the Ardean View, it is visible whether
  the player is small or big: the view of a big player is twice as thick
- [x] R4.11: The Ardean View is inspired by the book 'The Planiverse' by A.K. Dewdney

## 5. Sprites

- [x] R5.1: The images are SVG files, with placeholder outlines of the characters
- [x] R5.2: Every sprite and tile is only an outline, without lines inside it
- [x] R5.3: Vertical lines are always darker than horizontal lines, in every sprite and tile,
  as vertical lines are more dangerous: these indicate cliffs.
  The steeper a line, the darker
- [x] R5.4: The players and the power-ups (the Magic Mushroom, the fire flower, the star and the extra life)
  are original outlines of lines at any angle and curves, darker when steeper, as enemies are.
  The Ardean View sees the outlines of power-ups as they are drawn
- [x] R5.5: There are no flag and castle sprites: they are not used in this game

## 6. The player

![player_1](sprites/player_1.svg){ width="48" } ![player_1_solid](sprites/player_1_solid.svg){ width="48" } ![player_2](sprites/player_2.svg){ width="48" } ![player_2_solid](sprites/player_2_solid.svg){ width="48" }

- [x] R6.1: The game is zoomed in so that the player fills half of the screen's height
- [x] R6.2: The player is always in the center of the screen, and can move left and right
- [x] R6.3: Left of the level there is nothing, so the player falls down when moving there
- [x] R6.4: The outline of the player looks like the continuous track of a tank,
  with long parts of alternating colors. When the player moves to the right,
  the track rotates clockwise; to the left, counter-clockwise,
  so that the player seems to drive itself. When the player moves 10 pixels to the right,
  its outline moves 10 pixels clockwise
- [x] R6.5: A player starts with 3 lives
- [x] R6.6: When the player touches a Magic Mushroom, the player grows: twice as tall, and equally wide,
  with a 1 second sound effect. A player can only grow once
- [x] R6.7: When a big player touches a fire flower, the player is drawn solid (filled in),
  keeping its moving outline. Both players have a solid sprite:
  `player_1_solid.svg` and `player_2_solid.svg`. In this state:
    - [x] R6.7.1: the player can shoot fire balls, `fire_ball.svg`, by pressing the Run key.
      A fire ball moves forward, bouncing over the ground, and kills the first enemy it hits.
      A fire ball disappears when it hits a wall or an enemy, or falls into a pit.
      There are at most 2 fire balls at the same time
    - [x] R6.7.2: when the player gets hit, the player becomes big
      (the state after touching a Magic Mushroom)
    - [x] R6.7.3: when the player touches another fire flower, the fire flower disappears,
      and nothing else happens
- [x] R6.8: When a small player takes a fire flower, the player becomes big only
  (i.e. cannot throw fire balls)
- [x] R6.9: When a big player is hit, the player becomes small again
  and is invincible for 5 seconds, with a 1 second sound effect.
  The player sprite flickers while invincible
- [x] R6.10: When the player touches a star, the star disappears
  and the player becomes invincible for 10 seconds. In those 10 seconds:
    - [x] R6.10.1: music plays to indicate the invincibility
    - [x] R6.10.2: the player sprite flickers bright to indicate the invincibility
    - [x] R6.10.3: whenever the player touches an enemy, the enemy dies,
      with a sound effect to indicate that the invincibility killed it
- [x] R6.11: When the player touches a star while invincible, the star disappears,
  and the invincibility restarts to last 10 seconds again
- [x] R6.12: When the player touches an extra life, the player gets one more life, with a sound

## 7. Blocks

- [x] R7.1: Different tiles have different colors, to distinguish them

### Brick

![brick](sprites/tiles/brick.svg){ width="48" } ![brick](sprites/design_tiles/brick.svg){ width="48" }

- [x] R7.2: When a brick is bumped from below, it disappears, with a sound effect

### Question blocks

![question](sprites/tiles/question.svg){ width="48" } ![question](sprites/design_tiles/question.svg){ width="48" } ![power_up_block](sprites/tiles/power_up_block.svg){ width="48" } ![power_up_block](sprites/design_tiles/power_up_block.svg){ width="48" } ![star_block](sprites/tiles/star_block.svg){ width="48" } ![star_block](sprites/design_tiles/star_block.svg){ width="48" } ![extra_life_block](sprites/tiles/extra_life_block.svg){ width="48" } ![extra_life_block](sprites/design_tiles/extra_life_block.svg){ width="48" }

- [x] R7.3: A question block, when bumped from below, does one of four things.
  Level 1 has blocks that do each of these:
    - [x] R7.3.1: turn into a regular solid block
    - [x] R7.3.2: if the player is small: create a Magic Mushroom. If the player is big: create a fire flower
    - [x] R7.3.3: create a star
    - [x] R7.3.4: create an extra life
    - [x] R7.3.5: the item that a question block creates appears under the block,
      so that the player can reach it
    - [x] R7.3.6: there is a second kind of each question block: the player triggers it
      by standing on it and pressing Down, and its item appears above it.
      Except for that, it behaves the same. Its tiles are `question_up`, `power_up_block_up`,
      `star_block_up` and `extra_life_block_up`
    - [x] R7.3.7: every level has question blocks of this second kind, in its ground

### Pipes

![pipe_top_left](sprites/tiles/pipe_top_left.svg){ width="48" } ![pipe_top_left](sprites/design_tiles/pipe_top_left.svg){ width="48" } ![pipe_top_right](sprites/tiles/pipe_top_right.svg){ width="48" } ![pipe_top_right](sprites/design_tiles/pipe_top_right.svg){ width="48" } ![pipe_left](sprites/tiles/pipe_left.svg){ width="48" } ![pipe_left](sprites/design_tiles/pipe_left.svg){ width="48" } ![pipe_right](sprites/tiles/pipe_right.svg){ width="48" } ![pipe_right](sprites/design_tiles/pipe_right.svg){ width="48" } ![enemy_pipe_top_left](sprites/tiles/enemy_pipe_top_left.svg){ width="48" } ![enemy_pipe_top_left](sprites/design_tiles/enemy_pipe_top_left.svg){ width="48" } ![enemy_pipe_top_right](sprites/tiles/enemy_pipe_top_right.svg){ width="48" } ![enemy_pipe_top_right](sprites/design_tiles/enemy_pipe_top_right.svg){ width="48" } ![enemy_pipe_left](sprites/tiles/enemy_pipe_left.svg){ width="48" } ![enemy_pipe_left](sprites/design_tiles/enemy_pipe_left.svg){ width="48" } ![enemy_pipe_right](sprites/tiles/enemy_pipe_right.svg){ width="48" } ![enemy_pipe_right](sprites/design_tiles/enemy_pipe_right.svg){ width="48" }

- [x] R7.4: There are two kinds of pipes: empty pipes and pipes with an enemy.
  A pipe with an enemy is made of four tiles, together the same pipe,
  with a hole in the middle of its top, big enough for a plant_enemy without overlap.
  Pipes with an enemy are used in the same places as in a famous platform game:
  not in level 1, and from level 2 on
- [x] R7.5: Below the hole, a pipe with an enemy has a space for the plant_enemy, as deep as the plant:
  two vertical lines down from the sides of the hole, and a horizontal line at the bottom,
  in the colors of the pipe. The space is in the top tiles of the pipe
  and in the tiles just below these. Below the space, the pipe is an empty pipe
- [x] R7.6: The lower vertical part of a pipe is a bit darker than its upper part

### Balloon

![balloon](sprites/balloon.svg){ width="48" }

- [x] R7.7: There is a sprite of a balloon, `balloon.svg`: two blocks high and one block wide,
  with a rope at the bottom. It will be used to hold other blocks in the air
- [x] R7.8: In a level, a balloon is two tiles, `balloon_top` and `balloon_bottom`,
  that show the top and bottom half of the balloon. Players and enemies go through balloons

### Ground

- [x] R7.9: The ground is shown as its outline only, not its insides:
  a ground block shows a line only at its sides where there is no ground next to it.
  For example, a ground block with ground at its left, right and below shows only a line at its top.
  The sides of the level and what is below the level count as ground


## 8. Power-ups

- [x] R8.1: Power-ups that move (the Magic Mushroom, the star and the extra life) never overlap with an enemy:
  when one bumps into an enemy, it bounces back

### Magic Mushroom

![magic_mushroom](sprites/magic_mushroom.svg){ width="48" }

- [x] R8.2: Like the player, the Magic Mushroom is colored in alternating reds, that move as if it is a tank track.
  It moves as the first power-up does in a famous platform game:
  to the right, turning around at walls and falling down
- [x] R8.3: The Magic Mushroom, `magic_mushroom.svg`, is the outline of a mushroom:
  a round cap on a stem, of the same size as a block

### Fire flower

![fire_flower](sprites/fire_flower.svg){ width="48" }
![fire_ball](sprites/fire_ball.svg){ width="24" }

- [x] R8.4: The fire flower, `fire_flower.svg`, is a flower
  with yellow horizontal lines and red vertical lines. It stays put

### Star

![star](sprites/star.svg){ width="48" }

- [x] R8.5: The star is a 4-point X shaped star: its flattest lines are white, its steepest lines light red.
  It moves as in a famous platform game: to the right, jumping,
  and turning around at walls

### Extra life

![extra_life](sprites/extra_life.svg){ width="48" }

- [x] R8.6: The extra life, `extra_life.svg`, is a heart in greens, that moves like a Magic Mushroom

## 9. Enemies

- [x] R9.1: Every enemy, and what enemies throw, is an original outline,
  of lines at any angle and curves, in its own color, darker than blocks.
  It is not a copy of an enemy of a famous platform game
- [x] R9.2: A sound effect is played when the player jumps on an enemy
- [x] R9.3: The outline of an enemy that walks (not one that flies, floats or swims)
  moves like the player's track: clockwise when it goes right,
  counter-clockwise when it goes left
- [x] R9.4: There are 14 enemies, based on the enemies of a famous platform game.
  All are in the levels, in the same kinds of places as in a famous platform game,
  each with a tile to mark where it starts, and behave as in a famous platform game, as below
- [x] R9.5: Sprites never overlap: enemies cannot walk through blocks, enemies nor power-ups.
  When an enemy does, it bounces back. This is especially important for the fish_enemy:
    - [x] R9.5.1: an enemy that bumps into a power-up bounces back
    - [x] R9.5.2: a fish_enemy that bumps into a block bounces back:
      from a wall it goes back the other way, and from the ground it leaps back the way it came
    - [x] R9.5.3: a fish_enemy that bumps into another enemy bounces back
- [x] R9.6: Each level introduces one new type of enemy.
  For example, level 1 introduces the walk_enemy, level 2 introduces the plant_enemy, etc.
  The order is: walk_enemy, plant_enemy, shell_enemy, beetle_enemy, flying_shell_enemy,
  spike_enemy, fish_enemy, squid_enemy, bullet_enemy, lava_ball_enemy, fire_bar_enemy,
  hammer_enemy, cloud_enemy and boss_enemy.
  A level has no enemies of a type that a later level introduces.
  A plant_enemy is in a pipe with an enemy
- [x] R9.7: In each level, at least 1 in 3 enemies is of the newly introduced type
- [x] R9.8: In the levels that cannot introduce a new type of enemy anymore
  (level 15 and higher, as there are only 14 types of enemies), use random amounts of each enemy
  that may be in that level: fire_bar_enemies are only in cities
- [x] R9.9: The number of enemies goes up by 5 per level: level 1 has 20 enemies, level 2 has 25 enemies, etc.
- [x] R9.10: The requirements and the documentation of the code show which enemies are introduced
  at which level, in 'Table 1: which enemies are introduced at which level',
  with the columns 'Level', 'Enemy name' (linking to the sprite) and 'Enemy sprite' (linking to the sprite).
  For levels that introduce no new enemy, 'Enemy name' and 'Enemy sprite' are empty

Table 1: which enemies are introduced at which level

| Level | Enemy name | Enemy sprite |
|-------|------------|--------------|
| 1 | [Walk enemy](sprites/walk_enemy.svg) | [<img src="sprites/walk_enemy.svg" alt="walk_enemy" width="48">](sprites/walk_enemy.svg) |
| 2 | [Plant enemy](sprites/plant_enemy.svg) | [<img src="sprites/plant_enemy.svg" alt="plant_enemy" width="48">](sprites/plant_enemy.svg) |
| 3 | [Shell enemy](sprites/shell_enemy.svg) | [<img src="sprites/shell_enemy.svg" alt="shell_enemy" width="48">](sprites/shell_enemy.svg) |
| 4 | [Beetle enemy](sprites/beetle_enemy.svg) | [<img src="sprites/beetle_enemy.svg" alt="beetle_enemy" width="48">](sprites/beetle_enemy.svg) |
| 5 | [Flying shell enemy](sprites/flying_shell_enemy.svg) | [<img src="sprites/flying_shell_enemy.svg" alt="flying_shell_enemy" width="48">](sprites/flying_shell_enemy.svg) |
| 6 | [Spike enemy](sprites/spike_enemy.svg) | [<img src="sprites/spike_enemy.svg" alt="spike_enemy" width="48">](sprites/spike_enemy.svg) |
| 7 | [Fish enemy](sprites/fish_enemy.svg) | [<img src="sprites/fish_enemy.svg" alt="fish_enemy" width="48">](sprites/fish_enemy.svg) |
| 8 | [Squid enemy](sprites/squid_enemy.svg) | [<img src="sprites/squid_enemy.svg" alt="squid_enemy" width="48">](sprites/squid_enemy.svg) |
| 9 | [Bullet enemy](sprites/bullet_enemy.svg) | [<img src="sprites/bullet_enemy.svg" alt="bullet_enemy" width="48">](sprites/bullet_enemy.svg) |
| 10 | [Lava ball enemy](sprites/lava_ball_enemy.svg) | [<img src="sprites/lava_ball_enemy.svg" alt="lava_ball_enemy" width="48">](sprites/lava_ball_enemy.svg) |
| 11 | [Fire bar enemy](sprites/fire_bar_enemy.svg) | [<img src="sprites/fire_bar_enemy.svg" alt="fire_bar_enemy" width="48">](sprites/fire_bar_enemy.svg) |
| 12 | [Hammer enemy](sprites/hammer_enemy.svg) | [<img src="sprites/hammer_enemy.svg" alt="hammer_enemy" width="48">](sprites/hammer_enemy.svg) |
| 13 | [Cloud enemy](sprites/cloud_enemy.svg) | [<img src="sprites/cloud_enemy.svg" alt="cloud_enemy" width="48">](sprites/cloud_enemy.svg) |
| 14 | [Boss enemy](sprites/boss_enemy.svg) | [<img src="sprites/boss_enemy.svg" alt="boss_enemy" width="48">](sprites/boss_enemy.svg) |
| 15 |  |  |
| 16 |  |  |

### walk_enemy

![walk_enemy](sprites/walk_enemy.svg){ width="48" }

- [x] R9.11: a walk_enemy walks. It can be jumped on

### shell_enemy

![shell_enemy](sprites/shell_enemy.svg){ width="48" } ![shell_enemy_shell](sprites/shell_enemy_shell.svg){ width="48" }

- [x] R9.12: a shell_enemy walks. Jumped on, it hides in its shell.
  Touching or jumping on a shell kicks it: it slides away fast,
  killing the enemies it touches and hurting the player.
  Jumping on a sliding shell stops it.
  Level 1 has a shell_enemy before the last stairs
- [x] R9.13: A kicked shell keeps sliding, also when it is far away from the player, out of the screen.
  It only disappears when it falls out of the level, into a pit

### beetle_enemy

![beetle_enemy](sprites/beetle_enemy.svg){ width="48" } ![beetle_enemy_shell](sprites/beetle_enemy_shell.svg){ width="48" }

- [x] R9.14: a beetle_enemy behaves as a shell_enemy

### flying_shell_enemy

![flying_shell_enemy](sprites/flying_shell_enemy.svg){ width="48" }

- [x] R9.15: a flying_shell_enemy hops. Jumped on, it becomes a shell_enemy

### spike_enemy

![spike_enemy](sprites/spike_enemy.svg){ width="48" }

- [x] R9.16: a spike_enemy walks, and cannot be jumped on

### plant_enemy

![plant_enemy](sprites/plant_enemy.svg){ width="48" }

- [x] R9.17: a plant_enemy is always visible, also when it hides in its pipe
- [x] R9.18: a plant_enemy lives in a pipe with an enemy. It hides in its pipe for 2 seconds,
  rises out of it in 1 second, stays up for 1 second, then goes back.
  It does not come out while the player is next to or on its pipe.
  It cannot be jumped on

### fish_enemy

![fish_enemy](sprites/fish_enemy.svg){ width="48" }

- [x] R9.19: a fish_enemy leaps out from below in an arc, again and again,
  for example from under the bridges. It can be jumped on

### squid_enemy

![squid_enemy](sprites/squid_enemy.svg){ width="48" }

- [x] R9.20: a squid_enemy sinks slowly, then darts up towards the player.
  It cannot be jumped on

### bullet_enemy

![bullet_enemy](sprites/bullet_enemy.svg){ width="48" }

- [x] R9.21: the tile of a bullet_enemy is a launcher, a cannon block, that shoots bullets
  every few seconds. A bullet flies straight, and can be jumped on
    - [x] R9.21.1: a bullet_enemy has bright colors, so that it can be seen on the black background
    - [x] R9.21.2: there are two kinds of cannon blocks: one that points to the left,
      the tile `bullet_enemy`, and one that points to the right, the tile `bullet_enemy_right`.
      A cannon block is a solid block, that looks like a cannon
    - [x] R9.21.3: a bullet_enemy appears at the side of the cannon block that it points to,
      and flies in that direction

### lava_ball_enemy

![lava_ball_enemy](sprites/lava_ball_enemy.svg){ width="48" }

- [x] R9.22: a lava_ball_enemy jumps out of a pit in a city, and falls back.
  It cannot be jumped on or killed
    - [x] R9.22.1: a lava_ball_enemy is always visible: between jumps, it waits
      three blocks under the main ground

### fire_bar_enemy

![fire_bar_enemy](sprites/fire_bar_enemy.svg){ width="48" }

- [x] R9.23: a fire_bar_enemy is a bar of fire balls connected to a flying block
    - [x] R9.23.1: the flying block has a balloon, as other floating blocks do
    - [x] R9.23.2: the fire_bar_enemy swings like a pendulum: from horizontal,
      then vertically down, to horizontal at the other side, and back
    - [x] R9.23.3: the fire_bar_enemy is only present in cities
    - [x] R9.23.4: the fire_bar_enemy cannot be jumped on or killed

### hammer_enemy

![hammer_enemy](sprites/hammer_enemy.svg){ width="48" } ![hammer](sprites/hammer.svg){ width="48" }

- [x] R9.24: a hammer_enemy moves back and forth, jumps now and then,
  and throws hammers at the player. It can be jumped on
    - [x] R9.24.1: the hammers a hammer_enemy throws never overlap with other sprites:
      when a hammer hits a sprite, the hammer breaks

### cloud_enemy

![cloud_enemy](sprites/cloud_enemy.svg){ width="48" }

- [x] R9.25: a cloud_enemy follows the player high in the air,
  and throws spike_enemies, at most 3 at a time. It can be jumped on

### boss_enemy

![boss_enemy](sprites/boss_enemy.svg){ width="48" } ![boss_fire](sprites/boss_fire.svg){ width="48" }

- [x] R9.26: a boss_enemy is on the bridge at the end of every city. It walks back and forth,
  jumps and breathes fire at the player. It cannot be jumped on or killed.
  When the player gets past it, it falls into the pit below its bridge

## 10. Screens

The rules for all screens, then the rules for each screen.

### Menu screens

- [x] R10.1: All menu screens (the main menu, 'About' and 'Controls') show an Ardean View,
  bigger than the items of the menu. The Ardean View works the same as in the game,
  except that the character is invisible and flies.
  Each menu screen has its own level, that matches its size,
  with at least one enemy that moves, so that the Ardean View changes.
  The level of the 'Controls' screen has a pipe with a plant_enemy in the bottom right corner.
  As in the game, the 2D view is only shown in debug mode.
  The menu screens have no enemies outside their level: the Ardean View shows the enemies
  of the level only

### Main menu

![Main menu](screenshots/2026-12-21_screens/main_menu.png){ width="384" }

- [x] R10.2: The main menu has 'Start 1 player game', 'Controls', 'About' and 'Quit'
- [x] R10.3: In the main menu, the first letter of every item is an image of its key,
  such as the 'S' key for 'Start'. These images of keys are twice as big as elsewhere.
  To fit on the screen, 'Controls', 'About' and 'Quit' are next to each other, below 'Start'
- [x] R10.4: Pressing the right arrow or '2' changes 'Start 1 player game' into
  'Start 2 player game'. Pressing the left arrow or '1' changes it back
- [x] R10.5: With 'Start 1 player game', the menu shows the sprite of player 1.
  With 'Start 2 player game', it shows the sprites of both players.
  The sprites are in the center of the Ardean View, with the title above them
  and the buttons below them, so that these do not overlap
- [x] R10.6: 'Start 1 player game' and 'Start 2 player game' start a game at level 1,
  for one or two players
- [x] R10.7: 'Quit' quits the game
- [x] R10.8: In the menu, pressing 'S' starts the game, 'C' shows the 'Controls' screen,
  'A' shows the 'About' screen and 'Q' or Escape quits the game
- [x] R10.9: The first time the menu is shown, the text 'First time? Press' and an image of the F1 key flies over it.
  After pressing F1, the hint is gone: there is only one hint

### Controls screen

![Controls screen](screenshots/2026-12-21_screens/controls.png){ width="384" }

- [x] R10.10: 'Controls' shows the 'Controls' screen, in which the player can set the keys
  for left, right, up, down, jump and run

### About screen

![About screen](screenshots/2026-12-21_screens/about.png){ width="384" }

- [x] R10.11: 'About' shows (1) information about the game, (2) the URL to the Zensical pages of the game,
  (3) the software license and (4) how to return to the main menu screen.
  The information about the game is 'Super Ardean Brothers is a true 2D platformer,
  that shows the 1D world view of a 2D character'

### Game screen

The screen while playing: the player in the Ardean View.

![Game screen](screenshots/2026-12-21_screens/game.png){ width="384" }

- [x] R10.12: At the top right of the game screen is the level, e.g. 'Level 1-1' for the first level
- [x] R10.13: At the bottom left of the game screen are the lives left: their number, an 'x'
  and a smaller image of the player, e.g. '1x' and an image of Yendred if player 1 has 1 life left

### 'Start level' screen

!['Start level' screen](screenshots/2026-12-21_screens/level_start.png){ width="384" }

- [x] R10.14: Before every level, the 'Start level' screen is shown for 2 seconds.
  It is mostly black, without music, and shows:
    - [x] R10.14.1: which player is playing
    - [x] R10.14.2: how many lives the player has left
    - [x] R10.14.3: which level, as in a famous platform game:
      world and level within the world, e.g. 2-1 is the fifth level
    - [x] R10.14.4: the player's sprite, left of the text
    - [x] R10.14.5: at the bottom, the journey of the brothers: a thick white line from left to right,
      with on it a bigger white dot for every level of the game (not the levels of the menus),
      equally spaced. The dot of the level that is about to be played is red, bigger,
      and vibrates in color. Under the left-most dot is the start of the journey, 'Vanizla',
      under the right-most dot its destination, 'Kollosh': the brothers travel eastwards
    - [x] R10.14.6: under the journey, a simplified view of the world of Arde: the brothers
      travel from one side of the continent Ajam Kollosh to the other, from the city Vanizla
      to the city Kollosh. The continent is surrounded by water at its outer edges.
      The names of the world, the continent and the two cities are shown
    - [x] R10.14.7: if the level introduces a new type of enemy, its sprite at the top-right corner

### Dying

![Dying](screenshots/2026-12-21_screens/dying.png){ width="384" }

- [x] R10.15: When the player dies, the 2D view is shown for 5 seconds,
  with the text 'You died', and a 5 second song that fits the situation.
  The player loses a life. Then the 'Start level' screen is shown.
  With two players, the other player then plays: if player 1 just died, player 2 plays next

### 'Game Over' screen

!['Game Over' screen](screenshots/2026-12-21_screens/game_over.png){ width="384" }

- [x] R10.16: When a player without lives left dies, a 'Game Over' screen is shown.
  It shows which player died, that for this player the game is over,
  and the player's sprite at the bottom-right of the screen,
  and plays 5 seconds of sad music. After 5 seconds, the 'Game Over' screen closes
- [x] R10.17: When the 'Game Over' screen closes and no other player has lives left,
  the game goes back to the main menu.
  Else, the 'Start level' screen is shown for the other player

### Level cleared

- [x] R10.18: When the player stands on a finish block, a 5 second happy song plays:
  the level has been cleared. Then the 'Start level' screen is shown for the next level.
  With two players, it is shown for the other player, if that player has lives left

### 'Game Won' screen

!['Game Won' screen](screenshots/2026-12-21_screens/game_won.png){ width="384" }

- [x] R10.19: Clearing the last level shows the 'Game Won' screen: it shows that the player
  has beaten the game, and plays a 10 second happy song

## 11. Levels

The maps of all levels, from level 1 at the top:

![The maps of all levels](sprites/level_maps.svg){ width="100%" }

- [x] R11.1: The game has 16 levels. After completing level 1, the game starts level 2, etc.
- [x] R11.2: All levels are made by the script `scripts/create_levels.py`, level 1 too.
  Level 1 is an original level, not inspired by level 1-1 of a famous platform game:
  an easy walk out of the city of Vanizla, with only walk_enemies.
  Levels 2 to 16 are recreated by the kind and length of their level
  in a famous platform game. For levels that have two parts, only the bigger part is used.
  Levels 11 and 12 are swapped, so that level 11, which introduces the fire_bar_enemy, is a city
- [x] R11.3: Every level ends with a row of 10 white finish blocks at the right,
  that the player can reach
- [x] R11.4: The levels are stored in Tiled maps, read with the
  [`tiled` crate](https://docs.rs/tiled/latest/tiled/)
- [x] R11.5: In level design, with Tiled, the tiles show what they will be in the game:
  blocks and pipes are filled in, and the kinds of question blocks look different.
  Enemies are fully filled in, in their own color.
  This tileset for level design is `tileset_design.svg`; the game itself only uses outlines
- [x] R11.6: Levels are edited with the [Tiled map editor](https://www.mapeditor.org/);
  the game has no level editor
- [x] R11.7: Levels never have free-floating ceilings. Instead, there will only be blocks floating
  on a balloon at a height that (1) is low enough so that the player can pounce into it by jumping,
  (2) is high enough so that the player cannot jump on top of the block.
  This is: a floating block has a balloon directly above it,
  and has 4 empty tiles between it and any walkable tile below it.
  A floating block is a block that is not connected to the bottom of the level by other blocks.
  Any walkable tile below it includes those up to two columns to its side,
  from where the player could jump on top of it
- [x] R11.8: Each level has at least 6 Magic Mushroom/fire flower power-ups, 2 star power-ups and 1 extra life
- [x] R11.9: A level never has more than 30 floating blocks
- [x] R11.10: Floating blocks may touch each other horizontally
- [x] R11.11: There is never a floating block above a floating block
- [x] R11.12: The left side of a gap is never higher than its right side,
  so that players can see the gaps. A gap is a stretch of columns without any blocks

## 12. Music and sound

- [x] R12.1: The menu has a piece of retro game music that fits the game.
  It plays until the game quits, except when another song plays
- [x] R12.2: Every level has its own song, which plays when the level starts.
  The mood of the song fits the kind of level: for example,
  slow and in minor under the ground, fast and in minor in cities

## 13. Text

- [x] R13.1: All text in the game is only outlines of the letters
- [x] R13.2: The game and the website use the Ardean font: a font that only shows
  the outer outline of letters. For a letter such as 'A', the triangle inside the 'A' is absent.
  Each letter is drawn as one line that is its outline
  (characters with separate parts, such as 'i', have one outline per part)

## 14. Continuous integration

- [x] R14.1: A CI script that checks if the build works
- [x] R14.2: A CI script that checks for 100% code coverage
- [x] R14.3: A CI script that spellchecks all Markdown files
- [x] R14.4: A CI script that checks for broken links
- [x] R14.5: The README on GitHub shows the code coverage with a badge

## 15. Website

- [x] R15.1: A Zensical website that tells about the game, and shows these requirements
- [x] R15.2: The website tells the story, and that the game is inspired by the book
  'The Planiverse' by [A. K. Dewdney](https://en.wikipedia.org/wiki/A._K._Dewdney)
- [x] R15.3: The website has an FAQ page, with the questions:
    - [x] R15.3.1: 'Why is the game 'a true 2D platformer'?'
    - [x] R15.3.2: 'What is the story?'
    - [x] R15.3.3: 'What is the game inspired on?', answered with the book
      'The Planiverse' by A. K. Dewdney
    - [x] R15.3.4: 'How do I change the font of this website?'
    - [x] R15.3.5: 'What is that weird second font?', answered with the name of the font
      and a table with all characters of the font
- [x] R15.4: The website documents that levels are edited with Tiled
- [x] R15.5: A 'Documentation' page shows the documentation generated from the code, with rustdoc:
  all types, free functions and member functions, also the private ones.
  It is updated by the CI script that builds the website, which runs at every change,
  so also when the code (the `.rs` files) changes
- [x] R15.6: Screenshots of the game in development, including the menu,
  in `docs/screenshots`, each with the changes that caused it,
  with the most recent at the top
- [x] R15.7: A 'Sprites' page with a table with the columns 'In-game sprite',
  'Filename' (the name of the in-game sprite, in code markup, linking to the sprite on the website),
  'Level design sprite' (the tile in Tiled, if any) and 'Description'.
  A sprite and its level design sprite are in the same row.
  Clicking a sprite goes to its file in the GitHub repository
- [x] R15.8: No image is stored in two places: the CI scripts copy files to the website
- [x] R15.9: The website has a logo: the player in the Ardean View
- [x] R15.10: The sprites of level design are part of the website's theme
- [x] R15.11: A button on the website switches between the Ardean font and a readable font
- [x] R15.12: The website counts its visitors with GoatCounter, at <https://richelbilderbeek.goatcounter.com>
- [x] R15.13: The 'Documentation' page shows class diagrams of the structs and enums, per module,
  with how these relate: a type that has another type in it, and a type that implements a trait.
  There is one class diagram for every group of types that are related.
  These are updated by the CI script that builds the website
- [x] R15.14: The requirements show the maps of all levels, drawn by a CI script
- [x] R15.15: The 'Editing levels' page has a table of the levels, with the columns 'Filename'
  (the name of the Tiled map, in code markup, linking to it) and 'Level' (an image of the level),
  and a table like it of the levels of the menu screens
- [x] R15.16: The order of the pages of the website is: 'Home', 'How to play', 'Screenshots', 'FAQ',
  then the other pages
- [x] R15.17: Like the requirements, the documentation of the code shows the images
  of the screens, the sprites and the maps of the levels
- [x] R15.18: The documentation of the code has the same theme as the website,
  with the readable font
- [x] R15.19: On the 'Documentation' page, every class, in the class diagrams and in the list
  below these, and every module, links to its documentation in the documentation of the code
- [x] R15.20: A page called 'Run-time speed profile' shows where the game spends its time
  while it is played: a flame graph, and how long a frame takes.
  It is updated by the CI script that builds the website, so whenever the code changes

## 16. Release

- [x] R16.1: A CI script that builds the game for Linux, Windows and macOS
  when a version tag is pushed, and attaches it to a GitHub release
- [x] R16.2: Releases `v0.1` to `v0.14`
- [x] R16.3: The version of the game in `Cargo.toml` matches the latest release,
  which the release workflow checks
