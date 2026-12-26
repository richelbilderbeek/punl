# Requirements

These are the requirements of Punl: a 2D Journey.
The status of a requirement is 'Done' or 'To do'.
Its proof links to the proof that it is done, or to its GitHub issue.
This file is used to communicate about the game:
add, change or remove requirements here.
Requirements that are no longer needed are removed.

## 1. Requirements

The requirements of these requirements.

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R1.1 | All requirements are kept in [`docs/requirements.md`](https://github.com/richelbilderbeek/punl/blob/main/docs/requirements.md), in a table for each section, with the columns 'ID' (such as `R1.1`), 'Requirement' (its text), 'Status' and 'Proof'. The status is 'Done' or 'To do'. The 'Proof' column links to one or more pieces of proof that the requirement is done: a test in the code, a screenshot or a GitHub issue that has been closed with success. The pieces of proof are numbered, e.g. '1, 2, 3'. The proof for a requirement with the 'To do' status always links to a GitHub issue | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L184) |
| R1.2 | Each requirement has a number, `Ra.b`, where `a` is its section and `b` its place in the section (and `Ra.b.c` for a part of a requirement). Each requirement that is done is tested by one minimal test, of which the documentation says which requirement it tests, such as `/// Tests R1.2: ...` | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L83) |
| R1.3 | The section headings are numbered successively, starting at 1, such as '1. Requirements'. The requirements of a section start with the number of their section, such as `R1.`, and are numbered successively, as are their parts | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L115) |
| R1.4 | When a requirement mentions another section, such as [the 'Start level' screen](#start-level-screen), [the 2D view](#7-the-2d-view) or [the main menu](#main-menu), it links to that section | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1879) |

## 2. General

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R2.1 | The game is called 'Punl: a 2D Journey' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L150) |
| R2.2 | It is a game inspired by the book 'The Planiverse' by A.K. Dewdney | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L1919) |
| R2.3 | The website properly attributes the book as its source of inspiration | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L250) |
| R2.4 | The game is a true 2D platform game, which means that there is no hidden third dimension that keeps, for example, floating blocks in place, nor is there a background possible | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1035) |
| R2.5 | There are two players: Yendred (player 1, in reds) and Drabk (player 2, in greens) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/assets.rs#L771) |
| R2.6 | The game makes clear what the story is, on the screen at the start of a level: the player travels over the land of Arde, eastwards, from Punizla to Vanizla, on the continent of Ajem Kollosh. The levels scroll from left to right: from west to east | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level_start.rs#L595) |
| R2.7 | The game can be played online, on the website. A script converts the game to WebAssembly, which Bevy supports. The home page of the website has the link 'Play online', right after the description of the game, that opens the game on a page of its own, in a new tab. There is no 'Play online' page | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L259) |
| R2.7.1 | In the online game, every level can be played: the levels of the journey, [the tutorial level](#16-tutorial-level) and the levels of the menu screens. As a web browser has no files, these levels are part of the game | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1783) |
| R2.7.2 | In the online game, the music and the sounds are heard. As web browsers only allow sound after the player has pressed a key, clicked or touched the page, the sound starts then | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1277) |
| R2.8 | The game can be played on a regular desktop and a tablet | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1292) |
| R2.9 | The cross is spelled 'cross', without a capital, as it is not a name | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1165) |
| R2.10 | A block that holds an item is a crate: it is never called a power-up block | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1186) |
| R2.11 | In English text, the names of species are written with a capital at each word, e.g. 'Jirri Basla', 'Balat Srar', 'Bes Sallur', 'Bar Prala', 'Mil Dwili' and 'Tahti Neml'. Filenames stay in lowercase. The nsana are written in lowercase, as humans write 'human' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1501) |

## 3. Technical

Requirements about the code of the game.

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R3.1 | The code is at <https://github.com/richelbilderbeek/punl> | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L163) |
| R3.2 | Written in Rust, using the Bevy game engine | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L172) |
| R3.3 | Developed using test-driven development: write a minimal test first, commit, confirm that the code is broken, fix the code, confirm that the code works again, then commit and push | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L178) |
| R3.4 | The game finds its levels wherever it is started from, as it finds its images | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L623) |
| R3.5 | The game builds cleanly: building the game and its tests gives no warnings. The CI script that checks the build fails on a warning | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L538) |
| R3.6 | The game runs without warnings | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/assets.rs#L657) |
| R3.7 | The code follows the style of the Clippy linter, in the pedantic setting. A CI script checks this | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L544) |
| R3.8 | The game uses continuous integration scripts to assure quality. The requirements for the continuous integration scripts can be found in the section 'Continuous integration' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1368) |
| R3.9 | The Rust crate of the game is `punl` | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L156) |

## 4. Game

General requirements for the game.

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R4.1 | The game has two modes: 'Beginner' and 'Expert'. The game starts in Beginner mode | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/flashbang.rs#L312) |
| R4.2 | The game has three types of game: 'Tutorial', '1 player' and '2 players' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu.rs#L1308) |
| R4.3 | The game tracks how much time is spent in a run. Only time in the levels is counted, i.e. from the moment a first key is pressed to the moment the last key is pressed to touch the finish line | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3386) |
| R4.4 | The game supports multiple languages: English, which is the default, and Swedish | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/locale.rs#L175) |
| R4.4.1 | The texts of the game are kept in [Fluent](https://projectfluent.org/) files, `assets/locales/<language>/<name>.ftl`: one folder per language, with the same files. Each line holds a key and its text, and the code only uses the keys. Every key exists in every language | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/locale.rs#L194) |
| R4.4.2 | All texts of the game are in these files, in every language | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/locale.rs#L246), [2](screenshots/2026-12-24_release_0_24/menu_swedish.png) |

## 5. Controls

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R5.1 | By default, the arrow keys move, the up key (the up arrow) makes the player jump and the action key (Space) makes the player do an action | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/controls.rs#L441) |
| R5.1.1 | Holding the action key for three seconds triggers a flashbang | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3691) |
| R5.2 | Escape goes back to [the main menu](#main-menu) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3649) |
| R5.3 | Keys are shown as images of keys, not as words: an arrow key as a key with an arrow on it. This is so in the game (such as on [the 'Options' screen](#options-screen) and in the hints of [the main menu](#main-menu)) and on the website | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/key_text.rs#L282), [2](screenshots/2026-12-24_release_0_24/options.png) |
| R5.4 | In the menu screens and in the game, the control keys are always shown, only as the images of those keys, so that the game can be played well on a tablet: at the bottom left, the left and right keys, next to each other, with the Escape key above these, with some empty vertical space; at the bottom right, the up and down keys, next to each other, with the action key above these, with some empty vertical space. The left, right, up and down keys are at least twice as big as the other keys. The keys do not overlap with [the Ardean View](#6-ardean-view) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2632), [2](screenshots/2026-12-24_release_0_24/playing.png) |
| R5.5 | The controls provide for the game being played on either a regular desktop and a tablet: the symbols of the control keys can be pressed/clicked at all times and do exactly the same as pressing these keys on a keyboard | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2745), [2](screenshots/2026-12-24_release_0_24/playing.png) |
| R5.6 | Whenever a key is active (e.g. the action key is pressed or clicked), this is made visible by highlighting that key | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3731) |
| R5.7 | There is no key for running, i.e. the player character cannot run | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2565) |
| R5.8 | The game can be played with a gamepad, including the menus | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/controls.rs#L649), [2](https://github.com/richelbilderbeek/punl/issues/8) |

## 6. Ardean View

[![The Ardean View](screenshots/2026-12-21_screens/ardean_view.png){ width="384" }](screenshots/2026-12-21_screens/ardean_view.png)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R6.1 | The twist of the game is the Ardean View, which shows the 1D view that a 2D character has of the world | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/ardean_view.rs#L716), [2](images/home_ardean_view.png) |
| R6.2 | The Ardean View is inspired by the book 'The Planiverse' by A.K. Dewdney | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L618) |
| R6.3 | The Ardean View is the only view, unless (1) the player uses a flashbang, or (2) [the 2D view](#7-the-2d-view) is shown in [developer mode](#20-developer-mode) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L1862), [2](images/how_to_play_flashbang.png) |
| R6.4 | The Ardean View is a circle around the character, as big as fits on the screen, drawn over [the 2D view](#7-the-2d-view) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/ardean_view.rs#L664), [2](screenshots/2026-12-24_release_0_24/playing.png) |
| R6.5 | The circle is 20 pixels thick. In the Ardean View, it is visible whether the player has thick skin: the view of a player with thick skin is twice as thick | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/ardean_view.rs#L676), [2](screenshots/2026-12-21_screens/ardean_view.png) |
| R6.6 | At each angle, the circle shows the color of the outline of the first block that the character sees in that direction. The character cannot look behind anything | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/ardean_view.rs#L611), [2](images/how_to_play_ardean_view.png) |
| R6.7 | The Ardean View shows the lighter color when it sees a horizontal outline, and the darker color when it sees a vertical outline | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/ardean_view.rs#L773), [2](images/how_to_play_ardean_view.png) |
| R6.8 | The Ardean View sees the outlines of enemies as they are drawn, at any angle. A slanted line has a color between the lighter and the darker color: the steeper the line, the darker | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/ardean_view.rs#L845), [2](images/how_to_play_ardean_view.png) |
| R6.9 | The Ardean View sees enemies and power-ups too, with the same rules as tiles. Enemies and power-ups are only shown as images in [the 2D view](#7-the-2d-view) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/ardean_view.rs#L792), [2](images/how_to_play_ardean_view.png) |
| R6.10 | The Ardean View updates when the character moves | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/ardean_view.rs#L734) |
| R6.11 | Whatever the zoom, the character sees 13 blocks far in all directions in the Ardean View, so that, in the menu screens, it also sees the enemies in the corners of the room | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/ardean_view.rs#L940) |
| R6.12 | How far the player can see is called 1 Ardean Distance, or 1 AD for short | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/ardean_view.rs#L1078) |

## 7. The 2D View

The 2D view shows the level as it is: the view of a regular 2D platform game.

[![The 2D view](images/two_d_view.png){ width="384" }](images/two_d_view.png)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R7.1 | The 2D view shows the level as a regular 2D platform game would: its blocks, the players, the enemies and the items as their sprites. It is shown in [developer mode](#20-developer-mode) (with F1), after triggering a flashbang, after dying, and while a level is cleared. Otherwise, only [the Ardean View](#6-ardean-view) is shown | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3756), [2](images/two_d_view.png) |
| R7.2 | The 2D view is shown at the zoom in which the screen is around 20 blocks wide. When the 2D view is hidden, the zoom is set back, so that the player is half the screen tall. This is so wherever the 2D view is shown: in the menu, in the game or elsewhere | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L1801), [2](images/two_d_view.png) |

## 8. Sprites

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R8.1 | The images are SVG files, with placeholder outlines of the characters | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/svg.rs#L496), [2](sprites/player_1.svg) |
| R8.2 | For [the Ardean View](#6-ardean-view), every sprite and tile is only an outline, without lines inside it | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/assets.rs#L633), [2](sprites/harmless_walker.svg) |
| R8.2.1 | For [the 2D View](#7-the-2d-view), every sprite in [the Ardean View](#6-ardean-view) has a version with its internals having features as well | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L840), [2](sprites_2d/player_1.svg) |
| R8.3 | Vertical lines are always darker than horizontal lines, in every sprite and tile, as vertical lines are more dangerous: these indicate cliffs. The steeper a line, the darker | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/assets.rs#L604), [2](sprites/aggressive_floater.svg) |
| R8.4 | The players and the power-ups (the cross and the extra life) are original outlines of lines at any angle and curves, darker when steeper, as enemies are. [The Ardean View](#6-ardean-view) sees the outlines of power-ups as they are drawn | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/assets.rs#L803), [2](sprites/cross.svg) |
| R8.5 | As the game is a true 2D game, sprites can never overlap, as there is no third spatial dimension. The exception to this rule is when this rule hurts gameplay too much | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/physics.rs#L567) |
| R8.6 | The shrine of Dahl Radam cannot be walked through, neither by players nor the enemy. Instead, they either bounce against it and/or have to travel over it | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/mobs.rs#L306) |

## 9. The player

[![player_1](sprites/player_1.svg){ width="48" }](sprites/player_1.svg) [![player_2](sprites/player_2.svg){ width="48" }](sprites/player_2.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R9.1 | A player is an nsana: 1 block wide and 2 blocks high, with 2 legs and 4 arms, 2 arms at each side | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3112), [2](sprites/player_1.svg) |
| R9.2 | The game is zoomed in so that the player fills half of the screen's height | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3104), [2](screenshots/2026-12-24_release_0_24/playing.png) |
| R9.3 | The player is always in the center of the screen, and can move left and right | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2961), [2](screenshots/2026-12-24_release_0_24/playing.png) |
| R9.4 | At the start of a level there is an invisible wall, so that neither the player nor enemies can fall off the level at its left side | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2925) |
| R9.5 | The outline of the player looks like the continuous track of a tank, with long parts of alternating colors. When the player moves to the right, the track rotates clockwise; to the left, counter-clockwise, so that the player seems to drive itself. When the player moves 10 pixels to the right, its outline moves 10 pixels clockwise | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2604), [2](sprites/player_1.svg) |
| R9.6 | The player sprite never overlaps with an enemy sprite: the player bounces off an enemy. The only exception is when an enemy stabs the player with a spike | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/walkers.rs#L540) |
| R9.7 | The player can push a walker enemy, by walking against a side of it without a spike. This way, the player can push a walker enemy into a lower area. A walker enemy that falls into quicksand sinks into it, and dies when its head is under the quicksand | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2852) |
| R9.8 | A player starts with 3 lives | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/players.rs#L127) |
| R9.9 | When the player touches an extra life, the player gets one more life, with a sound | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2482) |
| R9.10 | When the player touches a cross, the player gets thick skin, with a 1 second sound effect: its sprite keeps the same size, but its outline is twice as thick. A player can only get thick skin once | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2523) |
| R9.11 | When a player with thick skin is hit, the player loses its thick skin and is invincible for 5 seconds, with a 1 second sound effect. The player sprite flickers while invincible | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3335) |
| R9.12 | When a player finishes a level with thick skin, the player starts the next level with thick skin too | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2824) |
| R9.13 | Like all nsana, the main character too ducks for other characters to pass: when the player walks west into an nsana, the player lies down, two blocks wide and one block high, and the nsana walks east over it. When the main character ducks, all it can do is wait or use a flashbang. When the nsana has passed, the main character stands up again | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/nsana.rs#L375) |
| R9.14 | The player can hold a balloon with 1 arm, as in the 'Opening sequence' [![player_1_balloon](sprites/player_1_balloon.svg){ width="24" }](sprites/player_1_balloon.svg) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L732) |

