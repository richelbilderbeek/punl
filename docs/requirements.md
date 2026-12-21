# Requirements

These are the requirements of Super Ardean Brothers.
A checked box means the requirement is done.
This file is used to communicate about the game:
add, change or remove requirements here.
Requirements that are no longer needed are removed.

## General

- [x] The game is called 'Super Ardean Brothers'
- [x] The code is at <https://github.com/richelbilderbeek/super_ardean_brothers>
- [x] Written in Rust, using the Bevy game engine
- [x] Developed using test-driven development: write a minimal test first,
  commit, confirm that the code is broken, fix the code,
  confirm that the code works again, then commit and push
- [x] All requirements are kept in `docs/requirements.md`,
  with a checkbox in front of each requirement
- [x] A game like a famous platform game, with twists, such as the Ardean View
- [x] The game and website do not refer to the famous platform game by name:
  use 'a famous platform game' instead
- [x] There are two players: Yendred (player 1, in reds) and Drabk (player 2, in greens)
- [ ] The game makes clear somewhere what the story is:
  the player travels over the land of Arde, westwards,
  from Kollosh to Vanizla, on the continent of Ajam Kollosh.
  Even though the player moves westwards, the levels scroll from left to right
- [x] There is no score: it is not relevant to this game
- [x] There are no coins: they are not relevant to this game
- [x] The game can be played online, on the website.
  A script converts the game to WebAssembly, which Bevy supports
- [x] The game finds its levels wherever it is started from, as it finds its images

## Controls

- [x] By default, the arrow keys move, Space jumps and Left Shift runs:
  Left Shift is the most standard key for running in platform games played with a keyboard
- [x] Running is 1.5 times as fast as walking
- [x] F1 is the debug key: pressing it enters debug mode, pressing it again
  goes back to normal mode. In debug mode, 'Debug mode' is shown at the
  top-left of the screen
- [x] In debug mode, the regular view is shown, at the regular zoom of
  a famous platform game: the screen is around 20 blocks wide.
  When debug mode is turned off, the zoom is set back,
  so that the player is half the screen tall.
  This is so wherever debug mode is turned on: in the menu, in the game or elsewhere
- [x] F2 zooms in and F3 zooms out
- [x] F4 skips to the next level: it does the same as standing on a finish tile
- [x] Escape goes back to the main menu
- [x] Keys are shown as images of keys, not as words: an arrow key as a key with an arrow on it.
  This is so in the game (such as on the 'Controls' screen and in the hints of the main menu)
  and on the website

## Menu

- [x] The main menu has 'Start 1 player game', 'Controls', 'About' and 'Quit'
- [x] In the main menu, the first letter of every item is an image of its key,
  such as the 'S' key for 'Start'. These images of keys are twice as big as elsewhere.
  To fit on the screen, 'Controls', 'About' and 'Quit' are next to each other, below 'Start'
- [x] Pressing the right arrow or '2' changes 'Start 1 player game' into
  'Start 2 player game'. Pressing the left arrow or '1' changes it back
- [x] With 'Start 1 player game', the menu shows the sprite of player 1.
  With 'Start 2 player game', it shows the sprites of both players.
  The sprites are in the center of the Ardean View, with the title above them
  and the buttons below them, so that these do not overlap
- [x] 'Start 1 player game' and 'Start 2 player game' start a game at level 1,
  for one or two players
- [x] 'Controls' shows the 'Controls' screen, in which the player can set the keys
  for left, right, up, down, jump and run
- [x] 'About' shows information about the game, without the controls, with the description
  'Super Ardean Brothers is a true 2D platformer, that shows the 1D world how a 2D character would see it'
- [x] 'Quit' quits the game
- [x] In the menu, pressing 'S' starts the game, 'C' shows the 'Controls' screen,
  'A' shows the 'About' screen and 'Q' or Escape quits the game
- [x] The first time the menu is shown, the text 'First time? Press' and an image of the F1 key flies over it.
  After pressing F1, 'Now press', an image of the Enter key, and 'to start the game :-)' fly instead
- [x] All menu screens (the main menu, 'About' and 'Controls') show an Ardean View,
  bigger than the items of the menu. The Ardean View works the same as in the game,
  except that the character is invisible and flies.
  Each menu screen has its own level, that matches its size,
  with at least one enemy that moves, so that the Ardean View changes.
  The level of the 'Controls' screen has a pipe with a plant_enemy in the bottom right corner.
  As in the game, the regular view is only shown in debug mode.
  The menu screens have no enemies outside their level: the Ardean View shows the enemies
  of the level only

