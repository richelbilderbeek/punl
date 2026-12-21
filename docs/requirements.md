# Requirements

These are the requirements of Super Ardean Brothers.
A checked box means the requirement is done.
This file is used to communicate about the game:
add, change or remove requirements here.
Requirements that are no longer needed are removed.

## General

- [x] The game is called 'Super Ardean Brothers'
- [x] 'Ardean' is used instead of 'Nsana' everywhere, such as the Ardean View and the Ardean font
- [x] The repository is called `richelbilderbeek/super_ardean_brothers`
- [x] There are two players: Yendred (player 1, in reds) and Drabk (player 2, in greens)
- [ ] The game makes clear somewhere what the story is:
  the player travels over the land of Arde, westwards,
  from Kollosh to Vanizla, on the continent of Ajam Kollosh
- [x] The website tells the story
- [x] The FAQ has the question 'What is the inspiration for this game?',
  answered with the book 'The Planiverse' by A. K. Dewdney
- [x] The sprite of player 1, Yendred, is `player_1.svg`, in reds
- [x] The sprite of player 2, Drabk, is `player_2.svg`, in greens
- [x] The website mentions that the game is inspired by the book 'The Planiverse'
  by [A. K. Dewdney](https://en.wikipedia.org/wiki/A._K._Dewdney)
- [x] A game like a famous platform game, with some twists (the twists are yet to be decided)
- [x] The game and website do not refer to the famous platform game by name:
  use 'a famous platform game' instead
- [x] The walking enemy is called 'walk_enemy'
- [x] Written in Rust, using the Bevy game engine
- [x] The code is at <https://github.com/richelbilderbeek/super_ardean_brothers>
- [x] Developed using test-driven development: write a minimal test first,
  commit, confirm that the code is broken, fix the code,
  confirm that the code works again, then commit and push
- [x] All requirements are kept in `docs/requirements.md`,
  with a checkbox in front of each requirement
- [x] There is no score: it is not relevant to this game
- [x] There are no coins: they are not relevant to this game
- [x] One piece of retro game music that fits the game.
  It starts playing when the game starts and stops when the game quits
- [x] Every level has its own song, which plays when the level starts.
  The mood of the song fits the kind of level: for example,
  slow and in minor under the ground, fast and in minor in castles.
  In the menu, the first song plays
- [x] In the Ardean View, it is visible whether the player is small or big:
  the view of a big player is twice as thick
- [x] There is a key for running: Left Shift, as is most standard for running
  in platform games played with a keyboard. Running is 1.5 times as fast as walking
- [x] The main menu has an item 'Controls'. In the 'Controls' screen,
  the player can set the keys for left, right, up, down, jump (now Space) and run.
  By default, the arrow keys move, Space jumps and Left Shift runs
- [x] All menu screens (the main menu, 'About' and 'Controls') show an Ardean View,
  bigger than the items of the menu. Each has at least one enemy that moves around,
  so that the Ardean View changes. The 'Controls' screen has a pipe with a plant_enemy
  in the bottom right corner
- [x] F1 is the debug key: pressing it enters debug mode, pressing it again
  goes back to normal mode. In debug mode, 'Debug mode' is shown at the
  top-left of the screen
- [x] The game can be played online, on the website.
  A script converts the game to WebAssembly, which Bevy supports

## Ardean View

- [x] The twist of the game is the Ardean View: how the character perceives the world
- [x] The Ardean View is a circle around the character, as big as fits on the screen
- [x] At each angle, the circle shows the color of the outline of the first block
  that the character sees in that direction. The character cannot look behind anything
- [x] The circle and its segments are thick: 20 pixels
- [x] The Ardean View updates when the character moves
- [x] The Ardean View is drawn over the regular view
- [x] The Ardean View shows the lighter color when it sees a horizontal outline,
  and the darker color when it sees a vertical outline
- [x] The Ardean View is the default and only view.
  Only in debug mode is the regular view shown
- [x] The Ardean View also sees enemies, with the same rules as tiles
- [x] Whatever the zoom, the character sees 10 blocks far in all directions in the Ardean View

## Enemies and items

- [x] Enemies have a distinct color, such as blue, purple or magenta
- [x] Enemies consist of vertical and horizontal lines only:
  the walk_enemy has a sprite made of blocks
- [x] Vertical lines are always darker than horizontal lines, in every sprite,
  as vertical lines are more dangerous: these indicate cliffs
  (the opposite of blocks)
- [x] A question block, when bumped from below, does one of four things,
  at the same places in level 1 as in a famous platform game:
    - [x] turn into a regular solid block
    - [x] if the player is small: create a cross
    - [x] if the player is big: create a fire flower
    - [x] create a star
- [x] The first item is a cross: the outline of a cross, of the same size as a block
- [x] Like the player, the cross is colored in alternating reds,
  which move as if the cross is a wheel or a tank track
- [x] The cross moves as the first item does in a famous platform game:
  it moves to the right, turns around at walls and falls down
- [x] When the player touches a cross, the player gets twice as tall
- [x] A 1 second sound effect is played when the player takes a cross and grows
- [x] A sound effect is played when the player jumps on an enemy
- [x] The fire flower, `fire_flower.svg`, is a blocky flower
  with yellow horizontal lines and red vertical lines. It stays put
- [x] A small player cannot take a fire flower
- [x] When a big player touches a fire flower, the player changes again:
  the player stays big, and is drawn solid (filled in), keeping its moving outline.
  No smaller version of the player is drawn inside its sprite.
  Both players have a solid sprite: `player_1_solid.svg` and `player_2_solid.svg`
  In this state:
    - [ ] the player can shoot fire balls (not yet)
    - [x] when the player gets hit, the player becomes big
      (the state after touching a cross)
    - [x] the question blocks that produce crosses or fire flowers, produce fire flowers
    - [x] when the player touches another fire flower, the fire flower disappears,
      and nothing else happens
- [x] When debug mode is turned on (by pressing F1), the zoom becomes the regular zoom
  of a famous platform game: the screen is around 20 blocks wide.
  When debug mode is turned off, the zoom is set back,
  so that the player is half the screen tall
- [x] Wherever debug mode is turned on (in the menu, in the game or elsewhere),
  the game is zoomed out in debug mode
- [x] The first time the menu is shown, the text 'First time? Press F1' flies over it.
  After pressing F1, the text 'Now press Enter to start the game :-)' flies instead
- [x] There are sprites for 13 more enemies, based on the enemies of a famous platform game:
  shell_enemy, beetle_enemy, flying_shell_enemy, plant_enemy, hammer_enemy, cloud_enemy,
  spike_enemy, fish_enemy, squid_enemy, bullet_enemy, lava_ball_enemy, fire_bar_enemy
  and boss_enemy. They are not used yet.
  They are outlines only, made of horizontal and vertical lines,
  with vertical lines darker than horizontal lines, and darker than blocks
- [x] When a brick is bumped from below, it disappears,
  with a sound effect to indicate this
- [x] A player starts with 3 lives
- [x] When 'Start 1 player game' or 'Start 2 player game' is chosen,
  and before every level, the 'Start level' screen is shown for 2 seconds. It is mostly black,
  without music, and shows:
    - [x] which player is playing
    - [x] how many lives the player has left
    - [x] which level, as in a famous platform game:
      world and level within the world, e.g. 2-1 is the fifth level
    - [x] the player's sprite, left of the text
- [x] The level start screen is also shown after a player has died.
  With two players, the other player then plays:
  if player 1 just died, player 2 plays next
- [x] Whenever a player finishes a level and another player has lives left,
  the level start screen is shown for the other player
- [x] When a player without lives left dies, a 'Game Over' screen is shown.
  It shows which player died, and that for this player the game is over,
  and plays 5 seconds of sad music. After 5 seconds, the 'Game Over' screen closes.
  It shows the player's sprite at the bottom-right of the screen
- [x] When the 'Game Over' screen closes and no other player has lives left,
  the game goes back to the main menu.
  Else, the level start screen is shown for the other player
- [x] When the player touches a (moving) star, the star disappears
  and the player becomes invincible for 10 seconds. In those 10 seconds:
    - [x] music plays to indicate the invincibility
    - [x] the player sprite flickers bright to indicate the invincibility
    - [x] whenever the player touches an enemy, the enemy dies,
      with a sound effect to indicate that the invincibility killed it
- [x] When the player touches a star while invincible, the star disappears,
  and the invincibility restarts to last 10 seconds again
- [x] A star moves in a direction (chosen as in a famous platform game:
  to the right, turning around at walls), jumping as it goes
- [x] When a player grows, the player only gets twice as tall,
  and stays equally wide
- [x] The Ardean View also sees fire flowers
- [x] A player can only grow once: when a big player touches a cross, nothing happens
- [x] The Ardean View also sees crosses
- [x] There are two kinds of pipes: empty pipes and pipes with an enemy.
  A pipe with an enemy is made of four tiles, together the same pipe,
  with a hole in the middle of its top, big enough for a plant_enemy without overlap.
  Pipes with an enemy are used in the same places as in a famous platform game:
  not in level 1, and from level 2 on
- [x] The shell_enemy, beetle_enemy, flying_shell_enemy and spike_enemy are in the levels,
  each with a tile to mark where it starts, and behave as in a famous platform game:
    - [x] a shell_enemy walks. Jumped on, it hides in its shell.
      Touching or jumping on a shell kicks it: it slides away fast,
      killing the enemies it touches and hurting the player.
      Jumping on a sliding shell stops it
    - [x] a beetle_enemy behaves as a shell_enemy
    - [x] a flying_shell_enemy hops. Jumped on, it becomes a shell_enemy
    - [x] a spike_enemy walks, and cannot be jumped on
    - [x] they are in the same kinds of places as in a famous platform game:
      level 1 has a shell_enemy before the last stairs
- [x] The fish_enemy, squid_enemy, bullet_enemy, lava_ball_enemy and fire_bar_enemy
  are in the levels, each with a tile to mark where it starts,
  and behave as in a famous platform game:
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
- [x] The hammer_enemy, cloud_enemy and boss_enemy are in the levels,
  each with a tile to mark where it starts, and behave as in a famous platform game:
    - [x] a hammer_enemy moves back and forth, jumps now and then,
      and throws hammers at the player. It can be jumped on
    - [x] a cloud_enemy follows the player high in the air,
      and throws spike_enemies, at most 3 at a time. It can be jumped on
    - [x] a boss_enemy is on the bridge at the end of every castle. It walks back and forth,
      jumps and breathes fire at the player. It cannot be jumped on or killed.
      When the player gets past it, it falls into the pit below its bridge
- [x] Every pipe with an enemy has a plant_enemy, that behaves as in a famous platform game:
  it hides in its pipe for 2 seconds, rises out of it in 1 second, stays up for 1 second,
  then goes back. It does not come out while the player is next to or on its pipe.
  It cannot be jumped on: touching it hurts the player.
  A player that is invincible by a star kills it
- [x] As in a famous platform game, some question blocks give an extra life.
  In level 1 this is the block where the famous platform game hides an extra life.
  An extra life is a blocky heart in greens, `extra_life.svg`,
  that moves like a cross. Touching it gives one more life, with a sound
- [x] The Ardean View also sees extra lives
- [x] The star is a 4-point X shaped star, made of horizontal and
  vertical lines only: the horizontal lines are white, the vertical lines light red
- [x] Items are not shown as images outside of debug mode:
  the Ardean View shows where they are, by the color of its segments
- [x] When a big player touches an enemy, the player becomes small again
  and is invincible for 5 seconds. The player sprite flickers while invincible
- [x] A 1 second sound effect is played when the player is hit, yet invincible

## Dying

- [x] When the player dies, the regular view is shown for 5 seconds,
  with the text 'You died'. Then the level restarts
- [x] When the player dies, a 5 second long song that fits the game and the situation is played

## Finishing

- [x] At the end of level 1, the ground is extended with 10 white finish blocks
- [x] When the player stands on a finish block, a 5 second happy song plays:
  the level has been cleared
- [x] Clearing the last level shows the 'Game Won' screen: it shows that the player
  has beaten the game, and plays a 10 second happy song

## Levels

- [x] The game has 32 levels: one for each level of a famous platform game.
  For levels that have two parts, only the bigger part is used
- [x] Level 1 is similar to level 1-1 of a famous platform game
- [x] The game has 32 levels. All levels can be reached:
  after completing level 1, the game starts level 2, etc.
- [x] Every level ends with a row of 10 finish blocks at the right,
  that the player can reach
- [x] The levels are stored in Tiled maps, read with the
  [`tiled` crate](https://docs.rs/tiled/latest/tiled/)
- [x] Levels are edited with the [Tiled map editor](https://www.mapeditor.org/);
  the game has no level editor
- [x] The player is always in the center of the screen
- [x] The player can move to the left too
- [x] Left of the level there is nothing, so the player falls down when moving there
- [x] F2 zooms in and F3 zooms out
- [x] The outline of the player looks like the continuous track of a tank,
  with alternating colors and one thin line. When the player moves to the right,
  the track rotates clockwise; to the left, counter-clockwise,
  so that the player seems to drive itself
- [x] The colors of the track move smoothly around the player,
  with twice as long parts of one color
- [x] The parts of one color of the track are twice as long again
- [x] When the player moves 10 pixels to the right,
  its outline moves 10 pixels clockwise
- [x] The game is zoomed in so that the player fills half of the screen's height

## Images and text

- [x] The images are SVG files, with placeholder outlines of the characters,
  for all sprites
- [x] All text in the game is only outlines of the letters
- [x] The sprites are simplified to be mostly an outline, with a thicker outline
- [x] Different tiles have different colors, to distinguish them
- [x] Each tile is only an outline, without lines inside it, such as 'brick' and 'hard_block'
- [x] The horizontal outlines of blocks are a bit lighter than their vertical outlines
- [x] The lower vertical part of a pipe is a bit darker than its upper part
- [x] A whole pipe, made of its four tiles, is only an outline
- [x] A font that only shows the outer outline of letters:
  for a letter such as 'A', the triangle inside the 'A' is absent.
  If created, it is called the Ardean font
- [x] Each letter of this font is drawn as one line that is its outline
  (characters with separate parts, such as 'i', have one outline per part)
- [x] This font is used in the game
- [x] This font is used on the website
- [x] There are no flag and castle sprites: they are not used in this game

## Menu

- [x] A menu screen with 'Start 1 player game', 'About' and 'Quit'
- [x] 'Start 1 player game' plays the first level
- [x] Pressing the right arrow or '2' changes 'Start 1 player game' into
  'Start 2 player game'. Pressing the left arrow or '1' changes it back.
  This has no effect yet
- [x] With 'Start 1 player game', the menu shows the sprite of player 1 above the title.
  With 'Start 2 player game', it shows the sprites of both players.
  The sprites are centered horizontally
- [x] 'About' shows information about the game
- [x] 'Quit' quits the game
- [x] In the menu, pressing 'S' starts the game, 'C' shows the Controls screen, 'A' shows the About screen and 'Q' quits the game
- [x] In the menu, Escape also quits the game

## Continuous integration

- [x] A CI script that checks if the build works
- [x] A CI script that checks for 100% code coverage
- [x] A CI script that spellchecks all Markdown files
- [x] A CI script that checks for broken links
- [x] The README on GitHub shows the code coverage with a badge

## Website

- [x] A Zensical website that tells about the game
- [x] The website shows these requirements
- [x] The website uses fonts that are only outlines of the letters
- [x] The website has an FAQ page
- [x] The FAQ has the question 'Why is the font so big?', answered with 'To make it readable.'
- [x] The FAQ has the question 'Which font do you use?',
  answered with the name of the font and a table with all characters of the font
- [x] The website documents that levels are edited with Tiled
- [x] Screenshots of the game in development, including the menu,
  in `docs/screenshots`, each with the changes that caused it
- [x] The 'Screenshots' page shows the most recent screenshots at the top
- [x] A 'Sprites' page with a table with the columns 'Sprite' (showing the sprite),
  'Filename' (the name of the sprite's file, linking to it) and 'Description'
- [x] No image is stored in two places: the CI scripts copy files to the website
- [x] The website has a logo: the player in the Ardean View
- [x] The sprites of the game are part of the website's theme
- [x] A button on the website switches between the Ardean font and a readable font

## Release

- [x] A CI script that builds the game for Linux, Windows and macOS
  when a version tag is pushed, and attaches it to a GitHub release
- [x] A release called `v0.1`
- [x] A release called `v0.2`
- [x] A release called `v0.3`
- [x] A release called `v0.4`
- [x] A release called `v0.5`
- [x] The version of the game in `Cargo.toml` matches the latest release,
  which the release workflow checks