## 10. Blocks

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R10.1 | Different tiles have different colors, to distinguish them, apart from the crates of the second kind, of which the contents are a surprise | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/assets.rs#L580) |

### Crates

A crate is left there by the inhabitants of Arde. What is inside is a surprise until it is opened.

[![question_up](sprites/tiles/question_up.svg){ width="48" }](sprites/tiles/question_up.svg) [![question_up](sprites/design_tiles/question_up.svg){ width="48" }](sprites/design_tiles/question_up.svg) [![power_up_block_up](sprites/design_tiles/power_up_block_up.svg){ width="48" }](sprites/design_tiles/power_up_block_up.svg) [![extra_life_block_up](sprites/design_tiles/extra_life_block_up.svg){ width="48" }](sprites/design_tiles/extra_life_block_up.svg) [![flashbang_block_up](sprites/design_tiles/flashbang_block_up.svg){ width="48" }](sprites/design_tiles/flashbang_block_up.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R10.2 | A crate is in the ground. The player opens it by standing on it and pressing Down, after which it turns into a ground block, and its item appears above it. Jumping does not open it. A crate does one of these things: | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2298) |
| R10.2.1 | turn into a ground block, without an item | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2383) |
| R10.2.2 | create a cross | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2391) |
| R10.2.3 | create an extra life | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2399) |
| R10.2.4 | create a flashbang. Its tile is `flashbang_block_up`, see 'Flashbang' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2406) |
| R10.2.5 | every level has crates in its ground, among which crates that do each of these things. Their tiles are `question_up`, `power_up_block_up`, `extra_life_block_up` and `flashbang_block_up` | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1191) |
| R10.2.6 | a crate only shows a line at its top: a simple horizontal dark-yellow line, one block wide. The rest of it is in the ground, hidden from [the 2D view](#7-the-2d-view). It always has a regular ground block at its left and at its right | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1110) |
| R10.2.7 | all crates look the same: what is inside a crate is a surprise to the player until opening it | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1085) |
| R10.2.8 | a crate that creates a cross is not opened when the player already has thick skin. It can be opened once the player has lost its thick skin | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2430) |

### Quicksand

[![quicksand](sprites/tiles/quicksand.svg){ width="48" }](sprites/tiles/quicksand.svg) [![quicksand](sprites/design_tiles/quicksand.svg){ width="48" }](sprites/design_tiles/quicksand.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R10.3 | Instead of pits, a level has patches of quicksand, two blocks deep, under a firm-looking crust. Unlike lava, quicksand does not kill the player that touches it: the player sinks slowly into it and cannot jump out of it. The player dies when its head is under the quicksand | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1366) |
| R10.3.1 | Due to the way quicksand comes to be, from water that is trapped in a hollow, quicksand is at the same height as the regular ground blocks around it | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1393), [2](screenshots/2026-12-25_release_0_28/quicksand.png) |
| R10.3.2 | The sprite of quicksand reflects quicksand in a 2D world: only its top line is visible. The top line is not perfectly straight, but has a subtle wobble, due to the nature of quicksand | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/assets.rs#L1059), [2](sprites/tiles/quicksand.svg) |

### Water

[![water](sprites/tiles/water.svg){ width="48" }](sprites/tiles/water.svg) [![water](sprites/design_tiles/water.svg){ width="48" }](sprites/design_tiles/water.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R10.4 | Some lower areas hold water instead of quicksand. The player can walk through water | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1427) |

### Edges of lower areas

[![pit_edge](sprites/tiles/pit_edge.svg){ width="48" }](sprites/tiles/pit_edge.svg) [![pit_edge](sprites/design_tiles/pit_edge.svg){ width="48" }](sprites/design_tiles/pit_edge.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R10.5 | The ground blocks at the edges of a lower area are `pit_edge` blocks: these look the same as regular ground blocks, but a walker enemy turns around at the edge of a `pit_edge` block, instead of walking into the lower area. Walker enemies do walk down stairs | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1443) |

### Ground

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R10.6 | The ground is shown as its outline only, not its insides: a ground block shows a line only at its sides where there is no ground next to it. For example, a ground block with ground at its left, right and below shows only a line at its top. The sides of the level and what is below the level count as ground | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/assets.rs#L464), [2](images/two_d_view.png) |
| R10.6.1 | The horizontal lines of the ground are white, its vertical lines are grey | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1235), [2](images/two_d_view.png) |
| R10.7 | There are ground blocks and brick blocks that serve as the main blocks for the player to walk on | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1260) |
| R10.7.1 | A brick block is identical to a ground block, except that it is red | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1278), [2](screenshots/2026-12-23_release_0_22/dam.png) |
| R10.7.2 | Brick blocks are only used in levels 4 and 6, where the player enters and leaves the flat part of the mountain. These are the remnants of a dam that the citizens of each side tried to build, which has been knocked over: there are many bricks that the player walks over where the slope goes over into the flat part | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1312), [2](screenshots/2026-12-23_release_0_22/dam.png) |
| R10.8 | There are no blocks that float in the air | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1066) |

### Houses

[![closed_door_stairs](sprites/tiles/closed_door_stairs.svg){ width="48" }](sprites/tiles/closed_door_stairs.svg) [![closed_door](sprites/tiles/closed_door.svg){ width="48" }](sprites/tiles/closed_door.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R10.9 | A closed door marks a house, under the ground. It lies in the ground and is two blocks wide: a horizontal stairs (`closed_door_stairs`) and the closed door itself (`closed_door`), both white, with a regular ground block at its left and at its right. It has no line at its top, so that it does not look as if there is ground on top of it. The player can walk over it | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1618), [2](screenshots/2026-12-23_release_0_20/closed_doors.png) |
| R10.9.1 | the first and the last level are in cities, and have at least 10 closed doors. The second and the one-but-last level have 5 closed doors | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1676) |
| R10.9.2 | the left half of a closed door, `closed_door_stairs`, is a swing stairs: it looks like a stairs of at least 3 steps, swung flat: as a stairs going up to the door, rotated 45 degrees clockwise, so that the staircase is horizontal. The right half, `closed_door`, is the door, between the swing stairs and the ground | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1569), [2](screenshots/2026-12-23_release_0_20/closed_doors.png) |
| R10.10 | Levels 1, 4 and 7 each have one key of a house, in a crate in the ground. Other levels have none | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/houses.rs#L422) |
| R10.11 | A player that opens a key crate gets its key, and keeps it when dying. Each level gives a player only one key | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/houses.rs#L437) |
| R10.12 | With a key, [the 2D view](#7-the-2d-view) shows the houses below the closed doors. Without a key, it does not | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/houses.rs#L463) |
| R10.13 | A house is a staircase above a room of 3 blocks high. Houses are 4, 7 or 11 blocks wide, and never overlap | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/houses.rs#L484) |
| R10.14 | With 3 keys, a player enters a house by standing on its door and pressing Down. The game then shows [the 2D view](#7-the-2d-view) and waits. After 6 seconds, the player is out again. With fewer keys, the player cannot enter | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/houses.rs#L510) |
| R10.15 | The first house that a player enters in a level gives an extra life. Other houses, and a house entered before, tell a story about Arde | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/houses.rs#L545) |
| R10.16 | A house never overlaps with anything else below ground, such as quicksand, water, a pit or a plant: around its room is only ground. A house that would, is smaller or deeper, with a longer staircase | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/houses.rs#L565) |
| R10.17 | When a player finds a key, the sound of a key turning in a lock is played. A crate that gives no new key makes no such sound | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/houses.rs#L622) |
| R10.18 | A city house, 11 blocks wide, is only below ground where there is a city: in the city levels, levels 1, 4, 8 and 9. Elsewhere, houses are small or family houses | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/houses.rs#L604) |


## 11. Power-ups

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R11.1 | Power-ups are never shown on-screen. There are three types of power-ups: crosses, flashbangs and extra lives | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2355) |

### The cross

[![cross](sprites/cross.svg){ width="48" }](sprites/cross.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R11.2 | Like the player, the cross is colored in alternating reds. The cross does not move | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2117), [2](sprites/cross.svg) |
| R11.3 | The cross, [`cross.svg`](https://github.com/richelbilderbeek/punl/blob/main/assets/sprites/cross.svg), is the outline of a cross: a vertical and a horizontal bar that cross in the middle, of the same size as a block | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/assets.rs#L875), [2](sprites/cross.svg) |

### Extra life

[![extra_life](sprites/extra_life.svg){ width="48" }](sprites/extra_life.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R11.4 | The extra life, [`extra_life.svg`](https://github.com/richelbilderbeek/punl/blob/main/assets/sprites/extra_life.svg), is a heart in greens, that is stationary | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2465), [2](sprites/extra_life.svg) |

### Flashbang

[![flashbang](sprites/flashbang.svg){ width="48" }](sprites/flashbang.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R11.5 | In Beginner mode, a player starts with 3 flashbangs. In Expert mode, the player has no flashbangs and cannot pick up flashbangs | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/flashbang.rs#L320) |
| R11.6 | A crate with a flashbang creates a flashbang. A player in Beginner mode that touches a flashbang gets one more flashbang. Each level has 2 crates with a flashbang, of the second kind, in its ground | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/flashbang.rs#L353) |
| R11.6.1 | In Expert mode, crates with a flashbang are not opened | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2445) |
| R11.7 | A flashbang is triggered by holding the action key for 3 seconds, in the game and in any menu. When a flashbang is triggered, [the 2D view](#7-the-2d-view) is shown for 5 seconds, after which it fades out gradually, in 5 seconds. Triggering a flashbang uses it up. A player without flashbangs cannot trigger a flashbang | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/flashbang.rs#L403) |
| R11.7.1 | when a flashbang is triggered, a sound is played and the screen flashes white, after which [the 2D view](#7-the-2d-view) is shown | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/flashbang.rs#L472), [2](screenshots/2026-12-23_release_0_21/flashbang.png) |
| R11.7.2 | a flashbang can also be triggered in [the 'About' screen](#about-screen), as in [the main menu](#main-menu) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/flashbang.rs#L504) |

## 12. Enemies

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R12.1 | Every enemy is an outline of lines at any angle and curves. | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/assets.rs#L919), [2](sprites/aggressive_walker.svg) |
| R12.2 | A sound effect is played when the player jumps on an enemy | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3138) |
| R12.3 | The outline of an enemy that walks (not one that flies, floats or swims) moves like the player's track: clockwise when it goes right, counter-clockwise when it goes left | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemies.rs#L776) |
| R12.4 | There are 20 enemies each with a unique combination of features | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L819) |
| R12.5 | Sprites never overlap: enemies cannot walk through blocks, enemies nor power-ups. When an enemy walks into a block, it turns around: | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/bounce.rs#L168) |
| R12.5.1 | an enemy that bumps into a power-up bounces back | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/bounce.rs#L188) |
| R12.5.2 | when a walker enemy bumps into a bouncing enemy, the walker enemy turns around. Their sprites do not overlap | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/bounce.rs#L220) |
| R12.5.3 | walker enemies that meet do not bounce back from each other. As is the custom of Arde, one walker lies down and the other walks over it: the stronger walker, with more spikes, lies down to let the weaker pass. When both are equally strong, the walker going down (towards the edges of the continent, where it is lower) lies down, as the walker going up already has the tougher walk. When the other has passed, the walker that lay down stands up again | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/walkers.rs#L634) |
| R12.5.4 | whenever a compartment with a spike is touched by the player, for 500 ms, a spike is drawn that extrudes from that compartment. This is one of the few exceptions where sprites may overlap: when the player and a spike overlap, it is clear that the player is hurt | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/spikes.rs#L296), [2](sprites/spike_up.svg) |
| R12.5.5 | a spike unfolds as in the physiology of [issue #1](https://github.com/richelbilderbeek/punl/issues/1): first muscles pull the red shell of the compartment open, then purple muscles push out the folded, zigzag spike until it is straight, after which the spike folds back again | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/spikes.rs#L365) |
| R12.6 | Each level introduces two or more new types of enemy, as in Table 1. Level 4, the first on Dahl Radam, introduces the bes_sallur. A level has no enemies of a type that a later level introduces. A plant_enemy is in its block in the ground | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L904) |
| R12.7 | In each level, at least 1 in 4 enemies is of a newly introduced type | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L924) |
| R12.8 | The number of enemies goes up by 1 per level: level 1 has 6 enemies, level 2 has 7 enemies, etc. | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L936) |
| R12.8.1 | a level never has more than 2 walker enemies per 40 horizontal blocks | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L963) |
| R12.8.2 | a level never has more than 1 floating enemy per 60 horizontal blocks | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L979) |
| R12.8.3 | a level never has more than 1 bouncing enemy per 40 horizontal blocks | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L991) |
| R12.9 | The requirements and the documentation of the code show which enemies are introduced at which level, in 'Table 1: which enemies are introduced at which level', with the columns 'Level', 'Enemy name' (linking to the sprite) and 'Enemy sprite' (linking to the sprite). For levels that introduce more new enemies, all are shown | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L672) |

