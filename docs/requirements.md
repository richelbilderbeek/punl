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
- [x] R2.6: The website properly attributes the game and the book as its source of inspiration
- [x] R2.7: There are two players: Yendred (player 1, in reds) and Drabk (player 2, in greens)
- [x] R2.8: The game makes clear what the story is, on the screen at the start of a level:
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
- [x] R2.16: The game is a true 2D platform game, which means that there is no hidden
  third dimension that keeps (e.g. floating) blocks in place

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
- [x] R4.9: Whatever the zoom, the character sees 13 blocks far in all directions in the Ardean View,
  so that, in the menu screens, it also sees the enemies in the corners of the room
- [x] R4.10: The circle is 20 pixels thick. In the Ardean View, it is visible whether
  the player has thick skin: the view of a player with thick skin is twice as thick
- [x] R4.11: The Ardean View is inspired by the book 'The Planiverse' by A.K. Dewdney

## 5. Sprites

- [x] R5.1: The images are SVG files, with placeholder outlines of the characters
- [x] R5.2: Every sprite and tile is only an outline, without lines inside it
- [x] R5.3: Vertical lines are always darker than horizontal lines, in every sprite and tile,
  as vertical lines are more dangerous: these indicate cliffs.
  The steeper a line, the darker
- [x] R5.4: The players and the power-ups (the Cross and the extra life)
  are original outlines of lines at any angle and curves, darker when steeper, as enemies are.
  The Ardean View sees the outlines of power-ups as they are drawn
- [x] R5.5: There are no flag and castle sprites: they are not used in this game

## 6. The player

![player_1](sprites/player_1.svg){ width="48" } ![player_2](sprites/player_2.svg){ width="48" }

- [x] R6.1: The game is zoomed in so that the player fills half of the screen's height
- [x] R6.2: The player is always in the center of the screen, and can move left and right
- [x] R6.3: At the start of a level there is an invisible wall, so that the player cannot walk off the level
  at its left side
- [x] R6.4: The outline of the player looks like the continuous track of a tank,
  with long parts of alternating colors. When the player moves to the right,
  the track rotates clockwise; to the left, counter-clockwise,
  so that the player seems to drive itself. When the player moves 10 pixels to the right,
  its outline moves 10 pixels clockwise
- [x] R6.5: A player starts with 3 lives
- [x] R6.6: When the player touches a Cross, the player gets thick skin, with a 1 second sound effect:
  its sprite keeps the same size, but its outline is twice as thick.
  A player can only get thick skin once
- [x] R6.7: When a player with thick skin is hit, the player loses its thick skin
  and is invincible for 5 seconds, with a 1 second sound effect.
  The player sprite flickers while invincible
- [x] R6.8: When the player touches an extra life, the player gets one more life, with a sound
- [x] R6.9: The player sprite never overlaps with an enemy sprite: the player bounces off an enemy.
  The only exception is when an enemy stabs the player with a spike
- [x] R6.10: The player can push a walker enemy, by walking against a side of it without a spike.
  This way, the player can push a walker enemy into a lower area. A walker enemy that falls into lava dies

## 7. Blocks

- [x] R7.1: Different tiles have different colors, to distinguish them

### Question blocks

![question](sprites/tiles/question.svg){ width="48" } ![question](sprites/design_tiles/question.svg){ width="48" } ![power_up_block](sprites/tiles/power_up_block.svg){ width="48" } ![power_up_block](sprites/design_tiles/power_up_block.svg){ width="48" } ![extra_life_block](sprites/tiles/extra_life_block.svg){ width="48" } ![extra_life_block](sprites/design_tiles/extra_life_block.svg){ width="48" }