## Ardean View

- [x] The twist of the game is the Ardean View: how the character perceives the world
- [x] The Ardean View is the default and only view.
  Only in debug mode is the regular view shown
- [x] The Ardean View is a circle around the character, as big as fits on the screen,
  drawn over the regular view
- [x] At each angle, the circle shows the color of the outline of the first block
  that the character sees in that direction. The character cannot look behind anything
- [x] The Ardean View shows the lighter color when it sees a horizontal outline,
  and the darker color when it sees a vertical outline
- [x] The Ardean View sees the outlines of enemies as they are drawn, at any angle.
  A slanted line has a color between the lighter and the darker color:
  the steeper the line, the darker
- [x] The Ardean View sees enemies and items too, with the same rules as tiles.
  Enemies and items are not shown as images outside of debug mode
- [x] The Ardean View updates when the character moves
- [x] Whatever the zoom, the character sees 10 blocks far in all directions in the Ardean View
- [x] The circle is 20 pixels thick. In the Ardean View, it is visible whether
  the player is small or big: the view of a big player is twice as thick

## The player

- [x] The game is zoomed in so that the player fills half of the screen's height
- [x] The player is always in the center of the screen, and can move left and right
- [x] Left of the level there is nothing, so the player falls down when moving there
- [x] The outline of the player looks like the continuous track of a tank,
  with long parts of alternating colors. When the player moves to the right,
  the track rotates clockwise; to the left, counter-clockwise,
  so that the player seems to drive itself. When the player moves 10 pixels to the right,
  its outline moves 10 pixels clockwise
- [x] A player starts with 3 lives
- [x] When the player touches a cross, the player grows: twice as tall, and equally wide,
  with a 1 second sound effect. A player can only grow once
- [x] When a big player touches a fire flower, the player is drawn solid (filled in),
  keeping its moving outline. Both players have a solid sprite:
  `player_1_solid.svg` and `player_2_solid.svg`. In this state:
    - [ ] the player can shoot fire balls
    - [x] when the player gets hit, the player becomes big
      (the state after touching a cross)
    - [x] when the player touches another fire flower, the fire flower disappears,
      and nothing else happens
- [x] A small player cannot take a fire flower
- [x] When a big player is hit, the player becomes small again
  and is invincible for 5 seconds, with a 1 second sound effect.
  The player sprite flickers while invincible
- [x] When the player touches a star, the star disappears
  and the player becomes invincible for 10 seconds. In those 10 seconds:
    - [x] music plays to indicate the invincibility
    - [x] the player sprite flickers bright to indicate the invincibility
    - [x] whenever the player touches an enemy, the enemy dies,
      with a sound effect to indicate that the invincibility killed it
- [x] When the player touches a star while invincible, the star disappears,
  and the invincibility restarts to last 10 seconds again
- [x] When the player touches an extra life, the player gets one more life, with a sound

## Blocks and items

- [x] When a brick is bumped from below, it disappears, with a sound effect
- [x] A question block, when bumped from below, does one of four things,
  at the same places in level 1 as in a famous platform game:
    - [x] turn into a regular solid block
    - [x] if the player is small: create a cross. If the player is big: create a fire flower
    - [x] create a star
    - [x] create an extra life. In level 1 this is the block where the famous platform game
      hides an extra life
- [x] The players and the items (the cross, the fire flower, the star and the extra life)
  are original outlines of lines at any angle and curves, darker when steeper, as enemies are.
  The Ardean View sees the outlines of items as they are drawn
- [x] The cross is the outline of a cross, of the same size as a block.
  Like the player, it is colored in alternating reds, that move as if it is a tank track.
  It moves as the first item does in a famous platform game:
  to the right, turning around at walls and falling down
- [x] The fire flower, `fire_flower.svg`, is a flower
  with yellow horizontal lines and red vertical lines. It stays put
- [x] The star is a 4-point X shaped star: its flattest lines are white, its steepest lines light red.
  It moves as in a famous platform game: to the right, jumping,
  and turning around at walls
- [x] The extra life, `extra_life.svg`, is a heart in greens, that moves like a cross
- [x] There are two kinds of pipes: empty pipes and pipes with an enemy.
  A pipe with an enemy is made of four tiles, together the same pipe,
  with a hole in the middle of its top, big enough for a plant_enemy without overlap.