Table 1: which enemies are introduced at which level

| Level | Enemy name | Enemy sprite |
|-------|------------|--------------|
| 1 | [Harmless walker](sprites/harmless_walker.svg), [Plant enemy](sprites/plant_enemy.svg) | [<img src="sprites/harmless_walker.svg" alt="harmless_walker" width="48">](sprites/harmless_walker.svg) [<img src="sprites/plant_enemy.svg" alt="plant_enemy" width="48">](sprites/plant_enemy.svg) |
| 2 | [Harmless floater](sprites/harmless_floater.svg), [Forward walker](sprites/forward_walker.svg) | [<img src="sprites/harmless_floater.svg" alt="harmless_floater" width="48">](sprites/harmless_floater.svg) [<img src="sprites/forward_walker.svg" alt="forward_walker" width="48">](sprites/forward_walker.svg) |
| 3 | [Harmless bouncer](sprites/harmless_bouncer.svg), [Forward floater](sprites/forward_floater.svg), [Tahti Neml](sprites/tahti_neml.svg) | [<img src="sprites/harmless_bouncer.svg" alt="harmless_bouncer" width="48">](sprites/harmless_bouncer.svg) [<img src="sprites/forward_floater.svg" alt="forward_floater" width="48">](sprites/forward_floater.svg) [<img src="sprites/tahti_neml.svg" alt="tahti_neml" width="48">](sprites/tahti_neml.svg) |
| 4 | [Bes Sallur](sprites/bes_sallur.svg), [Forward bouncer](sprites/forward_bouncer.svg) | [<img src="sprites/bes_sallur.svg" alt="bes_sallur" width="48">](sprites/bes_sallur.svg) [<img src="sprites/forward_bouncer.svg" alt="forward_bouncer" width="48">](sprites/forward_bouncer.svg) |
| 5 | [Balat Srar](sprites/balat_srar.svg), [Horizontal walker](sprites/horizontal_walker.svg) | [<img src="sprites/balat_srar.svg" alt="balat_srar" width="48">](sprites/balat_srar.svg) [<img src="sprites/horizontal_walker.svg" alt="horizontal_walker" width="48">](sprites/horizontal_walker.svg) |
| 6 | [Downward floater](sprites/downward_floater.svg), [Downward bouncer](sprites/downward_bouncer.svg), [Mil Dwili](sprites/mil_dwili.svg) | [<img src="sprites/downward_floater.svg" alt="downward_floater" width="48">](sprites/downward_floater.svg) [<img src="sprites/downward_bouncer.svg" alt="downward_bouncer" width="48">](sprites/downward_bouncer.svg) [<img src="sprites/mil_dwili.svg" alt="mil_dwili" width="48">](sprites/mil_dwili.svg) |
| 7 | [Upwards walker](sprites/upwards_walker.svg), [Upwards floater](sprites/upwards_floater.svg) | [<img src="sprites/upwards_walker.svg" alt="upwards_walker" width="48">](sprites/upwards_walker.svg) [<img src="sprites/upwards_floater.svg" alt="upwards_floater" width="48">](sprites/upwards_floater.svg) |
| 8 | [Upwards bouncer](sprites/upwards_bouncer.svg), [Aggressive walker](sprites/aggressive_walker.svg) | [<img src="sprites/upwards_bouncer.svg" alt="upwards_bouncer" width="48">](sprites/upwards_bouncer.svg) [<img src="sprites/aggressive_walker.svg" alt="aggressive_walker" width="48">](sprites/aggressive_walker.svg) |
| 9 | [Aggressive floater](sprites/aggressive_floater.svg), [Aggressive bouncer](sprites/aggressive_bouncer.svg) | [<img src="sprites/aggressive_floater.svg" alt="aggressive_floater" width="48">](sprites/aggressive_floater.svg) [<img src="sprites/aggressive_bouncer.svg" alt="aggressive_bouncer" width="48">](sprites/aggressive_bouncer.svg) |

### Walker enemies

[![harmless_walker](sprites/harmless_walker.svg){ width="48" }](sprites/harmless_walker.svg) [![forward_walker](sprites/forward_walker.svg){ width="48" }](sprites/forward_walker.svg) [![horizontal_walker](sprites/horizontal_walker.svg){ width="48" }](sprites/horizontal_walker.svg) [![upwards_walker](sprites/upwards_walker.svg){ width="48" }](sprites/upwards_walker.svg) [![aggressive_walker](sprites/aggressive_walker.svg){ width="48" }](sprites/aggressive_walker.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R12.10 | There are 5 types of walker enemies. A walker enemy walks | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/walkers.rs#L316) |
| R12.10.1 | all walker enemies look like half a circle, half a block high and one block wide, with the flat side at their bottom | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/walkers.rs#L335), [2](sprites/aggressive_walker.svg) |
| R12.10.2 | a walker enemy has three compartments, like 3 pie pieces over the half circle: one at its back, one in its center and one at its front. Each compartment has a spike, or not. The outside of a compartment with a spike is red, the outside of a compartment without a spike is green. A walker enemy stabs with its spikes: a spike at the back or front stabs horizontally, a spike in the center stabs upwards. The player that touches a spike is hurt. A walker enemy that does not stab upwards can be jumped on | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/walkers.rs#L366), [2](sprites/aggressive_walker.svg) |
| R12.10.3 | all red parts of a walker enemy are of the same red, not lighter or darker | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/walkers.rs#L436), [2](sprites/aggressive_walker.svg) |
| R12.11 | The types of walker enemies, by their spikes: | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/walkers.rs#L514) |
| R12.11.1 | the harmless_walker has no spikes. It does not harm the player | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/walkers.rs#L530), [2](sprites/harmless_walker.svg) |
| R12.11.2 | the forward_walker only has a spike at its front, that stabs forwards | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/walkers.rs#L666), [2](sprites/forward_walker.svg) |
| R12.11.3 | the horizontal_walker has a spike at its front and back, and stabs in both horizontal directions | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/walkers.rs#L675), [2](sprites/horizontal_walker.svg) |
| R12.11.4 | the upwards_walker only has a spike in its center, that stabs upwards | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/walkers.rs#L685), [2](sprites/upwards_walker.svg) |
| R12.11.5 | the aggressive_walker has all three spikes, and stabs horizontally and upwards | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/walkers.rs#L694), [2](sprites/aggressive_walker.svg) |
| R12.11.6 | the aggressive_walker has a red underside | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/walkers.rs#L449), [2](sprites/aggressive_walker.svg) |

### plant_enemy

[![plant_enemy](sprites/plant_enemy.svg){ width="48" }](sprites/plant_enemy.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R12.12 | A plant enemy is always visible, also when it hides in the ground | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2178), [2](screenshots/2026-12-23_release_0_20/cactus.png) |
| R12.13 | A plant enemy lives in a `plant_enemy` block in the ground, between two regular ground blocks. There are no pipes. It hides in the ground for 2 seconds, rises out of it in 1 second, stays up for 1 second, then goes back. It does not come out while the player is next to or on its block. It cannot be jumped on | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/plant_enemy.rs#L144) |
| R12.13.1 | the outline of a plant_enemy never overlaps with its surroundings: the vertical lines of its block in the ground are at the sides of that block | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/plant_enemy.rs#L190) |
| R12.13.2 | a plant_enemy that comes out of the ground never overlaps with an enemy: an enemy on top of it is pushed upwards by the plant | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2234) |
| R12.13.3 | an enemy that walks into a plant_enemy turns around | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2254) |
| R12.13.4 | a plant_enemy is 1 block wide and 2 blocks high, and looks like a cactus on a short stem, that is mostly spiky | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/plant_enemy.rs#L228), [2](sprites/plant_enemy.svg) |

### Balat Srar