- [x] R7.2: A question block, when bumped from below, does one of three things.
  Level 1 has blocks that do each of these, all of the second kind, in the ground:
    - [x] R7.2.1: turn into a ground block
    - [x] R7.2.2: create a Cross
    - [x] R7.2.3: create an extra life
    - [x] R7.2.4: the item that a question block creates appears under the block,
      so that the player can reach it
    - [x] R7.2.5: there is a second kind of each question block: the player triggers it
      by standing on it and pressing Down, and its item appears above it.
      Except for that, it behaves the same. Its tiles are `question_up`, `power_up_block_up`
      and `extra_life_block_up`
    - [x] R7.2.6: every level has question blocks of this second kind, in its ground.
      These are the only question blocks in the levels
    - [x] R7.2.7: a question block of the second kind only shows a line at its top:
      a simple horizontal dark-yellow line, one block wide.
      The rest of it is in the ground, hidden from the 2D view.
      It always has a regular ground block at its left and at its right
    - [x] R7.2.8: a question block that creates a Cross is not opened when the player
      already has thick skin. It can be opened once the player has lost its thick skin

### Lower areas: lava, water and their edges

![lava](sprites/tiles/lava.svg){ width="48" } ![lava](sprites/design_tiles/lava.svg){ width="48" } ![water](sprites/tiles/water.svg){ width="48" } ![water](sprites/design_tiles/water.svg){ width="48" } ![pit_edge](sprites/tiles/pit_edge.svg){ width="48" } ![pit_edge](sprites/design_tiles/pit_edge.svg){ width="48" }

- [x] R7.3: Instead of pits, a level has lower areas: two blocks deeper than the ground around it,
  with lava at their bottom. The player that touches lava dies
- [x] R7.4: Some lower areas hold water instead of lava. The player can walk through water
- [x] R7.5: The ground blocks at the edges of a lower area are `pit_edge` blocks:
  these look the same as regular ground blocks, but a walker enemy turns around
  at the edge of a `pit_edge` block, instead of walking into the lower area.
  Walker enemies do walk down stairs

### Ground

- [x] R7.6: The ground is shown as its outline only, not its insides:
  a ground block shows a line only at its sides where there is no ground next to it.
  For example, a ground block with ground at its left, right and below shows only a line at its top.
  The sides of the level and what is below the level count as ground
    - [x] R7.6.1: The horizontal lines of the ground are white, its vertical lines are grey
- [x] R7.7: There are no brick blocks and no hard blocks: ground blocks are used instead
- [x] R7.8: There are no blocks that float in the air, and there are no balloons

### Houses

![closed_door_stairs](sprites/tiles/closed_door_stairs.svg){ width="48" } ![closed_door](sprites/tiles/closed_door.svg){ width="48" }

- [x] R7.9: A closed door marks a house, under the ground. It lies in the ground and is two blocks wide:
  a horizontal stairs (`closed_door_stairs`) and the closed door itself (`closed_door`),
  both white, with a regular ground block at its left and at its right.
  It has no line at its top, so that it does not look as if there is ground on top of it.
  The player can walk over it
    - [x] R7.9.1: the first and the last level are in cities, and have at least 10 closed doors.
      The second and the one-but-last level have 5 closed doors


## 8. Power-ups

- [x] R8.1: Power-ups (the Cross and the extra life) never overlap with an enemy:
  when one bumps into an enemy, it bounces back

### Cross

![cross](sprites/cross.svg){ width="48" }

- [x] R8.2: Like the player, the Cross is colored in alternating reds, that move as if it is a tank track.
  It moves as the first power-up does in a famous platform game:
  to the right, turning around at walls and falling down
- [x] R8.3: The Cross, `cross.svg`, is the outline of a cross:
  a vertical and a horizontal bar that cross in the middle, of the same size as a block

### Extra life

![extra_life](sprites/extra_life.svg){ width="48" }

- [x] R8.4: The extra life, `extra_life.svg`, is a heart in greens, that moves like a Cross
- [x] R8.5: There are only two power-ups: the Cross and the extra life.
  There is no fire flower and no star

## 9. Enemies

- [x] R9.1: Every enemy, and what enemies throw, is an original outline,
  of lines at any angle and curves, in its own color, darker than blocks.
  It is not a copy of an enemy of a famous platform game
- [x] R9.2: A sound effect is played when the player jumps on an enemy
- [x] R9.3: The outline of an enemy that walks (not one that flies, floats or swims)
  moves like the player's track: clockwise when it goes right,
  counter-clockwise when it goes left