- [x] Below the hole, a pipe with an enemy has a space for the plant_enemy, as deep as the plant:
  two vertical lines down from the sides of the hole, and a horizontal line at the bottom,
  in the colors of the pipe. The space is in the top tiles of the pipe
  and in the tiles just below these. Below the space, the pipe is an empty pipe
  Pipes with an enemy are used in the same places as in a famous platform game:
  not in level 1, and from level 2 on

## Enemies

- [x] Every enemy, and what enemies throw, is an original outline,
  of lines at any angle and curves, in its own color, darker than blocks.
  It is not a copy of an enemy of a famous platform game
- [x] A sound effect is played when the player jumps on an enemy
- [x] The outline of an enemy that walks (not one that flies, floats or swims)
  moves like the player's track: clockwise when it goes right,
  counter-clockwise when it goes left
- [x] There are 14 enemies, based on the enemies of a famous platform game.
  All are in the levels, in the same kinds of places as in a famous platform game,
  each with a tile to mark where it starts, and behave as in a famous platform game:
    - [x] a walk_enemy walks. It can be jumped on
    - [x] a shell_enemy walks. Jumped on, it hides in its shell.
      Touching or jumping on a shell kicks it: it slides away fast,
      killing the enemies it touches and hurting the player.
      Jumping on a sliding shell stops it.
      Level 1 has a shell_enemy before the last stairs
    - [x] a beetle_enemy behaves as a shell_enemy
    - [x] a flying_shell_enemy hops. Jumped on, it becomes a shell_enemy
    - [x] a spike_enemy walks, and cannot be jumped on
    - [x] a plant_enemy is always visible, also when it hides in its pipe
    - [x] a plant_enemy lives in a pipe with an enemy. It hides in its pipe for 2 seconds,
      rises out of it in 1 second, stays up for 1 second, then goes back.
      It does not come out while the player is next to or on its pipe.
      It cannot be jumped on
    - [x] a fish_enemy leaps out from below in an arc, again and again,
      for example from under the bridges. It can be jumped on
    - [x] a squid_enemy sinks slowly, then darts up towards the player.
      It cannot be jumped on
    - [x] the tile of a bullet_enemy is a launcher, that shoots bullets at the player
      every few seconds. A bullet flies straight, and can be jumped on
    - [x] a lava_ball_enemy jumps out of a pit in a castle, and falls back.
      It cannot be jumped on or killed
    - [x] a fire_bar_enemy is a bar of fire balls that turns around its middle,
      in castles. It cannot be jumped on or killed
    - [x] a hammer_enemy moves back and forth, jumps now and then,
      and throws hammers at the player. It can be jumped on
    - [x] a cloud_enemy follows the player high in the air,
      and throws spike_enemies, at most 3 at a time. It can be jumped on
    - [x] a boss_enemy is on the bridge at the end of every castle. It walks back and forth,
      jumps and breathes fire at the player. It cannot be jumped on or killed.
      When the player gets past it, it falls into the pit below its bridge

## Screens

- [x] Before every level, the 'Start level' screen is shown for 2 seconds.
  It is mostly black, without music, and shows:
    - [x] which player is playing
    - [x] how many lives the player has left
    - [x] which level, as in a famous platform game:
      world and level within the world, e.g. 2-1 is the fifth level
    - [x] the player's sprite, left of the text
    - [x] at the bottom, the journey of the brothers: a thick white line from left to right,
      with on it a bigger white dot for every level of the game (not the levels of the menus),
      equally spaced. The dot of the level that is about to be played is red, bigger,
      and vibrates in color. Under the left-most dot is the start of the journey, 'Kollosh',
      under the right-most dot its destination, 'Vanizla'
- [x] When the player dies, the regular view is shown for 5 seconds,
  with the text 'You died', and a 5 second song that fits the situation.
  The player loses a life. Then the 'Start level' screen is shown.
  With two players, the other player then plays: if player 1 just died, player 2 plays next
- [x] When a player without lives left dies, a 'Game Over' screen is shown.
  It shows which player died, that for this player the game is over,
  and the player's sprite at the bottom-right of the screen,
  and plays 5 seconds of sad music. After 5 seconds, the 'Game Over' screen closes
- [x] When the 'Game Over' screen closes and no other player has lives left,
  the game goes back to the main menu.
  Else, the 'Start level' screen is shown for the other player
- [x] When the player stands on a finish block, a 5 second happy song plays:
  the level has been cleared. Then the 'Start level' screen is shown for the next level.
  With two players, it is shown for the other player, if that player has lives left
- [x] Clearing the last level shows the 'Game Won' screen: it shows that the player
  has beaten the game, and plays a 10 second happy song

## Levels