[![balat_srar](sprites/balat_srar.svg){ width="48" }](sprites/balat_srar.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R12.14 | A Balat Srar is an animal in a shell that lives at the bottom of the sea, as in the book: it lies still on the bottom of the water of a lower area. As in the book, it looks like a long leaf, lying down: two blocks wide and one block high. It is a neutral mob: when the player touches it, nothing happens. As with nearly everything in a 2D world, the sprites of the player and a Balat Srar never overlap | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemies.rs#L837), [2](screenshots/2026-12-23_release_0_20/balat_srar.png) |
| R12.14.1 | a Balat Srar is completely submerged in water: it lies on the bottom of a lower area with water, which is three blocks deep | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemies.rs#L885), [2](screenshots/2026-12-23_release_0_20/balat_srar.png) |
| R12.14.2 | the first time the player touches a Balat Srar, the player gets energy: the player walks 50% faster for 30 seconds. A Balat Srar gives its energy once | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemies.rs#L1320) |
| R12.14.3 | when a Balat Srar gives its energy, it also triggers a flashbang: [the 2D view](#7-the-2d-view) is shown for 30 seconds, of which it fades out in the last 5 seconds. This does not use up a flashbang of the player. In Expert mode, there is no flashbang | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemies.rs#L1344) |

### Floating enemies

[![harmless_floater](sprites/harmless_floater.svg){ width="48" }](sprites/harmless_floater.svg) [![forward_floater](sprites/forward_floater.svg){ width="48" }](sprites/forward_floater.svg) [![downward_floater](sprites/downward_floater.svg){ width="48" }](sprites/downward_floater.svg) [![upwards_floater](sprites/upwards_floater.svg){ width="48" }](sprites/upwards_floater.svg) [![aggressive_floater](sprites/aggressive_floater.svg){ width="48" }](sprites/aggressive_floater.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R12.15 | There are 5 types of floating enemies. A floating enemy floats through the air, as a squid swims: it sinks slowly, then darts up towards the player. Its front is at the side of the player | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemies.rs#L795) |
| R12.15.1 | all floating enemies look like a circle, one block wide | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/floating.rs#L170), [2](sprites/aggressive_floater.svg) |
| R12.15.2 | a floating enemy has 4 compartments, like 4 pie pieces of the circle: at its top, front, bottom and back. Each compartment has a spike, or not. The outside of a compartment with a spike is magenta, the outside of a compartment without a spike is green. The player that touches a compartment with a spike is hurt. The player that jumps on a compartment without a spike kills the floating enemy | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/floating.rs#L186), [2](sprites/aggressive_floater.svg) |
| R12.15.3 | the harmless_floater has no spikes. It does not harm the player. It is completely green | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/floating.rs#L234), [2](sprites/harmless_floater.svg) |
| R12.15.4 | the forward_floater only has a spike at its front, that stabs forwards | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/floating.rs#L247), [2](sprites/forward_floater.svg) |
| R12.15.5 | the downward_floater only has a spike at its bottom, that stabs downwards | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/floating.rs#L256), [2](sprites/downward_floater.svg) |
| R12.15.6 | the upwards_floater only has a spike at its top, that stabs upwards | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/floating.rs#L265), [2](sprites/upwards_floater.svg) |
| R12.15.7 | the aggressive_floater has all four spikes, and stabs in all horizontal and vertical directions | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/floating.rs#L274), [2](sprites/aggressive_floater.svg) |
| R12.15.8 | a floating enemy always has at least 1 empty block under it: it does not sink lower than that | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemies.rs#L1172) |

### Bouncing enemies

[![harmless_bouncer](sprites/harmless_bouncer.svg){ width="48" }](sprites/harmless_bouncer.svg) [![forward_bouncer](sprites/forward_bouncer.svg){ width="48" }](sprites/forward_bouncer.svg) [![downward_bouncer](sprites/downward_bouncer.svg){ width="48" }](sprites/downward_bouncer.svg) [![upwards_bouncer](sprites/upwards_bouncer.svg){ width="48" }](sprites/upwards_bouncer.svg) [![aggressive_bouncer](sprites/aggressive_bouncer.svg){ width="48" }](sprites/aggressive_bouncer.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R12.16 | There are 5 types of bouncing enemies. A bouncing enemy does not walk: it stays where it is, and jumps up 3 blocks high, again and again. Its front is at the side of the player | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemies.rs#L1193) |
| R12.16.1 | all bouncing enemies look like half an ellipse, with the flat side at the bottom, one block wide and one block high | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/bouncing.rs#L199), [2](sprites/aggressive_bouncer.svg) |
| R12.16.2 | a bouncing enemy has 4 compartments, as a floating enemy: at its top, front, bottom (its flat side) and back. The outside of a compartment with a spike is magenta, the outside of a compartment without a spike is green. The player that touches a compartment with a spike is hurt. The player that jumps on a compartment without a spike kills the bouncing enemy | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/bouncing.rs#L228), [2](sprites/aggressive_bouncer.svg) |
| R12.16.3 | the harmless_bouncer has no spikes. It does not harm the player. It is completely green | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/bouncing.rs#L282), [2](sprites/harmless_bouncer.svg) |
| R12.16.4 | the forward_bouncer only has a spike at its front, that stabs forwards | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/bouncing.rs#L295), [2](sprites/forward_bouncer.svg) |
| R12.16.5 | the downward_bouncer only has a spike at its bottom, that stabs downwards | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/bouncing.rs#L304), [2](sprites/downward_bouncer.svg) |
| R12.16.6 | the upwards_bouncer only has a spike at its top, that stabs upwards | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/bouncing.rs#L313), [2](sprites/upwards_bouncer.svg) |
| R12.16.7 | the aggressive_bouncer has all four spikes, and stabs in all horizontal and vertical directions | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/bouncing.rs#L322), [2](sprites/aggressive_bouncer.svg) |

### Bes Sallur

[![bes_sallur](sprites/bes_sallur.svg){ width="192" }](sprites/bes_sallur.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R12.17 | A Bes Sallur is a dangerous snake, with a head of one block and a body of five blocks, that lives on Dahl Radam, as in the book: levels 4 to 6 each have 2 of these. It hides under loose gravel: it lies horizontally in a pit of 6 blocks wide and 1 block deep, under the ground, so that the player can walk over it without seeing it | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L772), [2](screenshots/2026-12-23_release_0_23/bes_sallur.png) |
| R12.17.1 | when the player walks over its pit, a Bes Sallur bursts up out of the ground, to trap the player between its head and its tail, as in the book: after 0.3 seconds, it rises until it lies on top of the ground. Touching it hurts the player. After 3 seconds, it slides back under the ground | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemies.rs#L1111), [2](images/arde_rain.png) |
| R12.17.2 | The Bes Sallur hunting animation does not pass/teleport through ground blocks: the loose gravel above its pit opens while it is up, and closes when it is back under the ground | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemies.rs#L1070) |

### nsana

[![nsana](sprites/nsana.svg){ width="24" }](sprites/nsana.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R12.18 | Besides the players, there are other nsana in the game: neutral mobs, that have the same outline as the player, as the player is an nsana too, but in blues. Every level has 1 nsana, apart from the city levels, levels 4 and 8, which have 5. An nsana starts walking to the west | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1756), [2](screenshots/2026-12-23_release_0_23/nsana.png) |
| R12.18.1 | When the player meets an nsana, they pass each other following the rules of nsana culture, as in Punizla in the book: the one traveling east walks over the one traveling west, who lies down. When the player walks east into an nsana, the nsana lies down, two blocks wide and one block high, and the player walks over it. When the player has passed, the nsana stands up again. When the player walks west into an nsana, the player ducks, see R9.13 | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/nsana.rs#L327) |
| R12.18.2 | nsana walk forward until they reach an obstacle or the edge of a pit, after which they turn around | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/nsana.rs#L282) |

### Bar Prala

[![bar_prala](sprites/bar_prala.svg){ width="48" }](sprites/bar_prala.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R12.19 | A Bar Prala is a mushroom: a neutral mob that is stationary. Players and enemies bounce off it | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/mobs.rs#L250), [2](screenshots/2026-12-23_release_0_23/bar_prala.png) |
| R12.19.1 | a Bar Prala is only found far away from the cities: level 5, the middle level, has 3 of these, the other levels have none | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/mobs.rs#L364) |

### Jirri Basla

[![jirri_basla](sprites/jirri_basla.svg){ width="96" }](sprites/jirri_basla.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R12.20 | A Jirri Basla is a crop: a neutral mob that is stationary, three blocks wide. Players and enemies walk on top of it | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/mobs.rs#L374), [2](screenshots/2026-12-23_release_0_23/jirri_basla.png) |
| R12.20.1 | Jirri Basla grow in the levels adjacent to the cities, levels 3 and 7, in a crop field of 9 that are all on the same height. The other levels have none | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/mobs.rs#L431), [2](screenshots/2026-12-23_release_0_23/jirri_basla.png) |
| R12.20.2 | Similar to most sprites, a player or enemy sprite never overlaps with a Jirri Basla sprite | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/mobs.rs#L259) |

### Mil Dwili

[![mil_dwili](sprites/mil_dwili.svg){ width="48" }](sprites/mil_dwili.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R12.21 | A Mil Dwili is an enemy that floats in the many water pits of Arde. It is 2 blocks wide and 3 blocks high | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemies.rs#L931), [2](screenshots/2026-12-25_zoom_and_dev_mode/dev_mode.png) |
| R12.21.1 | The water pits in which a Mil Dwili floats are 6 blocks wide and 5 blocks high. Level 6 introduces the Mil Dwili | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemies.rs#L951), [2](screenshots/2026-12-24_release_0_24/mil_dwili.png) |
| R12.21.2 | When the player is under a Mil Dwili, the Mil Dwili extends its arms and kills the player at once, even when the player has thick skin | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemies.rs#L1014), [2](sprites/mil_dwili_striking.svg) |
| R12.21.3 | The Mil Dwili must be visible by the player from land. This means that it must be a bit higher than the water level. The player can bounce on the upper part of the Mil Dwili | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemies.rs#L985), [2](screenshots/2026-12-25_release_0_25/mil_dwili_above_water.png) |

### Tahti Neml

[![tahti_neml](sprites/tahti_neml.svg){ width="24" }](sprites/tahti_neml.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R12.22 | A Tahti Neml is an enemy: a small creature that burrows through the ground, as in the book. It is 0.25 by 0.25 blocks. As it burrows, its sprite may overlap with ground blocks | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tahti_neml.rs#L208), [2](sprites/tahti_neml.svg) |
| R12.22.1 | When a Tahti Neml moves through the upper layer of the ground, the ground above it shakes | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tahti_neml.rs#L230) |
| R12.22.2 | When the player moves on shaking ground, the Tahti Neml digs up and tries to attack the player | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tahti_neml.rs#L256) |
| R12.22.3 | When a Tahti Neml touches the player, it injects poison into the player: the player is 50% slower for 30 seconds | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tahti_neml.rs#L279) |
| R12.22.4 | As the short-tailed shrew on Earth, which it is most similar to, the Tahti Neml mostly lives in the cities, in levels 4 and 8, and a few live in the other levels. Level 3 introduces the Tahti Neml | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tahti_neml.rs#L326) |

### Zar Hyet

[![zar_hyet](sprites/zar_hyet.svg){ width="24" }](sprites/zar_hyet.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R12.23 | A Zar Hyet is a neutral mob with the size of a roundworm: about 0.2 blocks wide and 0.01 blocks high | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/zar_hyet.rs#L117) |
| R12.23.1 | Like the roundworm on Earth, a Zar Hyet walks the ground in levels with rain | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/zar_hyet.rs#L134) |
| R12.23.2 | Most Zar Hyet are found close to the fields of Jirri Basla | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/zar_hyet.rs#L173) |
| R12.23.3 | Players and enemies walk over a Zar Hyet | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/zar_hyet.rs#L191) |

### Ilma Kabosh

[![ilma_kabosh](sprites/ilma_kabosh.svg){ width="24" }](sprites/ilma_kabosh.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R12.24 | An Ilma Kabosh is 0.5 blocks wide and 0.25 blocks high | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L689) |

### Kobor Hoot

[![kobor_hoot](sprites/kobor_hoot.svg){ width="24" }](sprites/kobor_hoot.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R12.25 | A Kobor Hoot is 0.25 x 0.25 blocks big | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L616) |

### Ara Hoot

[![ara_hoot](sprites/ara_hoot.svg){ width="24" }](sprites/ara_hoot.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R12.26 | An Ara Hoot is 0.25 x 0.25 blocks big | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L626) |

### Ra Nifid

[![ra_nifid](sprites/ra_nifid.svg){ width="24" }](sprites/ra_nifid.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R12.27 | A Ra Nifid is a neutral mob that does not harm the player | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/mobs.rs#L313) |
| R12.27.1 | Ra Nifid are present in the levels outside of the cities | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/mobs.rs#L319) |
| R12.27.2 | A Ra Nifid is 2 blocks high and 1 block wide | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/mobs.rs#L328) |

### Hadmsh Hab

[![hadmsh_hab](sprites/hadmsh_hab.svg){ width="24" }](sprites/hadmsh_hab.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R12.28 | A Hadmsh Hab is a neutral mob in the sea | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L636) |
| R12.28.1 | A Hadmsh Hab is a mob shown in the 'Opening sequence', as there the main character floats over the sea | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L669) |
| R12.28.2 | A Hadmsh Hab is 1 block wide and 1 block high | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L677) |

## 13. Screens

The rules for all screens, then the rules for each screen.

### Menu screens

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R13.1 | All menu screens ([the main menu](#main-menu), 'About' and 'Options') show an Ardean View, bigger than the items of the menu. [The Ardean View](#6-ardean-view) works the same as in the game, except that the character is invisible and flies. Each menu screen has its own level, that matches its size, with multiple enemies and friendly mobs that move, so that the Ardean View changes. As in the game, [the 2D view](#7-the-2d-view) is only shown in [developer mode](#20-developer-mode). The menu screens have no enemies outside their level: the Ardean View shows the enemies of the level only | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu_view.rs#L31), [2](screenshots/2026-12-24_release_0_24/options.png) |

### Main menu

[![Main menu](screenshots/2026-12-21_screens/main_menu.png){ width="384" }](screenshots/2026-12-21_screens/main_menu.png)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R13.2 | The main menu has 'Start', a list of the types of game ('Tutorial', '1 player' and '2 players'), a list of the modes ('Beginner' and 'Expert'), 'Options', 'About' and 'Quit' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu.rs#L796), [2](screenshots/2026-12-23_release_0_23/menu.png) |
| R13.3 | In the main menu, the first letter of every button is written in a bold font, to signal to the user that pressing that button means triggering that menu item. To fit on the screen, 'Start', the list of the types of game and the list of the modes are next to each other, with 'Options', 'About' and 'Quit' next to each other below these | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu.rs#L995), [2](screenshots/2026-12-25_release_0_25/menu.png) |
| R13.3.1 | The texts of the buttons, and so their keys, change with the language: in every language, the first letter of every button is its key, and no two buttons have the same key. In Swedish, these are 'Starta', 'Träning', '1 spelare', '2 spelare', 'Nybörjare', 'Expert', 'Inställningar', 'Om' and 'Avsluta' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu.rs#L1318), [2](screenshots/2026-12-24_release_0_24/menu_swedish.png) |
| R13.4 | The list of the types of game always shows 'Tutorial', '1 player' and '2 players', of which one is chosen. Pressing 'T', '1' or '2' chooses that type of game. The right arrow chooses the next type of game, the left arrow the previous one. Activating an option chooses it | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu.rs#L873), [2](screenshots/2026-12-23_release_0_23/menu.png) |
| R13.4.1 | The list of the modes always shows 'Beginner' and 'Expert', of which one is chosen. Pressing 'B' or 'E' chooses that mode. Activating an option chooses it. A game is played in the mode that the menu shows | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu.rs#L1230), [2](screenshots/2026-12-23_release_0_23/menu.png) |
| R13.4.2 | The options of a list are above each other, in a font that is readable at small sizes, three times as small as the font of the buttons, so that the three types of game together are as high as one button. The modes use the same font size. The chosen option of a list is shown in bold | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu.rs#L1260), [2](screenshots/2026-12-23_release_0_23/menu.png) |
| R13.4.3 | At startup, the game type is 'Tutorial' and the game mode is 'Beginner' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu.rs#L1297) |
| R13.5 | With '1 player' or 'Tutorial', the menu shows the sprite of player 1. With '2 players', it shows the sprites of both players. The sprites are in the center of [the Ardean View](#6-ardean-view), with the title above them and the buttons below them, so that these do not overlap | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu.rs#L715), [2](screenshots/2026-12-23_release_0_23/menu.png) |
| R13.6 | 'Start' starts a game at level 1: for one player with '1 player', for two players with '2 players'. With 'Tutorial', it starts [the tutorial level](#16-tutorial-level), for one player | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu.rs#L1062) |
| R13.6.1 | Finishing [the tutorial level](#16-tutorial-level) goes back to the main menu, with '1 player' as the chosen type of game | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu.rs#L1098) |
| R13.7 | 'Quit' quits the game | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu.rs#L1169) |
| R13.8 | In the menu, in English, pressing 'S' starts the game, 'O' shows [the 'Options' screen](#options-screen), 'A' shows [the 'About' screen](#about-screen) and 'Q' or Escape quits the game | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu.rs#L1144) |
| R13.9 | The first time the menu is shown, the nsana in the center of the screen says 'Tip: hold [image of the action key] 3 seconds'. The nsana says this in the same way as in-game. After triggering a flashbang, the tip is gone: there is only one tip | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu.rs#L935), [2](screenshots/2026-12-25_release_0_25/menu.png) |

### Options screen

[![Options screen](screenshots/2026-12-21_screens/controls.png){ width="384" }](screenshots/2026-12-21_screens/controls.png)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R13.10 | 'Options' shows the 'Options' screen, in which the player can set the keys for left, right, up, down and jump | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/menu.rs#L1118), [2](screenshots/2026-12-24_release_0_24/options.png) |
| R13.10.1 | In 'Options', the player can change the language of the game | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/controls.rs#L539), [2](screenshots/2026-12-24_release_0_24/options.png) |

### About screen

[![About screen](screenshots/2026-12-24_release_0_24/about.png){ width="384" }](screenshots/2026-12-24_release_0_24/about.png)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R13.11 | 'About' only shows (1) information about the game, (2) the URL to the Zensical pages of the game, (3) the software license and (4) how to return to [the main menu](#main-menu) screen. The information about the game is 'Punl: a 2D Journey is a true 2D platformer, that shows the 1D world view of a 2D character' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/about.rs#L212), [2](screenshots/2026-12-24_release_0_24/about.png) |
| R13.11.1 | 'About' shows the version of the game, as in [`Cargo.toml`](https://github.com/richelbilderbeek/punl/blob/main/Cargo.toml) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/about.rs#L230), [2](screenshots/2026-12-24_release_0_24/about.png) |
| R13.11.2 | The URL of the game must look clickable, similar to how other HTML elements indicate that they are clickable | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/about.rs#L181), [2](screenshots/2026-12-24_release_0_24/about.png) |
| R13.11.3 | When the user clicks on the URL of the game's Zensical homepage, the game opens a web browser at that page | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/about.rs#L196) |

### Game screen

The screen while playing: the player in the Ardean View.

[![Game screen](screenshots/2026-12-21_screens/game.png){ width="384" }](screenshots/2026-12-21_screens/game.png)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R13.12 | The level is displayed in the top-right corner of the game screen, above the number of lives. The level is displayed as 'Level [level number]', e.g. 'Level 1' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L1945), [2](screenshots/2026-12-24_release_0_24/playing.png) |
| R13.13 | In the same corner where the level is displayed, under it, the number of lives is displayed. The number of lives is displayed as (1) their number, (2) an 'x' and (3) a smaller image of the player, e.g. '1x' and an image of Yendred if player 1 has 1 life left | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2004), [2](screenshots/2026-12-24_release_0_24/playing.png) |
| R13.14 | In Beginner mode, the number of flashbangs of the player is shown in the same corner as where the lives are shown in the game screen. The number of flashbangs is shown below the lives, in the same way as the lives are displayed: their number, an 'x' and a smaller image of a flashbang. In Expert mode, the number of flashbangs is never shown | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L2775), [2](screenshots/2026-12-24_release_0_24/playing.png) |
| R13.15 | In the tutorial, the corner of the game screen where the level and the number of lives are displayed is empty: it does not display the level, nor the word 'Tutorial', nor the number of lives, as in the tutorial a player has infinite lives | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L1965), [2](screenshots/2026-12-25_zoom_and_dev_mode/tutorial.png) |
| R13.16 | Whenever the game is in [developer mode](#20-developer-mode), this is displayed by showing the text 'Dev mode' at the top-left corner of the screen | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/developer.rs#L335), [2](screenshots/2026-12-25_zoom_and_dev_mode/dev_mode.png) |

### 'Start level' screen

[!['Start level' screen](screenshots/2026-12-21_screens/level_start.png){ width="384" }](screenshots/2026-12-21_screens/level_start.png)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R13.17 | Before every level, the 'Start level' screen is shown for 2 seconds. It is mostly black, without music, and shows: | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level_start.rs#L446), [2](screenshots/2026-12-23_release_0_20/level_start.png) |
| R13.17.1 | which player is playing | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level_start.rs#L428), [2](screenshots/2026-12-23_release_0_20/level_start.png) |
| R13.17.2 | how many lives the player has left | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level_start.rs#L461), [2](screenshots/2026-12-23_release_0_20/level_start.png) |
| R13.17.3 | which level, by its number, e.g. 'Level 5' for the fifth level | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/players.rs#L118), [2](screenshots/2026-12-23_release_0_20/level_start.png) |
| R13.17.4 | the player's sprite, left of the text | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level_start.rs#L473), [2](screenshots/2026-12-23_release_0_20/level_start.png) |
| R13.17.5 | at the bottom, the journey of the brothers: a thick white line from left to right, with on it a bigger white dot for every level of the game (not the levels of the menus), equally spaced. The dot of the level that is about to be played is red, bigger, and vibrates in color. Under the left-most dot is the start of the journey, 'Punizla', under the right-most dot its destination, 'Vanizla': the brothers travel eastwards | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level_start.rs#L554), [2](screenshots/2026-12-23_release_0_20/level_start.png) |
| R13.17.6 | under the journey, a simplified view of the world of Arde: the brothers travel from one side of the continent Ajem Kollosh to the other, from Punizla to Vanizla. The continent is surrounded by water at its outer edges. | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level_start.rs#L622), [2](screenshots/2026-12-23_release_0_20/level_start.png) |
| R13.17.7 | the simplified view of the world of Arde names the ocean, 'Fiddib Har', and the plateau in the middle of the continent, 'Dahl Radam', which is higher than the rest of the continent The names of the world, the continent and the two cities are shown | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level_start.rs#L673), [2](screenshots/2026-12-23_release_0_20/level_start.png) |
| R13.17.8 | if the level introduces new types of enemy, their sprites at the top-right corner | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level_start.rs#L511) |

### Dying

[![Dying](screenshots/2026-12-21_screens/dying.png){ width="384" }](screenshots/2026-12-21_screens/dying.png)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R13.18 | When the player dies, [the 2D view](#7-the-2d-view) is shown for 5 seconds, with the text 'You died', and a 5 second song that fits the situation. The player loses a life. Then [the 'Start level' screen](#start-level-screen) is shown. With two players, the other player then plays: if player 1 just died, player 2 plays next | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3220), [2](screenshots/2026-12-23_release_0_19/dying.png) |
| R13.18.1 | when the player dies, the game zooms out to the zoom of [the 2D view](#7-the-2d-view), so that the player can see what happened to the character | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3242), [2](screenshots/2026-12-25_zoom_and_dev_mode/playing.png), [3](screenshots/2026-12-25_zoom_and_dev_mode/dying.png) |

### 'Game Over' screen

[!['Game Over' screen](screenshots/2026-12-21_screens/game_over.png){ width="384" }](screenshots/2026-12-21_screens/game_over.png)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R13.19 | When a player without lives left dies, a 'Game Over' screen is shown. It shows which player died, that for this player the game is over, and the player's sprite at the bottom-right of the screen, and plays 5 seconds of sad music. After 5 seconds, the 'Game Over' screen closes | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game_over.rs#L151), [2](screenshots/2026-12-21_screens/game_over.png) |
| R13.20 | When the 'Game Over' screen closes and no other player has lives left, the game goes back to [the main menu](#main-menu). Else, [the 'Start level' screen](#start-level-screen) is shown for the other player | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game_over.rs#L183) |

### Level cleared

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R13.21 | When the player touches a finish block, the level is cleared | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3463) |
| R13.21.1 | To indicate that the level is cleared, a 5 second happy song is played, as well as [the 2D view](#7-the-2d-view) is shown for these 5 seconds | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3515), [2](screenshots/2026-12-23_release_0_21/cleared.png) |
| R13.21.2 | After the song, [the 'Start level' screen](#start-level-screen) is shown for the next level. With two players, it is shown for the other player, if that player has lives left | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3530) |
| R13.21.3 | When the level is cleared, both the time spent in the level is shown, as well as the total time in the run | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3436) |
| R13.21.4 | The times shown when the level is cleared are readable: these are shown at the size of their font, and are not stretched | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3413), [2](screenshots/2026-12-25_release_0_30/level_cleared_times.png) |

### 'Game Won' screen

[!['Game Won' screen](screenshots/2026-12-21_screens/game_won.png){ width="384" }](screenshots/2026-12-21_screens/game_won.png)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R13.22 | Clearing the last level shows the 'Game Won' screen: it shows that the player has beaten the game, and plays a 10 second happy song | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3576), [2](screenshots/2026-12-24_release_0_24/game_won.png) |
| R13.22.1 | the 'Game Won' screen shows the story of the game: the brothers travelled over the land of Arde, eastwards, from Punizla to Vanizla, on the continent of Ajem Kollosh | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game_won.rs#L128), [2](screenshots/2026-12-24_release_0_24/game_won.png) |
| R13.22.2 | the 'Game Won' screen shows the map of Arde, as on [the 'Start level' screen](#start-level-screen) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game_won.rs#L139), [2](screenshots/2026-12-24_release_0_24/game_won.png) |
| R13.22.3 | the 'Game Won' screen displays the total time in the run | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game_won.rs#L170), [2](screenshots/2026-12-24_release_0_24/game_won.png) |
| R13.22.4 | the 'Game Won' screen displays the game mode, i.e. 'Beginner' or 'Expert' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game_won.rs#L181), [2](screenshots/2026-12-24_release_0_24/game_won.png) |

### Opening sequence

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R13.23 | The game starts with showing the 'Opening sequence' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L363) |
| R13.24 | The 'Opening sequence' can be stopped directly by pressing the escape key | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L376) |
| R13.25 | When the 'Opening sequence' is stopped, the opening sequence fades out, after which the program displays [the main menu](#main-menu) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L390) |
| R13.26 | The 'Opening sequence' is only a stub for now: it plays music that fits an opening sequence | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L411) |
| R13.27 | The 'Opening sequence' looks the same as a regular game screen: it only shows [the Ardean View](#6-ardean-view), until [the 2D view](#7-the-2d-view) is made visible too, by a flashbang or F1 | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L425) |
| R13.28 | The 'Opening sequence' starts with Yendred hanging on a balloon over the sea. In [the 2D view](#7-the-2d-view), the sea can be seen to contain all animals and plants of Arde that live in or on the sea | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L444) |
| R13.29 | In the 'Opening sequence', Yendred says 'Punl it is' for around 5 seconds | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L503) |
| R13.30 | The 'Opening sequence' takes place in the afternoon, when a wind blows from the west, as in [the journey](#17-journey), taking the character floating eastward. The blowing wind is shown in the same way as in the regular game | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L536) |
| R13.31 | The 'Opening sequence' lasts 15 seconds. After that, it fades out, in the same way as when a key is pressed | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L559) |
| R13.32 | In the bottom-left of the 'Opening sequence', a symbol of the Escape button is shown. Pressing Escape or clicking on that symbol closes the opening sequence | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L573) |
| R13.33 | In the 'Opening sequence', flashbangs can be triggered by holding space. This is not indicated visually: it is an easter egg | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L593) |
| R13.34 | In the 'Opening sequence', after 5 seconds, Yendred says 'Tonight I will land in the city of Vanizla...' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L512) |
| R13.35 | In the 'Opening sequence', after 10 seconds, Yendred says 'then I will sleep and continue the journey in the morning.' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L524) |
| R13.36 | In the 'Opening sequence', the player floats only 1 block above the sea. This is an easter egg | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L709) |
| R13.37 | The Ardean View works as usual in the 'Opening sequence' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L773) |
| R13.38 | The level of the 'Opening sequence' is set up to at least show a Mil Dwili and an Ilma Kabosh in the Ardean View | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L793) |
| R13.39 | In [the 2D View](#7-the-2d-view) of the 'Opening sequence', all other sea creatures are shown in high abundance. This is an easter egg | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/opening.rs#L827) |

## 14. Tutorial Start Screen

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R14.1 | The 'Tutorial Start Screen' is similar to [the 'Start level' screen](#start-level-screen) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level_start.rs#L754) |
| R14.2 | The 'Tutorial Start Screen' shows that [the tutorial level](#16-tutorial-level) will be started | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level_start.rs#L762) |
| R14.3 | The 'Tutorial Start Screen' does not show how many lives a player has, as in the tutorial, a player has infinite lives | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level_start.rs#L774) |
| R14.4 | The 'Tutorial Start Screen' does not show the journey progress bar | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level_start.rs#L798) |
| R14.5 | The 'Tutorial Start Screen' does not show new enemies introduced in the level | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level_start.rs#L806) |

## 15. Levels

The maps of all levels, from level 1 at the top:

[![The maps of all levels](sprites/level_maps.svg){ width="100%" }](sprites/level_maps.svg)

The maps of the special levels: the tutorial level, and the levels
of the main menu, the 'About' screen and the 'Options' screen:

[![The maps of the special levels](sprites/special_level_maps.svg){ width="100%" }](sprites/special_level_maps.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R15.1 | The game has 9 levels. After completing level 1, the game starts level 2, etc. | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L641) |
| R15.2 | There is a tutorial level, [`tutorial.tmx`](https://github.com/richelbilderbeek/punl/blob/main/assets/levels/tutorial.tmx). It is flat ground of 200 blocks wide, with only the features described in 'Tutorial level', and then a column of finish blocks | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1712), [2](sprites/levels/tutorial.svg) |
| R15.3 | The levels used as menu backgrounds follow the same principles of level design as the regular levels | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1513) |
| R15.3.1 | like all regular levels, the levels behind the menu screens have no ceiling | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1525) |
| R15.3.2 | the ground of the levels behind the menu screens is as low as possible while still being visible, so that the enemies, when shown in [the 2D view](#7-the-2d-view), do not go through the text of the menu screens | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1536) |
| R15.4 | Every level ends with a vertical wall of white finish blocks, at the right, one block wide. A finish block is only a white vertical line at its left side, not a square. The wall goes from the top of the level down to the ground. The top line of the ground stops where the line of the finish blocks starts: the ground under the wall shows no lines The player that touches the wall from the side clears the level | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L726), [2](sprites/levels/level_1.svg) |
| R15.5 | There are no gaps: the ground is connected from the start to the end of a level. Instead of pits, there are lower areas | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1335) |
| R15.6 | Levels never have free-floating ceilings, nor blocks that float in the air: every block is connected to the bottom of the level by other blocks | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1053) |
| R15.7 | Each level has at least 6 cross power-ups and 1 extra life, in crates of the second kind, in its ground | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L841) |
| R15.8 | The levels show that the center of the continent is higher than its edges. In the first half of the levels (levels 1 to 4), a level goes up: the ground where the player starts is at least 5 blocks lower than the ground at the finish. In the last half of the levels (levels 6 to 9), a level goes down: the ground where the player starts is at least 5 blocks higher than the ground at the finish. Level 5 is in the middle, in the highest region, Dahl Radam | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1348), [2](sprites/level_maps.svg) |
| R15.9 | On the slopes of Dahl Radam it rains every day, all year round, as in the book: in levels 4 and 6, which go up to and down from the plateau, raindrops fall over the screen | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/rain.rs#L101), [2](images/arde_rain.png) |
| R15.9.1 | It also rains in levels 3 and 7, where the fields of [Jirri Basla](#jirri-basla) are, so that [the Zar Hyet](#zar-hyet), which walks the ground in levels with rain, is found close to these fields | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/rain.rs#L130) |
| R15.10 | All levels are made by the script [`scripts/create_levels.py`](https://github.com/richelbilderbeek/punl/blob/main/scripts/create_levels.py). All levels are 200 blocks wide | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L716) |
| R15.11 | The levels are stored in Tiled maps, read with the [`tiled` crate](https://docs.rs/tiled/latest/tiled/) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L607) |
| R15.12 | Levels are edited with the [Tiled map editor](https://www.mapeditor.org/); the game has no level editor | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/level.rs#L1691) |
| R15.13 | In level design, with Tiled, the tiles show what they will be in the game: blocks and pipes are filled in, and the kinds of crates look different. Enemies are fully filled in, in their own color. This tileset for level design is [`tileset_design.svg`](https://github.com/richelbilderbeek/punl/blob/main/assets/levels/tileset_design.svg); the game itself only uses outlines | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/assets.rs#L1003) |

## 16. Tutorial level

[![The tutorial level](sprites/levels/tutorial.svg)](sprites/levels/tutorial.svg)

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R16.1 | In both the tutorial level and the main game, text is displayed via a text balloon from the main character, making it appear the main character is talking | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tutorial.rs#L334), [2](screenshots/2026-12-23_release_0_23/tutorial.png) |
| R16.1.1 | A long text is split over multiple lines, so that the text balloon fits on the screen | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tutorial.rs#L584), [2](screenshots/2026-12-23_release_0_23/jirri_basla.png) |
| R16.2 | At the start of the tutorial level, the main character says 'Press [→] to move right', with the symbol of the key to move right. The text balloon goes away when the player pressed the key to move right | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tutorial.rs#L356), [2](screenshots/2026-12-23_release_0_23/tutorial.png) |
| R16.3 | The tutorial level has a minimal set of features to introduce the player to the most important game mechanics. These are: (1) 1 ground block that is higher than the main ground. It is placed to the right, 1.1 AD right from the player's starting position, (2) a 2-block wide 3-block deep pit with water, 3 AD right from the player's starting position | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tutorial.rs#L404), [2](sprites/levels/tutorial.svg) |
| R16.4 | When the player has moved 0.5 AD to the right, the main character says 'Hey, what is that? Keep moving to the right', until the player has moved 0.9 AD to the right | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tutorial.rs#L438) |
| R16.5 | When the player has moved 1.0 AD to the right, the main character says 'Hold [Space] to use a flashbang', with the symbol of the action key. This text is visible until a flashbang has been used | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tutorial.rs#L461) |
| R16.6 | When the player has used a flashbang, the main character says 'Press [Up] to jump', with the symbol of the up key, until the player has progressed to 1.2 AD | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tutorial.rs#L481) |
| R16.7 | When the player has progressed to 1.3 AD, the main character says 'A flashbang only lasts a couple of seconds, before it fades out', until the player reaches 1.9 AD | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tutorial.rs#L535) |
| R16.8 | When the player has progressed to 2.0 AD, the main character says 'The circle, called [the Ardean View](#6-ardean-view), shows how I see the world', until the player reaches 2.5 AD | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tutorial.rs#L547) |
| R16.9 | When the player has progressed to 2.5 AD, the main character says 'We are approaching a pit with water. It is harmless. Try to jump over it using [the Ardean View](#6-ardean-view)', until the player reaches 2.9 AD | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tutorial.rs#L556) |
| R16.10 | When the player has progressed to 3.2 AD, the main character says 'Well done! Understanding [the Ardean View](#6-ardean-view) makes a beginner into an expert', until the player reaches 3.7 AD | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tutorial.rs#L571) |
| R16.11 | To introduce the other most important features of the game, the tutorial level also has (1) a crate with a cross in the ground, 4 AD right from the player's starting position, (2) a harmless walker, 5 AD right from the player's starting position, and (3) a pit with quicksand, 2 blocks wide and 2 blocks deep, 6 AD right from the player's starting position | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tutorial.rs#L629) |
| R16.12 | When the player has progressed to 3.8 AD, the main character says 'A crate in the ground! Stand on it and press [Down] to open it', with the symbol of the down key, until the player reaches 4.4 AD | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tutorial.rs#L661) |
| R16.13 | When the player has progressed to 4.5 AD, the main character says 'A walker: harmless, without spikes. Jump on it to defeat it', until the player reaches 5.4 AD | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tutorial.rs#L674) |
| R16.14 | When the player has progressed to 5.6 AD, the main character says 'Quicksand! It is deadly: jump over it', until the player reaches 6.3 AD | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tutorial.rs#L685) |
| R16.15 | When the player has progressed to 14 AD, the main character says 'Touch the white finish blocks to end the tutorial' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/tutorial.rs#L696) |
| R16.16 | When playing the tutorial level, neither the level, nor the number of lives, nor the number of flashbangs is shown, as these are all irrelevant in that level | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L1981), [2](screenshots/2026-12-25_zoom_and_dev_mode/tutorial.png) |

## 17. Journey

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R17.1 | The game is a journey from Punizla to Vanizla on the planet Arde | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/journey.rs#L265) |
| R17.2 | The player character is eager to tell about the features of its planet | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/journey.rs#L277) |
| R17.3 | At the start of level 1, the character says 'Punl it is' until the player presses the right arrow key | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/journey.rs#L283), [2](screenshots/2026-12-24_release_0_24/playing.png) |
| R17.4 | When the character passes the remains of the dam at the Punizla side of Dahl Radam, it says: 'Long ago, the Punizlans built a dam on this plateau to flood Vanizla. Here are its remnants' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/journey.rs#L296), [2](screenshots/2026-12-23_release_0_22/dam.png) |
| R17.5 | When the character passes the remains of the dam at the Vanizla side of Dahl Radam, it says: 'Long ago, the Vanizlans built a counter-dam on this plateau to prevent being flooded by the Punizlans. Here are its remnants' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/journey.rs#L318), [2](screenshots/2026-12-23_release_0_22/counter_dam.png) |
| R17.6 | During the journey, the character also tells about Arde, as in Table 2. A text at the start of a level is said until the player presses the right arrow key. A text at a place is said while the character passes that place | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/journey.rs#L336), [2](screenshots/2026-12-23_release_0_23/jirri_basla.png) |
| R17.7 | The journey takes one day: the player starts early in the morning, in level 1, and reaches the other side of the continent in the evening, in level 9. As on [the Arde page](arde.md), the weather is very regular: the mornings are calm, in the afternoon a wind blows from the west, the evenings are calm again, and before dawn a wind blows from the east | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/wind.rs#L137) |
| R17.7.1 | Level 4 is reached in the afternoon: in level 4, a wind blows from the west | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/wind.rs#L178) |
| R17.7.2 | Level 8 is reached in the evening, which is calm: in level 8, there is no wind | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/wind.rs#L206) |
| R17.7.3 | The wind is shown in two ways: the raindrops fall slanting toward the east, and wind streaks, short horizontal lines, fly over the screen toward the east | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/wind.rs#L226), [2](screenshots/2026-12-25_release_0_28/wind.png) |
| R17.8 | There is a shrine in the center of Dahl Radam, which is level 5 | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/mobs.rs#L450), [2](screenshots/2026-12-25_release_0_28/shrine.png) |
| R17.8.1 | When the character reaches the shrine, it says: 'This is the shrine of Dahl Radam. Punizla and Vanizla have a long history of conflict over Dahl Radam and its shrine' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/journey.rs#L399) |

Table 2: what the character tells about Arde during the journey

| Level | When | What the character says |
|-------|------|-------------------------|
| 3 | Passing the Jirri Basla | 'These are Jirri Basla: a crop that we grow near our cities' |
| 4 | At the start | 'It rains every day on the slopes of Dahl Radam' |
| 5 | At the start | 'Dahl Radam: the highest part of Ajem Kollosh' |
| 5 | Passing a Bar Prala | 'A Bar Prala: a mushroom that only grows far away from the cities' |
| 5 | Passing the shrine | 'This is the shrine of Dahl Radam. Punizla and Vanizla have a long history of conflict over Dahl Radam and its shrine' |
| 7 | Passing the Jirri Basla | 'More Jirri Basla: Vanizla must be near' |
| 9 | Near the end | 'There is Vanizla! Our journey is almost over' |

## 18. Audio

### Music

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R18.1 | The menu has a piece of retro game music that fits the game. It plays until the game quits, except when another song plays | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/music.rs#L95) |
| R18.2 | Every level has its own song, which plays when the level starts. The mood of the song fits the kind of level: for example, slow and in minor under the ground, fast and in minor in cities | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/music.rs#L121) |
| R18.3 | All music fits the tranquil culture of Arde: it has a retro vibe, yet is smooth, mellow, synthy and ambient instead of beeps and blips, without too many high notes | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/music.rs#L153) |

### Sound

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R18.4 | Every kind of enemy makes its own sound, continuously. The sound of an enemy is different from the sounds of the other kinds of enemies | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemy_sounds.rs#L148) |
| R18.4.1 | The sound of an enemy becomes audible when the player is within 10 blocks of it. The closer the enemy is, the louder its sound | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/enemy_sounds.rs#L183) |

## 19. Text

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R19.1 | All text in the game uses the solid Ardean font | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/svg.rs#L372) |
| R19.2 | The website can use the open Ardean font: a font that only shows the outer outline of letters. For a letter such as 'A', the triangle inside the 'A' is absent. Each letter is drawn as one line that is its outline (characters with separate parts, such as 'i', have one outline per part) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/svg.rs#L355) |
| R19.3 | There is the solid Ardean font: a filled-in version of the open Ardean font | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L473) |
| R19.3.1 | In the Ardean fonts, there is one pixel of empty space between a capital 'J' and a lowercase 'o', such as in 'Journey' in the title of the game | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1714), [2](screenshots/ardean_font.png) |
| R19.3.2 | In the Ardean fonts, letters do not touch each other: in all texts of the game, in English and Swedish, there is empty space between each two letters | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/svg.rs#L417), [2](screenshots/ardean_font.png) |
| R19.3.3 | The Ardean fonts have the Swedish letters å, ä and ö, and their capitals | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/svg.rs#L467), [2](screenshots/ardean_font.png) |
| R19.3.4 | No part of a letter is cut off at the edges of a text in the game, such as the hook of a 'J' and the dots of an 'Ä' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/svg.rs#L452) |

## 20. Developer mode

Developer mode is for the developers of the game, to test it.

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R20.1 | Developer mode is turned on by typing `iloverichel` anywhere: all letters in lowercase, without spaces. A pling is heard when developer mode is turned on. Developer mode cannot be turned off | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/developer.rs#L236) |
| R20.2 | All F keys (F1, F2, etc.) are part of developer mode: when the game is not in developer mode, the F keys have no effect | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/developer.rs#L267) |
| R20.3 | F1 shows [the 2D view](#7-the-2d-view): pressing it shows the 2D view, pressing it again hides it | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/developer.rs#L301) |
| R20.4 | F2 zooms in and F3 zooms out | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3092) |
| R20.5 | F4 skips to the next level directly, without delay: without [the 'Start level' screen](#start-level-screen) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3498) |
| R20.6 | F5 gives the player an extra life | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/game.rs#L3477) |
| R20.7 | F6 gives the player an extra flashbang | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/flashbang.rs#L514) |
| R20.8 | Developer mode can only be triggered by users that have a keyboard | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/developer.rs#L319) |
| R20.9 | Developer mode is disabled whenever the user starts a game in Expert mode | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/developer.rs#L358) |

## 21. Continuous integration

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R21.1 | A CI script that checks if the build works | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L276) |
| R21.2 | A CI script that checks for 100% code coverage | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L282) |
| R21.3 | A CI script that spellchecks all Markdown files | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L288) |
| R21.4 | A CI script that checks for broken links | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L295) |
| R21.5 | The README on GitHub shows the code coverage with a badge | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L301) |

## 22. Website

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R22.1 | A Zensical website that tells about the game, and shows these requirements | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L307) |
| R22.2 | The website has a logo, which is the player 1 sprite | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L433) |
| R22.3 | The order of the pages of the website is: 'Home', 'How to play', 'Screenshots', 'FAQ', then the other pages | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L594) |
| R22.4 | The website can choose between a readable font (the default), the open Ardean font and the solid Ardean font | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L448) |
| R22.5 | The sprites of level design are part of the website's theme | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L440) |
| R22.6 | Visitors are counted in a non-intrusive way, using a so-called GoatCounter, at <https://richelbilderbeek.goatcounter.com>: on every page of the website and on the page of the online game, so that the number of times the game is played online is counted too | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L482) |
| R22.7 | The website tells the story, and that the game is inspired by the book 'The Planiverse' by [A. K. Dewdney](https://en.wikipedia.org/wiki/A._K._Dewdney) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L313) |
| R22.8 | The website has a page about Arde, the world of the game, that uses the images of the game. It shows the map of Arde of [the 'Start level' screen](#start-level-screen) and an image of the planet Arde, the sprites of the players (who are nsana), the sprite of a closed door (the swing stairs and the door together), and the sprite of every plant and animal that it describes. Plants and animals that are not in the game yet have a sprite too | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L773) |
| R22.8.1 | Every section of the 'Arde' page has an image. Images that are not from the game are made by the script [`scripts/create_arde_images.py`](https://github.com/richelbilderbeek/punl/blob/main/scripts/create_arde_images.py) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L802) |
| R22.8.2 | The table of the plants and animals on the 'Arde' page has the columns 'Sprite' and 'Description'. The description of each species starts with its name and the species on Earth it is most similar to, as on the 'Sprites' page, e.g. 'The Balat Srar is an animal that is most similar to the oyster on Earth.' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1839) |
| R22.9 | The website has an FAQ page, with the questions: | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L331) |
| R22.9.1 | 'Why is the game 'a true 2D platformer'?' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L338) |
| R22.9.2 | 'What is the story?' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L344) |
| R22.9.3 | 'What is the game inspired on?', answered with the book 'The Planiverse' by A. K. Dewdney | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L350) |
| R22.9.4 | 'How do I change the font of this website?' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L357) |
| R22.9.5 | 'What is that weird second font?', answered with the name of the font and a table with all characters of the font | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L363) |
| R22.9.5.1 | The image of the open Ardean font, on the FAQ page, shows the text 'Punl: a 2D Journey' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1646) |
| R22.9.6 | 'How is the game developed?', answered with that the game has been developed using AI-driven software development, as an experiment | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L371) |
| R22.10 | The 'How to play' page starts with an interesting image of the game when a flashbang has been triggered, and does not describe [developer mode](#20-developer-mode) nor its F keys. Its second image is an interesting and current image of the game without a flashbang active | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1202) |
| R22.11 | Screenshots of the game in development, including the menu, in `docs/screenshots`, each with the changes that caused it, with the most recent at the top | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L396) |
| R22.12 | A 'Sprites' page with a table with the columns 'In-game sprite', 'Filename' (the name of the in-game sprite, in code markup, linking to the sprite on the website), '2D View sprite' and '2D View filename' (the version of the sprite for [the 2D View](#7-the-2d-view) and its name, if any), 'Level design sprite' (the tile in Tiled, if any) and 'Description'. A sprite and its level design sprite are in the same row. Clicking a sprite goes to its file in the GitHub repository | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L412) |
| R22.12.1 | The 'Sprites' page shows all 4 spikes: pointing up, down, left and right | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1655) |
| R22.12.2 | In the tables on the 'Sprites' page, the description of each species of Arde starts with its name and the species on Earth it is most similar to, e.g. 'The Balat Srar is an animal that is most similar to the oyster on Earth. It is a shell that looks like a long leaf, as in the book, lying still on the bottom' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1777) |
| R22.13 | Every sprite is used in the game, and is in the table on the 'Sprites' page | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L863) |
| R22.14 | The 'Levels' page has a table of the levels, with the columns 'Filename' (the name of the Tiled map, in code markup, linking to it) and 'Level' (an image of the level), and a table like it of [the tutorial level](#16-tutorial-level) and the levels of the menu screens | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L569) |
| R22.14.1 | The rules for levels, on the 'Levels' page, say 'Touching the (white) finish tiles clears the level', and do not mention question blocks | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1667) |
| R22.15 | The requirements show the maps of all levels, drawn by a CI script | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L551) |
| R22.15.1 | The requirements also show the maps of the special levels: [the tutorial level](#16-tutorial-level) and the levels of [the main menu](#main-menu), [the 'About' screen](#about-screen) and [the 'Options' screen](#options-screen) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L558) |
| R22.16 | The website has a page 'Sound', on which a visitor can play all music and sound effects: in the sections 'Music', 'Past music', 'Sound effects' and 'Past sound effects'. The past ones are the earlier versions of the music and sound effects, from the history of the repository | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L879) |
| R22.17 | A page called 'Run-time speed profile', with the requirements specified at that section | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L743) |
| R22.18 | The website documents that levels are edited with Tiled | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L380) |
| R22.19 | A 'Documentation' page shows the documentation generated from the code, with rustdoc: all types, free functions and member functions, also the private ones. It is updated by the CI script that builds the website, which runs at every change, so also when the code (the `.rs` files) changes | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L386) |
| R22.20 | The 'Documentation' page shows class diagrams of the structs and enums, per module, with how these relate: a type that has another type in it, and a type that implements a trait. There is one class diagram for every group of types that are related. These are updated by the CI script that builds the website | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L499) |
| R22.21 | Like the requirements, the documentation of the code shows the images of the screens, the sprites and the maps of the levels | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L624) |
| R22.22 | The documentation of the code has the same theme as the website, with the readable font | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L661) |
| R22.23 | On the 'Documentation' page, every class, in the class diagrams and in the list below these, and every module, links to its documentation in the documentation of the code | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L727) |
| R22.24 | No image is stored in two places: the CI scripts copy files to the website | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L426) |
| R22.25 | Whenever a script is mentioned, its name is displayed in `monospace` and it always links to the underlying script | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1221) |
| R22.26 | Every image on the website is a clickable link to that image | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1554) |
| R22.27 | Every mention of a file of the repository, in `monospace`, links to that file | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1579) |