- [x] R9.4: There are 17 enemies, of which some are based on the enemies of a famous platform game.
  There is no shell_enemy, beetle_enemy, flying_shell_enemy, hammer_enemy,
  bullet_enemy (nor its cannon blocks), fire_bar_enemy, spike_enemy, fish_enemy, cloud_enemy,
  boss_enemy or lava_ball_enemy.
  All are in the levels, in the same kinds of places as in a famous platform game,
  each with a tile to mark where it starts, and behave as in a famous platform game, as below
- [x] R9.5: Sprites never overlap: enemies cannot walk through blocks, enemies nor power-ups.
  When an enemy walks into a block, it turns around:
    - [x] R9.5.1: an enemy that bumps into a power-up bounces back
    - [x] R9.5.2: walker enemies that meet do not bounce back from each other.
      As is the custom of Arde, one walker lies down and the other walks over it:
      the stronger walker, with more spikes, lies down to let the weaker pass.
      When both are equally strong, the walker going down (towards the edges of the continent,
      where it is lower) lies down, as the walker going up already has the tougher walk.
      When the other has passed, the walker that lay down stands up again
- [x] R9.6: Each level introduces one or more new types of enemy, as in Table 1.
  Levels 1 to 4 introduce one new type, levels 5 and 6 introduce two new types
  and levels 7 to 9 introduce three new types: a walker enemy, a floating enemy
  and a bouncing enemy.
  A level has no enemies of a type that a later level introduces.
  A plant_enemy is in its block in the ground
- [x] R9.7: In each level, at least 1 in 4 enemies is of a newly introduced type
- [x] R9.8: The number of enemies goes up by 1 per level: level 1 has 6 enemies, level 2 has 7 enemies, etc.
    - [x] R9.8.1: a level never has more than 2 walker enemies per 40 horizontal blocks
    - [x] R9.8.2: a level never has more than 1 floating enemy per 60 horizontal blocks
    - [x] R9.8.3: a level never has more than 1 bouncing enemy per 40 horizontal blocks
- [x] R9.9: The requirements and the documentation of the code show which enemies are introduced
  at which level, in 'Table 1: which enemies are introduced at which level',
  with the columns 'Level', 'Enemy name' (linking to the sprite) and 'Enemy sprite' (linking to the sprite).
  For levels that introduce more new enemies, all are shown

Table 1: which enemies are introduced at which level

| Level | Enemy name | Enemy sprite |
|-------|------------|--------------|
| 1 | [Harmless walker](sprites/harmless_walker.svg) | [<img src="sprites/harmless_walker.svg" alt="harmless_walker" width="48">](sprites/harmless_walker.svg) |
| 2 | [Plant enemy](sprites/plant_enemy.svg) | [<img src="sprites/plant_enemy.svg" alt="plant_enemy" width="48">](sprites/plant_enemy.svg) |
| 3 | [Harmless floater](sprites/harmless_floater.svg) | [<img src="sprites/harmless_floater.svg" alt="harmless_floater" width="48">](sprites/harmless_floater.svg) |
| 4 | [Forward walker](sprites/forward_walker.svg) | [<img src="sprites/forward_walker.svg" alt="forward_walker" width="48">](sprites/forward_walker.svg) |
| 5 | [Balat srar](sprites/balat_srar.svg), [Harmless bouncer](sprites/harmless_bouncer.svg) | [<img src="sprites/balat_srar.svg" alt="balat_srar" width="48">](sprites/balat_srar.svg) [<img src="sprites/harmless_bouncer.svg" alt="harmless_bouncer" width="48">](sprites/harmless_bouncer.svg) |
| 6 | [Forward floater](sprites/forward_floater.svg), [Forward bouncer](sprites/forward_bouncer.svg) | [<img src="sprites/forward_floater.svg" alt="forward_floater" width="48">](sprites/forward_floater.svg) [<img src="sprites/forward_bouncer.svg" alt="forward_bouncer" width="48">](sprites/forward_bouncer.svg) |
| 7 | [Horizontal walker](sprites/horizontal_walker.svg), [Downward floater](sprites/downward_floater.svg), [Downward bouncer](sprites/downward_bouncer.svg) | [<img src="sprites/horizontal_walker.svg" alt="horizontal_walker" width="48">](sprites/horizontal_walker.svg) [<img src="sprites/downward_floater.svg" alt="downward_floater" width="48">](sprites/downward_floater.svg) [<img src="sprites/downward_bouncer.svg" alt="downward_bouncer" width="48">](sprites/downward_bouncer.svg) |
| 8 | [Upwards walker](sprites/upwards_walker.svg), [Upwards floater](sprites/upwards_floater.svg), [Upwards bouncer](sprites/upwards_bouncer.svg) | [<img src="sprites/upwards_walker.svg" alt="upwards_walker" width="48">](sprites/upwards_walker.svg) [<img src="sprites/upwards_floater.svg" alt="upwards_floater" width="48">](sprites/upwards_floater.svg) [<img src="sprites/upwards_bouncer.svg" alt="upwards_bouncer" width="48">](sprites/upwards_bouncer.svg) |
| 9 | [Aggressive walker](sprites/aggressive_walker.svg), [Aggressive floater](sprites/aggressive_floater.svg), [Aggressive bouncer](sprites/aggressive_bouncer.svg) | [<img src="sprites/aggressive_walker.svg" alt="aggressive_walker" width="48">](sprites/aggressive_walker.svg) [<img src="sprites/aggressive_floater.svg" alt="aggressive_floater" width="48">](sprites/aggressive_floater.svg) [<img src="sprites/aggressive_bouncer.svg" alt="aggressive_bouncer" width="48">](sprites/aggressive_bouncer.svg) |