- [x] The game has 32 levels: one for each level of a famous platform game.
  For levels that have two parts, only the bigger part is used.
  All levels can be reached: after completing level 1, the game starts level 2, etc.
- [x] Level 1 is similar to level 1-1 of a famous platform game.
  Levels 2 to 32 are recreated by the kind and length of their level
  in a famous platform game, by a script
- [x] Every level ends with a row of 10 white finish blocks at the right,
  that the player can reach
- [x] The levels are stored in Tiled maps, read with the
  [`tiled` crate](https://docs.rs/tiled/latest/tiled/)
- [x] In level design, with Tiled, the tiles show what they will be in the game:
  blocks and pipes are filled in, and the kinds of question blocks look different.
  Enemies are fully filled in, in their own color.
  This tileset for level design is `tileset_design.svg`; the game itself only uses outlines
- [x] Levels are edited with the [Tiled map editor](https://www.mapeditor.org/);
  the game has no level editor

## Music and sound

- [x] The menu has a piece of retro game music that fits the game.
  It plays until the game quits, except when another song plays
- [x] Every level has its own song, which plays when the level starts.
  The mood of the song fits the kind of level: for example,
  slow and in minor under the ground, fast and in minor in castles

## Images and text

- [x] The images are SVG files, with placeholder outlines of the characters
- [x] Every sprite and tile is only an outline, without lines inside it
- [x] Vertical lines are always darker than horizontal lines, in every sprite and tile,
  as vertical lines are more dangerous: these indicate cliffs.
  The steeper a line, the darker
- [x] Different tiles have different colors, to distinguish them
- [x] The lower vertical part of a pipe is a bit darker than its upper part
- [x] All text in the game is only outlines of the letters
- [x] The game and the website use the Ardean font: a font that only shows
  the outer outline of letters. For a letter such as 'A', the triangle inside the 'A' is absent.
  Each letter is drawn as one line that is its outline
  (characters with separate parts, such as 'i', have one outline per part)
- [x] There are no flag and castle sprites: they are not used in this game

## Continuous integration

- [x] A CI script that checks if the build works
- [x] A CI script that checks for 100% code coverage
- [x] A CI script that spellchecks all Markdown files
- [x] A CI script that checks for broken links
- [x] The README on GitHub shows the code coverage with a badge

## Website

- [x] A Zensical website that tells about the game, and shows these requirements
- [x] The website tells the story, and that the game is inspired by the book
  'The Planiverse' by [A. K. Dewdney](https://en.wikipedia.org/wiki/A._K._Dewdney)
- [x] The website has an FAQ page, with the questions:
    - [x] 'Why is the font so big?', answered with 'To make it readable.'
    - [x] 'Which font do you use?', answered with the name of the font
      and a table with all characters of the font
    - [x] 'What is the inspiration for this game?', answered with the book
      'The Planiverse' by A. K. Dewdney
- [x] The website documents that levels are edited with Tiled
- [x] A 'Documentation' page shows the documentation generated from the code, with rustdoc:
  all types, free functions and member functions, also the private ones.
  It is updated by the CI script that builds the website, which runs at every change,
  so also when the code (the `.rs` files) changes
- [x] Screenshots of the game in development, including the menu,
  in `docs/screenshots`, each with the changes that caused it,
  with the most recent at the top
- [x] A 'Sprites' page with a table with the columns 'In-game sprite',
  'Level design sprite' (the tile in Tiled, if any) and 'Description'.
  A sprite and its level design sprite are in the same row.
  Clicking a sprite goes to its file in the GitHub repository
- [x] No image is stored in two places: the CI scripts copy files to the website
- [x] The website has a logo: the player in the Ardean View
- [x] The sprites of the game are part of the website's theme
- [x] A button on the website switches between the Ardean font and a readable font
- [x] The website counts its visitors with GoatCounter, at <https://richelbilderbeek.goatcounter.com>
- [x] The 'Documentation' page shows a class diagram of all structs and enums, per module,
  with how these relate: a type that has another type in it, and a type that implements a trait
  (Rust has no inheritance). It is updated by the CI script that builds the website
- [x] The theme of the website uses the sprites of level design

## Release

- [x] A CI script that builds the game for Linux, Windows and macOS
  when a version tag is pushed, and attaches it to a GitHub release
- [x] Releases `v0.1`, `v0.2`, `v0.3`, `v0.4`, `v0.5` and `v0.6`
- [x] Release `v0.7`
- [x] Release `v0.8`
- [ ] Release `v0.9`
- [x] The version of the game in `Cargo.toml` matches the latest release,
  which the release workflow checks