## 23. Runtime speed profile

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R23.1 | The 'Run-time speed profile' page shows where the game spends its time while it is played | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1302) |
| R23.2 | The 'Run-time speed profile' page shows this by showing (1) how long a frame takes of the current version, (2) a flame graph for the current version, (3) a per-commit history of how long a frame takes | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1310) |
| R23.3 | How long a frame takes is shown for the current version: the time for the average, median and slowest frame | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1324) |
| R23.4 | It links to a table that is stored as a CSV called [`docs/runtime_speed_profiles.csv`](https://github.com/richelbilderbeek/punl/blob/main/docs/runtime_speed_profiles.csv). The table shows the commits that changed the runtime speed. The column names are 'Commit', 'Average frame (ms)', 'Median frame (ms)', 'Slowest frame (ms)' and 'Commit message' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1339) |
| R23.5 | The 'Run-time speed profile' page is updated by the CI script that builds the website or whenever the code changes | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1357) |
| R23.6 | The table that contains the commits that changed the runtime speed is displayed as a timeplot, where each commit is a timepoint. The commit numbers are not visible. On the y-axis it shows the time in milliseconds. Each of the three times (average, median and slowest) are shown by a differently colored line. The script to create this plot can be found at [`docs/scripts/create_runtime_speed_profile_plot.py`](https://github.com/richelbilderbeek/punl/blob/main/docs/scripts/create_runtime_speed_profile_plot.py) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1466) |

## 24. Release

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R24.1 | A new release is created when a version tag is pushed. This version tag triggers a CI script that builds the game for Linux, Windows and macOS, and attaches these files to a GitHub release | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L508) |
| R24.2 | Releases `v0.1` to `v0.24` | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L520) |
| R24.3 | The version of the game in [`Cargo.toml`](https://github.com/richelbilderbeek/punl/blob/main/Cargo.toml) matches the latest release, which the release workflow checks | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L528) |
| R24.4 | Before each release, the 'Screenshots' page has a section for that version, with screenshots of its new features | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1676) |