### Walker enemies

![harmless_walker](sprites/harmless_walker.svg){ width="48" } ![forward_walker](sprites/forward_walker.svg){ width="48" } ![horizontal_walker](sprites/horizontal_walker.svg){ width="48" } ![upwards_walker](sprites/upwards_walker.svg){ width="48" } ![aggressive_walker](sprites/aggressive_walker.svg){ width="48" }

- [x] R9.10: There are 5 types of walker enemies. A walker enemy walks
    - [x] R9.10.1: all walker enemies look like half a circle, half a block high
      and one block wide, with the flat side at their bottom
    - [x] R9.10.2: a walker enemy has three compartments, like 3 pie pieces over the half circle:
      one at its back, one in its center and one at its front.
      Each compartment has a spike, or not. The outside of a compartment with a spike is red,
      the outside of a compartment without a spike is green.
      A walker enemy stabs with its spikes: a spike at the back or front stabs horizontally,
      a spike in the center stabs upwards. The player that touches a spike is hurt.
      A walker enemy that does not stab upwards can be jumped on
    - [x] R9.10.3: all red parts of a walker enemy are of the same red, not lighter or darker
- [x] R9.11: The types of walker enemies, by their spikes:
    - [x] R9.11.1: the harmless_walker has no spikes. It does not harm the player
    - [x] R9.11.2: the forward_walker only has a spike at its front, that stabs forwards
    - [x] R9.11.3: the horizontal_walker has a spike at its front and back,
      and stabs in both horizontal directions
    - [x] R9.11.4: the upwards_walker only has a spike in its center, that stabs upwards
    - [x] R9.11.5: the aggressive_walker has all three spikes,
      and stabs horizontally and upwards
    - [x] R9.11.6: the aggressive_walker has a red underside

### plant_enemy

![plant_enemy](sprites/plant_enemy.svg){ width="48" }

- [x] R9.12: a plant_enemy is always visible, also when it hides in the ground
- [x] R9.13: a plant_enemy lives in a `plant_enemy` block in the ground,
  between two regular ground blocks. There are no pipes.
  It hides in the ground for 2 seconds, rises out of it in 1 second, stays up for 1 second,
  then goes back. It does not come out while the player is next to or on its block.
  It cannot be jumped on
    - [x] R9.13.1: the outline of a plant_enemy never overlaps with its surroundings:
      the vertical lines of its block in the ground are at the sides of that block

### balat_srar

![balat_srar](sprites/balat_srar.svg){ width="48" }

- [x] R9.14: a balat_srar floats in the water of a lower area, bobbing up and down.
  It looks like a long leaf, two blocks high and one block wide, with a curl at its bottom.
  It cannot be jumped on
    - [x] R9.14.1: a balat_srar is completely submerged in water: it never sticks out of the water.
      A lower area with water is three blocks deep, so that a balat_srar fits in it