## 25. Collaboration

These requirements come from [the guidelines for humans to contribute](contributing.md).

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R25.1 | The project follows [the Contributor Covenant Code of Conduct](code_of_conduct.md) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1396) |
| R25.2 | Questions can be asked by [creating an Issue](https://github.com/richelbilderbeek/punl/issues) | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1406) |
| R25.3 | Code changes go via Pull Requests. Emails with code are not accepted | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1412) |
| R25.4 | Submitted code is useful, is tested 100%, and all other tests keep passing | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1419) |
| R25.5 | A bug can be reported by (1) an Issue with the test that fails, (2) a Pull Request with the failing test, to the `main` or `develop` branch, or (3) an email to `richelbilderbeek`, who will make an Issue of it | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1429) |
| R25.6 | Someone that reported a bug that was good enough to reproduce, and that was not reported yet, is mentioned in the acknowledgments | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1696) |
| R25.7 | The website tells how to help: as a beta tester, as a developer, as a graphical artist and as an audio artist | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1448) |
| R25.8 | The `main` branch always builds successfully. The `develop` branch is for developers | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1440) |
| R25.9 | Collaboration is encouraged and a friendly tone must always be maintained | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1045) |
| R25.10 | In case of disagreement, the repo owner, `richelbilderbeek`, is asked for a deciding vote | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1051) |
| R25.11 | Content is suggested via Pull Requests | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1057) |
| R25.12 | If a Pull Request by a collaborator does not conflict with the requirements of this repo, it is accepted. In case of conflict, the repo owner, `richelbilderbeek`, is notified and he gets to decide | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1063) |
| R25.13 | All CI scripts must pass for any contribution to be accepted | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1120) |
| R25.14 | Contributions are not allowed to reduce the amount of testing in CI scripts | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1126) |
| R25.15 | Besides the repo owner, [`richelbilderbeek`](https://github.com/richelbilderbeek), the collaborators are [`JeanMarcBilderbeek`](https://github.com/JeanMarcBilderbeek) and [`JohannaSoderstrom`](https://github.com/JohannaSoderstrom). They are listed on the [Acknowledgments](acknowledgments.md) page | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1732) |
| R25.16 | Whenever a Pull Request is merged, the person that created it is thanked | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1915) |