### Floating enemies

![harmless_floater](sprites/harmless_floater.svg){ width="48" } ![forward_floater](sprites/forward_floater.svg){ width="48" } ![downward_floater](sprites/downward_floater.svg){ width="48" } ![upwards_floater](sprites/upwards_floater.svg){ width="48" } ![aggressive_floater](sprites/aggressive_floater.svg){ width="48" }

- [x] R9.15: There are 5 types of floating enemies. A floating enemy floats through the air,
  as a squid swims: it sinks slowly, then darts up towards the player.
  Its front is at the side of the player
    - [x] R9.15.1: all floating enemies look like a circle, one block wide
    - [x] R9.15.2: a floating enemy has 4 compartments, like 4 pie pieces of the circle:
      at its top, front, bottom and back.
      Each compartment has a spike, or not. The outside of a compartment with a spike is magenta,
      the outside of a compartment without a spike is green.
      The player that touches a compartment with a spike is hurt.
      The player that jumps on a compartment without a spike kills the floating enemy
    - [x] R9.15.3: the harmless_floater has no spikes. It does not harm the player. It is completely green
    - [x] R9.15.4: the forward_floater only has a spike at its front, that stabs forwards
    - [x] R9.15.5: the downward_floater only has a spike at its bottom, that stabs downwards
    - [x] R9.15.6: the upwards_floater only has a spike at its top, that stabs upwards
    - [x] R9.15.7: the aggressive_floater has all four spikes,
      and stabs in all horizontal and vertical directions
    - [x] R9.15.8: a floating enemy always has at least 1 empty block under it:
      it does not sink lower than that

### Bouncing enemies

![harmless_bouncer](sprites/harmless_bouncer.svg){ width="48" } ![forward_bouncer](sprites/forward_bouncer.svg){ width="48" } ![downward_bouncer](sprites/downward_bouncer.svg){ width="48" } ![upwards_bouncer](sprites/upwards_bouncer.svg){ width="48" } ![aggressive_bouncer](sprites/aggressive_bouncer.svg){ width="48" }

- [x] R9.16: There are 5 types of bouncing enemies. A bouncing enemy does not walk:
  it stays where it is, and jumps up 3 blocks high, again and again.
  Its front is at the side of the player
    - [x] R9.16.1: all bouncing enemies look like half an ellipse, with the flat side at the bottom,
      one block wide and one block high
    - [x] R9.16.2: a bouncing enemy has 4 compartments, as a floating enemy: at its top, front,
      bottom (its flat side) and back. The outside of a compartment with a spike is magenta,
      the outside of a compartment without a spike is green.
      The player that touches a compartment with a spike is hurt.
      The player that jumps on a compartment without a spike kills the bouncing enemy
    - [x] R9.16.3: the harmless_bouncer has no spikes. It does not harm the player. It is completely green
    - [x] R9.16.4: the forward_bouncer only has a spike at its front, that stabs forwards
    - [x] R9.16.5: the downward_bouncer only has a spike at its bottom, that stabs downwards
    - [x] R9.16.6: the upwards_bouncer only has a spike at its top, that stabs upwards
    - [x] R9.16.7: the aggressive_bouncer has all four spikes,
      and stabs in all horizontal and vertical directions

## 10. Screens

The rules for all screens, then the rules for each screen.

### Menu screens

- [x] R10.1: All menu screens (the main menu, 'About' and 'Controls') show an Ardean View,
  bigger than the items of the menu. The Ardean View works the same as in the game,
  except that the character is invisible and flies.
  Each menu screen has its own level, that matches its size,
  with at least one enemy that moves, so that the Ardean View changes.
  The level of the 'Controls' screen has a plant_enemy in the ground.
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

- [x] R10.11: 'About' only shows (1) information about the game, (2) the URL to the Zensical pages of the game,
  (3) the software license and (4) how to return to the main menu screen.
  The information about the game is 'Super Ardean Brothers is a true 2D platformer,
  that shows the 1D world view of a 2D character'
    - [x] R10.11.1: 'About' shows the version of the game, as in `Cargo.toml`

### Game screen