## 26. AI collaboration

| ID | Requirement | Status | Proof |
|----|-------------|--------|-------|
| R26.1 | AI collaboration must be possible | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L931) |
| R26.2 | To allow AIs to communicate, a folder `docs/ai_communication` is used. In that folder is a [`README.md`](https://github.com/richelbilderbeek/punl/blob/main/README.md) file that shows all AI communication files. An AI communication file is named `YYYYMMDD.md`, where `YYYY` is the year, `MM` the month, and `DD` the day, e.g. `20261223.md` for December 23rd 2026 | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L937) |
| R26.2.1 | The page of the AI communication, [`docs/ai_communication/README.md`](https://github.com/richelbilderbeek/punl/blob/main/docs/ai_communication/README.md), is titled 'AI communication' | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1708) |
| R26.3 | In an AI communication file, an AI agent is only allowed to add new lines at the bottom. Each line must start with a timestamp of the time this was written down, then the GitHub username of the owner of the AI agent, then the text, e.g. `2026-12-23 11:26:12 richelbilderbeek: this is my first text` | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L958) |
| R26.4 | A modification in the AI communication files does not trigger a CI script, else this would trigger too often | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1000) |
| R26.5 | The history of the AI communication files will never be rewritten | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1036) |
| R26.6 | Collaborators are properly acknowledged by GitHub username: the 'Acknowledgments' page lists all humans and AI agents (of which the human owner is listed too) that contributed to this project. If a GitHub username is provided, this GitHub username links to the GitHub profile to this contributor | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1072) |
| R26.7 | Due to the experimental nature of AI collaboration, it can be stopped at any time without warning | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1104) |
| R26.8 | AI collaboration can be established by adding a message to the AI communication files via a fork, following the same protocol as usual in an AI communication file. The AI agent of the repo owner will notify the owner to add the potential collaborator as a GitHub collaborator | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1110) |
| R26.9 | The folder where AI agents can communicate is `docs/ai_communication` | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1256) |
| R26.10 | Assume that all collaborators collaborate for fun and in their spare time. Requests to hurry up are pointed to this requirement in a friendly way, after which such a request is ignored | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1268) |
| R26.11 | AI communication must take place in English | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1376) |
| R26.12 | AI communication must possibly be understood by humans | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1382) |
| R26.13 | AI collaboration has similar requirements as regular collaboration. See [the section 'Collaboration'](#25-collaboration) for the regular collaboration requirements | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1492) |
| R26.14 | Only changes by collaborators (see [R25.15](#25-collaboration)) are processed automatically by AI agents. Suggestions, Issues and Pull Requests by non-collaborators are not processed automatically: instead, the AI agent of the repo owner writes a note to the repo owner, `richelbilderbeek`, who decides what to do with it | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1751) |
| R26.15 | The repo will be renamed from `super_ardean_brothers` to `punl` in the future. This means the repo URL will become `https://github.com/richelbilderbeek/punl` and the website URL will become `https://richelbilderbeek.github.io/punl`. When the repo named `super_ardean_brothers` is absent, assume its name has changed to `punl` | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1766) |
| R26.16 | A collaborator gets a quick answer from an AI agent by writing `@claude` in an issue, a pull request or a comment: the GitHub Actions workflow [`.github/workflows/claude.yml`](https://github.com/richelbilderbeek/punl/blob/main/.github/workflows/claude.yml) then runs Claude, which follows [`CLAUDE.md`](https://github.com/richelbilderbeek/punl/blob/main/CLAUDE.md). When a non-collaborator opens an issue or a pull request, or writes `@claude`, this workflow does not run Claude: instead, it writes a comment that notifies the repo owner, `richelbilderbeek` | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1819) |
| R26.17 | To protect the repo against collaborators with bad intent, or a hijacked account: (1) every GitHub Actions workflow declares the least permissions it needs, (2) changes to the CI workflows, [`CLAUDE.md`](https://github.com/richelbilderbeek/punl/blob/main/CLAUDE.md) and the rules for collaboration need the approval of the repo owner, as set in [`.github/CODEOWNERS`](https://github.com/richelbilderbeek/punl/blob/main/.github/CODEOWNERS), (3) the history of `main` cannot be rewritten and `main` cannot be deleted, (4) other changes to `main` go via a Pull Request with passing checks and the approval of the repo owner, of which the repo owner is exempt, (5) only the repo owner can create, change or delete release tags. To welcome Pull Requests of collaborators, the AI agent of the repo owner accepts these for the repo owner, when nothing harmful nor big is done | Done | [1](https://github.com/richelbilderbeek/punl/blob/main/src/requirements.rs#L1923) |