The screen while playing: the player in the Ardean View.

![Game screen](screenshots/2026-12-21_screens/game.png){ width="384" }

- [x] R10.12: At the top right of the game screen is the level, e.g. 'Level 1' for the first level
- [x] R10.13: At the bottom left of the game screen are the lives left: their number, an 'x'
  and a smaller image of the player, e.g. '1x' and an image of Yendred if player 1 has 1 life left

### 'Start level' screen

!['Start level' screen](screenshots/2026-12-21_screens/level_start.png){ width="384" }

- [x] R10.14: Before every level, the 'Start level' screen is shown for 2 seconds.
  It is mostly black, without music, and shows:
    - [x] R10.14.1: which player is playing
    - [x] R10.14.2: how many lives the player has left
    - [x] R10.14.3: which level, by its number, e.g. 'Level 5' for the fifth level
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
    - [x] R10.14.7: if the level introduces new types of enemy, their sprites at the top-right corner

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

- [x] R11.1: The game has 9 levels. After completing level 1, the game starts level 2, etc.
- [x] R11.2: All levels are made by the script `scripts/create_levels.py`.
  All levels are 200 blocks wide
- [x] R11.3: Every level ends with a vertical wall of white finish blocks, at the right,
  one block wide. A finish block is only a white vertical line at its left side, not a square.
  The wall goes from the top of the level down to the ground. The top line of the ground
  stops where the line of the finish blocks starts: the ground under the wall shows no lines
  The player that touches the wall from the side clears the level
- [x] R11.4: The levels are stored in Tiled maps, read with the
  [`tiled` crate](https://docs.rs/tiled/latest/tiled/)
- [x] R11.5: In level design, with Tiled, the tiles show what they will be in the game:
  blocks and pipes are filled in, and the kinds of question blocks look different.
  Enemies are fully filled in, in their own color.
  This tileset for level design is `tileset_design.svg`; the game itself only uses outlines
- [x] R11.6: Levels are edited with the [Tiled map editor](https://www.mapeditor.org/);
  the game has no level editor
- [x] R11.7: Levels never have free-floating ceilings, nor blocks that float in the air:
  every block is connected to the bottom of the level by other blocks
- [x] R11.8: Each level has at least 6 Cross power-ups and 1 extra life,
  in question blocks of the second kind, in its ground
- [x] R11.9: There are no gaps: the ground is connected from the start to the end of a level.
  Instead of pits, there are lower areas
- [x] R11.10: The levels show that the center of the continent is higher than its edges.
  In the first half of the levels (levels 1 to 4), a level goes up:
  the ground where the player starts is at least 5 blocks lower than the ground at the finish.
  In the last half of the levels (levels 6 to 9), a level goes down:
  the ground where the player starts is at least 5 blocks higher than the ground at the finish.
  Level 5 is in the middle, in the highest region, Dahl Radam
- [x] R11.11: The levels used as menu backgrounds follow the same principles of level design
  as the other levels: no brick blocks and no hard blocks, no floating blocks,
  question blocks of the second kind in the ground, and no gaps
    - [x] R11.11.1: like all regular levels, the levels behind the menu screens have no ceiling
    - [x] R11.11.2: the ground of the levels behind the menu screens is as low as possible
      while still being visible, so that the enemies, when shown in debug mode,
      do not go through the text of the menu screens
- [x] R11.12: Levels have no staircase at the end: the ground before the wall of finish blocks is flat

## 12. Music and sound

- [x] R12.1: The menu has a piece of retro game music that fits the game.
  It plays until the game quits, except when another song plays
- [x] R12.2: Every level has its own song, which plays when the level starts.
  The mood of the song fits the kind of level: for example,
  slow and in minor under the ground, fast and in minor in cities
- [x] R12.3: Every kind of enemy makes its own sound, continuously.
  The sound of an enemy is different from the sounds of the other kinds of enemies
  - [x] R12.3.1: The sound of an enemy becomes audible when the player is within 10 blocks of it.
    The closer the enemy is, the louder its sound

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
- [x] R16.2: Releases `v0.1` to `v0.17`
- [x] R16.3: The version of the game in `Cargo.toml` matches the latest release,
  which the release workflow checks
